# Designing for separable components: criteria, transformations and the limits of splitting

## Scope and confidence

This survey asks what makes a software component small and separable enough
to reason about on its own. It also asks which design transformations turn an
entangled design into one with such components, and when splitting stops
helping. It serves three consumers:

- The **decomposition method design** needs to know which moves an iteration
  can make, and when splitting stops helping.
- The **strategy catalogue** needs moves with their applicability, resulting
  contracts, costs and counterexamples.
- The **evaluation design** needs to know which claims the trials must test.

Several neighbouring questions belong to sibling surveys: the redesign loop,
migration of existing implementations, compositional specification and
verification, high-abstraction representations, catalogue structure, and
measurement methodology. §10 lists the sources met here that belong to them.

**The corpus is deliberately weighted toward failure.** Advocacy dominates the
decomposition literature, so the searches targeted other kinds of evidence:
post-mortems, reports of years of real use, controlled experiments and formal
results. Where only an advocate's account exists, the survey says so. §4.5
reports the balance found.

**Every claim carries one of five evidence letters.**

| Letter | Kind of evidence |
|---|---|
| **T** | A theorem or a formal model |
| **X** | A controlled experiment, including a benchmark ablation that varies one factor |
| **M** | An empirical or observational study |
| **R** | A first-hand engineering report or post-mortem |
| **A** | Advocacy, a textbook assertion, or argument without reported evidence |

Most of the design literature is A or R. Recommendations that combine several
sources are marked **inference**; they are this survey's synthesis, not any
source's claim.

**The human added a standing lens during the survey.** Past practice is still
evidence. Its arguments often rest on premises about human developers, though,
and AI may change those premises. Each major section therefore ends with a short
*agent lens* note, and §5.8 consolidates the resulting premise audit. Every
statement there is labelled as documented evidence or as a hypothesis for the
trials. The lens adds analysis; it does not discount the human-era evidence.

**Confidence differs sharply across the five questions.**

| Question | Evidence base | Confidence |
|---|---|---|
| Criteria for independent reasoning | Many sources agree at A and R level. Formal criteria (T) exist for state, invariants and coordination. Direct empirical tests are few and indirect. | Moderate |
| Design transformations | Many named moves, mostly A and R. Measured before/after cases are few: Mozilla, Windows 7, TPC-C. | Moderate |
| Design freedom and requirement change | Formal methods (T), first-hand reports (R) and precise worked examples. There is no empirical study of whether designing for anticipated change pays off; YAGNI's own advocate says "we still have very little data". | Moderate |
| Over-decomposition | Machine-level costs are well measured. Effects on comprehension and maintenance are poorly measured. Reverse-migration reports are few and self-published. | Mixed |
| AI-assisted development | The literature is moving fast. There is a consistent signal on isolation and change spread (M, plus one X). No study restructures a codebase and re-measures agent success. | Low to moderate |

**How the evidence was gathered.** Seven web-research passes worked in parallel,
one per question cluster. Each returned verbatim quotes with URLs and marked
whether it had read the primary text or only an abstract. This survey's own
session then re-read the load-bearing quotes and figures against the primary
text. Two corrections came out of that: one source's hedged concern had been
reported as an observed failure, and one theorem had been paraphrased.

Quotes are verbatim as extracted, either through a summarising fetch tool or
through `pdftotext`. A search budget shared across the passes ran out part-way
through most of them. After that, sources were found only through known URLs,
links inside documents already fetched, and bibliographic APIs. Every claim below
that something is *absent* is therefore weaker than it would otherwise be.

## Findings at a glance

1. **A unit is separable when it owns a decision and the invariants that come
   with it, and when the changes that actually occur stay inside it. Size is a
   symptom, not the criterion.** Parnas, Meyer, Stevens–Myers–Constantine,
   Page-Jones, Beck, Opdyke, Evans and Helland each arrive at this from a
   different starting point. §1.5 shows that the empirical record does not
   support a size rule.

2. **Redrawing boundaries through a fixed design rarely creates independence.**
   In Sullivan et al.'s words, "Merely clustering a monolithic design into
   proto-modules does not produce a modular design." A real split first
   identifies the cause of a dependency and reifies it "as a separate design
   parameter". The moves in the literature sort into five kinds: redraw,
   enabling, re-conception, requirement and inverse (§2.1).

3. **For state, there are exact answers to where a boundary is cheap.**
   Invariant confluence, the CALM theorem and the scalable commutativity rule
   each give a formal condition (T) for when a split needs no coordination. Two
   moves follow from them: rewriting operations so they commute, and weakening a
   specification so they do. Documented before/after cases include `O_ANYFD`,
   "some unique ID" and the Dynamo shopping cart.

4. **Changing a requirement is a documented and sometimes unavoidable
   decomposition move.** The literature also shows how to keep the requested
   behaviour as the reference point:
   - restate the requirement in terms the machine can observe, and add explicit
     new requirements to cover the gap (Zave & Jackson);
   - weaken a goal, then propagate the change to its sibling and parent goals
     (van Lamsweerde & Letier);
   - offer the weaker interface as an opt-in (Clements et al.);
   - name the user-visible anomalies (DeCandia et al.).

   What a brief treats as fixed often is not. In the A-7E project, "all but four
   of the fundamental assumptions were rejected".

5. **First decompositions fail in recurring ways, and design changes fix them;
   further splitting does not.** The recurring failures are:
   - an over-specified interface (KWIC);
   - a level mistaken for a module (Parnas 1979);
   - an aggregate drawn around "false invariants" (Vernon);
   - a coordination hub that cost more than 5% of CPU (Mick West);
   - per-entity services whose "operational overhead increased linearly"
     (Segment);
   - boundary enforcement that distorted API design (Shopify).

6. **Over-decomposition is real, and even the strongest advocates of small units
   agree it is.** Ousterhout and Martin: "We agree that it is possible to
   over-decompose". Its machine-level costs are well measured, including RPC and
   datacenter taxes, microkernel IPC and protocol layering. Its cost to human
   understanding is poorly measured. Regrouping is a legitimate move, but a
   multivocal review found only four documented reverse migrations from
   microservices.

7. **Three kinds of evidence point the same way: overshooting toward modularity
   costs more than overshooting toward integration.**
   - A simulation found designers "better off erring on the side of integration
     rather than greater modularity" (Ethiraj & Levinthal).
   - An experiment found coupled problems solvable at small scale, but with
     scaling "very unfavorable: … O(3ⁿ) for humans" (Hirschi & Frey, as
     summarised in Frey's lecture slides, with the superscript restored after
     text extraction; paper not read).
   - Twenty years of deployment found that "All past attempts to export
     scheduling policy to user level have failed" (Heiser & Elphinstone).

   **Inference:** cost grows with the size of the largest coupled cluster, not
   with total size or with the number of units.

8. **No decomposition separates every concern, and hiding is never complete.**
   Sources: the "tyranny of the dominant decomposition", the expression problem,
   Garlan & Shaw's four KWIC designs, Kiczales's finding that hiding an
   implementation "is not generally possible", and Hyrum's Law. A decomposition
   is a bet on which changes will occur. The method has to choose which axis of
   change to isolate, and should choose it from the changes that actually occur.

9. **The agent evidence supports the human's claim, in a sharper form.**
   - Isolation and a small change footprint strongly predict agent success.
     Models "exhibit sharp declines as file count increases".
   - Decomposition as a verified design process improves generation, at a
     5–12× token cost.
   - First-hand reports say strict structure is "an early prerequisite" with
     agents.

   The comparative claim, "even more" than for humans, has not been measured.
   Modular *form* alone showed no benefit in the one direct test, and for the
   strongest models the benefit of structure shrinks in several benchmarks. The
   decisive experiment is to restructure a codebase and re-measure agent success
   on identical tasks. Nobody has run it.

10. **Many arguments against decomposing further rest on human costs: writing
    specifications, reading across files, team coordination and the cost of
    change.** Agents change these costs. The formal coordination results and the
    machine-level costs do not change, which makes them the most portable
    guidance. The shifts are listed as hypotheses in §5.8.

11. **The corpus's `codebase-design` skill covers module-level interface
    judgement well. It has no coverage of:**
    - dependency structure;
    - invariant ownership and coordination criteria;
    - re-conception and requirement moves;
    - over-decomposition at the scale of a system;
    - agent evidence.

## Coverage map

| Area | Traditions and source types searched | Left out or cross-linked |
|---|---|---|
| Classic modularity theory | Parnas (1972, 1976, 1979, 1985, 1994), Stevens–Myers–Constantine, Meyer, Lampson, Dijkstra, Simon; Baldwin & Clark; Sullivan et al.; the origin of the design structure matrix | The 1970s structured-design and JSP books, read only through papers and author retrospectives |
| Coupling and cohesion refinements | Connascence (Page-Jones, Weirich), Beck's change-relative coupling, Martin's single-responsibility and package principles, the Law of Demeter, command–query separation | The coupling-metric validation literature, beyond one result on size confounding |
| Code-level transformation catalogues | Fowler (1999, 2018) and the Beck & Fowler smells, Opdyke's thesis, Johnson & Foote's rules, Kerievsky (draft), Lakos (table of contents), SEI modifiability tactics, Norvig on patterns | Full texts of the GoF book and Lakos were not accessible; refactoring-risk studies not read |
| Representation and effects | Parse-don't-validate, unrepresentable illegal states, *Out of the Tar Pit*, functional core / imperative shell, sans-I/O, hexagonal architecture, data-oriented design, entity–component systems | Type-system literature specific to one language |
| State, invariants and coordination | DDD aggregates and context maps, Helland, sagas, CQRS and event sourcing, CRDTs, invariant confluence, CALM, the commutativity rule, RedBlue / Indigo / IPA / homeostasis; production reports on Megastore, F1, Spanner, GitHub and Figma | The formal CALM proofs; consensus protocols |
| Design freedom and requirements | Program families, the A-7E requirements, SCV/FAST, FODA, design spaces, Zave & Jackson, problem frames, goal-oriented obstacle analysis and realizability, RELAX, architecturally significant requirements, concept design | Literature on wicked problems and problem–solution co-evolution (named, not read) |
| Design theory outside software | Axiomatic design and its critics, Alexander, Simon, Ulrich, Whitney, Ethiraj & Levinthal | Economics of modularity beyond these |
| Over-decomposition and post-mortems | Microservices (advocacy, first-hand reports, reviews), SOA, CORBA, microkernels, protocol layering, AOP, component reuse, serverless, modular monoliths, event choreography | No first-hand post-mortem of event choreography was accessible; Newman's books not accessed |
| Empirical size and comprehension | Size–defect studies from 1984 to 2010 and the critiques of them; size confounding in metrics; studies of method length and code smells; comprehension experiments on delocalisation, inheritance depth, functional decomposition and control style; mirroring, congruence and coordination; measured re-modularisations | Basili & Perricone 1984 and Taenzer et al. 1989 were read only through secondary accounts; there is no professional-subject experiment on how finely to split functions |
| AI-assisted development | Code-generation and agent benchmarks (2023–26), long-context studies, decomposition-for-generation methods, repository mining of AI adoption, randomised trials, first-hand engineering reports | Proof-generation benchmarks (cross-link only) |
| The corpus's prior work | `codebase-design`, `simplify-project`, the Grove slicing rules | `model-led-development` (cross-link only) |

## 1. Criteria for independent reasoning

*Consumer: the method design, which needs a test for "separable enough".*

### 1.1 A unit is defined by what it owns, not by its size

**Parnas defined the module by what it knows, not what it does.**
- Definition: "In this context 'module' is considered to be a responsibility
  assignment rather than a subprogram"
  ([Parnas 1972](https://wstomv.win.tue.nl/edu/2ip30/references/criteria_for_modularization.pdf)).
- Procedure: begin "with a list of difficult design decisions or design decisions
  which are likely to change. Each module is then designed to hide such a decision
  from the others."
- The A-7E project restated the rule for a real system: "system details that are
  likely to change independently should be the secrets of separate modules; the
  only assumptions that should appear in the interfaces between modules are those
  that are considered unlikely to change"
  ([Parnas, Clements & Weiss 1985](https://john.cs.olemiss.edu/~hcc/csci555/notes/localcopy/Parnas_Modular_Structure.pdf))
  (R).
- Parnas was candid about the evidence. Whether his second KWIC decomposition is
  easier to understand was, he wrote, "my subjective judgment" (A).
- Sullivan et al. later recast information hiding "not in terms of decisions that
  are likely to change, but rather in terms of the invariance of certain decisions
  under changes in the environment"
  ([Sullivan et al. 2001](https://www.cs.drexel.edu/~yc349/papers/2005-2001/fse2001.pdf))
  (T, a model applied to one example).

**Meyer turned the goal into checkable criteria**
([Meyer 1997, ch. 3](https://bertrandmeyer.com/wp-content/upLoads/OOSC2.pdf)) (A):
- *Modular understandability*: "a human reader can understand each module without
  having to know the others, or, at worst, by having to examine only a few of the
  others".
- *Continuity*: "a small change in a problem specification will trigger a change
  of just one module, or a small number of modules".
- *Explicit interfaces*: "Whenever two modules A and B communicate, this must be
  obvious from the text of A or B or both."
- He also named a tension any method has to manage: "Composability is independent
  of decomposability. In fact, these criteria are often at odds."

**Three traditions define coupling by change, which makes it observable.**
- *Page-Jones*: two elements are "connascent if there is at least one change that
  could be made to A that would necessitate a change to B in order to preserve
  overall correctness". His rule: "minimize connascence across encapsulation
  boundaries by maximizing connascence within encapsulation boundaries"
  ([Page-Jones 1992](https://doi.org/10.1145/130994.131004)) (A). He asked for
  experiments to rank the forms of connascence; none were found.
- *Beck*: "Two elements are coupled with respect to a particular change if changing
  one element necessitates changing the other element"
  ([Beck 2022, *Tidy First?* drafts](https://tidyfirst.substack.com/p/coupling)) (A).
- *Beck & Fowler*: "ideally, there is a one-to-one link between common changes and
  classes"
  ([*Refactoring*, 1st ed., ch. 3](https://ptgmedia.pearsoncmg.com/images/9780201485677/samplepages/9780201485677.pdf))
  (A).
- *Martin*: "Gather together the things that change for the same reasons. Separate
  those things that change for different reasons"
  ([Martin 2014](https://blog.cleancoder.com/uncle-bob/2014/05/08/SingleReponsibilityPrinciple.html))
  (A).
- *The empirical backing is in co-change data* (both abstracts only):
  - "The logical dependencies explained most of the variance in fault proneness,
    while workflow dependencies had more impact than syntactic dependencies"
    ([Cataldo et al. 2009](https://doi.org/10.1109/TSE.2009.42)) (M).
  - Files that change together "without being structurally close together"
    exposed "important undocumented assumptions shared between modules"
    ([Schwanke, Xiao & Cai 2013](https://doi.org/10.1109/ICSE.2013.6606638))
    (R/M).

**Every invariant needs exactly one owner. Four traditions say so
independently.**
- *Design by contract* assigns each condition to one party: "Either the condition
  is part of the precondition and must be guaranteed by the client, or it is not
  stated in the precondition and must be handled by the supplier"
  ([Meyer 1992](https://se.inf.ethz.ch/~meyer/publications/computer/contract.pdf))
  (A/R).
- *Refactoring theory* needs the same thing to preserve behaviour: "each component
  must be exclusive to one aggregate object". Opdyke names "class invariants and
  exclusive components" as the design constraints refactoring requires
  ([Opdyke 1992](https://www.laputan.org/pub/papers/opdyke-thesis.pdf)) (T).
- *Domain-driven design* makes the owner the consistency boundary: "An invariant
  is a business rule that must always be consistent … aggregate is synonymous
  with transactional consistency boundary"
  ([Vernon 2011, part I](https://www.dddcommunity.org/wp-content/uploads/files/pdf_articles/Vernon_2011_1.pdf));
  "Use the same aggregate boundaries to govern transactions and distribution"
  ([Evans 2015](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf))
  (A).
- *Helland's* scale-agnostic entity is "a collection of data with a unique key
  known to live within a single scope of serializability"
  ([Helland 2007](https://www.cidrdb.org/cidr2007/papers/cidr07p15.pdf)) (A).

**"Reasoning about it alone" has one precise definition.** "Modular reasoning
means being able to make decisions about a module while looking only at its
implementation, its interface and the interfaces of modules referenced in its
implementation or interface"
([Kiczales & Mezini 2005](https://www.cs.ubc.ca/~gregor/papers/kiczales-icse05-aopmr.pdf))
(A). The same paper warns that "Not all decisions are amendable [sic] to modular
reasoning". Jackson's concept design sets a stricter bar: "a concept can't fail
because of a bug in another concept"
([Jackson 2022](https://essenceofsoftware.com/tutorials/concept-basics/modularity/))
(A).

**Inference.** Every source defines separability by ownership or by change.
None defines it by size. Two tests follow for the method:
- *Ownership:* each decision and each invariant has exactly one owning unit, and
  that unit's interface exposes only assumptions that are unlikely to change.
- *Containment:* the changes that actually occur stay inside one unit.

Size is a signal to inspect, not a criterion (§1.5).

### 1.2 Dependency structure

**Parnas separated "uses" from "calls" and gave conditions for allowing it**
([Parnas 1979](https://www.cs.drexel.edu/~yc349/CS575/Week2/Extension%20and%20Contraction.pdf))
(R/A).
- Definition: "A uses B if correct execution of B may be necessary for A to
  complete the task described in its specification."
- Allow A to use B when four conditions hold:
  - "A is essentially simpler because it uses B";
  - "B is not substantially more complex because it is not allowed to use A";
  - "there is a useful subset containing B and not A";
  - "there is no conceivably useful subset containing A but not B."
- A loop-free uses relation means "each level offers a testable and usable
  subset".
- Parnas also separated two properties that are often conflated: "hierarchical
  structure and 'clean' decomposition are two desirable but independent
  properties of a system structure" (Parnas 1972).

**Martin's package principles made acyclicity and stability explicit, and he
qualified them himself**
([Martin 1997, "Stability"](http://web.archive.org/web/2015/http://www.objectmentor.com/resources/articles/stability.pdf))
(A/R).
- The rules: "THE DEPENDENCY STRUCTURE BETWEEN PACKAGES MUST BE A DIRECTED
  ACYCLIC GRAPH"; "A PACKAGE SHOULD ONLY DEPEND UPON PACKAGES THAT ARE MORE STABLE
  THAT IT IS" (sic).
- The caveats: "in my experience only about half the packages in a project can
  have such ideal characteristics"; "a metric is not a god".
- Lakos organised a whole book around *levelization*, meaning acyclic physical
  dependencies
  ([Lakos 1996](https://www.informit.com/store/large-scale-c-plus-plus-software-design-9780201633627);
  table of contents only).

**Structure has been measured on real code, and deliberate redesign changed it.**
- *Mozilla* ([MacCormack, Rusnak & Baldwin 2006](https://www.hbs.edu/ris/Publication%20Files/05-016.pdf)) (M):
  - Its first version had a propagation cost of 17.35%, against 5.16% for Linux.
  - After a purposeful redesign, "the propagation cost of the design has dropped
    from 17.35% to 2.78%. That is, changes to a source file have the potential to
    impact 80% fewer source files".
  - The authors call the results "exploratory", and no defect or effort outcome
    was measured.
- *Windows 7* ([Kim, Zimmermann & Nagappan 2014](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/kim-tse-2014.pdf)) (M):
  - The team assigned layer numbers to document and enforce a partial order.
  - The 5% of modules refactored most cut inter-module dependencies "by a factor
    of 0.85, while the rest increases it by a factor of 1.10".
  - But "the cause of defect reduction cannot be attributed to refactoring changes
    alone".
- *Architectural debt concentrates cost*: "The top 5 architectural debts, covering
  a small portion (8% to 25%) of each project's error-prone files, capture a
  significant portion (20% to 61%) of each project's maintenance effort"
  ([Xiao et al. 2016](https://doi.org/10.1145/2884781.2884822), abstract only)
  (M).

**Near-decomposability is the underlying theory, and both of its main
proponents set limits on it.**
- *Simon*: "in a nearly decomposable system, the short-run behavior of each of the
  component subsystems is approximately independent of the short-run behavior of
  the other components". But it is "a rather strong property" of "vanishingly few
  systems out of all those that are thinkable"
  ([Simon 1962](https://faculty.sites.iastate.edu/tesfatsi/archive/tesfatsi/ArchitectureOfComplexity.HSimon1962.pdf))
  (T/A).
- *Baldwin & Clark* ([2001](https://www.hbs.edu/ris/Publication%20Files/01-075_3a180fce-22c4-4d49-97ed-956e3bdbccc8.pdf)) (T/A):
  - They separate "visible" design rules from "hidden" modules.
  - They value modularity as option value, net of "the cost of creating the
    modular architecture".
  - Of their own earlier claims they conceded, "we did not back up these
    assertions".

### 1.3 State, effects, invariants, and when a boundary needs coordination

**Hidden state defeats local reasoning. The point has been made in every decade
since the 1970s.**
- "Modules that keep track of their own state are usually not predictable, even
  when error-free" (Stevens, Myers & Constantine 1974) (A).
- A stateless procedure that calls a stateful one "becomes contaminated and we can
  only understand it in the context of state"
  ([Moseley & Marks 2006](https://curtclifton.net/papers/MoseleyMarks06a.pdf)) (A).
- State "complects value and time"
  ([Hickey 2011](https://github.com/matthiasn/talk-transcripts/blob/master/Hickey_Rich/SimpleMadeEasy.md),
  community transcript) (A).
- Meyer's command–query separation: "asking a question should not change the
  answer" (A).
- Carmack, arguing for inlining, named the underlying enemy: "Most bugs are a
  result of the execution state not being exactly what you think it is"
  ([Carmack 2007/2014](http://number-none.com/blow/john_carmack_on_inlined_code.html))
  (R).

**For shared data, whether a boundary needs coordination has exact answers.**
This is the one area where the literature offers theorems rather than heuristics
(T).
- *Invariant confluence* ([Bailis et al. 2014](https://arxiv.org/abs/1402.2237)):
  - "invariant confluence analysis provides a necessary and sufficient condition
    for safe, coordination-free execution".
  - What decides it is the pair of operation and invariant. Three pairs need
    coordination: uniqueness when inserting a chosen value, auto-increment IDs,
    and foreign keys under deletion. Foreign keys under insertion, secondary
    indexes and materialised views do not.
  - "ten of twelve of TPC-C's invariants are I-confluent".
  - Deciding confluence is "undecidable in general"
    ([Whittaker & Hellerstein 2018](http://www.vldb.org/pvldb/vol12/p14-whittaker.pdf)).
- *The CALM theorem* ([Hellerstein & Alvaro 2020](https://arxiv.org/abs/1901.01930)):
  - "the programs that have consistent, coordination-free distributed
    implementations are exactly the programs that can be expressed in monotonic
    logic".
  - "CALM falls short of being a constructive result".
- *The scalable commutativity rule*
  ([Clements et al. 2013](https://pdos.csail.mit.edu/papers/commutativity:sosp13.pdf)):
  - "Whenever interface operations commute, they can be implemented in a way that
    scales."
  - This makes scalability a property of the interface. The authors note that
    "Scalability is often considered an implementation property, not an interface
    property".
  - Commutativity "suffices for conflict-free accesses, but it may not be
    necessary."
- *Hard limits*: some guarantees cannot be had without coordination at all. "It is
  impossible to prevent Lost Update in a highly available environment"
  ([Bailis et al. 2014, HAT](https://arxiv.org/abs/1302.0309)).

**In practice the analysis takes the form of a table of operations against
invariants.** Brewer: the designer "must build a table that looks at the cross
product of all operations and all invariants" and decide, entry by entry,
whether the operation could violate the invariant. He also explains what the
table costs. In a consistent system "the invariants tend to hold even when the
designer does not know what they are". Designers who give up consistency
"must be explicit about all the invariants, which is both challenging and prone
to error"
([Brewer 2012](https://www.infoq.com/articles/cap-twelve-years-later-how-the-rules-have-changed/))
(A).

**Applications that keep invariants in application code break them under
concurrency.**
- *Rails applications (67)* ([Bailis et al. 2015](http://www.bailis.org/papers/feral-sigmod2015.pdf)) (M/X):
  - "validations and associations are, respectively, 13.6 and 24.2 times more
    common than transactions".
  - Uniqueness validations are not confluent. Under 64 concurrent processes,
    Rails validations were "almost worthless in preventing integrity errors".
- *ACIDRain* found 22 attacks in 12 e-commerce applications. Seventeen arose
  because "the database accesses were not properly encapsulated in transactions"
  ([Warszawski & Bailis 2017](http://www.bailis.org/papers/acidrain-sigmod2017.pdf))
  (M).
- *Ad hoc transactions*: in 8 applications, 53 had correctness issues
  ([Tang et al. 2022](https://ipads.se.sjtu.edu.cn/_media/publications/concerto-sigmod22.pdf))
  (M).
- *Microservices*: "developers do not refrain from modeling implicit associations
  across microservices", leaving "orphaned records"
  ([Laigner et al. 2021](https://arxiv.org/abs/2103.00170)) (M).

**Inference.** For state, the question "where can I split?" becomes "which
operation–invariant pairs cross this boundary, and are they confluent?" That
question can be answered before any code is written. Its answer does not depend
on whether a human or an agent writes the code.

### 1.4 When splitting helps, when it moves complexity, and when regrouping helps

**Splitting helps when the parts vary independently.**
- "Another common error is to combine two simple functions into one component
  because the functions seem too simple to separate". And: "When we say that two
  functions are almost always used together, we should remember that 'almost' is
  a euphemism for 'not.'" (Parnas 1979) (R).
- "If the edits are truly independent, then the system could be simplified by
  putting each edit in a separate module" (Stevens, Myers & Constantine 1974)
  (A).
- Divergent Change is "when one class is commonly changed in different ways for
  different reasons", and the remedy is Extract Class. The catch: "you often
  discover this only after you've added a few databases or financial
  instruments" (Beck & Fowler 1999) (A).

**Splitting often moves complexity into callers or into the composition instead
of removing it.**
- "It turns out to be difficult to divide an existing program into separate
  pieces without increasing the complexity because of the amount of overlapped
  code and other interrelationships". And: "Eliminate duplicate functions but
  not duplicate code" (Stevens, Myers & Constantine) (A).
- "Too much calling causes fragmentation of the software text: too little results
  in overcomplex individual units" (Meyer 1992) (A).
- Guarding against a problem in the caller "merely shifts" the connascence
  rather than removing it (Page-Jones 1992) (A).
- Obeying the Law of Demeter "increases the number of methods … the abstraction
  may be less comprehensible", and "The greater the level of data hiding, the
  greater the penalties are in terms of the number of methods, speed of
  execution, number of arguments to methods and sometimes readability of the
  code"
  ([Lieberherr, Holland & Riel 1988](https://www2.ccs.neu.edu/research/demeter/papers/law-of-demeter/oopsla88-law-of-demeter.pdf))
  (T for transformability; R).
- At the scale of hundreds of modules, information hiding "could backfire". The
  A-7E team found that "maintainers would have to search through lots of module
  documents to find the ones that they had to change". Their fix was a module
  guide: "When we tried to work without the guide numerous problems slipped
  between the cracks and responsibilities ended up either in two modules or in
  none" (Parnas, Clements & Weiss 1985) (R).
- "don't associate simplicity with partitioning and stratification. They don't
  imply it. They are enabled by it" (Hickey 2011) (A).
- Data boundaries can fail in either direction: "Boundaries that are too
  fine-grained force excessive cross-group operations, but placing too much
  unrelated data in a single group serializes unrelated writes"
  ([Baker et al. 2011, Megastore](https://www.cidrdb.org/cidr2011/Papers/CIDR11_Paper32.pdf))
  (R).
- Layers that look separate often change together: "separate
  presentation-domain-data modules often do have to change together. The simple
  act of adding a data field will usually cause all three to update"
  ([Fowler 2015](https://martinfowler.com/articles/refactoring-dependencies.html))
  (A/R).
- APIs isolate teams, and the isolation hides things those teams need to know
  ([de Souza et al. 2004](http://www.ics.uci.edu/~redmiles/publications/C054-deSRC+04.pdf))
  (M; field study).
  - "as a side effect of the isolation provided by APIs, we noticed that teams
    lacked awareness about other teams' work".
  - "an API defines the syntactic aspects of an interface, however, it does not
    provide enough details about its implementation, and sometimes these details
    are necessary to the API consumer".

**Regrouping helps when parts are entangled or change together.**
- Shotgun Surgery is the inverse of Divergent Change, and its remedy is a merge:
  "Often you can use Inline Class (154) to bring a whole bunch of behavior
  together. You get a small dose of divergent change, but you can easily deal
  with that" (Beck & Fowler 1999) (A).
- Ousterhout (A):
  - "When you see information leakage, look for a way to bring all the
    information together in one place. Making classes a bit larger often creates
    opportunities for better information hiding"
    ([CS190 notes](https://web.stanford.edu/~ouster/cgi-bin/cs190-winter18/lecture.php?topic=modularDesign)).
  - "Entangled methods can usually be improved by combining them so that all the
    code is in one place"
    ([Ousterhout & Martin 2024–25](https://github.com/johnousterhout/aposd-vs-clean-code)).
- "the unit of change is not a single callable subprogram" (Parnas 1979) (A).
- A simulation of design search found that "designers are better off erring on
  the side of integration rather than greater modularity". It also found "a
  greater performance penalty for over- rather than undermodularity" when local
  search and recombination are both present
  ([Ethiraj & Levinthal 2004](https://faculty.wharton.upenn.edu/wp-content/uploads/2004/09/Modularity-and-Innovation.pdf))
  (T, simulation). With recombination alone, the authors report the reverse.

**The best-known advocates of small units and of deep units agree that
over-decomposition exists. They disagree on how to weigh it**
(Ousterhout & Martin 2024–25) (A).
- Their shared statement: "We agree that it is possible to over-decompose, and
  that *Clean Code 1st ed.* doesn't provide much guidance on how to recognize
  over-decomposition."
- Martin: "if I must err, I'd rather err on the side of decomposition … They can
  always be inlined."
- Martin, summing up: "We both value decomposition, and we both avoid
  entanglement; but we disagree on the relative weighting of those two values."
- Ousterhout's test for a split gone too far: "Two methods are entangled … if, in
  order to understand how one of them works internally, you also need to read the
  code of the other."

### 1.5 What the empirical record says about size

**No size threshold has survived scrutiny.**
- *NASA flight-dynamics software, 887 FORTRAN modules*
  ([Card, Church & Agresti 1986](https://ntrs.nasa.gov/api/citations/19870015475/downloads/19870015475.pdf))
  (M, one environment):
  - "No significant relationship was found between module size and fault rate".
  - "fully 46 percent of large modules fell into the lowest cost class", against
    22 percent of small modules.
  - "Arbitrary module size limitations can increase module cost."
  - Cohesion mattered where size did not: "Fifty percent of high-strength modules
    were fault free, whereas only 18 percent of low-strength modules were fault
    free".
- *Optimum-size claims.*
  - Hatton argued for a U-shaped curve, with an optimum around 200–400 lines
    explained by short-term memory
    ([Hatton 1996 preprint](https://www.leshatton.org/Documents/Ubend_IS697.pdf))
    (M on pooled data; A for the memory model).
  - Malaiya & Denton fitted a model in which interface faults per line fall as
    size grows, giving an optimum near 141–177 lines
    ([2000](https://www.cs.colostate.edu/~malaiya/p/denton_2000.pdf)) (M/A).
- *Against an optimum.*
  - El Emam et al. showed that "the claims of an optimal component/class size …
    and of smaller components/classes having a greater defect content … are due
    to a mathematical artifact". They found "unambiguous evidence that there is
    no threshold effect of class size"
    ([El Emam et al. 2002](https://ieeexplore.ieee.org/document/1000452); the
    artefact's mechanism is in the
    [tech report](https://nrc-publications.canada.ca/eng/view/ft/?id=e709a57a-b4b9-4e73-83e2-4adb489a9836))
    (M).
  - Fenton & Neil found the optimum conjecture "lacks support"
    ([1999](https://doi.org/10.1109/32.815326)).
  - Fenton & Ohlsson found "no evidence to support previous claims relating module
    size to fault density" ([2000](https://doi.org/10.1109/32.879815)).
  - A replication could neither confirm nor disprove the size relation
    ([Andersson & Runeson 2007](https://doi.org/10.1109/TSE.2007.1005)).
  - These three are abstracts only.
- *Relative defect-proneness.* Across ten open-source products, "defect proneness
  increases at a slower rate compared to size. Therefore, smaller modules are
  proportionally more defect prone"
  ([Koru et al. 2008](https://doi.org/10.1007/s10664-008-9080-x), with 2009 and
  2010 follow-ups; abstracts only) (M). The authors draw only a quality-assurance
  triage recommendation. Every study in this group is cross-sectional: none split
  a module and observed the result.
- *Interface faults* made up 66% of faults in a 350,000-line C system
  ([Perry & Evangelist c.1985](https://users.ece.utexas.edu/~perry/work/papers/isnd.pdf))
  (M). Any penalty for small units would plausibly act through this mechanism.
- *Size confounds most other metrics.*
  - "a strong size confounding effect"
    ([El Emam et al. 2001](https://doi.org/10.1109/32.935855)).
  - "code size is the only 'unique' valid metric"
    ([Gil & Lalouche 2017](https://doi.org/10.1007/s10664-017-9513-5)).
  - Contested: "code metrics are indeed good maintenance predictors, even when
    their correlation with size is neutralized"
    ([Chowdhury, Holmes, Zaidman & Kazman 2022](https://www.cs.ubc.ca/~rtholmes/papers/emse_2022_chowdhury_preprint.pdf)).
  - All M; the first two are abstracts only.
- *Method length* ([Chowdhury, Uddin & Holmes 2022](https://arxiv.org/abs/2205.01842)) (M):
  - "developers should strive to keep their Java methods under 24 lines", and
    "decomposing larger methods to smaller methods also decreases overall
    maintenance efforts".
  - The decomposition result is simulated: "any group of small methods that can
    easily be merged to a larger method are the result of a large method
    decomposition".
  - The 24-line figure is a cutoff that covers a share of the distribution, not a
    risk threshold.
- *Code smells.*
  - "None of the 12 investigated smells was significantly associated with
    increased effort after we adjusted for file size and the number of changes"
    ([Sjøberg et al. 2013](https://doi.org/10.1109/TSE.2012.89), abstract only)
    (X/M, six developers).
  - Smells of over-decomposition are rare: Middle Man appears in 30% of 395
    releases and Message Chain in 13%. And "there seems to be no direct
    cause-effect relationships between the presence of code smells and the class
    fault-proneness" ([Palomba et al. 2018](https://doi.org/10.1007/s10664-017-9535-z))
    (M).
  - Even so, Message Chain "has a significant impact on change-proneness in all
    systems" studied by
    [Khomh et al. 2012](https://assets.ptidej.net/Publications/Documents/EMSE11b.doc.pdf)
    (M).

**Comprehension experiments agree on one point: scattering costs, structure as
such does not.**
- *Delocalised plans* are "programming plans realized by lines scattered in
  different parts of the program". Six professional programmers working on such
  code formed "a purely local understanding [that] can lead to an inaccurate
  understanding of the program as a whole"
  ([Letovsky & Soloway 1986](https://www.cs.kent.edu/~jmaletic/cs63902/Papers/ProgramComprehension/letovsky-1986-software.pdf))
  (M).
- *Hard-to-find defects in object-oriented code* are "'delocalised' - the
  information needed to recognise the defect is distributed throughout the
  software". The causes include "inheritance, dynamic binding, polymorphism, small
  methods and class libraries"
  ([Dunsmore, Roper & Wood 2000](https://strathprints.strath.ac.uk/1860/);
  [2001 follow-up](http://www.cas.mcmaster.ca/wise/wise01/DunsmoreRoperWood.pdf))
  (X/M, students).
- *Inheritance depth.* The early experiments conflict: three levels were faster
  than none (Daly et al. 1996), while flat was better in Cartwright 1998 and
  Harrison et al. 2000.
  [Prechelt et al. 2003](http://page.mi.fu-berlin.de/prechelt/Biblio/inherit_jss2003.pdf)
  resolved the conflict (X, 115 students):
  - "there is no such thing as usefulness or harmfulness of a certain inheritance
    depth as such".
  - Their model, which explains 84% of the variance, "suggests a work time of 6.9
    minutes per method that is investigated plus a constant effort of 28
    minutes".
- *Functional decomposition.* Its "influence … on code understanding is
  inconclusive … the performance was determined by the operation, not the
  decomposition"
  ([Tempero et al. 2024](https://juholeinonen.com/assets/pdf/tempero2024comprehensibility.pdf))
  (X, 60 students). Two older experiments (abstracts only) point the same way:
  - "moderate modularization" beat both no modularization and
    "super-modularization"
    ([Dunsmore 1985](https://link.springer.com/chapter/10.1007/978-1-4613-2521-5_16));
  - both the most and the least readable versions of a program had no
    procedures, and comments made the difference
    ([Tenny 1988](https://doi.org/10.1109/32.6171)).
- *Navigation has a measured cost.* Developers spent "35 percent of their time
  performing the mechanics of navigation within and between source files"
  ([Ko et al. 2006](https://doi.org/10.1109/TSE.2006.116), abstract only) (X/M).
- *Who maintains the code matters* ([Arisholm & Sjøberg 2004](https://doi.org/10.1109/TSE.2004.43),
  abstract only) (X, 99 professionals and 59 students).
  - Senior consultants were faster with a delegated control style.
  - But "more novice developers … have serious problems understanding a delegated
    control style, and perform far better with a centralized control style".

**Inference.** The size record reduces to three findings.
1. No size limit is supported. In the one study that looked, arbitrary limits
   raised cost.
2. Small units hurt through interface faults and scattering. Cohesion is the
   property that helped.
3. The cost of a design to its maintainer grows with the number of units a task
   forces them to inspect, as in Prechelt's 6.9 minutes per method.

The third finding is the human-side counterpart of the agent change-spread results
in §5.2. Their shared measure, *units touched or inspected per change*, is a
candidate for the trials (§9).

### 1.6 No decomposition separates everything

- **One dimension dominates.** Formalisms "typically support only a single,
  'dominant' dimension of separation at a time. We call this 'tyranny of the
  dominant decomposition'". Moreover, "different dimensions of concern are seldom
  orthogonal: they overlap"
  ([Tarr et al. 1999](https://doi.org/10.1145/302405.302457)) (A).
- **Each decomposition wins for some kinds of change and loses for others.**
  Garlan & Shaw rated four KWIC decompositions against five kinds of change.
  Parnas's abstract-data-type design wins on changes of data representation. It
  loses on changes of algorithm and of function, because "the interactions
  between components in that solution are wired into the modules themselves"
  ([Garlan & Shaw 1994](https://www.cs.cmu.edu/afs/cs/project/able/ftp/intro_softarch/intro_softarch.pdf))
  (A).
- **The expression problem.** "In a functional language, the rows are fixed … but
  it is easy to add new columns … In an object-oriented language, the columns are
  fixed … but it is easy to add new rows"
  ([Wadler 1998](https://homepages.inf.ed.ac.uk/wadler/papers/expression/expression.txt)).
  Cook: "objects are extensible while ADTs are easier to verify"
  ([Cook 2009](https://www.cs.utexas.edu/~wcook/Drafts/2009/essay.pdf)) (A/T).
- **Hiding has limits.**
  - Kiczales: the black-box model "suggests that abstractions hide their
    implementation, whereas the evidence is that this is not generally
    possible". Clients respond by reimplementing or by "coding 'between the
    lines'"
    ([Kiczales 1992](https://embeddedartistry.com/wp-content/uploads/2022/01/Towards-a-New-Model-of-Abstraction-in-Software-Engineering.pdf))
    (A/R).
  - Hyrum's Law: "With a sufficient number of users of an API, it does not matter
    what you promise in the contract: all observable behaviors of your system will
    be depended on by somebody" ([Wright](https://www.hyrumslaw.com/)) (R).
  - Lampson: "Don't hide power … The purpose of abstractions is to conceal
    undesirable properties; desirable ones should not be hidden"
    ([Lampson 1983](https://bwlampson.site/33-Hints/Acrobat.pdf)) (R/A).
- **Sometimes the domain itself overlaps.**
  - Alexander: "It is the semilattice we must look for, not the tree"
    ([Alexander 1965](https://www.patternlanguage.com/archive/cityisnotatree.html))
    (A).
  - Zave: "Feature interactions are inevitable in any nontrivial feature-oriented
    description" ([Zave 2009](https://www.pamelazave.com/moddfc.pdf)) (R).
- **Unforeseen change remains unsolved.** "there is no magic technique for
  handling unanticipated changes" (Parnas 1979).

**Inference.** A decomposition is a bet on which changes will occur. The method
should choose the axis to isolate from evidence about change: the history, and
the brief's list of expected changes (§3.1). It should also record what the chosen
decomposition cannot isolate, meaning the crosscutting concerns and feature
interactions it leaves to the composition.

### Agent lens

- **The ownership and coordination criteria do not depend on who writes the
  code.** Invariant confluence, CALM and commutativity (§1.3) are properties of
  operations and specifications, so they carry over unchanged. That makes them
  the firmest anchors for a method used by agents. *Status: T. The carry-over is
  a logical consequence, not an empirical result.*
- **Keeping each change inside one unit matters at least as much for agents.**
  Agent success falls sharply as a change spreads across files and
  interdependent functions (§5.2). Human cost has the same shape: Prechelt's
  per-method investigation time. Whether agents pay *more* per unit touched has
  not been tested. *Status: each is documented separately; the comparison is a
  hypothesis.*
- **The comprehension case against over-decomposition rests on how humans
  read.** Delocalisation, navigation time and vocabulary load were all measured
  on people reading code. Agents navigate by tool call and pay in context
  length, and their performance degrades as context grows (§5.3). Delocalisation
  therefore plausibly costs agents too. *Status: hypothesis, with adjacent
  evidence.*
- **Skill reversed the best design for humans, and model strength may do the
  same for agents.** In Arisholm & Sjøberg the best decomposition depended on who
  maintained it. Several agent benchmarks find that explicit structure helps
  weaker models but not the strongest (§5.4–§5.5). A method tuned to one model
  generation may need re-tuning for the next. *Status: documented for each
  population separately.*
- **Martin says the single-responsibility principle "is about people"**, meaning
  the people whose requests cause change. In agent-built systems those sources
  of change are still human stakeholders, so this premise survives. *Status:
  inference.*

## 2. Design transformations

*Consumers: the strategy catalogue and the method design. This section describes
the moves and the evidence for them; the row-by-row raw material is in §7.*

### 2.1 Five kinds of move

**Parnas's two KWIC decompositions are two ways of cutting up the same design.**
"Note first that the two decompositions may share all data representations and
access methods. Our discussion is about two different ways of cutting up what may
be the same object" (Parnas 1972). Choosing between cuts is the classical
modularity decision. The charter asks for more: design changes that make a
better cut *possible*.

**Sullivan et al. give the mechanism for such a change.** "Merely clustering a
monolithic design into proto-modules does not produce a modular design. … To
obtain a modular design, dependencies across proto-modules must be broken.
Breaking them requires the use of the modular operator called splitting. The
first step in splitting is to identify the cause of the dependence and to reify
the issue as a separate design parameter." The second step is "to fix the value
of the new parameter" so that the original parameters can then vary
independently (Sullivan et al. 2001) (T, a model).

**The moves found in this survey fall into five kinds.** Only the first leaves
the design as it was.

| Kind | What it changes | Examples | Creates independence by itself? |
|---|---|---|---|
| **Redraw** | Where code sits, within a fixed design | Extract or Move Function, Extract Class | Only if the design already separates the concerns |
| **Enabling** | Removes whatever blocks a boundary: shared temporaries or fields, implicit parameters, shared ownership, cycles, interleaved I/O | Replace Temp with Query; pass a field as an explicit parameter; make a component exclusive to one owner; invert a dependency | Yes, by removing the cause of the dependency |
| **Re-conception** | Representation, algorithm, coordination or interface meaning, so the problem itself decomposes | Split Phase; parse, don't validate; commuting operations; sans-I/O; JSP's intermediate stream | Yes; this is Sullivan's "reify the issue" |
| **Requirement** | The requirement itself, or how it is interpreted, changed explicitly | *expected*-quantity-in-bin; `O_ANYFD`; the Dynamo cart semantics | Yes, at the cost of an explicit behaviour change (§3.2) |
| **Inverse** | Merges units | Inline Class; merge services; collapse layers | Restores locality where a boundary was shallow or entangled |

**Two other catalogues make the inverse a first-class move.**
- *Jackson's concept design* pairs every move with its dual. "The split/merge pair
  … trade off simplicity and directness of usage on the one hand with flexibility
  on the other", unify/specialize trade "generality and specificity", and
  tighten/loosen trade "automation and control". Each "move in one direction
  benefits some property P at the cost of some other property P′, with its dual in
  the other direction benefitting P′ at the cost of P"
  ([Jackson 2022, *Concept Design Moves*](https://people.csail.mit.edu/dnj/publications/nfm-design-moves-22.pdf))
  (A).
- *Baldwin & Clark* list six modular operators: splitting, substituting,
  augmenting, excluding, inverting and porting. Of that list they say, "It is by
  no means an exhaustive list of operators," and they name "combining two or more
  modules" as a further candidate (Baldwin & Clark 2001) (A).

**The sources agree that enabling moves come before the redraw they enable.**
- "If you have a method with lots of parameters and temporary variables, these
  elements get in the way of extracting methods. If you try to use Extract
  Method, you end up passing so many of the parameters and temporary variables as
  parameters to the extracted method that the result is scarcely more readable".
  The cures come first: Replace Temp with Query, Introduce Parameter Object,
  Preserve Whole Object, Replace Method with Method Object (Beck & Fowler 1999)
  (A).
- Shared fields block class splits: "the instance variable is being treated as a
  global variable when it should be passed as a parameter between methods.
  Changing the methods to explicitly pass the parameter will make it easier to
  split the class later"
  ([Johnson & Foote 1988](http://www.laputan.org/drc/drc.html)) (A/R).
- In one worked refactoring of a 41-method class, two enabling changes preceded
  the extraction. Shared fields were injected through the constructor, and a
  side-effecting call was lifted out and passed in as data. The article stops
  part-way through the refactoring
  ([Sudbery 2020](https://martinfowler.com/articles/class-too-large.html)) (R).
- Moving data across a boundary preserves behaviour only if "each component must
  be exclusive to one aggregate object" (Opdyke 1992) (T).
- In Beck's example, separating a shared resource-cleanup obligation took an
  interface change, not an extraction: the steps are passed as a block to one
  `openWhile` function, so that "Our guarantee that opened files are closed
  happens in one place"
  ([Beck 2025, "One Pile"](https://newsletter.kentbeck.com/p/one-pile)) (A/R).

**Inference.** The catalogue should record each move's kind. The method should
ask what *causes* an entanglement before it redraws anything. Where the cause is
shared state, an implicit parameter, a cycle or an over-specified interface, an
enabling or re-conception move comes first. A redraw alone would reproduce the
dependency across the new boundary; Sullivan's "proto-modules" are that case.

### 2.2 The moves, grouped by what they change

**Responsibility and knowledge.**
- *Hide a decision that is likely to change* (Parnas 1972).
- *Split a responsibility*, using the criterion "that the children of the
  responsibility can be modified independently"
  ([Bachmann, Bass & Nord 2007](https://www.sei.cmu.edu/documents/778/2007_005_001_14858.pdf))
  (A). The report says its tactics were "derived from expert practice". It also
  leaves out the cost of applying a tactic.
- *Move a decision into its scope of control*, rather than returning flags for
  callers to act on (Stevens, Myers & Constantine 1974) (A).
- *Build the more powerful mechanism on the simpler one* (Parnas 1979) (R).
  Parnas's examples are synchronisation fused with message passing, and type
  checking fused into the call mechanism.
- *Separate policy from mechanism.* "The mechanism is what the system can do…
  and the policy is what the system should do"
  ([Lampson 2020](https://arxiv.org/abs/2011.02455)) (R/A).
- *Place a function at the end points.* A function "can completely and correctly
  be implemented only with the knowledge and help of the application standing at
  the end points" ([Saltzer, Reed & Clark 1984](https://web.mit.edu/Saltzer/www/publications/endtoend/endtoend.pdf))
  (A).

**Representation.** These moves remove whole classes of states, so invariants no
longer need guarding at every use.
- *Parse, don't validate.* "Push the burden of proof upward as far as possible,
  but no further". If denormalisation is unavoidable, "use encapsulation to ensure
  a small, trusted module holds sole responsibility for keeping the
  representations in sync"
  ([King 2019](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/))
  (A).
- *Make illegal states unrepresentable.* One example replaces a record of a
  connection state plus five optional fields with a variant whose cases carry
  their own fields
  ([Minsky 2011](https://blog.janestreet.com/effective-ml-revisited/)) (A/R).
- *Separate essential state from accidental state*
  ([Moseley & Marks 2006](https://curtclifton.net/papers/MoseleyMarks06a.pdf)).
  The authors themselves call their full architecture "a purely hypothetical
  approach … that has not in any way been proven in practice" (A).
- *Introduce an intermediate representation (Split Phase).* One computation
  becomes two phases linked by a data structure. That "allows us to think
  separately about the different needs in each phase … and each phase can be
  tested independently" (Fowler 2015) (A/R).

**Algorithms and operations.** These moves make operations commute or grow
monotonically, so that no coordination is needed.
- *Replace overwrites with commuting deltas.* "WRITES to a database are not
  commutative! … operation-centric work can be made commutative (with the right
  operations and the right semantics)"
  ([Helland & Campbell 2009](https://arxiv.org/abs/0909.1788)) (A).
- *Split an operation into a side-effect-free generator and a shadow operation.*
  RedBlue consistency computes accrued interest first and then applies it "as a
  deposit". Only 2 of 29 TPC-W shadow operations "must be red", meaning
  coordinated, and the change gave a "3.7x speedup". Labelling all three
  applications took "about one week"
  ([Li et al. 2012](https://www.usenix.org/system/files/conference/osdi12/osdi12-final-162.pdf))
  (X).
- *Reformulate so state only grows.* The "disorderly" shopping cart coordinates
  "once per session (at checkout), rather than once per shopping action"
  ([Alvaro et al. 2011](https://www.cidrdb.org/cidr2011/Papers/CIDR11_Paper35.pdf))
  (A, a worked case).
- *Use associative, commutative combiners.* MapReduce combiners require a Reduce
  that is "commutative and associative"
  ([Dean & Ghemawat 2004](https://www.usenix.org/legacy/events/osdi04/tech/full_papers/dean/dean.pdf))
  (R).
- *Decompose a compound operation.* `posix_spawn` replaces fork-then-exec, and
  `stat` returns only the fields the caller asks for (Clements et al. 2013)
  (T+M).
- *Replace dispatch through polymorphism with a switch or table*, where the
  variants share a formula. This was measured at 1.5× to 10× faster on one
  benchmark ([Muratori 2023](https://www.computerenhance.com/p/clean-code-horrible-performance))
  (X, a single micro-benchmark).

**State ownership and invariants.**
- *Put each invariant's data inside one consistency unit.* The unit goes by many
  names: aggregate, entity, entity group, colo, schema domain. Where
  transactional guarantees are crucial, GitHub "extract[s] data into new tables
  that belong to the same schema domain"
  ([Maurer 2021](https://github.blog/engineering/infrastructure/partitioning-githubs-relational-databases-scale/))
  (R).
- *Shrink an aggregate to its true invariants.* Vernon's test is to "ask whether
  it's the job of the user executing the use case to make the data consistent"
  ([Vernon 2011, part II](https://www.dddcommunity.org/wp-content/uploads/files/pdf_articles/Vernon_2011_2.pdf))
  (A).
- *Give each datum a single writer*: "that item of data should be owned by a
  single execution context for all mutations"
  ([Thompson 2011](https://mechanical-sympathy.blogspot.com/2011/09/single-writer-principle.html))
  (A).
- *Replace dual writes with one authoritative log.* Dual writes give "permanent
  inconsistency"
  ([Kleppmann 2015](https://www.confluent.io/blog/using-logs-to-build-a-solid-data-infrastructure-or-why-dual-writes-are-a-bad-idea/))
  (A).
- *Use a convergent replicated data type*
  ([Shapiro et al. 2011](https://gsd.di.uminho.pt/members/cbm/members/cbm/ps/sss2011.pdf))
  (T).
- *Split a numeric invariant into locally owned shares*, as with escrow or ATM
  withdrawal limits (Brewer 2012) (A). A related technique uses reservations
  ([Balegas et al. 2015](http://www.gsd.inesc-id.pt/~rodrigo/indigo_eurosys15.pdf))
  (X).
- *Classify operation–invariant pairs and coordinate only the conflicting ones*
  (Brewer; Bailis et al.; RedBlue).
- *The counter-move: keep the coordination.* "We believe it is better to have
  application programmers deal with performance problems due to overuse of
  transactions as bottlenecks arise, rather than always coding around the lack of
  transactions" ([Corbett et al. 2012, Spanner](https://www.usenix.org/system/files/conference/osdi12/osdi12-final-16.pdf))
  (R). F1's builders give the reason: "we find developers spend a significant
  fraction of their time building extremely complex and error-prone mechanisms to
  cope with eventual consistency and handle data that may be out of date"
  ([Shute et al. 2013](https://www.vldb.org/pvldb/vol6/p1068-shute.pdf)) (R).

**Interfaces.**
- *Weaken an over-specified interface.* Parnas's first KWIC design fixed the order
  of the circular shifts. "By prescribing the order for the shifts we have given
  more information than necessary and so unnecessarily restricted the class of
  systems that we can build without changing the definitions … Our failure to do
  this … must clearly be classified as a design error" (Parnas 1972). The modern
  form is "Embrace specification non-determinism" (Clements et al. 2013).
- *Define errors out of existence.* "Push complexity down into modules: Let a few
  module developers suffer, rather than thousands of users"
  ([Ousterhout 2015 notes](https://web.stanford.edu/~ouster/cgi-bin/cs190-spring15/lecture.php?topic=errorHandling))
  (A).
- *Renegotiate a demanding contract.* When every client performs the same
  "Special Treatment" before a call, Meyer calls it "the sign of a poor class
  interface design, using an overly demanding contract" (Meyer 1992) (A).
- *Separate queries from modifiers*, and remove flag arguments (Fowler) (A).
- *Open the implementation.* Give clients a second interface that controls the
  implementation strategy
  ([Kiczales et al. 1997](https://doi.org/10.1145/253228.253431)) (A).
- *Make distribution part of the interface.* "Many aspects of robustness can be
  reflected only at the protocol/interface level"
  ([Waldo et al. 1994](https://sites.cc.gatech.edu/classes/AY2010/cs4210_fall/papers/smli_tr-94-29.pdf))
  (A). In practice this means idempotency keys and explicit unknown outcomes
  ([Featonby, AWS](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/);
  [Leach 2017, Stripe](https://stripe.com/blog/idempotency)) (R).

**Dependencies.**
- *Invert a dependency.* "HIGH LEVEL MODULES SHOULD NOT DEPEND UPON LOW LEVEL
  MODULES. BOTH SHOULD DEPEND UPON ABSTRACTIONS"
  ([Martin 1996](https://www.cs.utexas.edu/~downing/papers/DIP-1996.pdf)) (A).
- *Break cycles.* "Cycles can be broken in two ways. The first involves creating
  a new package, and the second makes use of the DIP and ISP"
  ([Martin 2000](https://staff.cs.utu.fi/~jounsmed/doos_06/material/DesignPrinciplesAndPatterns.pdf))
  (A).
- *Sandwich.* Split one program in two "in a way that allows the programs to 'use'
  each other and still satisfy the above conditions" (Parnas 1979) (R/A).
- *Levelize.* Lakos names the techniques escalation, demotion, opaque pointers,
  dumb data, redundancy, callbacks, manager class, factoring and escalating
  encapsulation (table of contents only; descriptions from secondary notes). The
  Windows 7 team numbered its layers (Kim et al. 2014) (M).
- *Parameterise over a referenced type.* A concept then relies only on an item's
  identity (Jackson 2022) (A).

**Coordination.**
- *Separate pure logic from effects.* Several sources propose the same move:
  functional core with imperative shell, ports and adapters
  ([Cockburn 2005](https://alistair.cockburn.us/hexagonal-architecture/)), Humble
  Object, and sans-I/O. The sans-I/O case against the old design: "aiohttp was
  not able to use httplib's parser, because httplib bakes its socket calls into
  that parser". The benefit claimed for the new design: tests "should be able to
  attain 100% code and branch coverage using only the public APIs"
  ([sans-I/O](https://sans-io.readthedocs.io/how-to-sans-io.html)) (R/A).
- *Split one program into communicating programs.* When input and output
  structures clash, "it is impossible to design a correct program structure: this
  difficulty is called a structure clash". The remedy is "to decompose the
  original program into two or more programs communicating by intermediate data
  structures". The clash between records and blocks made the original IBM OS/360
  access method "the hardest to design and … the last to be delivered"
  ([Jackson 2001](https://web.archive.org/web/2016id_/http://mcs.open.ac.uk/mj665/JSPPers1.pdf))
  (R/A).
- *Insert an intermediary.* "An intermediary breaks a dependency" (Bachmann, Bass
  & Nord 2007). Its cost is that a static structure becomes dynamic behaviour:
  "you have to reason about its imperative, dynamic behavior"
  ([Nystrom 2014](https://gameprogrammingpatterns.com/observer.html)) (A/R).
- *Move coordination to one late point*: a checkout, a commit-time ID, sealed
  partitions (Alvaro et al.; Bailis et al.). Or turn a transaction into a saga,
  where compensation "does not necessarily return the database to the state that
  existed"
  ([Garcia-Molina & Salem 1987](https://www.cs.cornell.edu/andru/cs711/2002fa/reading/sagas.pdf))
  (A).
- *Compose independently specified parts by explicit precedence*, as in problem
  frames and Distributed Feature Composition (Jackson 2000; Zave 2009) (A/R).

### 2.3 Regrouping moves

The sources name specific triggers for merging units:
- **A single call site.** "If a function is only called from a single place,
  consider inlining it" (Carmack 2007).
- **One change touches many units (shotgun surgery).** Use Inline Class
  (Beck & Fowler).
- **Delegation.** "half the methods are delegating to this other class. After a
  while it is time to use Remove Middle Man" (Beck & Fowler).
- **Speculative generality.** "If all this machinery were being used, it would be
  worth it. But if it isn't, it isn't" (Beck & Fowler).
- **The wrong abstraction.** "When the abstraction is wrong, the fastest way
  forward is back"
  ([Metz 2016](https://sandimetz.com/blog/2016/1/20/the-wrong-abstraction)).
- **Entanglement.** Combine methods that cannot be read alone (Ousterhout).
  Inline as an interim step until the right seam appears, since "Better to wait
  for that inspiration than jam an abstraction in there" (Beck 2025).

Regrouping at the scale of services and systems has documented cases, collected
in §4.5:
- the merged Segment service;
- Prime Video's single process;
- Istio's `istiod`;
- Uber's domains, which grouped services behind gateways without merging their
  deployments;
- the NT 4.0 and XNU kernels;
- QUIC's collapsed layers;
- L4 keeping scheduling in the kernel.

Istio's own test for when a split pays: "Microservices are a great pattern when
they map services to disparate teams that deliver them, or when the value of
independent rollout and the value of independent scale are greater than the cost
of orchestration" ([Box 2020](https://istio.io/latest/blog/2020/istiod/)) (R).

### 2.4 When the first decomposition failed

The charter asks for cases where a first decomposition failed and a different
design change was needed. The table collects every such case found. In most of
them, the fix was a change of design, not a finer split.

| Case | First decomposition | What went wrong | The change that worked | Source (evidence) |
|---|---|---|---|---|
| KWIC circular shifter | The interface fixed the order of the shifts | "unnecessarily restricted the class of systems that we can build … a design error" | Specify only that every shift exists, plus a map back to the original line; the alphabetizer can then be empty | Parnas 1972 (A) |
| Parnas's operating-system levels | "a 'level' would be a 'module'" | Cycles in the uses relation | Sandwiching: slice one program in two so each can use the other without a loop | Parnas 1979 (R) |
| A-7E module structure | Modules described by roles or interfaces, with no guide | Responsibilities "in two modules or in none" | A module guide organised by secrets | Parnas, Clements & Weiss 1985 (R) |
| Scrum aggregate | One large Product aggregate | "regularly experience transactional failures", from "false invariants" | Four aggregates that refer to each other by identity, eventually consistent across aggregates | Vernon 2011 (A; the example is fictitious) |
| Tony Hawk game objects | A deep inheritance hierarchy | "an overburdening of the leaf objects with unneeded functionality" | Components. The first component design routed every reference through a manager, which used "over 5% of our CPU time", so components now hold direct pointers. A new update-ordering hazard appeared. | Mick West 2007 (R) |
| HTTP/1.1 parsing | Parser with socket calls built in | aiohttp "was not able to use httplib's parser" | A protocol state machine with no I/O (h11) | sans-I/O docs (R/A) |
| IBM OS/360 file handling | One program over both records and blocks | A structure clash; that access method was the last to be delivered | Two programs joined by an intermediate stream, plus program inversion | Jackson 2001 (R/A) |
| Segment destinations | One service and one queue per destination | "operational overhead increased linearly"; shared libraries drifted apart | 140+ services merged into one, with a new queueing system | Noonan 2018 (R) |
| Prime Video monitoring | Step Functions and Lambda, with stages passing data through S3 | "a hard scaling limit at around 5% of the expected load" | The same components in one process, passing data in memory | Kolny 2023 (R; archived copy) |
| Istio control plane | Separately deployable services | They were always released together and run by one team | One binary | Box 2020 (R) |
| Shopify components | Packwerk privacy enforcement | "developers were focusing on the design of their APIs over the dependencies" | Privacy checks removed, dependency checks kept | McGibbon & Salzberg 2024 (R) |
| Resource-cleanup helpers | Helper functions sharing an implicit cleanup duty | "a nasty bit of implicit coupling" | Inline into one pile, then pass the steps as a block to one function | Beck 2025 (A/R) |
| L4 scheduling | Scheduling policy in user space | "All past attempts … have failed, generally due to intolerable overheads" | Scheduling kept in the kernel | Heiser & Elphinstone 2016 (R, 20 years) |
| Warehouse inventory | A requirement on the actual quantity in each bin | "refinement is not possible" | Requirement restated as the expected quantity, plus new requirements for shipping failure and stock inventories | Zave & Jackson 1997 (A) |
| POSIX file descriptors | "lowest available FD" | Allocating file descriptors cannot scale | An opt-in `O_ANYFD` flag | Clements et al. 2013 (T+M) |

**Inference.** Three patterns recur in these cases:
- *Over-specified interfaces.* The KWIC and POSIX cases are fixed by weakening a
  specification, not by splitting further.
- *Mis-identified invariants or units.* The Scrum aggregate, Parnas's levels and
  the warehouse inventory are fixed by re-identifying what must stay consistent
  or be observable.
- *Boundaries whose cost scales with their count.* The component manager, Segment,
  Prime Video and L4 scheduling are fixed by merging, or by going direct.

A method that only redraws boundaries could fix none of these.

### Agent lens

- **Moves whose main cost was human labour get cheaper; moves that span files do
  not.** Agents make local, checkable moves cheap to attempt: extract, inline, and
  representation changes a type system can check. Two results cut against
  broader moves (both abstract only):
  - Multi-file refactoring is where agents fail. They solve "only 22% of tasks
    with base instructions" against "87%" for a time-limited human developer
    ([Gautam et al. 2025, RefactorBench](https://arxiv.org/abs/2503.07832)).
  - LLM-suggested refactorings were unsafe in "13 out of the 176 solutions
    suggested by ChatGPT and 9 out of the 137 solutions suggested by Gemini"
    ([Liu et al. 2024](https://arxiv.org/abs/2411.04444)).

  *Hypothesis:* for agents, apply cross-file moves as staged, individually
  verified steps, or through refactoring engines.
- **Enabling moves reduce how far later changes spread.** Spread is the dominant
  failure factor measured for agents (§5.2), so enabling moves may be worth
  relatively more to agents than to humans. *Hypothesis.*
- **Re-conception needs insight that inspecting the program does not supply.**
  Opdyke: "Some refactoring operations require design insights that are hard to
  obtain by inspecting the program to be refactored." Whether agents can supply
  those insights has not been tested. The only report is a single concept-design
  case study (Meng & Jackson 2025, R). *Silence.*
- **Which moves exist depends on the language, and agents know the popular
  languages best.** "16 of 23 patterns have qualitatively simpler implementation
  in Lisp or Dylan than in C++"
  ([Norvig 1996](https://norvig.com/design-patterns/design-patterns.pdf)) (A).
  One agent team reports that "Technologies often described as 'boring' tend to
  be easier for agents to model due to composability, api stability, and
  representation in the training set"
  ([OpenAI, "Harness engineering"](https://openai.com/index/harness-engineering/))
  (R). *Hypothesis:* prefer moves expressed in idioms common in training data, and
  explain unusual ones at the interface.

## 3. Design freedom and requirement change

*Consumer: the method design, especially its path for designing from a brief.*

### 3.1 Making the degrees of freedom explicit

**Program families order decisions by how widely they are shared.** "the aim
of the new design methods is to allow the decisions, which can be shared by a
whole family, to be made before those decisions, which differentiate family
members". Next, "the design decisions which cannot be common properties of the
family are identified and a module (a group of programs) is designed to hide
each design decision"
([Parnas 1976](https://cse.msu.edu/~cse870/Materials/Parnas/program-families-TSE-March-1976.pdf))
(A/R). The subsets a system must support are themselves requirements: "the
identification of the possible subsets is part of identifying the requirements"
(Parnas 1979).

**The A-7E requirements document listed fixed assumptions separately from
expected changes. Review moved almost every "fixed" assumption into the list of
changes.** "We also made a long list of fundamental assumptions that we thought
would always be true about the system, no matter what. In a meeting with several
maintenance system engineers and programmers, all but four of the fundamental
assumptions were rejected; each rejected assumption was moved to the list of
possible changes!"
([Heninger 1980](http://users.csc.calpoly.edu/~csturner/courses/508w06/TEMP/heninger.pdf))
(R).

**Commonality and variability analysis turns a degree of freedom into a
parameter with a range and a binding time.**
- A commonality is "an assumption held uniformly across a given set of objects".
- The analysis "Specifies the value range and binding time for each
  variability", and "Fixing a value for a parameter of variation specifies a
  family subset".
- The method maps directly onto information hiding: "Parnas' information hiding
  principle encodes commonality as a module's interface and variability as a
  module's secret"
  ([Coplien, Hoffman & Weiss 1998](https://www.dre.vanderbilt.edu/~schmidt/PDF/Commonality_Variability.pdf))
  (R). The paper is labelled an experience report, and it gives no data for the
  gains it claims.
- Feature models add explicit compatibility constraints, with composition rules
  such as "mutually exclusive with" and "requires". They record variability with
  "range, frequency, and binding time"
  ([Kang et al. 1990, FODA](https://resources.sei.cmu.edu/asset_files/TechnicalReport/1990_005_001_15872.pdf))
  (A/R).

**Design spaces separate what a system must do from the ways it may be built.**
"A design space identifies the key functional and structural choices made in
creating a system design, and it classifies the alternatives available for each
choice". Correlations between dimensions become "design rules describing
appropriate and inappropriate combinations of choices". Lane's rules showed "a
moderate to substantial degree of agreement" with six systems they had not been
derived from. But the approach "may not result in much insight about new,
never-before-seen structures"
([Lane 1990](https://resources.sei.cmu.edu/asset_files/TechnicalReport/1990_005_001_15866.pdf))
(M, N=6).

**Requirements engineering separates the world as it is from the world as
wanted.**
- "Statements in the 'indicative' mood describe the environment as it is in the
  absence of the machine … often called 'assumptions' or 'domain knowledge.'
  Statements in the 'optative' mood describe the environment as we would like it
  to be" ([Zave & Jackson 1997](https://www.pamelazave.com/4dc.pdf)) (A).
- Jackson's problem analysis states the obligation this creates: "machine
  specification ∧ domain properties ⇒ requirement". It also notes that composing
  subproblems raises concerns of its own
  ([Jackson 2000](https://people.csail.mit.edu/dnj/teaching/6898/papers/mj-marktoberdorf.pdf))
  (A).

**Two artefacts make the freedom in state explicit.** Brewer's table of
operations against invariants, and Bailis et al.'s classification of each pair
(§1.3), say entry by entry which guarantees a decomposition can relax without
coordination.

**Practitioners treat significant requirements as open to negotiation.**
- Architecturally significant requirements appear as trade-off points and
  through "assumption breaking": "When a requirement breaks any of these
  assumptions, it is architecturally significant".
- Practitioners report that "one can negotiate the requirement with the users to
  make the requirement, say, less demanding (or drop it altogether)"
  ([Chen, Ali Babar & Nuseibeh 2013](https://researchrepository.ul.ie/bitstreams/c51771dd-e47a-4a19-b8a8-16e2c3a063f3/download))
  (M, a grounded-theory study of 90 practitioners).
- RELAX lets engineers "explicitly identify requirements that should never change
  (invariants) as well as requirements that a system could temporarily relax under
  certain conditions"
  ([Whittle et al. 2009](https://publications.aston.ac.uk/id/eprint/19658/1/RELAX_incorporating_uncertainty.pdf))
  (A).

### 3.2 Changing a requirement so that a boundary becomes possible

| Case | Before | After | What became separable | How the change was made explicit | Source (evidence) |
|---|---|---|---|---|---|
| Warehouse inventory | A requirement on the actual quantity in each bin | A requirement on "expected-quantity-in-bin, which is a defined term representing the best implementable estimate", plus new requirements for shipping failure and periodic stock inventories | The machine's specification from phenomena it cannot observe | New requirements, plus a stated domain assumption | Zave & Jackson 1997 (A) |
| Telephone switching | Respond after the *last* digit, which refers to the future | Respond "after a dialed digit followed by a four-second silence" | A machine specification that can be realised | The requirement restated | Zave & Jackson 1997 (A) |
| Meeting scheduler | A participant who intends to attend, is informed, and finds the meeting convenient will participate | "InformedInTime" replaces "Informed" | The obstructed goal from its obstacle | Sibling goals strengthened, parent goals weakened, recorded in the goal graph | van Lamsweerde & Letier 2000 (T/A) |
| Assigning goals to agents | Goals that no single agent can monitor or control | Tactics such as Introduce Accuracy Goal, Split with Milestone, Weaken Goal With Unachievability Condition | Each subgoal realisable by exactly one agent | A theorem that five unrealisability conditions are complete | Letier & van Lamsweerde 2002 (T, with case studies) |
| POSIX file descriptors | "lowest available FD" | Any unused descriptor, via an opt-in `O_ANYFD` | File-descriptor allocation partitioned per core | Opt-in, so existing callers keep the old guarantee | Clements et al. 2013 (T+M) |
| TPC-C order IDs | "grant this record this specific, unique ID" | "grant this record some unique ID"; the sequential ID is assigned at commit | Order entry without coordination until commit | The invariant restated | Bailis et al. 2014 (T+X) |
| Shopping cart (Dynamo) | Cart operations fully consistent | "an 'add to cart' operation is never lost. However, deleted items can resurface" | Replicated storage that is always writable | The anomaly is named; applications "explicitly acknowledge the possibility of multiple versions"; 99.94% of requests saw one version | DeCandia et al. 2007 (R/M) |
| ATM withdrawals | The balance never goes negative | During a partition, net withdrawal is capped at k; audit and compensate afterwards | Operation during a network partition | Bounded risk, with compensation as specified behaviour | Brewer 2012 (A) |
| Business rules at scale | Rules enforced synchronously | Rules become "necessarily a probabilistic rule"; "Every business includes apologies" | Loosely coupled replicas | Apology and compensation become business processes | Helland & Campbell 2009 (A/R) |
| Cancel versus ship | Cancellation must win its race with shipment | A new domain concept, the refund. Acceptance becomes a timed process, and "cancellation is now a command that has no reason to fail" | The race from the core flow | A new concept in the domain model | Dahan 2010 (A) |
| Git (Gitless) | A staging area and stash | "Gitless has no staging area"; branches become independent lines of work | Concepts that stop interfering with one another | A redesigned tool, tested in a small experiment | Perez De Rosso & Jackson 2016 (X, N=11) |

**Negotiation runs both ways.** "S, C, and V are often negotiable. This is good
in that a developer can sometimes spot a small change to permit a factorization
that saves significant effort. On the other hand, customers can mandate a small
change that invalidates a successful factorization—and all the work that went
into finding and implementing it" (Coplien et al. 1998) (R). Domain experts are
sometimes the easier party to convince: "Domain experts are sometimes far more
comfortable with the idea of delayed consistency than are developers" (Vernon
2011, part II) (A).

**Inference: how to keep the requested system as the reference point.** The
cases share five practices. The method can adopt them as rules for any
requirement move.
1. State the original requirement, the restated one, and the domain assumption
   that links them (Zave & Jackson).
2. Propagate the change through the goal structure. Weakening one goal
   strengthens its siblings or weakens its parent (van Lamsweerde & Letier).
3. Where existing callers depend on a stronger interface, offer the weaker one as
   an opt-in (`O_ANYFD`).
4. Name every user-visible anomaly the change admits, as Dynamo did with "deleted
   items can resurface".
5. Record the behaviour change in a ledger kept apart from the decomposition
   work, so it cannot pass for simplification. The corpus's `simplify-project`
   already requires this: "If simplification requires an observable change, put
   it in a separate ledger and a separate change, named as compatibility work
   rather than hidden inside cleanup."

### 3.3 Anticipating change versus YAGNI

- **The originator of design for change limited it.** "the module
  specifications represent a very significant amount of extra effort. Experience
  has shown that the effort involved in writing the set of specifications can be
  greater than the effort that it would take to write one complete program … It
  usually pays to apply the method only when one expects the eventual
  implementation of a wide selection of possible family members" (Parnas 1976)
  (A/R).
- **YAGNI's best-known advocate limited it too.** "Yagni only applies to
  capabilities built into the software to support a presumptive feature, it does
  not apply to effort to make the software easier to modify. Yagni is only a
  viable strategy if the code is easy to change"
  ([Fowler 2015](https://martinfowler.com/bliki/Yagni.html)) (A). He also admits
  the evidence gap: "the reality is that we still have very little data"
  ([Fowler 2004](https://martinfowler.com/articles/designDead.html)) (A).
- **Some omissions cannot be refactored away.** At TRW, most rework came
  "largely from 'architecture-breakers,' such as architecture discontinuities to
  accommodate performance, fault-tolerance, or security problems, in which no
  amount of refactoring could put Humpty Dumpty back together again". Boehm places
  YAGNI's premise precisely: "With great developers and small systems, the
  assumption that refactoring is essentially free is valid"
  ([Boehm 2002](https://www.se.rit.edu/~swen-356/resources/GetReadyForAgile-Boehm.pdf))
  (R).
- **The controlled experiment found here favours flexibility, with exceptions.**
  (A replication by Vokáč et al. was not read.) With 29 professionals: "unless there is a clear reason to prefer the simpler solution,
  it is probably wise to choose the flexibility provided by the design pattern
  solution, because unexpected new requirements often occur". But "In a few cases
  we found negative effects"
  ([Prechelt et al. 2001](http://page.mi.fu-berlin.de/prechelt/Biblio/patmain_tse2001.pdf))
  (X).
- **Predictions of change fail in both directions.** Most of Heninger's "fixed"
  assumptions turned out to be changeable. Coplien et al. note that
  "factorizations are sensitive to change" and advise "Periodically revisit each
  SCV analysis" (R). Beck & Fowler's Speculative Generality smell names the
  opposite failure, building for changes that never come.

**Inference.** Looked at closely, the two sides disagree less than they seem to.
Both reject speculative *features*, and both endorse effort that keeps code *easy
to change*. They differ on whether an early boundary counts as the second kind of
effort. Two sources show that some boundaries must be decided early: Boehm's
architecture-breakers and Heninger's rejected assumptions. Parnas's warning about
specification cost shows that most need not be.

### 3.4 Where complexity goes when an interface gets simpler

- **Worse is better** put implementation simplicity first: "It is more important
  for the implementation to be simple than the interface". In the PC-losering
  story, Unix's system routine would "always finish, but sometimes an error code
  would be returned … A correct user program, then, had to check the error code"
  ([Gabriel 1991](https://www.dreamsongs.com/WIB.html)) (A).

  Gabriel later argued against himself: "The worse-is-better code is hardly
  anything at all, and the user is required to be part of the solution"
  ([as "Bourbaki"](https://www.dreamsongs.com/Files/worse-is-worse.pdf)). Years
  later he wrote: "I still can't decide"
  ([Gabriel](https://www.dreamsongs.com/WorseIsBetter.html)) (A).
- **Pull complexity down.** "Push complexity down into modules: Let a few module
  developers suffer, rather than thousands of users". And: "If you can't visualize
  how the caller will handle it, rethink the error" (Ousterhout 2015) (A).
- **Leave it to the client, but don't hide power.** "As long as it is cheap to
  pass control back and forth, an interface can combine simplicity, flexibility
  and high performance by solving only one problem and leaving the rest to the
  client" (Lampson 1983) (R/A).
- **The end-to-end argument.** Low-level mechanisms for an end-to-end function
  "are justified only as performance enhancements" (Saltzer, Reed & Clark 1984)
  (A).
- **Weaker guarantees move work to designers and applications.** In a consistent
  system "the invariants tend to hold even when the designer does not know what
  they are" (Brewer 2012) (A). Some Dynamo applications instead "push it down to
  the data store, which in turn chooses a simple policy such as 'last write
  wins'" (DeCandia et al. 2007) (R).

**Inference.** Every interface simplification moves an obligation somewhere.
The questions are who receives it and whether they can discharge it. The sources
disagree about who should hold it, the module author or the caller. They agree
that the move must be visible in the contract.

### 3.5 Design theory from outside software, and its critics

- **Axiomatic design.**
  - Its software claim: "Software designed based on axiomatic design is
    selfconsistent, provides uncoupled or decoupled interrelationships and
    arrangements among 'modules', and is easy to change, modify, and extend"
    ([Suh & Do 2000](https://www.axiomaticdesign.com/wp-content/uploads/cirp_ad_of_software.pdf))
    (A; the only evidence is the authors' own tool).
  - Frey quotes Suh's general claim: "Design axioms were found to improve all
    designs without exceptions or counter-examples… When counter-examples or
    exceptions are proposed, the author always found flaws in the arguments".
    Frey's own conclusions: "Uncoupled or decoupled alternatives are not always
    available • Coupled designs can be executed successfully"
    ([Frey 2004, MIT OCW slides](https://ocw.mit.edu/courses/esd-33-systems-engineering-summer-2004/d10273bc48e3d198781615c1a156f8d7_s4_axomtc_dbd_v7.pdf))
    (A).
  - A validity critique: the method "biases the designer by imposing a preference
    structure"
    ([Olewnik & Lewis 2003](https://www.eng.buffalo.edu/Research/DOES/administrator/components/com_jresearch/files/publications/2003.Olewnik.DETC.pdf))
    (A).
- **The coupling experiment.** Hirschi & Frey had subjects tune parameters to
  hit targets. Frey's slides summarise the results (the paper itself was not
  read) (X, as summarised by its author):
  - A coupled 2×2 system was solved "nearly as fast as uncoupled 2X2".
  - A coupled 3×3 system was "Qualitatively different from coupled 2X2 • A lot of
    apparently random moves".
  - The fitted scaling laws were "very unfavorable: – O(n³) for computers – O(3ⁿ)
    for humans" ([Hirschi & Frey 2002](https://doi.org/10.1007/s00163-002-0011-3)).
    Text extraction flattened the slide's superscripts to "O(n3)" and "O(3n)";
    they are restored here, because read literally the second would claim linear
    growth rather than exponential.
- **Alexander rejected his own method, not independence.** His 1971 preface: "I
  reject the whole idea of design methods as a subject of study, since I think it
  is absurd to separate the study of designing from the practice of design". What
  he kept: "it is the independence of the diagrams which gives them these powers"
  ([Alexander 1964/1971](https://archive.org/stream/AlexanderChristopherNotesOnTheSynthesisOfForm/Alexander_Christopher_Notes_on_the_Synthesis_of_Form_djvu.txt);
  a user-uploaded copy) (R).
- **Physical and holistic limits.**
  - "physical phenomena intervene in many cases, with the result that 1)
    designers do not have freedom to choose the modules, or 2) that they will
    prefer not to subdivide their system into as small units as is possible"
    ([Whitney 2004](https://ocw.mit.edu/courses/esd-342-advanced-system-architecture-spring-2006/bbd8c18aa8cdb740e78835c409525b9a_whitny_modul_lmt.pdf))
    (A/R).
  - "modular architectures do not allow for optimization of holistic performance
    characteristics … these architectures incur physical redundancy or 'overhead'
    associated with interfaces"
    ([Ulrich 1995](https://repository.upenn.edu/handle/20.500.14332/40396)) (A).
- **Concept design ties its central criterion to Suh.** "Overloading is a more
  subtle notion: that a concept that tries to serve multiple purposes is pulled in
  different directions … This idea is related to the independence axiom in Nam
  Suh's theory of mechanical design"
  ([Jackson 2022](https://essenceofsoftware.com/posts/distillation/)) (A). The only
  evaluations of concept design are by its own authors.

**Inference.** These theories contribute one robust finding and one caution.
- *The finding:* coupled problems are tractable when small and become
  intractable as the coupled set grows (Hirschi & Frey; Simon; Ethiraj &
  Levinthal). Independence matters most where the coupled cluster would otherwise
  be large.
- *The caution:* every universal claim for a decomposition *method* has been
  contested or withdrawn, sometimes by its own author. Frey contested Suh's
  axioms. Alexander withdrew his own method, keeping only the idea of
  independent diagrams.

### Agent lens

- **Cost of writing specifications (Parnas 1976).** Agents make interface and
  variability specifications cheap to draft, but checking a draft is still
  costly. If drafting was the dominant cost, designing for families pays more
  often than Parnas found. *Hypothesis.*
- **YAGNI's premise, "the code is easy to change".** Agents make code cheap to
  write, but they are measurably worse at changes that spread (§5.2). That argues
  for fixing the boundaries that contain likely changes earlier than YAGNI allows,
  while still refusing speculative features. OpenAI's first-hand report fits
  this: strict layering is "the kind of architecture you usually postpone until
  you have hundreds of engineers. With coding agents, it's an early
  prerequisite". *Hypothesis, with first-hand support (R).*
- **Surfacing the freedom in a brief (Heninger).** An agent can cheaply draft the
  list of assumed-fixed properties and candidate changes for human review.
  *Hypothesis.*
- **The authority to change a requirement does not move.** Stakeholders, not
  designers and not agents, accept a weaker guarantee. The method should let an
  agent *propose* a requirement move and require a human to *accept* it.
  *Inference from the charter and the cases above.*
- **Where complexity goes.** "Models tend to write primitive Python code and do
  not leverage existing third-party libraries or the rest of the codebase for
  their solutions" ([Jimenez et al. 2024, SWE-bench](https://arxiv.org/abs/2310.06770))
  (M). When callers are agents that under-reuse existing code, every call site
  that must handle an avoidable error is another place to go wrong. Pulling
  complexity down plausibly suits agent callers better than worse-is-better
  does. *Hypothesis.*

## 4. Over-decomposition and how it fails

*Consumers: the method design (when to stop splitting) and the evaluation design
(which failure signals to measure).*

### 4.1 Shallow units and indirection

**Small units stop paying for themselves.**
- "As methods get smaller and smaller there is less and less benefit to further
  subdivision. The amount of functionality hidden behind each interface drops,
  while the interfaces often become more complex" (Ousterhout & Martin
  2024–25) (A).
- "Each class you create costs money to maintain and understand. A class that
  isn't doing enough to pay for itself should be eliminated" (Beck & Fowler
  1999) (A).

**Splitting can raise coupling rather than lower it.** "Splitting a class into a
class and an aspect produces smaller, strongly coupled units; it leads to more
and larger interfaces, which is counterproductive to improving modularity"
([Steimann 2006](http://onward-conference.org/2009/files/steimannessay.pdf)) (A).

**Layers consume the reader's attention.** "the layers of abstraction themselves
end up filling your mental scratch disk"
([Nystrom 2014](https://gameprogrammingpatterns.com/architecture-performance-and-games.html))
(A/R).

**Indirection solves one problem and creates another.** Lampson sets two
aphorisms side by side: "Any problem in computing can be solved by another level
of indirection" (David Wheeler) and "Any performance problem can be solved by
removing a level of indirection" (M. Haertel) (Lampson 2020) (R/A).

**Premature abstraction gets reversed, including by its advocates.**
- Kerievsky: "I'd immediately race toward implementing the Strategy pattern,
  when, in fact, a simple conditional expression would have been simpler and
  faster to program"
  ([Kerievsky, draft preface](https://courses.cs.duke.edu/compsci308/current/readings/kerievsky_preface.pdf))
  (R).
- Abramov: "My code traded the ability to change requirements for reduced
  duplication, and it was not a good trade"
  ([Abramov 2020](https://overreacted.io/goodbye-clean-code/)) (R).

### 4.2 What a process or network boundary costs

**Distribution changes the contract, not just the call.**
- "The major differences between local and distributed computing concern the
  areas of latency, memory access, partial failure, and concurrency".
- Work that "ignores or denies these differences is doomed to failure".
- "In a distributed system, the failure of a network link is indistinguishable
  from the failure of a processor on the other side of that link"
  ([Waldo et al. 1994](https://sites.cc.gatech.edu/classes/AY2010/cs4210_fall/papers/smli_tr-94-29.pdf))
  (A, argued from systems practice).
- On a timeout, "the result of the request is UNKNOWN. It may or may not have
  happened"
  ([Gabrielson, AWS Builders' Library](https://aws.amazon.com/builders-library/challenges-with-distributed-systems/))
  (R).

**The overheads are well measured.**

| Cost | Finding | Source (evidence) |
|---|---|---|
| Chatty interfaces | "A naive conversion from in-memory method calls to RPC leads to chatty communications which don't perform well" | [Lewis & Fowler 2014](https://martinfowler.com/articles/microservices.html) (A) |
| Fleet-wide tax | "'tax cycles' consistently comprise 22-27% of all execution" across more than 20,000 Google machines. The same paper credits small services with "relative ease of testability" | [Kanev et al. 2015](https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/44271.pdf) (M) |
| Services too small to amortise RPC | RPC processing is "5-75% of execution time across the Social Network's microservices … caused by several microservices being too simple to involve considerable processing". One mismanaged dependency worsened tail latency "by 10.4×" | [Gan et al. 2019](https://www.csl.cornell.edu/~delimitrou/papers/2019.asplos.microservices.pdf) (M, lab benchmark) |
| Fan-out | "If a user request must collect responses from 100 such servers in parallel, then 63% of user requests will take more than one second" | [Dean & Barroso 2013](https://www.barroso.org/publications/TheTailAtScale.pdf) (M) |
| Version interactions | "two-thirds of failures were caused by the interactions between multiple versions of a system". Microservices also freeze APIs, and "conflate logical boundaries (how code is written) with physical boundaries (how code is deployed)" | [Ghemawat et al. 2023](https://serviceweaver.dev/assets/docs/hotos23_vision_paper.pdf) (A, citing a failure study) |
| Partitions | Of 136 failures in 25 systems, "80% … have a catastrophic impact", and "The resolution of 47% of the failures required redesigning a system mechanism" | [Alquraan et al. 2018](https://www.usenix.org/system/files/osdi18-alquraan.pdf) (M) |
| Serverless data shipping | "two functions can work together serverlessly only by passing data through slow and expensive storage" | [Hellerstein et al. 2019](https://www.cidrdb.org/cidr2019/papers/p119-hellerstein-cidr19.pdf) (M; AWS Lambda as of 2018) |

**Microkernels and protocol stacks are the best-studied cases, and in both,
implementation matters as much as the idea.**
- *Microkernel cost measured:* "the microkernel-based system executes
  substantially more non-idle system instructions for an equivalent workload than
  the monolithic system"
  ([Chen & Bershad 1993](https://pages.cs.wisc.edu/~dusseau/Classes/CS736/Papers/chen-bershad.pdf))
  (M).
- *Blamed on implementation, not the idea:* the inefficiency "is not inherited
  from the basic idea but mostly from overloading the kernel and/or from improper
  implementation"
  ([Liedtke 1995](https://os.itec.kit.edu/downloads/publ_1995_liedtke_ukernel-construction.pdf))
  (M).
- *L4Linux came within 5% of native Linux.* But co-locating a server in the
  kernel to gain speed "violates the address-space boundaries of a µ-kernel
  system, which weakens security and safety"
  ([Härtig et al. 1997](https://pdos.csail.mit.edu/6.1810/2021/readings/microkernel.pdf))
  (M).
- *Layering blamed for protocol performance:* "this RFC will argue that
  modularity is one of the chief villains in attempting to obtain good
  performance" ([Clark 1982, RFC 817](https://www.rfc-editor.org/rfc/rfc817.txt))
  (R/A). And: "realizing a layer as a process can be a very bad idea"
  ([Clark 1985](https://groups.csail.mit.edu/ana/Publications/PubPDFs/The%20Structuring%20of%20Systems%20Using%20Upcalls.pdf))
  (R).
- *The proposed remedy was deflated when measured.* The gains of integrated
  layer processing fell "to 10-20% in contrast to the 50% gain achieved for simple
  loop experiments"
  ([Braun & Diot 1995](http://conferences.sigcomm.org/sigcomm/1995/papers/braun.pdf))
  (X/M).
- *Collapsing layers helped, but at a price* (both M):
  - Ensemble's formal layer collapsing cut send overhead from 13 µs to 2 µs.
    However, "Significantly more work is required to optimize one protocol stack
    using our formal framework than to do so by hand"
    ([Liu et al. 1999](https://www.cs.cornell.edu/home/rvr/papers/sosp99/paper.pdf)).
  - QUIC collapsed the HTTPS stack because "layering enables modularity but often
    at the cost of performance". It improved latency at 2–3.5× the server CPU
    ([Langley et al. 2017](https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/46403.pdf)).

### 4.3 Leaked invariants and implicit contracts

- **Behaviour leaks through any contract.** Hyrum's Law (§1.6) is, according to
  Google's engineers, "a dominant factor in any discussion of changing software
  over time"
  ([Winters, Manshreck & Wright 2020](https://abseil.io/resources/swe-book/html/ch01.html))
  (R). And: "All non-trivial abstractions, to some degree, are leaky"
  ([Spolsky 2002](https://www.joelonsoftware.com/2002/11/11/the-law-of-leaky-abstractions/))
  (A).
- **Tolerated deviations become the contract.** "Divergent implementations of a
  specification emerge over time", and "These errors can become entrenched,
  forcing other implementations to be tolerant of those errors"
  ([RFC 9413](https://www.rfc-editor.org/rfc/rfc9413)) (A/R).
- **Reused parts carry implicit assumptions.** Garlan and colleagues budgeted six
  months and one person-year to assemble a system from four mature subsystems:
  "Two years and nearly five person-years later, we managed to get the pieces
  working together". The cause was assumptions that are "almost always implicit"
  ([Garlan, Allen & Ockerbloom 1995](https://users.ece.utexas.edu/~perry/education/SE-Intro/mismatch-sw94.pdf)).
  Fourteen years later, better tools "have not eliminated the problem"
  ([2009](https://users.ece.utexas.edu/~perry/education/SE-Intro/mismatch-sw09.pdf))
  (R).
- **An invariant spread across modules is visible from none of them.** "Nothing
  in the implementation or interface of Line is likely to describe the invariant
  … A global search is required to discover the key invariant" (Kiczales & Mezini
  2005) (A).
- **A new interface can relocate a problem instead of solving it.** "the
  simplest possible way to introduce a public interface could just mean that a
  previously problematic design is leaked into a separate interface class, making
  the underlying design problem harder to fix by spreading it into more files"
  ([Müller 2020](https://shopify.engineering/shopify-monolith)) (R).
- **Distributed monoliths.** Some parts are deployable separately but always ship
  together. Istio's control-plane components "have always been released at the
  same version, at the same time". At Segment, per-service copies of shared
  libraries drifted until "all of them were using different versions" (R).
- **Microservice smells cut both ways.** A practitioner taxonomy says shared
  persistence "highly couples the microservices connected to the same data". For
  "Inappropriate Service Intimacy" its listed remedy is "Consider merging the
  microservices"
  ([Taibi, Lenarduzzi & Pahl 2020](https://arxiv.org/abs/1908.04101)) (M, 27
  developers).

### 4.4 Coordination burden

- **Conway's law.** "Organizations which design systems are constrained to
  produce designs which are copies of the communication structures of these
  organizations"
  ([Conway 1968](https://www.melconway.com/Home/Committees_Paper.html)) (A/R).
- **Mirroring.** In matched pairs of products, "the product developed by the
  loosely coupled organization is significantly more modular than the product
  from the tightly coupled organization", by up to a factor of six in how far a
  change can propagate
  ([MacCormack, Baldwin & Rusnak 2012](https://dash.harvard.edu/handle/1/34403525),
  abstract only) (M). Across 102 studies, the mirroring hypothesis "was supported
  in 69% of the cases", and it was weakest in open collaborative projects
  ([Colfer & Baldwin 2016](https://doi.org/10.1093/icc/dtw027), abstract only)
  (M).
- **Splitting the organisation.**
  - "Coordination problems were greatly exaggerated across sites, largely because
    of the breakdown of informal communication channels"
    ([Herbsleb & Grinter 1999](https://doi.org/10.1145/302405.302455), abstract
    only) (M).
  - "distributed work items appear to take about two and one-half times as long
    to complete" ([Herbsleb & Mockus 2003](http://www.st.cs.uni-saarland.de/edu/empirical-se/2006/PDFs/herbsleb03.pdf))
    (M).
- **Mismatched coordination.** "The gaps between coordination requirements and
  the actual coordination activities carried out by the developers significantly
  increased software failures"
  ([Cataldo & Herbsleb 2013](https://doi.org/10.1109/TSE.2012.32), abstract only)
  (M). The counterexample: "in some situations, higher congruence actually leads
  to lower build success rates"
  ([Kwan, Schröter & Damian 2011](https://doi.org/10.1109/TSE.2011.29), abstract
  only) (M).
- **Organisation predicts failure better than code.** For Windows Vista,
  organisational metrics predicted failure-proneness with 86.2% precision and
  84.0% recall, better than models built on dependencies or complexity
  ([Nagappan, Murphy & Basili 2008](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/tr-2008-11.pdf))
  (M; one system).
- **Features that span services.** At Uber, work meant going "through around 50
  services across 12 different teams"
  ([Gluck 2020](https://www.uber.com/blog/microservice-architecture/)) (R).
- **Event flows become invisible.**
  - "It can be hard to see such a flow as it's not explicit in any program text"
    ([Fowler 2017](https://martinfowler.com/articles/201701-event-driven.html))
    (A).
  - With peer-to-peer event chains, "no one ever has a clear overview"
    ([Rücker & Schimak 2017](https://www.infoq.com/articles/events-workflow-automation/))
    (A; from a vendor of orchestration software).
- **Agents hit the same wall.**
  - With shared locking, "Twenty agents would slow down to the effective
    throughput of two or three"; and "With no hierarchy, agents became
    risk-averse"
    ([Lin 2026, Cursor](https://cursor.com/blog/scaling-agents)) (R).
  - Parallel agents worked when "each agent picks a different failing test".
    They stalled on the Linux kernel because it "is one giant task. Every agent
    would hit the same bug, fix that bug, and then overwrite each other's changes".
    Progress resumed only when a per-file comparison with GCC made the work
    separable
    ([Carlini 2026, Anthropic](https://www.anthropic.com/engineering/building-c-compiler))
    (R).

### 4.5 Long-term experience by style, and the balance found

| Style | Longest first-hand record found | What held | What failed or was reversed |
|---|---|---|---|
| Information hiding with a module guide | A-7E, 1978 onward (R) | Secrets-based modules, with the guide making them navigable | Hiding without a guide "could backfire" at hundreds of modules; program families diverge as software ages ([Parnas 1994](https://www.cs.drexel.edu/~yfcai/CS451/RequiredReadings/SoftwareAging.pdf)) |
| Microservices | Amazon, 1998–2022 ([Vogels 2022](https://www.allthingsdistributed.com/2022/11/amazon-1998-distributed-computing-manifesto.html)); Uber, about 2013–2020 (R) | Services at Amazon's scale; Uber regrouped 2,200 services into 70 domains, and feature integration went "from three days to three hours" | Segment, Istio, InVision and Prime Video merged back. A review found exactly these four cases and says "it is still too early to claim it as a trend" ([Su, Li & Taibi 2023](https://arxiv.org/abs/2308.15281)) |
| Modular monolith with tool-enforced boundaries | Shopify, 2017–2024 (R) | Dependency checks were kept | In 2020, "almost no component has a complete, strong boundary yet"; in 2024, privacy checks were removed, and packages with zero violations "may actually crash with name errors when its code is executed" |
| Logical monolith (Service Weaver) | 2023–2024 (R) | Claimed large latency and cost gains, measured on one demo application | Put into maintenance mode after it "did not see much direct use" ([README](https://github.com/ServiceWeaver/weaver)) |
| Microkernels and multi-server OSes | L4, 20 years (R) | Deployed on "billions of mobile devices and in safety-critical systems" | Scheduling never left the kernel. The Hurd: "Little is known, however, regarding large scale system design" ([Walfield & Brinkmann 2007](http://www.walfield.org/papers/200707-walfield-critique-of-the-GNU-Hurd.pdf)). NT 4.0 moved graphics into the kernel. XNU links Mach into one address space. |
| Protocol layering | RFC 817 (1982) to QUIC (2017) (R, M) | Layering as the specification | Implementations collapse layers for performance; integrated layer processing gained less than claimed |
| Aspect-oriented programming | No industrial long-term report found | — | AOP "works against the primary purposes of the two, namely independent development and understandability of programs" (Steimann 2006). In eleven mostly academic programs, advanced mechanisms made up 2% of the code ([Apel 2010](https://www.jot.fm/issues/issue_2010_01/article2.pdf)) |
| Component reuse | Aesop, 1995–2009 (R) | — | Architectural mismatch persisted |
| Event sourcing and CQRS | 19 systems and 25 engineers ([Overeem et al. 2021](https://arxiv.org/abs/2104.01146)) (M); a first-hand year ([Kiehl 2019](https://chriskiehl.com/article/event-sourcing-is-hard)) (R) | — | Five challenges: event versioning, a steep learning curve, lack of technology, rebuilding projections, privacy. Kiehl: "extremely coupled and yet excruciatingly opaque". Fowler: "For most systems CQRS adds risky complexity" |
| Distributed objects (CORBA, EJB) | CORBA insider, 1995–2002 ([Henning 2006](http://www.triodia.com/staff/michi/queue/riseAndFallOfCorba.pdf)) (R) | — | Henning names the standards process as "the core reason for CORBA's decline". He worked for a competing vendor. |
| SOA | Only secondary coverage of the 2009 "SOA is dead" post (A) | Amazon's services | Not established from a primary source |
| Event choreography | No accessible first-hand post-mortem | — | — |

**The balance found.** Roughly 75 sources on over-decomposition were tallied.
- *Formal results (T):* none.
- *Experiment-grade evidence (X):* only for performance, in protocol layering and
  microkernels.
- *Long first-hand records:* L4 (20 years), Amazon (24), Uber (7–8), Shopify (7)
  and Twitch (about 11).
- *Microservices literature:* about ten advocacy pieces, twelve first-hand
  reports and eight empirical studies. The empirical studies mostly measure
  practitioners' *perceptions*, not outcomes.
- *Reverse-migration evidence:* short and self-reported, with several changes
  made at once, so it is hard to attribute results to the merge.
- *Conflicts of interest:* common. They include vendors, tool authors and the
  owners of the systems involved.

**Inference.** Machine-level costs of over-decomposition are established. Costs
to human understanding are plausible and partly measured (§1.5). Evidence that
long-term maintenance suffers is anecdotal. Advocates' own hedges support this
reading:
- "Almost all the cases where I've heard of a system that was built as a
  microservice system from scratch, it has ended up in serious trouble"
  ([Fowler 2015](https://martinfowler.com/bliki/MonolithFirst.html)) (A).
- "It's extremely hard to split up an existing monolith into separate pieces"
  ([Tilkov 2015](https://martinfowler.com/articles/dont-start-monolith.html)) (A).

Both sides rest on anecdote.

### 4.6 Signals that splitting has stopped helping

| Signal | Source | Evidence |
|---|---|---|
| The interface is nearly as complex as what it hides | Ousterhout | A |
| Understanding one unit requires reading another's code | Ousterhout | A |
| One common change touches many units | Beck & Fowler; co-change studies (Cataldo et al. 2009) | A, M |
| Units always ship together, are run by one team, and are never scaled independently | Istio | R |
| Per-unit overhead grows with the number of units | Segment; Kanev et al. | R, M |
| A unit's communication overhead outweighs its work | DeathStarBench; "nanoservice" ([Rotem-Gal-Oz 2014](https://arnon.me/2014/03/services-microservices-nanoservices/)) | M, A |
| An operation–invariant pair that is not confluent crosses the boundary | Bailis et al.; Brewer | T |
| The split needs a hub that costs more than it saves | Mick West (component manager above 5% of CPU) | R |
| Policy exported across the boundary costs more than it gains | L4 scheduling | R |
| Parameters and conditionals pile up inside a shared abstraction | Metz | R/A |
| Operations that cross groups dominate | Megastore | R |
| Tasks force the maintainer to inspect many units | Prechelt (humans); §5.2 (agents) | X, M |

**Inference.** Every signal is observable, and none is a count of modules. They
are candidates for the trials' measures (§9) and for the method's stopping
criteria.

### Agent lens

- **Machine-level costs do not change.** RPC taxes, IPC, layering overhead and
  partial failure cost the same whoever writes the code. *Status: established;
  independent of who writes the code.*
- **Team-based reasons to split *deployments* weaken; agent-based reasons to
  split *work* appear.**
  - Istio's split criterion starts from "disparate teams", and InVision merged
    services back into the monolith as its team shrank. With fewer humans owning
    more code, fewer deployments need separating.
  - Parallel agents need separable work, and they stall without it (Cursor; the
    C compiler).
  - The need that remains is *logical* isolation, not *physical* distribution.
    Ghemawat et al.'s separation of the two is the right frame for agent-heavy
    teams.
  - *Status: hypothesis, with first-hand support (R).*
- **Distribution failures are subtle, and agent-specific evidence is absent.** No
  study of how well agents handle partial failure or version interactions was
  found. *Silence.*
- **Agent callers also depend on whatever they can observe.** "Codex replicates
  patterns that already exist in the repository—even uneven or suboptimal ones"
  (OpenAI) (R). Hyrum's Law should therefore bind at least as tightly for agents,
  so interfaces need to state what callers may *not* rely on. *Hypothesis.*
- **Agent teams reproduce Conway effects.** Throughput collapsed under shared
  locks, and agents without hierarchy avoided hard tasks (Cursor). When work is
  split along the design's own boundaries, agents can run in parallel; otherwise
  they overwrite each other's changes (the C compiler). *First-hand reports (R);
  whether this generalises is a hypothesis.*

## 5. AI-assisted development: grading the human's claim

*Consumers: the evaluation design first, then the method design. This
literature is weeks to months old and tied to specific models. The figures below
carry their model and date where the source gives them.*

### 5.1 The claim in four parts

The human stated: "LLM development strongly favours small modules and high degree
of decomposition, particularly in design. This is true *even more* than for
traditional software engineering." The claim is split here into four parts, each
graded separately.

| Part | Claim | Grade |
|---|---|---|
| (a) Isolation | An agent changes a unit more reliably when the unit depends little on the rest and the change stays inside it | **Documented** (M, plus one X). Most studies compare different tasks, so the effect is confounded with task difficulty. |
| (b) Unit size | Smaller units are easier for an agent to change correctly | **Documented, within limits.** Larger and more complex units lower success. But showing an agent too little code also hurts, and frontier models are less sensitive. |
| (c) Decomposition in design | Designing as separately specified, separately verified parts improves agent outcomes | **Documented** for well-defined problems, at 5–12 times the token cost. Modular *form* alone showed no benefit. |
| (d) "Even more" than for humans | The benefit is larger for agents than for human developers | **Hypothesis.** There is first-hand and survey support, but no controlled comparison, and some signals point the other way. |

### 5.2 Isolation and change spread

**Code that depends on its context is much harder to generate.**
- CoderEval: "the effectiveness of these models in generating standalone functions
  is substantially higher than that in generating non-standalone functions".
  Non-standalone functions "constitute more than 70% of the functions in popular
  open-source projects". In the paper's own table, ChatGPT's Python pass@1 is
  35.87% on standalone functions and 15.45% on the rest
  ([Yu et al. 2024](https://arxiv.org/abs/2302.00288)) (M; 2023 models).
- ClassEval: "all existing LLMs show much worse performance on class-level code
  generation compared to on standalone method-level code generation benchmarks
  like HumanEval". Also, "all the models perform best when generating methods that
  do not invoke any other method declared in the class"
  ([Du et al. 2023](https://arxiv.org/abs/2308.01861)) (M).
- REPOCOD: GPT-4o with retrieval reached 44.6% pass@1 on self-contained functions,
  36.7% on file-level functions and 12.9% on repository-level functions
  ([Liang et al. 2024](https://arxiv.org/abs/2410.21647)) (M).

**Changes that spread across files fail more often.**
- SWE-bench Pro: "Models maintain relatively stable performance for single-file
  problems but exhibit sharp declines as file count increases". The reference
  solutions span "107.4 lines of code across 4.1 files" on average. And "the
  performance gap between frontier and smaller models widens dramatically beyond 3
  files"
  ([Deng et al. 2025](https://arxiv.org/abs/2509.16941)) (M; the benchmark is from
  a vendor; late-2025 models).
- SWE-PolyBench: "instances requiring edits of three or more files, success rates
  start falling below ten percent"
  ([Rashid et al. 2025](https://arxiv.org/abs/2504.08703)) (M).
- SWE-bench Verified: "Resolved issues involved fewer and less complex source code
  files, with a significantly lower number of modified lines of code and lower
  code cyclomatic complexity"
  ([Chen & Jiang 2025](https://arxiv.org/abs/2410.12468)) (M; 500 issues, 10
  agents).
- Multi-hunk repair: "model success rates decline with increased divergence and
  spatial dispersion"
  ([Nashid et al. 2025](https://arxiv.org/abs/2506.04418), abstract only) (M).

**Breakpoint comes closest to a controlled test**
([Hariharan et al. 2025](https://arxiv.org/abs/2506.00172)). It deliberately
corrupts several interdependent functions at once.
- "performance sharply deteriorates as the number of corruptions increases,
  ultimately rendering even state-of-the-art models unable to solve any scenarios
  with 4 simultaneous corruptions" (X).
- "a +1SD in harmonic centrality suppresses them by ≈20%" (M). Harmonic
  centrality measures how close the rest of the system is to the function.
- The authors note that the benchmark "misses those involved in system design".

**A counterpoint: finding the right file is usually not the problem.** "most
trajectories correctly identify problematic files (72-81% even in failures)"
([Majgaonkar et al. 2025](https://arxiv.org/abs/2511.00197), abstract only) (M).

**Practitioners report the same pattern.**
- Spotify: small changes "worked well", but "The agent also struggled with more
  complex multi-file changes". Their advice: "Do one change at a time"
  ([Charas & Bruggmann 2025](https://engineering.atspotify.com/2025/11/context-engineering-background-coding-agents-part-2))
  (R).
- Stripe: "LLM agents are incredibly good at building software from scratch when
  there are relatively few constraints on a system … iterating on any codebase of
  the scale, complexity, and maturity of Stripe's is inherently much harder"
  ([Gray 2026](https://stripe.dev/blog/minions-stripes-one-shot-end-to-end-coding-agents))
  (R).

**Grade.** The effect is consistent across eight benchmarks and two first-hand
reports. Every benchmark except Breakpoint compares *different* tasks, so the
spread of a change is confounded with how hard the task is.

### 5.3 Unit size

- **Longer code lowers success.**
  - In Breakpoint, "every +1SD in code lines suppresses the odds of success by
    ≈55%" (M, measured within a controlled benchmark).
  - In REPOCOD, "The pass@1 of the LLMs gradually decreases as the length
    complexity of the functions increases" (M).
- **The same holds for verification** (cross-link to `compositional-reasoning`).
  - DafnyBench: "The success rate drops with program size"
    ([DafnyBench 2024](https://arxiv.org/html/2406.08467)) (M).
  - Vericoding: "Solution length shows a clearer trend: longer implementations
    are more likely incorrect", while "Spec length is the weakest predictor"
    ([Bursuc et al. 2025](https://arxiv.org/html/2509.22908)) (M).
- **Showing an agent too little also hurts.** Agents "are sensitive to the number
  of lines the file viewer displays. Either too little content (30 lines, 14.3%
  ↓3.7) or too much (entire file, 12.7% ↓5.3) lowers performance"
  ([Yang et al. 2024, SWE-agent](https://arxiv.org/abs/2405.15793)) (X; GPT-4
  Turbo).
- **Frontier models are less sensitive to code health**
  ([Borg et al. 2026](https://arxiv.org/abs/2601.02200)) (M). The authors work
  for the vendor of the code-health metric, and the code is competitive-
  programming Python.
  - For five mid-size models, healthier code gave "significantly lower break
    rates", "with relative risk reductions of about 15% for the weakest model and
    30% for the strongest".
  - But "For the SotA LLM Sonnet, there is no significant difference between
    Healthy and Unhealthy code".

**Grade.** The size and complexity of the unit being changed lower success.
Limiting what the agent sees helps only down to a point. The strongest models are
the least sensitive.

### 5.4 Decomposition as a design process

**Controlled experiments show gains when the parts are separately specified and
verified.**
- *Parsel* ([Zelikman et al. 2023](https://arxiv.org/abs/2212.10561)) (X):
  - It decomposes a task into specified sub-functions and searches over
    implementations using tests. Pass rates on the APPS benchmark were "over 75%
    higher than prior results".
  - Searching over implementations is "exponential in the number of functions".
    Factoring the dependency graph means "the complexity grows exponentially only
    with the size of the largest strongly-connected component".
  - The authors had worried "that changing the description of a child function
    could break its parent – however, in practice, this seemed rare."
- *CodeChain*: relative pass@1 gains of 35% on APPS and 76% on CodeContests,
  using self-revision
  ([Le et al. 2024](https://arxiv.org/abs/2310.08992)) (X).
- *FunCoder*: "+9.8% on average". One reported configuration used "5.09× more
  tokens over baseline". The authors limit the claim to "well-defined problems"
  ([Chen et al. 2024](https://arxiv.org/abs/2405.20092)) (X).
- *Self-planning*: "up to 25.4% in Pass@1 compared to direct code generation".
  The authors call it "an emergent ability that can only appear in large-enough
  language models"
  ([Jiang et al.](https://arxiv.org/abs/2303.06689)) (X). By the research pass's
  arithmetic, it spends about 11.6 times the tokens.

**Other results are null or negative.**
- *The only direct test of modular form* found that "modularity is not a core
  factor for improving the performance of code generation models", with weak
  negative correlations
  ([Kang, Seo & Kim 2024](https://arxiv.org/abs/2407.11406)) (X/M; open models of
  7B–34B parameters; competition problems).
- *CodeChain's own ablation*: prompting for modular code without self-revision
  lowered pass@1 on APPS introductory problems from 39.00% to 33.50% (X).
- *ClassEval*: generating the whole class at once "is the best generation strategy
  only for GPT-4 and GPT-3.5, while method-by-method generation (i.e. incremental
  and compositional) is better strategies for the other models" (X).
- *Multi-agent decomposition* ([Hadfield et al. 2025](https://www.anthropic.com/engineering/multi-agent-research-system))
  (R; vendor):
  - "some domains that require all agents to share the same context or involve
    many dependencies between agents are not a good fit for multi-agent systems
    today. For instance, most coding tasks involve fewer truly parallelizable
    tasks than research".
  - Such systems "use about 15× more tokens than chats".
- *Concept design* ([Meng & Jackson 2025](https://arxiv.org/abs/2508.14511)) (R;
  one case study):
  - Concept generation "almost all completed successfully in a single shot", while
    synchronisations "required some iteration".
  - The fine granularity "made it harder to understand the full context of a
    series of actions at a glance".
  - "We have yet to conduct a systematic comparison".

**Inference.** The gains come from sub-units that can be *verified
independently*, combined with search or revision. They do not come from the
modular *shape* of the code. Parsel's bound says the largest coupled cluster sets
the cost, not the number of parts. This matches Hirschi & Frey's human result
(§3.5) and the stopping signals in §4.6.

### 5.5 Interface and type explicitness

- **Types help where they are normal for the language.** Removing Python type
  annotations "has no significant effect on Codex's pass@1 rate for Python
  (p=0.23)". For TypeScript, "the loss of precise types hurts performance on
  TypeScript (-2.5%; p<0.001)"
  ([Cassano et al. 2023, MultiPL-E](https://arxiv.org/abs/2208.08227)) (X; Codex,
  2022).
- **Constraints enforced during generation help.** Type-constrained decoding
  "reduces compilation errors by more than half and increases functional
  correctness"
  ([Mündler et al. 2025](https://www.sri.inf.ethz.ch/publications/muendler2025typeawareconstraint),
  abstract only) (X).
- **Explicit specifications help weaker models more.** One study calls
  specifications "a capability equalizer, with value inversely proportional to
  model strength" ([Canedo 2026](https://arxiv.org/abs/2608.21747); abstract only;
  single author, small N) (X).
- **Wrong documentation hurts; missing documentation barely matters.**
  "'incorrect' documentation can greatly hinder code understanding, while
  incomplete or missing documentation does not seem to significantly affect an
  LLM's ability to understand code"
  ([Macke & Doyle 2024](https://arxiv.org/abs/2404.03114)) (X).
- **Repository context files do not reliably help.** "providing context files does
  not generally improve task success rates, while increasing inference cost by
  over 20% on average"
  ([Gloaguen et al. 2026](https://arxiv.org/abs/2602.11988), abstract only) (X).
  OpenAI's first-hand report agrees in part: "We tried the 'one big AGENTS.md'
  approach. It failed in predictable ways". They now treat AGENTS.md as "the table
  of contents" (R).

**Grade.** Constraints a machine checks help. Prose documentation helps little
unless it is wrong, and then it hurts. The one study that compared model tiers
directly found the benefit of explicit specification shrinking as models got
stronger. That study has a single author and a small sample.

### 5.6 What agents do to a codebase's structure

- **Complexity rises and persists.** Adopting Cursor produced "a statistically
  significant, large, but transient increase in project-level development
  velocity, along with a substantial and persistent increase in static analysis
  warnings and code complexity". Those increases "are major factors driving
  long-term velocity slowdown"
  ([He et al. 2026](https://arxiv.org/abs/2511.04427)) (M; 806 adopting
  repositories against 1,380 controls).
- **Agents copy what is already there.** "Codex replicates patterns that already
  exist in the repository—even uneven or suboptimal ones. Over time, this
  inevitably leads to drift" (OpenAI) (R).
- **Duplication up, refactoring down**
  ([GitClear 2025](https://www.gitclear.com/ai_assistant_code_quality_2025_research))
  (M). The source is a vendor, and it attributes the change to AI by time trend
  only.
  - Copy-pasted code rose "from 8.3% to 12.3%".
  - Moved (refactored) lines fell "from 25% of changed lines in 2021, to less than
    10% in 2024".
- **A randomised trial found no downstream difference.** "no significant
  differences in subsequent evolution with respect to completion time or code
  quality" ([Borg et al. 2025](https://arxiv.org/abs/2507.00788), abstract only)
  (X; 151 participants; some authors are from a code-quality vendor).
- **Survey data ties AI gains to loose coupling.** "Teams working in loosely
  coupled architectures with fast feedback loops see gains, while those
  constrained by tightly coupled systems and slow processes see little or no
  benefit". Also, "AI adoption does continue to have a negative relationship with
  software delivery stability"
  ([Harvey & DeBellis 2025, DORA](https://cloud.google.com/blog/products/ai-machine-learning/announcing-the-2025-dora-report))
  (M; survey; correlational).
- **One team mitigates by enforcing architecture mechanically** (OpenAI) (R).
  - "Each business domain is divided into a fixed set of layers, with strictly
    validated dependency directions".
  - "These constraints are enforced mechanically via custom linters and
    structural tests". File size limits are among the rules enforced "with custom
    lints".
  - What they do not yet know: "how architectural coherence evolves over years in
    a fully agent-generated system".

### 5.7 "Even more than traditional engineering": the comparison

**Evidence for the comparative claim:**
- OpenAI (R): strict layering is "the kind of architecture you usually postpone
  until you have hundreds of engineers. With coding agents, it's an early
  prerequisite: the constraints are what allows speed without decay or
  architectural drift."
- DORA 2025 (M, correlational): AI gains concentrate in loosely coupled
  architectures.
- METR's randomised trial
  ([Becker et al. 2025](https://arxiv.org/abs/2507.09089)) (X):
  - With AI, experienced open-source developers took longer: "allowing AI actually
    increases completion time by 19%".
  - Before the study they had forecast a 24% reduction. Afterwards they still
    estimated a 20% reduction.
  - The factors judged likely to contribute include "Large and complex
    repositories" and "Implicit repository context". That attribution is
    qualitative.
- Stripe and Spotify (R): agents do well with few constraints and small changes.
- Cursor and the C compiler (R): parallel agents need separable work.

**Evidence that complicates it:**
- **Stronger models benefit less from structure.** This holds in ClassEval
  (whole-class generation was best for the strongest models), the code-health
  study (no effect for Sonnet 4.5) and the specification study (value "inversely
  proportional to model strength").
- **But the gap between frontier and smaller models widens as changes spread**:
  "widens dramatically beyond 3 files" (SWE-bench Pro).
- **Humans also pay for every unit they touch.** Prechelt measured 6.9 minutes
  per method investigated, distributed work items took about 2.5 times as long,
  and delocalisation hurts comprehension (§1.5, §4.4).
- **Modular form alone did not help** (Kang et al.).
- **No study applies the same restructuring and measures its effect on humans
  and on agents.**

**Grade: part (d) remains a hypothesis.**

**Inference.** The evidence fits the reading "structure compensates for
capability". Structure helps weaker models most, and it helps every model when a
change would otherwise spread. If that is right, the comparison between agents and
humans should be made per unit of change spread, not per module.

### 5.8 Premise audit of human-era arguments

This table applies the human's lens (§ *Scope and confidence*). It adds analysis
and discounts nothing. The agent properties it relies on are these:
- **Bounded, degrading context.** "From the agent's point of view, anything it
  can't access in-context while running effectively doesn't exist" (OpenAI) (R).
  Long-context degradation is documented in adjacent, non-code benchmarks.
- **Sensitivity to change spread** (§5.2).
- **Cheap drafting of code and prose**, shown for code by the velocity jump in He
  et al. 2026.
- **Replicating existing patterns and under-reusing existing code** (OpenAI;
  SWE-bench).
- **Sensitivity to structure falls as model strength rises** (§5.4–§5.5).
- **Parallel agents need separable work** (§4.4).
- **Familiar idioms are easier**: "Technologies often described as 'boring' tend
  to be easier for agents to model" (OpenAI) (R).

| Human-era argument | Premise about people | Agent property that bears on it | Likely shift | Status |
|---|---|---|---|---|
| Keep a module within what a person can master, e.g. "about 30 statements is the upper limit of what can be mastered on the first reading" (Stevens, Myers & Constantine), or Hatton's short-term-memory "cache" | Limited human working memory | Bounded, degrading context | The limit becomes a matter of context, not a fixed size; isolation matters more than smallness | Hypothesis (adjacent evidence) |
| Scattering code across units costs understanding (Letovsky & Soloway; Dunsmore; navigation takes 35% of time) | Humans read and navigate by eye | Tool-mediated navigation; sensitivity to change spread | Over-decomposition probably costs agents too, and possibly more | Hypothesis, consistent with §5.2 |
| Interface specifications for a family can cost more than a whole program (Parnas 1976) | Writing specifications is expensive | Cheap drafting | Explicit interface specifications pay off earlier; checking them remains the cost | Hypothesis |
| YAGNI: code is easy to change, so defer boundaries (Fowler) | People who know the code can refactor cheaply | Sensitivity to change spread; pattern replication | Fix the boundaries that contain likely changes earlier; still refuse speculative features | Hypothesis; first-hand support (OpenAI) |
| Tolerate duplication until the right abstraction is clear (Metz; Muratori) | A person notices duplicates and pays for a wrong abstraction | Duplication and replication of existing patterns | Duplication spreads faster, so consolidation passes become necessary; wrong abstractions get copied too | Partial evidence (GitClear, a vendor; SWE-bench) and hypothesis |
| Split deployments along team lines (Conway; Istio's "disparate teams"; team autonomy) | Human team communication | Parallel agents need separable work | Fewer reasons to split *deployments*; more reasons to isolate *logically* | Hypothesis; first-hand support |
| Pull complexity down, versus leave it to the client (Ousterhout, versus Gabriel and Lampson) | The number of human callers | Agent callers that under-reuse code | Each avoidable obligation on callers becomes a repeated failure point, which favours pulling complexity down | Hypothesis |
| Refactoring is costly and risky: developers "perceive that refactoring involves substantial cost and risks" (Kim et al. 2014) | Human effort and caution | Cheap drafting; sensitivity to change spread | Local moves become cheap; cross-file moves stay risky and need staging or refactoring engines | Partial evidence (RefactorBench and Liu et al., abstracts only) |
| Hide information and publish only stable assumptions (Parnas) | No person can know everything | Bounded context; replication of whatever is observed | Hiding keeps an agent's context small, but agents will depend on observed behaviour (Hyrum), so contracts must say what not to rely on | Hypothesis |
| Prefer the familiar (Hickey's "easy" versus "simple") | Human familiarity | Familiar idioms are easier | Familiar structures are cheap for agents; unusual ones must be explained at the interface | First-hand report (OpenAI) and hypothesis |
| The best decomposition depends on the maintainer's skill (Arisholm & Sjøberg) | Human skill varies | Sensitivity to structure depends on model strength | The best decomposition may depend on model strength; re-evaluate with each model generation | Each side documented separately; the transfer is a hypothesis |
| Performance and distribution costs (Waldo; Kanev; Muratori) | None | None | Unchanged | Established |
| Coordination theorems (CALM, invariant confluence, commutativity) | None | None | Unchanged; the most portable guidance | T |

## 6. The corpus's current guidance, assessed as prior work

*Consumer: the method design, which must integrate with these skills. Each skill
is judged against the same questions as the literature. None is treated as a
baseline or as a source of answers.*

**`codebase-design`** (`plugins/linkuistics/skills/codebase-design`). The skill
judges one module's interface and guides restructuring of coupled code. It works
module by module, with a "design it twice" step. It is not a process for
iterating a design, and it does not address system scale. Its sources are three
authors, Ousterhout, Hickey and Feathers, all at evidence level A. Its provenance
record labels its own synthesis as synthesis.

The literature supports these parts of the skill:
- **Its definition of an interface** is broad: "everything a caller must know to
  use a module correctly: signatures, invariants, ordering, failures, required
  configuration, ownership, and relevant performance or consistency guarantees".
  That matches Meyer and Parnas. It also covers Lampson's point that clients
  depend on costs nobody documented.
- **"File, method, and service counts decide neither depth nor simplicity."** The
  size record in §1.5 supports this.
- **It records caller burden and internal entanglement separately.** That is
  where Ousterhout and Martin placed their disagreement: "we disagree on the
  relative weighting of those two values".
- **Each worked example includes a "Counterexample and verification" step.** A
  catalogue entry needs exactly that shape (§7).
- **Its "decomposition by execution phase" diagnostic** matches Parnas's warning
  against decomposing by flowchart steps. Its "error condition callers need not
  handle" example is Ousterhout's define-errors-out move, with a counterexample
  attached.

Measured against §1–§5, the skill has these gaps:
1. **Dependency structure.** It says nothing about the uses relation, cycles,
   levelization or stability (§1.2).
2. **Invariant ownership as a boundary criterion, and the coordination
   theorems** (§1.3). These are the guidance that transfers best to agents (§5.8).
3. **A catalogue of moves by kind.** It has a few moves, but no split into
   redraw, enabling, re-conception, requirement and inverse. It does not say that
   enabling moves come first. It has no requirement moves (§2, §3.2).
4. **Over-decomposition at system scale**: the costs of process and network
   boundaries, distributed monoliths, and coordination burden (§4).
5. **The empirical record on size and comprehension, and the stopping signals of
   §4.6.**
6. **Change history as evidence of coupling** (co-change; §1.1).
7. **Agent evidence** (§5). The skill says only that it "adds no required agent
   count".

Its "deletion test" is a labelled local heuristic with no external source. It is
consistent with Beck & Fowler's tests for Lazy Class and Middle Man.

**`simplify-project`.** This skill already contains the practice §3.2 found
necessary for requirement moves: a preservation ledger, plus "If simplification
requires an observable change, put it in a separate ledger and a separate change,
named as compatibility work rather than hidden inside cleanup". Its rule "Prefer
fewer, deeper documents and modules over one giant document or a prettier folder
tree" is a regrouping stance consistent with §1.4. Its dispositions (Keep, Fold,
Move, Delete, Defer) act on artefacts, not on the design. Its migration content
belongs to `existing-system-recomposition`.

**Grove's slicing rules** (the spine's decomposition procedure, and
`grove-planning`). These rules decompose *work*, not designs, but their criterion
is the same.
- "The test is independence — can this leaf's work be demoed or verified on its
  own, without waiting on a sibling?"
- "Changes that cannot independently leave the product working stay in the same
  increment even when their code edits lie in different modules."

The second rule groups by whether a piece can be verified on its own, not by
where its code lives. Parsel's gains depend on the same property (§5.4). The rule
of expanding, then migrating, then contracting for wide refactors belongs to
`existing-system-recomposition`.

**`model-led-development`.** Cross-link only, to `compositional-reasoning`.

**Inference.** The corpus already has module-level interface judgement and a
ledger for behaviour changes. It lacks a catalogue of design changes, the
criteria for invariants and coordination, the evidence on system-scale failure,
and the agent evidence. The new method should add these rather than replace what
exists. All four skills are plain prose with nothing to uninstall (§8).

## 7. Candidate design transformations

*Consumer: the strategy catalogue. Each row is raw material, not a catalogue
entry.*

How to read the table:
- **Kind** is one of the five kinds in §2.1: redraw, enabling, re-conception,
  requirement or inverse.
- **Evidence** uses the letters defined in *Scope and confidence*. Full citations
  are in §1–§5.
- **"none stated"** means no source read here gives one. It does not mean the
  move has no costs or failure cases. §2.1 explains why enabling moves come
  before the redraws they enable.

### 7.1 Responsibility and knowledge

| # | Move *(kind)* | Entanglement addressed | Design change | Resulting contract | Costs | Fails when / counterexample | Evidence (sources) |
|---|---|---|---|---|---|---|---|
| 1 | Hide a decision likely to change *(re-conception)* | Several modules share a representation or algorithm that may change | One module owns the decision and every access to it | Clients rely only on specified behaviour; the owner guards the representation invariants | Call overhead; the cost of forecasting change. Up to about 25 modules inspection "may suffice"; with hundreds the A-7E team needed a module guide | Changes of algorithm or function scatter (Garlan & Shaw); change nobody anticipated; leaks of performance characteristics (Kiczales) | A, R, T (Parnas 1972; Parnas, Clements & Weiss 1985; Sullivan et al. 2001) |
| 2 | Split a responsibility *(redraw)* | One unit changes in different ways for different reasons (divergent change) | Divide it so the parts "can be modified independently" | Each part changes for one kind of reason | More units and interfaces | The parts were not truly independent; the need is often seen only late ("after you've added a few databases") | A (SEI 2007; Beck & Fowler 1999; Martin 2014) |
| 3 | Move a decision into its scope of control *(redraw)* | Flags returned to callers; the same decision made in several places | Move the decision up, or place the affected modules under the module that decides | Callers stop interpreting flags | A reshaped call hierarchy | none stated | A (Stevens, Myers & Constantine 1974) |
| 4 | Build the powerful mechanism on the simpler one *(re-conception)* | One component fuses two functions, such as synchronisation and message passing | Provide the simple mechanism, and build the powerful one on top of it | The simple mechanism can be used alone | An extra layer | Performance-critical fusions | R (Parnas 1979) |
| 5 | Separate policy from mechanism *(re-conception)* | Policy choices built into a mechanism | The mechanism exposes what can be done; the policy decides what should be done | Policies can be replaced | Performance; policy that arbitrates resources stays in the mechanism | L4 could never export its scheduling policy | R (Levin et al. 1975, abstract; Lampson 2020; Heiser & Elphinstone 2016) |
| 6 | Place a function at the end points *(re-conception)* | A lower layer implements a function only the end points can complete | The end points own correctness; lower layers are best-effort | The end points carry the obligation | Duplicated checking | A low-level version is justified "only as performance enhancements" | A (Saltzer, Reed & Clark 1984) |

### 7.2 Enabling moves

| # | Move *(kind)* | Entanglement addressed | Design change | Resulting contract | Costs | Fails when / counterexample | Evidence (sources) |
|---|---|---|---|---|---|---|---|
| 7 | Remove local-state obstacles *(enabling)* | Temporaries and parameters thread through the code to be split | Replace Temp with Query; Introduce Parameter Object; Preserve Whole Object; Replace Method with Method Object | Each part declares its inputs | Long parameter lists; "tramp data"; recomputation | none stated | A (Beck & Fowler 1999; Fowler 2015) |
| 8 | Pass shared fields explicitly *(enabling)* | Methods bound for different classes share an instance variable | Pass the value as a parameter, or inject it through the constructor | No hidden sequencing through fields | More parameters | Martin's `PrimeGenerator3` keeps shared static fields: the opposite choice | A/R (Johnson & Foote 1988; Sudbery 2020) |
| 9 | Lift side effects out before extracting *(enabling)* | A side-effecting call sits inside logic to be extracted | Make the call separately and pass its result in as data | The extracted part is pure | The caller orchestrates; all data must be gathered up front | Performance may force a lazy value | R/A (Sudbery 2020; Seemann) |
| 10 | Make ownership exclusive *(enabling)* | A component is shared by several owners | Make each component exclusive to one owner | Behaviour-preserving moves become possible | Copies, and keeping them in sync | Data with genuinely several owners (Megastore's blogs) | T (Opdyke 1992) |
| 11 | Remove representation exposure *(enabling)* | Clients hold references into internals | Private fields, defensive copies, immutable values | Invariants can be checked locally | Copying | none stated | A (MIT 6.005; Fowler 2016) |
| 12 | Invert a dependency *(enabling)* | High-level policy depends on low-level detail | Both depend on an abstraction owned by the user | Details can be replaced | Extra interfaces | Speculative when nothing actually varies | A (Martin 1996) |
| 13 | Break a cycle with a new package *(enabling)* | A cycle between packages | Extract what both depend on into a new package | An acyclic dependency graph | More packages; the structure keeps shifting ("jitter") | none stated | A (Martin 2000) |
| 14 | Sandwich *(enabling)* | Two programs would each benefit from using the other | Slice one program into two | A loop-free uses relation, in which each level is a usable subset | More levels | none stated | R (Parnas 1979) |
| 15 | Levelize *(enabling)* | Cyclic physical dependencies | Escalation, demotion, opaque pointers, dumb data, redundancy, callbacks, manager class, factoring | Lower levels can be tested without the higher ones | Runtime overhead of insulation; callbacks are a "last resort" (per secondary notes) | Windows tolerated "benign dependency cycles within a layer" | A; M (Lakos, table of contents only; Kim et al. 2014) |

### 7.3 Representation

| # | Move *(kind)* | Entanglement addressed | Design change | Resulting contract | Costs | Fails when / counterexample | Evidence (sources) |
|---|---|---|---|---|---|---|---|
| 16 | Parse, don't validate *(re-conception)* | Validation scattered across consumers ("shotgun parsing") | Parse at the boundary into a type that cannot hold invalid input | Downstream code needs no re-checks | Refactoring effort; depends on the type system | When making illegal states unrepresentable is "impractical" | A (King 2019) |
| 17 | Make illegal states unrepresentable *(re-conception)* | State flags with optional fields and implicit consistency rules | A variant per state, each carrying its own fields | Invalid combinations cannot be built | Depends on the type system | none stated | A/R (Minsky 2011) |
| 18 | Use immutable values *(re-conception)* | Aliasing bugs | Make value objects immutable | No aliasing | Copying and allocation | Resource limits | A (Fowler 2016) |
| 19 | Separate essential from accidental state *(re-conception)* | Caches and derived state mixed in with essential state | Keep essential state minimal and derive the rest | Logic free of "contamination" | Needs infrastructure that has "not in any way been proven in practice" | none stated | A (Moseley & Marks 2006) |
| 20 | Split Phase *(re-conception)* | One computation interleaves two concerns | Phase 1 builds an intermediate structure that phase 2 consumes | Each phase can be tested alone; the intermediate format is the contract | An extra structure and pass; the format must evolve with both phases | No counterexample found (a silence) | A/R (Fowler 2015, 2018) |

### 7.4 Algorithms and operations

| # | Move *(kind)* | Entanglement addressed | Design change | Resulting contract | Costs | Fails when / counterexample | Evidence (sources) |
|---|---|---|---|---|---|---|---|
| 21 | Rewrite overwrites as commuting deltas *(re-conception)* | Concurrent writes to shared state need coordination | Express operations as commuting deltas, such as debits and credits | Replicas can apply operations in any order | The domain's semantics must allow it | Operations that cannot commute stay coordinated | A; X (Helland & Campbell 2009; Li et al. 2012) |
| 22 | Split into generator and shadow operations *(re-conception)* | Operations that read and then write | A side-effect-free generator plus a commuting shadow operation | Only "red" operations coordinate | About a week for three applications | 2 of 29 TPC-W operations stayed red | X (Li et al. 2012) |
| 23 | Reformulate so state only grows *(re-conception)* | Deletes and overwrites need ordering | Record deletions as a growing set; coordinate once, at a late point | Coordination "once per session (at checkout)" | Tombstones and extra metadata | "Strictly monotonic programs are rare in practice" | T; A (Hellerstein & Alvaro 2020; Alvaro et al. 2011) |
| 24 | Use associative, commutative combiners *(re-conception)* | Aggregation that depends on order | Require combiners to be "commutative and associative" | The computation can be partitioned | Restricts which algorithms fit; side effects must be "atomic and idempotent" | none stated | R (Dean & Ghemawat 2004) |
| 25 | Decompose a compound operation *(re-conception)* | A compound operation forces sub-effects the caller does not need | Split it into the effects callers actually need (`posix_spawn`; `stat` with chosen fields) | The caller names what it needs | Callers must know what they need | none stated | T+M (Clements et al. 2013) |
| 26 | Replace polymorphic dispatch with a switch or table *(inverse / re-conception)* | Performance-critical dispatch where variants share a formula | A switch, then a lookup table | Variants must share the formula | Adding an irregular variant | Untested for variants that do not share a formula | X, one benchmark (Muratori 2023) |

### 7.5 State ownership and invariants

| # | Move *(kind)* | Entanglement addressed | Design change | Resulting contract | Costs | Fails when / counterexample | Evidence (sources) |
|---|---|---|---|---|---|---|---|
| 27 | One consistency unit per invariant *(re-conception)* | An invariant's data spans a boundary | Group the data by true invariant under one root or key, and keep transactions inside it | Atomic inside the unit; references by ID outside; a capped write rate | Too large serialises unrelated writes; too small forces cross-group operations | Data with no single permanent owner | A; R (Evans 2015; Vernon 2011; Megastore; F1; GitHub; Figma) |
| 28 | Shrink an aggregate to its true invariants *(redraw, after re-identifying the invariants)* | False invariants cause write conflicts | Several aggregates that refer to each other by ID | Rules spanning aggregates are not "up-to-date at all times" | Messaging, timers or background machinery; less convenient for clients | Vernon's part III kept the aggregate whole | A (Vernon 2011) |
| 29 | Single writer *(re-conception)* | Concurrent mutation of shared data | One execution context owns all mutations | Others send requests or read published copies | A throughput ceiling; joins move into the application | none stated | A; R (Thompson 2011; Fowler 2011 on LMAX) |
| 30 | One authoritative log with derived views *(re-conception)* | Dual writes to several stores | Append to a log and build every view from it | Views are eventually consistent, with no read-your-writes | Event versioning, rebuilds and privacy; coupling hidden in the log | "extremely coupled and yet excruciatingly opaque" | M; R; A (Kleppmann 2015; Overeem et al. 2021; Kiehl 2019) |
| 31 | Transactional outbox *(enabling)* | A state change and its message must agree | Write both in one transaction; a relay publishes the message | The message is sent if and only if the transaction commits; consumers must be idempotent | Duplicate delivery | none stated | A (Richardson) |
| 32 | Convergent replicated data types *(re-conception)* | Replicas must coordinate every update | A CRDT with a commuting merge | Replicas converge without synchronisation | Metadata and garbage collection; the merge rule becomes visible to users | Global invariants; graph vertex removal needs synchronisation; merged text can interleave badly | T (Shapiro et al. 2011; Kleppmann et al. 2019) |
| 33 | Split a numeric invariant into shares *(re-conception)* | A global bound, such as stock or a balance | Per-site escrow, reservations or limits | Each site acts locally within its share | Latency when rights move; stranded capacity | Violations remain possible | A; X (Brewer 2012; Balegas et al. 2015) |
| 34 | Classify operation–invariant pairs *(re-conception)* | Every operation coordinated, or none | A table of operations against invariants; coordinate only the pairs that are not confluent | Only flagged operations pay for coordination | Every invariant must be written down; confluence is undecidable in general | An incomplete invariant list is unsafe | T (Brewer 2012; Bailis et al. 2014; Whittaker & Hellerstein 2018) |
| 35 | Saga *(re-conception)* | A long transaction across units | Local transactions with compensations | No isolation; undo is semantic only | Writing compensations; anomalies need countermeasures | Irreversible "real" actions; compensations that fail | A; M, showing sagas are rare in practice (Garcia-Molina & Salem 1987; Gray 1981; Laigner et al. 2021) |
| 36 | Keep coordination *(counter-move)* | Eventual consistency costs developers time | Real or faster distributed transactions | ACID preserved | Commit latency (50–150 ms in F1); two-phase commit blocks if the coordinator fails | none stated | R; T (Spanner 2012; F1 2013; Gray & Lamport 2006) |

### 7.6 Interfaces

| # | Move *(kind)* | Entanglement addressed | Design change | Resulting contract | Costs | Fails when / counterexample | Evidence (sources) |
|---|---|---|---|---|---|---|---|
| 37 | Weaken an over-specified interface *(re-conception)* | The interface promises more than callers need, such as an order or the lowest ID | Specify only what callers need; "Embrace specification non-determinism" | Callers cannot rely on the dropped guarantee | Existing callers must be protected, so offer an opt-in (row 53) | Hyrum's Law: callers depended on it anyway | A; T+M (Parnas 1972; Clements et al. 2013; Bailis et al. 2014) |
| 38 | Define errors out of existence *(re-conception)* | Every caller handles the same error | Widen the specification so the case becomes normal | Fewer error paths for callers | The module absorbs the work | Callers that must distinguish outcomes, such as billing | A (Ousterhout 2015; `codebase-design` example) |
| 39 | Renegotiate a demanding contract *(re-conception)* | Every client performs the same "Special Treatment" before a call | A tolerant precondition, with each condition checked by exactly one party | One owner per condition | none stated | Meyer treats demanding versus tolerant as a design choice | A/R (Meyer 1992) |
| 40 | Separate query from modifier *(redraw)* | One call both answers and changes state | Split it into a pure query and a command | Queries can be repeated freely | An extra call | Fowler breaks the rule "to get my pop" | A (Meyer; Fowler 2005) |
| 41 | Pass the steps as a block (execute-around) *(re-conception)* | Helpers share an implicit resource-cleanup duty | One function owns the guarantee; callers pass in the steps | The guarantee lives in one place | Needs closures or equivalent | none stated | A/R (Beck 2025) |
| 42 | Open the implementation *(re-conception)* | Clients code around a hidden strategy | A second interface that controls the strategy | Clients can tune the strategy | Clients may be "uninformed or wrong" | none stated | A/R (Kiczales 1992, 1997) |
| 43 | Put distribution in the interface *(re-conception)* | A remote call pretends to be local | Unknown outcomes, idempotency keys and retries become part of the contract | Callers handle three outcomes; services deduplicate | Storing keys; restructured code (Airbnb split calls into three phases) | none stated | A; R (Waldo et al. 1994; AWS; Stripe; Airbnb) |
| 44 | Coarse remote facade *(redraw)* | Chatty fine-grained remote calls | A batch-oriented facade | Fewer round trips | "awkward to use" | none stated | A (Lewis & Fowler 2014; Core J2EE Patterns) |

### 7.7 Coordination

| # | Move *(kind)* | Entanglement addressed | Design change | Resulting contract | Costs | Fails when / counterexample | Evidence (sources) |
|---|---|---|---|---|---|---|---|
| 45 | Separate pure logic from effects *(re-conception)* | Logic entangled with I/O | A pure core with an imperative shell or adapters; sans-I/O | The core can be tested without mocks; the caller owns I/O and timing | "not immediately useful out of the box"; data gathered up front | Where laziness is needed; no failure report found (a silence) | R/A (sans-I/O docs; Bernhardt 2012; Cockburn 2005; Seemann) |
| 46 | Communicating programs via an intermediate stream *(re-conception)* | A structure clash between input and output | Two programs joined by intermediate data, optionally with program inversion | Each program walks one structure | An extra stream, unless inverted | none stated | R/A (Jackson 1975, 2001) |
| 47 | Insert an intermediary: queue, mediator or observer *(re-conception)* | A direct dependency couples timing or identity | Put an intermediary between A and B | A and B no longer depend on each other directly | Dynamic behaviour is harder to reason about; a manager can cost more than 5% of CPU | "If you often need to think about both sides … don't use the Observer pattern" | A; R (SEI 2007; Nystrom 2014; Mick West 2007) |
| 48 | Coordinate at one late point *(re-conception)* | Coordination on every operation | Accumulate monotonically; coordinate once (checkout, commit, seal) | Readers may see anomalies until that point | Tombstones; partition keys must be known up front | none stated | T; X; R (Alvaro et al. 2011; Bailis et al. 2014; Alvaro et al. 2014) |
| 49 | Explicit orchestration instead of choreography *(re-conception)* | A flow spread across event handlers | A dedicated coordinator sends commands | The flow is visible in one place | A new central component | Advice comes only from a vendor | A (Rücker & Schimak 2017; Fowler 2017) |
| 50 | Compose by explicit precedence *(re-conception)* | Independently specified features interact | State the precedence in the composition | Interactions are classified as wanted or unwanted | Interactions are "inevitable" | none stated | R (Jackson 2000; Zave 2009) |

### 7.8 Requirement moves

| # | Move *(kind)* | Entanglement addressed | Design change | Resulting contract | Costs | Fails when / counterexample | Evidence (sources) |
|---|---|---|---|---|---|---|---|
| 51 | Restate a requirement in observable terms *(requirement)* | The requirement refers to phenomena the machine cannot observe, or to the future | A defined estimate, plus new explicit requirements | A specification over shared phenomena, with the domain assumption stated | The requirement fails when the assumption does | none stated | A; T (Zave & Jackson 1997; Letier & van Lamsweerde 2002) |
| 52 | Weaken a goal and propagate *(requirement)* | An obstacle obstructs a goal | Weaken the goal; strengthen its siblings; weaken its parent | The change is explicit in the goal graph | A weaker guarantee | none stated | T/A (van Lamsweerde & Letier 2000) |
| 53 | Offer a weaker interface as an opt-in *(requirement)* | A strong guarantee blocks a scalable implementation | Add a weaker opt-in variant (`O_ANYFD`) | Existing callers are unchanged | Two variants to maintain | none stated | T+M (Clements et al. 2013) |
| 54 | Name the anomaly *(requirement)* | Availability requires weaker semantics | Accept a named anomaly, such as deleted items resurfacing | Applications "explicitly acknowledge the possibility of multiple versions" | A user-visible anomaly | none stated | R (DeCandia et al. 2007) |
| 55 | Bounded risk plus compensation *(requirement)* | An invariant must hold even during partitions | Cap the exposure (a limit k); audit; compensate | Violations are bounded and repaired | Compensation processes | none stated | A (Brewer 2012; Helland & Campbell 2009) |
| 56 | Introduce a domain concept for a race *(requirement)* | A technical race hides a business rule | A new concept (a refund) and a timed process | Commands have "no reason to fail" | The business must change its rules | none stated | A (Dahan 2010) |

### 7.9 Inverse moves: regrouping

| # | Move *(kind)* | Entanglement addressed | Design change | Resulting contract | Costs | Fails when / counterexample | Evidence (sources) |
|---|---|---|---|---|---|---|---|
| 57 | Inline a function *(inverse)* | A single call site; hidden sequencing and mutation | Paste the body into its caller | State changes are visible in one place | A lost name; possible conflict with other modularity rules | Functions with several callers | R (Carmack 2007) |
| 58 | Inline Class, Collapse Hierarchy, Remove Middle Man *(inverse)* | Shotgun surgery; lazy or speculative classes; delegation | Merge the units | One change in one place | "a small dose of divergent change" | Palomba et al. expect removing a middle man to "increase the change-proneness of classes"; they did not measure it | A; M (Beck & Fowler 1999; Palomba et al. 2018) |
| 59 | Inline the wrong abstraction *(inverse)* | Parameters and conditionals pile up in a shared abstraction | Inline it back into every caller; re-extract later | Duplication is tolerated for now | Duplication breeds copy-paste bugs (Carmack) | none stated | R/A (Metz 2016) |
| 60 | One pile, as an interim step *(inverse)* | Code split in a way that hinders understanding | Inline everything, then find the real seam | Concerns are mixed for a while | none stated | none stated | A/R (Beck 2022, 2025) |
| 61 | Merge services or pack them into one process *(inverse)* | Lock-step releases; per-unit overhead; data shipped between stages | Merge the deployables but keep the modules | Calls become in-process | Lost fault isolation; dependency upgrades affect everything | Parts that need different isolation or resource profiles | R (Segment 2018; Prime Video 2023; Istio 2020) |
| 62 | Regroup services into domains behind gateways *(inverse, partial)* | Features span many services and teams | Group services into domains, each with a single gateway | The gateway is the only entry point | A new layer; Uber advises small organisations against it | none stated | R (Uber 2020) |
| 63 | Collapse layers in the implementation *(inverse)* | Layer boundaries cost performance | Fuse the layers (integrated layer processing, fast paths, QUIC), keeping the layered form as the specification | The same behaviour with fewer boundary crossings | More engineering work (Ensemble); more CPU (QUIC) | Gains are smaller than claimed (Braun & Diot) | X/M; R (Clark & Tennenhouse 1990; Braun & Diot 1995; Liu et al. 1999; Langley et al. 2017) |
| 64 | Stop exporting a policy whose boundary costs too much *(inverse)* | Policy at user level is too costly | Keep the policy in the kernel | none stated | Policy-freedom is lost | none stated | R, 20 years (Heiser & Elphinstone 2016) |

## 8. Walk-away checks

For each decomposition style and its tooling, the check asks what is still
legible once the tool, framework or advocate is gone. The answer shows where a
style keeps its boundary knowledge. A style that keeps it in legible code and
prose can be borrowed. A style whose boundaries exist only while a tool enforces
them cannot, or can be borrowed only together with the tool.

| Style or tool | With the tool gone | Verdict |
|---|---|---|
| Information hiding with a module guide (A-7E) | Everything: the module guide and interface specifications are prose, and each secret is written down | **Full** |
| Design by contract | Contracts remain in the source as assertions or comments, readable even when nothing checks them at run time | **Full for reading, lost for checking** |
| Program families and SCV / FAST analysis | Documents listing commonalities, variabilities, ranges and binding times | **Full** |
| Problem frames; Zave & Jackson requirements | Problem diagrams and descriptions, with domain assumptions stated separately | **Full** |
| Concept design | Concept specifications and synchronisations are prose or ordinary code | **Full** |
| Hexagonal architecture, functional core, sans-I/O | Ports are ordinary interfaces and the core is ordinary code; there is nothing to uninstall | **Full** |
| DDD aggregates and context maps | Aggregates are legible in code. The context map survives only if someone drew it and kept it. | **Full for aggregates; context maps often lost** |
| Dependency and levelization rules enforced by tools (Martin's metrics, Lakos's levels, Windows 7 layer numbers, OpenAI's structural linters) | The rules are legible if written down, as the layer numbers were, but enforcement is gone. Drift resumes: "it is the nature of packages to shift and jitter", and "Codex replicates patterns that already exist" | **Partial: rules survive, enforcement does not** |
| Modular monolith with Packwerk | Package declarations remain legible. Even with the tool, a package with zero violations "may actually crash with name errors when its code is executed" | **Partial, and the boundaries were weaker than declared even with the tool** |
| Microservices | Boundaries are legible as repositories and deployables. The contracts live in runtime behaviour (Hyrum), and without the platform nothing runs. | **Decomposition legible; operation lost** |
| Event sourcing and CQRS | Event schemas are legible. Flows are "not explicit in any program text", and projections and replay need the infrastructure | **Partial** |
| Aspect-oriented programming | Aspect text survives, but a module's full interface "can only be determined once the complete configuration of modules in the system is known". Without the weaver the program does not do what its code says | **Nil for reasoning** |
| Service Weaver (logical monolith) | Components are written against the framework, which is now in maintenance mode | **Nil; depends on the framework** |
| Axiomatic design and DSM tools | Design matrices are legible if exported; the analysis depends on the tool | **Partial** |
| Corpus skills (`codebase-design`, `simplify-project`, Grove slicing) | Plain prose; no artefact depends on the skills | **Full** |

**Inference.** The styles that score Full keep their boundary knowledge in
artefacts people read: interfaces, specifications and guides. Styles that keep it
in a tool, a weaver or a runtime lose it when the tool goes. Agents make the
difference sharper, because "anything it can't access in-context while running
effectively doesn't exist" (OpenAI). A method built for agents should prefer
boundaries that live in the text.

## 9. Claims the trials must test

*Consumer: the evaluation design. Each claim is stated so that a trial could
refute it. Next to each is the agreed evaluation seam it fits.*

1. **Isolation beats size.**
   - *Claim:* for agents and humans alike, success on change tasks depends on
     how far a change spreads and on the largest coupled cluster. It does not
     depend on the number of modules or their mean size.
   - *Test:* two decompositions of the same system, one with small modules and
     high spread, one with larger cohesive modules; run identical change tasks.
   - *Seam:* comparison with the baseline.
2. **Restructure, then re-measure.** This is the central silence in §5.
   - *Claim:* restructuring a fixed codebase with the catalogue's moves improves
     agent success on identical change tasks.
   - *Seams:* changing an entangled design; comparison with the baseline.
3. **"Even more than traditional engineering."**
   - *Claim:* the effect in claim 2 is larger for agents than for human
     developers. It shrinks for stronger models.
   - *Test:* measure with at least two model tiers and with human maintainers.
     Normalise per unit of change spread (§5.7).
   - *Seam:* comparison with the baseline.
4. **Enabling moves come first.**
   - *Claim:* attempts to extract without the enabling moves (shared state,
     implicit parameters, exclusive ownership) produce entangled pieces or fail.
     With the enabling moves done first, extraction succeeds.
   - *Seam:* changing an entangled design.
5. **Redraw alone does not create independence.**
   - *Claim:* redraw-only iterations leave change spread and co-change coupling
     unchanged. Re-conception moves reduce them (Sullivan's "proto-modules").
   - *Seam:* changing an entangled design.
6. **Over-decomposition signals predict failure.**
   - *Claim:* the signals in §4.6 (shallow interfaces, entanglement, shotgun
     surgery, lock-step units) predict higher change spread and lower agent
     success.
   - *Seams:* comparison with the baseline; probing consequential claims.
7. **Invariant placement.**
   - *Claim:* designs in which every invariant has a single owner, and in which
     the operation–invariant table (§1.3) marks the coordinated pairs, have fewer
     cross-unit changes and fewer consistency defects.
   - *Test:* a focused model or code experiment.
   - *Seam:* probing consequential claims.
8. **Requirement moves are explicit.**
   - *Claim:* every requirement move in a trial is recorded in a separate ledger
     and accepted by the human (§3.2). A decomposition that silently drops a
     required behaviour is scored as a failure, not as a simplification.
   - *Seams:* design from a brief; the assessment of model and explanation
     burden.
9. **Decomposition as a design process.**
   - *Claim:* generating from separately specified, separately verified
     components improves correctness over holistic generation for weaker models,
     and may not for the strongest (ClassEval).
   - *Test:* record token cost alongside correctness.
   - *Seams:* design from a brief; comparison with the baseline.
10. **Human inspection cost per unit.**
    - *Claim:* the human's review and explanation effort scales with units
      inspected per change, as in Prechelt's per-method cost. It does not scale
      with total units.
    - *Seam:* the assessment of model and explanation burden.
11. **Assumptions in a brief are movable.**
    - *Claim:* an adversarial review of the brief's "fixed" assumptions, as in
      Heninger's practice, moves a material share of them to the list of changes.
    - *Seam:* design from a brief.
12. **A split pays only past a scale.**
    - *Claim:* coupled clusters of two or three elements are tractable. Cost rises
      steeply beyond that (Hirschi & Frey; Breakpoint's four simultaneous faults;
      Parsel's bound by the largest coupled cluster).
    - *Test:* vary the size of the largest coupled cluster.
    - *Seam:* probing consequential claims.

**Measurement cautions from this survey.**
- **Size confounds most code metrics**, and density-against-size plots create
  artefacts ([El Emam et al. 2001, 2002](https://ieeexplore.ieee.org/document/1000452)).
- **Agent benchmarks have validity problems.** OpenAI stopped reporting SWE-bench
  Verified after finding that "at least 59.4% of the audited problems have flawed
  test cases that reject functionally correct submissions"
  ([OpenAI](https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/)).
- **Developers' perception of speed is unreliable.** In METR's trial, participants
  forecast that AI would cut their time by 24%, and still believed afterwards that
  it had cut it by 20%, while it actually rose by 19%.
- **Human judgement needs a behavioural complement.** The charter includes human
  judgement as evidence. It should sit alongside a behavioural measure of
  whether the change actually got easier.

## 10. Sources that belong to sibling surveys

Recorded here without being surveyed, as the leaf's brief requires.

- **`design-iteration`**:
  - set-based concurrent engineering
    ([Sobek, Ward & Liker 1999](https://sloanreview.mit.edu/article/toyotas-principles-of-setbased-concurrent-engineering/));
  - "A rational design process: how and why to fake it"
    ([Parnas & Clements 1986](https://www.cs.tufts.edu/~nr/cs257/archive/david-parnas/fake-it.pdf));
  - stepwise refinement (Wirth 1971);
  - Questions, Options and Criteria (MacLean et al. 1991);
  - the Mikado method (Ellnestam & Brolund 2014);
  - ADaPT's decomposition as needed ([Prasad et al. 2024](https://arxiv.org/abs/2311.05772)).
- **`existing-system-recomposition`**:
  - Feathers's seams (2004);
  - expand–migrate–contract;
  - Shopify's multi-year Packwerk record;
  - the Windows 7 layering refactoring (Kim et al. 2014);
  - the Mozilla redesign (MacCormack et al. 2006);
  - Uber's regrouping into domains;
  - LLM-driven migration at Airbnb
    ([Covey-Brandt 2025](https://airbnb.tech/infrastructure/accelerating-large-scale-test-migration-with-llms/));
  - RefactoringMirror (Liu et al. 2024).
- **`compositional-reasoning`**:
  - modular reasoning and obliviousness (Kiczales & Mezini 2005; Clifton &
    Leavens 2003);
  - behavioural subtyping (Liskov & Wing 1994);
  - the formal CALM proofs (Ameloot et al.);
  - Gotsman et al. 2016;
  - seL4's verification (Heiser & Elphinstone 2016);
  - DafnyBench and the vericoding benchmark (§5.3).
- **`design-representations`**:
  - design structure matrices (Steward 1981; Eppinger & Browning 2012);
  - problem diagrams (Jackson);
  - feature diagrams (FODA);
  - architectural styles and the four KWIC designs (Garlan & Shaw 1994);
  - DDD context maps;
  - the corpus's `grove-design` guide to visual design discussion.
- **`strategy-catalogues`**:
  - Fowler's catalogue: 66 refactorings, with inverse pairs stated;
  - Gamma et al. and Kerievsky;
  - the SEI tactics;
  - Lakos's techniques;
  - the Taibi anti-pattern taxonomy;
  - Richardson's microservices.io pattern language;
  - Jackson's paired concept moves;
  - Baldwin & Clark's operators;
  - Norvig on pattern dependence on language.
- **`decomposition-evaluation`**:
  - propagation cost (MacCormack et al.);
  - Decoupling Level and hotspot patterns (Mo et al. 2015, 2016);
  - design rule spaces (Xiao et al.);
  - code health (Borg et al.);
  - the size-confounding results;
  - agent-benchmark validity studies (SWE-bench+, PatchDiff, OpenAI's audit);
  - METR's perception gap;
  - Prechelt's per-method cost model.

## 11. Where the sources disagree

*Consumer: the combination step and the method design. The detail is in the
sections cited. The last column says what evidence would settle each dispute, or
records that none exists.*

| Question | One side | The other side | What would settle it |
|---|---|---|---|
| How small should units be? | Small, doing "One Thing" (Martin; Fowler: "Any function more than half-a-dozen lines of code starts to smell") | Deep units; combine entangled methods; inline single-call functions (Ousterhout; Carmack) | Units inspected per change, measured as in claims 1 and 10 (§9). The two authors agree over-decomposition exists (§1.4) |
| Is there an optimum module size? | Yes (Hatton; Withrow; Malaiya & Denton) | An artefact of the analysis, with no threshold (El Emam et al.; Fenton & Neil; Card et al.) | A study that splits modules and measures the result; none exists (§1.5) |
| Design for anticipated change, or YAGNI? | Parnas; Heninger; Prechelt et al. 2001; Boehm's architecture-breakers | Fowler; XP ("the reality is that we still have very little data") | Nothing measured. Both reject speculative features (§3.3) |
| Where should complexity sit? | In the module (Ousterhout) | With the caller or the end points (Gabriel's worse-is-better; Lampson; Saltzer et al.) | Case by case: can the receiving party discharge the obligation? (§3.4) |
| Monolith first? | Yes (Fowler 2015) | No (Tilkov 2015) | Both rest on anecdote (§4.5) |
| Avoid distributed transactions? | Yes (Helland 2007; Richardson) | Keep them (Spanner; F1; [Eldeeb & Bernstein 2016](https://www.microsoft.com/en-us/research/publication/transactions-distributed-actors-cloud-2/), abstract only) | Developer-time cost of eventual consistency against commit latency; F1 reports the former (§2.2) |
| Is compensation enough? | Often (Garcia-Molina & Salem) | No: real actions cannot be undone, and isolation is missing (Gray; [Greenfield et al. 2007](https://arxiv.org/abs/cs/0612113); sagas rare in practice per Laigner et al.) | No study of defects in compensation logic (silences) |
| Event sourcing and CQRS | Young; Fowler 2005, both with caveats | Fowler 2011 ("For most systems CQRS adds risky complexity"); Kiehl; Overeem et al.'s five challenges | Long-term outcome data; only perception studies exist (§4.5) |
| Convergent types or a central authority? | CRDTs converge without synchronisation (Shapiro et al.) | A central server is simpler (Figma); convergence does not ensure usability (Kleppmann et al.) | Depends on the invariants (§1.3) |
| Is microkernel cost inherent? | Yes (Chen & Bershad; Microsoft; Apple) | It comes from implementation (Liedtke; Härtig et al.; Heiser & Elphinstone) | L4's 20 years: cheap for coarse splits; scheduling never exported (§4.2, §4.5) |
| Does integrated layer processing pay? | Up to 50% gain (Clark & Tennenhouse) | 10–20%, and "debatable" (Braun & Diot) | Full-stack measurement favours the smaller figure (§4.2) |
| Does AOP support modular reasoning? | After a global analysis step (Kiczales & Mezini) | It "works against" independent development (Steimann) | No industrial long-term report (§4.5) |
| Is black-box hiding enough? | Parnas; Meyer | "not generally possible" (Kiczales); Hyrum's Law; Lampson's "Don't hide power" | Contracts that also state what callers must not rely on (§5.8) |
| Hierarchy or overlap? | Nearly decomposable hierarchies (Simon) | Semilattices (Alexander); overlapping concerns (Tarr et al.) | Record what the chosen decomposition cannot isolate (§1.6) |
| Is independence universal? | Suh's axioms | Frey; Olewnik & Lewis; Hirschi & Frey's small coupled cases | Scale-dependent: small coupled clusters are tractable (§3.5) |
| Err toward modularity or integration? | Option value favours modularity (Baldwin & Clark) | Integration (Ethiraj & Levinthal, in most search regimes) | Claim 12 (§9) |
| Does mirroring help? | Conway; Cataldo & Herbsleb; Herbsleb & Mockus | Kwan et al.: congruence sometimes lowers build success; Colfer & Baldwin's exceptions | Context-dependent (§4.4) |
| Do code smells matter? | Palomba et al.; Khomh et al. | Sjøberg et al.: not after controlling for size and changes | Size-controlled replication (§1.5) |
| Inheritance depth | Three levels faster (Daly et al.) | Flat better (Cartwright; Harrison et al.) | Resolved by Prechelt et al.: the number of methods inspected matters, not depth (§1.5) |
| Agents: decomposition or modular form? | Parsel, CodeChain and FunCoder gain from decomposition | Modular form "is not a core factor" (Kang et al.); whole-class generation is best for the strongest models (ClassEval) | The gains come from independently verifiable parts (§5.4) |
| Agents: does structure help strong models? | It helps weaker models most (Canedo; code-health study) | The frontier–small gap widens beyond 3 files (SWE-bench Pro) | "Structure compensates for capability", claim 3 (§9) |
| Agents: repository context files | Model providers recommend them; OpenAI keeps a short "table of contents" | "does not generally improve task success rates" (Gloaguen et al.) | Test short maps against long files (§5.5) |
| Agents: effect on maintainability | Complexity rises and persists (He et al.) | No downstream difference (Borg et al. RCT) | Longer horizons, and attribution of code to AI (§5.6) |

## Search silence and limits

Each absence recorded here is a confidence signal. Each one also saves a later
reader from re-running the same fruitless search. The shared search budget ran
out part-way through every pass, so a silence below is weaker than it would
otherwise be.

**Searches that found nothing:**
- **No study restructures a fixed codebase and re-measures agent success on the
  same change tasks.** This is the decisive gap for the human's claim (§5.7), and
  claim 2 in §9 is designed to fill it.
- **No study splits real modules and measures the defects that follow.** Every
  size–defect result is cross-sectional (§1.5).
- **No controlled experiment compares information hiding with decomposition by
  processing steps**, for comprehension or for ease of change. Parnas's own
  comprehension claim is "my subjective judgment".
- **No controlled experiment with professional developers tests how finely to
  split functions.** Tempero et al. used students; Arisholm & Sjøberg studied
  control style at the level of classes.
- **No empirical tests were found of four widely cited rules:** the
  single-responsibility principle, the connascence taxonomy, Parnas's four
  conditions on the uses relation, and Ousterhout's deep-module claim. The
  method-size studies are the only indirect evidence.
- **No first-hand post-mortem of an aggregate drawn too large was found.**
  Vernon's example is fictitious. No quantitative study of revising aggregate or
  event-stream boundaries was found either; the one interview study has N=3.
- **No empirical study of defects in saga or compensation logic was found.**
- **No accessible first-hand post-mortem of event choreography, no industrial
  long-term report on aspect-oriented programming, and no peer-reviewed SOA
  post-mortem were found.**
- **Concept design has been evaluated only by its originators.**
- **No study shows whether designing for anticipated change, or YAGNI, pays off.**
  YAGNI's advocate says "we still have very little data".
- **No study of file-size limits or dependency-direction rules on agent
  correctness was found.** Only a first-hand report (OpenAI) and one pilot exist.
- **No failure report was found for Split Phase, hexagonal architecture,
  functional core / imperative shell, or sans-I/O.** The search budget ran out
  before a dedicated search, so this silence is weak.
- **No study measures how well agents handle partial failure or interactions
  between versions in distributed designs.**

**Inaccessible or not read:**
- *Books*:
  - Baldwin & Clark's *Design Rules* (only the 2001 working paper was read);
  - Gamma et al.'s *Design Patterns*;
  - Lakos's two books (tables of contents only);
  - Ousterhout's *A Philosophy of Software Design* (the public extract has no
    text layer, so lecture notes and the Ousterhout–Martin discussion were used
    instead);
  - Newman's two books;
  - Evans 2003;
  - Kleppmann's *Designing Data-Intensive Applications*;
  - Beck's *Tidy First?* (drafts only);
  - Jackson's *The Essence of Software* (essays and papers used instead);
  - Suh's axiomatic-design books;
  - Weiss & Lai's FAST;
  - Michael Jackson's 1975 *Principles of Program Design* (his 2001 retrospective
    was used instead).
- *Papers*:
  - Hirschi & Frey 2002, known only through its author's lecture slides;
  - Basili & Perricone 1984, known only through secondary accounts;
  - Taenzer et al. 1989 (the yo-yo problem);
  - Harrison et al. 2000;
  - MacCormack et al. 2012 and Colfer & Baldwin 2016, abstracts only;
  - Kiczales 1996 ("Beyond the black box");
  - Gelernter & Carriero 1992;
  - the Hydra policy/mechanism paper, abstract only;
  - Nuseibeh 2001.
- *Posts*: Helland's 2007 blog "Memories, guesses, and apologies"; Manes's 2009
  "SOA is dead" (secondary coverage only); Prime Video's original post, read
  through an archived copy.

**Biases that run through the corpus:**
- *Survivorship.* Adoption surveys and repository mining reach practitioners who
  persisted and projects that survived.
- *Authors with a stake.* Several agent benchmarks come from vendors: SWE-bench
  Pro (Scale AI), SWE-PolyBench (Amazon) and the code-health studies (CodeScene).
  So do the engineering reports from OpenAI, Anthropic, Cursor, Stripe and
  Spotify, the post-mortems from system owners (Istio, Shopify, Segment), and
  Henning's CORBA account; Henning worked for a competing vendor.
- *Ageing agent evidence.* The agent evidence dates from 2023–2026 and is tied to
  particular models. Several results already conflict across model generations,
  and one benchmark has been withdrawn by a major lab.

**Method limits:**
- Quotes passed through a summarising fetch tool, or through `pdftotext` on
  primary PDFs. Load-bearing quotes were re-read against the primary text. That
  check produced two corrections:
  - Parsel's concern about child descriptions had been reported as an observed
    failure; the paper says it "seemed rare".
  - The CALM theorem had been paraphrased; it is quoted in its source's words.
- Items marked "abstract only" rest on the abstract.
- This survey read no output from its sibling survey and made no attempt to align
  with one.

## References given only in short form above

Some sources appear above only as short names, in tables or cross-links. Every
other source is linked where it is cited. Items marked *not read* are named so
that they can be found, not cited as evidence.

- Alvaro, Conway, Hellerstein & Maier (2014). "Blazes: Coordination Analysis for Distributed Programs." <https://arxiv.org/abs/1309.3324>
- Ameloot, Neven & Van den Bussche (2013). "Relational transducers for declarative networking." *JACM*. <https://doi.org/10.1145/2450142.2450151> (not read)
- Beck (2022). "Tidying: One Pile." <https://newsletter.kentbeck.com/p/tidying-one-pile>
- Bernhardt (2012). "Boundaries" (talk) <https://www.destroyallsoftware.com/talks/boundaries>, and "Functional Core, Imperative Shell" (screencast) <https://www.destroyallsoftware.com/screencasts/catalog/functional-core-imperative-shell>; landing pages only
- Chew & Khisti (2019). "Avoiding double payments in a distributed payments system." Airbnb Engineering. <https://medium.com/airbnb-engineering/avoiding-double-payments-in-a-distributed-payments-system-2981f6b070bb>
- Clark & Tennenhouse (1990). "Architectural Considerations for a New Generation of Protocols." SIGCOMM. <https://worrydream.com/refs/Clark_D_1990_-_Architectural_Considerations_for_a_New_Generation_of_Protocols.pdf>
- Clifton & Leavens (2003). "Obliviousness, modular reasoning, and the behavioral subtyping analogy." Iowa State University TR 03-01 (not read)
- Core J2EE Patterns. "Session Facade." <https://www.oracle.com/java/technologies/session-facade.html>
- Dahan (2010). "Race Conditions Don't Exist." <https://udidahan.com/2010/08/31/race-conditions-dont-exist/>
- DeCandia et al. (2007). "Dynamo: Amazon's Highly Available Key-value Store." SOSP. <https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf>
- Ellnestam & Brolund (2014). *The Mikado Method*. Manning (not read)
- Eppinger & Browning (2012). *Design Structure Matrix Methods and Applications*. MIT Press (not read)
- Feathers (2004). *Working Effectively with Legacy Code*. Prentice Hall (cross-link only)
- Fowler (2005). "Event Sourcing." <https://martinfowler.com/eaaDev/EventSourcing.html>; "CommandQuerySeparation." <https://martinfowler.com/bliki/CommandQuerySeparation.html>
- Fowler (2011). "The LMAX Architecture." <https://martinfowler.com/articles/lmax.html>; "CQRS." <https://martinfowler.com/bliki/CQRS.html>
- Fowler (2016). "ValueObject." <https://martinfowler.com/bliki/ValueObject.html>
- Fowler (2018). *Refactoring*, 2nd ed.; online catalogue <https://refactoring.com/catalog/>
- Gamma, Helm, Johnson & Vlissides (1994). *Design Patterns*. Addison-Wesley (not read)
- Gotsman et al. (2016). "'Cause I'm strong enough: reasoning about consistency choices in distributed systems." POPL. <https://doi.org/10.1145/2837614.2837625> (not accessible)
- Gray (1981). "The Transaction Concept: Virtues and Limitations." VLDB. <https://jimgray.azurewebsites.net/papers/theTransactionConcept.pdf>
- Gray & Lamport (2006). "Consensus on Transaction Commit." *ACM TODS* 31(1). <https://www.microsoft.com/en-us/research/uploads/prod/2004/01/twophase-revised.pdf>
- Heiser & Elphinstone (2016). "L4 Microkernels: The Lessons from 20 Years of Research and Deployment." *ACM TOCS* 34(1). <https://trustworthy.systems/publications/nicta_full_text/8988.pdf>
- Jackson, M. A. (1975). *Principles of Program Design*. Academic Press (read through Jackson 2001)
- Kleppmann, Gomes, Mulligan & Beresford (2019). "Interleaving anomalies in collaborative text editors." PaPoC. <https://martin.kleppmann.com/papers/interleaving-papoc19.pdf>
- Kolny (2023). "Scaling up the Prime Video audio/video monitoring service and reducing costs by 90%." Archived copy: <http://web.archive.org/web/2023/https://www.primevideotech.com/video-streaming/scaling-up-the-prime-video-audio-video-monitoring-service-and-reducing-costs-by-90>
- Letier & van Lamsweerde (2002). "Agent-based tactics for goal-oriented requirements elaboration." ICSE. <http://www.cs.ucl.ac.uk/staff/e.letier/publications/icse02.pdf>
- Levin et al. (1975). "Policy/mechanism separation in Hydra." SOSP. <https://doi.org/10.1145/800213.806531> (abstract only)
- Liskov & Wing (1994). "A behavioral notion of subtyping." *ACM TOPLAS* 16(6) (not read)
- MacLean, Young, Bellotti & Moran (1991). "Questions, Options, and Criteria: Elements of Design Space Analysis." *Human–Computer Interaction* 6(3–4). <https://doi.org/10.1207/s15327051hci0603&4_2> (not read)
- MIT 6.005 (2015). "Abstraction Functions & Rep Invariants." <https://web.mit.edu/6.005/www/fa15/classes/13-abstraction-functions-rep-invariants/>
- Mo, Cai, Kazman & Xiao (2015). "Hotspot patterns." WICSA. <https://doi.org/10.1109/WICSA.2015.12>; Mo et al. (2016). "Decoupling level." ICSE. <https://doi.org/10.1145/2884781.2884825> (abstracts only)
- Perez De Rosso & Jackson (2016). "Purposes, concepts, misfits, and a redesign of git." OOPSLA. <https://spderosso.github.io/oopsla16.pdf>
- PatchDiff (2025). <https://arxiv.org/abs/2503.15223>; SWE-bench+ (2024). <https://arxiv.org/abs/2410.06992> (abstracts only)
- Richardson. microservices.io, for example "Transactional outbox" <https://microservices.io/patterns/data/transactional-outbox.html> and "Saga" <https://microservices.io/patterns/data/saga.html>
- Seemann (2017). "Dependency rejection." <https://blog.ploeh.dk/2017/02/02/dependency-rejection/>; (2020) "Impureim sandwich." <https://blog.ploeh.dk/2020/03/02/impureim-sandwich/>
- Steele (2024). "How Figma's databases team lived to tell the scale." <https://www.figma.com/blog/how-figmas-databases-team-lived-to-tell-the-scale/>
- Stevens, Myers & Constantine (1974). "Structured design." *IBM Systems Journal* 13(2). <http://web.archive.org/web/20061209123335/http://www.research.ibm.com/journal/sj/132/ibmsj1302C.pdf>
- Steward (1981). "The design structure system." *IEEE Trans. Engineering Management* 28(3). <https://doi.org/10.1109/TEM.1981.6448589> (abstract only)
- van Lamsweerde & Letier (2000). "Handling obstacles in goal-oriented requirements engineering." *IEEE TSE* 26(10). <http://www.cs.ucl.ac.uk/staff/e.letier/publications/TSE-Obstacles.pdf>
- Weirich (2009). "The Grand Unified Theory of Software Development" (slides). <https://github.com/jimweirich/presentation_connascence>
- West, M. (2007). "Evolve Your Hierarchy." <https://cowboyprogramming.com/2007/01/05/evolve-your-heirachy/>
- Wirth (1971). "Program development by stepwise refinement." *CACM* 14(4) (not read)
- Xiao, Cai & Kazman (2014). "Design rule spaces." ICSE. <https://doi.org/10.1145/2568225.2568241> (not read)
