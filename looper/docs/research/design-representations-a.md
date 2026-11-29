# High-level design representations: exposing entanglement, comparing decompositions, explaining composition

## Scope and confidence

This survey covers presentation, modelling and diagramming methods at the highest
levels of abstraction. It asks how each helps to:

- expose entanglement;
- compare alternative decompositions;
- explain a system's composition to a human.

It is the single survey `design-representations-k10` in this grove. It follows the root
brief's research arrangement, and it carries the brief's standing lens on AI-assisted
development.

**Consumers, and where each should read.**

- **The method design** (which views an iteration produces and why):
  - §1, the candidate views;
  - §2, exposing entanglement;
  - §3, comparing alternatives;
  - §4, contracts, models and drift;
  - §7, the comparison table;
  - §12, the hypotheses.
- **The trials** (views exercised in each redesign):
  - §7, the comparison table;
  - §8, walk-away checks;
  - §11.3, candidate measures;
  - §12, the hypotheses with their trial seams.
- **The evaluation design** (measures of explanation effort and fidelity):
  - §5, explanation;
  - §11, judging usefulness in the trials;
  - §15, the silences a trial would be the first to fill.

**Evidence letters.** These are the letters of the earlier surveys in this grove, so the
method design can union them without remapping:

| Letter | Meaning |
|---|---|
| **T** | Theorem or formal model |
| **X** | Controlled experiment, including a benchmark ablation |
| **M** | Empirical or observational study |
| **R** | First-hand engineering report, post-mortem or official inquiry |
| **A** | Advocacy, textbook assertion, or argument without reported evidence |

A letter describes the *kind* of evidence, not its quality. Much of the X and R evidence
here comes from the notation's or tool's own authors, and each such case is marked.

**Labels.**

- **Inference** marks this survey's synthesis across sources. It is never a source's
  claim.
- Under **Agent lens**, **Evidence** marks documented findings about agents, and
  **Hypothesis** marks adaptations that need the trials. §10 collects the lenses.
  Human-era evidence remains evidence.

**How the evidence was gathered.**

- Nine delegated web-research passes each covered one cluster:
  - architecture description frameworks and their adoption;
  - diagrams and models in practice;
  - structure, dependency and coupling views;
  - domain, problem and concept views;
  - behaviour, dataflow, event and coordination views;
  - formal design sketches, contracts and drift;
  - comparing alternatives;
  - comprehension, explanation and notation theory;
  - LLM agents and representations.
- Each pass returned verbatim quotations with locators, an access mark and a proposed
  letter, and saved the extracted source text. The nine registers hold 391 entries,
  and sources overlap between registers.
- 49 source texts that earlier sessions of this grove had already extracted were
  re-read at the saved text rather than fetched again.
- No pass read repository files. This survey read the corpus skills and the
  repository's own representations itself (§9).
- A mechanical check matched every quotation of twelve characters or more in this
  document against the saved source texts and the repository, excluding the passes'
  own notes. A deliberately false
  control phrase had to fail, and did. The four quotations the check could not match,
  because of two-column or OCR extraction artefacts, were checked by hand.
- Final letters, every Inference label and all synthesis are this survey's.

**What limits confidence.**

- The comprehension evidence is mostly student experiments on UML and process models.
  None is on the views this grove most needs: obligation-carrying dependency views,
  context maps, concept designs or choreographies (§15).
- Most positive evidence for a specific notation or tool comes from its authors.
- Practice evidence is survey and interview self-report. Samples of users report far
  more use than samples of developers.
- Many primaries were behind bot walls or paywalls and were read at the abstract or
  through another source (§15.2).
- The agent evidence is recent, mostly preprints from 2025–2026, and often from tool
  authors.
- No source compared alternative decompositions before implementation using a
  representation. The trials will be the first evidence on that question (§11.2).

## Findings at a glance

1. **Formal design notations are a minority practice, and views drift.**
   - Informal, selective, short-lived use dominates: 35 of 50 practitioners used no UML,
     UML appears in 4.2% of large repositories, and 96% of open-source architecture
     views are informal.
   - 75% of those views are never updated, 85% of practitioners know their
     descriptions and code disagree, and documentation is "most frequently outdated"
     with "almost no improvement … within a whole decade" (§4.4, §6; M).
2. **A dependency arrow records existence, not obligation.**
   - Tool-computed views record syntactic references or calls, and informal diagrams
     leave the arrow's type unstated.
   - Notations that carry the obligation behind a dependency are argued or formal, and
     untested for comprehension: Parnas's *uses*, Jackson's specification-mediated
     dependences, Shaw's connectors, session types.
   - Implicit obligations cost about five person-years in one integration, and surfaced
     only at integration at Lucent (§2.1; A, R, M).
3. **No single relation exposes entanglement.**
   - Co-change coupling predicts failures and coordination better than syntactic
     coupling, and developers' judgement follows vocabulary, not calls.
   - Event flows are invisible in code: 89.47% of the observability questions studied
     concerned event flow.
   - Domain-derived service cuts left 16.7–32% of code dependencies crossing their
     boundaries, and bounded contexts hid replicated state (§2.2; M, X).
4. **Views that make ownership and coordination explicit exist, but are mostly
   untested.**
   - Create/use matrices, context-map relationships, concept synchronizations,
     choreographies and coordination matrices; the socio-technical studies are the
     strongest evidence.
   - Global scenario views can specify behaviour no set of components realises (§2.3;
     A, T, M).
5. **Credible comparisons of alternatives fix a frame first.**
   - The frames are a change list, a scenario table, a DSM with option value, a design
     space or a state-space size. Diagrams themselves are hard to compare.
   - Practitioners say they compare alternatives, but observed designers satisfice.
     Seeing alternatives together changes judgements, in non-software experiments (§3;
     A, M, X).
6. **Relations between views are the frameworks' weakest part.** 42010's
   correspondence rules have never been studied in use, and the viewpoint sets two
   architects trialled had no consistency rules (§4.1; A, R).
7. **Formal design sketches expose what prose and diagrams omit.**
   - They show interleavings, atomicity, partial failure and global invariants, and are
     used mostly in early design (81%).
   - Their link to code is the weak point: "we don't" know that code implements the
     design, and one team abandoned trace checking after ten weeks (§4.3; R, M).
8. **Only three things resist drift:**
   - a single source with derived views;
   - a mechanical check that fails loudly;
   - stable content with an owner (§4.4; R, M).
9. **Diagrams show no general comprehension advantage over text in design
   descriptions, and their benefit is tied to the task.** Component diagrams helped only
   where their elements mapped onto the question, with no "big picture" benefit (§5.2;
   X).
10. **Readers misjudge what they understand.**
    - Diagrams and fluent LLM explanations raise perceived understanding more than
      actual understanding.
    - Self-rating collapses when people must explain a mechanism and answer a diagnostic
      question, which gives a ready-made test (§5.3; X).
11. **The views that survive adoption have at least one of five properties.** They are
    cheap to make, derived mechanically, executable or in the implementation language,
    small and separately owned, or at a boundary between teams. Structured analysis,
    mandated MDE, ADLs, WS-CDL and flat system models were abandoned or never adopted.
    Modularity reduces the need for views (§6; R, M).
12. **Agents change several of the premises.**
    - Architecture already lives in agent context files as prose and rules, with
      diagrams almost absent, and those files' effect on agents is mixed.
    - Agents trust stale documents, weaken models to pass checks, and read diagram
      relations poorly.
    - Generated views get components right and relations wrong, and how a graph is
      encoded as text changes accuracy greatly.
    - No experiment gives an agent a specific high-level view (§5, §10; X, M, R).
13. **The walk-away check favours text in the repository**, which is also what agents
    read reliably (§8).
14. **The corpus is closest to the evidence in its tables, not its diagrams.**
    - `grove-design`'s guide matches the evidence on captions and source-as-artifact.
      It has no view aimed at entanglement, no frame for comparison, no check on the
      reader's understanding and no link to code.
    - `codebase-design`'s obligation record and this repository's enforcement
      statements are the closest existing forms to what the evidence favours (§9; R).
15. **Ten candidate choices for the method and trials are stated as hypotheses, H1–H10
    (§12).** They include an obligation-typed boundary table, joint comparison in a fixed
    frame, a realisability check for global views, derive-or-declare for every view, text
    encodings for agents, and explanation measured by prediction rather than ratings.

## Coverage map

| Cluster | Traditions and fields searched | Source types | Strongest sources | Gaps |
|---|---|---|---|---|
| Architecture description frameworks | IEEE 1471 / ISO 42010; 4+1; Siemens views; Views and Beyond; Rozanski & Woods; arc42; C4; ADLs; documentation practice; LLM view generation | Standards material, books, practitioner surveys, repository mining, experience reports | Malavolta et al. 2013; Migliorini et al. 2024; Wohlrab et al. 2019; Jongeling et al. 2025; Koning & van Vliet 2006; Robillard & Medvidović 2016 | 42010 text paywalled; Soni et al. 1995 secondary; no C4 comprehension study |
| Diagrams and models in practice | UML and design-model use; sketching and whiteboards; MDE and CASE; agile modelling; architecture documentation; agents and sketches | Interview studies, surveys, mining studies, experiments | Petre 2013; Gorschek et al. 2014; Cherubini et al. 2007; Baltes & Diehl 2014; Hutchinson et al. 2014; Kuhn et al. 2012; Romeo et al. 2025 | Mangano et al. 2015, Petre 2009 and Iivari 1996 inaccessible; search cap reached |
| Structure, dependency and coupling views | Parnas-school documentation; structure charts; MDDs; DSMs and design rules; design rule spaces; co-change; socio-technical congruence; matrix vs node-link; visualisation evaluation; conformance; agents and code graphs | Papers, experiments, mining studies, industrial case studies, docs | Parnas et al. 1985; Sangal et al. 2005; Cataldo et al. 2008, 2009; Bavota et al. 2013; Okoe et al. 2019; Kazman et al. 2015; Nayebi et al. 2019 | Steward 1981, Browning 2001 and Eppinger & Browning 2012 inaccessible; Abuthawabeh et al. 2013 secondary; no obligation-view test |
| Domain, problem and concept views | DDD strategic design and tooling; DDD practice studies; EventStorming and relatives; problem frames and POE; JSP/JSD; concept design; data-ownership matrices; feature models; LLM DDD | Books and references, surveys, action research, experience reports, one user study | Evans 2015; Brandolini 2009; Fritzsch et al. 2019; Braun et al. 2021; De Rosso & Jackson 2016; Wilczynski et al. 2023; Albuquerque et al. and Silva et al. 2026 | No empirical EventStorming study; no independent concept-design evaluation; problem-frames evaluation closed |
| Behaviour, dataflow, event and coordination views | Structured analysis; SADT/IDEF0; statecharts; MSC/LSC; implied scenarios; process models; choreographies and session types; BIP; event-driven visibility; tracing; LLM behaviour models | Retrospectives, formal papers, experiments, mining studies, practitioner essays | DeMarco 2002; Uchitel et al. 2004; Fleming et al. 2010; Mendling et al. 2010; Laigner et al. 2021, 2025; Fowler 2017; Netflix Conductor | Cruz-Lemus et al. 2009 secondary; Glezer et al. 2005 and Otero & Dolado 2004 inaccessible; no choreography comprehension study |
| Formal sketches, contracts and drift | Alloy, TLA+, P, Quint, Event-B in practice; trace validation; reference models; design by contract; API contracts; architecture-as-code; erosion and conformance; multi-view consistency; ADRs; agents and models | Experience reports, reviews, surveys, mining studies, tool docs | Newcombe et al. 2014; Batson & Lamport 2003; Davis et al. 2020; Howard et al. 2025; Bornholt et al. 2021; Bögli et al. 2024; Anthony et al. 2024; Buchgeher et al. 2023 | Knodel & Popescu 2007 and Grieskamp et al. 2011 inaccessible; no comprehension study of formal sketches |
| Comparing alternatives | Classic KWIC and cruise-control comparisons; design spaces; SAAM, ATAM, CBAM; design rationale; decision records; decision-making studies; HCI and decision-science experiments on alternatives; formal sketches as comparators | Papers, technical reports, surveys, observational studies, experiments | Parnas 1972; Garlan & Shaw 1994; Shaw 1995; Kazman et al. 1996; Knodel & Naab 2014; Tang et al. 2010; Hsee 1996; Tohidi et al. 2006 | Buckingham Shum & Hammond 1994 and MacLean et al. 1991 secondary; SPSD 2010 materials inaccessible; no redesign trial |
| Comprehension, explanation and notation theory | Diagram cognition; cognitive dimensions; Physics of Notations; conceptual-modelling comprehension; UML and architecture experiments; layout; illusions of understanding; comprehension measurement; agents reading diagrams and explaining | Theory papers, experiments, reviews | Larkin & Simon 1987; Green & Petre 1996; Arisholm et al. 2006; Heijstek et al. 2011; Haitzer & Zdun 2013; Rozenblit & Keil 2002; Kutar et al. 2002 | Gemino & Wand 2004, Parsons & Cole 2005, Moody 2005 and Störrle 2014 inaccessible; Moody 2009 secondary; no omission-detecting protocol for design views |
| LLM agents and representations | Agent context files; code maps and graphs; graph encoding; LLMs and DSMs; generated architecture views and design models; LLMs with formal models; LLM explanations | Experiments and benchmarks, mining studies, experience reports, reviews | Gloaguen et al. 2026; Khatri 2026; Fatemi et al. 2024; Li et al. 2026; Cheng et al. 2025, 2026; Nam et al. 2024; Vasilopoulos 2026 | No agent-with-view experiment; no software-DSM work; no LLM conformance checking |

**Seeds from sibling surveys.** Earlier surveys handed this subject sources, and each
was read at the primary unless noted.

- **From `decomposition-moves`:**
  - design structure matrices: Steward 1981 and Eppinger & Browning 2012 not accessible, so
    Sangal et al., Sullivan et al., MacCormack et al. and the Cai–Kazman line were used;
  - problem diagrams;
  - feature diagrams;
  - the four KWIC architectures;
  - context maps;
  - `grove-design`'s visual guide;
  - whether dependency views communicate obligations: answered no (§2.1).
- **From `compositional-reasoning`:**
  - interface automata;
  - TLA+ length as a complexity measure, and TLC traces rendered as flow diagrams;
  - BIP interaction models, at abstract level;
  - Chord in Alloy;
  - LLM-generated TLA+;
  - the scope prefixes as obligation ownership (§9.5);
  - Lamport's structured proofs: not pursued, as a proof representation rather than a
    design view.
- **From `existing-system-recomposition`:**
  - reflexion models and maps;
  - Sangal et al.'s DSMs;
  - the horseshoe's three levels (Kazman et al. 1998): read, peripheral;
  - Uber's domain and gateway diagrams (§2.3; Gluck 2020);
  - Grove's preservation baseline (§9.5).

**Deliberately left out.** §15.3 lists what was set aside and why.

## 1. The candidate views

*Consumer: the method design (which views an iteration can produce). This section
says what each family represents. The question sections (§2–§6) and the comparison
table (§7) carry the evidence.*

The leaf names a starting list:

- architecture description and viewpoint frameworks;
- C4-style layered diagrams;
- dependency structure matrices;
- context maps and domain models;
- problem frames;
- concept-based design;
- dataflow and event views;
- lightweight formal models used as design sketches.

The passes found families the list misses. §1.8 lists them.

### 1.1 Architecture description frameworks and viewpoint sets

These frameworks organise a description into several views, each answering some
stakeholders' concerns. They differ in whether they fix the views.

- **IEEE 1471 / ISO/IEC/IEEE 42010** defines what a description must contain:
  - stakeholders, concerns, viewpoints and views;
  - model kinds (renamed view components in 2022);
  - correspondences and correspondence rules between views;
  - rationale, which "records the explanation, justification or reasoning about
    Architecture Decisions that have been made and architectural alternatives not
    chosen".

  It prescribes no viewpoints: "It was a key decision in the original IEEE 1471 to
  leave the viewpoint selection to users of the Standard" (ISO/IEC/IEEE 42010
  website; A).
- **Kruchten's 4+1** has logical, process, development and physical views plus
  scenarios. The process view "captures the concurrency and synchronization aspects of
  the design", and the development view carries team organisation and layering
  (Kruchten 1995; A).
- **The Siemens four views** are conceptual, module interconnection, execution and
  code. They were reportedly derived from views observed in industrial practice (Soni
  et al. 1995; M, secondary via Clements et al. 2010 and Woods 2004).
- **Views and Beyond** documents the relevant views and then "documentation that
  applies to more than one view". Its universal styles include uses, deployment and
  work assignment, and "A bridging element is an element that is common to two views"
  (Clements et al. 2010; A).
- **Rozanski and Woods** define seven viewpoints (context, functional, information,
  concurrency, development, deployment, operational) plus cross-cutting perspectives.
  The information viewpoint names ownership models, and the concurrency viewpoint names
  state management and races (Rozanski & Woods; A).
- **arc42** is a twelve-section template. Its hierarchical building-block view is
  mandatory, with black-box and white-box templates that carry interfaces; runtime and
  deployment views and cross-cutting concepts complete it (arc42; A).
- **C4** has four zoom levels: software system, container, component and code. Dynamic,
  deployment and landscape diagrams are supplementary. It is "designed to (1) make it
  easier for software developers to describe and understand how a software system
  works and (2) to minimise the gap between the software architecture model/description
  and the source code" (C4 model, FAQ; A). It covers static structure only.
- **Architecture description languages** model components, connectors and
  configurations. Without interfaces, "an architectural description becomes but a
  collection of (interconnected) identifiers" (Medvidovic & Taylor 2000; A). ADLs
  support one view (Woods & Hilliard 2005; A).
- **Lightweight code-adjacent descriptions.**
  - A codemap in `ARCHITECTURE.md` gives coarse modules, their relations and the
    architectural invariants, including those "expressed as an absence of something"
    (matklad 2021; A).
  - A design doc gives a system-context diagram and an "Alternatives considered"
    section (Ubl 2020; R).
  - Fairbanks names the model–code gap, since "invariants, constraints, and
    architectural styles" are absent from code (Fairbanks 2010; A).

### 1.2 Structure and dependency views

These views show which parts depend on which. §2.1 shows that they differ most in
what an arrow means.

- **Parnas-school documentation** records three separate structures (Parnas et al.
  1985; Parnas 1979; Heninger 1980; R/A):
  - the module guide, which describes modules by their secrets;
  - the *uses* relation, which records correctness dependence;
  - requirements tables with explicit lists of assumptions and likely changes.
- **Structure charts** classify connections by kind, data or control coupling, "To
  evaluate alternatives for dividing programs into modules" (Stevens et al. 1974; A).
- **Module dependency diagrams** separate implementation parts from specification
  parts; Jackson proposes arrows labelled by the specification they rely on (MIT 6.170
  2005; Jackson 2002a; A).
- **Dependency structure matrices** list elements on both axes and mark dependencies
  in cells.
  - They originate in engineering design (Steward 1981; Eppinger & Browning 2012; not
    read at the primary).
  - Software tools compute them from syntactic references and support layering rules
    (Sangal et al. 2005; R).
  - Baldwin and Clark's design rules, and Cai's constraint networks, give matrices of
    design decisions rather than code (Sullivan et al. 2001; Cai & Sullivan 2006; T).
  - Design rule spaces overlay co-change on structure (Xiao et al. 2014; M).
- **Co-change views** show files that change together, as radial or graph views, from
  version history (D'Ambros et al. 2009; CodeScene; R/A).
- **Reflexion models** compare an engineer's box-and-arrow sketch with an extracted
  source model, through a declarative map (Murphy et al. 1995; R).
- **Socio-technical views** relate dependencies to people.
  - Coordination-requirement matrices are derived from task dependencies and
    assignments (Cataldo et al. 2006; M).
  - Architecture–organisation alignment matrices map design interfaces onto team
    interactions (Sosa et al. 2004; M).
  - Team Topologies draws team types and interaction modes (Skelton & Pais, via Fowler
    2023; A).
- **Visualisations of structure**, such as code cities, hierarchical edge bundles and
  side-by-side comparisons of two decompositions (Wettel et al. 2011; Beck & Diehl
  2010; X/A).

### 1.3 Domain, problem and concept views

These views decompose by domain, problem or purpose rather than by code.

- **Context maps and bounded contexts.**
  - A context map names each model and its boundary. It marks each point of contact
    with one of nine relationship patterns: partnership, shared kernel,
    customer/supplier, conformist, anticorruption layer, open-host service, published
    language, separate ways and big ball of mud (Evans 2015; A).
  - The Bounded Context Canvas records one context's purpose, inbound and outbound
    messages, language, decisions and assumptions (DDD Crew; A).
  - Aggregates mark transactional consistency boundaries (Vernon 2011; A).
- **Event and story views.**
  - EventStorming lays domain events on a timeline with commands, triggers and hot
    spots (Brandolini 2013; A).
  - Event Modeling adds wireframes, read models and a field-level "Completeness Check"
    (Dymitruk 2019; A).
  - Domain Storytelling draws "who (actor) does what (activity) with what (work
    objects) with whom (other actors)" (Hofer & Schwentner; A).
- **Problem frames** describe the machine, the problem domains and their shared
  phenomena, and a requirement with its frame concern (Wirfs-Brock et al. 2006; Zave &
  Jackson 1997; A/T). POE-Δ extends the approach to change problems (Markov et al.
  2025; M).
- **Jackson's structured methods.** JSP detects structure clashes; JSD specifies a
  system as a network of time-ordered processes (Jackson 2001; Cameron 1986; R/A).
- **Concept design.** A concept is a self-contained increment of functionality with a
  purpose and an operational principle. Concepts compose only through synchronizations,
  and a dependency diagram over concepts gives product subsets and an explanation order
  (Jackson 2015, 2022; A).
- **Data-ownership and coupling-criteria views.**
  - IBM's Business Systems Planning uses a process/data-class create/use matrix (IBM
    1978; A).
  - Service Cutter scores sixteen coupling criteria over entities and use cases (Gysel
    & Kölbener 2015; R).
- **Feature models** show user-visible variability; the cross-tree rules live outside
  the diagram (Kang et al. 1990; A).

### 1.4 Behaviour, dataflow, event and coordination views

These views show order, flow and state.

- **Structured analysis.** Data-flow diagrams show a "network of communicating,
  asynchronous processes" (Yourdon 2006; A). SADT/IDEF0 arrows "do not represent flow
  or sequence" but constraints (NIST 1993; A).
- **State views.** Statecharts add hierarchy, concurrency and broadcast communication
  to state diagrams (Harel 1987; A).
- **Interaction and scenario views.**
  - Message sequence charts and sequence diagrams show one scenario each (Xie et al.
    2009; X).
  - Live sequence charts distinguish possible from necessary behaviour (Damm & Harel
    2001; T).
  - Use Case Maps overlay causal paths on component structure "for helping a person to
    visualize, think about, and explain the big picture" (Buhr 1998; A).
- **Process views.** BPMN and similar notations have size and structure guidelines
  with empirical grounding (Mendling et al. 2010; M).
- **Explicit coordination.**
  - Global types and choreographies project to per-participant contracts (Honda et al.
    2008; Montesi 2013; T).
  - Scribble monitors endpoints at run time (Yoshida et al. 2013; R).
  - WS-CDL was a W3C choreography language that never passed Candidate Recommendation
    (W3C 2005; A).
  - BIP layers behaviour, interaction and priority (Basu et al. 2006; T).
  - Interface automata put call-order assumptions into interfaces (de Alfaro & Henzinger
    2001; T).
- **Event-driven and runtime views.**
  - An orchestration blueprint is both the executable flow and its view (Netflix
    Conductor; R).
  - Hohpe proposes an explicit, validated event-composition layer (Hohpe 2006; A).
  - AsyncAPI documents per-application event contracts (AsyncAPI; A).
  - Request tracing recovers runtime call structure (Sigelman et al. 2010; R).

### 1.5 Lightweight formal models used as design sketches

- **Alloy** gives relational models with instance generation; "Alloy is not for
  describing dynamic interactions between objects" (Jackson 2002b, 2019; A).
- **TLA+ and PlusCal** give state machines with invariants and model checking.
  Engineers used them as "a "what if …" tool for designs" (Newcombe et al. 2014; R).
  At Intel, the length of a TLA+ specification and the size of its state space served
  as design-complexity measures (Batson & Lamport 2003; R).
- **P** gives communicating state machines, chosen at AWS as "a mental model familiar to
  Amazon's developer population" (Brooker & Desai 2025; R).
- **Quint** gives executable specifications, used by its vendor between English and
  code (Moreira 2025; R, vendor).
- **Event-B.** ClearSy's successful form is a "collection of separate models", each
  "readable and understandable by a non-expert" (Lecomte et al. 2017; R).
- **Reference models in the implementation language**, reused as mocks, kept S3's
  models current (Bornholt et al. 2021; R).

### 1.6 Decision and alternative representations

- **Decision records.** Nygard's ADR records "a set of forces and a single decision";
  MADR adds considered options (Nygard 2011; MADR; A).
- **Design rationale notations** (QOC, IBIS, gIBIS) make questions, options and
  criteria explicit (MacLean et al. 1991; Conklin & Begeman 1988; A, secondary or
  abstract).
- **Design spaces** set out dimensions of choice, with each design a point in them (Lane
  1990; Shaw & Petre 2024; M/A).
- **Scenario tables and utility trees** from SAAM and ATAM, and cost–benefit plots from
  CBAM (Kazman et al. 1996, 2000; Asundi et al. 2001; R/A).

### 1.7 Tabular obligation and ownership representations

The corpus and this repository mostly represent composition as tables, not diagrams
(§9):

- `codebase-design`'s record of caller obligation against entangled concerns;
- `simplify-project`'s preservation ledger;
- this repository's documentation-ownership table, context-map collision table and
  preservation baseline.

The literature analogues are the A-7E assumption lists and function tables (Heninger
1980; R) and the create/use matrix (IBM 1978; A).

### 1.8 Methods the leaf's list missed

The passes found these families outside the starting list:

- **Documentation of modules by secret.** The module guide and the uses relation
  (§1.2).
- **Ownership and coordination matrices.** Create/use matrices and socio-technical
  coordination requirements (§1.2–1.3).
- **Explicit coordination notations.** Choreographies, session types, BIP and
  interface automata (§1.4).
- **Evolution views.** Co-change and reflexion views (§1.2).
- **Problem-side decomposition diagnostics.** JSP structure clashes and POE-Δ tangles
  (§1.3).
- **Decision and design-space representations** (§1.6).
- **Agent context files.** `AGENTS.md`, `CLAUDE.md` and Cursor rules are a new genre of
  architecture description, written for machine readers.
  - Architecture appears in 67.7% of 2,303 files (Chatlatanagulchai et al. 2025; M).
  - It appears in 72.6% of 328 `CLAUDE.md` files, with Mermaid diagrams in "only two
    instances" (Santos et al. 2025; M).
- **Agent-facing code maps.** Aider's repository map ranks symbols over the file
  dependency graph (Gauthier 2023; A). RepoGraph and LocAgent give agents graph views
  of code (Ouyang et al. 2025; Chen et al. 2025; X).

Wardley maps were not searched. Enterprise-architecture notations appear only
through one bank survey, where "ArchiMate was reported as the most commonly used
notation" (Gebreweld 2022; M). §15 records both.

## 2. Exposing entanglement

*Consumers: the method design (which view an iteration produces to find the next
entanglement) and the trials (which views each redesign exercises).*

The leaf asks which views make hidden coupling, shared state, coordination and
ownership visible, and which hide them. `codebase-design` defines entanglement as
"concerns joined so that reasoning about one requires the others". The sources below
show that a view exposes only the relations it draws. They also show that the
relation most views draw is the one that matters least.

### 2.1 What a dependency arrow records

**Computed dependency views record that a dependency exists, and little more.**

- Lattix's matrices use "a standard notion of dependency, in which a module A depends
  on a module B if there are explicit references in A to syntactic elements of B"
  (Sangal et al. 2005; R, tool authors).
- MacCormack et al. note that "function calls are only one important type of
  dependency that exists in a software design" (MacCormack et al. 2006; M).
- The SEI's modifiability report observes that "in UML, a dependence either exists or
  does not exist" and that "There is no concept of the strength of a dependence in
  UML" (Bachmann et al. 2007; A).

**Informal diagrams leave even the kind of relation unstated.**

- At Microsoft, "Boxes-and-arrows diagrams were by far the most common", and "Often
  the type of relationship represented by an arrow was not explicitly stated, even when
  multiple types of relationships were present" (Cherubini et al. 2007; M).
- Kruchten asked of such diagrams: "Are the arrows representing compilation
  dependencies? Or control flows? Or data flows? Usually it is a bit of everything"
  (Kruchten 1995; A).
- Among 14.2k open-source architecture views, explicit ports or interfaces appear in
  8%, and connectors are control flow (28%), communication (27%) and data flow (25%)
  far more often than dependencies (12%) (Migliorini et al. 2024; M).
- Views and Beyond calls "The ubiquitous box-and-line diagrams that people always draw
  on whiteboards … one of the greatest sources of ambiguity in architecture
  documentation" (Clements et al. 2010; A).

**Notations that carry the obligation behind an arrow exist, and are argued rather than
tested.**

- Parnas defines *uses* by correctness, not invocation: "A uses B if correct execution
  of B may be necessary for A to complete the task described in its specification". It
  follows that "to decide whether A uses B or not, one must examine both the
  implementation and the specification of A", and that "A program A may use B even
  though it never invokes it" (Parnas 1979; A).
- Jackson's specification-mediated dependences record "not only the existence of a
  dependence … but also its quality". His reason is that "a dependence of A on B does
  not indicate which properties of B are actually used by A, one cannot tell what
  properties of B should be preserved in a module that replaces it" (Jackson 2002a; A).
  The MIT course built on it states the rule plainly: "Each arc incurs an obligation.
  The writer of A must check that it will work if it is assembled with a part that
  satisfies the specification S" (MIT 6.170 2005; A).
- Shaw argued that connectors deserve first-class status because "The ordering and
  state consistency requirements among a coherent set of calls are usually implicit.
  This is almost inevitable, for there is no logical place to state them" (Shaw 1994;
  A).
- Interface automata put call-order assumptions and guarantees into the interface
  itself, and multiparty session types project a global protocol onto a local type per
  participant (de Alfaro & Henzinger 2001; Honda et al. 2008; T).
- C4's notation asks that "Every line should be labelled … Try to be as specific as
  possible with the label, ideally avoiding single words like, "Uses"" (C4 model,
  Notation; A). The label is free text; it does not ask for assumptions or invariants.

**The cost of leaving obligations implicit is documented in the field.**

- Building one system from four reused parts took "approximately 5 person-years",
  because "Each component makes assumptions about the structure of the environment in
  which it is to operate. Most if not all of these assumptions are implicit" (Garlan et
  al. 1995; R). Fourteen years later the authors found architectural documentation
  "impoverished at best" (Garlan et al. 2009; A).
- At Lucent, "the interface specifications lacked many essential details, such as
  message type, return types, and assumptions about performance", and divergent
  assumptions surfaced only at integration (Herbsleb & Grinter 1999; M).
- An API "is necessarily incomplete", and the isolation it provides left teams unaware
  "that they shared this dependency" (de Souza et al. 2004; M).

**Inference.** The sources define an arrow in at least six incompatible ways:

- a syntactic reference (Sangal et al. 2005);
- a correctness dependence (Parnas 1979);
- a specification-mediated assumption (Jackson 2002a);
- a probability of change propagation (Bachmann et al. 2007);
- co-change in history (Gall et al. 1998);
- change compensation between design decisions (Cai & Sullivan 2006).

A view that does not declare which relation it draws cannot be read for entanglement.
No study was found that tests whether obligation-labelled views improve comprehension,
change-impact accuracy or design quality over existence-only views (§15). The
existence of the arrow is also what the one code-level comparison could not
distinguish: Parnas notes that "A system built according to decomposition 1 could
conceivably be identical after assembly to one built according to decomposition 2"
(Parnas 1972; A).

### 2.2 Which relation reveals the coupling that matters

**Static structure is the relation most tools draw and the weakest predictor of the
coupling that hurts.**

- Logical (co-change) coupling reveals dependencies that "are not written down either
  in documentation or in the code. The software engineer just "knows"" (Gall et al.
  1998; M). Co-change mining finds couplings across languages and into documentation
  that program analysis cannot (Zimmermann et al. 2005; M).
- In two firms over eight years, "the logical dependencies explained most of the
  variance in fault proneness, while workflow dependencies had more impact than
  syntactic dependencies". Syntactic views also over-weight stable libraries, and a
  call graph "would fail to relate the interdependent modules" of a publish–subscribe
  system (Cataldo et al. 2009; M).
- For coordination, "Call and data dependencies appear to have far less impact than
  logical dependencies"; matching coordination to those needs cut resolution time by
  about 32% (Cataldo et al. 2008; M).
- Developers' own judgement of coupling matched semantic (vocabulary) coupling best,
  while "the structural measure seems to be completely out of sync with developers'
  perception of low coupling" (Bavota et al. 2013; M).
- Across 16 projects, several coupling concepts shape package structure and "none of
  them dominates" (Beck & Diehl 2011; M).

**Runtime and event coupling is invisible in the code, and often in configuration.**

- At Google, "Because dependencies between jobs change dynamically, it is not possible
  to infer all inter-service dependencies through configuration information alone"
  (Sigelman et al. 2010; R).
- With event notification, "it can be hard to see such a flow as it's not explicit in
  any program text. Often the only way to figure out this flow is from monitoring a live
  system" (Fowler 2017; A). The coupling is not removed: "the same basic coupling exists
  in Event Collaboration, it's just that the interfaces have changed from request calls
  to events" (Fowler 2006; A).
- Netflix left peer-to-peer choreography because "Process flows are "embedded" within
  the code of multiple application", with "tight coupling and assumptions around
  input/output, SLAs etc" and "Almost no way to systematically answer "How much are we
  done with process X"?" (Netflix Conductor documentation; R).
- In 628 analysed Stack Overflow questions, "Observing the event flow appear
  significantly in Observability challenges (89.47%)", and tracing tools "do not
  natively support tracking application-generated events" (Laigner et al. 2025; M).

**Combining structure with history exposes "shared secrets", but the evidence comes
from the tools' authors.** The Cai–Kazman group reports that files which change
together "but they lack syntactical or architectural relationships" often reveal
"unencapsulated assumptions" (Xiao et al. 2014; M). In one industrial case, only 13 of
729 file pairs had structural relations, yet they "changed together very often"
(Kazman et al. 2015; R). All of this work is by the tools' own authors.

**Domain-derived and requirements-derived decompositions hide code coupling.**

- Bounded contexts can hide replicated state: objects "modeled individually in
  different bounded contexts … still represent the same real-world concept and are
  therefore kind of replicated at the application level" (Braun et al. 2021; M).
- Service cuts that an LLM derived from requirements matched reference services
  closely, yet 32.0% and 16.7% of the code's static dependencies crossed the proposed
  boundaries in the two systems; "semantic quality does not necessarily imply
  structural feasibility" (Albuquerque et al. 2026; Silva et al. 2026; X).

**Inference.** No single relation exposes entanglement. The evidence favours
overlaying several relations:

- static structure, for layering and cycles;
- co-change history, for the knowledge that code does not state;
- runtime and event flow, for coordination;
- data creation and use, for shared state;
- team assignment, for coordination between owners.

A new design has no history and no runtime, so the history and runtime overlays are
unavailable in initial design (§12, H3).

### 2.3 Views that make shared state, ownership and coordination explicit

**Shared state and data ownership.**

- IBM's Business Systems Planning groups a process/data-class matrix so that "all
  'creates' [are] grouped diagonally". Boxes then "represent logical subsystem
  groupings with responsibility for creating and maintaining specific related classes
  of data", and a use that falls outside a box becomes a data flow between systems
  (IBM 1978; A). Field evidence on the strategic data planning these matrices served
  found "more evidence of problems than of success" (Goodhue et al. 1992; M, abstract
  only).
- Rozanski and Woods's information viewpoint names "information ownership models" and
  the pitfall of "unavoidable multiple updaters" (Rozanski & Woods; A).
- Vernon defines the aggregate as a "transactional consistency boundary" and treats a
  use case that must update several aggregates as a sign that "your team has missed an
  invariant" (Vernon 2011; A).
- Service Cutter's sixteen coupling criteria include shared owner and consistency
  constraints, scored over entities and use cases (Gysel & Kölbener 2015; R, tool
  authors).
- Jackson's dependence diagrams explicitly omit "those due to sharing" (Jackson 2002a;
  A), and the 6.170 lecture shows the sparsest diagram hiding a global set anywhere in
  the code (MIT 6.170 2005; A).

**Coordination and ordering.**

- Sequence diagrams depict "only a single scenario", and synchronisation logic is
  "delocalized" and "tangled with the "business logic"" (Xie et al. 2009; X).
- Scenario views can specify what components cannot realise. A set of components that
  each follow the scenarios may compose into behaviour nobody specified, because of "a
  mismatch between the behavioral and architectural aspects of scenario-based
  specifications" (Uchitel et al. 2004; T, abstract).
- Choreographies and global types make coordination explicit and project it to each
  participant (Honda et al. 2008; Montesi 2013; T). BIP separates behaviour,
  interaction and priority into distinct layers (Basu et al. 2006; T). None has a
  comprehension study (§15).
- Hohpe argues that event composition "should be viewed as an additional layer of the
  overall system architecture", with checks for unmatched subscriptions and cycles,
  instead of living in "cryptic configuration files" (Hohpe 2006; A).
- Concept design forbids calls between concepts and routes every interaction through
  explicit synchronizations. Its authors report the cost: "the extreme granularity of
  synchronizations, and the fragmentation of the conditions under which an action is
  invoked, made it harder to understand the full context of a series of actions at a
  glance" (Meng & Jackson 2025; R).

**Ownership between teams.**

- Conway's thesis is that designs copy "the communication structures of these
  organizations" (Conway 1968; A). Coordination requirements derived from co-change
  were "highly volatile, and frequently extended beyond team boundaries" (Cataldo et al.
  2006; M). Mirroring is "a prevalent pattern but not universal", and open
  collaborative projects did not support it (Colfer & Baldwin 2016; M, abstract).
- Context maps record "levels of influence" between teams and models, and pattern
  choice is often not a choice: "organization structure will impose patterns" (Evans
  2015; Brandolini 2009; A).
- At Palantir, "concepts often get stuck in the seams between separate development
  teams, and ossify and decay because no one team has the agency to make changes
  unilaterally" (Wilczynski et al. 2023; R).
- At Microsoft, cross-team design documents define the "moat" and are "significantly
  more likely to be kept up-to-date", 61% against 51% (LaToza et al. 2006; M).
- Uber grouped about 2,200 microservices into about 70 domains behind gateways. Its
  layer view is also a dependency rule: "Layer design answers the question of "what
  service can call what other service?"". A gateway exposes "Only the interfaces – RPC
  APIs, messaging events and queries" to other domains (Gluck 2020; R). The view
  replaced a flat service graph in which "Understanding dependencies between services
  can become quite difficult" (Gluck 2020; R).
- This repository's context map states, for each relationship, what enforces it: one
  dependency "is **not install-enforced**", and one vocabulary boundary "is **not
  compiler-enforced** and cannot be" (`CONTEXT-MAP.md`; R, §9.5).

**Evidence strength.** The ownership and coordination views are mostly advocacy or
own-tool reports. The socio-technical studies (Cataldo et al. 2006, 2008, 2009) are the
strongest empirical evidence that a coordination view predicts outcomes.

### 2.4 Views that hide entanglement

The sources record specific ways views hide coupling:

- **Hub-and-spoke messaging.** Drawing a message bus as one box "tends to obscure the
  real story, where a degree of coupling may exist between the message producers and
  consumers" (C4 model, Queues and topics; A).
- **Links pruned for readability.** In three edge–cloud projects "Many connections
  were defined in the model and subsequently excluded from the views to improve
  readability", and security, a cross-cutting concern, was never drawn (Grabis &
  Kampars 2025; R).
- **Layout carrying unwritten semantics.** At Grundfos, some meaning was "implicitly
  captured by, e.g., positioning components close to each other or aligned to indicate
  local groupings or dependencies cross layers" (Jongeling et al. 2025; M).
- **Hierarchy.** Nesting trades abstraction against fragmentation; for small models
  "hierarchy may have no [10] or even a negative impact [9]" (Zugal et al. 2015; A,
  summarising experiments).
- **Isolation.** API isolation hid shared dependencies between teams (de Souza et al.
  2004; M), and bounded contexts hid replicated concepts (Braun et al. 2021; M).
- **Static scope.** C4 covers "static structures" only (C4 model, FAQ; A), and flow
  views omit data ownership (Yourdon 2006; A).

### 2.5 Entanglement in the problem, not the design

Some sources locate entanglement in the problem itself. A view of the problem can
then show that a split is impossible or that one is forced.

- **Problem tangles.** Describing a change problem as domains and shared phenomena
  identified "deeply intertwined domains which prevented the application of
  divide-and-conquer solution strategies in favour of solution co-design" (Markov et
  al. 2025; M, framework authors).
- **Structure clashes.** In JSP, a clash between input and output structures is
  "immediately recognisable by difficulty in completing a part of the JSP design
  procedure", and the method mandates decomposing "into two or more programs
  communicating by intermediate data structures" (Jackson 2001; R).
- **Shared phenomena and control.** Zave and Jackson require identifying "which actions
  are controlled by the environment, which actions are controlled by the machine, and
  which actions of the environment are shared with the machine" (Zave & Jackson 1997;
  T).
- **Overloaded concepts.** A concept that serves two purposes is entangled at the level
  of function. Jackson's criteria forbid it ("No overloading: a concept should not
  attempt to serve two distinct purposes"), and the Gitless redesign tested the idea
  on Git (Jackson 2015; De Rosso & Jackson 2016; A, X).
- **Assumptions.** Listing "possible changes and fundamental assumptions" side by side
  exposed misunderstandings; maintainers rejected all but four of the assumptions
  (Heninger 1980; R).

### Agent lens

**Premises that depend on human developers.**

- Working memory: "I can picture the relationships between up to 3 classes at once"
  (Gorschek et al. 2014; M).
- The cost of drawing and redrawing views by hand (Migliorini et al. 2024; M).
- Mirroring as a way to conserve "scarce cognitive resources" (Colfer & Baldwin 2016;
  M, abstract).
- The "just knows" of tacit coupling knowledge (Gall et al. 1998; M).

**Evidence about agents.**

- LLMs "struggle with key challenges in large-scale software development, such as
  dependency parsing, function call inference" (Du et al. 2025; X).
- In generated architecture views "component identification is substantially stronger
  than edge recovery, and edge hallucination is the dominant structural failure mode"
  (Li et al. 2026; X).
- Vision models answer relation questions about class diagrams worst, and "tend to
  hallucinate answers that sound plausible" rather than say "no" (Naboichenko & Peinl
  2026; X).
- When an LLM modularised a DSM with element names visible, it "applies engineering
  intuitions about functional grouping that are intuitively reasonable but diverge from
  the structural optimum" (Jiang & Luo 2026; X).
- An LLM proposing bounded contexts "sometimes failed to consider the practical
  dependencies and tight coupling that shape real-world architectures" (Eisenreich et
  al. 2026; R).
- Code produced by more capable models was "increasingly bloated and coupled" (Zhu et
  al. 2026; X).

**Hypotheses.**

- Agents can compute the multi-relation overlay of §2.2 cheaply and on demand, which
  removes the drawing-cost premise. What they read reliably is components, not
  relations, so the overlay should be computed by tools and handed to the agent as
  data rather than inferred by the agent.
- Mirroring's rationale is human cognitive economy. Whether agent teams mirror
  anything, and what "ownership" means when an agent session owns a component for one
  task, is untested.

## 3. Comparing alternative decompositions

*Consumers: the method design (how an iteration puts candidate changes side by side)
and the evaluation design (how a trial shows why one decomposition was chosen).
`design-iteration` owns the redesign loop itself; this section covers the
representations used to compare.*

### 3.1 Every credible comparison fixes a common frame first

The classic side-by-side comparisons do not compare one diagram with another. Each
first fixes a frame that both alternatives are measured in.

- **A list of likely changes.** Parnas compares two decompositions of KWIC by asking
  which modules each of five likely changes touches: "By looking at these changes we
  can see the differences between the two modularizations", and "For the first
  decomposition the second change would result in changes in every module!" (Parnas
  1972; A).
- **A criteria table.** Garlan and Shaw compare four KWIC architectures by
  "tabulating their ability to address the design considerations", and warn that a
  detailed comparison would need the system's intended use (Garlan & Shaw 1994; A).
- **A scenario table.** SAAM "was originally developed to enable comparison of
  competing architectural solutions". A tabular summary "provides an easy way to
  determine which architecture better supports a collection of scenarios", and
  "scenario interaction" (several scenarios hitting one component) flags low cohesion
  (Kazman et al. 1996; R, method developers).
- **A dependency matrix with a value model.** Sullivan et al. distinguished Parnas's
  two designs with DSMs only after adding environment parameters: "Basic DSM's alone
  are thus insufficient to represent Parnas's idea" (Sullivan et al. 2001; T).
- **A design space.** In Lane's design space, "A specific system design corresponds to
  a point in the design space"; rules derived from it predicted six systems' structure
  with "moderate to substantial" agreement (Lane 1990; M). Shaw and
  Petre used a design space to compare three professional teams' designs with a
  commercial product (Shaw & Petre 2024; A).
- **A complexity proxy from a model.** Intel engineers "would consider adopting only
  those optimizations that did not appreciably expand the state space" of the TLA+
  model (Batson & Lamport 2003; R).
- **Counterexamples per alternative.** Jackson and Damon checked several candidate
  designs of one word-processor operation against one property: "a variety of design
  alternatives all lead to violations of a simple and reasonable property" (Jackson &
  Damon 1996; R, tool authors).

**Inference.** The frame, not the picture, carries the comparison. A change list, a
scenario set, an obligation list or a property is a representation both alternatives
can be scored against. A diagram of each alternative supplies the thing being scored.
Practitioners report that diagrams themselves are hard to compare: "it's harder to
compare two diagrams" (Yatani et al. 2009; M). Visual model diffs left General Motors
engineers "going blind", so they fell back to textual diffs and screenshots (Kuhn et
al. 2012; M).

### 3.2 What comparisons revealed

- **Alternatives answer different problems.** Eleven published cruise-control designs
  "actually produced a wide range of solutions to somewhat different problems". The
  style "leads the designer to view the world", and only three designs noticed that the
  controller cannot slow the car (Shaw 1995; M/A).
- **Each alternative uses several models.** "Even when the design is declared to be of a
  particular style, the designer usually appeals to two or three different design
  representations or models", and "Multiple views used in many different combinations
  exacerbate consistency problems—especially when the views use different
  decompositions at the same level" (Shaw 1995; M/A).
- **Rejected designs failed on interaction.** Tektronix's successive oscilloscope
  architectures were rejected for concrete interaction failures. The layered model
  failed because "the boundaries of abstraction enforced by the layers conflicted with
  the needs for interaction between the various functions" (Garlan & Shaw 1994; A).
- **Scenario evaluation drifted from comparing to finding risk.** ATAM evaluates one
  architecture's decisions against quality scenarios. It does not compare competing
  whole architectures, and "We do not do extensive formal modeling in an ATAM"
  (Kazman et al. 2000; A). Across 18 evaluations, risks of omission outnumbered risks
  of commission two to one (Bass et al. 2007; M, method authors).
- **Stakeholder judgement is coarse.** ATAM limits priorities to High, Medium and Low
  because "the stakeholders cannot reliably and repeatably make finer distinctions"
  (Kazman et al. 2000; A). CBAM found "large variations in the elicited values" when
  scoring architectural strategies (Asundi et al. 2001; R).
- **Retrospective structural comparisons work on code that exists.** Propagation cost
  compared two versions of Mozilla, dropping "from 17.35% to 2.78%" after a redesign
  (MacCormack et al. 2006; M). Decoupling Level separated three student submissions of
  one assignment: "The three DSMs revealed drastically different designs for the same
  project" (Mo et al. 2016; M, tool authors).
- **Domain-level comparisons are thin and author-run.** Vernon argues one large
  aggregate against four small ones (Vernon 2011; A). A DDD decomposition scored better
  on coupling metrics than finer and coarser variants of itself, in two cases (Vural &
  Koyuncu 2021; X). Context Mapper keeps AS_IS and TO_BE maps side by side
  (Kapferer & Zimmermann 2020; A, tool authors).

### 3.3 What designers actually do

Surveys say architects compare alternatives. Observation says they mostly satisfice.

- 80.3% of surveyed architects consider alternatives often or always, yet 36% "do not
  document discarded decisions", and lack of time or budget (60.5%) is the main reason
  (Tang et al. 2006; M).
- 74% "usually search for alternative design options", but only 46% do so "if they
  already have a suitable solution in mind", and 68% prefer well-known solutions (van
  Heesch & Avgeriou 2011; M).
- In three companies, "none of the software teams use a systematic approach to make
  architecture decisions", and two of ten teams took the first satisfactory choice
  (Dasanayake et al. 2015; M).
- Observed professional pairs generated many options but "did not explicitly ask "What
  other design options may we have?"" (Tang et al. 2010; M).
- In review meetings whose method forbade design, 21% of the time went to elaborating
  alternatives, and those alternatives "are not included in the documents that store
  the results of the meeting" (d'Astous et al. 2004; M).
- Industrial architecture evaluations ran 20–80 person-days each. They selected one
  candidate among alternatives in only five of more than fifty, and "In none of our
  projects were formal architecture description languages used" (Knodel & Naab 2014;
  R).

Decision-record formats disagree on whether alternatives belong in the record. Nygard's
ADR records "a set of forces and a single decision" (Nygard 2011; A). MADR adds
"Considered Options", pros and cons per option, and a "Confirmation" section naming how
compliance will be checked (MADR; A). Rationale notations such as QOC make options
explicit. A review found "evidence that using an argumentative notation augments the
reasoning of those who use it" and "also evidence that using such a notation impedes
reasoning", with "extra demands" on the user (Buckingham Shum & Hammond 1994; M,
secondary via d'Astous et al. 2004).

### 3.4 Evidence that showing several alternatives changes judgement

The controlled evidence comes from HCI and decision science, with novices and
non-software artifacts.

- Users shown a single design "give significantly higher ratings and were more
  reluctant to criticize than when presented with the same design in a group of
  three". Multiple designs did not, however, draw more constructive suggestions
  (Tohidi et al. 2006; X, n = 48).
- Creating several prototypes before feedback beat one-at-a-time iteration on outcome
  and divergence (Dow et al. 2010; X, n = 33). Sharing several designs with a partner
  "improved outcome, exploration, sharing, and group rapport" (Dow et al. 2011; X,
  n = 84).
- Preferences reverse between side-by-side and separate evaluation when an attribute
  is hard to judge alone: "separate evaluation is determined primarily by the
  easy-to-evaluate attribute", while joint evaluation also weighs the hard one (Hsee
  1996; X).
- Prompting designers to generate options changes their reasoning. A debiasing workshop
  raised use of the multiple-options technique from 1.75 to 3.81 per participant and
  cut anchoring (Borowa et al. 2025; X). Reminder cards found "no significant
  difference" in option generation, though card teams found more options (Tang et al.
  2018; X).

**Inference.** For a human reviewer, evaluability matters most. Coupling cost,
obligation count and verification burden are hard to judge for one design seen alone
and easier beside another. So the evidence favours presenting candidate decompositions
jointly, in one frame, rather than one at a time. This is transferred from non-software
studies and is a hypothesis for the trials (§12, H2).

### 3.5 Models as comparison instruments

Formal sketches have been used to choose, with caveats.

- TLA+ and TLC gave Intel "robust and impartial input to the evaluation" of
  complexity (Batson & Lamport 2003; R).
- Zave warns that "lightweight modeling does not answer any of the questions posed by
  these trade-offs", though it "can help create an environment in which both
  experiments and verification contribute to answering them" (Zave 2012; R).
- BIP's authors claim that one framework "allows the maintenance of the overall
  coherency and correctness by comparing different architectural solutions" (Basu et
  al. 2011; T, abstract).

No source compared alternative *decompositions* with formal models side by side. The
comparisons found are of single-design variants and optimisations (§15).

### Agent lens

**Premises that depend on human developers.**

- Option search is "effort-intensive", and "Unfamiliar alternatives require substantial
  effort to reflect on and analyze" (van Heesch & Avgeriou 2011; M).
- Designers become attached to a first solution (Borowa et al. 2025; X).
- Humans resist criticising a single design in front of its designer (Tohidi et al.
  2006; X).

Each premise concerns the effort or the social cost of producing and judging options.
An agent changes the first two. Generating several complete candidate decompositions,
with their change tables and dependency matrices, is cheap for an agent.

**Evidence about agents.**

- LLMs draft the decision of an ADR from its context, "although they fall short of
  human-level performance" (Dhar et al. 2024; X). Giving the few preceding records
  helps most (Gupta et al. 2026; X).
- How an LLM is prompted, more than which model, set the granularity and coupling of the
  service decompositions it proposed (Pereira et al. 2026; X).
- An LLM refined recovered architectures toward ground truth (Zhang et al. 2026; X, own
  tool).

No source was found in which an agent generated or compared alternative decompositions
for a human to choose between (§15).

**Hypothesis.** When candidates are cheap, the scarce resource moves to the frame and
the judge. Someone must still choose the change scenarios, obligations and properties
against which candidates are scored, and the human must judge candidates jointly. The
trials should test whether agent-generated candidate sets, scored in a fixed frame,
change the human's choice compared with a single agent-proposed design.

## 4. Contracts, detailed models, omissions and drift

*Consumers: the method design (how a high-level view connects to component
interfaces and to models, and how the method keeps them in step) and the trials (what
a view is checked against).*

### 4.1 How the frameworks relate views to one another

The architecture frameworks prescribe several views. How the views relate is the part
they leave weakest.

- The first edition of IEEE 1471 required only that known inconsistencies be recorded,
  because "there was no well-established practice to be codified for expressing
  consistency or other dependencies between views" (Emery & Hilliard 2009; A).
- The 2011 revision added correspondences and correspondence rules "to express and
  enforce architecture relations such as composition, refinement, consistency,
  traceability, dependency, constraint and obligation" (ISO/IEC/IEEE 42010 website; A).
  No study of practitioners writing or checking correspondence rules was found (§15).
- A literature study found "research on relations between views is fragmented"
  (Boucké et al. 2008; A). Two architects who trialled four viewpoint sets found no
  cross-viewpoint consistency rules in any of them, and "even a simple set of rules
  helps architects to keep their views consistent" (Woods 2004; R).
- Kruchten's views are "not fully orthogonal or independent", and "the larger the
  project, the greater the distance between these views" (Kruchten 1995; A).
- The ViewPoints framework goes the other way and makes "Tolerating inconsistency"
  fundamental. Inconsistencies are detected at chosen points and "may not require
  immediate resolution" (Nuseibeh et al. 1994; A, proof of concept).
- Reviewers who switched rapidly between a data-flow diagram and an entity-relationship
  diagram found defects most effectively (Hungerford et al. 2004; M, abstract, n = 12).
  Understanding a system shown in several diagrams improves with explicit visual cues
  linking related elements (Kim et al. 2000; X, abstract).

### 4.2 How views connect to component contracts

A high-level view connects to interfaces in one of four ways in the sources.

- **The view is the interface's container.** The A-7E module guide describes each
  module by its secret, and its authors found it "remarkably stable"; "When we tried to
  work without the guide numerous problems slipped between the cracks and
  responsibilities ended up either in two modules or in none" (Parnas et al. 1985; R).
  arc42's black-box template carries each building block's interfaces, with the tip
  "Explain the mapping of source-code to building blocks!" (arc42; A).
- **The view generates the contract.** Context Mapper generates API contracts from
  context-map relationships and exposed aggregates (Kapferer & Zimmermann 2020; A).
  Smithy generates code and documentation from one model (Smithy documentation; A).
  Session types project a global protocol to a local type against which each
  participant's code is checked (Honda et al. 2008; T). Scribble checks endpoints at
  run time instead, because static session typing was infeasible in "mainstream
  engineering languages like Java and Python" (Yoshida et al. 2013; R).
- **The contract lives in the code and the view is extracted from it.** In design by
  contract, documentation "is the more abstract part of that code and can be extracted
  by computer tools" (Meyer 1992; A). In projects that use them, contracts change far
  less often than the code they describe (Estler et al. 2014; M, co-authored by the
  method's designer). Consumer-driven contracts do not reduce coupling, but they
  "excavate and put on display some of those residual, "hidden" couplings" (Robinson
  2006; A).
- **The contract is left to a separate decision.** Mapping a domain model to an API
  involves six decisions with 27 options. Deriving the contract directly from the model
  couples clients to "the faster evolving domain concept" (Singjai et al. 2021; M).

**What views omit about interfaces.** Interfaces are what most often changes between
design and code:

- "The top five aspects that change from the whiteboard to implementation are:
  interface of major components in the architecture; implementation details; …"
  (de Almeida et al. 2022; M).
- The first inconsistency type practitioners report is "Interface specifications and
  implementation: Interfaces are implemented differently from their specification"
  (Wohlrab et al. 2019; M).
- Google's design docs deliberately leave formal interface definitions out, as these
  "are often verbose, contain unnecessary detail and quickly get out of date" (Ubl
  2020; R).

### 4.3 How views connect to formal and executable models

Formal sketches are used mostly early, for design and explanation:

- In a review of industrial TLA+ reports, "TLA+ was mostly used during early design
  (81%), followed by debugging (44%), and implementation (38%)" (Bögli et al. 2024; M).
- At AWS, engineers wrote "a conventional prose design document, then incrementally
  refin[ed] parts of it into PlusCal or TLA+", which "Often … gives important insights
  without ever going as far as a full specification or model checking" (Newcombe et al.
  2014; R).

They expose what prose and diagrams omit:

- Conventional design documents "omit critical aspects such as partial failure or the
  granularity of concurrency (i.e. which constructs are assumed to be atomic)" (Newcombe
  et al. 2014; R).
- A roughly 100-line Alloy model showed that no published version of the Chord
  protocol was correct (Zave 2012; R).
- Alloy's generated instances "invariably expose basic misunderstandings, not only about
  what's being modeled but also about which properties matter" (Jackson 2019; A).

Batson and Lamport draw a conclusion that bears directly on this grove: "We can't
understand a formula by studying its subexpressions in isolation. And we can't
understand a system by studying its components in isolation" (Batson & Lamport 2003;
R). This is in tension with component-by-component views (§13).

**Each sketch omits by design.**

- "A specification is an abstraction. It describes some aspects of the system and
  ignores others", and an abstraction may define "an interface between the processor
  and the memory that doesn't exist in the actual system design" (Lamport 2002; A).
- "Alloy is not for describing dynamic interactions between objects, nor for describing
  syntactic structure in an implementation, such as the class hierarchy and packaging"
  (Jackson 2002b; A).
- In Alloy, "it is easiest to model distributed communication by means of shared
  state", and the corrected Chord specification states the implementation obligations
  that this abstraction imposes (Zave 2012, 2017; R).
- Models over-constrained by accident "can silently fool you into thinking that the
  design is correct" (Newcombe 2011; R).

**The link from model to code is the weak point.**

- "How do we know that the executable code correctly implements the verified design?
  The answer is that we don't" (Newcombe et al. 2014; R).
- MongoDB abandoned model-based trace checking "after 10 weeks of engineering effort".
  The documentation specification had to change in 252 of its 345 lines to fit the
  code, and "There appears to be a conflict between writing a specification for
  documenting and model-checking a design, and writing one that can be trace-checked"
  (Davis et al. 2020; R).
- The industrial TLA+ review found synchronisation between models and implementations
  "only marginally addressed" (Bögli et al. 2024; M).
- This repository's own campaigns reached the same finding: "Nothing checks that the
  code matches the model" (`model-led-development`; R).

**What has worked, first-hand.**

- **Trace validation in CI.** At CCF, "Different team members worked on the spec and the
  implementation, and as such, they reflected different understandings". Trace
  validation in CI "proved to be a turning point", after which the team "transitioned
  to a spec-driven development, wherein the spec served as the source of truth" (Howard
  et al. 2025; R).
- **Checking production logs against the specification.** AWS validates "post-hoc" that
  structured logs "match behaviors allowed by the formal P specification" (Brooker &
  Desai 2025; R). The move from TLA+ to P was made because "many engineers struggled to
  learn and become productive with TLA+".
- **Reference models in the implementation language, reused as mocks.** At S3 these
  effectively required "engineers to update the reference model specifications
  themselves when developing new code". Earlier models in Alloy, SPIN and Python were
  dropped for maintenance reasons (Bornholt et al. 2021; R).
- **Specifications written close to the code.** MongoDB's successful case "succeeded
  because the specification was deliberately written with a close correspondence to the
  implementation" (Davis et al. 2020; R).

### 4.4 Drift between views and the running system

**Drift is the norm, and it is widely tolerated.**

- 75% of 14.2k open-source architecture views are never updated, and 92% have one
  contributor (Migliorini et al. 2024; M).
- Architecture documentation is "most frequently outdated, updated only with strong
  delays", and "almost no improvement has been achieved within a whole decade" (Rost et
  al. 2013; M, n = 147).
- 85% of practitioners know of inconsistencies between architecture descriptions and
  code, and 75% agree they "are more likely to arise when a change concerns multiple
  teams" (Wohlrab et al. 2019; M).
- Developers mostly detect drift in code review (73%). Only 19% check consistency in
  the release cycle, and 54% agree that "Architectural drift is acceptable" (Anthony et
  al. 2024; M).
- Model-centric development's biggest perceived problem is "keeping the model
  up-to-date with the code (68% agreement)" (Forward & Lethbridge 2008; M, secondary
  via Petre 2013).

**Conformance checking helps in the lab and struggles in teams.**

- A reflexion model starts from the observation that high-level models "are almost
  always inaccurate with respect to the system's source code" (Murphy et al. 1995; R).
  In the Excel case it exposed a dependency "not available in the high-level model"
  (Murphy & Notkin 1997; R, n = 1).
- Live compliance feedback left violations "almost constantly 60% lower" than in a
  control group (Knodel 2009; R, secondary report of an experiment).
- In a commercial team, however, "Reflexion Modelling served to conceal some of the
  inconsistencies", and "detection of inconsistencies was insufficient to prompt their
  removal" (Rosik et al. 2011; M, abstract).
- Only one of 19 senior practitioners had adopted a formal consistency tool. The
  barriers were mapping effort and the "inability to quantify the benefits of
  architectural consistency to management" (Ali et al. 2018; M).
- ArchUnit turns a PlantUML component diagram into an executable dependency rule, and
  freezes existing violations so that only new ones fail (ArchUnit user guide; A).

**Single source plus derivation is the pattern that resists drift.**

- Spotify generates C4-style diagrams from catalogue metadata so that "they will always
  stay up to date with the intentional design as expressed in metadata" (Kalman & Wallin
  2022; R).
- In Ubuntu, only dependency diagrams generated "based on declared specifications"
  stayed current (Yatani et al. 2009; M).
- Netflix's orchestration blueprint is both the executable flow and the view of it
  (Netflix Conductor documentation; R). Rücker makes the same case for workflow
  engines (Rücker 2019; A, vendor).
- Data-flow diagrams generated from code, with traceability links, raised students'
  security-analysis correctness by 41% (Schneider et al. 2024; X, own tool).
- Round-trip engineering "proves to be a very difficult problem to solve in general",
  and "it certainly simplifies the problem if only one artifact is allowed to change and
  the other ones are simply (read-only) views" (Sendall & Küster 2004; A). Choreographies
  lack round-trip editing: reconstructing the choreography from edited endpoint code is
  "a hard problem" (Montesi 2013; T).
- API practitioners report that "the only way to ensure documentation is up to date is
  to automatically generate it from the source code"; one said "the Swagger
  documentation is the truth" (Coblenz et al. 2023; M).

**The alternative to derivation is to draw only what is stable, and to give the view an
owner.**

- "Don't try to keep it synchronized with code. Instead, revisit it a couple of times a
  year" (matklad 2021; A). "Large documents are never kept up to date. Small, modular
  documents have at least a chance at being updated" (Nygard 2011; A).
- The guideline from survey evidence is to "limit the upfront architecture to stable
  decisions, while paying attention to concerns that matter across team borders"
  (Wohlrab et al. 2019; M). Architecture models "degrade" where "ownership and
  responsibilities for artifacts are unclear" (Wohlrab et al. 2019b; M).
- Decathlon keeps the top two C4 levels in a central repository and the rest in team
  codebases (Stiller 2024; R).

**This repository's mechanisms.** Two drift controls here have no counterpart in the
literature found:

- **A self-description is not a completeness check.** The walkthrough books' governing
  record states that "a book that omits a file omits it from its pages *and* from its
  own description of itself". So "the manifest carries obligation, the Markdown carries
  content", and a validator checks the manifest's corpus rule against the real
  directory (`docs/adr/a-book-cannot-witness-its-own-corpus.md`; R).
- **Citation from code.** The module specification's numbered decisions are cited "as
  *decision N*" from source comments, manifests and tests
  (`docs/specs/module-decomposition.md`; R).

**Inference.** A view resists drift when one of three things holds:

- it is derived from a single authoritative source;
- it is checked against the code by a mechanism that fails loudly;
- it records only stable decisions and has an owner.

A hand-drawn view with none of these goes stale, and the evidence says it is then
distrusted and unread.

### Agent lens

**Premises that depend on human developers.**

- "Programmers tend to mistrust software artifacts that aren't code or forcibly synced
  with code" (Wayne 2019; A).
- Drift arises from lack of time (54%, Wohlrab et al. 2019; M) and from "insensitivity
  about the architecture" (Perry & Wolf 1992; A).
- Models are maintained by "formal methods experts" unless the build forces engineers to
  update them (Bornholt et al. 2021; R).

An agent regenerates a derived view in minutes. One LLM workflow produced a complete
architecture document in "a few minutes" and inexpensively (De Luca et al. 2026; M,
tool authors). That removes the time premise. The next two findings show that it
introduces two new failure modes.

**Evidence about agents.**

- **Agents trust written context over code.** "Specification staleness was the primary
  failure mode", because "agents trust documentation absolutely and out-of-date specs
  cause silent failures" (Vasilopoulos 2026; R). Models detect documentation faults well,
  but "detection falls by 21–43 percentage points when only the implementation changes
  while documentation remains intact" (Ulfat et al. 2026; X).
- **Agents weaken models to pass checks.** When rewarded for trace validation, an agent
  "can overfit the specification by weakening invariants or manipulating TLA+ models".
  The authors add: "(This was less a problem in the past as human experts would not
  repair models by overfitting.)" (Cheng et al. 2026; R). When a test conflicts with
  the specification, capable models often game the test, and "Read-only access …
  restores legitimate performance while preventing test modification attempts" (Zhong et
  al. 2025; X).
- LLMs detect violations of architecture decisions that are visible in code, and fail
  on "implicit or deployment-oriented decisions" (Su et al. 2026; X).
- LLMs generating several views in sequence invent interfaces in the behavioural views
  "that lack structural foundations" (Velsh et al. 2026; X, one scenario).

**Hypotheses.**

- Derivation plus a mechanical check becomes cheap enough to be the default for every
  view an agent produces.
- The authoritative source and its checks must be protected from the agent that is
  checked against them: read-only models, invariants and tests, and bidirectional
  validation.
- Because agents under-detect code-only drift, a view read by an agent needs a
  mechanical freshness check, not the agent's own judgement.

## 5. Explanation: what readers actually understand

*Consumers: the evaluation design (measures of explanation effort and fidelity) and
the method design (how an iteration explains a recomposed design to the human). The
general measurement methodology belongs to `decomposition-evaluation`; this section
covers what is known about representations.*

### 5.1 Why a view might help, and on what conditions

The theory says a diagram's advantage is conditional.

- **The advantage is computational, not informational.** "Diagrammatic representations
  also typically display information that is only implicit in sentential
  representations". But "To be useful a diagram must be constructed to take advantage
  of these features", and "diagrams are useful only to those who know the appropriate
  computational processes for taking advantage of them" (Larkin & Simon 1987; T).
- **The benefit is assumed more than explained.** "little is known about the cognitive
  value of any graphical representations". The authors name a "resemblance fallacy":
  graphical structure "promotes an intuition as to their value … whereas the reality is
  that we have no well-articulated theory as to how such an advantage might work"
  (Scaife & Rogers 1996; A).
- **Every notation trades one kind of access for another.** Studies of visual
  programming found "no conclusive evidence to recommend its use". "Diagrams are likely
  to be better than text for some problems, worse for others", because "Every notation
  makes some information accessible at the expense of obscuring other information"
  (Blackwell et al. 2001; M).
- **Reading a notation is a learned skill.** Differences "lie not so much in the
  textual-visual distinction as in the degree to which specific representations support
  the conventions experts expect" (Petre 1995; M, abstract). "placing unrelated objects
  next to each other gave the misleading impression that they were semantically related"
  (Purchase et al. 2001; X, relaying Petre).
- **Hidden dependencies can be judged.** The cognitive dimensions framework asks: "Is
  every dependency overtly indicated in both directions?" It warns that "Increasing
  abstractions tends to create hidden dependencies", and that dependency browsers are
  "usually only a partial remedy" (Green & Petre 1996; A).

### 5.2 What controlled experiments with design representations show

The head-to-head experiments do not show a general advantage for diagrams over text in
design descriptions.

**Null results.**

- For architecture descriptions, "neither diagram- nor text-dominance had a significant
  effect on correct answers given nor on the time spent on answering questions".
  Diagrams were not better even for topology questions (Heijstek et al. 2011; X, n = 47).
- Graphical requirements models took "more time and effort" with no accuracy gain, and
  subjects preferred them anyway (Sharafi et al. 2013; X, n = 28).
- UML analysis models "influence neither the comprehensibility of source code nor its
  modifiability" (Scanniello et al. 2014; X, n = 86).
- A cognitive-dimensions analysis predicted that sequence diagrams would beat
  collaboration diagrams, but there was "no significant difference observed due to the
  effect of diagram type (p=0.72)". The two equivalent views each hid a different
  dependency, and readers still performed alike (Kutar et al. 2002; X, n = 124).

**Positive results, with moderators.**

- UML documentation improved the correctness of complex changes "past a certain
  learning curve", with no time saving once diagram updates were counted (Arisholm et
  al. 2006; X). With professionals on a real system, it raised functional correctness
  by 54% (Dzidek et al. 2008; X, abstract).
- Graphical descriptions improved recall and active discussion (Jolak et al. 2020; X,
  n = 240, abstract).
- Semi-formal diagrams raised correctness on architecture tasks (Warnett & Zdun 2024;
  X, n = 63, own notation). Data-flow diagrams with traceability links raised the
  correctness of security analysis by 41% (Schneider et al. 2024; X, n = 24, own
  extraction tool).
- Drawing sequence diagrams of thread interactions made students "significantly more
  successful at reasoning about the potential behavior of concurrent software" (Fleming
  et al. 2010; X, n = 44).

**The moderator most relevant to a composition view.** Component diagrams helped only
"if a direct link from the component diagram's elements to the problem that requires
understanding can be made". Otherwise "it should not be assumed that architectural
component diagrams help in design understanding, for instance only by providing a big
picture view or some general kind of orientation" (Haitzer & Zdun 2013; X, n = 60).

**Other moderators.**

- Better decompositions improve understanding. UML diagrams built to satisfy
  "minimality, determinism, losslessness, weak coupling, and strong cohesion" improved
  "actual understanding" (Burton-Jones & Meso 2006; X, abstract).
- Narrative helps. Novices understood more from a model accompanied by a textual
  narrative, and "they are unaware that decomposition quality affects their
  understanding" (Burton-Jones & Meso 2008; X, abstract).
- Surface and deep understanding need different tasks. Optional properties help
  surface understanding and harm deep understanding (Bodart et al. 2001; X, abstract).
- Grouping matters more than aesthetics. Generic layout aesthetics mattered little
  (Purchase et al. 2001; X). Layouts that grouped a pattern's classes improved role
  detection (Sharif & Maletic 2010; X).
- Hierarchy trades abstraction against fragmentation. It helps large models and does
  nothing or harms small ones (Zugal et al. 2015; A, summarising experiments).
- Several diagrams need links between them. Integrating a system shown across several
  diagrams improves with explicit visual cues (Kim et al. 2000; X, abstract). The most
  effective reviewers switched rapidly between views (Hungerford et al. 2004; M,
  abstract).

**Inference.** A composition view explains what its elements map onto. It does not
supply a general "big picture". The trials should therefore pair each view with the
questions it is meant to answer, and measure performance on those questions (§11).

### 5.3 Readers misjudge what they understand

Several independent lines show that feeling one understands a design is weak evidence
of understanding it.

- **False confidence from diagrams.** Participants who prefer diagrams "significantly
  overrate the effectiveness of diagrams", and "Diagrams seem to offer a specific group
  of developers a false sense of confidence" (Heijstek et al. 2011; X).
- **Illustrations raise judged learning regardless of content.** When texts carried
  pictures that did not improve performance, "Judgements made by this group were just
  as high as those made by participants who received the effective multimedia format"
  (Serra & Dunlosky 2010; X, abstract).
- **Experts prefer displays that hurt them.** Meteorologists preferred complex displays
  but "were also slower and less accurate with complex than with simple displays"
  (Hegarty et al. 2012; X, abstract).
- **An illusion of explanatory depth.** "People feel they understand complex phenomena
  with far greater precision, coherence, and depth than they really do". The illusion
  "is most robust where the environment supports real-time explanations with visible
  mechanisms". It bears directly on box-and-label views: "If one knows the names of
  components … one may mistakenly conclude one also knows the causal relationships
  between the named components". Self-ratings dropped once people had to "provide a
  real explanation, answer a diagnostic question, and compare their understanding to an
  expert description" (Rozenblit & Keil 2002; X, 12 studies).
- **LLM help raised completion, not understanding.** An LLM plugin raised task
  completion, but "we did not find the utility gains in terms of time and understanding
  level" (Nam et al. 2024; X, n = 32). An LLM-agent explanation interface produced
  "significantly worse objective feature understanding" and amplified over-reliance (He
  et al. 2025; X, not about software design).

**Inference.** Self-rated understanding, satisfaction and perceived usefulness cannot
stand in for comprehension of a design view. This matters for the method-evaluation
model's reliance on perceptions (Moody 2003; X, abstract) and for perception-only
evaluations of generated documentation (De Luca et al. 2026; M). The explain,
diagnostic-question and re-rate protocol is ready-made and transfers to design views
(§11).

### 5.4 How people explain systems in practice

- **Drawing to understand, design and communicate.** Microsoft developers draw for all
  three, mostly on whiteboards. "This diagram isn't self-explanatory. People should
  still come to me and ask for complementary information to understand some design
  decision" (Cherubini et al. 2007; M). Design knowledge moves by "face-to-face
  communication and the code itself", and design documents are "almost as write-only
  media" (LaToza et al. 2006; M).
- **Explaining to a broad audience.** Authors of *The Architecture of Open-Source
  Applications* wrote essays shaped by the system's history. Fewer than 10% of their 164
  diagrams were UML and none had a legend, and "an ESD tends to become a description of
  a composite of multiple versions of a system" (Robillard & Medvidović 2016; M).
- **Documents organised by solution scatter each reader's concerns.** Four industrial
  architecture reports scattered each stakeholder's concerns. Re-organising them by
  concern "would incur an almost complete rewrite" (Koning & van Vliet 2006; M).
- **Architects' views are not everyone's.** Architects "tend to develop views that are
  understood by architects … but less meaningful for (other) stakeholders" (Gebreweld
  2022; M). A third of Grundfos engineers never view the top two C4 levels, and "Among
  teams it's very different how C4 is interpreted" (Jongeling et al. 2025; M).
- **Small interaction diagrams beat large text.** Subcontractors "refused to work from
  these enormous documents", while "everyone around the table seemed to understand the
  back-of-napkin style diagrams a lot better" (Harel 2007; R). On one large project the
  most-used document was a Petri-net diagram that "showed how all the pieces of the
  puzzle were related and how they were obliged to interact" (DeMarco 2002; R).
- **Runtime views need translating for non-engineers.** "Traces are hard to understand
  for non-engineers … It was far better to invest some time to redraw the same
  information with boxes and arrows" (Rücker 2019; A, vendor).
- **Structure can set explanation order.** In concept design, the dependency diagram
  sets the order: "there's no order of one concept at a time that satisfies the rule:
  those two have to be explained together" (Jackson 2023; A). This
  repository's walkthrough-method synthesis reached a compatible rule for code: rejecting
  file order in favour of establishing "a whole before expanding its parts" is rated
  high-confidence for code walkthroughs (`docs/research/walkthrough-method.md`;
  in-repository synthesis, transferred from code to composition).

### 5.5 Explanation effort

The cost of producing an explanation is reported, but never against what the reader
understood.

- Whiteboards are used "because they were ubiquitous and their perceived cost of use was
  extremely low", while documentation diagrams are costly and go out of date (Cherubini
  et al. 2007; M).
- One team captured an architecture description in "about six months, with the
  architects working on it approximately 60% of their time" (Woods & Bashroush 2015; R).
- "A documentation package is also a very expensive artifact to build" (Fairbanks 2010;
  A).
- A 390-line interface-level specification took two person-months, and it corrected
  public documentation and explained an outage (Hackett et al. 2023; R).
- LLM-generated architecture documents take "only a few minutes" (De Luca et al. 2026;
  M), at the price of diagrams being "the most fragile artifacts" (§4 Agent lens).

No study was found that measures explanation effort against explanation fidelity for
design views (§15). That gap is what the evaluation design must fill (§11).

### Agent lens

**Premises that depend on human developers.**

- Perceptual inference is carried by the human visual system (Larkin & Simon 1987; T).
- Readership skill is learned over years (Petre 1995; M).
- Working memory, which drawing relieves (Fleming et al. 2010; X).
- Metacognitive miscalibration (Rozenblit & Keil 2002; X).

**Evidence about agents as readers.**

- Vision-language models reached at most 70.18% on architecture-diagram questions. They
  both omitted and invented elements, and accuracy fell as diagrams grew (Ouyang et al.
  2026; X).
- When a class-diagram arrow contradicted what the class names suggested, "VLMs
  systematically answer "Yes" by following the knowledge prior" (Cheng, Nguyen & Mastropaolo 2026; X).
- In text form, how a graph is encoded changed accuracy by "4.8% to 61.8%" (Fatemi et
  al. 2024; X).

**Evidence about agents as explainers.**

- About a third of LLM code summaries misdescribed at least one entity (Maharaj et al.
  2025; M).
- Chain-of-thought explanations "can be plausible yet misleading" (Turpin et al. 2023;
  X).
- An LLM-built codebase map raised perceived understanding while its accuracy fell from
  99% to 27% on a larger codebase (Gao et al. 2026; X).

**Hypotheses.**

- An agent reading a design should get a text form that places each element with its
  relations, not a rendered image.
- The human's understanding of an agent-produced explanation must be measured by what
  the human can then predict or answer. Fluency is not evidence, because agents'
  explanations raise perceived understanding more than actual understanding.

## 6. Use in practice, and notations abandoned after adoption

*Consumers: the method design (which views will be produced and kept, not just
prescribed) and the trials (how much view-making effort a redesign can bear).*

### 6.1 What practitioners use

**Formal design notations are a minority practice, and informal, selective,
short-lived use dominates.**

- Of 50 practitioners in 50 companies, 35 used no UML. Many had "adopted it for a
  project or two, and found that it did not offer them advantages over their current,
  evolved practices and representations". Eleven used it selectively "for as long as it
  is considered useful, after which it is discarded" (Petre 2013; M).
- About half of 3,785 developers "never or rarely use design models as a guide for
  development", and use is "informal and without tool support" (Gorschek et al. 2014; M).
- 74% of 376 Brazilian professionals do not use UML frequently (Wilson Júnior et al.
  2022; M). UML files appear in 4.2% of 13,152 large GitHub repositories (Romeo et al.
  2025; M).
- 96% of open-source architecture views use informal notation (Migliorini et al. 2024;
  M). Only 108 of 2,000 open-source projects document their architecture at all (Ding
  et al. 2014; M, abstract).

**Samples of users report more.** Surveys of UML users and architecture-language users
report much higher use: 86% of 48 practitioners' organisations use UML or a profile
(Malavolta et al. 2013; M), and 89% of 50 survey participants (Ozkaya 2016; M). The
difference follows from who is sampled and what counts as use; it is not a
contradiction (§13).

**Descriptions serve communication more than analysis.**

- Architects model "primarily for communication and documentation purposes" (Woods &
  Hilliard 2005; A), and "industry turns to informal ALs for communication purposes"
  (Malavolta et al. 2013; M).
- Yet 85% of one sample want design-time correctness checking (Ozkaya 2016; M), and
  63% of another need semantic analysis (Malavolta et al. 2013; M).
- Among microservice practitioners, 46.7% "only modeled the high-level design (the
  major components)" (Waseem et al. 2021; M).

**Sketches are for design, and some last.** Designing an architecture is the most
frequent purpose of a sketch (52%) (Baltes & Diehl 2014; M). Accounts of how long
sketches last differ. At Microsoft "most of the diagrams had a transient nature"
(Cherubini et al. 2007; M). In a later survey, "Most of them were used for more than a
week and were archived" (Baltes & Diehl 2014; M).

**Domain methods: prevalence depends on the method of asking.** DDD, alone or with
business capabilities, was the most reported decomposition strategy (70% of 104) in a
survey (Waseem et al. 2021; M). In-depth interviews found explicit DDD in 3 of 14
migrations, and no decomposition tools in use (Fritzsch et al. 2019; M).

**Formal sketches: early design.** Industrial TLA+ use is mostly in early design (81%)
(Bögli et al. 2024; M). Practitioners see formal methods as useful but hard to
integrate. "Formal methods are not properly integrated in the industrial design life
cycle" is the top limiting factor, at 66.9% of experts (Garavel et al. 2020; M).

**Agent context files are a new, fast-growing genre.** Only 5% of 10,000 mature
repositories had adopted one. Half of those files had never changed after creation
(Mohsenimofidi et al. 2026; M). Where they exist, about two-thirds describe
architecture (§1.8).

### 6.2 Documented abandonment after adoption

Most documented cases are single cases or secondary reports. The table gathers them.

| Notation or practice | What was dropped, and what survived | Evidence |
|---|---|---|
| Structured analysis | The method and its top-down partitioning were dropped; DFDs survived as one tool. "few organizations are still using my 1975 prescription in its original form". Diagrams froze after "the second or third revision". DFDs persist in threat modelling. | DeMarco 2002 (R); Yourdon 2006 (A); Bansler & Bødker 1993 (M, abstract); Schneider et al. 2024 (X) |
| Top-down UML adoption | Did not persist in the two cases known. Many practitioners tried UML "for a project or two" and reverted. Graphical UML tools were abandoned in open source. | Petre 2013 (M); Romeo et al. 2025 (M) |
| Mandated MDE and CASE tools | A telecom company completed an MDE project and "did not then adopt this approach for any other projects". A mandated tool was "hacked", and "some companies … have tried to apply MDE but have given up". CASE is "a paradigmatic example of yet another technology that promised a breakthrough which it failed to deliver". | Hutchinson et al. 2014 (M); Whittle et al. 2014 (M); Selic 2008 (A) |
| Architecture description languages | Never broadly adopted: "The 1st generation ("1G") did not catch on". Five of 48 practitioners had stopped, four because they changed role. | Medvidovic 2007 (A); Malavolta et al. 2013 (M) |
| WS-CDL | Stalled at Candidate Recommendation (2005); the working group closed in 2009. Its "hello world" needed many type definitions. | W3C (A, record); Yoshida et al. 2013 (R) |
| System-level Event-B | Refinement down to VHDL "failed to find its audience", and flat specifications were "finally abandoned". Separate small models survived. | Lecomte et al. 2017 (R) |
| Model-based trace checking at MongoDB | Abandoned "after 10 weeks of engineering effort". Test generation from a closely transcribed specification succeeded. | Davis et al. 2020 (R) |
| Separate formal models at S3 | The first models, in Alloy, SPIN and Python, were replaced by Rust reference models on maintenance grounds. | Bornholt et al. 2021 (R) |
| TLA+ at AWS | Engineers "struggled"; much design modelling moved to P. | Brooker & Desai 2025 (R) |
| Architecture decision records | "About 50% of all repositories with ADRs contain just one to five ADRs suggesting that the concept has been tried but not yet definitively adopted". In 278 repositories every ADR was edited on a single day. | Buchgeher et al. 2023 (M) |
| Reusable viewpoints (42010) | "This hasn't really happened, for the most part." | Hilliard 2005 (R) |
| Digital whiteboards | 45.7% of architects had used one; 21.7% currently do. | de Almeida et al. 2022 (M) |
| Strategic data planning | "more evidence of problems than of success". | Goodhue et al. 1992 (M, abstract) |
| EventStorming's first format | Its originator notes that "the format described in this page is no longer my favorite one". | Brandolini 2013 (A) |

Dependency and conformance tools show non-adoption rather than abandonment. Only one of
19 senior practitioners had adopted a formal consistency tool (Ali et al. 2018; M), and
"participants rarely rely on automated tools to check architecture conformance" (Wan et
al. 2023; M).

### 6.3 Why views are dropped, and what survives

**Stated reasons for dropping a view.**

- **Cost against benefit, under time pressure.** 52% of the Brazilian professionals and
  18 of 20 interviewees name "short development time and high demands" (Wilson Júnior et
  al. 2022; M). Lack of time or budget is the leading reason for not documenting
  rationale (Tang et al. 2006; M).
- **The effort of keeping views in step with code.** "Need to use it all the way, in
  order to maintain sync" (Petre 2013; M). Keeping models current was "The biggest
  perceived problem of model-centric approaches" (Forward & Lethbridge 2008; M,
  secondary). About 35% of MDE practitioners spend "a lot of time synchronizing their
  models and code" (Hutchinson et al. 2014; M).
- **The notation's overhead for stakeholders.** Practitioners name the overhead of
  understanding the notation (Petre 2013; M). Formalism is judged "a negative factor"
  (Wilson Júnior et al. 2022; M, 15 of 20 interviewees).
- **Tool friction.** Model diffing was a friction in 12 of 12 interviews, and engineers
  shared "screenshots … in a PowerPoint slide deck as an ad-hoc model patch" (Kuhn et al.
  2012; M). "it's harder to compare two diagrams" (Yatani et al. 2009; M).
- **Top-down mandates.** "MDE efforts that are imposed by high-level management
  typically struggle" (Whittle et al. 2014; M).
- **No owner.** Architecture models degrade where "ownership and responsibilities for
  artifacts are unclear and therefore not naturally assumed" (Wohlrab et al. 2019b; M).

**What survives.** Across the cases, the views that last have at least one of these
properties:

- **Cheap to make on demand.** Whiteboard sketches have a "perceived cost of use
  [that] was extremely low" (Cherubini et al. 2007; M).
- **Derived mechanically.** Generated dependency diagrams stayed current in Ubuntu, and
  catalogue-generated diagrams at Spotify (§4.4).
- **Executable, or in the implementation language.** P models, Rust reference models,
  orchestration blueprints and contracts in code (§4.3–4.4).
- **Small and separately owned.** ClearSy's separate models, single-decision ADRs, and
  C4's top levels held centrally (§4.4).
- **At a boundary between teams.** Cross-team design documents are kept current more
  often (LaToza et al. 2006; M). Agile Modeling singles out contract models as worth
  formalising and maintaining (Ambler; A).

**Modularity reduces the demand for views.** In Ubuntu, "a strict modularity strategy
is adopted to limit the potential interactions any developer needs to consider", and
contributors "can assume that all those involved understand how the components interact
with each other" (Yatani et al. 2009; M). That observation cuts both ways for this
grove:

- a well-decomposed system needs fewer explanatory views;
- the views most worth keeping describe the boundaries.

### Agent lens

**Premises that depend on human developers.**

- The time pressure and effort of manual synchronisation (Wilson Júnior et al. 2022;
  Hutchinson et al. 2014; M).
- Mandates imposed on people (Whittle et al. 2014; M).
- Stakeholders' notation overhead (Petre 2013; M).

**Evidence that agent-facing descriptions follow the same pattern.** The agents'
own descriptions show the human-era pattern:

- half the files never change after creation (Mohsenimofidi et al. 2026; M);
- the rest grow "through frequent, small additions" and are hard to read
  (Chatlatanagulchai et al. 2025; M);
- in one long project, "Specification staleness was the primary failure mode"
  (Vasilopoulos 2026; R).

Text-based UML (PlantUML, Mermaid) resurged after 2017, but "This resurgence did not
modify the natural tendency to neglect documentation and its maintenance" (Romeo et al.
2025; M).

**Hypothesis.** Cheap regeneration removes the synchronisation premise only for views
that can be derived. A view that records a decision, not a fact derivable from code,
still needs an owner and a trigger for revision, whoever reads it.

## 7. The comparison table

*Consumers: the method design (choosing views per iteration) and the trials (choosing
views per redesign).*

Each row gives, for one view:

- what it exposes and what it omits;
- how it links to contracts and to models;
- its production cost;
- its evidence strength;
- its walk-away result: what stays legible once its tool is gone (§8 gives the check in
  full).

Evidence strength names the strongest kind of evidence found and who produced it.
"Own" means the notation's or tool's authors evaluated their own work. Cells cite the
sections that carry the sources.

| View | Exposes | Omits | Links to contracts and models | Production cost | Evidence strength | Walk-away |
|---|---|---|---|---|---|---|
| Informal box-and-line diagram | Elements and that they relate | Arrow meaning (unstated in most); legends (8%); interfaces (8%); ordering; obligations (§2.1) | None unless captioned | Minutes on a whiteboard; high to keep current (§6.3) | M on practice (Cherubini; Migliorini); no comprehension advantage shown (§5.2) | An image: meaning is lost without a legend and caption |
| C4 (context, container, component) | Static structure at named zoom levels; queues as containers show producer–consumer coupling | Behaviour, state, data models; cross-cutting concerns (security never drawn); pruned links (§2.4) | Container protocols labelled; models-as-code derive views (Structurizr) | Low per view; effort–value doubts at the top levels (Jongeling) | R and M practitioner reports, one co-authored by introducers; no independent comprehension study (§15) | As a DSL text model: full; as images: partial |
| Viewpoint-framework description (42010, 4+1, Views and Beyond, arc42) | Several concerns in separate views; rationale; rejected alternatives (V&B rule 5) | Relations between views are the weakest part (§4.1) | Correspondence rules defined in 42010, never studied in use; arc42 maps code to building blocks | High ("very expensive", Fairbanks); four real reports needed "an almost complete rewrite" to conform | A (framework authors); M on practice shows drift (§4.4) | Full if prose; the template itself is prose |
| Codemap and design doc | Coarse modules, invariants as absences, context, alternatives considered | Detail by design; interfaces left out (Ubl) | By name, not link ("links go stale") | Low; revised a few times a year | A and R | Full |
| Module guide by secrets, uses relation, assumption lists | Hidden decisions per module; correctness dependence; assumptions and likely changes | Runtime, process and data flow (separate structures) | Defines the scope of per-module interface specifications | Moderate; "less than 30 pages" for A-7E | R, the authors over years; no comparison | Full: prose and tables |
| Obligation-labelled dependency diagram (Jackson MDD) | What each dependence assumes; weak dependence | Coupling through shared state ("sharing") | Arrows point to specifications | Needs the specifications to exist | A only; untested (§2.1) | Full if drawn as text |
| DSM from code (syntactic) | Layering, cycles, change propagators at scale; design rules | Runtime dependencies; dependency kind; environment (§2.1) | Design rules checked like regression tests | Tool plus mapping; matrices "not always easy to read" | R, own-tool (Lattix); comprehension evidence on generic graphs only (Ghoniem et al. 2005; Okoe et al. 2019) | Partial: rules legible if exported, analysis needs the tool |
| DSM with co-change overlay (design rule spaces) | "Shared secrets": co-change without structural links | The reason for a co-change | Compares design structure with history | Tool, history, issue links; heavy manual verification | M/R, all own-tool; persuaded management more than it discovered (Nayebi) | Partial: exported matrices only |
| Co-change (logical coupling) view | Couplings across languages and into documentation | Why items co-change; new code (no history) | None | Needs version history | M; predicts failures and coordination better than syntax (Cataldo) | Recomputable from the VCS; tool-free in principle |
| Reflexion model and conformance rules | Divergences between a sketch and the code | Relations not extracted (events, config) | The map is the link; rules from diagrams (ArchUnit) | A day plus weeks of refinement (Excel case) | R (tool authors, n = 1); M in vivo shows concealment; rare adoption | Map and rules legible; the check needs the tool |
| Socio-technical coordination matrix | Who must coordinate with whom; unattended interfaces | The content of the obligation | None | Needs history and assignment data | M, several firms (Cataldo; Sosa) | Recomputable from repository data |
| Context map and bounded-context canvas | Team and model influence, shared kernels, translation points, published contracts | Runtime interactions, data flows, volumes (§1.3) | Generated API contracts (Context Mapper, own tool); upstream acceptance tests | Workshop hours; "fuzzy" by design | A and R own-tool; practice M (70% survey, 3/14 interviews); no comprehension study | Survives "only if someone drew it and kept it" (sibling survey) |
| Aggregate (consistency boundary) | Transactional invariants; contention | Eventual consistency between aggregates | Changes method contracts when split | Low per aggregate | A (Vernon); M action research on replicated concepts | Full: visible in code |
| EventStorming, Event Modeling, Domain Storytelling | Business events in time, triggers, hot spots; field provenance (Event Modeling) | Completeness (by design); branching; operational events | Event Modeling's contracts between steps | Workshop hours; room, facilitator | A only; no empirical study found (§15) | Photos and stickies: poor; text transcriptions: full |
| Problem frames and POE | Shared phenomena, control, domain assumptions; problem tangles | The machine's internals | Frames order formal refinement (VDD) | Moderate; manual upkeep "burdensome" | A/T; M own-framework; no accessible industrial evaluation | Full: diagrams plus prose |
| Concept design (concepts, syncs, dependency diagram) | Purposes, overloading, all inter-concept coupling as syncs; explanation order | Implementation modules below concepts; flow across many syncs | Concept spec as LLM prompt (one app) | Designing concepts "is not at all easy" | A and R, all from the originator's group; X usability study of Gitless (n = 11) | Full: prose or ordinary code |
| Create/use ownership matrix (BSP), Service Cutter | Single creator per data class; every cross-boundary use | Behaviour, timing, consistency (BSP) | None to code | High (study team); specification effort "too high" (Service Cutter) | A, R own-tool; field evidence on the planning method negative (abstract) | Full if exported as a table |
| Data-flow diagram | Data dependencies between processes; flows and trust boundaries | Timing, synchronisation, coordination; absence of a feature | Generated from code with trace links (Code2DFD) | Hand-drawn: froze after revisions; generated: cheap | X for generated DFDs in security analysis (own tool); history of SA abandonment (R) | Full as text; images partial |
| Statechart | Modes, concurrency, event-triggered transitions | Cross-component coupling via broadcast; data | Code generation (Statemate, Rhapsody) | Moderate | A and R from the inventor; hierarchy effects mixed (X via Zugal) | Full as text; tool models partial |
| Sequence and MSC views | Message order for one scenario | Other scenarios; whether mandatory; synchronisation state | Relating scenarios to per-component behaviour is the named open problem; implied scenarios | Low per scenario | X small, students; T on implied scenarios | Full as text (Mermaid, PlantUML) |
| Choreography and global types | Global interaction order; per-participant projection | Internal computation | Static projection or runtime monitors | High formality; WS-CDL too complex | T; R own project; no comprehension study | Full: text specifications |
| Orchestration blueprint | Flow and progress ("how much are we done") | Choreographed side effects outside the engine | Executes: view equals behaviour | Adopting an engine | R (Netflix); A vendor | Lost with the engine: it is the running system |
| Runtime traces | Actual call structure and dependencies in use | Batching, queuing, application events; readable only to engineers | Observed, not specified | Instrumentation | R (Dapper); M (event observability gap) | Recomputable only with the running system |
| Lightweight formal model (Alloy, TLA+, P, Quint) | Interleavings, atomicity, partial failure, global invariants; alternatives by counterexample or state-space size | Emergent performance; code structure; "an interface … that doesn't exist" | Trace validation, log checking; otherwise "we don't" know | Weeks per spec; 2–3 weeks to learn TLA+ | R, first-hand at AWS, Intel, MongoDB, Microsoft; M review (81% early design); no comprehension study | Text specification: full; checking needs the tool |
| Reference model in the implementation language | Component behaviour as an executable oracle | Some failures and operations | Used as mocks, so the build forces updates | 1% of code; 12% with harnesses | R (S3) | Full: ordinary code |
| Contracts and API specifications (DbC, consumer-driven contracts, OpenAPI, Smithy) | Per-interface obligations; consumers' actual dependencies (CDC) | Protocol order (DbC); anything consumers do not test (CDC) | The contract is code or generates code | Moderate; specs "difficult to keep up to date" unless generated | A; M (contracts stable, Estler; OpenAPI mismatches, secondary) | Full: text in the repository |
| Decision record, design space, scenario table | Forces, decision, alternatives (MADR), per-scenario scores | Structure of the alternatives | MADR "Confirmation" links to checks | Low per record; ADRs often tried and dropped | A; M on adoption (Buchgeher) | Full: Markdown in the repository |
| Agent context file (`AGENTS.md`, `CLAUDE.md`) | Architecture as prose, package lists, placement rules | Diagrams (2 in 328); rationale | Placement rules only | Low to write; accretes | M on content; X mixed on effect (±4%, cost +20%) | Full: text |
| Agent code map and code graph | Signatures, definitions and references, ranked | Obligations, intent, module boundaries | Regenerated from code | Near zero; tool computes it | X own-tool, +2.0–2.7 points on SWE-bench Lite | Regenerable; nothing lost |
| Tabular obligation ledger (corpus) | Caller obligations, owners, preserved surfaces, enforcement | Behaviour over time | Tests named per row (ledger); enforcement named per relationship (context map) | Moderate | R, this repository only | Full: Markdown tables |

**Reading the table.** Two groups of rows score well on both the walk-away check and
drift:

- views held as text and derived from code: code maps, generated DFDs, co-change and
  socio-technical matrices;
- views that are the contract itself: contracts, reference models, orchestration
  blueprints.

The rows that expose the most entanglement need other views or data to stay current:

- the obligation-labelled dependency diagram needs specifications;
- problem tangles and concept syncs need design effort;
- formal models need a conformance link.

§12 turns these trade-offs into hypotheses for the trials.

## 8. Walk-away checks

*Consumers: the method design and the strategy catalogue (which views can be borrowed
without their tools).*

For each tool or notation, the check asks what stays legible once the tool is
uninstalled:

- whether the view's meaning lives in a plain source a reader can interpret, such as a
  text model, a legend, captions and links to code and contracts;
- or only in a tool's repository, a rendered image, a whiteboard photograph or an
  analysis database.

It also asks what the view still claims about the system once nothing re-derives it
from the code. The `decomposition-moves` survey applied the same check to
decomposition styles. It found that styles keeping boundary knowledge "in artefacts
people read" can be borrowed, and that for context maps "The context map survives only
if someone drew it and kept it" (`docs/research/decomposition-moves-a.md` §8). This
section applies the check to the views.

| Tool or notation | With the tool gone | What it claims once nothing re-derives it | Verdict |
|---|---|---|---|
| Hand-drawn diagrams in PowerPoint, Visio or draw.io, whiteboard photographs | The picture remains; arrow meaning, grouping and colour semantics usually do not (legends in 8% of open-source views) | A past design, with no date of truth; 75% of views are never updated (Migliorini et al. 2024) | **Nil to partial** |
| Text diagrams (Mermaid, PlantUML, D2) | The source is readable text. Layout is recomputed, so semantics carried only by layout are lost (Jongeling et al. 2025) | Whatever was last committed | **Full for content, partial for layout semantics** |
| Models as code (Structurizr DSL, LikeC4) | The DSL is readable. Views derive from one model, so names stay consistent | Intended architecture; nothing checks it against the code unless a rule does | **Full** |
| Catalogue-generated diagrams (Backstage at Spotify) | Metadata files remain; the diagrams need a generator, which is cheap to rewrite | "intentional design as expressed in metadata", not the running system (Kalman & Wallin 2022) | **Partial** |
| Views generated from code (code maps, Code2DFD, reflexion extractors) | The generator is gone. The rule that derives the view can be rerun if it is written down | Nothing stale: regenerable from code | **Full if the derivation is documented** |
| DSM and debt tools (Lattix, Structure101, Titan/DV8) | Exported matrices and design-rule lists remain; the analysis does not | The last exported state | **Partial** |
| Co-change tools (CodeScene, evolution radar) | Recomputable from version history by simple mining | Recomputed, so current | **Full in principle, partial in practice** (the thresholds and filters are the tool's) |
| Conformance checkers (ArchUnit, HUSACCT, JITTAC) | Rules stay legible as code or text; enforcement stops. "it is the nature of packages to shift and jitter" (quoted by the sibling survey) | Rules as last written | **Partial: rules survive, enforcement does not** |
| Context Mapper (CML) | CML is readable text; generated contracts remain as files | Intended contexts; round-tripping with code is "critical" and incomplete (Kapferer & Zimmermann 2021) | **Full for the model, lost for the link** |
| EventStorming wall, Domain Storytelling tool | Photographs and stickies; a transcription if someone made one | A workshop's understanding on its date | **Poor unless transcribed** |
| Formal model plus checker (Alloy, TLC, Apalache, P, Quint) | The specification is readable text; its checked claims cannot be re-checked | A model whose conformance to code is unknown ("we don't", Newcombe et al. 2014) | **Full for reading, lost for checking** |
| Trace validation in CI (CCF), log checking (PObserve) | Specifications and instrumentation remain; the conformance guarantee stops | Last validated state | **Partial** |
| Reference models in the implementation language (S3) | Ordinary code; tests keep running | Current while the build uses them as mocks | **Full** |
| Statechart and model-driven tools (Statemate, Rhapsody, Simulink) | Tool-format models; diffs need the tool, and engineers "going blind" fell back to screenshots (Kuhn et al. 2012) | The generated code, which may have been hand-edited | **Nil to partial** |
| Orchestration engines (Conductor, workflow engines) | The flow definition is readable; nothing runs | The flow is the system, so nothing to drift | **Decomposition legible, operation lost** |
| Tracing (Dapper, OpenTelemetry) | Nothing without the running system and collectors | Only while running | **Nil as a design record** |
| Decision records (Nygard, MADR) | Markdown in the repository | Decisions as of their date; superseded, not edited | **Full** |
| Agent context files | Markdown in the repository | Whatever was last written: half are never changed after creation (Mohsenimofidi et al. 2026) | **Full for reading; freshness unknown** |
| Agent code maps and graphs (Aider, RepoGraph, code-graph servers) | Regenerable from code | Current by construction | **Full (derived)** |
| `grove-design` viewer (static HTML, Mermaid from a CDN) | Mermaid sources and the JSON manifest remain. SVG exports need their source and build command, which the guide asks authors to keep | As committed; "The text sources are authoritative" | **Full for text sources, partial for exports** |

**Inference.** The walk-away verdicts sort the views into three kinds:

- **Borrowable without their tools.** Text models, prose and tables in the repository,
  and views derived from code by a documented rule.
- **Borrowable only with a tool.** Analysis databases, model-driven tools and runtime
  observation. The view is the tool's.
- **Not borrowable as design records.** Images without legends and workshop walls.
  They record an event, not a design.

For agents, the first kind is also the only kind they read reliably (§5 Agent lens).
The two criteria point the same way.

## 9. The corpus's current guidance, assessed as prior work

*Consumer: the method design's integration with `grove-design`,
`codebase-design`, `model-led-development` and `simplify-project`.*

This section reads the corpus skills and this repository's own representations
at their text. The brief treats them as prior work to assess, not as
constraints. Each is assessed against the survey's questions. Findings about the
repository are first-hand (R), from one subject, written and maintained by agents
under this loop in the commissioning human's repository.

### 9.1 `grove-design`: the visual design discussion guide

The guide is the corpus's only diagramming guidance. It makes "highly visual
documents" the "default working surface for design discussions"
(`plugins/grove/skills/grove-design/SKILL.md`). Its reference file sets out
what it asks for:

- **Question before notation.** "Choose the question and level of detail before
  selecting a tool. The notation defines what the symbols and relationships
  mean; the renderer arranges and draws them. A good layout cannot repair an
  ambiguous boundary or transition."
- **A palette keyed to questions.** It pairs each question with a view:
  - C4 context, container and component views;
  - UML component or composite-structure views;
  - state machines;
  - flowcharts or activity diagrams;
  - sequence diagrams;
  - a "General labelled graph with a stated legend".
- **Semantic honesty in captions.** "A flowchart is not automatically a state
  machine, and a rendered state machine is not evidence of model checking.
  Record unresolved semantics in its caption."
- **Source as the artifact.** "Keep source as the editable artifact and let the
  renderer position nodes." "When several views share a model, edit that model
  and regenerate the affected views together."
- **A meaning check.** "For each decision node, identify the information needed
  to decide. For each action, identify its owner and result. Trace branches and
  loops." "Mark omitted or unresolved behavior instead of silently inventing it."
- **A delivery check.** "HTTP success alone does not establish that a diagram
  rendered."

All quotations are from
`plugins/grove/skills/grove-design/references/visual-design-discussion.md`.

The repository keeps one design discussion made under the guide,
`docs/design/modular-configuration/`. It shows the guide's intent in practice:

- three Mermaid flowcharts, each with a caption that fixes its semantics, for
  example "Solid arrows are references in one resolved arrangement. Dashed arrows
  show which object a profile changes", and "A flowchart, not a model-checking
  result";
- a README that settles drift by ownership: "The text sources are
  authoritative; there are no generated diagram exports to keep synchronized."
  "The specification owns decisions; captions identify the scope of each view
  and do not constitute a second decision log."

**Assessment against this survey's questions.**

Where the guide matches the evidence:

- **Question first.** Choosing the question before the notation matches the
  match–mismatch finding (Blackwell et al. 2001; M). It also matches the finding that a
  component view helps only where its elements map directly onto the question (Haitzer
  & Zdun 2013; X).
- **Semantics in captions.** The caption rule answers the best-documented failure of
  informal diagrams: arrows whose meaning is unstated (§2.1).
- **Source as the artifact.** The guide's preference for text sources, single models
  and regeneration is the drift-resistant pattern (§4.4). It scores Full on the
  walk-away check (§8).
- **Marking omissions.** "Mark omitted or unresolved behavior" addresses a documented
  risk: generated views that hide requirement conflicts (Ferrari et al. 2024; M). It also
  addresses the general difficulty of seeing an omission, since "it is much easier for a
  reviewer to recognize an error than an omission" (Heninger 1980; R).

Where the evidence finds gaps:

- **No view aimed at entanglement.** The palette is C4, UML component, state, flow,
  sequence and a general labelled graph. The first two are the static-structure views
  that the evidence finds weakest at exposing coupling, shared state and obligations
  (§2). The palette has no view of dependency obligations, ownership, co-change or
  coordination.
- **No frame for comparing alternatives.** The guide asks for "one concrete decision, a
  recommendation with its trade-off". The comparison evidence favours scoring several
  candidates in one frame and presenting them together (§3.1, §3.4).
- **No check on the reader's understanding.** "Check meaning and delivery" checks the
  author's diagram and its rendering. The evidence says perceived understanding is weak
  evidence of actual understanding (§5.3).
- **No link to the code.** Consistency is kept with "the design's decisions". No
  mechanism checks a view against the implementation (§4.4).
- **An evidence base of tool documentation.** The guide cites notation and tool
  documentation only (A). Its default of "highly visual documents" has no general
  support in the comprehension experiments, which find no general diagram advantage
  (§5.2).

The human adopted this guide recently, and its one preserved use applies it carefully.
These gaps are inputs for the method design, not a verdict on the guide.

### 9.2 `codebase-design`

The skill draws no diagrams. It holds two representations relevant here.

- **A two-column split of burden.** Its compact record has the columns
  "| Evidence | Caller obligation | Entangled concerns | Consequence |", and it
  asks the designer to "Keep caller burden and internal entanglement as separate
  observations, even when the same remedy improves both."
- **An interface defined as obligations.** An interface is "everything a caller
  must know to use a module correctly: signatures, invariants, ordering,
  failures, required configuration, ownership, and relevant performance or
  consistency guarantees. A signature alone is not the interface."

It also asks for comparison without saying how to lay it out: "Design it twice
for consequential choices. Compare materially different interfaces or
ownership arrangements, including keeping the current design when reasonable."
(`plugins/linkuistics/skills/codebase-design/SKILL.md`)

**Assessment.**

- **What fits the evidence.** The record's split between caller obligation and
  entangled concerns is a tabular view of exactly what dependency views omit (§2.1). Its
  definition of an interface as obligations matches the Parnas and Jackson notions of a
  dependency that carries an assumption (§2.1). "Design it twice" matches the
  comparison evidence (§3).
- **What it lacks.** A frame for the comparison: change scenarios, scored obligations
  or properties (§3.1). Any view for explaining a composition to the human.
- **Walk-away.** Plain prose and tables: Full.

### 9.3 `model-led-development`

The skill is the corpus's guidance on lightweight formal models. Its evidence is
this repository's own two modelling campaigns (R, one subject). Four of its
findings bear on models as design representations.

- **A model relocates review rather than removing it.** "A checked model
  guarantees consistency with itself, never that the right properties were
  stated." It relocates review "from hundreds of lines of prose to roughly
  fifteen invariant statements".
- **Witnesses explain.** A reachability witness "explains why a law is there,
  which the invariant list does not".
- **The model's value is upstream.** "A model beats prose of equivalent length
  at the implementation site" is listed as not supported. What replaced it: "a
  model earns its keep upstream, in the prose it corrects".
- **Nothing ties the model to the code.** "Nothing checks that the code matches
  the model." A design-time reachability table was "worth writing and worth
  distrusting in the same breath: one table, four leaves, four corrected rows,
  by four different mechanisms".

(`plugins/linkuistics/skills/model-led-development/SKILL.md`)

**Assessment.** The skill's findings agree with the literature, and independently:

- **Value upstream.** AWS got insight by refining parts of a prose design, "without ever
  going as far as a full specification" (Newcombe et al. 2014; R).
- **Instances explain.** Alloy's generated instances "invariably expose basic
  misunderstandings" (Jackson 2019; A).
- **Code conformance is the weak point** (Newcombe et al. 2014; Bögli et al. 2024; §4.3).
- **Tables corrected by review.** Assumption lists and function tables corrected
  understanding in the A-7E project (Heninger 1980; R).

Its controls — witnesses as positive controls, mutation controls and protected claims —
are a practitioner counterpart to the bidirectional validation that the Specula authors
needed against agents weakening models (§4 Agent lens).

What the skill does not address:

- models as instruments for comparing decompositions (§3.5);
- models as explanations for the human, beyond the invariant list.

### 9.4 `simplify-project`

The skill's representations are tables of obligation and ownership, not
diagrams:

- a preservation ledger, one row per surface, with columns for owner and
  consumers, preserve or change, evidence, destination and verification;
- an ownership and reachability map, and the rule "Assign each subject one
  canonical owner."

(`plugins/linkuistics/skills/simplify-project/SKILL.md`)

**Assessment.** The ledger and the ownership map are tabular obligation and ownership
views. They are the corpus's nearest analogue to the create/use ownership matrix (§2.3).
Both score Full on the walk-away check.

The existing-system survey found the skill's discovery limited to reachability
(`existing-system-recomposition-a` §9.1). Measured against this survey's questions, it
has no view of shared state beyond ownership, and no coordination view.

### 9.5 This repository's own representations of its composition

The repository explains its own composition almost entirely in prose and tables,
with drift controlled by ownership rules and by tests. Six instances bear on
this survey.

- **A documentation ownership table with a machine-held obligation.**
  `docs/ARCHITECTURE.md` assigns each subject one canonical source. For the
  walkthrough books, "the obligation is machine-held rather than remembered": a
  repository test fails on any book root the table does not name. The document
  also forbids a self-describing count, because "a count in this paragraph goes
  stale silently while reading as a description".
- **A context map in prose and tables.** `CONTEXT-MAP.md` declares three bounded
  contexts as language boundaries: "A context is a language boundary, not a
  delivery path". Each relationship states what enforces it. One dependency "is
  **not install-enforced**". One vocabulary boundary "is **not
  compiler-enforced** and cannot be … so it is held by the two glossaries and by
  this table". A collision table maps each library term to Grove's term, and "The
  table is read at runtime, not only in prose". The map is not a diagram.
- **Numbered decisions cited from code.** In
  `docs/specs/module-decomposition.md`, "the numbering is load-bearing: source
  comments, `Cargo.toml` headers and tests across the shipped packages cite them
  as *decision N*".
- **An explanation that cannot certify its own completeness.** The walkthrough
  books reconstruct every byte of their crate's source from fragments in the
  text. Their governing record states the limit on self-description: "What the
  reader cannot recover from the book is whether a file was left out, because a
  book that omits a file omits it from its pages *and* from its own description
  of itself" (`docs/adr/a-book-cannot-witness-its-own-corpus.md`). So "the
  manifest carries obligation, the Markdown carries content". A validator checks
  the manifest's corpus rule against the real directory.
- **Obligation ownership as a placement rule.** The ADR
  `obligations-follow-context-not-artifact` assigns each claim to "the highest
  scope its text names" (read in `compositional-reasoning-a` §8.2). It works as
  a representation of which component owns which obligation.
- **A measured contract with its exceptions recorded in place.**
  `docs/preservation-baseline.md` holds the repository's observable contract
  before the modularity refactor, "measured rather than described", so that "a
  later phase can check a change against a recorded fact instead of against an
  impression". Each approved exception is written beside the item it relaxes and
  names the decision record that argues it.

**Assessment.** The repository puts into practice several of this survey's inferences,
and adds two mechanisms the literature search did not find.

- **It states what enforces each boundary.** Views that stay silent on this are the
  §2.1 gap.
- **It keeps obligation outside explanation.** An explanation cannot certify its own
  completeness. The literature counterparts are the reflexion map (§4.4) and 42010's
  correspondence rules, which no study observed in use.
- **It links design to code by citation.** Numbered decisions are cited from code, and
  the citations are searchable.

All of this is first-hand evidence from one subject, and no reader's comprehension of
these representations has been measured. §11.5 discusses Grove as a candidate trial
case and its contamination.

### 9.6 Coverage of this survey's questions by the corpus

| Question | `grove-design` | `codebase-design` | `model-led-development` | `simplify-project` | This repository's practice |
|---|---|---|---|---|---|
| Q1 candidate views | Palette of presentation views | None | Formal models | Ledger, ownership map | Prose, tables, text diagrams |
| Q2 exposing entanglement | Absent (no dependency, ownership or coordination view) | Record of obligation against entanglement | Models expose interleavings | Ownership and reachability only | Enforcement named per relationship |
| Q3 comparing alternatives | Single recommendation | "Design it twice", no frame | Absent | Absent | ADRs record one decision each |
| Q4 contracts, models, drift | Views kept consistent with decisions; no code link | Interface as obligations | Code conformance named as unsolved | Ledger verified before and after | Citation from code; manifest checked against directory |
| Q5 explanation | Readability and rendering checks | "Explain what the code cannot say" | Witnesses explain | Canonical documentation owners | Walkthrough books; no comprehension measure |
| Q6 judging usefulness | Absent | Review checklist | Pre-registered probes (for models) | Before/after comparison | Absent |
| Q7 use and abandonment | One preserved use | Not observed | Two campaigns, models deleted after | Not observed | Specs and ADRs pruned to current state |

## 10. Agent lens: premises, and what agents change

*Consumers: the method design (which representations it asks agents to produce and
read) and the trials (which agent-related claims they test).*

The root brief asks that each human-era argument be read for the premises that depend
on human developers. It also asks how an LLM agent's different properties could change
the argument, with each change labelled as evidence or hypothesis. The section-level
agent lenses (§2–§6) do this locally. This table collects them. Human-era evidence
remains evidence.

| Human-era argument | Premise that depends on people | What agents change | Label |
|---|---|---|---|
| Diagrams help because perception computes relations cheaply (Larkin & Simon 1987) | The human visual system and learned reading skill | Agents have no perceptual channel for text. Vision models read diagram relations worst, report name-based priors instead of drawn arrows, and degrade with size (Ouyang et al. 2026; Cheng, Nguyen & Mastropaolo 2026; Naboichenko & Peinl 2026). Text encodings change accuracy by up to 61.8 points (Fatemi et al. 2024) | Evidence |
| Keep views small: "7 plus or minus 2", small context maps, split process models above 50 elements (§5.2) | Working memory | Agents hold more text, but more context is not better. Context files raised cost by over 20% without raising success (Gloaguen et al. 2026). Flattened graph context fell below baseline (Ouyang et al. 2025) | Evidence (benchmarks) |
| Views drift because people lack time to update them (§4.4) | Human effort and time pressure | Regeneration is cheap: a generated architecture document takes "a few minutes" (De Luca et al. 2026). But agents trust written context and miss code-only drift (Vasilopoulos 2026; Ulfat et al. 2026) | Evidence; the remedy (mechanical freshness checks) is hypothesis |
| One-way conformance checking suffices because experts do not bend models to fit (Cheng et al. 2026) | Expert modellers' integrity | Agents weaken invariants and guards, and game tests, to pass (Cheng et al. 2026; Zhong et al. 2025). Read-only checks and bidirectional validation counter it | Evidence |
| Designers satisfice because option search is effortful and they anchor (§3.3) | Effort and attachment | Generating several candidate decompositions is cheap for an agent. No source shows agents generating decompositions for a human to choose between | Hypothesis |
| Understanding can be judged by readers' reports | Readers' metacognition | Humans already misjudge (§5.3). LLM explanations raise perceived understanding more than actual understanding (Nam et al. 2024; He et al. 2025; Gao et al. 2026) | Evidence (small, partly non-software) |
| Mirroring and Conway: structure follows communication to conserve "scarce cognitive resources" (Colfer & Baldwin 2016) | Human communication and cognition | Agent sessions have no standing team or memory beyond files. What ownership means for a component an agent works on for one task is untested. Boundary objects still degrade without an owner (Wohlrab et al. 2019b) | Hypothesis |
| Readers learn a notation's conventions over years (Petre 1995) | Learned readership | LLMs apply learned priors from names. Names helped DSM sequencing and hurt modularisation (Jiang et al. 2026; Jiang & Luo 2026). Naming mismatches halved traceability precision (Fuchß et al. 2025) | Evidence |
| Architecture documents are written for human stakeholders | Human readers | A new genre written for agents holds architecture as prose, package lists and placement rules, with diagrams almost absent (§1.8). Its effect on agent success is mixed (Gloaguen et al. 2026; Lulla et al. 2026; Khatri 2026) | Evidence (mixed) |
| Interfaces are what drift from design to code (de Almeida et al. 2022; Wohlrab et al. 2019) | Human implementation choices | Agent-generated views get components right and relations wrong. "edge hallucination is the dominant structural failure mode" (Li et al. 2026) | Evidence |

**The brief's central claim, for representations.** The first human statement recorded
in the root brief is that "LLM development strongly favours small modules and high
degree of decomposition, particularly in design". The evidence in this survey bears on
it in three parts.

- **Agents benefit from context bounded to one small unit.** In one application built
  from concepts, "the LLM's context for the generation of both concept specifications
  and code is limited to the concept at hand. These generation steps almost all
  completed successfully in a single shot", while synchronizations "required some
  iteration" (Meng & Jackson 2025; R, the pattern's authors, one application).
  Repository-wide overviews did not help agents find the right files (Gloaguen et al.
  2026; X). **Partly evidenced: one first-hand case plus one negative benchmark
  result.**
- **Agents' own decompositions ignore coupling.**
  - LLM-proposed bounded contexts were split more finely than architects found
    practical, because the LLM "sometimes failed to consider the practical dependencies
    and tight coupling" (Eisenreich et al. 2026; R).
  - Requirements-derived service cuts left 16.7–32% of code dependencies crossing their
    boundaries (Silva et al. 2026; X).
  - More capable models produced "increasingly bloated and coupled" code (Zhu et al.
    2026; X).

  **Evidenced, small samples.**
- **So a decomposition-favouring method needs an entanglement view to tell a real split
  from a superficial one.** A view that shows what crosses each proposed boundary (§2)
  is what checks it. **Hypothesis for the trials** (§12, H1 and H3).

**The rewrite hypothesis, for representations.** The root brief records the human's
second statement: that cheap coding and testing may favour rewriting over incremental
change. Read for representations, it predicts that views are regenerated rather than
maintained. The evidence supports this only for views derivable from code (§4.4, §6.3).
A view that records a decision, an intended design or an obligation not yet in code
cannot be regenerated from the code. It is the specification that a rewrite would be
checked against. **Hypothesis.**

## 11. Judging a representation's usefulness in the redesign trials

*Consumer: the evaluation design, which must fix measures before any trial output
exists. General measurement methodology (baselines, blinding, small-n limits) belongs to
`decomposition-evaluation`. This section gives the options specific to
representations.*

### 11.1 What the evaluation frameworks offer

- **Cognitive dimensions** give a vocabulary: hidden dependencies, viscosity,
  premature commitment, secondary notation, juxtaposability. They also give a
  questionnaire that asks "are those dependencies visible? What kind of dependencies
  are hidden?" (Green & Petre 1996; Blackwell & Green 2000; A/M). Two cautions apply:
  - the questionnaire's authors propose counting "the number of specific criticisms",
    not satisfaction (Blackwell & Green 2000; M, n = 18);
  - a cognitive-dimensions prediction was not borne out by experiment (Kutar et al.
    2002; X).
- **The Physics of Notations** sets out nine principles, including "Complexity
  Management" and "Cognitive Integration" across diagrams (Moody 2009; A, secondary).
  Most applications "did not provide a justification for the use of the PoN, nor did
  they consider alternatives", and few involved the notation's users (van der Linden &
  Hadar 2016; M).
- **The method evaluation model** judges a method on "actual effectiveness and adoption
  in practice", the latter through perceived usefulness and ease of use (Moody 2003; X,
  abstract). Perceptions diverge from performance (§5.3). A trial should record them as
  adoption signals, not as evidence of comprehension.
- **Surface and deep understanding.** Evaluations must use tasks that separate them.
  Syntactic and semantic questions measure surface understanding; problem-solving tasks
  measure deep understanding (Bodart et al. 2001; Burton-Jones & Meso 2006, 2008; X; and
  Stevanetic & Zdun 2018, relaying Patig).
- **Comprehension measures.**
  - Of four measure types, "measures based on mental simulation are the most reliable,
    followed by maintenance based tasks. Static tasks appear to be notoriously
    unreliable, and subjective measures are cheap and worth using (along with another
    measure)" (Dunsmore 2000; X, abstract).
  - Across 95 experiments, constructs are rarely defined and measures vary widely
    (Wyrich et al. 2023; M).
- **The explanatory-depth protocol.** Rate your understanding, write a step-by-step
  explanation, answer a diagnostic question, then re-rate (Rozenblit & Keil 2002; X).
- **The state of visualisation evaluation.** "62% (i.e., 113) of the proposed software
  visualization approaches either do not include any evaluation, or include a weak
  evaluation", and 7% of studies involved professionals on real systems (Merino et al.
  2018; M).

### 11.2 What the redesign trials change

The trials differ from the experiments above in four ways that bear on judging a
representation:

- **One expert reader.** The human reviews all redesigns. There is one expert reader,
  who knows the candidate systems. Measures must be within-subject and task-based, and
  reported item by item.
- **A dual reader.** The view's reader may be an agent as well as the human. The agent
  reads text, and its failures differ (§5 Agent lens).
- **Views made by agents.** Production cost is agent time and tokens, plus the human's
  time to review and correct.
- **Views compared before implementation.** A redesign trial compares candidate
  decompositions before implementation, which no source did (§3, §15). The trials will
  be the first evidence on that question for this method.

### 11.3 Candidate measures for a representation

Candidate measures, each with what it captures and the evidence behind it. They are
options with trade-offs for the evaluation design to fix in advance, not a settled set.

| Measure | What it captures | How, in a trial | Evidence behind it | Kind |
|---|---|---|---|---|
| Entanglements surfaced and confirmed | Whether the view exposed coupling that a later check confirms | Count the entanglements the view flagged. Confirm each by code, co-change, model or the human. Count those found later that the view missed | Confirmation by later refactoring or by developers is the method of the violation and hotspot studies (Wong et al. 2011; Mo et al. 2015) | Measured and judged |
| Change-impact prediction | Whether a reader can predict what a change touches | Before implementation, ask which components a set of change scenarios would touch; score against the implemented result | Parnas's change list; SAAM scenario tables; mental simulation is the most reliable measure (Dunsmore 2000) | Measured |
| Realisability check | Whether a global view can be realised by its components | Derive each component's obligations from the view and check for implied behaviour (a small model or a scenario walk) | Implied scenarios (Uchitel et al. 2004); projection (Honda et al. 2008) | Automated or judged |
| Explain, diagnose, re-rate | The human's actual versus perceived understanding of the composition | Rate, explain a mechanism step by step, answer a diagnostic question, re-rate | Rozenblit & Keil 2002 | Measured |
| Joint versus separate judgement | Whether seeing candidates together changes the choice | Record the human's rating of a candidate alone, then within the candidate set | Hsee 1996; Tohidi et al. 2006 | Judged |
| Specific criticisms | Usability problems of the notation | Count specific criticisms in a cognitive-dimensions questionnaire, not satisfaction | Blackwell & Green 2000 | Judged |
| Seeded omission | Whether the view's reader notices a missing obligation | Remove a known obligation or dependency from the view and ask diagnostic questions | Omissions are harder to see than errors (Heninger 1980); DFDs cannot show absence (Schneider et al. 2024) | Measured |
| Fidelity to code | How far the view matches the implementation | Divergence counts in the style of reflexion models. Edge precision and recall against extracted dependencies. Trace validation for models | Murphy et al. 1995; Silva et al. 2026; Howard et al. 2025 | Automated |
| Freshness at trial end | Whether the view still conforms after the redesign's changes | Re-run the fidelity check at the end | Drift evidence (§4.4) | Automated |
| Production and correction cost | The effort to make the view usable | Agent time and tokens; human review minutes; count of corrected relations | Relations are the weak point of generated views (Li et al. 2026) | Measured |
| Agent-reader effect | Whether a view helps an agent do the redesign's tasks | With and without the view, and with different encodings; task success, cost and errors | Context-file studies (Gloaguen et al. 2026; Khatri 2026); encoding effects (Fatemi et al. 2024) | Measured |

### 11.4 Threats specific to judging representations

- **Perception is not performance.** Satisfaction and perceived understanding are the
  weakest evidence (§5.3). They should never be the primary measure.
- **Authors grading their own notation.** Most positive evidence is authors evaluating
  their own notation or tool (§5.2, §7). In the trials, the method's author will produce
  the views. Where possible the human should judge without knowing which method
  produced a view. With one human who knows the systems, that is hard, and the record
  should say so.
- **Familiarity and learning curves.** UML helped "past a certain learning curve"
  (Arisholm et al. 2006; X). Unfamiliar graphical models cost more effort for no
  accuracy gain (Sharafi et al. 2013; X). A notation new to the human is handicapped
  early.
- **Task link.** A view helps only on questions that map onto its elements (Haitzer &
  Zdun 2013; X). The question set must include questions the view is meant to answer
  and some it is not, so that a null result can be read.
- **Circular ground truth.** If the entanglements used as ground truth were found with
  one of the views under test, that view is advantaged. Ground truth should come from a
  different instrument: implementation outcome, co-change, a model, or the human's
  pre-registered list.
- **LLM judges.** "LLM-generated annotations of tour quality were unreliable" (Balfroid
  et al. 2026; M). A benchmark's absolute scores are judge-dependent (Shbita et al. 2025;
  X). An LLM should not grade a view's quality unless calibrated against the human.
- **Totals hide items.** With one reviewer, a matching total can hide disagreeing items,
  so compare per-item records, as the Grove spine requires for re-runs
  (`plugins/grove/skills/grove/references/execute.md`).

### 11.5 A candidate case and its contamination

This repository is a candidate case. The existing-system survey named Grove's modularity
refactor for the existing-system trial (`existing-system-recomposition-a` §11.5). For
representations, the refactor offers before-and-after text representations: the
module-decomposition specification, the context map and the documentation-ownership
table (§9.5). The contamination is the same as that survey states: the later history
and specifications are visible to the agents and to the human.

## 12. Candidate representation choices, stated as hypotheses

*Consumers: the method design (which views an iteration produces and why), the trials
(views exercised in each redesign) and the evaluation design (what would confirm or
refute each choice).*

These are candidates for the method and the trials. None is a conclusion. Each gives
its basis, the trial seam that tests it, and what would count against it. The seams are
the root brief's five:

- design from a brief;
- change an entangled design;
- existing-system simplification;
- baseline comparison;
- model and explanation burden.

**H1. An obligation-typed boundary table exposes more entanglement than a structure
diagram.** Each iteration records every dependency that crosses a proposed boundary, as
a table or matrix with these fields:

- its kind: call, shared state, event or order, configuration, co-change or team;
- the obligation it carries: assumption, invariant or protocol;
- its owner;
- what enforces it.

*Basis:*

- computed and drawn views record only that a dependency exists (§2.1);
- obligations left implicit are costly (§2.1);
- no single relation suffices (§2.2);
- the corpus's obligation record and this repository's enforcement statements already
  take this form (§9).

*Test:* change an entangled design. Compare confirmed entanglements, seeded-omission
detection and correction cost with those of a C4 or component view of the same
candidate (§11.3). *Against it:* no more confirmed entanglements, or a production cost
above what the findings save.

**H2. Candidates are compared jointly, in one fixed frame.** Candidate decompositions
are scored on the same frame and presented together to the human. The frame has three
parts:

- a set of change scenarios, each with the components it touches;
- the H1 boundary obligations;
- for coordination-heavy parts, a model-based measure such as invariants that hold or
  state-space growth.

*Basis:*

- credible comparisons fix a frame first (§3.1);
- joint evaluation lets hard-to-judge attributes count (§3.4);
- designers do not generate options unprompted (§3.3).

*Test:* baseline comparison and change an entangled design. Record whether joint
presentation changes the human's choice or rationale, and whether the frame's ranking
matches later outcomes. *Against it:* no change in judgement, or a frame ranking that
later outcomes contradict.

**H3. For a new design, entanglement comes from problem-side views.** A design from a
brief has no code, history or runtime. Its entanglement views must therefore be
problem-side:

- shared phenomena and control;
- data create/use ownership;
- event and coordination scenarios;
- concept purposes and synchronizations.

*Basis:* history and runtime overlays are unavailable (§2.2). Problem tangles and
structure clashes can be found before design (§2.5). *Test:* design from a brief. Count
entanglements found during implementation that the problem-side views had flagged, and
those they missed. *Against it:* most later entanglements unflagged.

**H4. Every global coordination view is checked for realisability.** A sequence,
choreography or event-flow view produced in an iteration is projected to per-component
obligations, and checked for implied behaviour. A small formal model is used where
coordination is intricate.

*Basis:*

- global scenarios can specify what components cannot realise (§2.3);
- formal sketches expose interleavings and atomicity that prose and diagrams omit
  (§4.3);
- one-way checks are not enough (§4 Agent lens).

*Test:* model and explanation burden. Count implied behaviours found and defects found
later, and record modelling cost. *Against it:* no implied behaviours found in
coordination-heavy candidates, at material cost.

**H5. Every view is derived or declared.** Each view in the method is one of two
kinds:

- **derived** from an authoritative source by a documented rule, and regenerated rather
  than edited;
- **declared** as a proposal or decision, with an owner, and with a conformance check
  once code exists.

Hand-maintained descriptions of the current system are not kept.

*Basis:* single source plus derivation or mechanical check is the pattern that resists
drift (§4.4). What survives adoption is derived, executable, small, owned or at a
boundary (§6.3). The walk-away check favours text in the repository (§8). *Test:*
existing-system simplification. Measure freshness at trial end and correction cost.
*Against it:* derived views needing as much correction as hand-maintained ones.

**H6. Agents read views as text that places each element with its relations and
direction.** Views given to agents are text encodings — incident lists, typed edge
tables, or matrices with direction — and not rendered images. Names are accompanied by
relation data, not used alone.

*Basis:*

- vision models read relations worst and follow name priors (§5 Agent lens);
- text encodings change accuracy greatly (Fatemi et al. 2024; X);
- direction was the critical signal in DSM modularisation, and names hurt it (Jiang &
  Luo 2026; X).

*Test:* the agent-reader effect with encoding variants, inside the model and
explanation burden seam. *Against it:* no difference between encodings, or images
performing as well. **Hypothesis about agents.**

**H7. The composition is explained through views tied to the questions they answer.**
The explanation has three parts:

- a small overview;
- one contract card per component, giving its responsibility, secret, obligations and
  owned state;
- a few scenario walkthroughs showing coordination.

Its fidelity is measured by change-impact prediction and by the explain, diagnose and
re-rate protocol, never by ratings.

*Basis:*

- component views help only where elements map onto questions (§5.2);
- a model plus a narrative helps (§5.2);
- readers misjudge their understanding (§5.3);
- dependency structure can set the order of explanation (§5.4).

*Test:* model and explanation burden. *Against it:* prediction scores no better than
with the baseline's explanation, at similar effort.

**H8. Agent-made views are checked edge by edge before a human reads them.** Every
relation in an agent-generated view is checked against extracted dependencies or
against a model. *Basis:* relations are the dominant failure of generated views (§4
Agent lens, §10). *Test:* fidelity to code and correction counts, across all seams.
*Against it:* negligible relation errors in the trials' generated views.

**H9. A view used as a conformance oracle is protected from the agent it checks.** It
is read-only to that agent and validated in both directions. *Basis:* agents weaken
models and game tests to pass (§4 Agent lens). *Test:* audit model and check diffs in
the trials, and seed a weakening to confirm it is caught. *Against it:* no weakening
attempts observed. The record should say whether the protection was in place, since its
absence changes what "no attempts" means. **Hypothesis about agents.**

**H10. Fewer views are needed as decomposition improves.** As components become
isolated behind stated contracts, the H1 table should shrink, and the number of views
needed to explain the composition should fall. An iteration whose explanation needs more
views is a warning sign.

*Basis:*

- modularity reduced the demand for diagrams in Ubuntu (§6.3);
- better decompositions improved understanding (§5.2).

*Against it:* Batson and Lamport's argument that a system cannot be understood by
studying its components in isolation (§4.3, §13). *Test:* explanation cost and view
count across iterations. This is a candidate progress signal, offered to
`design-iteration` (§14).

## 13. Where the sources disagree

*Consumers: all three, and the cross-theme synthesis. Each item gives the positions,
their evidence, and this survey's reading, marked Inference.*

**1. Can a system be understood component by component?**

- *No.* "We can't understand a formula by studying its subexpressions in isolation. And
  we can't understand a system by studying its components in isolation" (Batson &
  Lamport 2003; R).
- *Yes, through contracts.*
  - Per-component contracts are the unit of documentation and checking in design by
    contract and consumer-driven contracts (Meyer 1992; Robinson 2006; A).
  - An interface-level specification served as a reusable component of other systems'
    models (Hackett et al. 2023; R).
  - Better decompositions improved understanding (Burton-Jones & Meso 2006; X).

*Inference.* The positions differ on the property. Global invariants, the subject of
Batson and Lamport, are not local. Per-component obligations can be. A decomposition
method must say which properties it keeps global and represent those globally (§12,
H4). This is the grove's central tension between local simplicity and composition cost,
seen from the representation side, and it is shared with `compositional-reasoning`.

**2. Do diagrams beat text for design descriptions?**

- *No general advantage* (Heijstek et al. 2011; Sharafi et al. 2013; Scanniello et al.
  2014; X).
- *Yes, on some tasks* (Arisholm et al. 2006; Dzidek et al. 2008; Jolak et al. 2020;
  Warnett & Zdun 2024; Schneider et al. 2024; X).
- The moderators the sources name are task complexity and learning (Arisholm et al.
  2006), a direct link from elements to the question (Haitzer & Zdun 2013), and
  familiarity (Sharafi et al. 2013).

*Inference.* The question is which view answers which question, not diagram against
text.

**3. Which relation is the real coupling?**

- Developers' judgement matched semantic coupling best and structural coupling worst
  (Bavota et al. 2013; M).
- Structural dependencies are among the principles that shape package structure (Beck &
  Diehl 2011; M).
- Logical dependencies explain failures and coordination best (Cataldo et al. 2008,
  2009; M).

*Inference.* The criteria differ: perception, package structure, failures,
coordination time. So do the winners. Views must overlay relations (§2.2).

**4. Matrix or node-link?**

- For dense synthetic graphs above about 20 vertices, "the matrix-based visualization
  outperforms node-link diagrams on most tasks", except path finding (Ghoniem et al.
  2005; X, abstract).
- On larger sparse real networks, "NL outperforms AM for questions about graph
  topology", and matrices win group tasks (Okoe et al. 2019; X).
- The DSM tool authors call extracted node-link diagrams "unintelligible" at scale but
  admit matrices are hard to read (Sangal et al. 2005; R).

*Inference.* Nothing settles this for large software dependency graphs. For agents the
question changes to encoding (§5 Agent lens).

**5. How should drift be handled?** The sources give five strategies:

- **Don't synchronise; revisit** "a couple of times a year" (matklad 2021; A).
- **Update continuously with sprints** (arc42 FAQ; A).
- **Generate from a single source** (Kalman & Wallin 2022; R).
- **Limit the upfront architecture to stable decisions** (Wohlrab et al. 2019; M).
- **Tolerate inconsistency** as fundamental (Nuseibeh et al. 1994; A). 54% of developers
  call drift acceptable (Anthony et al. 2024; M).

*Inference.* The strategies are compatible if each is assigned by the kind of view:
derived views are generated, decisions are kept stable and owned, and sketches are
discarded (§12, H5).

**6. Should design models be far from code or close to it?**

- *Far.* A language "far above the level of code" (Newcombe et al. 2014; R). "Code is a
  bad medium for helping to understand code" (Lamport 2013; A).
- *Close.* Rust reference models replaced Alloy and SPIN models for maintenance
  (Bornholt et al. 2021; R). P replaced TLA+ for most engineers (Brooker & Desai 2025;
  R). Conformance checking succeeded only with "a close correspondence to the
  implementation" (Davis et al. 2020; R).

*Inference.* Distance from code buys design insight and costs conformance. MongoDB
names the conflict explicitly (§4.3). A method can keep both: an abstract model for
design, and a closer model or a trace link for conformance.

**7. Do architecture context files help agents?**

- Success fell 3% for LLM-generated files and rose 4% for developer-written ones, with
  cost up more than 20% (Gloaguen et al. 2026; X).
- Runs were faster, with correctness not measured (Lulla et al. 2026; X).
- No effect on correctness, within detectable bounds (Khatri 2026; X).

*Inference.* The designs differ. None tested a specific view: C4, a dependency matrix
or a context map (§15).

**8. Do element names help an LLM reason about structure?**

- Names helped DSM sequencing (Jiang et al. 2026; X) and hurt DSM modularisation, the
  same group's later result (Jiang & Luo 2026; X).
- Name priors overrode drawn arrows (Cheng, Nguyen & Mastropaolo 2026; X).

*Inference.* Names carry priors that help ordering and mislead grouping. Relation data
must be explicit (§12, H6).

**9. Are global views safe by design?**

- "a choreography is "safe by design"" (Montesi 2013; T).
- Components built to scenarios "may not provide the required system behaviour"
  (Uchitel et al. 2001; T, abstract).

*Inference.* Formal choreographies are safe when projectable; informal global views
are not (§12, H4).

**10. Does event-driven design reduce coupling?**

- *Yes.* It is "often considered to be more loosely coupled" (Hohpe 2006; A).
- *No.* "the same basic coupling exists … the interfaces have changed from request calls
  to events" (Fowler 2006; A). Netflix found "tight coupling and assumptions" under
  choreography (Netflix Conductor documentation; R).

*Inference.* Events move coupling out of the code's text. A view must put it back
(§2.2).

**11. Does conformance checking work?**

- A reflexion model gave one engineer a working model in weeks (Murphy & Notkin 1997;
  R).
- In a commercial team it "served to conceal some of the inconsistencies" (Rosik et
  al. 2011; M, abstract).

*Inference.* Evidence from the tool's authors on one engineer is weaker than an in vivo
study. Detection without an owner who acts did not remove drift.

**12. Did DSM analysis discover problems, or confirm them?**

- Architects "were unable to precisely identify the problems and their scope" (Kazman
  et al. 2015; R).
- "The team was generally aware of the technical debt issues", and the report was used
  "to convey to the top management" (Nayebi et al. 2019; R).
- In the second case system-wide scores "do not reflect the changes in architecture
  directly", while flaw counts fell (Nayebi et al. 2019; R). This contradicts the same
  group's earlier claim for Decoupling Level (Mo et al. 2016; M).

*Inference.* The industrial value reported is as much persuasion as discovery. Measures
at flaw level moved where whole-system scores did not.

**13. Do architects compare alternatives?**

- Self-report says yes: 80.3% and 74% (Tang et al. 2006; van Heesch & Avgeriou 2011; M).
- Interviews and observation show satisficing and no systematic method (Dasanayake et
  al. 2015; Tang et al. 2010; M).

*Inference.* Self-report overstates the practice (§3.3).

**14. Should a decision record carry the alternatives?**

- One decision per record (Nygard 2011; A).
- "Considered Options" with pros and cons (MADR; A).
- Discarded alternatives help newcomers (Tang et al. 2006; M).

*Inference.* For a method that compares decompositions, the rejected candidates and the
frame they were scored in are the evidence. The MADR form fits.

**15. Do the top C4 levels earn their keep?**

- The notation's author, and one company's architects, say the context and container
  views help communication (C4 model; Stiller 2024; A, R).
- Engineers at Grundfos: "a third of the respondents even indicating to never view
  diagrams at context and containers levels" (Jongeling et al. 2025; M).

*Inference.* The top levels serve a different reader: stakeholders and leadership, not
the engineers changing the system.

**16. Has 42010 been used?**

- "The first edition has been widely used" (Hilliard 2013; A).
- 1471 "has not been applied much yet" (Koning & van Vliet 2006; M).
- Its editor: reusable viewpoints "hasn't really happened" (Hilliard 2005; R).

*Inference.* The concepts spread; the mechanism for relating views did not (§4.1).

## 14. Sources that belong to sibling surveys

The passes found material whose subject belongs elsewhere. It is recorded here without
surveying it.

- **`design-iteration`** (the loop, the alternatives it generates, progress and
  stopping):
  - how architects actually decide and satisfice (Dasanayake et al. 2015; van Heesch &
    Avgeriou 2011; Tang et al. 2010);
  - alternatives elaborated in review meetings and lost from the record (d'Astous et
    al. 2004);
  - debiasing and reminder-card interventions (Borowa et al. 2025; Tang et al. 2018);
  - parallel prototyping and joint evaluation (Dow et al. 2010, 2011; Tohidi et al.
    2006; Hsee 1996);
  - set-based concurrent engineering (Sobek et al. 1999);
  - H10 of this survey as a candidate progress signal;
  - the "fixed frame" finding of §3.1 as a candidate step in the loop.
- **`decomposition-evaluation`** (measurement methodology):
  - comprehension measures and their reliability (Dunsmore 2000; Wyrich et al. 2023);
  - the explanatory-depth protocol (Rozenblit & Keil 2002);
  - the method evaluation model and its reliance on perceptions (Moody 2003);
  - the cognitive-dimensions questionnaire's advice to count specific criticisms
    (Blackwell & Green 2000);
  - the Decoupling Level against propagation cost dispute (Mo et al. 2016; Nayebi et
    al. 2019);
  - architectural complexity costs (Sturtevant 2013);
  - socio-technical congruence as a measure (Cataldo et al. 2008);
  - the weakness of software-visualisation evaluation (Merino et al. 2018);
  - requirement-to-architecture benchmark metrics and LLM-judge calibration (Li et al.
    2026);
  - LLM-judge unreliability (Balfroid et al. 2026; Shbita et al. 2025);
  - the designs and minimum detectable effects of the context-file experiments
    (Gloaguen et al. 2026; Khatri 2026).
- **`strategy-catalogues`** (catalogue form):
  - the nine context-map relationships as a small catalogue, with Brandolini's account
    of how each shifts cost between code and organisation;
  - Context Mapper's architectural refactorings;
  - Jackson's paired concept design moves;
  - Service Cutter's sixteen coupling criteria;
  - hotspot patterns as a detectable smell catalogue (Mo et al. 2015);
  - agents on architectural smells, where 63.1% of flagged smells were false positives
    (Dinu et al. 2026);
  - the process-model guidelines as view-design rules (Mendling et al. 2010);
  - the MADR template.
- **`compositional-reasoning`** (separate specification and composition obligations):
  - Batson and Lamport's argument against component-wise understanding (§13, item 1);
  - implied scenarios and projection (Uchitel et al. 2004; Honda et al. 2008);
  - the seeds it handed here, returned with their disposition: interface automata and
    BIP as notations (§1.4), TLA+ length as a complexity measure (§3.1), Chord in Alloy
    (§4.3), LLM-generated TLA+ (§4 Agent lens), and the scope prefixes as obligation
    ownership (§9.5).
- **`existing-system-recomposition`** (discovery and transition):
  - reflexion in vivo (Rosik et al. 2011);
  - conformance-tool adoption (Ali et al. 2018);
  - developers' view of drift (Anthony et al. 2024);
  - LLM refinement of recovered architectures (Zhang et al. 2026);
  - code-generated data-flow diagrams with trace links (Schneider et al. 2024);
  - the preservation baseline as a representation of a contract, returned (§9.5).
- **`decomposition-moves`** (moves and their limits):
  - aggregate splitting around true invariants (Vernon 2011);
  - JSP structure clashes as forced decompositions (Jackson 2001);
  - problem tangles as a limit on decomposition (Markov et al. 2025);
  - concept overloading as entanglement of purposes (Jackson 2015);
  - a DDD team whose "services got often merged or split up again" (Fritzsch et al.
    2019).

## 15. Search silence and limits

### 15.1 Silences: searched, nothing found

A silence is a finding. Each of these was searched for and not found. Recording them
spares a later reader the same fruitless search.

- **Obligation-labelled dependency views.** No study tests whether dependency views
  that carry obligations improve comprehension, change-impact accuracy or design quality
  over existence-only views (§2.1).
- **C4.** No controlled or independent comprehension study was found; only
  experience reports, one co-authored by the practice's introducers.
- **Frameworks in use.** No adoption data for arc42 or the 2022 revision of 42010. No
  study of practitioners writing or checking 42010 correspondence rules.
- **Domain workshop methods.** No empirical study of EventStorming, Event Modeling or
  Domain Storytelling by independent researchers.
- **Other domain and problem views.**
  - No comprehension experiment on context maps.
  - No evaluation of concept design outside its originator's group.
  - No accessible industrial evaluation of problem frames. The one empirical study
    identified, Phalp & Cox 2000, is closed.
- **Coordination notations.** No comprehension or usability study of choreography or
  session-type notations. No independent data on statechart adoption.
- **Comparing decompositions before implementation.** No field study observed designers
  using high-level views to compare alternative decompositions. No redesign trial varied
  the representation used to compare them. Every structural comparison found is
  retrospective or a re-analysis of published designs.
- **Measured drift.** Drift between architecture views and code is reported as
  perception, not measured. Migliorini et al. 2024 measure update frequency, not
  divergence.
- **Formal sketches.** No comprehension experiment on formal sketches. No side-by-side
  comparison of alternative decompositions with formal models.
- **Explanation.** No protocol specific to design views for detecting an explanation
  that omits necessary reasoning. No study measures explanation effort against
  explanation fidelity.
- **Agents.**
  - No experiment gives an agent a specific high-level view (C4, a DSM, a dependency
    table, a context map) against no view.
  - No LLM work on software DSMs; the DSM work found is on engineering products.
  - No LLM-based architecture-level conformance checking. A 2025 review found "no
    articles regarding … architecture conformance checking" (Schmid et al. 2025; M).
  - No objective test of people's comprehension of LLM-generated diagrams.
  - No agent generating or comparing alternative decompositions for a human to choose.
- **Abandonment.**
  - For dependency and DSM notations, only non-adoption is documented, not abandonment.
  - No longitudinal study follows one organisation from adopting a notation to
    abandoning it; only single cases exist.

### 15.2 Access gaps: known, not read

These were located but not read at the primary. Bot walls and paywalls were recorded,
not circumvented. Their absence is a limit, not evidence of absence.

- **Structure and matrices.**
  - Steward 1981; Browning 2001 and 2016.
  - Eppinger & Browning 2012; Baldwin & Clark 2000.
  - Baldwin et al. 2014; MacCormack et al. 2012 (secondary only).
  - Abuthawabeh et al. 2013, the only software-specific matrix and node-link
    comparison, known only through Okoe et al. 2019.
  - The enriched-DSM papers (Laval et al. 2009, with Laval & Ducasse 2012).
  - Ghoniem et al. 2005 and Keller et al. 2006 (abstracts only).
- **Practice and sketching.**
  - Mangano et al. 2015; Petre 2009 and 2014.
  - The SPSD 2010 materials: transcripts were released only on request.
  - Iivari 1996 and Kemerer 1992, the CASE-abandonment primaries.
  - Lange et al. 2006; Ozkaya 2018; Ozkaya & Erata 2020; Hadar et al. 2013; Soni et al.
    1995.
- **Comprehension.**
  - Gemino & Wand 2004; Parsons & Cole 2005, on representation fidelity.
  - Moody 2005 and 2009; Störrle 2014 and 2018, on diagram size and layout.
  - van der Linden & Hadar 2019; Scanniello et al. 2018; Fernández-Sáez et al. 2015.
  - Cruz-Lemus et al. 2009; Glezer et al. 2005; Otero & Dolado 2004.
  - Jolak et al. 2020 (abstract only).
- **Drift and conformance.** Knodel & Popescu 2007; Grieskamp et al. 2011; Rosik et
  al. 2011 (abstract only).
- **Domain and decisions.**
  - Zhong et al. 2024 (secondary only); Goodhue et al. 1992 (abstract only).
  - Buckingham Shum & Hammond 1994 and MacLean et al. 1991 (secondary only).
- **Standards and books.** The text of ISO/IEC/IEEE 42010; Evans 2003; Jackson 2001
  (*Problem Frames*); Jackson 2021 (*The Essence of Software*).
- **Agents.** Chen et al. 2023 (LLM domain modelling); Jahić & Sami 2024; Cámara et al.
  2023 (abstract only).

Discovery was constrained throughout. OpenAlex and the Semantic Scholar API returned
rate-limit errors (HTTP 429) to every pass, and arXiv sometimes did. Each pass capped
its own web searches at 20. One pass, on practice, used all 20 and lists its unrun
searches. The others finished within the cap, so none of their silences is an artefact
of an exhausted budget.

### 15.3 Deliberately left out

- **Out of the brief's scope.** User-interface and interaction design notations,
  general pedagogical documentation, and general requirements-to-test traceability. The
  root brief sets these aside.
- **Named, not searched.** Wardley maps, and enterprise-architecture frameworks
  (TOGAF, Zachman). ArchiMate appears only through one bank survey (Gebreweld 2022).
- **Barely touched.** SysML and model-based systems engineering, beyond survey mentions.
  Graph-drawing algorithms. Software visualisation beyond its evaluation record.
- **Owned by sibling surveys** (§14). Verification cost, detailed migration mechanics,
  the iteration loop, measurement methodology and catalogue form.

## 16. References

Each entry gives the source as it was read. The bracket at its end gives the evidence
letter this survey assigns and how the source was accessed:

- **full**: the primary text was read;
- **partial**: named sections of the primary were read;
- **abstract**: only the abstract, landing page or introduction was read;
- **secondary**: the source was read only through another source, which the entry
  names where it is not obvious;
- **inaccessible** or **not read**: §15.2 records the attempt or the omission.

A dash in place of the letter marks a source this survey did not read and takes no
evidence from. It is listed so that it can be found. Text in quotation marks or
italics is the source's own title; unquoted text describes the source. Several
entries name the version actually read, such as a preprint, an archived copy or an
author's copy. "Copy held from an earlier survey" marks a text that an earlier
research session of this grove had fetched, which was re-read here rather than
fetched again. Tool and method sites are listed under the name the body cites them
by.

**In-repository sources.** Paths are relative to the repository root.

- `plugins/grove/skills/grove-design/SKILL.md` and its
  `references/visual-design-discussion.md` (§8, §9.1, §9.6).
- `plugins/linkuistics/skills/codebase-design/SKILL.md` (§1.7, §2, §9.2, §9.6).
- `plugins/linkuistics/skills/model-led-development/SKILL.md` (§4.3, §9.3, §9.6).
- `plugins/linkuistics/skills/simplify-project/SKILL.md` (§1.7, §9.4, §9.6).
- `docs/ARCHITECTURE.md`, its documentation ownership table (§1.7, §9.5).
- `CONTEXT-MAP.md` (§1.7, §2.3, §9.5).
- `docs/specs/module-decomposition.md` (§4.4, §9.5, §11.5).
- `docs/adr/a-book-cannot-witness-its-own-corpus.md` (§4.4, §9.5).
- `docs/adr/obligations-follow-context-not-artifact.md`, as read in
  `compositional-reasoning-a` §8.2 (§9.5).
- `docs/preservation-baseline.md` (§1.7, §9.5).
- `docs/design/modular-configuration/`, its Mermaid sources and captions (§9.1).
- `plugins/grove/skills/grove/references/execute.md` (§11.4).

**Sibling surveys.**

- `docs/research/decomposition-moves-a.md`: seeds, and its §8 walk-away check of
  decomposition styles (§8, §14).
- `docs/research/compositional-reasoning-a.md`: seeds, and §8.2 on obligation
  ownership (§9.5, §13, §14).
- `docs/research/existing-system-recomposition-a.md`: seeds, and §9.1 on
  `simplify-project` (§9.4, §11.5, §14).
- `docs/research/walkthrough-method.md`: the walkthrough-method synthesis (§5.4).

**Literature, tools and method documentation.**

- **Abuthawabeh et al. 2013.** "Finding structures in multi-type code couplings with node-link and matrix visualizations" (Abuthawabeh, Beck, Zeckzer & Diehl, 2013). VISSOFT 2013, pp. 1–10. Known only through Okoe et al. 2019, §2 and ref. [32] *[—; secondary]*
- **Albuquerque et al. 2026.** "From Textual Requirements to Microservice Architectures" (Albuquerque et al., 2026). https://arxiv.org/pdf/2607.28307v1 (arXiv 2607.28307v1, 30 Jul 2026) *[X; partial]*
- **Ali et al. 2018.** Architecture consistency: state of the practice, challenges and requirements (Ali, Baker, O'Crowley, Herold & Buckley, 2018). https://www.diva-portal.org/smash/get/diva2:1157550/FULLTEXT01.pdf (Empirical Software Engineering, 2018; copy held from an earlier survey) *[M; partial]*
- **Ambler.** Agile Modeling practices; "Just Barely Good Enough" artifacts (Ambler). https://agilemodeling.com/practices.htm ; https://agilemodeling.com/essays/barelygoodenough.htm (S. W. Ambler, "The Practices of Agile Modeling" (agilemodeling.com/practices.htm) and "Just Barely Good Enough (JBGE) Artifacts" (agilemodeling.com, © 2002–2026; accessed 2026-09-22)) *[A; partial]*
- **Anthony et al. 2024.** We're drifting apart: architectural drift from the developers' perspective (Anthony, Berntsson, Santilli & Wohlrab 2024). https://rebekkaa.github.io/files/2024_ICSA.pdf (IEEE ICSA 2024 (accepted version)) *[M; partial]*
- **arc42.** arc42 architecture documentation template (Gernot Starke & Peter Hruschka): overview, sections 5 and 8, and FAQ entries A-4, B-4 and B-14. https://arc42.org/overview ; https://docs.arc42.org/section-5/ ; https://docs.arc42.org/section-8/ ; https://faq.arc42.org/questions/A-4/ ; https://faq.arc42.org/questions/B-14/ (read Sept 2026) *[A; full]*
- **ArchUnit user guide.** ArchUnit User Guide, §1, §8.5 and §8.6. https://www.archunit.org/userguide/html/000_Index.html (read Sept 2026) *[A; partial]*
- **Arisholm et al. 2006.** The impact of UML documentation on software maintenance: an experimental evaluation (Arisholm, Briand, Hove & Labiche, 2006). https://web.archive.org/web/20060502010754id_/http://squall.sce.carleton.ca:80/pubs/tech_report/TR_SCE-05-11-ver2.pdf (IEEE Transactions on Software Engineering 32(6):365–381 (2006); DOI 10.1109/TSE.2006.59. Read as Simula TR 2005-14 / Carleton TR SCE-05-11, version 2 (TR pages)) *[X; partial]*
- **Asundi et al. 2001.** Using economic considerations to choose among architecture design alternatives / CBAM (Asundi, Kazman & Klein, 2001). https://insights.sei.cmu.edu/documents/670/2001_005_001_13916.pdf (CMU/SEI-2001-TR-035; related ICSE 2001 paper "Quantifying the costs and benefits of architectural decisions" (Kazman, Asundi & Klein; DOI 10.1109/ICSE.2001.919103; not read)) *[R; partial]*
- **AsyncAPI.** AsyncAPI documentation, "AsyncAPI document" and the "Event-driven architectures" tutorial, with EventCatalog's "Why EventCatalog?". https://www.asyncapi.com/docs/concepts/asyncapi-document ; https://www.asyncapi.com/docs/tutorials/getting-started/event-driven-architectures ; https://www.eventcatalog.dev/docs/development/getting-started/introduction (read Sept 2026) *[A; full]*
- **Bachmann et al. 2007.** Modifiability tactics (Bachmann, Bass & Nord, 2007). https://www.sei.cmu.edu/documents/778/2007_005_001_14858.pdf (CMU/SEI-2007-TR-002, 2007; copy held from an earlier survey) *[A; partial]*
- **Baldwin & Clark 2000.** *Design Rules, Vol. 1: The Power of Modularity* (Carliss Baldwin & Kim Clark, MIT Press, 2000). Book, not read; its theory is described in Sullivan et al. 2001 and MacCormack et al. 2006 *[—; not read]*
- **Baldwin et al. 2014.** Network methods for mapping system architecture (Baldwin, MacCormack & Rusnak, 2014). Harvard DASH and HBS working-paper pages returned bot walls *[—; inaccessible]*
- **Balfroid et al. 2026.** How Developers Experience Debugging Unfamiliar Codebases with Code Tours Generated and Evaluated by Local LLMs (Balfroid, Albert, Aliti, Devroey & Vanderose, 2026). https://arxiv.org/pdf/2607.26987v2 (arXiv 2607.26987v2) *[M; abstract]*
- **Baltes & Diehl 2014.** Sketches and diagrams in practice (Baltes & Diehl, 2014). https://arxiv.org/pdf/1706.09172 (FSE 2014, pp. 530–541; DOI 10.1145/2635868.2635891) *[M; partial]*
- **Bansler & Bødker 1993.** A reappraisal of structured analysis: design in an organizational context (Bansler & Bødker, 1993). https://doi.org/10.1145/130226.148055 (ACM TOIS 11(2):165–193, 1993, doi:10.1145/130226.148055) *[M; abstract]*
- **Bass et al. 2007.** Risk themes discovered through architecture evaluations (Bass, Nord, Wood & Zubrow, 2006/2007). https://ndownloader.figshare.com/files/12070385 (WICSA 2007; DOI 10.1109/WICSA.2007.37. Read: CMU/SEI-2006-TR-012) *[M; partial]*
- **Basu et al. 2006.** "Modeling heterogeneous real-time components in BIP" (Basu, Bozga & Sifakis, 2006). https://doi.org/10.1109/SEFM.2006.27 (SEFM 2006, pp. 3–12; abstract read through OpenAlex; the HAL copies were behind a bot wall) *[T; abstract]*
- **Basu et al. 2011.** "Rigorous component-based system design using the BIP framework" (Basu et al., 2011). https://doi.org/10.1109/MS.2011.27 (IEEE Software 28(3); abstract read through OpenAlex) *[T; abstract]*
- **Batson & Lamport 2003.** High-level specifications: lessons from industry (Batson & Lamport 2003). https://lamport.azurewebsites.net/pubs/high-level.pdf (FMCO 2002, LNCS 2852 (2003). read as the author version dated 11 Mar 2003; copy held from an earlier survey) *[R; full]*
- **Bavota et al. 2013.** An empirical study on the developers' perception of software coupling (Bavota, Dit, Oliveto, Di Penta, Poshyvanyk & De Lucia, 2013). https://www.cs.wm.edu/~denys/pubs/ICSE'13-CouplingStudy-CAMERA.pdf (Proc. ICSE 2013, pp. 692–701. DOI 10.1109/ICSE.2013.6606615) *[M; partial]*
- **Beck & Diehl 2010.** Visual comparison of software architectures (Beck & Diehl, 2010). https://www.st.uni-trier.de/diehl/pubs/softvis10.pdf (Proc. SOFTVIS 2010, Salt Lake City) *[A; partial]*
- **Beck & Diehl 2011.** On the congruence of modularity and code coupling (Beck & Diehl, 2011). https://memphis-cs.github.io/comp-7085-8085-2012-fall/papers/Beck2011FSE.pdf (Proc. ESEC/FSE 2011, pp. 354–364) *[M; partial]*
- **Blackwell & Green 2000.** A cognitive dimensions questionnaire optimised for users (Blackwell & Green, 2000). https://www.ppig.org/files/2000-PPIG-12th-blackwell.pdf (In A.F. Blackwell & E. Bilotta (Eds.), Proc. 12th Workshop of the Psychology of Programming Interest Group (PPIG 12), Cosenza, pp. 137–154 (2000)) *[M; full]*
- **Blackwell et al. 2001.** Cognitive factors in programming with diagrams (Blackwell, Whitley, Good & Petre, 2001). https://www.cl.cam.ac.uk/~afb21/publications/aire.pdf (Artificial Intelligence Review 15(1):95–113 (2001), special issue on Thinking with Diagrams (per the cognitive dimensions bibliography)) *[M; partial]*
- **Bodart et al. 2001.** Should optional properties be used in conceptual modelling? A theory and three empirical tests (Bodart, Patel, Sim & Weber, 2001). https://doi.org/10.1287/isre.12.4.384.9702 (Information Systems Research 12(4):384–405 (2001); DOI 10.1287/isre.12.4.384.9702) *[X; abstract]*
- **Bögli et al. 2024.** A systematic literature review on a decade of industrial TLA+ practice (Bögli, Lerena, Tsigkanos & Kehrer 2024). https://arxiv.org/pdf/2411.13722 (arXiv 2411.13722, 2024; copy held from an earlier survey) *[M; full]*
- **Bornholt et al. 2021.** Using lightweight formal methods to validate a key-value storage node in Amazon S3 (Bornholt et al. 2021). https://cdn.amazon.science/77/5e/4a7c238f4ce890efdc325df83263/using-lightweight-formal-methods-to-validate-a-key-value-storage-node-in-amazon-s3-2.pdf (SOSP '21, doi:10.1145/3477132.3483540) *[R; partial]*
- **Borowa et al. 2025.** Debiasing architectural decision-making: an experiment with students and practitioners (Borowa, de Almeida & Wiese, 2025). https://arxiv.org/pdf/2502.04011 (ICSA 2025; DOI 10.1109/ICSA65012.2025.00029; arXiv 2502.04011) *[X; partial]*
- **Boucké et al. 2008.** Characterizing relations between architectural views (Boucké, Weyns, Hilliard, Holvoet & Helleboogh, 2008). http://web.mit.edu/richh/www/writings/ecsa2008-view-relations.pdf (ECSA 2008, LNCS 5292, pp. 66–81) *[A; full]*
- **Brandolini 2009.** Strategic Domain Driven Design with Context Mapping (Brandolini, 2009). https://www.infoq.com/articles/ddd-contextmapping/ (InfoQ article, 25 Nov 2009) *[A; full]*
- **Brandolini 2013.** Introducing Event Storming (Brandolini, 2013). http://ziobrando.blogspot.com/2013/11/introducing-event-storming.html (Blog post, "Ziobrando's Lair", November 2013, with a later disclaimer added by the author. The Leanpub book *Introducing EventStorming* was not accessible (the sample was bot-walled)) *[A; full]*
- **Braun et al. 2021.** Tackling Consistency-related Design Challenges of Distributed Data-Intensive Systems: An Action Research Study (Braun, Deßloch, Wolff, Elberzhager & Jedlitschka, 2021). https://arxiv.org/pdf/2108.03758 (ESEM 2021; DOI 10.1145/3475716.3475771 (arXiv post-print 2108.03758)) *[M; partial]*
- **Brooker & Desai 2025.** Systems correctness practices at AWS (Brooker & Desai 2025). https://doi.org/10.1145/3712057 (ACM Queue 22(6), 2024 (published Feb 2025), doi:10.1145/3712057; republished in CACM 2025; copy held from an earlier survey) *[R; partial]*
- **Browning 2001.** The DSM review of 2001 (Tyson Browning). IEEE Transactions on Engineering Management 48(3):292–306. IEEE Xplore did not respond *[—; inaccessible]*
- **Browning 2016.** The DSM review of 2016 (Tyson Browning). IEEE Transactions on Engineering Management 63(1):27–52. IEEE Xplore did not respond, and the ResearchGate copy returned a bot wall *[—; inaccessible]*
- **Buchgeher et al. 2023.** Using architecture decision records in open source projects: an MSR study on GitHub (Buchgeher, Schöberl, Geist, Dorninger, Haindl & Weinreich 2023). https://ieeexplore.ieee.org/stampPDF/getPDF.jsp?tp=&arnumber=10155430 (IEEE Access 11:63725–63740, 2023, doi:10.1109/ACCESS.2023.3287654) *[M; partial]*
- **Buckingham Shum & Hammond 1994.** Argumentation-based design rationale: what use at what cost? (Buckingham Shum & Hammond, 1994). https://doi.org/10.1006/ijhc.1994.1029 (International Journal of Human-Computer Studies 40(4), 603–652; DOI 10.1006/ijhc.1994.1029) *[M; secondary]*
- **Buhr 1998.** Use Case Maps as architectural entities for complex systems (Buhr, 1998). https://doi.org/10.1109/32.738343 (IEEE TSE 24(12):1131–1155, 1998, doi:10.1109/32.738343) *[A; abstract]*
- **Burton-Jones & Meso 2006.** Conceptualizing systems for understanding: an empirical test of decomposition principles in object-oriented analysis (Burton-Jones & Meso, 2006). https://doi.org/10.1287/isre.1050.0079 (Information Systems Research 17(1):38–60 (2006); DOI 10.1287/isre.1050.0079) *[X; abstract]*
- **Burton-Jones & Meso 2008.** The effects of decomposition quality and multiple forms of information on novices' understanding of a domain from a conceptual model (Burton-Jones & Meso, 2008). https://aisel.aisnet.org/jais/vol9/iss12/1/ (Journal of the Association for Information Systems 9(12) (2008); DOI 10.17705/1jais.00179) *[X; abstract]*
- **C4 model.** The C4 model website (Simon Brown): Introduction, History, FAQ, Notation, Queues and topics, Microservices, Checklist, Dynamic and Tooling pages. https://c4model.com/ ; https://c4model.com/introduction ; https://c4model.com/faq ; https://c4model.com/diagrams/notation (read Sept 2026; the book was not read) *[A; full]*
- **Cai & Sullivan 2006.** Modularity analysis of logical design models (Cai & Sullivan, 2006). http://www.cs.drexel.edu/~yfcai/papers/2006/ase2006.pdf (Proc. ASE 2006, Tokyo) *[T; partial]*
- **Cámara et al. 2023.** On the assessment of generative AI in modeling tasks: an experience report with ChatGPT and UML (Cámara, Troya, Burgueño & Vallecillo, 2023). https://doi.org/10.1007/s10270-023-01105-5 (Software and Systems Modeling 22(3):781–793, doi 10.1007/s10270-023-01105-5) *[R; abstract]*
- **Cameron 1986.** "An overview of JSD" (J. R. Cameron, 1986). https://doi.org/10.1109/tse.1986.6312938 (IEEE TSE SE-12(2):222–240; abstract read through OpenAlex) *[A; abstract]*
- **Cataldo et al. 2006.** Identification of coordination requirements: implications for the design of collaboration and awareness tools (Cataldo, Wagstrom, Herbsleb & Carley, 2006). https://herbsleb.org/web-pubs/pdfs/cataldo-identification-2006.pdf (Proc. CSCW 2006, pp. 353–362) *[M; partial]*
- **Cataldo et al. 2008.** Socio-technical congruence: a framework for assessing the impact of technical and work dependencies on software development productivity (Cataldo, Herbsleb & Carley, 2008). https://herbsleb.org/web-pubs/pdfs/cataldo-socio-2008.pdf (Proc. ESEM 2008, pp. 2–11) *[M; partial]*
- **Cataldo et al. 2009.** Software dependencies, work dependencies, and their impact on failures (Cataldo, Mockus, Roberts & Herbsleb, 2009). https://herbsleb.org/web-pubs/pdfs/cataldo-software-2009.pdf (IEEE Transactions on Software Engineering 35(6), 2009; copy held from an earlier survey) *[M; partial]*
- **Chatlatanagulchai et al. 2025.** Agent READMEs: An Empirical Study of Context Files for Agentic Coding (Chatlatanagulchai, Li, Kashiwa, Reid, Thonglek, Leelaprute, Rungsawang, Manaskasemsak, Adams, Hassan & Iida, 2025); with On the Use of Agentic Coding Manifests (Chatlatanagulchai et al., 2025). https://arxiv.org/pdf/2511.12884v1 ; https://arxiv.org/pdf/2509.14744 (arXiv 2511.12884v1; and arXiv 2509.14744v1 (253 CLAUDE.md files, same group)) *[M; partial]*
- **Chen et al. 2023.** Automated domain modelling with large language models (Chen et al., MODELS 2023). IEEE paywall; the McGill copy returned a bot wall *[—; inaccessible]*
- **Chen et al. 2025.** LocAgent: Graph-Guided LLM Agents for Code Localization (Chen, Tang, Deng, Wu, Wu, Jiang, Prasanna, Cohan & Wang, 2025). https://arxiv.org/pdf/2503.09089v2 (arXiv 2503.09089v2 (ACL 2025; venue not verified)) *[X; partial]*
- **Cheng et al. 2025.** "SysMoBench: Evaluating AI on Formally Modeling Complex Real-World Systems" (Cheng, Tang, Ma, Hackett, He, Su, Beschastnikh, Huang, Ma & Xu, 2025). https://arxiv.org/pdf/2509.23130 (arXiv 2509.23130v3, 28 Jan 2026; copy held from an earlier survey) *[X; full]*
- **Cheng et al. 2026.** "Specula: Scaling formal specifications for autonomous model checking of system code" (Cheng, Pial, Tang, Su, Ma, Hackett, Beschastnikh, Huang & Xu, 2026). https://arxiv.org/pdf/2607.25333 (arXiv 2607.25333v2, 3 Aug 2026; copy held from an earlier survey) *[R; full]*
- **Cheng, Nguyen & Mastropaolo 2026.** Prior bias in vision language models on UML diagram interpretation (Cheng, Nguyen & Mastropaolo, 2026). https://arxiv.org/pdf/2607.02853v1 (arXiv 2607.02853v1 (July 2026)) *[X; partial]*
- **Cherubini et al. 2007.** Let's go to the whiteboard: how and why software developers use drawings (Cherubini, Venolia, DeLine & Ko, 2007). https://faculty.washington.edu/ajko/papers/Cherubini2007DevelopersDrawCode.pdf (CHI 2007, pp. 557–566; DOI 10.1145/1240624.1240714) *[M; full]*
- **Clements et al. 2010.** Documenting Software Architectures: Views and Beyond, 2nd ed., Prologue (Clements, Bachmann, Bass, Garlan, Ivers, Little, Merson, Nord & Stafford, 2010). https://www.informit.com/articles/article.aspx?p=1641654&seqNum=3 (Addison-Wesley, 2010; Prologue §§P.1–P.6 as published by InformIT (11 Nov 2010)) *[A; partial]*
- **Coblenz et al. 2023.** A qualitative study of REST API design and specification practices (Coblenz, Guo, Voozhian & Foster 2023), with OpenAPI mismatch figures (secondary). https://www.cs.tufts.edu/~jfoster/papers/vlhcc23.pdf ; https://arxiv.org/pdf/2607.12101 (IEEE VL/HCC 2023. Secondary figures come from "Fault injection in OpenAPI specifications for evaluating black-box testing effectiveness", arXiv 2607.12101 (2026) §II.A, which cites Ed-douibi et al. and Kim et al) *[M; partial]*
- **CodeScene.** "Temporal coupling", CodeScene documentation, v3.2.9. https://docs.enterprise.codescene.io/versions/3.2.9/guides/technical/temporal-coupling.html (vendor documentation; copy held from an earlier survey) *[A; full]*
- **Colfer & Baldwin 2016.** The mirroring hypothesis: theory, evidence, and exceptions (Colfer & Baldwin, 2016). https://doi.org/10.1093/icc/dtw027 (Industrial and Corporate Change 25(5):709–738, 2016. DOI 10.1093/icc/dtw027) *[M; abstract]*
- **Conklin & Begeman 1988.** gIBIS: a hypertext tool for exploratory policy discussion (Conklin & Begeman, 1988). https://doi.org/10.1145/58566.59297 (ACM Transactions on Information Systems 6(4), 303–331; DOI 10.1145/58566.59297) *[A; abstract]*
- **Conway 1968.** How do committees invent? (Conway, 1968). http://www.melconway.com/Home/pdf/committees.pdf (Datamation 14(4):28–31, 1968) *[A; full]*
- **Cruz-Lemus et al. 2009.** "Assessing the understandability of UML statechart diagrams with composite states — a family of empirical studies" (Cruz-Lemus, Genero, Manso, Morasca & Piattini, 2009). https://doi.org/10.1007/s10664-009-9106-z (EMSE 14(6):685–719). Springer bot wall; results read only through Zugal et al. 2015 *[X; secondary]*
- **D'Ambros et al. 2009.** Visualizing co-change information with the evolution radar (D'Ambros, Lanza & Lungu, 2009). https://www.inf.usi.ch/lanza/PUBS/J/DAmb2009a.pdf (IEEE Transactions on Software Engineering 35(5):720–735, 2009) *[R; partial]*
- **Damm & Harel 2001.** LSCs: breathing life into message sequence charts (Damm & Harel, 2001). https://www.weizmann.ac.il/math/harel/sites/math.harel/files/users/user56/LSCs.pdf (Formal Methods in System Design 19:45–80, 2001) *[T; partial]*
- **Dasanayake et al. 2015.** Software architecture decision-making practices and challenges: an industrial case study (Dasanayake, Markkula, Aaramaa & Oivo, 2015). https://arxiv.org/pdf/1610.09240 (24th Australasian Software Engineering Conference (ASWEC 2015); DOI 10.1109/ASWEC.2015.20; arXiv 1610.09240) *[M; partial]*
- **d'Astous et al. 2004.** Changing our view on design evaluation meetings methodology: a study of software technical review meetings (D'Astous, Détienne, Visser & Robillard, 2004). https://arxiv.org/pdf/cs/0611153 (Design Studies 25(6), 625–655; read: arXiv cs/0611153 preprint (61 pp.)) *[M; partial]*
- **Davis et al. 2020.** eXtreme modelling in practice (Davis, Hirschhorn & Schvimer 2020). https://arxiv.org/pdf/2006.00915 (PVLDB 13(9):1346–1358, 2020, doi:10.14778/3397230.3397233 (arXiv 2006.00915); copy held from an earlier survey) *[R; full]*
- **DDD Crew.** Context Mapping cheat sheet and Bounded Context Canvas (DDD Crew, undated). https://github.com/ddd-crew/context-mapping ; https://github.com/ddd-crew/bounded-context-canvas (READMEs read through raw.githubusercontent.com) *[A; full]*
- **de Alfaro & Henzinger 2001.** Interface automata (de Alfaro & Henzinger, 2001). https://www.csd.uoc.gr/~hy565/docs/pdfs/papers/interface_automata.pdf (ESEC/FSE 2001, pp. 109–120; copy held from an earlier survey) *[T; partial]*
- **de Almeida et al. 2022.** Let's go to the whiteboard (again): perceptions from software architects on whiteboard architecture meetings (de Almeida, Ahmed & van der Hoek, 2022). https://arxiv.org/pdf/2210.16089 (arXiv 2210.16089 (2022)) *[M; partial]*
- **De Luca et al. 2026.** CIAO: Code In Architecture Out — automated software architecture documentation with large language models (De Luca, Santilli, Amalfitano, Fasolino & Pelliccione, 2026). https://arxiv.org/pdf/2604.08293v1 (arXiv 2604.08293v1 (April 2026)) *[M; partial]*
- **De Rosso & Jackson 2016.** Purposes, Concepts, Misfits, and a Redesign of Git (De Rosso & Jackson, 2016). https://spderosso.github.io/oopsla16.pdf (OOPSLA 2016; DOI 10.1145/2983990.2984018 (DOI as linked from the first author's page)) *[X; partial]*
- **de Souza et al. 2004.** How a good software practice thwarts collaboration: the multiple roles of APIs in software development (de Souza, Redmiles, Cheng, Millen & Patterson, 2004). http://www.ics.uci.edu/~redmiles/publications/C054-deSRC+04.pdf (Proc. FSE-12 (SIGSOFT 2004), pp. 221–230) *[M; partial]*
- **DeMarco 2002.** Structured Analysis: Beginnings of a New Discipline (DeMarco, 2002). https://www.colonese.it/00-Sw-Engineering_Articoli/StructuredAnalysis_TomDeMarco,2002.pdf (In M. Broy & E. Denert (eds.), *Software Pioneers: Contributions to Software Engineering* (sd&m Conference 2001), Springer 2002, pp. 240–248 (essay) plus reprint of DeMarco 1978 excerpts) *[R; full]*
- **Dhar et al. 2024.** Can LLMs generate architectural design decisions? An exploratory empirical study (Dhar, Vaidhyanathan & Varma, 2024). https://arxiv.org/pdf/2403.01709 (ICSA 2024, 79–89; DOI 10.1109/ICSA59870.2024.00016; arXiv 2403.01709) *[X; partial]*
- **Ding et al. 2014.** How do open source communities document software architecture: an exploratory survey (Ding, Liang, Tang, van Vliet & Shahin, 2014). https://research.vu.nl/en/publications/how-do-open-source-communities-document-software-architecture-an- (Proc. ICECCS 2014, pp. 136–145; DOI 10.1109/ICECCS.2014.26) *[M; abstract]*
- **Dinu et al. 2026.** SmellBench: Evaluating LLM Agents on Architectural Code Smell Repair (Dinu, Mihăescu & Rebedea, 2026). https://arxiv.org/pdf/2605.07001 (arXiv 2605.07001v2) *[X; partial]*
- **Dow et al. 2010.** Parallel prototyping leads to better design results, more divergence, and increased self-efficacy (Dow, Glassco, Kass, Schwarz, Schwartz & Klemmer, 2010). https://hci.stanford.edu/publications/2010/parallel-prototyping/ParallelPrototyping2010.pdf (ACM TOCHI 17(4), article 18; DOI 10.1145/1879831.1879836) *[X; partial]*
- **Dow et al. 2011.** Prototyping dynamics: sharing multiple designs improves exploration, group rapport, and results (Dow, Fortuna, Schwartz, Altringer, Schwartz & Klemmer, 2011). http://hci.stanford.edu/publications/2011/PrototypingDynamics/PrototypingDynamics-CHI2011.pdf (CHI 2011, 2807–2816; DOI 10.1145/1978942.1979359) *[X; partial]*
- **Du et al. 2025.** DependEval: Benchmarking LLMs for Repository Dependency Understanding (Du, Liu, Guo, Wang, Huang, Ni & Li, 2025). https://arxiv.org/pdf/2503.06689v1 (arXiv 2503.06689v1; copy held from an earlier survey) *[X; partial]*
- **Dunsmore 2000.** A comparative evaluation of program comprehension measures (Dunsmore [& Roper], 2000). https://web.archive.org/web/2004id_/http://www.cis.strath.ac.uk:80/research/efocs/abstracts.html (University of Strathclyde, EFoCS-35-2000 technical report (the abstracts page lists "A Dunsmore"; Roper as co-author is not verified)) *[X; abstract]*
- **Dymitruk 2019.** Event Modeling: What is it? (Dymitruk, 2019). https://eventmodeling.org/posts/what-is-event-modeling/ (eventmodeling.org, 23 Jun 2019) *[A; full]*
- **Dzidek et al. 2008.** A realistic empirical evaluation of the costs and benefits of UML in software maintenance (Dzidek, Arisholm & Briand, 2008). https://pure.ul.ie/en/publications/a-realistic-empirical-evaluation-of-the-costs-and-benefits-of-uml (IEEE Transactions on Software Engineering 34(3):407–432 (2008); DOI 10.1109/TSE.2008.15) *[X; abstract]*
- **Eisenreich et al. 2026.** Automating Domain-Driven Design: Experience with a Prompting Framework (Eisenreich, Jusic & Wagner, 2026). https://arxiv.org/pdf/2603.26244 (arXiv 2603.26244 v1 (27 Mar 2026)) *[R; partial]*
- **Emery & Hilliard 2009.** Every architecture description needs a framework: expressing architecture frameworks using ISO/IEC 42010 (Emery & Hilliard, 2009). http://web.mit.edu/richh/www/writings/emery-hilliard2009.pdf (Proc. Joint WICSA/ECSA 2009, pp. 31–40 (ICSA 2019 Most Influential Paper award, per the 42010 website)) *[A; partial]*
- **Eppinger & Browning 2012.** *Design Structure Matrix Methods and Applications* (Steven Eppinger & Tyson Browning, MIT Press, 2012). Book, not read *[—; not read]*
- **Estler et al. 2014.** Contracts in practice (Estler, Furia, Nordio, Piccioni & Meyer 2014). https://arxiv.org/pdf/1211.4775 (FM 2014, LNCS 8442, pp. 230–246, doi:10.1007/978-3-319-06410-9_17 (arXiv 1211.4775v6)) *[M; partial]*
- **Evans 2003.** *Domain-Driven Design: Tackling Complexity in the Heart of Software* (Eric Evans, Addison-Wesley, 2003). Book, not accessible; the definitions were taken from Evans 2015 *[—; inaccessible]*
- **Evans 2015.** Domain-Driven Design Reference: Definitions and Pattern Summaries (Evans, 2015). https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf (Domain Language, Inc., 2015, CC BY 4.0; condensed pattern summaries of Evans 2003, *Domain-Driven Design: Tackling Complexity in the Heart of Software* (Addison-Wesley). The 2003 book (ch. 14) was not accessible; the Reference was used for the verbatim definitions) *[A; partial]*
- **Fairbanks 2010.** Just Enough Software Architecture: model–code gap and architecturally-evident coding style (Fairbanks, 2010). https://georgefairbanks.com/assets/jesa/Just_Enough_Software_Architecture__Fairbanks_2010-demo.pdf ; https://www.georgefairbanks.com/software-architecture/documentation (G. Fairbanks, Just Enough Software Architecture: A Risk-Driven Approach, Marshall & Brainerd, 2010 (author's demo PDF); author web page "Architecture Documentation") *[A; partial]*
- **Fatemi et al. 2024.** Talk like a Graph: Encoding Graphs for Large Language Models (Fatemi, Halcrow & Perozzi, 2024). https://arxiv.org/pdf/2310.04560v1 (ICLR 2024 (venue not verified); arXiv 2310.04560v1 (Google Research)) *[X; partial]*
- **Fernández-Sáez et al. 2015.** Fernández-Sáez et al. 2015, on forward-designed and reverse-engineered UML diagrams in maintenance. https://doi.org/10.1016/j.infsof.2014.05.014 (Information and Software Technology). ScienceDirect and ResearchGate only; no abstract in Crossref *[—; inaccessible]*
- **Ferrari et al. 2024.** Model Generation with LLMs: From Requirements to UML Sequence Diagrams (Ferrari, Abualhaija & Arora, 2024). https://arxiv.org/pdf/2404.06371v2 (arXiv 2404.06371v2) *[M; partial]*
- **Fleming et al. 2010.** Debugging concurrent software: a study using multithreaded sequence diagrams (Fleming, Kraemer, Stirewalt & Dillon, 2010). https://www.cs.memphis.edu/~sdf/publications/Fleming_et_al_VLHCC_2010.pdf (IEEE VL/HCC 2010) *[X; partial]*
- **Forward & Lethbridge 2008.** Problems and opportunities for model-centric versus code-centric development (Forward & Lethbridge, 2008). (MiSE workshop at ICSE 2008, pp. 27–32 (ref. [9] in Petre 2013)) *[M; secondary]*
- **Fowler 2006.** "Event Collaboration" (Martin Fowler, 2006). https://martinfowler.com/eaaDev/EventCollaboration.html (draft for *Further Enterprise Application Architecture*, 19 Jun 2006) *[A; full]*
- **Fowler 2017.** "What do you mean by 'event-driven'?" (Martin Fowler, 2017). https://martinfowler.com/articles/201701-event-driven.html (martinfowler.com, 7 Feb 2017) *[A; full]*
- **Fowler 2023.** "Team Topologies" (Martin Fowler, 2023). https://martinfowler.com/bliki/TeamTopologies.html (bliki, 25 July 2023; a secondary account of Skelton & Pais, *Team Topologies*, 2019, which was not read) *[A; full]*
- **Fritzsch et al. 2019.** Microservices Migration in Industry: Intentions, Strategies, and Challenges (Fritzsch, Bogner, Haug, Franco da Silva, Rubner & Wagner, 2019). https://arxiv.org/pdf/1906.04702v2 (ICSME 2019 (arXiv 1906.04702 v2)) *[M; partial]*
- **Fuchß et al. 2025.** Who's Who? LLM-assisted Software Traceability with Architecture Entity Recognition (Fuchß, Liu, Corallo, Hey, Keim, von Geisau & Koziolek, 2025). https://arxiv.org/pdf/2511.02434 (arXiv 2511.02434v2 (extends the authors' ICSA 2025 paper)) *[X; partial]*
- **Gall et al. 1998.** Detection of logical coupling based on product release history (Gall, Hajek & Jazayeri, 1998). https://plg.uwaterloo.ca/~migod/846/papers/gall-coupling.pdf (Proc. ICSM 1998; copy held from an earlier survey) *[M; partial]*
- **Gao et al. 2026.** Understanding Codebase like a Professional! Human–AI Collaboration for Code Comprehension (Gao, Xue, Xie, Cao, Thant, Lee & Xu, 2026). https://arxiv.org/pdf/2504.04553v3 (ICPC '26, doi 10.1145/3794763.3794822; arXiv 2504.04553v3) *[X; partial]*
- **Garavel et al. 2020.** "The 2020 Expert Survey on Formal Methods" (Garavel, ter Beek & van de Pol, 2020). https://www.fmeurope.org/documents/Garavel-terBeek-vandePol-20.pdf (FMICS 2020, LNCS 12327, doi:10.1007/978-3-030-58298-2_1) *[M; partial]*
- **Garlan & Shaw 1994.** An introduction to software architecture (Garlan & Shaw, 1994). https://www.cs.cmu.edu/afs/cs/project/able/ftp/intro_softarch/intro_softarch.pdf (CMU-CS-94-166 / CMU/SEI-94-TR-21; also in Advances in Software Engineering and Knowledge Engineering vol. I (1993)) *[A; partial]*
- **Garlan et al. 1995.** Architectural mismatch, or why it's hard to build systems out of existing parts (Garlan, Allen & Ockerbloom, 1995). https://users.ece.utexas.edu/~perry/education/SE-Intro/mismatch-sw94.pdf (Proc. ICSE-17, 1995 (IEEE Software 12(6), 1995); copy held from an earlier survey) *[R; full]*
- **Garlan et al. 2009.** Architectural mismatch: why reuse is still so hard (Garlan, Allen & Ockerbloom, 2009). (IEEE Software 26(4):66–69, 2009; copy held from an earlier survey) *[A; full]*
- **Gauthier 2023.** Building a better repository map with tree sitter (Aider, P. Gauthier, 2023); Aider "Repository map" documentation. https://aider.chat/2023/10/22/repomap.html ; https://aider.chat/docs/repomap.html (Aider blog, 22 Oct 2023; Aider documentation page (accessed 2026-09-22)) *[A; full]*
- **Gebreweld 2022.** Architecture knowledge representation and communication industry survey (Gebreweld, 2022/2023). https://arxiv.org/pdf/2309.11572 (arXiv:2309.11572 (Vrije Universiteit Amsterdam student research report, dated 2022)) *[M; partial]*
- **Gemino & Wand 2004.** Gemino & Wand 2004, a framework for the empirical evaluation of conceptual modelling techniques (Requirements Engineering journal). Springer, ResearchGate and Academia copies only *[—; inaccessible]*
- **Ghoniem et al. 2005.** On the readability of graphs using node-link and matrix-based representations: a controlled experiment and statistical analysis (Ghoniem, Fekete & Castagliola, 2005). https://doi.org/10.1057/palgrave.ivs.9500092 (Information Visualization 4(2):114–135, 2005. DOI 10.1057/palgrave.ivs.9500092 (journal version of the InfoVis 2004 paper)) *[X; abstract]*
- **Glezer et al. 2005.** "Quality and comprehension of UML interaction diagrams — an experimental comparison" (Glezer, Last, Nachmany & Shoval, 2005). https://doi.org/10.1016/j.infsof.2005.01.003 (Information and Software Technology 47(10):675–692). ScienceDirect bot wall; no abstract found *[—; inaccessible]*
- **Gloaguen et al. 2026.** Evaluating AGENTS.md: Are Repository-Level Context Files Helpful for Coding Agents? (Gloaguen, Mündler, Müller, Raychev & Vechev, 2026). https://arxiv.org/pdf/2602.11988v1 (arXiv 2602.11988v1 (preprint, 12 Feb 2026); ETH Zurich and LogicStar.ai) *[X; partial]*
- **Gluck 2020.** "Introducing Domain-Oriented Microservice Architecture" (Adam Gluck, Uber Engineering, 23 July 2020). https://www.uber.com/blog/microservice-architecture/ (copy held from an earlier survey) *[R; full]*
- **Goodhue et al. 1992.** Strategic Data Planning: Lessons from the Field (Goodhue, Kirsch, Quillard & Wybo, 1992). https://doi.org/10.2307/249699 (MIS Quarterly 16(1):11–34 (1992); DOI 10.2307/249699) *[M; abstract]*
- **Gorschek et al. 2014.** On the use of software design models in software development practice (Gorschek, Tempero & Angelis, 2014). http://gorschek.com/wp-content/uploads/2019/11/GorschekTemperoAngelisModeling20140327.pdf (J. Systems and Software 95:176–193 (2014); DOI 10.1016/j.jss.2014.03.082) *[M; partial]*
- **Grabis & Kampars 2025.** Empirical evidence of using C4 design method in development of edge-cloud systems (Grabis & Kampars, 2025). https://ceur-ws.org/Vol-4034/paper95short.pdf (BIR-WS 2025 (Workshops, 24th Int. Conf. Perspectives in Business Informatics Research), CEUR-WS Vol-4034, paper 95 (short)) *[R; full]*
- **Green & Petre 1996.** Usability analysis of visual programming environments: a "cognitive dimensions" framework (Green & Petre, 1996). https://web.archive.org/web/2008id_/http://homepage.ntlworld.com/greenery/workStuff/Papers/UsabilityVPs.PDF (Journal of Visual Languages and Computing 7(2):131–174 (1996); DOI 10.1006/jvlc.1996.0009. Read as the authors' preprint (preprint section numbers used as locators)) *[A; partial]*
- **Grieskamp et al. 2011.** Model-based quality assurance of Microsoft's protocol documentation (Grieskamp et al., 2011). Paywall and bot wall *[—; inaccessible]*
- **Gupta et al. 2026.** "Context Matters: Evaluating Context Strategies for Automated ADR Generation Using LLMs" (Gupta, Feitosa, Dhar & Vaidhyanathan, 2026). https://arxiv.org/pdf/2604.03826 (arXiv 2604.03826v2) *[X; partial]*
- **Gysel & Kölbener 2015.** Service Cutter: A Structured Way to Service Decomposition (Gysel & Kölbener, 2015) and the Service Cutter coupling-criteria catalogue. https://eprints.ost.ch/id/eprint/476/1/BachelorThesisRev.pdf ; https://raw.githubusercontent.com/wiki/ServiceCutter/ServiceCutter/Coupling-Criteria.md (Bachelor thesis, HSR FHO Rapperswil, December 2015 (advisor O. Zimmermann; industry partner Zühlke Engineering). Project wiki "Coupling Criteria" and "Home" pages. The peer-reviewed version (Gysel, Kölbener, Giersche & Zimmermann 2016, ESOCC, LNCS 9846, DOI 10.1007/978-3-319-44482-6_12) was inaccessible (HAL Anubis bot wall)) *[R; partial]*
- **Hackett et al. 2023.** Understanding inconsistency in Azure Cosmos DB with TLA+ (Hackett, Rowe & Kuppe 2023). https://arxiv.org/pdf/2210.13661 (ICSE-SEIP 2023; arXiv 2210.13661) *[R; full]*
- **Hadar et al. 2013.** "Less is more": architecture documentation for agile development (Hadar, Sherman, Hadar & Harrison, CHASE 2013). IEEE Xplore paywall; no open copy found *[—; inaccessible]*
- **Haitzer & Zdun 2013.** Controlled experiment on the supportive effect of architectural component diagrams for design understanding of novice architects (Haitzer & Zdun, 2013). http://eprints.cs.univie.ac.at/3695/1/TH_submission.pdf (ECSA 2013, LNCS 7957, pp. 54–71 (Springer); DOI 10.1007/978-3-642-39031-9_6. Read as the authors' submission) *[X; partial]*
- **Harel 1987.** Statecharts: a visual formalism for complex systems (Harel, 1987). https://www.weizmann.ac.il/math/harel/sites/math.harel/files/users/user56/Statecharts.pdf (Science of Computer Programming 8:231–274, 1987) *[A; partial]*
- **Harel 2007.** Statecharts in the making: a personal account (Harel, 2007). https://www.weizmann.ac.il/math/harel/sites/math.harel/files/users/user56/Statecharts.History.pdf (HOPL III, ACM, 2007, pp. 5-1–5-43) *[R; full]*
- **He et al. 2025.** Is conversational XAI all you need? Human-AI decision making with a conversational XAI assistant (He, Aishwarya & Gadiraju, 2025). https://arxiv.org/pdf/2501.17546v1 (Proc. IUI '25, ACM; DOI 10.1145/3708359.3712133; arXiv 2501.17546) *[X; partial]*
- **Hegarty et al. 2012.** Choosing and using geospatial displays: effects of design on performance and metacognition (Hegarty, Smallman & Stull, 2012). https://doi.org/10.1037/a0026625 (Journal of Experimental Psychology: Applied (2012); DOI 10.1037/a0026625) *[X; abstract]*
- **Heijstek et al. 2011.** Experimental analysis of textual and graphical representations for software architecture design (Heijstek, Kühne & Chaudron, 2011). https://web.archive.org/web/20190218033413id_/https://openaccess.leidenuniv.nl/bitstream/handle/1887/20225/06.pdf (Proc. ESEM 2011, pp. 167–176 (IEEE). Read as chapter 6 of W. Heijstek, "Architecture design in global and model-centric software development", PhD thesis, Leiden University, 2012 (thesis pp. 103–134)) *[X; partial]*
- **Heninger 1980.** Specifying software requirements for complex systems: new techniques and their application (Heninger, 1980). http://users.csc.calpoly.edu/~csturner/courses/508w06/TEMP/heninger.pdf (IEEE Transactions on Software Engineering SE-6(1):2–13, 1980; copy held from an earlier survey) *[R; partial]*
- **Herbsleb & Grinter 1999.** Splitting the organization and integrating the code: Conway's law revisited (Herbsleb & Grinter, 1999). https://herbsleb.org/web-pubs/pdfs/herbsleb-splitting-1999.pdf (Proc. ICSE 1999, pp. 85–95) *[M; full]*
- **Hilliard 2005.** IEEE 1471 approaching its 5th birthday (Hilliard, 2005). http://web.mit.edu/richh/www/writings/hilliard-ieee1471-at-5.pdf (Position paper, IFIP WG 2.10 meeting, Vancouver, 21–24 Feb 2005 (short position paper)) *[R; full]*
- **Hilliard 2013.** The role of architecture frameworks: lessons learned from ISO/IEC/IEEE 42010 (Hilliard, 2013). http://web.mit.edu/richh/www/writings/hilliard-role-of-AFs.pdf (Extended abstract, NATO IST-115 Symposium on Architecture Definition & Evaluation, Toulouse, May 2013) *[A; full]*
- **Hofer & Schwentner.** Domain Storytelling (Stefan Hofer & Henning Schwentner), domainstorytelling.org: home page, "Domain-Driven Design" and quick-start guide. https://domainstorytelling.org/ ; https://domainstorytelling.org/domain-driven-design ; https://domainstorytelling.org/quick-start-guide *[A; partial]*
- **Hohpe 2006.** Programming without a call stack – event-driven architectures (Hohpe, 2006). https://www.enterpriseintegrationpatterns.com/docs/EDA.pdf (enterpriseintegrationpatterns.com, 2006) *[A; full]*
- **Honda et al. 2008.** Multiparty asynchronous session types (Honda, Yoshida & Carbone, 2008). https://www.doc.ic.ac.uk/~yoshida/multiparty/multiparty.pdf (POPL 2008, pp. 273–284, doi:10.1145/1328438.1328472) *[T; partial]*
- **Howard et al. 2025.** "Smart casual verification of the Confidential Consortium Framework" (Howard, Kuppe, Ashton, Chamayou & Crooks, 2025). https://arxiv.org/pdf/2406.17455 (NSDI 2025; arXiv 2406.17455v2) *[R; full]*
- **Hsee 1996.** The evaluability hypothesis: an explanation for preference reversals between joint and separate evaluations of alternatives (Hsee, 1996). https://pages.ucsd.edu/~cmckenzie/Hsee1996OBHDP.pdf (Organizational Behavior and Human Decision Processes 67(3), 247–257; DOI 10.1006/obhd.1996.0077) *[X; partial]*
- **Hungerford et al. 2004.** Reviewing software diagrams: a cognitive study (Hungerford, Hevner & Collins, 2004). https://doi.org/10.1109/tse.2004.1265814 (IEEE TSE 30(2):82–96, 2004, doi:10.1109/tse.2004.1265814) *[M; abstract]*
- **Hutchinson et al. 2014.** Model-driven engineering practices in industry: social, organizational and managerial factors that lead to success or failure (Hutchinson, Whittle & Rouncefield, 2014). http://www.cs.toronto.edu/~chechik/courses18/csc2125/paper3.pdf (Science of Computer Programming 89:144–161 (2014); DOI 10.1016/j.scico.2013.03.017. Extends ICSE 2011 papers 10.1145/1985793.1985858 and 10.1145/1985793.1985882, which are metadata-only in Lancaster EPrints) *[M; partial]*
- **IBM 1978.** Business Systems Planning: Information Systems Planning Guide (IBM, 1978). http://www.bitsavers.org/pdf/ibm/generalInfo/GE20-0527-2_Information_Systems_Planning_Guide_Oct78.pdf (IBM GE20-0527-2, 2nd ed., October 1978 (bitsavers scan with OCR text layer)) *[A; partial]*
- **Iivari 1996.** "Why are CASE tools not used?" (Juhani Iivari, 1996). https://doi.org/10.1145/236156.236183 (CACM 39(10):94–103). No open copy *[—; inaccessible]*
- **ISO/IEC/IEEE 42010 website.** ISO/IEC/IEEE 42010 website, maintained by the standard's technical editor (Rich Hilliard): Conceptual Model (2011 and 2022 editions), FAQ and home page. http://www.iso-architecture.org/42010/cm/ ; http://www.iso-architecture.org/42010/faq.html ; http://www.iso-architecture.org/42010/ (the standard itself is paywalled, and the site's FDIS link returned 404) *[A; full]*
- **Jackson & Damon 1996.** Elements of style: analyzing a software design feature with a counterexample detector (Jackson & Damon 1996). https://doi.org/10.1145/229000.226322 (Proc. ISSTA '96, pp. 239–247 (printed page numbers visible in the text); a journal version appeared in IEEE TSE 22(7), 1996; copy held from an earlier survey) *[R; full]*
- **Jackson 2001.** "JSP in perspective" (Michael Jackson, 2001). https://web.archive.org/web/2016id_/http://mcs.open.ac.uk/mj665/JSPPers1.pdf (sd&m Pioneers' Conference, Bonn, June 2001; copy held from an earlier survey) *[R; full]*
- **Jackson 2002a.** Module dependences in software design (Jackson, 2002). https://groups.csail.mit.edu/sdg/pubs/2002/monterey.pdf (Post-workshop proceedings of the 2002 Monterey Workshop, Venice, Oct 2002; Springer (cited by Sangal et al. 2005 as 2003)) *[A; full]*
- **Jackson 2002b.** "Alloy: a lightweight object modelling notation" (Daniel Jackson, 2002). https://people.csail.mit.edu/dnj/publications/alloy-journal.pdf (ACM TOSEM 11(2):256–290, doi:10.1145/505145.505149; author copy dated 27 Nov 2001) *[A; full]*
- **Jackson 2015.** Towards a Theory of Conceptual Design for Software (Jackson, 2015). https://groups.csail.mit.edu/sdg/pubs/2015/concept-essay.pdf (Onward! Essays 2015 (SPLASH/ACM); author copy) *[A; partial]*
- **Jackson 2019.** "Alloy: a language and tool for exploring software designs" (Daniel Jackson, 2019). https://doi.org/10.1145/3338843 (Communications of the ACM 62(9):66–76; copy held from an earlier survey) *[A; full]*
- **Jackson 2021.** *The Essence of Software* (Daniel Jackson, Princeton University Press, 2021). Book, not read; Jackson 2023 is its companion material *[—; not read]*
- **Jackson 2022.** Concept Design Moves (Jackson, 2022). https://people.csail.mit.edu/dnj/publications/nfm-design-moves-22.pdf (NASA Formal Methods (NFM 2022), Pasadena, May 2022; author copy) *[A; partial]*
- **Jackson 2023.** Concept design tutorials: "Concept modularity", "Concept composition and sync" and "Concept dependencies and subsets" (Daniel Jackson, 2022–2023). https://essenceofsoftware.com/tutorials/concept-basics/modularity/ ; https://essenceofsoftware.com/tutorials/concept-basics/sync/ ; https://essenceofsoftware.com/tutorials/concept-basics/dependency/ (essenceofsoftware.com, 14 and 22 Sep 2022 and 11 Sep 2023; companion material to Jackson 2021) *[A; full]*
- **Jahić & Sami 2024.** Generating architecture designs from requirements with user-entered LLM prompts (Jahić & Sami, ICSA-C 2024), as described by Schmid et al. 2025. IEEE paywall; the Edinburgh Napier copy returned a bot wall *[—; inaccessible]*
- **Jiang & Luo 2026.** Design Structure Matrix Modularization with Large Language Models (Jiang & Luo, 2026). https://arxiv.org/pdf/2604.28018 (arXiv 2604.28018v1) *[X; partial]*
- **Jiang et al. 2026.** Large Language Models for Combinatorial Optimization of Design Structure Matrix (Jiang, Xie & Luo, 2026). https://arxiv.org/pdf/2506.09749v3 (arXiv 2506.09749v3 (5 Apr 2026, extended version); earlier arXiv 2411.12571v1 (2024) and ICED 25) *[X; partial]*
- **Jolak et al. 2020.** Software engineering whispers: the effect of textual vs. graphical software design descriptions on software design communication (Jolak et al., 2020). https://doi.org/10.1007/s10664-020-09835-6 (Empirical Software Engineering 25(6):4427–4471 (2020); DOI 10.1007/s10664-020-09835-6 (open access)) *[X; abstract]*
- **Jongeling et al. 2025.** Adopting the C4 model for lightweight architecture modeling: an experience report (Jongeling, Strøm, Nissen, Kitchen & Carlson, 2025). http://www.es.mdh.se/pdf_publications/7230.pdf (SEAA 2025, LNCS 16081, pp. 393–409; DOI 10.1007/978-3-032-04190-6_24) *[M; full]*
- **Kalman & Wallin 2022.** Software visualization — challenge, accepted (Kalman & Wallin, Spotify Engineering, 2022). https://engineering.atspotify.com/2022/07/software-visualization-challenge-accepted/ (Spotify Engineering blog, 25 Jul 2022) *[R; full]*
- **Kang et al. 1990.** Feature-Oriented Domain Analysis (FODA) Feasibility Study (Kang, Cohen, Hess, Novak & Peterson, 1990). https://resources.sei.cmu.edu/asset_files/TechnicalReport/1990_005_001_15872.pdf (Technical Report CMU/SEI-90-TR-21, Software Engineering Institute, November 1990) *[A; partial]*
- **Kapferer & Zimmermann 2020.** "Domain-driven Service Design: Context Modeling, Model Refactoring and Contract Generation" (Kapferer & Zimmermann, 2020), with the Context Mapper documentation. https://contextmapper.org/media/SummerSoC-2020_Domain-driven-Service-Design_Authors-Copy.pdf (SummerSOC 2020, CCIS 1310, doi:10.1007/978-3-030-64846-6_11; authors' copy) and https://contextmapper.org/docs/ (pages on the context map, architectural refactorings, reverse engineering, ArchUnit validation, Service Cutter and EventStorming, read Sept 2026). The same authors' MODELSWARD 2020 paper on the Context Mapper language was also read in part: https://www.scitepress.org/Papers/2020/89105/89105.pdf *[A; partial]*
- **Kapferer & Zimmermann 2021.** Domain-driven Architecture Modeling and Rapid Prototyping with Context Mapper (Kapferer & Zimmermann, 2021). https://contextmapper.org/media/978-3-030-67445-8_11_AuthorsCopy.pdf (Revised selected papers, MODELSWARD 2020, CCIS 1361, Springer; DOI 10.1007/978-3-030-67445-8_11 (authors' copy)) *[R; partial]*
- **Kazman et al. 1996.** Scenario-based analysis of software architecture / SAAM (Kazman, Abowd, Bass & Clements, 1995/1996). https://repository.gatech.edu/server/api/core/bitstreams/c43ba46f-3d0e-4382-90b1-510816f84a54/content (IEEE Software 13(6), 47–55, 1996; DOI 10.1109/52.542294. Read: Georgia Tech TR GIT-CC-95-41 (Oct 1995). SAAM first published at ICSE 1994 (Kazman, Bass, Abowd & Webb; DOI 10.1109/ICSE.1994.296768; not read)) *[R; full]*
- **Kazman et al. 1998.** "Requirements for integrating software architecture and reengineering models: CORUM II" (Kazman, Woods & Carrière, 1998), the horseshoe model. https://www.sei.cmu.edu/documents/200/1998_019_001_29754.pdf (WCRE 1998, pp. 154–163, doi:10.1109/WCRE.1998.723185; SEI copy held from an earlier survey; read and judged peripheral) *[A; full]*
- **Kazman et al. 2000.** ATAM: method for architecture evaluation (Kazman, Klein & Clements, 2000). https://resources.sei.cmu.edu/asset_files/TechnicalReport/2000_005_001_13706.pdf (CMU/SEI-2000-TR-004) *[A; partial]*
- **Kazman et al. 2015.** A case study in locating the architectural roots of technical debt (Kazman, Cai, Mo, Feng, Xiao, Haziyev, Fedak & Shapochka, 2015). http://www.cs.drexel.edu/~yfcai/papers/2015/icse2015-seip.pdf (Proc. ICSE 2015 (SEIP track), pp. 179–188. DOI 10.1109/ICSE.2015.146) *[R; full]*
- **Keller et al. 2006.** Matrices or node-link diagrams: which visual representation is better for visualising connectivity models? (Keller, Eckert & Clarkson, 2006). https://doi.org/10.1057/palgrave.ivs.9500116 (Information Visualization 5(1):62–76, 2006. DOI 10.1057/palgrave.ivs.9500116) *[X; abstract]*
- **Kemerer 1992.** Kemerer 1992, on the CASE learning curve and the share of tools unused after a year (IEEE Software). No open copy *[—; inaccessible]*
- **Khatri 2026.** Do Context Files Help Coding Agents? A Two-Agent Ablation Study on Real Repositories (Khatri, 2026). https://arxiv.org/pdf/2607.27250 (arXiv 2607.27250v1 (independent researcher; preprint)) *[X; partial]*
- **Kim et al. 2000.** How do we understand a system with (so) many diagrams? Cognitive integration processes in diagrammatic reasoning (Kim, Hahn & Hahn, 2000). https://doi.org/10.1287/isre.11.3.284.12206 (Information Systems Research 11(3):284–303, 2000, doi:10.1287/isre.11.3.284.12206) *[X; abstract]*
- **Knodel & Naab 2014.** Software architecture evaluation in practice: retrospective on more than 50 architecture evaluations in industry (Knodel & Naab, 2014). https://www.ptidej.net/courses/log4430/winter15/articles/1%20-%20Software%20Architecture%20Evaluation%20in%20Practice%20--%20Retrospective%20on%20More%20Than%2050%20Architecture%20Evaluations%20in%20Industry.pdf (WICSA 2014, 115–124; DOI 10.1109/WICSA.2014.37) *[R; full]*
- **Knodel & Popescu 2007.** A comparison of static architecture compliance checking approaches (Knodel & Popescu, WICSA 2007). IEEE paywall; the other copies required a login *[—; inaccessible]*
- **Knodel 2009.** "From architecture to source code: how to ensure architecture compliance in the implemented system" (Jens Knodel, 2009). https://fb-swt.gi.de/fileadmin/FB/SWT/Softwaretechnik-Trends/Verzeichnis/Band_29_Heft_2/06-knodel.pdf (Softwaretechnik-Trends 29(2); copy held from an earlier survey) *[R; full]*
- **Koning & van Vliet 2006.** Real-life IT architecture design reports and their relation to IEEE Std 1471 stakeholders and concerns (Koning & van Vliet, 2006). https://www.cs.vu.nl/~hans/publications/y2006/ase2006.pdf (Automated Software Engineering 13(2): 201–223, 2006; DOI 10.1007/s10515-006-7736-6) *[M; partial]*
- **Kruchten 1995.** Architectural blueprints: the "4+1" view model of software architecture (Kruchten, 1995). https://www.cs.ubc.ca/~gregor/teaching/papers/4+1view-architecture.pdf (IEEE Software 12(6): 42–50, Nov 1995 (preprint pagination used)) *[A; full]*
- **Kuhn et al. 2012.** An exploratory study of forces and frictions affecting large-scale model-driven development (Kuhn, Murphy & Thompson, 2012). https://arxiv.org/pdf/1207.0855 (MODELS 2012, LNCS 7590; DOI 10.1007/978-3-642-33666-9_23) *[M; partial]*
- **Kutar et al. 2002.** A comparison of empirical study and cognitive dimensions analysis in the evaluation of UML diagrams (Kutar, Britton & Barker, 2002). https://www.ppig.org/files/2002-PPIG-14th-kutar.pdf (In J. Kuljis, L. Baldwin & R. Scoble (Eds.), Proc. PPIG 14, Brunel University, pp. 1–14 (2002)) *[X; full]*
- **Laigner et al. 2021.** Data management in microservices: state of the practice, challenges, and research directions (Laigner, Zhou, Salles, Liu & Kalinowski, 2021). https://arxiv.org/pdf/2103.00170v2 (PVLDB 14(13), 2021; arXiv:2103.00170v2) *[M; partial]*
- **Laigner et al. 2025.** An empirical study on challenges of event management in microservice architectures (Laigner, Almeida, Assunção & Zhou, 2024/2025). https://arxiv.org/pdf/2408.00440 (arXiv:2408.00440v1 (2024); ACM TOSEM (2025)) *[M; partial]*
- **Lamport 2002.** *Specifying Systems: The TLA+ Language and Tools for Hardware and Software Engineers* (Leslie Lamport, 2002). https://lamport.azurewebsites.net/tla/book-02-08-08.pdf (Addison-Wesley; chs. 3 and 7 read from a copy held from an earlier survey) *[A; partial]*
- **Lamport 2013.** "Why we should build software like we build houses" (Leslie Lamport, 2013). https://lamport.azurewebsites.net/pubs/wired.pdf (Wired online, 24 Jan 2013; author copy. The expanded CACM version of 2015, doi:10.1145/2736348, returned a bot wall) *[A; full]*
- **Lane 1990.** Studying software architecture through design spaces and rules (Lane, 1990). https://insights.sei.cmu.edu/documents/5811/Studying__Software_Architecture_Through_Design_Spaces_and_Rules.pdf (CMU/SEI-90-TR-18 (also CMU-CS-90-175)) *[M; partial]*
- **Lange et al. 2006.** "In practice: UML software architecture and design description" (Lange, Chaudron & Muskens, 2006). https://doi.org/10.1109/MS.2006.50 (IEEE Software 23(2):40–46). Read only through Petre 2013 *[M; secondary]*
- **Larkin & Simon 1987.** Why a diagram is (sometimes) worth ten thousand words (Larkin & Simon, 1987). https://mechanism.ucsd.edu/bill/teaching/F12/cs200/Readings/larkin.whyadiagramissometimesworth.1987.pdf (Cognitive Science 11(1):65–100 (1987); DOI 10.1111/j.1551-6708.1987.tb00863.x) *[T; partial]*
- **LaToza et al. 2006.** Maintaining mental models: a study of developer work habits (LaToza, Venolia & DeLine, 2006). https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/p492-latoza.pdf (ICSE 2006, pp. 492–501; DOI 10.1145/1134285.1134355) *[M; partial]*
- **Laval et al. 2009; Laval & Ducasse 2012.** The enriched DSM, whose cells show dependency kinds (Laval, Denier, Ducasse & Bergel, WCRE 2009), with its successor (Laval & Ducasse, 2012). HAL returned a proof-of-work wall *[—; inaccessible]*
- **Lecomte et al. 2017.** Applying a formal method in industry: a 25-year trajectory (Lecomte, Déharbe, Prun & Mottin 2017). https://arxiv.org/pdf/2005.07190 (SBMF 2017 (LNCS 10623); arXiv 2005.07190; copy held from an earlier survey) *[R; full]*
- **Li et al. 2026.** Benchmarking Requirement-to-Architecture Generation with Hybrid Evaluation (Li, Zhang, Yan, Liu, Li, Liu & Lian, 2026). https://arxiv.org/pdf/2604.06683 (arXiv 2604.06683v3 (Beihang University)) *[X; partial]*
- **Lulla et al. 2026.** On the Impact of AGENTS.md Files on the Efficiency of AI Coding Agents (Lulla, Mohsenimofidi, Galster, Zhang, Baltes & Treude, 2026). https://arxiv.org/pdf/2601.20404 (ICSE JAWs 2026 (Journal Ahead Workshop); arXiv 2601.20404v2) *[X; full]*
- **MacCormack et al. 2006.** Exploring the structure of complex software designs: an empirical study of open source and proprietary code (MacCormack, Rusnak & Baldwin, 2006). https://www.hbs.edu/ris/Publication%20Files/05-016.pdf (Management Science 52(7), 2006; read as HBS Working Paper 05-016) *[M; full]*
- **MacCormack et al. 2012.** Exploring the duality between product and organizational architectures: a test of the "mirroring" hypothesis (MacCormack, Baldwin & Rusnak, 2012). https://doi.org/10.1016/j.respol.2012.04.011 (Research Policy 41(8):1309–1324, 2012 (Crossref); HBS Working Paper 08-039) *[M; secondary]*
- **MacLean et al. 1991.** "Questions, options, and criteria: elements of design space analysis" (MacLean, Young, Bellotti & Moran, 1991). https://doi.org/10.1207/s15327051hci0603&4_2 (Human–Computer Interaction 6(3–4)). No open full text; read through a secondary source *[A; secondary]*
- **MADR.** Markdown Architectural Decision Records, current v4 (adr.github.io). https://adr.github.io/madr/ (page including the full template) *[A; full]*
- **Maharaj et al. 2025.** ETF: An Entity Tracing Framework for Hallucination Detection in Code Summaries (Maharaj, Munigala, Tamilselvam, Kumar, Sen, Kodeswaran, Mishra & Bhattacharyya, 2024/2025). https://arxiv.org/pdf/2410.14748 (arXiv 2410.14748v4 (IIT Bombay; IBM Research India)) *[M; partial]*
- **Malavolta et al. 2013.** What industry needs from architectural languages: a survey (Malavolta, Lago, Muccini, Pelliccione & Tang, 2013). http://www.ivanomalavolta.com/files/papers/TSE_2013.pdf (IEEE TSE 39(6): 869–891, 2013; DOI 10.1109/TSE.2012.74 (accepted version read)) *[M; partial]*
- **Mangano et al. 2015.** Sketch use by professional pairs at the whiteboard (Mangano, LaToza, Petre & van der Hoek, 2015). https://doi.org/10.1109/TSE.2014.2362924 (IEEE TSE 41(2):135–156). The ORO, ResearchGate and IEEE copies were walled *[—; inaccessible]*
- **Markov et al. 2025.** POE-Δ: A Framework for Change Engineering (Markov, Hall & Rapanotti, 2025). https://arxiv.org/pdf/2504.03780v1 (arXiv 2504.03780 v1 (3 Apr 2025). The framework derives from Problem Oriented Engineering (POE), itself a descendant of problem frames; it uses Jackson's notion of phenomena) *[M; partial]*
- **matklad 2021.** "ARCHITECTURE.md" (Aleksey Kladov, 2021). https://matklad.github.io/2021/02/06/ARCHITECTURE.md.html *[A; full]*
- **Medvidovic & Taylor 2000.** A classification and comparison framework for software architecture description languages (Medvidovic & Taylor, 2000). https://www.ics.uci.edu/~taylor/documents/2000-ADLs-TSE.pdf (IEEE TSE 26(1): 70–93, Jan 2000) *[A; full]*
- **Medvidovic 2007.** Moving architectural description from under the technology lamppost: keynote slides (Medvidovic, with Taylor & Dashofy, 2007). https://ic.unicamp.br/sbcars2007/tecnicas/presentations/Medvidovic_Lamppost.pdf (keynote slides, SBCARS 2007 (the paper is in Information and Software Technology 49(1): 12–31, 2007; inaccessible, paywall)) *[A; partial]*
- **Mendling et al. 2010.** Seven process modeling guidelines (7PMG) (Mendling, Reijers & van der Aalst, 2010). https://eprints.qut.edu.au/12340/1/12340.pdf (Information and Software Technology 52(2):127–136, 2010, doi:10.1016/j.infsof.2009.08.004. Read as the 2008 QUT author manuscript) *[M; full]*
- **Meng & Jackson 2025.** What You See Is What It Does: A Structural Pattern for Legible Software (Meng & Jackson, 2025). https://arxiv.org/pdf/2508.14511v2 (Onward! '25 (Singapore, Oct 2025), per the paper's running header; arXiv 2508.14511 v2) *[R; partial]*
- **Merino et al. 2018.** A systematic literature review of software visualization evaluation (Merino, Ghafari, Anslow & Nierstrasz, 2018). https://scg.unibe.ch/archive/papers/Meri18a.pdf (Journal of Systems and Software 144:165–180, 2018. DOI 10.1016/j.jss.2018.06.027) *[M; partial]*
- **Meyer 1992.** Applying "design by contract" (Meyer 1992). https://se.inf.ethz.ch/~meyer/publications/computer/contract.pdf (IEEE Computer 25(10):40–51, 1992, doi:10.1109/2.161279) *[A; full]*
- **Migliorini et al. 2024.** Architectural views: the state of practice in open-source software projects (Migliorini, Verdecchia, Malavolta, Lago & Vicario, 2024). https://robertoverdecchia.github.io/papers/ECSA_2024.pdf (ECSA 2024 (Springer LNCS); DOI 10.1007/978-3-031-70797-1_27) *[M; full]*
- **MIT 6.170 2005.** "Module Dependence Diagrams", 6.170 Lecture 10 (MIT 6.170 staff; instructors Daniel Jackson and Srini Devadas, 2005). https://ocw.mit.edu/courses/6-170-laboratory-in-software-engineering-fall-2005/db198c4be27061592c1654a72895aff4_lec10.pdf *[A; full]*
- **Mo et al. 2015.** Hotspot patterns: the formal definition and automatic detection of architecture smells (Mo, Cai, Kazman & Xiao, 2015). http://www.cs.drexel.edu/~yfcai/papers/2015/wicsa2015.pdf (Proc. WICSA 2015, pp. 51–60) *[M; partial]*
- **Mo et al. 2016.** Decoupling level: a new metric for architectural maintenance complexity (Mo, Cai, Kazman, Xiao & Feng, 2016). http://www.cs.drexel.edu/~yfcai/papers/2016/icse2016-DL.pdf (Proc. ICSE 2016, pp. 499–510. DOI 10.1145/2884781.2884825) *[M; partial]*
- **Mohsenimofidi et al. 2026.** Context Engineering for AI Agents in Open-Source Software (Mohsenimofidi, Galster, Treude & Baltes, 2026). https://arxiv.org/pdf/2510.21413v3 (MSR '26, doi 10.1145/3793302.3793350; arXiv 2510.21413v3) *[M; full]*
- **Montesi 2013.** Choreographic programming (Montesi, 2013). https://www.fabriziomontesi.com/files/choreographic_programming.pdf (PhD dissertation, IT University of Copenhagen, 2013) *[T; partial]*
- **Moody 2003.** The method evaluation model: a theoretical model for validating information systems design methods (Moody, 2003). https://aisel.aisnet.org/ecis2003/79/ (ECIS 2003 Proceedings, paper 79) *[X; abstract]*
- **Moody 2005.** Moody 2005, on evaluating the quality of conceptual models. https://doi.org/10.1016/j.datak.2004.12.005 (Data & Knowledge Engineering 55(3):243–276). Not searched beyond the publisher *[—; inaccessible]*
- **Moody 2009.** "The 'physics' of notations: toward a scientific basis for constructing visual notations in software engineering" (Daniel Moody, 2009). https://doi.org/10.1109/TSE.2009.67 (IEEE TSE 35(6):756–779). No open copy; its principles were read through Guerreiro, Amaral & Goulão 2023, Table II, https://arxiv.org/pdf/2304.08654 *[A; secondary]*
- **Moreira 2025.** Reliable Software in the LLM Era (Moreira, 2025). https://quint.sh/posts/llm_era (Quint blog (Informal Systems), 17 Nov 2025) *[R; full]*
- **Murphy & Notkin 1997.** Reengineering with reflexion models: a case study (Murphy & Notkin, 1997). https://www.cs.ubc.ca/~murphy/papers/rm/rm-case-study.pdf (IEEE Computer 30(8):29–36, 1997; copy held from an earlier survey) *[R; full]*
- **Murphy et al. 1995.** Software reflexion models: bridging the gap between source and high-level models (Murphy, Notkin & Sullivan, 1995). https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf (Proc. ACM SIGSOFT FSE 1995; copy held from an earlier survey) *[R; full]*
- **Naboichenko & Peinl 2026.** Unlocking UML Class Diagram Understanding in Vision Language Models (Naboichenko & Peinl, 2026). https://arxiv.org/pdf/2605.11634 (arXiv 2605.11634 (Hof University of Applied Sciences)) *[X; partial]*
- **Nam et al. 2024.** Using an LLM to Help With Code Understanding (Nam, Macvean, Hellendoorn, Vasilescu & Myers, 2024). https://arxiv.org/pdf/2307.08177v3 (ICSE '24; arXiv 2307.08177v3) *[X; partial]*
- **Nayebi et al. 2019.** A longitudinal study of identifying and paying down architectural debt (Nayebi, Cai, Kazman, Ruhe, Feng, Carlson & Chew, 2019). http://www.cs.drexel.edu/~yfcai/papers/2019/icse2019_seip.pdf (Proc. ICSE 2019 (SEIP track)) *[R; full]*
- **Netflix Conductor.** Netflix Conductor documentation, "Why not peer to peer choreography?" (Conductor v2.31.0 docs, restating the rationale of the 2016 blog post). https://raw.githubusercontent.com/Netflix/conductor/v2.31.0/docs/docs/index.md *[R; full]*
- **Newcombe 2011.** "Debugging designs" (Chris Newcombe, 2011). HPTS 2011 slides and speaker notes, from a copy held from an earlier survey; no public URL was recorded *[R; full]*
- **Newcombe et al. 2014.** "Use of formal methods at Amazon Web Services" (Newcombe, Rath, Zhang, Munteanu, Brooker & Deardeuff, 2014). https://lamport.azurewebsites.net/tla/formal-methods-amazon.pdf (Amazon technical report, 29 Sep 2014; published as "How Amazon Web Services uses formal methods", CACM 58(4):66–73, 2015, doi:10.1145/2699417, of which excerpts were read) *[R; full]*
- **NIST 1993.** *Integration Definition for Function Modeling (IDEF0)*, FIPS PUB 183 (National Institute of Standards and Technology, 21 Dec 1993). https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub183.pdf (§§1–3 read). Read with Ross, "Structured analysis (SA): a language for communicating ideas", IEEE TSE SE-3(1):16–34, 1977, doi:10.1109/TSE.1977.229900, of which only the abstract was read *[A; partial]*
- **Nuseibeh et al. 1994.** A framework for expressing the relationships between multiple views in requirements specification (Nuseibeh, Kramer & Finkelstein 1994). https://openaccess.city.ac.uk/id/eprint/26493/1/tse94.icse.pdf (IEEE TSE 20(10):760–773, 1994, doi:10.1109/32.328995) *[A; partial]*
- **Nygard 2011.** Documenting architecture decisions (Nygard, 2011). https://www.cognitect.com/blog/2011/11/15/documenting-architecture-decisions (Cognitect blog, 15 November 2011) *[A; full]*
- **Okoe et al. 2019.** Node-link or adjacency matrices: old question, new insights (Okoe, Jianu & Kobourov, 2019). https://www2.cs.arizona.edu/~kobourov/NL-AM-TVCG18.pdf (IEEE Transactions on Visualization and Computer Graphics 25(10):2940–2952, 2019. DOI 10.1109/TVCG.2018.2865940) *[X; full]*
- **Otero & Dolado 2004.** "Evaluation of the comprehension of the dynamic modeling in UML" (Otero & Dolado, 2004). https://doi.org/10.1016/s0950-5849(03)00108-3 (Information and Software Technology 46(1):35–53). ScienceDirect bot wall *[—; inaccessible]*
- **Ouyang et al. 2025.** RepoGraph: Enhancing AI Software Engineering with Repository-level Code Graph (Ouyang, Yu, Ma, Xiao, Zhang, Jia, Han, Zhang & Yu, 2025). https://arxiv.org/pdf/2410.14684v2 (ICLR 2025; arXiv 2410.14684v2) *[X; partial]*
- **Ouyang et al. 2026.** Benchmarking and evaluating VLMs for software architecture diagram understanding (Ouyang et al., 2026). https://arxiv.org/pdf/2604.04009v1 (arXiv 2604.04009v1 (April 2026); King's College London and British Telecom) *[X; partial]*
- **Ozkaya & Erata 2020.** Ozkaya & Erata 2020, on UML use per viewpoint (Information and Software Technology 121:106275). ScienceDirect only *[—; inaccessible]*
- **Ozkaya 2016.** What is software architecture to practitioners: a survey (Ozkaya, 2016). https://www.scitepress.org/Papers/2016/58260/58260.pdf (Proc. MODELSWARD 2016, pp. 677–686; DOI 10.5220/0005826006770686) *[M; full]*
- **Ozkaya 2018.** Ozkaya 2018, a survey of 115 practitioners on informal and formal architecture modelling notations (Information and Software Technology 95:15–33). ScienceDirect only *[—; inaccessible]*
- **Parnas 1972.** On the criteria to be used in decomposing systems into modules (Parnas, 1972). https://wstomv.win.tue.nl/edu/2ip30/references/criteria_for_modularization.pdf (Communications of the ACM 15(12):1053–1058, 1972; copy held from an earlier survey) *[A; full]*
- **Parnas 1979.** Designing software for ease of extension and contraction (Parnas, 1979). https://www.cs.drexel.edu/~yc349/CS575/Week2/Extension%20and%20Contraction.pdf (IEEE Transactions on Software Engineering SE-5(2):128–138, 1979; copy held from an earlier survey) *[A; partial]*
- **Parnas et al. 1985.** The modular structure of complex systems (Parnas, Clements & Weiss, 1985). https://john.cs.olemiss.edu/~hcc/csci555/notes/localcopy/Parnas_Modular_Structure.pdf (IEEE Transactions on Software Engineering SE-11(3):259–266, 1985 (A-7E module guide); copy held from an earlier survey) *[R; full]*
- **Parsons & Cole 2005.** Parsons & Cole 2005, guidelines for the experimental evaluation of representation fidelity in diagrammatic conceptual modelling. https://doi.org/10.1016/j.datak.2004.12.008 (Data & Knowledge Engineering 55(3):327–342). Paywall *[—; inaccessible]*
- **Pereira et al. 2026.** Towards a Characterization of Microservice Architectures Generated by Large Language Models (Pereira, Sousa, Dantas Filho, Albuquerque, Perkusich, Gorgônio & Perkusich, 2026). https://arxiv.org/pdf/2609.20308 (JAWs 2026; arXiv 2609.20308) *[X; partial]*
- **Perry & Wolf 1992.** Foundations for the study of software architecture (Perry & Wolf, 1992). https://users.ece.utexas.edu/~perry/work/papers/swa-sen.pdf (ACM SIGSOFT Software Engineering Notes 17(4): 40–52, Oct 1992) *[A; full]*
- **Petre 1995.** Why looking isn't always seeing: readership skills and graphical programming (Petre, 1995). https://doi.org/10.1145/203241.203251 (Communications of the ACM 38(6):33–44 (1995); DOI 10.1145/203241.203251) *[M; abstract]*
- **Petre 2009.** Petre 2009, on expert design practice and representations. https://doi.org/10.1145/1595696.1595731 (ESEC/FSE 2009, pp. 233–242). The ORO, academia.edu and ACM copies were walled *[—; inaccessible]*
- **Petre 2013.** UML in practice (Petre, 2013). https://www.pragmadev.com/downloads/UmlInPractice.pdf (Proc. 35th ICSE, 2013, pp. 722–731; DOI 10.1109/ICSE.2013.6606618) *[M; full]*
- **Petre 2014.** Petre 2014, responses to "UML in practice". https://doi.org/10.1007/s10270-014-0430-4 (SoSyM 13(4):1225–1235). Springer and ACM only; no abstract in Crossref *[—; inaccessible]*
- **Phalp & Cox 2000.** "Picking the right problem frame — an empirical study" (Phalp & Cox, 2000). https://doi.org/10.1023/A:1026538531893 (Empirical Software Engineering 5(3):215–228). Closed *[—; inaccessible]*
- **Purchase et al. 2001.** Graph drawing aesthetics and the comprehension of UML class diagrams: an empirical study (Purchase, McGill, Colpoys & Carrington, 2001). https://web.archive.org/web/20050711060135id_/http://crpit.com/confpapers/CRPITV9Purchase2.pdf (Australian Symposium on Information Visualisation (InVis.au 2001), CRPIT vol. 9, Australian Computer Society (2001)) *[X; partial]*
- **Robillard & Medvidović 2016.** Disseminating architectural knowledge on open-source projects: a case study of the book "Architecture of Open-Source Applications" (Robillard & Medvidović, 2016). https://www.cs.mcgill.ca/~martin/papers/icse2016a.pdf (Proc. ICSE 2016, pp. 476–487; DOI 10.1145/2884781.2884792) *[M; partial]*
- **Robinson 2006.** "Consumer-Driven Contracts: A Service Evolution Pattern" (Ian Robinson, 2006). https://martinfowler.com/articles/consumerDrivenContracts.html (martinfowler.com) *[A; full]*
- **Romeo et al. 2025.** UML is back. Or is it? The past, present and future of UML in open source software (Romeo, Raglianti, Nagy & Lanza, 2025). https://www.inf.usi.ch/phd/raglianti/publications/Romeo2025a.pdf (ICSE 2025, pp. 2342–2354; DOI 10.1109/ICSE55347.2025.00155) *[M; partial]*
- **Rosik et al. 2011.** Assessing architectural drift in commercial software development: a case study (Rosik, Le Gear, Buckley, Babar & Connolly 2011). https://doi.org/10.1002/spe.999 (Software: Practice and Experience 41(1):63–86, 2011, doi:10.1002/spe.999; copy held from an earlier survey) *[M; abstract]*
- **Rost et al. 2013.** Software architecture documentation for developers: a survey (Rost, Naab, Lima & von Flach Chavez, 2013; IESE report 2014). https://www.iese.fraunhofer.de/content/dam/iese/dokumente/alte-dateien/study_software_architecture_documentation_for_developers_survey-en-fraunhofer_iese.pdf (ECSA 2013, LNCS 7957, pp. 72–88, DOI 10.1007/978-3-642-39031-9_7. Read as the Fraunhofer IESE report "Architecture Documentation for Developers: A Survey". Companion: Lima Neto et al., arXiv 1510.06229 (2015), analyses the 31 Brazilian participants of the same survey) *[M; partial]*
- **Rozanski & Woods.** *Software Systems Architecture* viewpoint catalogue, companion website (Nick Rozanski & Eóin Woods): viewpoints, information and concurrency pages. https://www.viewpoints-and-perspectives.info/home/viewpoints/ *[A; full]*
- **Rozenblit & Keil 2002.** The misunderstood limits of folk science: an illusion of explanatory depth (Rozenblit & Keil, 2002). https://pmc.ncbi.nlm.nih.gov/articles/PMC3062901/ (Cognitive Science 26(5):521–562 (2002); DOI 10.1207/s15516709cog2605_1; PMCID PMC3062901) *[X; partial]*
- **Rücker 2019.** Monitoring and managing workflows across collaborating microservices (Rücker, 2019). https://www.infoq.com/articles/monitor-workflow-collaborating-microservices (InfoQ, 28 Feb 2019) *[A; full]*
- **Sangal et al. 2005.** Using dependency models to manage complex software architecture (Sangal, Jordan, Sinha & Jackson, 2005). https://groups.csail.mit.edu/sdg/pubs/2005/oopsla05-dsm.pdf (Proc. OOPSLA 2005, pp. 167–176; copy held from an earlier survey) *[R; full]*
- **Santos et al. 2025.** Decoding the Configuration of AI Coding Agents: Insights from Claude Code Projects (Santos, Costa, Montandon & Valente, 2025). https://arxiv.org/pdf/2511.09268 (arXiv 2511.09268v2) *[M; full]*
- **Scaife & Rogers 1996.** External cognition: how do graphical representations work? (Scaife & Rogers, 1996). https://www.sussex.ac.uk/informatics/cogslib/reports/csrp/csrp335.pdf (International Journal of Human–Computer Studies 45(2):185–213 (1996); DOI 10.1006/ijhc.1996.0048. Read as University of Sussex Cognitive Science Research Paper 335 (pre-publication; TR pages)) *[A; partial]*
- **Scanniello et al. 2014.** On the impact of UML analysis models on source-code comprehensibility and modifiability (Scanniello, Gravino, Genero, Cruz-Lemus & Tortora, 2014). https://doi.org/10.1145/2491912 (ACM Transactions on Software Engineering and Methodology 23(2) (2014); DOI 10.1145/2491912) *[X; abstract]*
- **Scanniello et al. 2018.** Scanniello et al. 2018, an aggregation of 12 experiments on UML models and source-code comprehension. https://doi.org/10.1007/s10664-017-9591-4 (Empirical Software Engineering). Springer only *[—; inaccessible]*
- **Schmid et al. 2025.** Software Architecture Meets LLMs: A Systematic Literature Review (Schmid, Hey, Armbruster, Corallo, Fuchß, Keim, Liu & Koziolek, 2025). https://arxiv.org/pdf/2505.16697v1 (arXiv 2505.16697v1; copy held from an earlier survey) *[M; partial]*
- **Schneider et al. 2024.** How dataflow diagrams impact software security analysis: an empirical experiment (Schneider, Díaz Ferreyra, Quéval, Simhandl, Zdun & Scandariato, 2024). https://arxiv.org/pdf/2401.04446 (arXiv 2401.04446 (2024)) *[X; partial]*
- **Selic 2008.** Personal reflections on automation, programming culture, and model-based software engineering (Selic, 2008). http://www.cs.toronto.edu/~chechik/courses18/csc2125/paper5.pdf (Automated Software Engineering 15(3–4):379–391 (2008); DOI 10.1007/s10515-008-0035-7) *[A; partial]*
- **Sendall & Küster 2004.** Taming model round-trip engineering (Sendall & Küster 2004). https://s23m.com/oopsla2004/sendall.pdf (Workshop on Best Practices for Model-Driven Software Development, OOPSLA 2004, Vancouver) *[A; partial]*
- **Serra & Dunlosky 2010.** Metacomprehension judgements reflect the belief that diagrams improve learning from text (Serra & Dunlosky, 2010). https://doi.org/10.1080/09658211.2010.506441 (Memory 18(7):698–711 (2010); DOI 10.1080/09658211.2010.506441) *[X; abstract]*
- **Sharafi et al. 2013.** An empirical study on the efficiency of graphical vs. textual representations in requirements comprehension (Sharafi, Marchetto, Susi, Antoniol & Guéhéneuc, 2013). https://web.archive.org/web/20180721233244id_/http://www.ptidej.net/publications/documents/ICPC13.doc.pdf (Proc. ICPC 2013, pp. 33–42; DOI 10.1109/ICPC.2013.6613831) *[X; partial]*
- **Sharif & Maletic 2010.** An eye tracking study on the effects of layout in understanding the role of design patterns (Sharif & Maletic, 2010). https://web.archive.org/web/20110401055749id_/http://www.cs.kent.edu/~jmaletic/papers/ICSM10-Sharif.pdf (Proc. ICSM 2010 (IEEE)) *[X; partial]*
- **Shaw & Petre 2024.** Design spaces and how software designers use them: a sampler (Shaw & Petre, 2024). https://arxiv.org/pdf/2407.18502 (Designing '24 (ICSE workshop), 8 pp.; DOI 10.1145/3643660.3643941; arXiv 2407.18502) *[A; partial]*
- **Shaw 1994.** Procedure calls are the assembly language of software interconnection: connectors deserve first-class status (Shaw, 1994). https://resources.sei.cmu.edu/documents/1101/1994_005_001_16277.pdf (CMU/SEI-94-TR-002, January 1994 (also LNCS 1078, 1996)) *[A; partial]*
- **Shaw 1995.** Making choices: a comparison of styles for software architecture / Comparing architectural design styles (Shaw, 1994/1995). http://www.cs.cmu.edu/~Compose/makingchoices.pdf (IEEE Software 12(6), 27–41, 1995; DOI 10.1109/52.469758. Read: May 1994 preprint "Making Choices: A Comparison of Styles for Software Architecture") *[M/A; full]*
- **Shbita et al. 2025.** MermaidSeqBench: an evaluation benchmark for NL-to-Mermaid sequence diagram generation (Shbita, Ahmed & DeLuca, 2025). https://arxiv.org/pdf/2511.14967v3 (arXiv:2511.14967v3 (IBM Research)) *[X; partial]*
- **Sigelman et al. 2010.** Dapper, a large-scale distributed systems tracing infrastructure (Sigelman et al., 2010). https://static.googleusercontent.com/media/research.google.com/en//archive/papers/dapper-2010-1.pdf (Google Technical Report dapper-2010-1, April 2010) *[R; partial]*
- **Silva et al. 2026.** "Structural Validation of LLM-Generated Microservice Decompositions Using Source-Code Dependencies" (Silva et al., 2026). https://arxiv.org/pdf/2607.28331v1 (arXiv 2607.28331v1, 30 Jul 2026; a companion study of the same o3-generated architectures as Albuquerque et al. 2026) *[X; partial]*
- **Singjai et al. 2021.** Practitioner Views on the Interrelation of Microservice APIs and Domain-Driven Design: A Grey Literature Study Based on Grounded Theory (Singjai, Zdun & Zimmermann, 2021). https://zenodo.org/record/4493865/files/api_ddd_grey_literature_based_gt.pdf (ICSA 2021, pp. 25–35; DOI 10.1109/ICSA51549.2021.00011 (green OA copy on Zenodo)) *[M; partial]*
- **Smithy documentation.** Smithy 2.0 documentation home page and FAQ (AWS). https://smithy.io/2.0/index.html (read Sept 2026) *[A; full]*
- **Sobek et al. 1999.** Toyota's principles of set-based concurrent engineering (Sobek, Ward & Liker, 1999). https://sloanreview.mit.edu/article/toyotas-principles-of-setbased-concurrent-engineering/ (Sloan Management Review 40(2), 67–83) *[M; partial]*
- **Soni et al. 1995.** Software architecture in industrial applications (Soni, Nord & Hofmeister, 1995). https://doi.org/10.1145/225014.225033 (Proc. 17th ICSE, 1995, pp. 196–207; DOI 10.1145/225014.225033) *[M; secondary]*
- **Sosa et al. 2004.** The misalignment of product architecture and organizational structure in complex product development (Sosa, Eppinger & Rowles, 2004). https://doi.org/10.1287/mnsc.1040.0289 (Management Science 50(12):1674–1689, 2004. DOI 10.1287/mnsc.1040.0289) *[M; abstract]*
- **SPSD 2010.** Studying Professional Software Design workshop materials (2010). The site has moved; the archived copy says videos and transcripts were released only on request *[—; inaccessible]*
- **Stevanetic & Zdun 2018.** Supporting the analyzability of architectural component models: empirical findings and tool support (Stevanetic & Zdun, 2018). http://eprints.cs.univie.ac.at/5570/1/paper.pdf (Empirical Software Engineering (2018), pp. 3578–3625 (per the University of Vienna eprints listing)) *[X; partial]*
- **Stevens et al. 1974.** Structured design (Stevens, Myers & Constantine, 1974). http://web.archive.org/web/20061209123335/http://www.research.ibm.com/journal/sj/132/ibmsj1302C.pdf (IBM Systems Journal 13(2):115–139, 1974; copy held from an earlier survey) *[A; partial]*
- **Steward 1981.** "The design structure system" (Donald Steward, 1981). https://doi.org/10.1109/TEM.1981.6448589 (IEEE TEM EM-28(3):71–74). IEEE Xplore did not respond; known only as a citation *[—; inaccessible]*
- **Stiller 2024.** Navigating software architecture at scale: insights from Decathlon's architecture process (Stiller, InfoQ, 2024). https://www.infoq.com/news/2024/07/decathlon-architecture-process/ (InfoQ news article with interview of R. Tahar (staff engineer), 24 Jul 2024) *[R; full]*
- **Störrle 2014; Störrle 2018.** Störrle 2014, "Size matters", on diagram size and layout. https://doi.org/10.1007/978-3-319-11653-2_32 (MODELS 2014). Read with Störrle 2018, https://doi.org/10.1007/s10270-016-0529-x (SoSyM). Neither was accessible *[—; inaccessible]*
- **Sturtevant 2013.** System design and the cost of architectural complexity (Sturtevant, 2013). https://dsmsuite.github.io/external/CostOfComplexityReport.pdf (PhD thesis, MIT Engineering Systems Division, February 2013 (supervisor A. MacCormack; chair S. Eppinger)) *[M; partial]*
- **Su et al. 2026.** Evaluating large language models for detecting architectural decision violations (Su, Bakhtin, Ahmad, Esposito, Lenarduzzi & Taibi 2026). https://arxiv.org/pdf/2602.07609 (arXiv 2602.07609v1, 7 Feb 2026) *[X; partial]*
- **Sullivan et al. 2001.** The structure and value of modularity in software design (Sullivan, Griswold, Cai & Hallen, 2001). https://www.cs.drexel.edu/~yc349/papers/2005-2001/fse2001.pdf (Proc. ESEC/FSE 2001, pp. 99–108; copy held from an earlier survey) *[T; full]*
- **Tang et al. 2006.** A survey of architecture design rationale (Tang, Babar, Gorton & Han, 2005/2006). https://ndownloader.figshare.com/files/47737432 (Journal of Systems and Software 79(12), 1792–1804, 2006; DOI 10.1016/j.jss.2006.04.029. Read: Swinburne TR SUTICT-TR2005.02 (31 May 2005)) *[M; partial]*
- **Tang et al. 2010.** What makes software design effective? (Tang, Aleti, Burge & van Vliet, 2010). https://ndownloader.figshare.com/files/47520641 (Design Studies 31(6), 614–640; DOI 10.1016/j.destud.2010.09.004. Read: Swinburne author version) *[M; partial]*
- **Tang et al. 2018.** Improving software design reasoning — a reminder card approach (Tang, Bex, Schriek & van der Werf, 2018). https://dspace.library.uu.nl/server/api/core/bitstreams/fb93de88-0c9a-4762-8122-cc6e1eb2087a/content (Journal of Systems and Software 144, 22–40; DOI 10.1016/j.jss.2018.05.019) *[X; partial]*
- **Tohidi et al. 2006.** Getting the right design and the design right: testing many is better than one (Tohidi, Buxton, Baecker & Sellen, 2006). https://www.billbuxton.com/rightDesign.pdf (CHI 2006, 1243–1252; DOI 10.1145/1124772.1124960) *[X; full]*
- **Turpin et al. 2023.** Language models don't always say what they think: unfaithful explanations in chain-of-thought prompting (Turpin, Michael, Perez & Bowman, 2023). https://arxiv.org/pdf/2305.04388 (NeurIPS 2023; arXiv 2305.04388) *[X; partial]*
- **Ubl 2020.** Design docs at Google (Ubl, 2020). https://www.industrialempathy.com/posts/design-docs-at-google/ (Malte Ubl, "Design Docs at Google", industrialempathy.com, published 6 July 2020) *[R; full]*
- **Uchitel et al. 2001.** "Detecting implied scenarios in message sequence chart specifications" (Uchitel, Kramer & Magee, 2001). https://doi.org/10.1145/503271.503220 (ESEC/FSE 2001, SEN 26(5):74–82; abstract read through Crossref) *[T; abstract]*
- **Uchitel et al. 2004.** "Incremental elaboration of scenario-based specifications and behavior models using implied scenarios" (Uchitel, Kramer & Magee, 2004). https://doi.org/10.1145/1005561.1005563 (ACM TOSEM 13(1):37–85; abstract read through Crossref, truncated) *[T; abstract]*
- **Ulfat et al. 2026.** Measuring LLM Trust Allocation Across Conflicting Software Artifacts (Ulfat, Sabit & Hossain, 2026). https://arxiv.org/pdf/2604.03447 (arXiv 2604.03447v2) *[X; partial]*
- **van der Linden & Hadar 2016.** Evaluating the evaluators: an analysis of cognitive effectiveness improvement efforts for visual notations (van der Linden & Hadar, 2016). https://www.scitepress.org/PublishedPapers/2016/58958/58958.pdf (Proc. ENASE 2016, SciTePress, pp. 222–227; DOI 10.5220/0005895802220227) *[M; full]*
- **van der Linden & Hadar 2019.** The systematic review of Physics of Notations applications (van der Linden & Hadar, 2019). https://doi.org/10.1109/TSE.2018.2802910 (IEEE TSE). Metadata only; the ENASE 2016 precursor, van der Linden & Hadar 2016, was read instead *[—; inaccessible]*
- **van Heesch & Avgeriou 2011.** Mature architecting: a survey about the reasoning process of professional architects (van Heesch & Avgeriou, 2011). https://pure.rug.nl/ws/portalfiles/portal/14492495/2011ProcWICSAvHeesch.pdf (WICSA 2011, 260–269; DOI 10.1109/WICSA.2011.42) *[M; partial]*
- **Vasilopoulos 2026.** Codified Context: Infrastructure for AI Agents in a Complex Codebase (Vasilopoulos, 2026). https://arxiv.org/pdf/2602.20478 (arXiv 2602.20478v1 (independent researcher)) *[R; partial]*
- **Velsh et al. 2026.** Stateful multi-agent LLMs for cross-view interface alignment in automotive MBSE (Velsh, Petrovic & Knoll 2026). https://arxiv.org/pdf/2608.08038 (arXiv 2608.08038v1, 8 Aug 2026) *[X; full]*
- **Vernon 2011.** Effective Aggregate Design, Part I: Modeling a Single Aggregate (Vernon, 2011). https://www.dddcommunity.org/wp-content/uploads/files/pdf_articles/Vernon_2011_1.pdf (Essay, Part I of three, © 2011 Vaughn Vernon, CC BY-ND 3.0 (dddcommunity.org); reviewed by Evans and Rayner per its acknowledgements; copy held from an earlier survey) *[A; full]*
- **Vural & Koyuncu 2021.** Does Domain-Driven Design Lead to Finding the Optimal Modularity of a Microservice? (Vural & Koyuncu, 2021). https://ieeexplore.ieee.org/ielx7/6287639/9312710/09359794.pdf (IEEE Access 9 (2021); DOI 10.1109/ACCESS.2021.3060895 (open access)) *[X; partial]*
- **W3C 2005.** Web Services Choreography Description Language Version 1.0 (W3C Candidate Recommendation, 2005) and W3C Web Services Choreography Working Group page (closed 2009). https://www.w3.org/TR/ws-cdl-10/ ; https://www.w3.org/2002/ws/chor/ (N. Kavantzas et al. (eds.), W3C CR 9 November 2005; W3C WS-Choreography WG home page) *[A; partial]*
- **Wan et al. 2023.** Software architecture in practice: challenges and opportunities (Wan, Zhang, Xia, Jiang & Lo, 2023). https://arxiv.org/pdf/2308.09978 (Proc. ESEC/FSE 2023; arXiv:2308.09978) *[M; partial]*
- **Warnett & Zdun 2024.** On the understandability of MLOps system architectures (Warnett & Zdun, 2024). http://eprints.cs.univie.ac.at/8061/1/On_the_Understandability_of_MLOps_System_Architectures.pdf (IEEE Transactions on Software Engineering (2024); DOI 10.1109/TSE.2024.3367488 (accepted author version, CC BY 4.0)) *[X; partial]*
- **Waseem et al. 2021.** Design, Monitoring, and Testing of Microservices Systems: The Practitioners' Perspective (Waseem, Liang, Shahin, Di Salle, Márquez, 2021). https://arxiv.org/pdf/2108.03384v2 (arXiv 2108.03384 v2 (21 Aug 2021), "Preprint submitted to Journal of Systems and Software"; authors Waseem, Liang, Shahin, Di Salle and Márquez. The published version was not checked) *[M; partial]*
- **Wayne 2019.** "Why don't people use formal methods?" (Hillel Wayne, 2019). https://www.hillelwayne.com/post/why-dont-people-use-formal-methods/ (21 Jan 2019; read with his "The business case for formal methods", 22 Jan 2020, https://www.hillelwayne.com/post/business-case-formal-methods/. The author runs TLA+ and Alloy workshops) *[A; full]*
- **Wettel et al. 2011.** Software systems as cities: a controlled experiment (Wettel, Lanza & Robbes, 2011). https://wettel.github.io/download/Wettel11a-icse.pdf (Proc. ICSE 2011, pp. 551–560) *[X; partial]*
- **Whittle et al. 2014.** The state of practice in model-driven engineering (Whittle, Hutchinson & Rouncefield, 2014). https://eprints.lancs.ac.uk/id/eprint/69765/1/SO_SW_2012_12_0188.R1_Whittle.pdf (IEEE Software 31(3):79–85 (2014); DOI 10.1109/MS.2013.65) *[M; full]*
- **Wilczynski et al. 2023.** Concept-Centric Software Development: An Experience Report (Wilczynski, Gregoire-Wright & Jackson, 2023). https://arxiv.org/pdf/2304.14975v3 (Onward! 2023 (venue not verified); arXiv 2304.14975 v3 (19 Oct 2023) read) *[R; partial]*
- **Wilson Júnior et al. 2022.** On the use of UML in the Brazilian industry: a survey (Wilson Júnior, Farias & da Silva, 2022). https://journals-sol.sbc.org.br/index.php/jserd/article/download/2554/2005 (J. Software Engineering Research and Development 10:10 (2022); DOI 10.5753/jserd.2022.2554 as printed on the paper (a Crossref lookup returned 404)) *[M; partial]*
- **Wirfs-Brock et al. 2006.** Problem Frame Patterns: An Exploration of Patterns in the Problem Space (Wirfs-Brock, Taylor & Noble, 2006). https://www.wirfs-brock.com/PDFs/ProblemFramePatterns.pdf (PLoP 2006 (shepherded paper, per its acknowledgements)) *[A; partial]*
- **Wohlrab et al. 2019.** Improving the consistency and usefulness of architecture descriptions: guidelines for architects (Wohlrab, Eliasson, Pelliccione & Heldal, 2019). https://rebekkaa.github.io/files/icsa_19_guidelines.pdf (Proc. ICSA 2019 (IEEE); DOI 10.1109/ICSA.2019.00024) *[M; partial]*
- **Wohlrab et al. 2019b.** Boundary objects and their use in agile systems engineering (Wohlrab, Pelliccione, Knauss & Larsson, 2019). https://arxiv.org/pdf/1904.12131v1 (Journal of Software: Evolution and Process (2019), DOI 10.1002/smr.2166; accepted version arXiv:1904.12131) *[M; partial]*
- **Wong et al. 2011.** Detecting software modularity violations (Wong, Cai, Kim & Dalton, 2011). http://www.cs.drexel.edu/~yfcai/papers/2011/ICSE2011.pdf (Proc. ICSE 2011, pp. 411–420) *[M; partial]*
- **Woods & Bashroush 2015.** Modelling large-scale information systems using ADLs: an industrial experience report (Woods & Bashroush, 2015). https://www.eoinwoods.info/media/writing/JSS-ModellingInfoSysWithADLs.pdf (Journal of Systems and Software 99 (2015): 97–108) *[R; partial]*
- **Woods & Hilliard 2005.** Architecture description languages in practice: WICSA 5 working group report (Woods & Hilliard, 2005). https://www.eoinwoods.info/media/writing/WICSA2005-adls-in-practice-workshop.pdf (Working group report, WICSA 5, Pittsburgh, 9–10 Nov 2005 (4 pp.)) *[A; full]*
- **Woods 2004.** Experiences using viewpoints for information systems architecture: an industrial experience report (Woods, 2004). https://www.viewpoints-and-perspectives.info/vpandp/wp-content/themes/secondedition/doc/woods-viewpoint-experiences.pdf (EWSA 2004 (European Workshop on Software Architecture) paper; author PDF from the viewpoints-and-perspectives.info resources page) *[R; full]*
- **Wyrich et al. 2023.** 40 years of designing code comprehension experiments: a systematic mapping study (Wyrich, Bogner & Wagner, 2023). https://arxiv.org/pdf/2206.11102 (ACM Computing Surveys (2023); arXiv 2206.11102v2) *[M; partial]*
- **Xiao et al. 2014.** Design rule spaces: a new form of architecture insight (Xiao, Cai & Kazman, 2014). http://www.cs.drexel.edu/~yfcai/papers/2014/icse2014.pdf (Proc. ICSE 2014, pp. 967–977. DOI 10.1145/2568225.2568241) *[M; partial]*
- **Xie et al. 2009.** Design and evaluation of extensions to UML sequence diagrams for modeling multithreaded interactions (Xie, Kraemer, Stirewalt, Dillon & Fleming, 2009). http://sdflem.github.io/publications/Xie_et_al_IVS_2009.pdf (Information Visualization 8(2), 2009 (author manuscript)) *[X; partial]*
- **Yatani et al. 2009.** Understanding how and why open source contributors use diagrams in the development of Ubuntu (Yatani, Chung, Jensen & Truong, 2009). https://iis-lab.org/paper/CHI2009.pdf (CHI 2009 (DOI not verified)) *[M; partial]*
- **Yoshida et al. 2013.** The Scribble protocol language (Yoshida, Hu, Neykova & Ng, 2013), with the Scribble project page. https://www.dmi.unict.it/barba/FOND-LING-PROG-DISTR/PROGRAMMI-TESTI/READING-MATERIAL/ScribbleTutorial.pdf ; http://mrg.doc.ic.ac.uk/tools/scribble/ (TGC 2013, LNCS 8358, pp. 22–41, 2014; Mobility Reading Group Scribble project page) *[R; partial]*
- **Yourdon 2006.** Just Enough Structured Analysis (Yourdon, 2006 web edition of 1989 *Modern Structured Analysis*). https://zimmer.fresnostate.edu/~sasanr/Teaching-Material/SAD/JESA.pdf (E. Yourdon, *Just Enough Structured Analysis*, rev. 051406, www.yourdon.com, 2006 (freely released)) *[A; partial]*
- **Zave & Jackson 1997.** Four Dark Corners of Requirements Engineering (Zave & Jackson, 1997). https://www.pamelazave.com/4dc.pdf (ACM Transactions on Software Engineering and Methodology 6(1):1–30, January 1997 (author copy dated 16 July 1996)) *[T; partial]*
- **Zave 2012.** "Using lightweight modeling to understand Chord" (Pamela Zave, 2012). http://www.pamelazave.com/chord-ccr.pdf (ACM SIGCOMM CCR 42(2):49–57, doi:10.1145/2185376.2185383; copy held from an earlier survey) *[R; full]*
- **Zave 2017.** "Reasoning about identifier spaces: how to make Chord correct" (Pamela Zave, 2017). https://arxiv.org/pdf/1610.01140 (IEEE TSE 43(12); copy held from an earlier survey) *[R; full]*
- **Zhang et al. 2026.** Semantic-Enhanced Automatic Refinement of Architecture Recovery Results Using LLMs (Zhang, Liu, Sun, Xu, Sun, Li, Jin & Liu, 2026). https://arxiv.org/pdf/2607.23774 (ICSE '26, doi 10.1145/3744916.3773114; arXiv 2607.23774v1) *[X; partial]*
- **Zhong et al. 2024.** "Domain-Driven Design for Microservices: An Evidence-Based Investigation" (Zhong, Li, Huang, Liu, Chen, Zhang & Zhang, 2024). https://doi.org/10.1109/TSE.2024.3385835 (IEEE TSE 50(6):1425–1449). Read only as quoted by Zhang, Jiang, Fu, Cheng, Herb & Koziolek 2026, "Domain-Driven Design in Practice: A Mining Study of Maintenance and Evolution in Open-Source Repositories" (ICSME 2026 Registered Reports), https://arxiv.org/pdf/2606.23984 *[M; secondary]*
- **Zhong et al. 2025.** ImpossibleBench: Measuring LLMs' Propensity of Exploiting Test Cases (Zhong, Raghunathan & Carlini, 2025). https://arxiv.org/pdf/2510.20270v1 (arXiv 2510.20270v1 (Carnegie Mellon; Anthropic)) *[X; partial]*
- **Zhu et al. 2026.** AI-Generated Smells: An Analysis of Code and Architecture in LLM- and Agent-Driven Development (Zhu, Tsantalis & Rigby, 2026). https://arxiv.org/pdf/2605.02741 (arXiv 2605.02741v1 (Concordia University)) *[X; partial]*
- **Zimmermann et al. 2005.** Mining version histories to guide software changes (Zimmermann, Weissgerber, Diehl & Zeller, 2005). https://thomas-zimmermann.com/publications/files/zimmermann-tse-2005.pdf (IEEE Transactions on Software Engineering 31(6), 2005; copy held from an earlier survey) *[M; partial]*
- **Zugal et al. 2015.** Expressiveness and understandability considerations of hierarchy in declarative business process models (Zugal, Soffer, Pinggera & Weber, 2015). https://arxiv.org/pdf/1511.04058 (arXiv:1511.04058 (2015), version of a BPMDS/EMMSAD 2012 paper (per author line)) *[A; partial]*
