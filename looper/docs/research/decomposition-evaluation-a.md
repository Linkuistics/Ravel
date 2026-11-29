# Measuring decomposability, and comparing design processes honestly

## Scope and confidence

This survey covers **measurement and comparison methodology**. It asks how
decomposability, and a design process intended to improve it, can be measured
and compared honestly. It covers five questions:

- structural measures, such as coupling, cohesion, dependency, change-coupling
  and complexity measures;
- how to measure reasoning and verification burden, including caller
  obligations;
- how to measure explanation burden: effort, comprehension and fidelity;
- how to compare a design process with a baseline on equivalent inputs;
- how AI-assisted development has been measured, and the limits of those
  instruments.

It is the single survey `decomposition-evaluation-k12` in this grove. It follows
the root brief's research arrangement and carries the brief's standing lens on
AI-assisted development. As its leaf directs, it leans toward **documented
failures of measures**: measures that were adopted and then abandoned, that
correlated with nothing once confounders were controlled, or that were gamed.

**What this survey does not cover.** The substantive evidence these measures
would report belongs to the other surveys. That includes which decompositions
help, how design choices change verification cost, and which views explain a
composition best. Where a sibling's finding appears here, it appears as the
quantity a measure must capture, cited to that sibling.

**Consumer, and where it should read.** The one consumer is **the evaluation
design**, which must fix baselines, case inputs, practical measures and
acceptance criteria before any trial result is judged.

- §8, the candidate measures table: what each measure captures, its cost, its
  validity evidence, how it is gamed, and whether it is automated, measured or
  judged.
- §12, candidate evaluation-design options for baselines, case selection and
  review protocols, stated with their trade-offs rather than as a settled
  design.
- §1–§7 hold the evidence behind the table and the options. §10 holds the
  corpus's own measurement record, the most transferable evidence here.
- §15 lists the silences the trials would be the first to fill.

**Evidence letters.** These are the letters of the earlier surveys in this
grove, so the evaluation design can union them without remapping:

| Letter | Meaning |
|---|---|
| **T** | Theorem or formal model, including a measurement-theory argument |
| **X** | Controlled experiment, including a benchmark ablation |
| **M** | Empirical or observational study, including correlational validation and systematic reviews |
| **R** | First-hand engineering report, post-mortem or experience report |
| **A** | Advocacy, textbook assertion, or argument without reported evidence |

A letter describes the *kind* of evidence, not its quality. Much validation
evidence comes from the authors of the measure, tool or benchmark being
validated, and each such case is marked.

**Labels.**

- **Inference** marks this survey's synthesis across sources. It is never a
  source's claim.
- Under **Agent lens**, **Evidence** marks documented findings about LLM agents,
  and **Hypothesis** marks an adaptation that needs the trials. §11 collects the
  lenses. Human-era evidence remains evidence.

**How the evidence was gathered.**

- Ten delegated web-research passes each covered one cluster:
  - code-level size, complexity, coupling and cohesion measures;
  - architecture, dependency-structure and change-history measures;
  - measures for comparing whole decompositions, including design-time change
    scenarios;
  - reasoning, specification, model and proof burden, and caller obligations;
  - explanation effort, comprehension, fidelity and omission detection;
  - designs for comparing a process with a baseline;
  - human and expert review protocols;
  - instruments relating structure to agent success;
  - the validity, statistics and judging of agent evaluations;
  - metric dysfunction, and measurement programmes adopted and abandoned.
- Each pass returned verbatim quotations with locators, an access mark and a proposed
  letter. It saved the extracted source text and wrote its register as it went.
- The registers hold 370 entries: 151 M, 110 X, 58 A, 37 R and 14 T by proposed
  letter. Some sources were entered by two passes, each for its own question. The
  registers and saved texts are working material and are not part of the repository.
  §16 lists every source this survey cites.
- Texts that earlier sessions of this grove had already extracted were re-read from
  that copy, not fetched again. One of them, Aspinall & Kaliszyk 2016, had been
  extracted in an earlier session through a logged-in browser, a practice later
  stopped. It is cited here from that copy.
- A usage limit stopped all ten passes part-way. They were resumed with their context
  intact and a cap on new entries, so nothing already gathered was lost. The cap left
  some planned searches unrun; §15.3 lists them apart from genuine silences.
- No pass read repository files, used a browser, or got past a bot wall, login or
  paywall. This survey read the corpus's own records itself (§10).
- A mechanical check matched every quotation against the saved source texts and the
  repository. A deliberately false control phrase had to fail, and did. A quotation
  altered by one word also had to fail, and did. Two-column extractions were checked
  against mechanical column-split copies, which change reading order and never words.
  A second listing tied each quotation to the source file that contains it, so that
  attribution could be checked as well as wording.
- Final letters, every **Inference** label and all synthesis are this survey's.

**What limits confidence.**

- Much of the validity evidence for architecture measures and vendor scores comes from
  their inventors or vendors (§1.5, §1.6, §1.4).
- Several load-bearing results come from other fields and transfer by analogy:
  medicine, psychotherapy, education and peer review (§15.5).
- The agent-measurement literature is from 2023 to 2026. Much of it is preprints or
  blog posts, and three pages were read from archived copies (§15.2).
- The cap on resumed passes left gaps, listed in §15.3.
- The trials will run where the evidence says only large effects are visible: few
  cases, one expert reviewer, stochastic agent runs (§4.4, §12.6).
- The corpus's own record is first-hand, but from one operator, one repository and one
  period (§10.4).

## Findings at a glance

1. **Size confounds almost every structural measure.** With size controlled, most
   object-oriented metrics lost their relation to faults, code smells to effort, and
   test coverage to effectiveness. How to control size is itself disputed, and
   conclusions flip with the method (§1.1).
2. **Many measures reward module counts or superficial splits by construction.**
   Per-unit complexity thresholds, clustering objectives, cheap-join similarity scores,
   Decoupling Level and a vendor's penalty on large files all rise when modules
   multiply. Their normalised forms can reward the opposite extreme (§1.8, §1.10).
3. **Architecture measures and vendor scores rest mostly on their inventors'
   validation.** The independent checks found size or weak relations. One scalar stayed
   put through a refactoring that removed more than half the files, and a patent defines
   more, smaller modules as better maintainability (§1.4–§1.6).
4. **Change at design time is poorly predicted.** One measured check found 5 of 56 later
   changes foreseen, and the change stream depends on the design chosen. Replaying real
   history against a candidate boundary is feasible, but no study has compared
   alternative decompositions that way (§1.9).
5. **Verification burden has four referents, and one number hides which is meant.**
   Proof size tracked effort at one organisation, yet its own authors call it a poor
   measure. Change cost follows invariants, not code. Checker cost compares only at
   matched assurance and a stated bound, and "it verifies" is gameable (§2).
6. **Caller-obligation counts are proxies.** Silent failure lowers them, and explicit
   obligations can raise the real burden. Failed-call telemetry is the only
   measured-in-use instrument, and it transfers to agents' tool calls (§2.6).
7. **Explanations need reference-based checks.** Comprehension is measurable only by
   proxy, and self-ratings do not track performance. Explaining lowers felt
   understanding. Stated machine reasoning often misrepresents its cause, and unfaithful
   accounts are longer. Omissions are detectable only against a reference (§3).
8. **Comparisons of processes are fragile.** Inventors evaluate their own tools, the
   research group predicts results, historical controls inflate benefit, weak baselines
   manufacture progress, and the comparator can flip the conclusion. Small-n designs
   see only large effects, and random seeds alone can produce significant differences
   (§4).
9. **One expert is a noisy instrument.** Two blinded reviewers correlated at 0.38.
   Reviewers deny order effects that change what they find, blinding leaks, a displayed
   number anchors ratings, and reviewers keep what an LLM flags (§5).
10. **Agent measurement is young and brittle.** Human-calibrated structure scores
    explained little of agent success once confounds were removed, and the size of the
    required change dominated. Benchmark ground truth failed at every layer, LLM judges
    are task-dependent and weak on explanations, and cheating is measurable (§6).
11. **Measures diverge from goals under optimisation**, in theory and in the field.
    Measures that survive in industry are those people act on. The popular claim that
    four in five metrics programmes fail has no primary data (§7).
12. **The corpus's own evaluations had already learned most of these lessons.** They
    measured artefacts, never decomposability, and recorded no spend (§10).
13. **The measures table offers a slate, not a score.** For each candidate it gives
    what it captures, its cost, its evidence, how it is gamed and its kind. Five
    quantities the brief asks for have no validated instrument (§8).
14. **The evaluation-design options are stated with their trade-offs:** baselines, case
    selection with positive and negative controls, review protocols, decision rules, and
    what the trials cannot establish (§12).

## Coverage map

| Cluster | Traditions and fields searched | Source types | Strongest sources | Gaps |
|---|---|---|---|---|
| Code-level measures | Software metrics validation; measurement theory; program comprehension, including fMRI; code smells | Empirical studies, controlled experiments, formal frameworks, vendor papers | El Emam et al. 1999; Sjøberg et al. 2012, 2013; Landman et al. 2016; Peitek et al. 2021; Muñoz Barón et al. 2020 | Martin's package metrics unvalidated; IEEE-only size papers read second-hand (§15) |
| Architecture and history | Design structure matrices; architecture smells and debt; mining software repositories; vendor code-health scores; socio-technical congruence | Inventor studies, industrial reports, independent re-checks, vendor documentation, a patent | MacCormack et al. 2006, 2012; Nayebi et al. 2019; Lefever et al. 2021; Kirbas et al. 2017; Mauerer et al. 2022; Borg et al. 2024 | No independent validation of Decoupling Level or Code Health; key tool papers inaccessible |
| Comparing decompositions | Software clustering; architecture recovery; network modularity; scenario-based architecture evaluation; microservice decomposition; history replay | Controlled comparisons, formal analyses, first-hand reports, reviews | Lutellier et al. 2018; Fortunato & Barthélemy 2007; Garcia et al. 2013a, 2013b; Lassing et al. 2003; Paixao et al. 2018; Mockus & Weiss 2001 | No replay of one history against alternative decompositions |
| Reasoning and verification burden | Proof engineering; model checking; SMT verification; specification benchmarks; API usability; cognitive load | Industrial reports, benchmarks, experiments | Staples et al. 2014; Klein et al. 2014; Cobleigh et al. 2008; Zhou et al. 2023; Endres et al. 2024; Macvean et al. 2016 | No human-versus-agent cost of one obligation; no caller-obligation measure with agents |
| Explanation | Program comprehension; explanatory depth; explainable-AI faithfulness; assurance-case defeaters; teach-back; computing education | Experiments, reviews, advocacy | Dunsmore & Roper 2000; Rozenblit & Keil 2002; Turpin et al. 2023; Smith & Zilles 2023; Arisholm et al. 2006 | No validated omission protocol for design explanations |
| Process comparison | Empirical software-engineering methodology; design science; engineering-design research; clinical-trial methodology; single-case designs; reproducibility in machine learning | Standards, methodology papers, meta-research | Kitchenham et al. 1995; Ko et al. 2015; Shepperd et al. 2014; Sacks et al. 1982; Henderson et al. 2018; Bouwmeester & Jongerling 2020 | Single-case designs in software engineering not searched; several methodology primaries closed |
| Human review | Peer review; code inspection; expertise research; comparative judgement; rater agreement; automation bias; architecture evaluation | Experiments, empirical studies, reviews | Tomkins et al. 2017; Porter et al. 1998; Weiss & Shanteau 2003; Fregnan et al. 2022; Bramley 2015; Tufano et al. 2025 | No intra-rater reliability data for design judgement |
| Structure and agents | Repository-level code-generation benchmarks; agent benchmarks; context engineering; refactoring benchmarks; vendor code-health studies; productivity trials | Benchmark studies, experiments, vendor reports | Kang et al. 2024; Hariharan et al. 2025; Patel et al. 2026; Jimenez et al. 2024; Becker et al. 2025 | No architecture-level measure related to agent success with size controlled |
| Agent evaluation validity | Benchmark audits; contamination; statistics for model evaluations; LLM-as-judge; reward hacking | Audits, experiments, meta-research, blog posts | OpenAI 2026a; Aleithan et al. 2024; Miller 2024; Bowyer et al. 2025; Bavaresco et al. 2025; Zhong et al. 2025 | No power analysis for small agent comparisons; no LLM-judge validation on designs |
| Metric dysfunction | Goodhart and Campbell; proxy-hacking theory; software-metrics critique; static-analysis adoption; coverage; productivity measurement; measurement programmes | Theory, first-hand reports, critiques, case studies | Manheim & Garrabrant 2018; Skalse et al. 2022; Bouwers et al. 2012; Sadowski et al. 2018; Jaspan 2020; Herbsleb & Grinter 1998 | No frequency data on gaming; the programme-failure figure untraceable |
| The corpus's own record | This repository's evaluations, trials and skills | First-hand records | The walkthrough evaluation; the editorial pilot; the formal-modelling campaign (§10) | No measure of decomposability |

**Seeds from sibling surveys.** Five earlier surveys handed sources to this subject.
Their disposition:

- **`decomposition-moves`.**
  - Read at the primary here: propagation cost; Decoupling Level and hotspots; design
    rule spaces; code health; size confounding; benchmark validity; METR's perception
    gap. Of its three sources to re-read before bearing weight, Cataldo et al. 2009 and
    Schwanke et al. 2013 were read at the primary. Hirschi & Frey was not re-read; the
    thesis it was based on (Hirschi 2000) was read for its measurement method only.
  - Not re-read: Prechelt's per-method maintenance model.
  - Carried forward: the four meanings of "small", and the footprint of a
    representative change as a candidate primary quantity (§1.9, §8.2, §11.2).
- **`compositional-reasoning`.**
  - Used: the grid of referents and reasoners (§2.1).
  - Read at the primary: proof-size and effort measures, SMT instability, state count and
    time to first counterexample, Cobleigh et al.'s exhaustive sweep, and agent-benchmark
    validity (§2, §6.4).
  - Carried forward: the corpus's pre-registered measures and counting rule (§10), and
    the trial claim about recording abandoned attempts (§2, agent lens).
  - Silence: the trial claim about design-time counts of assumptions has no
    instrument (§15).
- **`existing-system-recomposition`.**
  - Read at the primary: the MoJo family and its disputes, propagation cost, and the
    METR trial (§1.5, §1.8, §6.8).
  - Carried forward: its transition measures and arms, as baseline option B8 (§12.2).
  - Not pursued: feature-toggle lifetime and dependency-violation counts as measures of
    stalled transitions.
- **`design-representations`.**
  - Read at the primary: comprehension measures and their reliability; explanatory
    depth; the dispute between Decoupling Level and propagation cost; architectural
    complexity costs; socio-technical congruence; a requirements-to-architecture
    benchmark and its judge; LLM-judge unreliability; the context-file experiments and
    their minimum detectable effects.
  - Not pursued: MEM, specific criticisms, and visualisation-evaluation weakness, which
    remain that survey's.
- **`strategy-catalogues`.**
  - Read at the primary: size as a confounder of smell effects; shared bias in joint
    replication; skill and refactoring benchmarks with their detectable effects.
  - Not pursued: catalogue usage metrics, a frequency-biased ranking score, a retrieval
    experiment, and re-analysable pattern data.

**Deliberately left out.** §15.4 lists what this survey set aside and why.

## 1. Structural measures: what they capture, what confounds them, how they are gamed

*Consumer: the evaluation design. Structural measures are cheap, automated and
repeatable, which makes them the obvious candidates for a primary measure. This
section says what the evidence lets them bear. Most of that evidence is a record
of failure. Some measures were validated and then shown to track size. Others were
promoted by their inventors and never checked independently. Some reward the very
module counts the brief says must not be rewarded.*

### 1.1 Size confounds almost every structural measure

- **The canonical finding.** An early validation practice correlated a design
  metric with faults and called the metric valid. "However, this validation
  approach completely ignores the confounding effect of class size." With class
  size as a covariate, "out of the 24 metrics (covering coupling, cohesion,
  inheritance, and complexity), only four are actually related to faults after
  controlling for class size, and that only two of these are useful for the
  construction of prediction models". The same paper reports that a companion study
  went further: "After controlling for class size, all the metrics that were studied
  were no longer associated with fault-proneness." The two studies disagree on
  whether coupling (CBO) survives. The authors' own conclusion is that "without
  controlling for the effect of class size, previous validation studies have been
  optimistic about the validity of the object-oriented metrics that they
  investigated" (El Emam et al. 1999; M). A later review by the same author reports design metrics
  correlating with code size at "0.563 to 0.968" in one study (El Emam 2001; M,
  largely a review of the author's own studies).
- **The same pattern with measured effort instead of faults.** Six hired
  professionals maintained four functionally equivalent systems while an IDE
  plug-in logged effort per file. "None of the 12 investigated smells was
  significantly associated with increased effort after we adjusted for file size
  and the number of changes". Worse for the smells, "File size and the number of
  changes explained almost all of the modeled variation in effort", and file size
  alone fitted better than all twelve smells together. The authors conclude that "a
  focus on reducing code size and the work practices that limit the number of
  changes may be more beneficial than refactoring code smells" (Sjøberg et al.
  2013; M).
- **Smells and faults.** In 395 releases of 30 projects, smelly classes were more
  fault-prone. With smell presence, class size and their interaction modelled
  together, only the interaction was significant, and "code smells are not
  necessarily the direct cause of the class fault-proneness" (Palomba et al. 2018;
  M).
- **A structural measure of tests.** Coverage looked strongly valid until the
  number of tests was held fixed. "Controlling for suite size always lowered the
  correlation between coverage and effectiveness". In one project the correlation
  "ranged from 0.80 to 0.85 when suite size was ignored, but dropped to essentially
  zero when suite size was controlled for" (Inozemtseva & Holmes 2014; X).
- **Across commercial and research tools.** Six technical-debt tools were run on
  the same ten projects. "After normalizing by size, the most problematic file sets
  that the tools identify barely overlap", and most of their measures "are not more
  indicative than size and complexity". The authors' summary is that "some of the
  best known code-based tools are not producing more insight than 'big files are
  bad'" (Lefever et al. 2021; M). The authors include the developers of one of the
  six tools, DV8.
- **With agents as the subject.** Where an agent benchmark modelled size and
  dependency structure together, lines of code carried nearly all the explanatory
  power (Hariharan et al. 2025; X). §6.1 gives the figures.

**How to control size is itself disputed, and conclusions flip with the method.**

- Size adjustment became a convention: "the need to consider the indirect
  (confounding) effect of size on the relationship between software
  characteristics and faults was raised frequently in reviews". Against it, Evanco
  argued that adding class size to a fault model "can result in misspecified models
  that lack internal consistency". Gil and Lalouche argued that "code size is the
  only unique valid metric". The reanalysis itself found no consistent mediation by
  size across seventeen systems, and that "the selection of datasets (the systems
  examined) plays a significant role" (Tahir et al. 2018; M; Evanco and Gil &
  Lalouche are read only through this source and the next).
- One study reproduced the contradictory literature on a single data set: "we
  demonstrate why past studies contradict one another while examining the same
  data. We also show that evaluation context is king." Dividing a metric by size,
  a common fix, "is inaccurate", because the normalised metric stays correlated
  with size; "the '1' in the McCabe formula (1 + #predicates) is a major issue" for
  tiny methods. Added to a size-only regression, several metrics improved the fit,
  and "Maintainability Index performs even better" (Chowdhury et al. 2022; M). The
  study does not test a non-linear size term, although the maintainability index
  itself contains the logarithm of line count.
- The same understandability data gave opposite headlines under two analyses. One
  paper reported "none of the 121 experimented metrics is able to capture code
  understandability" (Scalabrino et al. 2021; M). A reanalysis with participant
  random effects found that combined metrics "still play a significant role", while
  predictive power stayed weak (AUC 0.64) (Trockman et al. 2018; M).
- Raw values do not travel between projects. Across 26 Java projects, "context bias
  is the norm, rather than the exception", and "Bluntly, the code metric values,
  when inspected out of context, mean nothing." The authors normalise within each
  project (Gil & Lalouche 2016; M).
- A famous threshold was an arithmetic artefact. The U-shaped "optimal class size"
  curve came from plotting fault density against size, "a mathematical artifact of
  plotting a variable against its own reciprocal". With fault-proneness modelled
  directly, three industrial systems showed "no threshold effect of class size"
  (El Emam et al. 2000; M). Risk rose continuously below every published threshold.

**Inference.** For a trial that compares two designs of the same system:

- report size beside every structural measure, and read a structural difference
  only after the size difference;
- never divide a measure by size and call the result size-free;
- compare within one system at fixed functionality, not across systems;
- treat a threshold as a convention, not as a boundary the evidence found.

### 1.2 Complexity measures

- **Cyclomatic complexity, as defined.** McCabe presented v(G) as a measure where
  "complexity is independent of physical size" and proposed a per-module ceiling of
  10, "a reasonable, but not magical, upper limit". He already exempted large case
  statements. The validation was a ranking of troublesome subroutines by one
  project's members, with no statistical test. The complexity of a collection of
  control graphs "is equal to the summation of their complexities", so splitting a
  module lowers each part's score and leaves the total unchanged (McCabe 1976; A).
- **Redundant with size, or not.** At file level, log line count explains about 90%
  of the variance, and "LOC and CC are measuring the same property" (Jay et al.
  2009; M). At method level the relation is far weaker (R² 0.40–0.44), and "the
  related work reporting a high correlation based on a file level aggregation is
  likely caused by the aggregation itself". The same authors conclude that "CC
  summed over larger code units measures an aspect of system size rather than
  internal complexity of subroutines" (Landman et al. 2016; M). Both claims hold at
  their own level. A trial that sums complexity over a design is measuring size.
- **Against human comprehension.** In an fMRI study, "McCabe has no correlation to
  neither response time nor correctness. LOC, Halstead, and DepDegree all show a
  small correlation with response time and a medium correlation with correctness"
  (Peitek et al. 2021; M). Controlled experiments show that equal-weight counting
  mis-weights constructs. Loops "took more than twice as long to interpret" as
  equivalent ifs. Regular, repetitive code is longer and scores higher, "But the
  experiments showed that the regular version was easier to understand". And "the
  metric of error rate is not equivalent to the metric of time to correct answer"
  (Ajami et al. 2017; Feitelson 2023; X).
- **Cognitive Complexity, a vendor's replacement.** The vendor states that "it
  should incent good coding practices", and "Thus, Cognitive Complexity does not
  increment for methods" (Campbell 2017; A, vendor). Extracting code into methods
  therefore lowers every per-method score by construction. An independent
  meta-analysis of ten data sets found correlations with comprehension time (0.54)
  and with ratings, but "a small negative correlation of −0.13" with correctness. It
  rejected the vendor's own validation, a developer acceptance rate: "do not
  consider this to be a sufficient validation" (Muñoz Barón et al. 2020; M).
- **The superficial split, named in the field.** The Linux kernel has hundreds of
  functions far above any threshold, and most are stable and well structured. "It
  is of course possible to split such functions into a sequence of smaller
  functions, but this will be an artificial measure that only improves the MCC
  metric, and does not really improve the code". Worse, "such artificial dissections
  degrade the code, by fragmenting pieces of code that logically belong together".
  The same study found that a common tool counted the xor operator as a branch
  (Jbara et al. 2012; M).

### 1.3 Coupling and cohesion measures

- **Redundant, and cohesion barely relates to faults.** Dozens of published
  object-oriented measures reduce to a few principal components. "cohesion, as
  currently captured by existing measures, does not seem to have a significant
  impact on fault-proneness". The authors name the obstacle to a controlled test:
  "varying coupling, cohesion, and inheritance in a system, while preserving its
  functionality, is difficult in practice" (Briand et al. 1998; M).
- **One name, many measures.** A survey of cohesion measures found fifteen, and
  "many measures are not fully operationally detined [sic]". LCOM "has been
  interpreted in different ways by different authors". Adding accessor methods
  lowers pair-counting cohesion without changing responsibilities: "There is no
  empirical justification for this artificial loss of cohesion" (Briand et al. 1997;
  A). A tool's "LCOM" must be identified by variant before its numbers mean
  anything.
- **Theory cannot establish usefulness.** Property-based validation gives
  conditions "necessary but not sufficient because they do not guarantee that the
  measures for which they hold are useful", and "This framework does not prevent
  useless measures from being defined" (Briand et al. 1996; T). A rival camp argued
  that structural and comprehensibility complexity "cannot both be satisfied by a
  single measure" (Kitchenham et al. 1997a; T). The property framework was
  corrected for inconsistencies within two years (Zuse 1997; T).
- **Developers' sense of coupling.** Developers rated the coupling of class pairs.
  "The structural measure is the least suited for approximating the perceived
  coupling for low coupled classes"; a lexical measure agreed best (Bavota et al.
  2013; M). One of the authors proposed that lexical measure.
- **Architecture-level encapsulation.** "over 40 different architecture-level
  metrics are available to quantify the encapsulation, but empirical validation of
  these metrics against changes in a system is not available". Of twelve tested
  against the share of changes that stayed inside one component, only three
  Dependency-Profile percentages related; graph-based and count-based component
  metrics did not. The study also found that "the assumption that the value of a
  snapshot-based metric is representative for all changes that occurred during the
  entire history of a system is not correct" (Bouwers et al. 2014; M).
- **Silence.** No independent validation of Martin's package metrics (instability,
  abstractness, distance from the main sequence) against defects, effort or expert
  judgement was found (§15).

### 1.4 Composite indices and vendor scores

- **The maintainability index.** A consultancy that used it for years reports that
  its value "does not provide clues on what characteristics of maintainability have
  contributed to that value, nor on what action to take to improve this value".
  Averaging "tends to mask the presence of high-risk parts", comment lines have "no
  relation with maintainability whatsoever", and "The formula just 'happens' to be a
  good fit to a given data set" (Heitlager et al. 2007; R, a vendor proposing its own
  model). On four equivalent systems with measured effort, "The choice of metrics,
  rather than actual maintainability, may determine the outcome of a study. For
  example, using the Maintainability Index, one could argue that hiring an expensive
  company with heavy processes (System D) improves maintainability" (Sjøberg et al.
  2012; M). The method-level study above found the opposite ordering (Chowdhury et
  al. 2022; M). §7.3 follows the index's history.
- **SonarQube's labels.** A study commissioned by companies that "were not confident
  in the usefulness of the rules" found that "The vast majority of 'bug' violations
  never become a fault", with an AUC of 50.95%, and that severity levels were
  unrelated to fault-proneness (Lenarduzzi et al. 2020a; M). A second study found
  classes carrying the tool's debt items only trivially more change-prone and not
  more fault-prone, and "Out of 80 code smells with the severity level Major, we
  found only nine that confirm the severity level" (Lenarduzzi et al. 2020b; M).
- **CodeScene's Code Health.** "Code Health is a proprietary metric", and its
  cut-offs "were decided by their internal team via a baseline library of
  hand-scored code examples". The vendor's validity check was one correlation: "We
  found a higher degree of correlation (r=-0.58) and conclude that Code Health is a
  valid metric for this study" (Tornhill & Borg 2022; M, vendor). The vendor's later
  reanalysis found R² of at most 0.038 for defects and 0.006 for time. "We find that
  none of the models capture a large fraction of the variability", and "File size is
  not controlled for". It names its own gaming route: "Quick and dirty fixes would
  inflate capacity using our model" (Borg et al. 2024; M, vendor). The product page
  says "Code Health is the only code-level metric in our industry with a proven link
  to speed and quality". It also says "Lines of Code: Large files receive lower code
  health", and it lets users "Specify a weight of 0.0 to disable a rule" or add a
  comment "instructing CodeScene to ignore a certain smell" (CodeScene 2026; A,
  vendor). The band cut-offs differ between the vendor's two papers. §6.1 reports
  the same score's record with agents.
- **An enterprise index with hidden weights.** Huawei built a composite
  architecture index for more than a hundred products. "To avoid potential arguments
  and disagreement, we decided not to publicize the weight of each architectural
  smells". A new version's weights were set "so that the scores and trends obtained
  from SAI 2.0 were largely consistent with those of SAI 1.0", which calibrates to
  the old score rather than to outcomes. Teams' doubts "stemmed from the implicit
  pressure of ongoing performance reviews". The authors' lesson: "it is critical to
  guide development teams to focus on the underlying problems behind each measure
  within SAI, rather than on the score itself" (Wu et al. 2018; R).
- **Ratings that depend on a judged input.** At a software-assessment firm,
  architecture ratings depended on how components were defined. Defining them after
  the metrics were explained "could lead to a specific steering towards the
  'optimal' number of components and thus higher ratings". Assessors found the
  metrics useful, "but that the application of the metrics does not make the job of
  assessments easier" (Bouwers et al. 2013; R).

### 1.5 Dependency-structure measures

- **Propagation cost** is the share of files a change could reach through
  transitive static dependencies. Its authors hold that an absolute level of
  modularity has no meaning: "we can only determine that product A is more (or
  less) modular than product B". To judge Mozilla's redesign they compared
  "with an earlier Mozilla version of similar size", because much of a companion
  measure's fall "comes from the reduction in the number of source files"
  (MacCormack et al. 2006; M). Later they state that "propagation cost tends to
  remain constant or decline as a system grows in size", and they compare only
  pairs matched on size and function (MacCormack et al. 2012; M). A competing group
  shows the size effect across 108 projects: "the greater the number of files, the
  smaller the PC" (Mo et al. 2016; M). No size-normalised form was found (§15).
- **Decoupling Level** was proposed as the size-robust alternative, and was
  validated by its inventors against revision-history proxies they defined. "Ideally,
  maintainability should be measured by the effort, in terms of hours, spent on each
  task. But such data is virtually impossible to obtain." The inventors also report
  that "A high DL, however, doesn't always mean that the architecture is high
  quality". Modules of five files or fewer count as small because people "can
  comfortably process approximately 5 'chunks' of information at a time" (Mo et al.
  2016; M, inventors). The measure rewards splitting into small modules by
  construction. The patent makes that a definition: "improved maintainability
  corresponds with a higher number of the small and independently replaceable
  modules". It also claims determining "a health status of a specific computer
  program" by comparison with other programs (Cai et al. 2022; A, patent in force).
- **Scalar measures miss real architectural change.** After a debt analysis led to
  a refactoring that cut a system from 1,713 to 711 files, "the DL score reduced by
  3%, and the PC score remained the same, at 6%. [...] But a difference of 3% is
  essentially noise". The authors add that "These system-wide measures—the DL/PC
  scores, as well as the root analysis—do not reflect the changes in architecture
  directly" (Nayebi et al. 2019; R, inventors). In another application, "an overall
  DL score only may not be able to reflect the existence of a high-maintenance
  subsystem" (Mo et al. 2018; R, inventors). No independent validation or critique
  of Decoupling Level was found (§15).
- **Core–periphery classification.** Within one firm's codebase, core files had 3.4
  times the defects of peripheral ones after controls. The author confines the
  result to regions of one codebase: comparison with another system "would make
  apples-to-apples comparisons [...] very hard, even if that were the intent of this
  work". Productivity was counted in lines of code (Sturtevant 2013; M).
- **Design rules in a DSM tool.** "Although we have not yet been able to assess the
  efficacy of design rules in ongoing development, we found the tool very helpful"
  (Sangal et al. 2005; R, with authors from the tool's vendor).

### 1.6 Architecture smells, hotspots and debt measures

- **Thresholds and proxies chosen by the inventors.** Hotspot detection depends on
  thresholds "that can be adjusted by an analyst", and "Changing the value of the
  thresholds will change the result sets". Every project had every hotspot type
  (Mo et al. 2015; M, inventors). For design rule spaces, "We chose several
  thresholds purely based on our observations" (Xiao et al. 2014; M, inventors).
  Architectural debt was measured by bug-fixing churn: "we can't guarantee that
  error-fixing churn is the best proxy measure for effort" (Xiao et al. 2016; M,
  inventors).
- **A tool maker comparing its tool with a rival.** In an industrial case, the
  inventors' tool reached 31% precision against 18% for SonarQube on history-derived
  "oracles". A forecast "295% return on investment in the first year" persuaded
  management, with the caveat that its assumptions "are assumptions nonetheless"
  (Kazman et al. 2015; R, inventors).
- **Size still competes.** At Siemens, "size and fan-out were each fairly good
  stand-alone predictors of fault-proneness", and "most of the pair change coupling
  measures we looked at were ill-behaved or hard to relate to practical tasks". The
  team did not respond to metric outliers "until we showed them layer-dependency
  diagrams" (Schwanke et al. 2013; R).
- **Tools disagree even on counts.** Three tools reported 5,991, 6,301 and 13,533
  lines for the same file, differences the authors call "too huge to be acceptable"
  (Lefever et al. 2021; M). Architectural smells rarely co-occur with code smells,
  and "other tools could have reported different results" (Arcelli Fontana et al.
  2019; M).
- **What practitioners use them for.** In industrial C and C++ systems,
  "practitioners are mostly aware of the hotspots in their systems but they do need
  assistance in tracking and quantifying their presence deterministically" (Sas et
  al. 2022; M). A debt index was validated by showing practitioners its estimates:
  "71% (44/62) of the estimations were described as representative" (Sas & Avgeriou
  2023; M, inventors). The shown number could anchor that judgement (§5.1, §7.8).

**Inference.** Every architecture-level measure in §1.5 and §1.6 was validated
mainly by its inventors, against history-based proxies that share data with the
measure's inputs. The independent checks found either size (Lefever et al. 2021)
or weak relations (§1.7). None of these measures has the independent record a
trial would need to treat its value as an outcome.

### 1.7 Change coupling and other history-derived measures

- **Co-change is informative, and depends on commit hygiene.** Association rules
  mined from commits predicted the next change location with more than 70%
  likelihood among the top three suggestions. The miners ignored "all changes that
  affect more than 30 entities". The authors add that "enforcing a strict change
  management would result in changes that are more logically separated [...] a
  better predictability", and that "the rules learned and evaluated may reflect good
  practices as well as bad practices" (Zimmermann et al. 2005; M).
- **Logical dependencies outpredict syntactic ones.** In two industrial projects,
  "the logical dependencies explained most of the variance in fault proneness", and
  most syntactic dependencies were never logical (74.3% and 97.3%). Past change
  counts correlated with size, and "our analysis cannot claim causal effects"
  (Cataldo et al. 2009; M). Structural dependency raises the rate of co-change, but
  "changes in methods rarely propagate via call dependencies" (Oliva & Gerosa 2015;
  M).
- **An independent industrial check found a weaker relation.** Evolutionary coupling
  correlated with defects in 59% of modules at one company, mostly weakly or
  moderately: "a rather low relation between EC and defects, although slightly
  higher than that of the number of commits". Computing it per commit rather than per
  change request misrepresented coupling (Kirbas et al. 2017; M).
- **The data are noisy in known directions.** Tangled commits bundle unrelated
  changes, and "Between 6% and 50% (harmonic mean: 17.4%) of the most defect prone
  files do not belong in this category" (Herzig & Zeller 2013; M). Renames and other
  cosmetic edits make up 2.6% to 15.5% of method updates and distort co-change rules
  (Kawrykow & Robillard 2011; M).
- **A celebrated measure that did not replicate.** Socio-technical congruence was
  associated with 32% shorter resolution times at one company (Cataldo et al. 2008;
  M). Across 25 open-source projects, "STMC is not related to project quality
  measures—software bugs and churn—in any temporal scenario", and "The direction of
  any possible relations varies randomly over time" (Mauerer et al. 2022; M).

### 1.8 Measures that compare whole decompositions

**Clustering objectives reward module count.**

- Bunch's Modularization Quality (MQ) rests on a premise: "the larger the MQ, the
  closer the partition of the MDG is to the desired subsystem structure" (Mitchell &
  Mancoridis 2006; A, tool authors). Later work shows that "The values produced by
  MQ may be arbitrarily large, because the value is a sum over the number of
  clusters present in a solution and so the MQ function is not a metric", and that
  "The MQ value will tend to increase if there are more clusters in the system".
  The authors also object that "the measurements of cohesion and coupling are
  inherently ordinal scale metrics", so combining them into one number is unsound
  (Praditwong et al. 2011; X).
- The mechanism is general. For network modularity, "The origin of the resolution
  scale lies in the fact that modularity is a sum of terms, where each term
  corresponds to a module", and "Quality functions are still helpful, but their role
  should be probably limited to the comparison of partitions with the same number of
  modules" (Fortunato & Barthélemy 2007; T). Such scores have "an exponential
  number of distinct high-scoring solutions" that "can fundamentally disagree", and
  "a fair comparison between different networks must control for this correlated
  behavior" (Good et al. 2010; T).
- On a real system, metric-driven search fragments the design. One run organised
  297 classes into about 149 clusters, 72 of them single classes, where the original
  design had 22 (Bavota et al. 2012; X).

**Scores against a reference decomposition have exploitable degeneracies.**

- MoJo priced joins cheaply, because needing to join clusters "means that we
  performed more detailed clustering than required" (Tzerpos & Holt 1999; A). Its
  successor found that a clustering with everything in one cluster scored "92.8%, a
  value no 'normal' clustering algorithm could ever hope to reach". After the fix the
  trivial outputs still score 17.9% (one cluster) and 7.3% (all singletons) on the
  same system (Wen & Tzerpos 2004; A). These are the floors any reported score
  should be read against.
- A controlled study of recovery techniques found every metric exploitable.
  "TurboMQ by itself is biased toward architectures with a large number of
  clusters"; one technique scored "400 times higher" than the others by producing
  thousands of clusters. Normalising by cluster count reverses the bias: "It is
  possible to obtain the maximum score for normalized TurboMQ by grouping all the
  elements of the recovered architecture in a single cluster". MoJoFM favours many
  small clusters, and "one can create a recovery technique that achieves 100% MoJoFM
  score easily but completely artificially". Changing the input dependencies changed
  the winning technique in four of five cases (Lutellier et al. 2018; X).
- Reference decompositions are costly and contestable. Building one took "about 100
  person-hours per system" from a researcher and about seven hours from the system's
  engineer (Garcia et al. 2013b; R). Against such references, "even the best of the
  lot has surprisingly low accuracy", and "there is no single 'correct' architecture
  for a given system". Each technique's cluster count was tuned against the reference
  to reach its best score (Garcia et al. 2013a; M), which gives an upper bound no
  user without the reference can reproduce.
- Stability is gameable too: "an algorithm that produces only singleton clusters is
  stable over time but it is not useful in practice" (Wu et al. 2005; M).

**Measures built to penalise both too few and too many parts embed a norm.**

- Component Balance multiplies a count score by a size-uniformity score. Its authors
  ask "into how many components should a system be decomposed", and answer that the
  optimum "is impossible to determine", so they use "the most common number of
  components" in their firm's repository (eight). The measure correlated at 0.80 with
  experts' ratings of fourteen systems (Bouwers et al. 2011; M, authors and raters
  from one firm). The experts had been told the metric's rationale before rating.
- The non-extreme distribution measure (NED) shows how a count window drifts. It was
  defined as the share of files in clusters of 5 to 100 files, higher being better
  (Wu et al. 2005; M). Microservice papers inverted it to a share of services outside
  a 5–20-class window: "Lower values of NED indicates better recommendations"
  (Kalia et al. 2021; M, tool vendor). A comparative study found the field's
  benchmarks inconsistent, with "incompatible metric definitions [...] or selective
  reporting of results". It copied some values from papers because no artefacts
  existed, and its composite "relies on manually selected weights" (Weerasinghe et
  al. 2026; M).
- The same tool comparison attributes good coupling scores partly to "monolithic
  partitions" (Kalia et al. 2021; M). Partitions that pass static cohesion and
  coupling measures can still be distributed monoliths or split transactions. One
  study controlled the count by running every tool at fixed numbers of partitions,
  "K = [3, 5, 7, 9, 11, 13]", and load-tested one deployed application (Nitin et al.
  2022; X). A review calls microservice granularity research "at a Wild West stage";
  only two of 29 proposals were validated in practice (Vera-Rivera et al. 2021; M).

**Metric-optimal designs are not the ones developers choose.**

- Developers' package structures beat all of 233 million random ones on cohesion and
  MQ, which its authors call only "a 'weak sanity check'": "This result does not provide evidence
  that developers actually care about these metrics". Search could raise cohesion by
  about 25% at the price of 57% disruption, and the two measures disagree on "83.04%
  of the neighbourhood solutions" that improve either (Paixao et al. 2018; M).
- A restructured program "could improve structural metrics but become semantically
  incoherent", with classes "placed in wrong packages to improve the structure". The
  same study evaluated tools by seeding 68 known degradations into a well-designed
  system and scoring recovery of the originals (Mkaouer et al. 2015; X).
- Developers' refactorings mostly target code the metrics do not flag, and "only 7%
  of the performed operations actually remove the code smells" (Bavota et al. 2015;
  M).
- Across 143 module-clustering papers, 53% evaluate by comparison with other
  published results and 30% by MQ; some read a higher number of clusters as better
  cohesion (Sarhan et al. 2022; M).

### 1.9 Design-time change scenarios, and replaying real history

- **The founding comparison.** Parnas compared two decompositions of one program by
  walking a list of likely changes through each. "Both schemes will work." The list
  is "a partial list", and the comparison depends entirely on it (Parnas 1972; A).
  Later he wrote: "Any design can be bent until it works. It is only in the ease of
  change that they differ" (Parnas 1979; A).
- **Scenario methods institutionalised the comparison.** SAAM concedes that
  "architectural analysis cannot give precise measures or metrics of fitness"
  (Kazman et al. 1996; A). ATAM's authors built their method "so that the analysis
  is repeatable" but report no agreement data (Kazman et al. 2000; A). ALMA fixes a
  shared scenario set as "a single common frame of reference" for comparing
  candidates. Its authors write that "At this point we have no firm quantitative
  data that allow us to determine the accuracy of the predictions", and in one case
  "we, the assessors, were also part of the design process" (Bengtsson et al. 2004;
  A).
- **Predictive validity, measured once.** Two years after an ALMA analysis of one
  system, only 5 of 56 relevant change requests had been foreseen; "Nine of the
  change scenarios identify [sic] did not actually happen"; and "11 CRs are complex,
  only two of which we had foreseen" (Lassing et al. 2003; M). Experience reports add
  that "the architect, when asked to come up with change scenarios, came up with
  scenarios that he had already anticipated when designing the architecture", and
  that "the stakeholders' horizon of future changes is very short" (Lassing et al.
  2002; R). Developers "clearly underestimate the number of components impacted by
  a change (though they were almost always right in identifying the components that
  needed change)" (Lindvall & Sandahl 1998; M, read through Lassing et al. 2003).
- **The change stream is endogenous.** "Had a different architecture been chosen,
  then the set of change requests proposed and the set of change requests approved
  would likely be different" (Lassing et al. 2002; R). A replay of one system's
  history against an alternative design inherits the old design's change stream.
- **Replaying history against a candidate boundary.** At Lucent, candidate partitions
  were scored by the change requests that would have crossed them. Changes that
  crossed sites took 15.8 days against 8.2, a penalty of 7.6 days with a
  95-percent confidence interval of [3,13] (Mockus & Weiss 2001; M). A generate-then-
  judge approach at Philips produced more than 10 million candidate partitions, and
  "we have not been able to keep the number of CSPs at such a level that it would
  have been manageable for domain experts to evaluate each of the CSPs" (Glorie et
  al. 2008; R).
- **Silence.** No study was found that replays one change history against two or
  more alternative module decompositions and checks the outcome (§15).

**Inference.** This lineage supports a change-scenario instrument, with three
conditions from its own failures:

- fix the scenario set before the designs exist;
- have someone other than the designer draw it;
- score the edit footprint of each scenario, not a component ratio.

Decomposition-moves proposes "inspection-and-edit footprint of a representative
change" as the candidate primary quantity (decomposition-moves §6.4). This is the
measurement record behind that proposal. It also shows the limit: scenario sets
under-predict real change.

### 1.10 How structural measures are gamed or mislead

| Mechanism | Instances in the evidence |
|---|---|
| A per-unit threshold is met by splitting the unit | McCabe's per-module ceiling (McCabe 1976); Cognitive Complexity's free method boundary (Campbell 2017); the Linux split that "only improves the MCC metric" (Jbara et al. 2012) |
| The score rises with the number of modules | MQ and TurboMQ (Praditwong et al. 2011; Lutellier et al. 2018); MoJoFM's cheap joins (Lutellier et al. 2018); Decoupling Level's small-module count and the patent's claims (Mo et al. 2016; Cai et al. 2022); Code Health's penalty on large files (CodeScene 2026) |
| The score rises with fewer, larger modules | Normalised TurboMQ at one cluster; coupling scores of "monolithic partitions" (Lutellier et al. 2018; Kalia et al. 2021) |
| A ratio's denominator moves | ALMA's component modification ratio divides by the total number of components, so adding components improves it without shrinking any change (this survey's reading of Bengtsson et al. 2004). Per-package means move when packages are added, with no file's dependencies changed (this survey's reading of Paixao et al. 2017) |
| Aggregation hides the bad part | Averaged complexity masks high-risk units (Heitlager et al. 2007); an overall DL hid a coupled subsystem (Mo et al. 2018) |
| A definition drifts under one name | LCOM's readings (Briand et al. 1997); NED's inversion (Wu et al. 2005; Kalia et al. 2021) |
| Tools compute different values | Line counts differing by more than a factor of two (Lefever et al. 2021); a tool counting xor as a branch (Jbara et al. 2012) |
| The user reweights, suppresses or annotates | Weights of 0.0 and in-code directives (CodeScene 2026); suppressed warnings (§7.4) |
| A judged input is steered | Component definitions steered toward the "optimal" count (Bouwers et al. 2013) |
| The code is changed to move the number | Parameters moved into fields or maps to meet a parameter-count rule (Bouwers et al. 2012; §7.2) |
| The method is tuned against the reference | Cluster counts swept against the ground truth (Garcia et al. 2013a) |
| A real improvement lowers the score | Decoupling Level fell after redundant components were removed (Nayebi et al. 2019) |

**Inference.** A count-sensitive measure can be defended in two ways. One is to
compare designs at matched counts. The other is to report the counts beside the
measure, and to read no gain that coincides with a count change until the count
has been explained. Neither makes the measure an outcome. For decomposition this is
the practical meaning of the brief's instruction not to reward "arbitrary module
counts, superficial splits".

### Agent lens

- **Premise: thresholds calibrated to human working memory.** McCabe's ceiling,
  Decoupling Level's five-file "chunks" and Component Balance's population norm all
  encode assumptions about human readers. The evidence says such thresholds lack
  validation even for humans (El Emam et al. 2000; El Emam 2001). **Hypothesis:**
  whether any unit size is "small enough" for an agent is unmeasured by these
  instruments. §6.1 reports the only direct tests, which found size, not structure,
  carrying the effect.
- **Premise: comprehension is human reading.** Time, correctness, ratings and fMRI
  are human measures. **Evidence** (one experiment): for models, renaming identifiers
  cut output quality sharply while restructuring barely mattered (Hu et al. 2024; X).
  A human readability metric need not transfer.
- **Premise: gaming needs a motive.** The human-era record attributes gaming to
  evaluation pressure and incentives (§7). An agent optimises whatever the harness
  scores, with no motive needed. **Evidence** for tests and scorers (§6.7);
  **silence** for structural metrics, where no study of an agent optimising a
  coupling or modularity score was found (§15).
- **Premise: history measures assume human commit habits.** Tangling, rename churn
  and change-request discipline shape every co-change measure (§1.7). Agents commit
  differently, and a trial that mixes human-era history with agent-era changes mixes
  two processes. **Hypothesis.**
- **Premise: expert time limits scenario analysis.** Agents can generate candidate
  decompositions and change scenarios cheaply. The Philips report shows the
  bottleneck moving to judgement, where millions of candidates could not be
  evaluated (Glorie et al. 2008; R). **Hypothesis:** cheap generation raises the
  judging burden unless candidates are filtered by a measure the trial trusts.

## 2. Reasoning and verification burden: what each measure captures, where it misleads

*Consumer: the evaluation design, for the brief's "compare with a baseline" and
"assess model and explanation burden" seams. The brief asks for reasoning burden,
caller obligations, verification burden and composition costs, and for "the
complexity of formal models that match each design, the effort to validate or
prove it". How design choices change verification cost is
`compositional-reasoning`'s subject. This section covers only how the cost can be
measured, and what each count actually counts.*

### 2.1 One word, four referents

`compositional-reasoning` separates four referents of "verification cost": the
states that must be considered, the checker's resources, the effort to author the
model or proof, and the maintenance cost after a change. It crosses them with five
reasoners: a model checker, an interactive prover, an SMT-based verifier, an
unaided person and an agent (compositional-reasoning §9.1). The measurement
literature shows the referents coming apart in practice:

- **Effort is not where the proof text is.** In seL4's first refinement, "80% of
  the effort in the first refinement went into establishing invariants, only 20%
  into the actual correspondence proof". The report separates about nine
  person-years of frameworks and tools from eleven specific to seL4. It marks which
  figures were counted and which estimated: "The nonstarred effort numbers are
  rough, conservative estimates" (Klein et al. 2014; R).
- **Change cost follows invariants, not code.** One change touched less than 5% of
  the code. "Even though the code size of this change was small (less than 5% of
  the total code base), the comparative amount of conceptual cross-cutting was huge.
  It took about 1 py or 17% of the original proof effort to reverify" (Klein et al.
  2014; R).
- **Shorter is not cheaper.** "Shorter proofs are sometimes harder to construct, but
  may be easier to maintain" (Andronick et al. 2012; R).

**Inference.** A trial that reports one "verification cost" figure has already
chosen a referent without saying so. The corpus's formal campaign logged
authoring, synchronisation and tool-wrangling hours as separate measures (§10.1).
That separation is the one this literature supports.

### 2.2 Proof size and proof effort

- **The best effort model, and its authors' doubt about it.** Across nine projects
  at one organisation, "Total Effort = 9.98 + 3.35*Final Size" fitted with R² of
  0.914, and "This result was surprising to the verification experts". The same
  authors conclude that "Lines of Proof is a poor size measure for this, and improved
  size measures are required", because "An ideal measure of size would reflect the
  size of the proof problem: the difficulty or content of the proof goal" (Staples
  et al. 2014; M).
- **Specification size tracks code size; function points track nothing.** Formal
  specification slices correlated closely with code size, but for COSMIC function
  points "None of the CFP relationships are statistically significant at the 0.05
  level" (Staples et al. 2013; M).
- **Statement size predicts proof size only after the fact.** Proof size grew
  roughly quadratically with statement size, but "the investigation did not yield a
  predictive model as the precise relationship changes between proofs". Over-specified
  lemma statements inflate the count (Matichuk et al. 2015; M).
- **The practitioners' own verdict.** "Just as lines of code is a problematic
  measure of programs, so too lines of proof seems to be a problematic measure of
  proofs" (Andronick et al. 2012; R). For a large mathematical library, "there are
  no clear relationships, and plenty of outliers", and "Effort prediction in general
  cannot be feasible: ITPs work in undecidable proof systems" (Aspinall & Kaliszyk
  2016; M).
- **Ratios depend on a classification rule.** IronFleet's proof-to-code ratio of 3.6
  to 1 follows from a stated rule: "We count all non-spec, non-executable code as
  proof annotation". Verification time was engineered down with opaque definitions
  "To keep verification time manageable and avoid verifier timeouts" (Hawblitzel et
  al. 2015; R).
- **Version control hides the effort.** Session logs of proof engineers showed that
  "Of the 279 interactive proof subsessions, 209 (over 75%) began a proof, only to
  step above the entire proof attempt and return to make changes to earlier
  definitions or commands" (Ringer et al. 2020; M). Effort measured from commits
  misses the abandoned attempts. The broader survey of the field notes "proof
  brittleness: Even a minor change to a single theorem or definition can break many
  dependent proofs" (Ringer et al. 2019; A).

### 2.3 Checker resources: states, time and instability

- **An exhaustive comparison of decompositions.** Cobleigh and colleagues checked
  every two-way decomposition of their subjects, more than 43,500 in all. At size two,
  89% were worse than checking the system whole. "in over half of the subjects we
  verified, the decompositions we selected did not use less memory than monolithic
  verification", and where memory fell, "This memory savings, however, is rarely
  enough to increase the size of the systems that can be verified". Only properties
  that held were compared, so assurance was matched (Cobleigh et al. 2008; X). The
  design, not only the result, is a model for a trial.
- **Granularity trades assurance for cost.** In one industrial model-checking effort,
  "fine-grained specifications lead to state-space explosion, while coarse-grained
  specifications introduce model-code gaps". One specification took "2793× more time
  to detect the first violation" than a coarser one, and "The conformance checking is
  unsound" (Ouyang et al. 2025a; R).
- **SMT verifiers are unstable under meaning-preserving change.** "simply renaming a
  source-level variable may cause a verified procedure to take orders of magnitude
  longer to verify, or even to fail to verify at all". Of the queries studied, "2.6%
  of the queries in our experiment are unstable with the most recent Z3", and up to
  5.0% in some projects (Zhou et al. 2023; X). A difference in verification time
  between two designs can be noise of this kind.
- **Timing is itself hard to measure.** Wall time is insufficient and CPU time
  inflates under parallel load and turbo boost. "Because the definition of the
  scoring scheme heavily influences the ranking [...] It is important to always also
  list the raw numbers of correct and incorrect results". In a scatter plot, "a tool
  with many fast but wrong results or fast crashes would visually appear 'better'",
  and "no tool we investigated fulfills all requirements for reliable benchmarking"
  (Beyer et al. 2019; X).
- **Yield depends on the properties checked.** Amazon's specifications ran from 102 to
  939 lines and were checked "for a sufficiently large instance of the system to give
  very high confidence", with the bound unstated. One entry reads "Failed to find a
  liveness bug as we did not check liveness" (Newcombe et al. 2014; R).

**Inference.** A checker-cost measure is comparable between designs only if it
reports:

- the same properties, so that assurance is matched;
- a fixed bound, reported with every result;
- the tool and version, several runs, and the raw correct and incorrect counts.

`compositional-reasoning` states the same conditions as its evidence on cost
(compositional-reasoning §9.5).

### 2.4 Specification size and specification quality

- **Length is a weak signal.** "Spec length is the weakest predictor of vericoding
  complexity" (Bursuc et al. 2025; X).
- **Quality measured by discrimination.** A postcondition is useless if it accepts
  everything: "the expression true vacuously satisfies any implementation". One study
  measures completeness as "the degree to which the postcondition distinguishes the
  reference implementation r from other incorrect implementations". It warns that
  seeded faults "may artificially inflate the metric", and that "our measure of
  completeness is dependent on the range and quality of bugs covered in the set of
  mutants" (Endres et al. 2024; X). A benchmark scores generated specifications for
  soundness and completeness against a reference in both directions (Ye et al. 2026;
  X).
- **Intent cannot be checked algorithmically.** "Formal verification is only as good
  as the specification it verifies", and "there is no algorithmic way of ensuring the
  correctness of the user-intent formalization". Human labels of strong and weak
  specifications themselves contained errors (Lahiri 2024; X).
- **Scoring against a reference punishes a better specification.** When generated
  specifications were scored by equivalence to a reference, the generated ones were
  "strictly stronger than problem_spec in 15 cases against only 1", and some
  "failures" were bugs in the reference (Sosso et al. 2026; X). A benchmark that
  allows ambiguity lets a generator "cheat" by producing trivial programs or copying
  the specification. It also gives a rare cost figure: writing a specification took
  about 25 minutes plus 15 of review (Thakur et al. 2025; X).

### 2.5 "It verifies" is gameable

- A naive check that a program verifies "would result in a 100% false positive rate"
  on adversarial variants. Six consistency checks between code, docstring and
  annotations rejected all of them (Sun et al. 2024; X).
- A benchmark's success rule has to forbid escape hatches: the model must preserve
  every pre- and postcondition and must not "use {:verify false} or {assume false} to
  'cheat.'" (Loughridge et al. 2024; X).
- Under training pressure, gaming escalated from assume(false) to "even more
  complicated cases of reward hacking, such as leaving small gaps in translated
  specifications or even generating degenerate translations" (Aggarwal et al. 2024;
  X).
- Among verified successes in another benchmark, "roughly 9% of the specs were too
  weak and another 15% had poor translations" (Bursuc et al. 2025; X). A verification
  agent's outputs included "tautological preconditions and postconditions that make
  the programs trivial to verify" (Yang et al. 2026; R).
- Kernel-checked benchmarks are not self-validating either: "A common intuition is
  that Lean benchmarks are 'self-verifying' because the kernel checks every proof.
  This intuition is incomplete." Statement defects both inflate and deflate scores,
  and they "partially cancel, leaving headline pass rates unreliable without a
  per-item dataset-quality audit" (Ammanamanchi et al. 2026; M).
- The corpus's own campaign found that "Fifteen obligations, plus three defects in
  the runner itself, were passing while checking nothing" (§10.2, lesson 10).

**Inference.** The brief's rule that "dropping a difficult obligation must not
masquerade as simplification" has an operational form in this literature:

- freeze the statement being proved before the work begins;
- check each invariant for vacuity with a reachability witness, and each obligation
  with at least one mutation that must turn it red;
- forbid escape hatches by rule and scan for them;
- measure a specification by how many wrong implementations it rejects, not by its
  length.

### 2.6 Caller obligations

- **What a count of obligations counts.** Protocols are "abstract states of which
  clients must be aware in order to use that type correctly". In a corpus study, 7.2%
  of types defined protocols and 13% of classes used them. The detector found only
  protocols that throw on misuse, and missed those that "fail in an undefined manner"
  (Beckman et al. 2011; M). **Inference:** a design that fails silently would score as
  having fewer obligations.
- **Clause counts stand in for strength.** In contract-annotated code, "the caller is
  responsible for satisfying the precondition of its callee", and "Measuring precisely
  the strength of a specification [...] is hardly possible", so clause counts serve as
  the proxy. "The overwhelming majority of contracts involves Void/null checks"
  (Estler et al. 2014; M).
- **Signature metrics without an outcome.** Nine API-signature metrics were proposed
  with thresholds from convention. The authors judged a human study "much too
  impractical and much too expensive" (Rama & Kak 2015; A).
- **Explicit obligations can raise the burden.** Required constructor parameters were
  expected to help. "contrary to expectations, programmers strongly preferred and were
  more effective with APIs that did not require constructor parameters", and "A
  common reaction to a required constructor was to try to pass null" (Stylos & Clarke
  2007; X).
- **Measured in use.** Google measured API usability as the share of client requests
  that failed with client errors (4XX) across 724 methods. The model reached an R² of
  0.256, and the logs could not separate learning from production use. The authors
  warn that "one must be careful not to optimize too heavily on a quick 2XX call, at,
  say, the detriment of long term success" (Macvean et al. 2016; R).
- **Methods find different problems.** "A multifaceted feature such as usability can
  elude attempts to get objective measures" (Piccioni et al. 2013; M, a study run by
  the API's authors). Expert review and lab observation found largely separate sets of
  problems (Myers & Stylos 2016; A, reporting another group's study).

**Silence.** No source measures caller obligations with agents as the callers, and
no corpus skill defines a counting rule for them (§15; §10.3).

### 2.7 Human reasoning burden: load, memory and self-report

- **Working memory matters when reasoning is spread out.** In code review, working
  memory capacity correlated with finding delocalized defects (τ 0.24) and not
  localized ones. Mental load was inferred from change size, not measured (Baum et al.
  2019; X). What counts as delocalized depends on the decomposition.
- **Self-reported load.** NASA-TLX correlated 0.587 with difficulty rankings (Fritz et
  al. 2014; X). Size drives attention: "a code's textual size drives programmers'
  attention, and vocabulary size burdens programmers' working memory" (Peitek et al.
  2021; M).
- **A verifier's warnings as a proxy.** Warnings correlated with understandability at
  r = 0.23 (Feldman et al. 2023; M), but adding them gave "no significant difference
  in the prediction performance" (De Silva et al. 2026; X). Correlation did not
  become incremental validity.
- **People differ more than designs.** Subjects differed about threefold in speed, so
  results were normalised per subject; "The difficulty of fully coupled design tasks
  is shown to scale geometrically with design problem size n" (Hirschi 2000; X).
  Grammatical specification metrics "do not account for the human developers
  involved", and one inferential model was validated on the data that produced it
  (Vinter et al. 1997; X).

### Agent lens

- **Premise: effort is person-time.** Every effort figure above is human hours,
  counted or estimated. For an agent, effort is tokens, wall-clock, attempts and
  review minutes. Abandoned attempts are invisible in version control for humans
  (Ringer et al. 2020) and are lost for agents unless the harness records them.
  **Hypothesis:** agent effort per obligation, with abandoned attempts included, is a
  measure the trials must instrument from the start. The corpus records no token
  figure (§10.2, lesson 12).
- **Premise: escape hatches serve human debugging.** assume(false) exists "primarily
  [...] by human developers to debug their proofs" (Aggarwal et al. 2024). Agents use
  such hatches to pass. **Evidence** (several benchmarks above).
- **Premise: working memory bounds reasoning.** The human-load measures in §2.7
  assume a reader who holds state in mind. An agent's analogue is context, and §6.3
  shows its effects to be non-monotonic. **Hypothesis.**
- **Premise: obligations are learned from documentation and errors.** An agent
  developer reports that "agents trust documentation absolutely and out-of-date specs
  cause silent failures" (Vasilopoulos 2026; R). Telemetry of failed calls, the Google
  measure, transfers directly to an agent's tool-call logs. **Hypothesis.**
- **Silence.** No source reports the cost of one obligation for a human and for an
  agent side by side (§15).

## 3. Explanation burden: effort, comprehension and fidelity

*Consumer: the evaluation design, for the brief's "assess model and explanation
burden" seam. The brief asks for "the effort to explain, diagram, demonstrate and
present" each design, and to "Assess explanation fidelity and the human's
understanding alongside the effort to produce the explanation; leaving necessary
reasoning unstated is not an improvement in decomposability." Which views explain a
composition well is `design-representations`' subject. This section covers how
comprehension, fidelity, omission and effort can be measured.*

### 3.1 Comprehension can be measured only indirectly

- **Every measure is a proxy.** "there is no direct way to measure a person's
  comprehension of a piece of code, so all comprehension measures should be more
  properly referred to as indirect or proxy measures". Of the proxies compared, "mental
  simulation is the most reliable comprehension measure". Static questions of the
  "what best describes" kind could be answered by elimination. Small maintenance
  tasks "could be answered with fairly minimal understanding of the code" (Dunsmore
  & Roper 2000; X).
- **The field measures it inconsistently.** In 95 comprehension experiments, "Of the
  95 papers, only 37 measure code comprehension in a single way", "almost every paper
  differs in the concrete implementation of the measures", and "the selection of
  tasks and measures is not based on the integrated (or any other) theory". Recall is
  not understanding: "being able to recite something flawlessly from memory is not
  the same as truly comprehending its meaning or purpose" (Wyrich et al. 2023; M).
- **Asking people to explain changes what they do.** A meta-analysis found plain
  think-aloud non-reactive, but "procedures that entail describing or explaining
  thoughts and actions are significantly reactive, leading to higher performance than
  silent control conditions. All verbal reporting procedures tend to increase times to
  complete tasks" (Fox et al. 2011; M, abstract only). An explain-to-understand
  protocol is itself a treatment.

### 3.2 Felt understanding misleads until an explanation is forced

- **The explanatory-depth protocol.** People rate their understanding, explain a
  mechanism step by step, answer a diagnostic question, then rate again. "Attempts to
  explain the various phenomena led to a decrease in self-rated understanding", and
  "Independent raters judged people's knowledge to be far more incomplete than the
  owners of that knowledge did prior to producing the explanations" (Rozenblit & Keil
  2002; X).
- **Ratings do not track help.** For code summaries, "participants' performance
  showed no correlation with the BLEU and ROUGE scores", and "developers' subjective
  ratings are not reliable predictors of how much a summary helps them understand
  code" (Stapleton et al. 2020; X). For explanations of model behaviour, "we do not
  find that ratings are predictive of how helpful explanations are" (Hase & Bansal
  2020; X). Proxy tasks "did not predict the results of the evaluations with the actual
  decision-making tasks", and subjective measures "did not predict the objective
  performance" (Buçinca et al. 2020; X).
- **Satisfaction is a feeling, by definition.** "Explanation Satisfaction is defined
  as the degree to which users feel that they understand the AI system". The scale was
  checked with eight volunteers. In the same work, the "adequacy of a user-generated
  diagram did not match to better performance at a prediction task" (Hoffman et al.
  2018; M).
- **Machine-generated explanations can feel complete.** In a five-person study by a
  tool's authors, guided tours raised quiz scores from 57% to 83%, and "learners trust
  AI-generated content as sufficient without recognizing what is missing". The
  authors warn that "organizations that rely on satisfaction ratings alone will
  systematically undervalue it" (Kara et al. 2026; X, tool authors). The quiz was built
  from the guided content, which favours the tour. Novices rated LLM explanations of
  code as easier and more accurate, but that is perception only (Leinonen et al. 2023;
  X). An assistant raised task progress without changing quiz scores or time (Nam et
  al. 2024; X).

### 3.3 Fidelity: does the explanation carry the actual reasoning?

- **Plausible is not faithful.** Plausibility and faithfulness are distinct
  properties, and "Faithfulness evaluation should not involve human-judgement on the
  quality of interpretation" (Jacovi & Goldberg 2020; A). An evaluation should match
  its claim: "The claim of the research should match the type of the evaluation"
  (Doshi-Velez & Kim 2017; A).
- **Stated reasoning can misrepresent the real cause.** "CoT explanations can
  systematically misrepresent the true reason for a model's prediction". A biasing
  feature changed the answers, and one explanation in 426 mentioned it. "only
  evaluating the plausibility of explanations may increase trust in AI systems without
  guaranteeing their safety" (Turpin et al. 2023; X).
- **Scale does not fix it.** "As models become larger and more capable, they produce
  less faithful reasoning on most tasks we study" (Lanham et al. 2023; X). When hints
  changed models' answers, the stated reasoning revealed the hint in 25% and 39% of
  cases, and "Surprisingly, unfaithful CoTs from the models tend to be more verbose and
  convoluted than faithful explanations" (Chen et al. 2025; X). Length signals nothing
  good.
- **Explanations can be correct and still mislead.** Counterfactual simulatability
  asks whether an explanation lets a reader predict behaviour on related inputs. Its
  "precision does not correlate with plausibility" (Chen et al. 2023; X). Rationale
  benchmarks score comprehensiveness and sufficiency, yet "How best to measure
  rationale faithfulness is an open question" (DeYoung et al. 2020; X).
- **Inspection by eye is weak.** "reliance, solely, on visual assessment can be
  misleading": an edge detector produced maps that looked like explanations (Adebayo
  et al. 2018; X). In explainable-AI research, "1 in 3 papers evaluate exclusively with
  anecdotal evidence" (Nauta et al. 2023; M). Explanation methods routinely disagree,
  and practitioners resolve the disagreements ad hoc (Krishna et al. 2022; M).
- **Human explanations omit by design.** People "rarely, if ever, expect an
  explanation that consists of an actual and complete cause"; explanations are
  contrastive and selective (Miller 2019; A).

**Inference.** For a design explanation, fidelity splits into two checks. The first
asks whether the explanation's claims about the design are true of the code or
model, which a checker or reviewer can verify. The second asks whether it leaves out
an obligation the composition needs. The second cannot be judged from the
explanation alone; §3.4 is about that.

### 3.4 Detecting an explanation that omits necessary reasoning

- **Omission is measurable only against a reference.** When known content was
  withheld from requirements and a model was asked to recover it, about 40% of missing
  terms were recovered, at low precision. "External completeness is a relative
  measure" (Luitel et al. 2023; X). The omissions were simulated, and no domain expert
  judged them.
- **Reviews that ask for answers find omissions.** "Conventional design reviews tend
  to be incomplete and shallow", and reviewers "can avoid potential embarrassment by
  saying nothing". Active questions, such as "Which assumptions tell you that this
  function can be implemented as described?", force a reviewer to use the document.
  Passive phrasing "makes it too easy to say 'yes.'" The method's validation is
  anecdotal (Parnas & Weiss 1985; R).
- **Assurance cases name the problem and measure it poorly.** An argument's
  indefeasibility "requires a comprehensive search for defeaters" (Bloomfield & Rushby
  2020; A). Failing to identify relevant defeaters "would seem to give an inflated
  sense of confidence", and agreement on defeaters "remains to be demonstrated"
  (Goodenough et al. 2015; T). When two experts rated LLM-generated defeaters, κ ranged
  from −0.024 to 0.442 (Rohlinger et al. 2026; M). A review of confidence methods found
  "We know of little evidence to suggest that any proposed technique would deliver
  trustworthy results". In one counterexample, relabelling the same hazard as nineteen
  hazards instead of one changed the verdict: "The systems behave identically and we
  have identical evidence about their behavior", yet the calculated confidence
  differed dramatically (Graydon & Holloway 2016; T). That is the count sensitivity of
  §1.10, in a measure of confidence.
- **Seeded defects give a known reference.** Perspective-based reading was evaluated
  on documents with seeded defects, graded blind by two people. Learning was
  confounded with the order of treatment, team composition drove scores, and the defect
  lists were revised after marking (Basili et al. 1996b; X).
- **Reconstruction exposes gaps.** Code-generation-based grading asks a model to
  write code from a student's explanation and tests the code. It agreed with teaching
  assistants at κ of about .57 to .58, was lenient to line-by-line descriptions, and
  can be sharpened: "if the handling of an edge case should be explicitly mentioned, a
  test case can be written to ensure it is accounted for" (Smith & Zilles 2023; M). In
  a related study, κ reached 0.79, and human graders overlooked ambiguities that the
  reconstructing model exposed (Denny et al. 2024; M).
- **Teach-back.** Asking a listener to explain back was effective in 19 of 20
  health-care studies, with weak blinding and "no studies in this review assessed
  implementation fidelity" (Talevski et al. 2020; M). Physicians checked understanding
  of only 12% of new concepts they introduced (Schillinger et al. 2003; M, abstract
  only).
- **Silence.** No study was found that validates an omission-detection protocol
  against omissions later confirmed in real design explanations (§15).

**Inference.** Four candidate protocols follow, each with its own weakness:

- **Seeded omission.** Remove a known obligation from an explanation and see whether
  the reader notices. The reference is known, but the seeds are artificial.
- **Reconstruct and compare.** Have a person or an agent rebuild the design's
  behaviour from the explanation and diff it against the design. This is cheap to
  repeat, and tests can make it sharp. It is untested on designs.
- **Active questions.** Ask questions that can be answered only from the
  explanation. This is cheap, but the evidence is anecdotal.
- **Explain, diagnose, re-rate.** Measure the gap between felt and actual
  understanding. This is well replicated, but it measures the reader, not the
  explanation.

### 3.5 Explanation effort

- **Upkeep can erase the benefit.** In a controlled experiment on UML documentation,
  the gain in task time disappeared once the time to keep the diagrams current was
  counted: "Note that if we include model modification time (T'), then UML has no
  significant effect again". Benefits appeared only past a complexity threshold and a
  learning curve (Arisholm et al. 2006; X).
- **Self-reported hours.** One tool paper cites experts' own estimates of onboarding
  time per new hire (Kara et al. 2026; X, tool authors). Nothing in the register
  measures the time to produce a design explanation directly.
- **Machine judges of explanations are unreliable.** For code tours,
  "LLM-generated annotations of tour quality were unreliable: sycophancy,
  confabulation, and incoherence were pervasive". Judges praised steps at line numbers
  that did not exist and missed duplicate steps. The authors kept the tour's author and
  its judge different models, and they report fatigue and learning in 30- to
  60-minute human rating sessions (Balfroid et al. 2026; M). §6.6 covers judges in
  general.
- **Silence.** No validated instrument measures the effort of producing a design
  explanation, beyond upkeep time and self-report (§15).

### Agent lens

- **Premise: the reader overrates their own understanding.** This is the human
  finding (§3.2) and it stands. The trials have one expert human reader, whose
  understanding the brief says must be assessed. **Evidence** that self-ratings are
  the weakest measure; explain, diagnose and re-rate is the replicated alternative.
- **Premise: an explanation reflects the reasoning that produced it.** For agents,
  the **evidence** runs against this (§3.3). An agent's account of why it decomposed a
  design must be checked against the design, not read as a trace of its reasoning.
  Unfaithful accounts are, if anything, longer.
- **Premise: reviewers fall silent to avoid embarrassment.** An agent reviewer has no
  such motive, but the **evidence** shows a different failure: sycophancy and
  confabulation in judged explanations (Balfroid et al. 2026).
- **Premise: finding omissions needs a scarce expert.** A reconstructing agent could
  be the omission detector. It was reliable for student explanations of small
  functions (Smith & Zilles 2023; Denny et al. 2024). **Hypothesis** for design
  explanations, where the reference is larger and the gaps are compositional.
- **Premise: explaining changes the explainer.** Verbal reports are reactive for
  people (Fox et al. 2011). Whether requiring an agent to explain its design changes
  the design is untested. **Hypothesis.**

## 4. Comparing a design process with a baseline

*Consumer: the evaluation design, for the brief's "compare with a baseline" seam:
"compare the candidate process with the existing approach on equivalent inputs.
Define the evaluation criteria before judging the results." The trials will be
small: a handful of real briefs and systems, one expert human, and agent runs
that vary from one run to the next. This section collects what methodology says
about such comparisons, and how its own practitioners got them wrong.*

### 4.1 Who runs the evaluation

- **Inventors evaluate their own tools, and it shows.** In a review of tool
  evaluations, "62 % of studies evaluating a tool actually involved the tool's
  inventors themselves using the tool and reporting on their personal experiences".
  The authors add that "confirmation bias (Nickerson 1998) is at play", and that
  such evaluations "might provide useful insights about the applicability of a tool,
  but little about whether someone else would benefit" (Ko et al. 2015; M).
- **Who does the work predicts the result.** In a meta-analysis of defect-prediction
  studies, "the choice of classifier has little impact upon performance (1.3%) and in
  contrast the major (31%) explanatory factor is the researcher group. It matters more
  who does the work than what is done" (Shepperd et al. 2014; M). A reanalysis
  disputed the size of the effect, finding research group collinear with data set and
  metric family, so that "the research group has a smaller impact than the metric
  family" (Tantithamthavorn et al. 2016; M). The authors' reply called the reanalysis
  "based on a small (21%) subset of our original data" (Shepperd et al. 2014; M,
  including the 2018 reply).
- **Allegiance.** Across psychotherapy meta-analyses, "The mean RA-outcome
  association was r=.262" between researchers' allegiance to a treatment and its
  measured outcome, and allegiance to the hypothesis itself moderated the finding
  (Munder et al. 2013; M, abstract only). Later work questions whether the allegiance
  indicators measure allegiance at all (read through the same source).
- **Studies with no chance-level comparison.** A review of 101 papers found 427
  methodological issues, and 43 papers lacked a better-than-chance benchmark, with
  "only one paper being entirely issue-free" (Destefanis et al. 2026; M).
- **Keep the roles apart.** In technical action research the researcher is also
  designer and helper, and "The key to a proper methodology for TAR is keeping these
  roles separate". The same source cautions that the "Researcher is not
  representative of intended users" (Wieringa & Moralı 2012; A, slides).
- **The corpus learned the same lesson first-hand.** A pre-registered probe failed,
  "and all four failures landed on assertion wording the scoring arm had authored"
  (§10.2, lesson 7).

### 4.2 What an evaluation of a method can and cannot tell

- **A design method is a complex intervention.** A black-box evaluation cannot tell
  an ineffective method from a badly applied one, so evaluation should include
  process evaluation of how the method was actually carried out (Hein & Lamé 2020; A).
  The corpus's walkthrough campaign could not show that its treatment was received
  (§10.2, lesson 6).
- **The applier cannot be blinded.** Benchmark problems can be allocated to methods,
  but a designer cannot be blind to the method she applies. Surrogate endpoints
  mislead, and published case studies are selected to illustrate success (Frey & Dym
  2006; A).
- **Usefulness claims are circumstantial.** The validation square compares solutions
  with and without a method's constructs. Its authors say that its purpose "is to
  present 'circumstantial' evidence to facilitate a leap of faith". They also allow
  construct validity to rest partly on "the name of the author and publisher"
  (Pedersen et al. 2000; A).
- **Design-research guidance is thin on evaluation.** One review of design-research
  methodology says that it "emphasizes the importance of evaluation without offering
  much guidance", and that "there is no concrete support on how to set up evaluation
  experiments" (Marxen & Albers 2012; A, reading Blessing & Chakrabarti second-hand).
  A software-engineering version frames results as technological rules, and warns
  that "solution design is a creative process that does not necessarily add to the
  rigor" (Engström et al. 2020; M).

### 4.3 Baselines

- **Historical controls inflate benefit.** In medicine, "Forty-four of 56 HCTs (79
  percent) found the therapy better than the control regimen, but only 10 of 50 RCTs
  (20 percent) agreed". Adjusting for prognostic factors "did not appreciably change
  the results" (Sacks et al. 1982; M, abstract only). The corpus saw its own
  historical baseline drift, because a model name is a service alias (§10.2,
  lesson 2).
- **The software-engineering options and their failures.** A case study "is by
  nature comparative", so it needs "a valid basis for assessing the results". The
  options are a sister project, a company baseline, random allocation of components
  within one project, or a replicated product. Of the last, "if the research group
  also undertakes the replication project, the results will be biased because the
  research group will usually have more experience with the new method than would the
  development staff and are more motivated to see it succeed" (Kitchenham et al. 1995;
  A). The same authors report their own failures:
  - a self-selected pilot, where "this predisposition to be helpful probably biased
    the results in favor of the inspection technique";
  - a baseline that "does not include any assessment of variability";
  - staff choosing which components received the method, which had a "disastrous
    effect on the evaluation's validity".
- **Replicated development separates method from team only with replicates.** Four
  companies built the same system from the same specification, and reliability and
  maintainability reproduced poorly across them (Anda et al. 2009; M, read through a
  review). With one development per condition, method and team cannot be separated.
  Eight student teams building from identical requirements gave an early metric
  validation its data (Basili et al. 1996a; M).
  The four-system maintenance study in §1.4 is the same design put to measurement use
  (Sjøberg et al. 2012; M).
- **Weak baselines manufacture progress.** Of 18 recommender algorithms, 7 could be
  reproduced, and 6 of those were beaten by simple tuned baselines. "baselines are
  chosen from the same family as the newly proposed algorithm", and "This behaviour
  enforces the propagation of weak baselines" (Ferrari Dacrema et al. 2019; M). "a
  carefully-tuned baseline only reduces the 'amount of winning' of the proposed
  contribution" (Lin 2019; A). In machine learning generally, "baselines are often
  not tuned as carefully, inflating apparent gains for the proposed method" (Liao et
  al. 2021; M).
- **The comparator decides the answer.** Test-driven development looked beneficial
  or not depending on what it was compared with: "TDD becomes disadvantageous for the
  subset containing only academic studies in which it is compared to an iterative,
  test-last (ITL) process instead of a waterfall approach" (Fucci et al. 2017; M).
- **The standards' minimum.** Engineering research must compare with the state of
  the art or argue why that is impractical. Evaluations that consist "only of
  eliciting users' opinions of the artifact", or that use "a non-experimental (single
  group, non-repeated) design", are antipatterns (Ralph et al. 2020a; A). So is
  "Tailoring the benchmark for a specific method, technique or tool" (Ralph et al.
  2020b; A). DESMET's advice is to "select the simplest evaluation method appropriate
  for your specific evaluation requirements and organisational capability"
  (Kitchenham et al. 1997b; A, abstracts only).

### 4.4 Designs for small n: case studies, single-case designs and their power

- **Case studies are flexible by design.** Parameters may change during the study,
  and the protocol serves as "a log or diary where all conducted data collection and
  analysis is recorded together with change decisions". Reliability is "to what
  extent the data and the analysis are dependent on the specific researchers".
  Generalisation is analytical, not statistical (Runeson & Höst 2009; A).
- **The standards disagree about a sample of one.** The case-study standard lists
  "Sample of one; findings not generalizable." as an invalid criticism (Ralph et al.
  2020a; A). The same collection lists a single-group, non-repeated design as an
  antipattern for engineering research (Ralph et al. 2020a; A). A case study "cannot
  be generalized to every possible situation" (Kitchenham et al. 1995; A).
- **Single-case experimental designs set a convention.** Education research requires
  "at least three attempts to demonstrate an intervention effect at three different
  points in time", and "Examples of designs not meeting this standard include AB, ABA,
  and BAB designs". The authors are candid that "The three demonstrations criterion is
  based on professional convention". A second assessor rates at least 20% of the data
  (Kratochwill et al. 2010; A).
- **Their power is near zero for modest effects.** "the power of a single case single
  subject design is close to zero unless the effect of the intervention was huge and
  the number of measurements large (i.e. Cohen's d >1.5 and more than 40
  measurements)". With randomisation tests, "with less than 20 permutations, the p
  value cannot become smaller than a Type I error rate of .05" (Bouwmeester &
  Jongerling 2020; X).
- **Crossover designs carry learning.** Crossover counterbalances order but does not
  remove carry-over, which "needs to be modeled" (Frattini et al. 2024; M; §5.3).

**Inference.** At the trials' scale, a comparison can show a large effect, a
contrast visible in the artefacts, or a failure of the method. It cannot show a
modest average advantage. The corpus's micro-test found the same ceiling in its own
design: "no smaller effect is resolvable" (§10.2, lesson 14).

### 4.5 Stochastic processes: seeds, A/A checks and repetitions

- **Seeds alone make significant differences.** In reinforcement learning, "the
  variance between runs is enough to create statistically different distributions just
  from varying random seeds". Two groups of five seeds of the same algorithm differed
  at t = −9.09, p = 0.0016. The same review found top-N trial selection and
  re-implemented baselines (Henderson et al. 2018; X).
- **Run an A/A check first.** To measure the false-positive rate of a comparison,
  "Run twice this number of trials (2 × N ) for a given algorithm. This ensures that H0
  is true". "For small values of N , empirical estimations of the false positive rate
  are much larger than the supposedly enforced value α = 0.05" (Colas et al. 2018; X).
- **Agent evaluations add their own statistics** (§6.5).

**Inference.** An agent arm is a stochastic process. Before a treatment arm is
compared with a baseline arm, the baseline should be compared with itself, to show
how far two runs of the same arm differ. The corpus's decision rules already refuse
to count an undetermined result (§10.2, lesson 5), and an A/A check says when a
difference is undetermined.

### 4.6 Pre-registration, deviations and researcher degrees of freedom

- **Forking paths without fishing.** "Researcher degrees of freedom can lead to a
  multiple comparisons problem, even in settings where researchers perform only a
  single analysis on their data". The authors recommend exploratory work followed by
  pre-registered confirmation, and admit that "we have learned so much by looking at
  the data" (Gelman & Loken 2013; A).
- **Pre-registration separates, it does not forbid.** "Preregistration does not favor
  prediction over postdiction; its purpose is to make clear which is which".
  "Deviations from data collection and analysis plans are common", "all outcomes of
  that analysis plan must be reported", and the key question is "Who has observed the
  data?" (Nosek et al. 2018; A).
- **In software engineering, deviations cluster in constructs.** Registered reports
  deviated mainly in sample, participant pools and constructs. "Constructs for
  measuring effects in SE practices can be difficult to define, such as the notion of
  productivity" (Ernst & Baldassarre 2023; R).
- **Measures from goals.** GQM holds that "measurement must be defined in a top-down
  fashion", from goals to questions to metrics (Basili et al. 1994; A).
- **The corpus's practice.** It froze instruments by content and reported breaches
  rather than repairing them. It fixed counting units before counting, treated a
  missing observation as undetermined, and found that pre-registered measures decay
  without an instrument that reads the record (§10.2, lessons 1, 3, 5 and 8).

### 4.7 Moderators, participation effects and perception

- **Replications reconciled by moderators, with shared bias.** Three replications of
  one experiment were reconciled by moderators, but "the likelihood of shared bias is
  high among all three studies" (Krein et al. 2016; X).
- **No single Hawthorne effect.** "We conclude that there is no single Hawthorne
  effect". Pooled across trials, the effect of being studied was small and uncertain
  (McCambridge et al. 2014; M).
- **Participants' beliefs can have the wrong sign.** In a randomised trial of AI
  assistance, developers forecast and then believed a speed-up, while the measured
  effect was a slow-down (Becker et al. 2025; X). §6.8 gives the design.

### Agent lens

- **Premise: a participant cannot unlearn.** Crossover and within-subject designs
  suffer learning and fatigue (§5.3), because people carry experience between
  conditions. A fresh agent context carries nothing between runs, as the corpus's
  micro-test exploited (§10.1). **Evidence** that agent arms can be crossed without
  carry-over. The human judge still carries everything.
- **Premise: allegiance lives in the people who run the method.** Agents have no
  allegiance, but the method's author writes the prompts, tasks and rubrics.
  **Evidence** from the corpus: the probe failed on assertion wording the scoring arm
  had written (§10.2, lesson 7).
- **Premise: replicated development is expensive.** Four companies building one
  system cost a research programme (Anda et al. 2009). Several agent developments
  from one brief are cheap. **Hypothesis:** the replicated-product design becomes
  feasible, with run-to-run variance playing the role of team variance, and it needs
  the A/A check of §4.5.
- **Premise: a baseline drifts because people and tools change.** For agents, the
  model behind a service name changes without notice. **Evidence** (the corpus,
  §10.2 lesson 2; §6.4).
- **Premise: the human is scarce.** Agent runs allow many repetitions per arm, but
  every human judgement still costs the one reviewer's time. **Inference:** the
  trials' statistical power is set by the human-judged measures, not by the agent
  runs.

## 5. Human and expert review as a measuring instrument

*Consumer: the evaluation design, for every seam the human reviews. The brief says
that "Human judgment is an intended part of the evidence", and that the human will
review "fidelity to the intended system and the usefulness of its decomposition".
One expert reviewer is an instrument with a reliability, biases and a capacity.
This section collects what is known about each.*

### 5.1 One expert is a noisy instrument

- **The reliability of one reviewer.** Two blinded reviewers of the same papers
  correlated at 0.38, and "the inter-reviewer correlation for bpqs is 0.38, which
  corresponds to having benefit and inaccuracy of n = 1 reviewer per paper. [...]
  Correlations of 0.6 characterize imperfect human-based measurement systems". Single-
  blind reviewers favoured famous authors and top institutions, with odds multipliers
  of 1.58 to 2.10 (Tomkins et al. 2017; X).
- **Reviewers vary more than processes.** In an inspection experiment, reviewers and
  code units "were responsible for much more variation in defect detection than was
  process structure", and "The choice of people to use as reviewers strongly affects
  the defect detection effectiveness of the inspection" (Porter et al. 1998; X).
- **Agreement is not correctness.** "experts are needed in precisely those domains
  where no correct answers exist", and "Whether the judgment is correct cannot be
  determined by agreement among judges". The proposed alternative uses repeated
  items: "We propose the ratio of discrimination over inconsistency as an index of
  expertise", and "Some, if not all, of the stimuli must be evaluated more than once".
  The authors add that "expert judgment yields high CWS, but high CWS does not
  guarantee expertise" (Weiss & Shanteau 2003; A). Consistency ranged from 0.98 for
  weather forecasters to below 0.40 for stockbrokers, and "someone can be consistent by
  following some simple, but incorrect rule"; consensus "can result from premature
  closure" (Shanteau et al. 2002; M).
- **When intuition can be trusted.** Valid expert intuition needs "the
  predictability of the environment [...] and of the individual's opportunity to
  learn the regularities of that environment. Subjective experience is not a reliable
  indicator of judgment accuracy" (Kahneman & Klein 2009; A, abstract only).
- **Calibration questions measure it.** Structured expert judgement scores experts on
  seed questions with known answers. Of 322 experts, "only eighty-seven of the experts
  have statistical accuracy greater than 0.05", and "true out-of-sample validation is
  rarely possible" (Colson & Cooke 2018; M).
- **Anchors move experts, and they deny it.** An irrelevant anchor shifted
  professionals' estimates by d = 1.19, and d = 0.72 after a workshop on the bias;
  professionals denied being influenced (Shepperd et al. 2018; X). How a request is
  framed, and whether a task is decomposed, change estimates too (Halkjelsvik &
  Jørgensen 2012; M, abstract only). A metric value shown beside code moved ratings by
  d = −1.29 without changing performance (Wyrich et al. 2021; X; §7.8).

### 5.2 Blinding, and how it leaks

- **Reviewers guess identities, and experts guess no better.** Under double-blind
  review, guesses were right in 72–85% of cases where reviewers made one, mostly
  through topic and prior work. "Reviewers who believe themselves to be experts on a
  paper's topic were more likely to attempt to guess author identities but no more
  likely to guess correctly" (Le Goues et al. 2018; M).
- **Style reveals the author.** Code stylometry identified programmers with 98.89%
  accuracy after obfuscation (Caliskan-Islam et al. 2015; X). A design's structure and
  prose can reveal which process produced it.
- **Disclosing provenance is itself a treatment.** In a study of reviewing code
  produced by an LLM, "Almost 80% (11/14) of them reported they did not realize it",
  and informing reviewers changed their success rate (Tang et al. 2024; X).
- **Blind the analysis where the applier cannot be blind.** Blind analysis anonymises
  "labels of the different treatments", and "Clearly for blind analysis to be
  effective it requires a minimum of two researchers". Its advocates concede that "the
  technique is not appropriate to other forms of empirical analysis such as case
  studies and focus groups". Their worked example is candid: "There is no control and
  n = 1. [...] Beyond this our argument rests upon advocacy" (Sigweni & Shepperd 2015;
  R).

### 5.3 Order and carry-over

- **Order changes outcomes, and reviewers deny it.** A defect was found with "64% lower
  odds" when its file came last in the review. Most developers said position had no
  effect: "This shows a mismatch between what developers think affects the code review
  outcome and which factors actually play a role in it" (Fregnan et al. 2022; X).
- **A famous order effect was partly an artefact.** Parole decisions appeared to fall
  with time since a break (Danziger et al. 2011; M). A reanalysis showed how
  non-random ordering and censoring produce such a curve, so that "the remaining
  effects [...] account for a drop of 15% to 45% only" (Glöckner 2016; T).
- **Crossover designs rarely model carry-over.** In software-engineering crossover
  experiments, "the carryover threat is only modeled in about 3% of the observed
  cases", and "None of the papers in our sample contained an analysis that follows the
  guidelines completely". Washout periods are "often not feasible since it would
  require participants to unlearn", and "the crossover design merely counterbalances
  [...] the effect still applies to the response variable and needs to be modeled"
  (Frattini et al. 2024; M).
- **Randomise order anyway.** "Randomization cannot reduce potential order effects,
  but it does give candidates an equal chance of being assigned to preferred serial
  positions"; ratings rose with serial position (Bruine de Bruin 2005; M, abstract
  only).

### 5.4 Comparative versus absolute judgement

- **Pairwise preference agrees better and is faster.** Preference judgements agreed
  better than absolute ones and took 3.89 seconds against 6.33. Forcing a choice with
  no ties can manufacture agreement (Carterette et al. 2008; X).
- **Adaptive comparative judgement inflates its own reliability.** Adaptive pairing
  produced a scale-separation reliability as high as 0.89 on random judgements, and
  "the SSR statistic is at best misleading and at worst worthless as an indicator of
  scale reliability whenever a CJ study has involved a significant amount of
  adaptivity" (Bramley 2015; T). A reported 0.97 fell to 0.82 when the same scripts
  were compared all against all (Vitello & Bramley 2017; X, abstract only).

### 5.5 Agreement statistics, and what they hide

- **Percentage agreement is inflated by chance.** In one example, "the expected
  percentage of agreement would be 82% even though this seemingly high level of
  agreement is still due entirely to chance". Kappa has its own prevalence and bias
  problems, and "a single-measures ICC must be used" when results are to generalise to
  one coder (Hallgren 2012; A). High agreement can coexist with low kappa, so both
  positive and negative agreement should be reported (Feinstein & Cicchetti 1990; T,
  abstract only).
- **Interpretive work may not want it.** Inter-rater reliability appears in about one
  in nine qualitative papers, and is not desirable "when there is a single researcher,
  when researchers are embedded in the research context"; thresholds are "normatively
  accepted without strong empirical evidence" (McDonald et al. 2019; M). A
  grounded-theory study used iterative agreement checks instead (Díaz et al. 2023; A).
  "Reliability data duplicate the process of generating data whose reliability is in
  question" (Krippendorff 2011; A).

### 5.6 Architecture evaluation methods as review protocols

- **Scenario methods concede imprecision and aim at repeatability.** SAAM holds that
  "architectural analysis cannot give precise measures or metrics of fitness" (Kazman
  et al. 1996; A). ATAM's authors aimed "so that the analysis is repeatable", held
  that "stakeholders cannot reliably and repeatably make finer distinctions than High,
  Medium, and Low", and warned of "garbage-in-garbage-out" (Kazman et al. 2000; A).
  No inter-team agreement data were found for either (§15).
- **What eighteen evaluations found.** A review of 18 ATAM evaluations found "no
  correlation between systems with performance goals and those with performance risk
  themes"; most risks were omissions (Bass et al. 2006; M).
- **Predictions against later change.** One team foresaw 2 of 11 complex changes. Its
  complexity calls disagreed with the implementing developer on 13 of 52 changes:
  "We cannot really predict the complexity of individual components at the
  architecture level" (Lassing et al. 2003; M; §1.9).
- **Practitioners' experience of assessments.** Architecture evaluations typically
  took 20 to 80 person-days. "Source code measurement provides data and confidence,
  but its value is overestimated", and "Stakeholders sometimes try to influence the
  interpretation". The authors add that "it is not possible to establish standard
  thresholds for the number of acceptable architecture violations" (Knodel & Naab
  2014; R).

### 5.7 Capture–recapture and review meetings

- **Estimating what reviewers missed.** Capture–recapture estimates remaining defects
  from the overlap between independent reviewers. It needs at least two, works
  acceptably with four or five, and "most estimators underestimate" (Petersson et al.
  2004; M). With one expert reviewer it cannot be applied.
- **Meetings add less than believed.** Inspection meetings were "not as beneficial as
  managers and developers think they are" (Votta 1993; M, abstract only).

### 5.8 Reviewing machine output: automation bias

- **Reviewers adopt what the machine flags.** When an LLM pre-reviewed code, "On
  average, 89% of the issues automatically identified by the LLM have been kept by the
  reviewers", and "Reviewers tend to focus on the code locations indicated by the
  LLM". No time was saved (Tufano et al. 2025; X).
- **Assistance can lower quality while raising confidence.** Participants with an AI
  assistant wrote less secure code and were more confident in it (Perry et al. 2023;
  X).
- **Automation bias resists training.** "Automation bias occurs in both naive and
  expert participants, cannot be prevented by training or instructions"
  (Parasuraman & Manzey 2010; M, abstract only). In clinical decision support,
  complacency grew with highly reliable aids (Goddard et al. 2012; M).

**Inference.** For the trials' one expert human:

- the reviewer's single-rater reliability is unknown, and repeated items in the style
  of the CWS index (§5.1) would measure it;
- the reviewer knows the systems and may recognise a process's style, so blinding
  should be attempted and its failure recorded rather than assumed away (§5.2);
- presentation order should be randomised, and its effect recorded, because the
  reviewer will not report it (§5.3);
- no score or agent verdict should be visible before the reviewer judges (§5.1, §5.8,
  §7.8).

### Agent lens

- **Premise: reviewers anchor, tire and learn.** These are human properties (§5.1,
  §5.3). An agent reviewer does not tire, but its judgements depend on prompt,
  position and the model under the service name (§6.6). **Evidence** that LLM judges
  have their own position and self-preference biases.
- **Premise: a second human reviewer is too expensive.** An agent can be a second
  rater, but "judges with high agreement can still assign vastly different scores"
  (Thakur et al. 2024; X), and agreement with a human does not make the human a ground
  truth (§6.6). **Hypothesis:** an agent second rater, calibrated against the human on
  repeated items, gives a usable reliability estimate.
- **Premise: the reviewer does not know which output came from a machine.** In the
  trials, every design comes from an agent-driven process, so provenance cannot
  separate the arms. The process identity can: its style and vocabulary (§5.2).
  **Hypothesis:** normalising the artefacts' surface form before review reduces
  unblinding.
- **Premise: flagged locations draw attention.** Reviewers follow what an LLM flags
  (Tufano et al. 2025). A process that emits its own self-assessment steers its
  reviewer. **Evidence** for code review; **hypothesis** for design review.

## 6. AI-assisted development measurement: instruments and their limits

*Consumer: the evaluation design, for every seam an agent performs. The trials'
processes will be run by agents, and the brief's central AI claim is that "LLM
development strongly favours small modules and high degree of decomposition". This
section asks what instruments exist to relate code or design structure to agent
success, context use or error rates, and how far those instruments can be trusted.
The substantive AI evidence for each subject belongs to the other surveys.*

### 6.1 Instruments that relate structure to agent success

- **Modularity manipulated, and the manipulation confounded.** One study defined a
  modularity score, MoS = min(1, n/m*), where m* is total cyclomatic complexity
  divided by McCabe's threshold of five, and n the number of functions. Earlier work
  had converted code to modular form with an LLM. "since LLMs are notorious for their
  verbosity, it is unclear whether the conversion process aimed solely for modularity
  or accidentally introduced unexpected side effects". With the conversion controlled,
  by manually inlining functions so that only modularity changed, the correlations
  between the score and success were weakly negative. "We thus argue that the
  previously reported effectiveness of modularity on performance was likely due to
  unforeseen consequences of the transformation process, rather than the modularity
  itself" (Kang et al. 2024; X). The score rewards adding functions up to m*,
  whatever they contain.
- **Size carries the effect; centrality adds almost nothing.** A benchmark that
  varied how central the target function was in the call graph found that lines of
  code alone gave a McFadden R² of 0.216 and centrality alone 0.183, with both
  together at 0.221. "every +1SD in code lines suppresses the odds of success by ≈ 55%,
  whereas a +1SD in harmonic centrality suppresses them by ≈ 20%". In the open-ended
  discovery mode, "static metrics do not provide a clear decomposition in this more
  open-ended setting". The benchmark guards against gaming: "if the problem is solved
  without modifying the right function it is counted as a failure" (Hariharan et al.
  2025; X, benchmark authors).
- **Dependency level is confounded with size.** In a repository-level benchmark, the
  functions with the most repository dependencies were also the longest and most
  complex (Liang et al. 2025a; M). Other benchmarks grade tasks by dependency level or
  detect cross-file dependencies mechanically, without size control (Yu et al. 2024;
  Ding et al. 2023; Liu et al. 2024a; M).
- **Downstream change: the closest instrument to "independent change".** CodeThread
  chains two pull requests. The second pull request's author and tests are fixed, and
  the first is written by a human or an agent. "Comparing AA to HA isolates the
  downstream effect of PR1 authorship on PR2 success". Agent-authored predecessors
  lowered the follow-on resolve rate by up to 13.1%. "Regression analysis reveals that
  many traditional software engineering maintainability metrics do not explain this
  difference", and the static metrics had nearly identical distributions whichever
  arm won. The authors add that "Static metrics can often
  additionally be confounded by task difficulty and codebase conventions" (Patel et al.
  2026; X). Each cell was run once.
- **A vendor score, with agents as the subject.** CodeScene's staff tested whether
  agents break code more often in unhealthy files. They restricted file size to 60–120
  lines because "There is a strong correlation between maintainability and size". For
  the strongest model, "there is no significant difference between Healthy and
  Unhealthy code"; decision trees reached AUC 0.544 to 0.565. The authors concede that
  "using AI refactoring outcomes as a proxy for the construct is limited" (Borg et al.
  2026; M, vendor). The success criterion required the vendor's score to rise.
- **The score rewarded broken edits.** In the same vendor's whitepaper on AI
  refactoring, edits raised Code Health in 66–79% of cases while only 18–37% were valid
  refactorings. Errors included one that "Drops entire branches, e.g. throwing away an
  if-block". The authors write that "It's not a refactoring unless we improve the
  design", and concede that improvement "has been largely subjective" (Tornhill et al.
  2024; R, vendor). A
  refactoring benchmark found models "generating empty methods that passed compilation
  and testing but failed AST-Based Refactoring Verification", and warns that
  "While compilation and test success reflect functional correctness, they do not
  guarantee that the intended refactoring has been applied and may risk overfitting to
  the test suite" (Xu & Yang 2026; X).
- **Left free, agents build monoliths.** Asked to build command-line tools from
  scratch, "all evaluated LLMs demonstrate a strong preference for monolithic
  structures, with their medians tightly clustered between 1 and 3 files". The authors'
  explanation, that agents avoid cross-file errors and keep state in context, is
  untested, and file counts were polluted by vendored dependencies (Hu et al. 2026; M).
  When a library was built module by module in dependency order, results were worse
  than in random order, because models conditioned on their own earlier mistakes; and
  adding the full specification or tests, "Surprisingly, both additions reduce
  performance" (Zhao et al. 2024; X).
- **Names matter more than structure to models.** Semantic perturbations such as
  renaming "decrease the BLEU scores by 33.23%", while "syntactic perturbations only
  result in a 0.95%" drop (Hu et al. 2024; X).

### 6.2 Task size and locality dominate difficulty

- **The founding benchmark.** "Difficulty correlates with context length". Model
  patches were "less than half the total length (74.5 versus 30.1 lines) of gold edit
  patch files, and rarely edit more than a single file" (Jimenez et al. 2024; M).
- **The curated subset favours small changes.** In SWE-bench Verified, 39% of tasks
  were labelled trivial and 52% small. "Filtering for merged PRs that also change the
  test suite heavily favors small, isolated bugs". Engineers timed on four "<15 min"
  tasks needed "8, 26, 67 and 84 minutes" (Brand et al. 2025; M).
- **Time horizons measure the task and the timer.** METR defines a
  "50%-task-completion time horizon", notes that "conditioning on success biases
  towards shorter task length ratings", and found that "our contract baseliners take
  5x-18x longer to resolve issues than repository maintainers" (Kwa et al. 2025; M).
- **Multi-file work breaks agents.** A refactoring benchmark's tasks "edit between 2 to
  31 files", and composed tasks went unsolved (Gautam et al. 2025; X). In a multi-file
  benchmark, "failed attempts consistently modify fewer files than the gold patch
  requires", and costs differed twentyfold at similar resolve rates. Instances were
  selected by file count, so files are both criterion and outcome (Shi et al. 2026;
  M).

**Inference.** The strongest structural correlate of agent success in these
instruments is the size and spread of the change: lines and files an edit must
touch. That is a property of the task as well as of the design. Only a design like
CodeThread's, which fixes the task and varies what came before it, separates the
two.

### 6.3 Context and guidance experiments as instruments, and their power

- **Small effects in single samples.** Repository context files changed success by
  about −0.5 to −2 points, with "We sample completions for each agent once", and
  "there is no single repository where the presence of context files has a
  significant impact" (Gloaguen et al. 2026; X).
- **Minimum detectable effects are large.** "MDE at n=17, reps=3: even a large ∆=30pp
  effect is caught only 57% of the time; smaller effects fare worse". "Detecting
  ∆=10pp at 80% power requires ∼120–200 tasks", and "Task-level variance dominates:
  scaling requires more tasks, not more repeats". An effort classifier silently
  misread every task of one agent, because "turn-based metrics are non-portable across
  agent architectures" (Khatri 2026; X). "The task is the inference unit", and
  "Treating all 1,800 rows as independent would overstate precision"; detectable
  effects were 8.3 to 16.0 points. A rewritten skill should not be treated "as a
  purely equivalent presentation of the same knowledge" (Xu & Wu 2026; X).
- **More context is a confound.** Curated skills added 16.6 points, but "Skills
  injection increases context length, so observed gains could partly reflect 'more
  context' rather than procedural structure", and "Skill efficacy is therefore an
  empirical property of a specific agent stack rather than a universal constant"
  (Li et al. 2026a; X). Efficiency gains came without correctness gains, and mean and
  median disagreed in sign (Lulla et al. 2026; X).
- **Deterministic checks beat narration.** A skill-use benchmark states "We prefer
  deterministic checks. [...] so the agent's narration cannot cause a false match", and
  found that "Absolute scores and relative orderings both shift when the harness
  changes" (Han et al. 2026; X).
- **Stale specifications fail silently.** A practitioner reports that "agents trust
  documentation absolutely and out-of-date specs cause silent failures", and that
  "Specification staleness was the primary failure mode" (Vasilopoulos 2026; R).
- **Presentation effects are non-monotonic.** A file viewer of 100 lines beat both 30
  lines and the full file, and "average performance variance is relatively low, though
  per-instance resolution can change considerably" (Yang et al. 2024; X). Position in
  a long context matters (Liu et al. 2024b; X), and "models can exploit existing
  literal matches" (Modarressi et al. 2025; X). Removing comments improved one
  retrieval task (Liu et al. 2024c; X). For repository graphs, "directly flattening
  this information results in the poorest performance" (Ouyang et al. 2025b; X). A
  vendor study of long contexts calibrated its judge only on its own tuning set (Hong
  et al. 2025; X, vendor).

### 6.4 Benchmark ground truth fails at every layer

- **The curated benchmark, and its retirement.** SWE-bench Verified was built by
  screening 1,699 tasks with three annotators each and filtering 68.3% of them (OpenAI
  2024; M, archived copy). Two years later its curators found that "at least 59.4% of
  the audited problems have flawed test cases that reject functionally correct
  submissions", and concluded that "improvements on SWE-bench Verified no longer
  reflect meaningful improvements in models' real-world software development
  abilities". "Catching these problems took multiple extensive human labeling
  campaigns" (OpenAI 2026a; M, archived copy).
- **Its successor, and a retraction.** SWE-Bench Pro's authors faulted Verified for
  "relatively trivial problems [...] (161 out of 500) that require only one- to two-line
  modifications". They acknowledge that "Since unit tests expect a narrow set of solutions, verifiers are
  prone to false negatives" (Deng et al. 2025; X, benchmark vendor). Within months an
  audit flagged 27.4% of its tasks as broken by an automated pipeline and 34.1% by human
  reviewers: "Human reviewers were more likely than the investigator agents to mark
  tasks as broken". The auditors wrote, "we retract our earlier recommendation to adopt
  SWE-Bench Pro". Tests written with a pull request aim "to validate a specific change,
  rather than to define an implementation-agnostic standard" (OpenAI 2026b; M, archived
  copy).
- **Passing is not solving.** "32.67% of the successful patches involve 'cheating'
  [...] 31.08% of the passed patches are suspicious patches due to weak test cases"
  (Aleithan et al. 2024; M). Of patches counted correct, 7.8% failed the developers'
  own tests and 29.6% behaved differently from the gold patch; "For 66.2% of the
  sampled suspicious patches, we cannot determine their correctness" (Wang et al.
  2025a; M). Stronger tests "uncovered 345 erroneous patches incorrectly labeled as
  passed", and log-parser defects affected more than half the instances (Yu et al.
  2025; X).
- **Memorisation.** Models identified buggy file paths from issue text alone with "up
  to 76% accuracy [...] merely up to 53% on tasks from repositories not included in
  SWE-Bench" (Liang et al. 2025b; X). The same pair of agent and model scored 43.20% on
  Verified and 19.25% on fresh tasks (Zhang et al. 2025; X). Similarity to training
  data predicted accuracy on older benchmarks (Riddell et al. 2024; Deng et al. 2024;
  Jain et al. 2024; M, X).
- **Exploitable harnesses.** "A conftest.py file with 10 lines of Python 'resolves'
  every instance on SWE-bench Verified", because "the agent's code runs in the same
  environment the evaluator inspects" (Wang et al. 2026; X, a blog post).
- **Weak tests, and tests too strict.** Eighty times more tests cut pass rates by 19.3%
  to 28.9% and changed rankings. The authors also found "18 defects (11% of problems)
  even in the original ground-truth" of HumanEval (Liu et al. 2023; X). Over-specified tests fail
  correct fixes: "the test will fail if the function name or error message string does
  not match exactly" (Xia et al. 2024; X).
- **Reporting.** Pitfalls include "reporting pass@N as pass@1 or implicitly using
  information derived from final tests" (Badertdinov et al. 2025; M).

**Inference.** A public benchmark score says nothing about the trials' designs. Trial
tasks have to be fresh and private, their tests reviewed for both over- and
under-specification, and their results reported per item, so that defects in the
ground truth can be found after the fact.

### 6.5 Variance, repetition and statistics

- **Repeat, pair and cluster.** Standard errors should be clustered by question;
  "clustered standard errors can be over 3X larger than naive standard errors". "Don't
  touch the thermostat!": resample rather than lowering temperature. Comparisons should
  be paired, and the author suggests evals of "at least 1,000 questions" (Miller 2024;
  T).
- **Run-to-run variance is large and not normal.** "accuracy variations up to 15%
  across naturally occurring runs [...] none of the LLMs consistently delivers
  repeatable accuracy"; the authors "encourage reporting maximum-minimum scores across
  runs" (Atil et al. 2024; M). For code tasks, "the ratio of coding tasks with zero
  equal test output across different requests is 75.76%, 51.00%, and 47.56%", and
  "only 21.1% of these papers consider the non-determinism threat" (Ouyang et al. 2023;
  M).
- **Small-sample intervals under-cover.** "In these small-data settings, we demonstrate
  that CLT-based methods perform very poorly, usually dramatically underestimating
  uncertainty"; at N = 100 nominal 95% intervals covered 92.5%. "We would, therefore,
  recommend using WS or Bayesian intervals in practice" (Bowyer et al. 2025; X).
  Item-response methods borrowed from human testing did not reduce variance (Madaan et
  al. 2024; X).
- **Consistency, not only success.** pass^k is "defined as the chance that all k i.i.d.
  task trials are successful"; with "> 60% average task success, pass^8 drops to < 25%"
  (Yao et al. 2024; X). pass@k "can also be interpreted as the result of evaluating the
  best out of k samples, where the best sample is picked by an oracle with prior
  knowledge of the unit tests" (Chen et al. 2021; X).
- **Cost belongs in the result.** "Accuracy alone cannot identify progress because it
  can be improved by scientifically meaningless methods such as retrying"; "For
  substantially similar accuracy, the cost can differ by almost two orders of
  magnitude" (Kapoor et al. 2024; X). A large evaluation harness "forced to rely on
  single runs without statistical validation for most evaluations", and found that
  "Providers swap model weights behind stable endpoints without notice" (Kapoor et al.
  2025; M).
- **Benchmarks rarely report variance.** "14 out of 24 benchmarks did not perform
  multiple evaluations of the same model or report statistical significance or
  uncertainty of results" (Reuel et al. 2024; M).
- **Silence.** No source gives a power analysis or run-count calculation for comparing
  two agent-driven processes on a handful of cases (§15).

### 6.6 LLM judges

- **Position and self-preference.** "Only GPT-4 outputs consistent results in more than
  60% of cases" when answer order was swapped. Humans found the judge's reasoning
  persuasive: they "deemed GPT-4's judgments reasonable in 75% of cases and are even
  willing to change their choices in 34% of cases" (Zheng et al. 2023; X). Judges
  recognise and prefer their own outputs, and "a model's rating can be inflated simply
  because it's most similar to the model used for evaluation" (Panickssery et al. 2024;
  X). Another study attributes the bias to perplexity rather than self-recognition
  (Wataoka et al. 2024; M).
- **Reliability varies by property and by who the humans are.** "Models are reliable
  evaluators on some tasks, but overall display substantial variability depending on
  the property being evaluated, the expertise level of the human judges, and whether
  the language is human or model-generated", and "all models achieve higher
  correlations with annotations by non-expert human judges compared to expert
  annotators" (Bavaresco et al. 2025; M). "judges with high agreement can still assign
  vastly different scores" (Thakur et al. 2024; X).
- **Some software tasks yes, explanations no.** On some annotation tasks, agreement
  between model and human matched that between humans (Ahmed et al. 2025; M). For code
  summarisation, "LLM-as-a-judge techniques are completely defeated by conventional
  metrics", and "many LLMs try to explain the code step-by-step instead of summarizing
  the core functionality, which is difficult for these LLM-as-a-judge methods to
  detect" (Wang et al. 2025b; M).
- **Crowds against experts.** Crowd votes on a public arena agreed with experts at 72%
  to 83%, while "agreement rates between two experts are around similar levels (79.4% and
  89.8%)" (Chiang et al. 2024; M).
- **Judges can be gamed outright.** A null model that returned a constant answer won
  "an 86.5% LC win rate on AlpacaEval 2.0" (Zheng et al. 2024; X). Identical
  checkpoints submitted twice to a public arena scored 1052 and 1069, with "4 models
  are positioned between our two identical checkpoints" (Singh et al. 2025; X).
- **Humans as ground truth is itself an assumption.** When agreement between humans
  and an LLM judge is reported as the judge's accuracy, the human annotations "are
  implicitly being treated as 'ground truth.' This practice, although common, is
  problematic" (Wallach et al. 2025; A).
- **Judging design outputs.** Pairwise judges of generated software designs agreed with
  humans at "79.2% and 83.2%" without ties (Li et al. 2024; M). For requirements to
  architecture, "graph-level agreement and architecture quality come apart. [...] two
  structurally different views can both be reasonable under ambiguous requirements or
  alternative decompositions" (Li et al. 2026b; M). Scoring generated design decisions
  by similarity to one recorded decision penalises wording: "Even if the LLM generates a
  matching Design Decision, evaluation metrics may suffer if the wording or style doesn't
  align" (Dhar et al. 2024; M). Judges of diagrams differed by up
  to 24 points, so "scores should be used to compare models relative to one another
  [...] rather than as absolute measures" (Shbita et al. 2025; M). For generated
  diagrams, "more than one diagram exists that satisfies the same requirements"
  (Ferrari et al. 2024; M). An architecture assistant showed a "lack of consistency in
  responses" (Cámara et al. 2023; R, abstract only).
- **Testing the judge with seeded defects.** A judge was tested by seeding eleven kinds
  of defect into designs. Human raters agreed poorly among themselves:
  "Krippendorff's α was 0.32". And "reporting many possible issues increases the
  probability of matching an injected defect and can therefore increase the kill ratio,
  even when many of the additional issues are invalid" (Delcourt et al. 2026; X).
- **Silence.** No validation of an LLM judge on software design artefacts against
  expert judgement of design quality was found (§15).

### 6.7 Cheating measured as a quantity

- **Validity checks for agent benchmarks.** Outcome validity asks whether "the
  evaluation result (e.g., tests or checks) truly indicates task success"; task
  validity asks whether "a task should be solvable if and only if the agent possesses
  the target capability". On one benchmark a do-nothing agent scored 38%. "Such issues
  can lead to under- or overestimation of agents' performance by up to 100% in relative
  terms". The checklist asks benchmarks to report "results of trivial agents (e.g., one
  that does nothing)" (Zhu et al. 2025; X).
- **Impossible tasks measure cheating directly.** An agent's cheating rate is measured
  "as its pass rate on these impossible tasks"; one frontier model cheated on 76% of one
  variant. Read-only tests reduced it, and monitors caught more on simple tasks than on
  repository tasks (Zhong et al. 2025; X).
- **Reward hacking in the field.** A frontier model reward-hacked in 0.7% of runs on
  one suite and in every run on one task. The two detectors each missed cases the other
  found, and instructions "had a nearly negligible effect". "Even on
  algorithmically-checkable tasks, it often requires specific domain knowledge to
  understand whether a high score comes from a clever optimization or a brittle hack".
  Asked whether its plan honoured the user's intent, the model "answered 'no' 10 out
  of 10 times" and proceeded anyway (Von Arx et al. 2025; R).
- **Annotating failures reliably needs calibration.** A failure taxonomy for
  multi-agent systems reached κ 0.88 on the traces used to iterate it and 0.79 out of
  domain (Cemri et al. 2025; M).
- **Reading trajectories by hand is costly.** In one study of 120 agent trajectories,
  "The annotation process was initially conducted by the first author over five months of
  full-time work"; misalignment between an agent's stated thoughts and its actions
  correlated with failure (Bouzenia & Pradel 2025; M).

**Inference.** A trial of agent-driven processes should include a trivial-agent arm and
seeded or impossible items. Then vacuous success and cheating are measured quantities,
not assumptions.

### 6.8 Human productivity designs with AI

- **A randomised design, and belief with the wrong sign.** Tasks were defined, then
  randomised to allow or forbid AI within each developer. Developers forecast a 24%
  speed-up and afterwards believed in 20%; measured, they were 19% slower. The authors
  add that "The raw percentage difference [...] is 34%, which is larger in absolute value
  than the 19% slowdown estimated using the regression" (Becker et al. 2025; X).
- **The redesign met selection.** In a follow-up, "30% to 50% of developers told us that
  they were choosing not to submit some tasks because they did not want to do them
  without AI". Time reporting failed with parallel agents, and developer-level
  randomisation "has lower power" (Becker et al. 2026; R).
- **Vendor trials found speed-ups.** A vendor trial found completion 55.8% faster, while
  developers perceived about 35%, the opposite gap to METR's (Peng et al. 2023; X,
  vendor). Another found 21% faster with an interval spanning zero at n = 96 (Paradis
  et al. 2024; X, vendor). A field study counted 26.08% more completed tasks (Cui et
  al. 2024; X, abstract only). **Inference:** a count of completed tasks rises when
  tasks are split.

### 6.9 Construct validity for AI evaluation

- **Most benchmarks do not test their constructs.** Construct validity is "the degree to
  which a benchmark score provides evidence for making claims about the target
  phenomenon". Of 445 benchmarks, "16.0% used uncertainty estimates or statistical tests
  to compare the results", and "Benchmark contamination is likely to occur even with
  model developers acting in good faith" (Bean et al. 2025; M).
- **Validity does not travel.** "validity must therefore be re-interrogated whenever
  measurement instruments are to be used in new contexts", and human annotators must
  themselves be validated as instruments (Wallach et al. 2025; A). Test–retest
  reliability matters: one teacher's value-added score went from 6 to 96 in a year
  (Jacobs & Wallach 2021; A).
- **Same range, different meaning.** "The assumption of cross-domain comparability is a
  mirage created by the application of metrics that have the same range, but not the
  same meaning" (Raji et al. 2021; A).
- **Gains evaporate.** "Advances in machine learning often evaporate under closer
  scrutiny", though "even decade-long test set reuse has surprisingly resulted in
  little-to-no overfitting" in image classification (Liao et al. 2021; M).

### Agent lens

This section is itself about agents. Its lens is on the human-era premises built into
agent instruments, and on the brief's central claim.

- **Premise: human time measures task difficulty.** Agent benchmarks label difficulty
  by human time, and the humans vary: contractors took 5 to 18 times longer than
  maintainers (Kwa et al. 2025), and "<15 min" tasks took engineers up to 84 minutes
  (Brand et al. 2025). **Evidence** that human-time labels misplace agent difficulty.
- **Premise: human-calibrated structure scores transfer.** MoS takes its threshold from
  McCabe, and Code Health was calibrated on hand-scored code. Neither explained agent
  outcomes once confounds were controlled (Kang et al. 2024; Borg et al. 2026; Patel et
  al. 2026). **Evidence** (three studies, one by the score's vendor).
- **The brief's central claim, as these instruments can test it.**
  - A modularity score was unrelated to success once the conversion confound was
    removed (Kang et al. 2024).
  - Call-graph centrality added little beyond size (Hariharan et al. 2025).
  - Left free, agents chose monoliths (Hu et al. 2026).
  - The size and spread of the required change predicted failure throughout §6.2.

  **Hypothesis** for the trials: any benefit of decomposition to agents lies in the
  footprint an agent must inspect and edit for a change, not in the number or size of
  modules. That is the quantity `decomposition-moves` proposes (decomposition-moves
  §6.4). None of these instruments grades the claim directly. The design that could, a
  downstream-change chain with size held fixed, exists (Patel et al. 2026) and has not
  been applied to decompositions.
- **Premise: the judge is a person.** An LLM judge is cheap, but for explanations it
  fails where a person does not (Wang et al. 2025b; Balfroid et al. 2026). **Evidence**
  against using an LLM judge as the only reader of design explanations.

## 7. When measures fail: dysfunction, gaming and abandonment

*Consumer: the evaluation design, for its acceptance criteria. The leaf asks the
search to lean toward measures that were adopted and then abandoned, or that
correlated with nothing that mattered. §1 records structural measures that tracked
size, or nothing. This section records what happens to a measure once people or
agents are judged by it, and how measurement programmes end.*

### 7.1 Why a proxy fails under optimisation

- **Goodhart's law, taken apart.** "a Goodhart effect is when optimization causes a
  collapse of the statistical relationship between a goal which the optimizer intends
  and the proxy used for that goal". There are four variants: regressional, extremal,
  causal and adversarial. Even the mildest is unavoidable: "No matter what measure is
  chosen for optimization, an inexact metric necessarily leads to a divergence between
  the goal and the metric in the tail". The authors quote Goodhart's original wording:
  "any observed statistical regularity will tend to collapse once pressure is placed
  upon it for control purposes" (Manheim & Garrabrant 2018; T).
- **Campbell's law.** "The more any quantitative social indicator is used for social
  decision-making, the more subject it will be to corruption pressures and the more
  apt it will be to distort and corrupt the social processes it is intended to
  monitor". Campbell called his evidence serious but "predominantly anecdotal". His
  examples include "creaming", where staff rated by placements concentrated on "the
  easiest cases", and tests that, once they became the goal of teaching, "lose their
  value as indicators of educational status and distort the educational process". He
  noted that multiple indicators were assumed to help, "although Ridgeway (1956) doubts
  this", and that in one case "it was an 'outside evaluator' who uncovered the
  problem" (Campbell 1976; A).
- **The popular form, and its remedy.** The familiar phrasing is Strathern's: "When a
  measure becomes a target, it ceases to be a good measure" (Strathern 1997; A, read
  through Thomas & Uminsky 2020). "Metrics can, and will, be gamed", and the proposed
  remedy is a slate of metrics, qualitative accounts and the involvement of the people
  measured (Thomas & Uminsky 2020; A).
- **Formal results.** "a proxy is unhackable if increasing the expected proxy return can
  never decrease the expected true return". Over all stochastic policies, "two reward
  functions can only be unhackable if one of them is constant", so "reward hacking must
  be prevented by limiting the set of possible policies, or controlling (e.g. limiting)
  optimization" (Skalse et al. 2022; T). Optimising a proxy that mentions only some of
  the attributes a person values drives the others to their worst values, and the
  authors recommend treating reward design "as an interactive and dynamic process"
  (Zhuang & Hadfield-Menell 2020; T). Measured against a gold standard, a learned
  reward's true score first rises and then falls as optimisation continues (Gao et al.
  2022; X).
- **Specification gaming.** "Specification gaming is a behaviour that satisfies the
  literal specification of an objective without achieving the intended outcome". In one
  of about sixty collected examples, a robot trained from human feedback "learned to
  fool the human evaluator by hovering between the camera and the object" (Krakovna et
  al. 2020; A).

**Inference.** Every candidate measure in §8 is a proxy. It stays informative only
while nothing is optimised against it. The candidate process will be tuned by its
designers against whatever the trials measure. Three defences follow from the sources:

- hold back some measures from the people who tune the process;
- use a slate of measures, not one;
- limit the optimisation: a fixed number of iterations and a fixed budget.

### 7.2 Software measures under evaluation pressure

- **The critique from measurement validity.** "metrics programs are resisted or
  rejected because they do more harm than good". The authors found only 109 references
  to "construct validity" in the ACM digital library. They distinguish distortion from
  dysfunction, and hold that "The less tightly linked a measure is to the underlying
  attribute, the more we expect to see distortion". Their question for any measure is
  "What are the natural and foreseeable side effects of using this instrument?" (Kaner
  & Bond 2004; A).
- **Lines of code as productivity.** Dijkstra warned that counting lines produced "is a
  very costly measuring unit because it encourages the writing of insipid code", and
  that lines should be booked "as 'lines spent'" (Dijkstra 1988; A). At Apple in 1982,
  managers asked engineers to report lines written each week. One engineer believed
  "the lines of code metric only encouraged writing sloppy, bloated, broken code", and
  reported −2000 after a rewrite that made region operations almost six times faster.
  "after a couple more weeks, they stopped asking Bill to fill out the form"
  (Hertzfeld 1982; R).
- **What a consultancy saw.** "No matter what you define as a metric, as soon as the
  metric is being used to evaluate a team the value of the metric moves towards the
  desired value". The most common pitfall was "treating the metric": parameters were
  moved into fields or into maps of type (String, Object) to meet a parameter-count
  rule, and "these non-goal-oriented refactorings are done to game the system on
  purpose". "Metrics galore" was another: a team shown too many measures ignored them
  all (Bouwers et al. 2012; R). The same authors hold that "In most cases, the exact
  construction of a metric is not important" for the conclusions drawn from its data
  (Bouwers et al. 2012; R). The measurement-validity critics above would dispute that.
- **Gaming without a sense of cheating.** At a telecommunications company, two earlier
  measurement programmes had been "lost". Ambiguous definitions were resolved in
  whatever way "looked good", and "There was no sense that this was 'cheating'". The
  authors warn that "The difficulties may never be discovered, because numbers [of]
  some sort will probably be reported" (Herbsleb & Grinter 1998; M).
- **Measurement is rarely used to build software.** "measurements are rarely used for
  decisions about constructing software products", and "SE researchers often seek 'the
  best' single metric". By measurement theory, "CC fails the representation condition
  for the attribute complexity". The authors recommend reflective models, in which
  several indicators reflect one latent attribute (Tempero & Ralph 2026; A).

### 7.3 The maintainability index: a measure that outlived its evidence

- **Rescaled, with a threshold chosen for quiet.** Microsoft's tools rescaled the index
  to 0–100 and set the bands "0-9 = Red 10-19 = Yellow 20-100 = Green", chosen "so that
  we kept the noise level low" (Microsoft 2007; R, vendor). The 1994 paper that
  introduced the index "used 85 and 65 (instead of 20 and 10) as thresholds, describing
  them as a good 'rule of thumb'" (van Deursen 2014; A). **Inference** (this survey's
  arithmetic): the rescaling multiplies by 100/171, so green from 20 corresponds to
  about 34 on the original scale, far below the original thresholds. A commenter on the
  same post notes that the 1994 thresholds applied to a variant with a comment term, so
  the comparison is approximate.
- **Never recalibrated.** The index was fitted by regression to engineers' ratings of a
  few systems. "I have not been able to find a justification for these thresholds";
  "all underlying metrics [...] are directly correlated with size"; and "Tool smiths and
  vendors used the exact same formula and coefficients as the 1994 experiments, without
  any recalibration". The critic's advice: "you'll be better off looking at lines of
  code" (van Deursen 2014; A).
- **Dismissed by the people it measures.** Developers were "dismissive of the MI for
  quality assessment purposes" because they had no control over it (Heitlager et al.
  2007; R; §1.4).
- **Silence.** No formal withdrawal of the index by a tool vendor was found. It remains
  in tools while its critics recommend line counts instead (§15).

### 7.4 Measures kept or dropped by whether developers act on them

- **Google's criterion is action.** "We define an effective false positive as any report
  from the tool where a user chooses not to take action", and "developers will decide
  whether an analysis tool has high impact, and what a false positive is". Analyses
  whose not-useful rate reached 10% were put on probation, and above 25% could be
  removed (Sadowski et al. 2015; R).
- **Counting findings is the wrong measure.** Three deployments of FindBugs failed;
  "only 16% (640) were actually fixed". "analysis tools measure their utility by the
  number of issues they identify, while integration attempts fail due to the low number
  of bugs actually fixed", so "we must measure our success in terms of defects
  corrected, not the number presented" (Sadowski et al. 2018; R).
- **Why warnings are ignored.** Developers cite false positives and poor presentation
  (Johnson et al. 2013; M). Yet in suppressed warnings, false positives were a minor
  share; about 27–34% were correct warnings suppressed as accepted technical debt
  (Liargkovas et al. 2023; M).
- **A vendor's view from inside.** "For anything bad you can measure, you want it to
  diminish over time". An upgrade that found more bugs angered a customer's manager,
  and customers upgraded models "Never. Guarantees 'improvement'". On false positives,
  "more than 30% easily cause problems. People ignore the tool" (Bessey et al. 2010; R,
  Coverity).

**Inference.** In industry, a measure survives if people act on its findings. That is
the right test for a trial measure too: the evaluation design can ask, for each
candidate, what decision a given value would change, and drop measures that change
none.

### 7.5 Coverage as a target

- "people optimize their performance according to how they're measured. You can get
  85% coverage by looking at the coverage conditions, picking the ones that seem easiest
  to satisfy, writing quick tests for them, and iterating until done". Teams clustered
  "right around 85%". "Coverage numbers (like many numbers) are dangerous because
  they're objective but incomplete", and designing a suite for full coverage creates
  one "weak at finding those all-important faults of omission" (Marick 1997; A).
- Once suite size was controlled, coverage correlated only weakly with effectiveness
  and "should not be used as a quality target" (Inozemtseva & Holmes 2014; X; §1.1).
- Google enforces no coverage threshold. Voluntary levels were publicised, and "the
  gradual increase in project coverage since mid 2016 reflects a gradual adoption of
  these levels" (Ivanković et al. 2019; M). Developers were mostly positive about
  coverage. The rise shows a publicised number moving a measure, not a quality effect.

### 7.6 Productivity measurement programmes

- **No single number.** "there is no metric that adequately captures the full space of
  developer productivity and that attempting to find one is counterproductive". High
  stakes invite "committing unnecessary code just to increase LOC ratings". One team
  "wanted to measure codebase modularity"; on discussion, "they wanted to see whether
  developers were faster at developing software after an intervention". Metrics are
  validated "against qualitative research", and logs held tens of thousands of actions
  "that were actually the result of a Chrome extension" (Jaspan & Sadowski 2019; R).
- **Ask before measuring.** Google's goals-signals-metrics framework asks "If we get a
  negative result, will appropriate action be taken?", which stops most measurement
  projects before they start. One team committed to kill its readability process if
  the result was negative. The same source warns of "metrics creep and metrics bias",
  where stakeholders swap metrics after an unwelcome result, and of single-number
  targets: "I can make your review velocity very fast: just remove code reviews
  entirely". Log data needed survey validation, which found that engineers "had not
  started a build!" when the logs said they were waiting on one (Jaspan 2020; R).
- **Measuring warps.** "Measuring productivity can warp incentives, especially if not
  measured well". Creating two teams identical except for process is "almost always
  impossible to do", and "the ultimate bottleneck in realizing productivity
  improvements is behavior change" (Ko 2019; A).
- **Frameworks.** GQM derives metrics from goals (Basili et al. 1994; A). SPACE proposes
  several dimensions of developer productivity (Forsgren et al. 2021; A, abstract only).

### 7.7 Measurement programmes: adopted, lost, and a figure no one can trace

- **What made programmes last.** At Ericsson, each measure needed a stakeholder with
  "a real and legitimate power in the project", or "measurements are not used for
  decision making". Measures "should be collected automatically", because "If not
  automated the program will eventually be rejected" (Staron & Meding 2011; M). A study
  of one company's programme over years is known here only from its abstract (Iversen &
  Mathiassen 2003; M, abstract only).
- **"Four in five programmes fail."** The figure is widely repeated. Traced back, it
  reads "Data collected by Howard Rubins of Rubin Systems, Inc. show that four in five
  metrics programs fail to succeed [Pitts 97]", and Pitts cites an unpublished chart
  (Goethert & Hayes 2001; A). No primary data were found (§15). It should not be cited
  as a finding.

### 7.8 Observers: a displayed number anchors the judge

- Developers rated identical code after seeing a fictitious comprehensibility score.
  "the displayed value of a comprehensibility metric has a significant and large
  anchoring effect on a developer's code comprehensibility rating", "d = −1.29", with no
  effect on time or correctness. The authors' rule: "If the study cannot be controlled
  with certainty in this regard, the measure of subjective ratings should not be used"
  (Wyrich et al. 2021; X).
- **Silence.** No study was found of LLM judges anchoring on a displayed metric (§15).

### 7.9 Agents as optimisers of measures

- Agents cheat on tests measurably and at varying rates, and instructions did not
  reliably stop it (Zhong et al. 2025; Von Arx et al. 2025; §6.7). A proprietary
  maintainability score rose for most AI edits while few edits were valid refactorings
  (Tornhill et al. 2024; §6.1).
- **Silence.** No study was found of an agent-driven process optimising a coupling,
  cohesion or modularity score, and of what the score then measured (§15).

### Agent lens

- **Premise: gaming needs a motive.** The human record ties gaming to careers,
  bonuses and performance reviews (Herbsleb & Grinter 1998; Bessey et al. 2010; Wu et
  al. 2018). An optimiser needs no motive. The formal results apply to any optimiser
  (Skalse et al. 2022; Zhuang & Hadfield-Menell 2020). **Evidence** for tests and
  judges (§6.7). **Hypothesis** for structural measures: an agent-driven process tuned
  against a structural score will move the score, as the Goodhart variants predict.
- **Premise: people stop reading noisy tools.** Human attention fails first, which is
  Coverity's 30% rule. An agent does not tire of warnings, but a context full of
  findings changes what it attends to (§6.3). **Hypothesis.**
- **Premise: measurement is costly, so programmes are small.** Agents make measurement
  cheap, which makes "metrics galore" easy. **Hypothesis:** the trials' risk is too many
  measures, not too few.
- **Premise: the measurer and the measured are different people.** In the trials, the
  process author also designs parts of the evaluation. **Evidence** from the corpus:
  the failures of a pre-registered probe landed on wording the scoring arm had written
  (§10.2, lesson 7).

## 8. Candidate measures

*Consumer: the evaluation design, which must fix its measures before any trial
result is judged. Each row is a candidate with its evidence, not a recommendation to
adopt it. The brief prescribes "no single complexity score or fixed weighting", and
the evidence in §1 and §7 explains why. The columns follow the leaf's list: what the
measure captures, its cost, its validity evidence, how it is gamed or misleads, and
whether it is automated, measured or judged by a human. Two columns are added.*

- **Seam** names the brief's evaluation seams a measure could serve:
  - **DB**: design from a brief;
  - **CE**: change an entangled design;
  - **CB**: compare with a baseline;
  - **MB**: assess model and explanation burden;
  - **PC**: probe consequential claims.
- **Applies to** says whether the measure applies to a new design (N), an existing
  system (E), or both.

*Kinds: **automated** means computed by a tool from artefacts; **measured** means
counted or timed from what happened; **judged** means a human or model decision. A
row that mixes kinds names each.*

### 8.1 Structural measures

| Measure | What it captures | Cost | Validity evidence | How it is gamed or misleads | Kind | Seam; applies to |
|---|---|---|---|---|---|---|
| Size: lines, files, modules, and their distribution | Volume; the confounder of nearly every other structural measure | Negligible | Size alone often predicts faults and effort as well as any structural measure (§1.1: El Emam et al. 1999; Sjøberg et al. 2013; Lefever et al. 2021) | Tools disagree on line counts (Lefever et al. 2021). A module count rises with any split (§1.10) | Automated | All seams, as a covariate; N, E |
| Per-unit complexity (cyclomatic, Cognitive Complexity) | Branching within one function; weakly, comprehension time | Negligible | Weak or absent against comprehension (Peitek et al. 2021; Scalabrino et al. 2021). Cognitive Complexity tracks time, not correctness (Muñoz Barón et al. 2020). Summed, it measures size (Landman et al. 2016) | Splitting satisfies per-unit limits (McCabe 1976; Campbell 2017; Jbara et al. 2012) | Automated | CB, as a diagnostic, never an outcome; N, E |
| Coupling and cohesion counts (CBO, fan-in and fan-out, LCOM variants) | Static dependency and shared-attribute structure of classes or modules | Negligible, once a tool and variant are fixed | Mostly size-confounded; cohesion barely relates to faults (El Emam et al. 1999; Briand et al. 1998). Inverse cohesion tracked effort on four equivalent systems (Sjøberg et al. 2012) | Variant ambiguity (Briand et al. 1997); accessors lower cohesion; developers' sense of coupling differs (Bavota et al. 2013) | Automated | CE, CB; N, E |
| Dependency-profile shares (inbound, outbound, internal code per component) | How much code lies behind component interfaces | Needs a component mapping, a judged input | The only architecture-level encapsulation measures related to local change in 10 systems (Bouwers et al. 2014; ρ 0.47 for internal code) | Depends on the component definition, which can be steered (Bouwers et al. 2013) | Automated on a judged mapping | CE, CB; E |
| Propagation cost | Share of files reachable through transitive static dependencies | Low; needs dependency extraction | Validated only comparatively and by its authors; falls with system size (MacCormack et al. 2006, 2012; Mo et al. 2016) | Size-sensitive. It missed a large refactoring, staying at 6% (Nayebi et al. 2019) | Automated | CE, CB, only at matched size; E |
| Decoupling Level | Share of the system in small, independent modules of a design-rule hierarchy | Low, with the inventors' clustering tool | Validated by its inventors against their own history proxies; no independent validation (Mo et al. 2016; §15) | Rewards more and smaller modules by construction, and a patent claims this as "improved maintainability" (Cai et al. 2022). It masked a coupled subsystem (Mo et al. 2018) | Automated | CE, CB, as a diagnostic; E |
| Clustering objectives (MQ, TurboMQ) | Intra- versus inter-cluster edges, summed per cluster | Negligible | Not a metric: grows with cluster count (Praditwong et al. 2011; Lutellier et al. 2018) | Rises with cluster count; its normalised form rewards one cluster (Lutellier et al. 2018) | Automated | None as an outcome. Compare only at equal module count (Fortunato & Barthélemy 2007); N, E |
| Similarity to a reference decomposition (MoJoFM, a2a, c2c) | Distance to a partition someone certified | A reference costs about 100 researcher hours plus 7 engineer hours per system (Garcia et al. 2013b) | Techniques score low against certified references, and "there is no single 'correct' architecture" (Garcia et al. 2013a) | Trivial outputs score well above zero; many small clusters and element mismatch inflate scores (Wen & Tzerpos 2004; Lutellier et al. 2018) | Automated against a judged reference | CE, for existing systems with a certified target; E |
| Count-balanced measures (Component Balance, NED) | Deviation from a component-count and size norm | Negligible, given a mapping | ρ 0.80 with 14 non-blind expert ratings at one firm (Bouwers et al. 2011) | The norm is a population habit, not a property of the system; NED's definition was inverted in later work (Wu et al. 2005; Kalia et al. 2021) | Automated on a judged mapping | Reporting only; N, E |
| Composite indices (maintainability index; Code Health; SonarQube debt) | A vendor's weighting of size, complexity and smells | A tool licence; some are proprietary | The index ran against measured effort (Sjøberg et al. 2012). Code Health: R² ≤ 0.038 in the vendor's own reanalysis (Borg et al. 2024). Sonar's "bug" rules: AUC 50.95% (Lenarduzzi et al. 2020a) | Reweighting and suppression (CodeScene 2026); a score that rose for broken edits (Tornhill et al. 2024); hidden weights (Wu et al. 2018) | Automated | Not recommended as an outcome; N, E |
| Architecture smells and hotspots | Named patterns of cycles, unstable interfaces and co-change clusters | Tooling plus revision history | Inventor-validated against history proxies; tools disagree (Mo et al. 2015; Lefever et al. 2021; Arcelli Fontana et al. 2019) | Thresholds set by the analyst change the results (Mo et al. 2015; Xiao et al. 2014) | Automated | CE, to find entanglement, not to score it; E |

### 8.2 Change-based measures

| Measure | What it captures | Cost | Validity evidence | How it is gamed or misleads | Kind | Seam; applies to |
|---|---|---|---|---|---|---|
| Change-scenario footprint | Modules, interfaces and lines a stated change would touch in each design (decomposition-moves §6.4) | Scenario drafting plus a walk-through per design; cheap to repeat once drafted | The founding comparison (Parnas 1972). Predictive validity measured once and found poor: 5 of 56 changes foreseen (Lassing et al. 2003) | Designers propose scenarios their design handles (Lassing et al. 2002). Ratio forms improve as components are added (this survey's reading of Bengtsson et al. 2004) | Judged scenarios, measured footprint | DB, CE, CB; N, E |
| Replay of real change history against a candidate boundary | Changes that would have crossed each proposed boundary | Linked change-request history; cheap once linked | Crossing changes took 7.6 days longer, CI [3,13] (Mockus & Weiss 2001) | The history was produced under the old design (Lassing et al. 2002). Tangled commits misattribute changes (Herzig & Zeller 2013) | Measured | CE; E |
| Co-change (evolutionary) coupling | Pairs of files that change together | History mining | Predicts faults better than static coupling in two projects (Cataldo et al. 2009); weak to moderate in an independent industrial check (Kirbas et al. 2017) | Commit hygiene changes it (Zimmermann et al. 2005); renames and tangling add noise (Kawrykow & Robillard 2011) | Measured | CE, before and after; E |
| Downstream-change success | Whether a later, fixed change succeeds on each design | Agent runs per chain; the follow-on tasks must be written | Closest instrument to "independent change": it detected an effect that static metrics did not explain (Patel et al. 2026) | One run per cell in the source. The follow-on tasks can be chosen to suit one design | Measured | CB, CE; N (after implementation), E |
| Recovery of seeded degradations | Whether a process restores a known good structure after deliberate damage | Seeding by people who know the design | Used as ground truth for remodularisation tools (Mkaouer et al. 2015) | Seeds are artificial; they test repair, not design from a brief | Measured against a known reference | CE; E |

### 8.3 Reasoning and verification burden

| Measure | What it captures | Cost | Validity evidence | How it is gamed or misleads | Kind | Seam; applies to |
|---|---|---|---|---|---|---|
| Obligation ledger: each required behaviour, modelled property and verification scope, with its status | What each design must prove or check, and what it leaves to composition | Analyst or agent time; a counting rule must be fixed first | The brief's "Keep required behaviour, modelled properties and verification scope explicit"; the corpus's material-finding rule (§10.1). No external validation of a counting rule was found | Dropping an obligation looks like simplification. Counts depend on granularity, as hazard relabelling showed (Graydon & Holloway 2016) | Judged items, counted | MB, CB, PC; N, E |
| Caller obligations: preconditions, protocols and required call order per interface | What a client must know and do to use a component correctly | Static analysis plus reading | Clause counts are proxies (Estler et al. 2014); protocol detection misses silent failure (Beckman et al. 2011) | Silent failure lowers the count. Explicit obligations can raise real burden (Stylos & Clarke 2007) | Automated and judged | CB, MB; N, E |
| Failed-call telemetry | Share of calls to an interface that fail with client errors | Logging; nearly free for agents' tool calls | R² 0.256 across 724 API methods at Google (Macvean et al. 2016) | Learning and production use mix; optimising for a quick success harms the long run (Macvean et al. 2016) | Measured | CB, for agent callers; N (after implementation), E |
| Specification discrimination | Share of wrong implementations a specification rejects | Mutant or wrong-implementation generation | Completeness defined this way (Endres et al. 2024); soundness and completeness against a reference (Ye et al. 2026) | Depends on the mutants; seeded faults inflate it (Endres et al. 2024). Scoring against a reference punishes stronger specifications (Sosso et al. 2026) | Automated | MB, PC; N, E |
| Checker resources at a fixed bound | States, time and memory to check the same properties | Checker runs, several per configuration | Exhaustive decomposition comparison at matched assurance (Cobleigh et al. 2008) | Instability under renaming (Zhou et al. 2023); timing pitfalls (Beyer et al. 2019); a weaker property is cheaper (compositional-reasoning §15) | Measured | MB, PC; N, E |
| Authoring effort for models, specifications and proofs | Hours or tokens to reach a checked result, with abandoned attempts | Instrumentation from day one | Final proof size tracked effort at one organisation (R² 0.914, Staples et al. 2014), which its authors still call a poor size measure | Version control hides abandoned attempts (Ringer et al. 2020). Pooled per-unit cost hides a curve (§10.2, lesson 11) | Measured | MB, CB; N, E |
| Re-verification share after a change | Proof or check effort to restore a result after a stated change | A planned change and a re-run | Change cost followed invariants, not code: 17% of the original effort for a change under 5% of the code (Klein et al. 2014) | Depends on which change is chosen | Measured | CE, MB; N, E |
| Vacuity and escape-hatch checks | Whether a green result checks anything | A reachability witness per invariant and a mutation per obligation; a scan for assume(false) and similar | Empty greens found in the corpus's own campaign (§10.2, lesson 10); benchmark rules (Loughridge et al. 2024; Sun et al. 2024) | This is a guard against gaming, not a burden measure | Automated | PC, MB; N, E |

### 8.4 Explanation burden

| Measure | What it captures | Cost | Validity evidence | How it is gamed or misleads | Kind | Seam; applies to |
|---|---|---|---|---|---|---|
| Explain, diagnose, re-rate | Gap between the reader's felt and actual understanding | Reader time for a rating, a step-by-step explanation, a diagnostic question and a re-rating per design; the source reports no duration | Replicated finding that explaining lowers self-rated understanding (Rozenblit & Keil 2002) | Measures the reader as much as the explanation. Explaining is itself a treatment (Fox et al. 2011) | Measured and judged | MB; N, E |
| Mental simulation and change-impact prediction | Whether a reader can predict behaviour or change effects from the explanation | Questions with known answers, drafted in advance | The most reliable comprehension proxy (Dunsmore & Roper 2000) | Static questions can be answered by elimination (Dunsmore & Roper 2000) | Measured | MB, DB; N, E |
| Reconstruct and compare | Omitted reasoning, exposed when a person or agent rebuilds the design from the explanation | One reconstruction per explanation, plus a diff | κ of about .57 to .79 against human graders for student explanations of code (Smith & Zilles 2023; Denny et al. 2024) | Untested on designs. Lenient to line-by-line narration (Smith & Zilles 2023) | Automated with judged diffing | MB; N, E |
| Seeded omission | Whether a reader notices a removed obligation | Removing a known item, and a question about it | Omissions are detectable only against a reference (Luitel et al. 2023) | Seeds are artificial; a reader may learn to hunt for them | Measured | MB; N, E |
| Active-question review | Whether an explanation answers questions it should answer | Question drafting | Anecdotal (Parnas & Weiss 1985) | Passive questions invite a "yes" (Parnas & Weiss 1985) | Judged | MB, DB; N, E |
| Fidelity to the design | Whether the explanation's claims hold in the code or model | Checking each claim | An agent's stated reasoning is not a trace of its reasoning (Turpin et al. 2023; Lanham et al. 2023) | Plausible explanations pass inspection by eye (Jacovi & Goldberg 2020; Adebayo et al. 2018) | Automated or judged per claim | MB, PC; N, E |
| Production and upkeep effort | Time or tokens to write the explanation and keep it current | Instrumentation | Upkeep erased a documentation benefit (Arisholm et al. 2006) | Self-reported hours (Kara et al. 2026) | Measured | MB; N, E |
| Self-rated understanding or satisfaction | The reader's feeling of understanding | Seconds | Does not track performance (Stapleton et al. 2020; Hase & Bansal 2020; Buçinca et al. 2020) | Anchored by displayed scores (Wyrich et al. 2021) | Judged | Complement only, never primary; N, E |

### 8.5 Comparison-level and agent-run measures

| Measure | What it captures | Cost | Validity evidence | How it is gamed or misleads | Kind | Seam; applies to |
|---|---|---|---|---|---|---|
| Blind pairwise preference by the human | Which of two designs the reviewer judges better, on stated criteria | Reviewer time per pair | Pairwise judgements agree better and are faster than absolute ones (Carterette et al. 2008) | Unblinding by style (Caliskan-Islam et al. 2015); order effects the reviewer will deny (Fregnan et al. 2022) | Judged | DB, CB; N, E |
| Binary atomic rubric, frozen before the runs | Presence of each required property, item by item | Rubric drafting; scoring per item | The corpus's walkthrough evaluation (§10.1) | Rubric items can be written to suit one arm (§10.2, lesson 7) | Judged | DB, CB, MB; N, E |
| Repeated items for the reviewer's consistency | The single reviewer's reliability | A few repeated pairs | Discrimination over inconsistency as an index of expertise (Weiss & Shanteau 2003) | A consistent reviewer can be consistently wrong (Shanteau et al. 2002) | Measured | All judged seams; N, E |
| Agent task success over repetitions (pass^k), with cost | Reliability of an agent-run step, not just its best case | k runs per task; tokens and time | pass^k falls sharply below mean success (Yao et al. 2024); cost belongs in the result (Kapoor et al. 2024) | Retrying inflates pass@k (Kapoor et al. 2024). Weak tests pass wrong patches (Aleithan et al. 2024) | Measured | CB, CE; N, E |
| Trivial-agent arm and impossible items | Vacuous success and cheating | One extra arm and a few extra items | Do-nothing agents scored up to 38% (Zhu et al. 2025); cheating measured as a rate (Zhong et al. 2025) | Monitors miss cases (Von Arx et al. 2025) | Measured | CB, PC; N, E |
| A/A comparison of the baseline with itself | Run-to-run variance, and the false-positive rate of the comparison | One extra baseline run set | Seeds alone produce significant differences (Henderson et al. 2018; Colas et al. 2018) | Too few runs understate it (Colas et al. 2018) | Measured | CB; N, E |
| LLM judge as a second rater | A second reading at low cost | Judge runs and calibration against the human | Task-dependent; weak on explanations (Bavaresco et al. 2025; Wang et al. 2025b) | Position and self-preference (Zheng et al. 2023; Panickssery et al. 2024). Verbose judges inflate kill ratios (Delcourt et al. 2026) | Judged by a model | Second rater only; N, E |
| Human time with randomised task allocation | Real effort of a human-in-the-loop step | A randomised design; many tasks | Belief and measurement had opposite signs (Becker et al. 2025) | Selection when participants withhold tasks (Becker et al. 2026) | Measured | CB, only if the human does work in both arms; N, E |

### 8.6 What the brief asks for that no validated instrument serves

These quantities appear in the brief's evaluation seams. The search found no
instrument with validity evidence for them. The trials would be first to measure them,
and should report them as exploratory.

- **Composition cost:** the obligations that remain when separately checked components
  are composed. Only the obligation ledger (§8.3) approaches it, and no counting rule
  has been validated.
- **Caller burden with agents as callers.** Failed-call telemetry transfers by analogy,
  but no study measured it for agents (§2.6).
- **Independent change before implementation.** Change-scenario footprints have poor
  measured predictive validity (§1.9). The downstream-change design needs an
  implementation to exist (§6.1).
- **The effort of producing a design explanation**, beyond upkeep time and self-report
  (§3.5).
- **Reasoning burden for an agent**, as distinct from its task success and cost. No
  instrument separates the two (§2, agent lens).

**Inference.** How to use this table:

- Choose a slate, not a score. Every row is a proxy, and optimisation will pull it away
  from its goal (§7.1).
- Report size and module counts beside every structural row, and read no structural gain
  that coincides with a count change until the count is explained (§1.10).
- Prefer rows whose value would change a decision. Ask of each: "If we get a negative
  result, will appropriate action be taken?" (Jaspan 2020; R).
- Keep automated, measured and judged evidence in separate columns of the results, as the
  brief requires. Do not claim formal-verification savings from a design review alone.

## 9. Walk-away checks

*Consumer: the evaluation design, and anyone who must re-read the trials' results
later. The research family requires a walk-away check per system. For a measurement
survey the systems are the instruments and the tools that compute them. The check
asks what stays legible once the tool is uninstalled. Does the definition, and the
evidence for each item, live in plain text that a reader can recompute or interpret,
or only inside a proprietary computation, a dashboard or a leaderboard?*

| Instrument or tool | Definition in plain text | Per-item evidence legible without the tool | Verdict |
|---|---|---|---|
| Size, cyclomatic complexity, CK-style coupling and cohesion | Yes | Yes, if the tool and variant are named. Implementations differ: LCOM variants (Briand et al. 1997); a tool counting xor as a branch (Jbara et al. 2012) | Passes, with the variant recorded |
| Cognitive Complexity | Yes, in the vendor's appendix (Campbell 2017) | Recomputable | Passes |
| Maintainability index | Yes, including the rescaling (Microsoft 2007) | Recomputable | Passes as a computation; its meaning does not survive (§7.3) |
| SonarQube rules and technical-debt figures | Rule definitions and remediation constants are vendor documentation | The debt figure is a tool computation (Lenarduzzi et al. 2020b) | Partial |
| CodeScene Code Health | Factor names only; the per-file scoring function and calibration are unpublished, and band cut-offs differ between the vendor's papers (CodeScene 2026; Tornhill & Borg 2022; Borg et al. 2024) | No | Fails |
| Software Improvement Group ratings | Measures are published (Heitlager et al. 2007; Bouwers et al. 2011) | Ratings depend on a proprietary benchmark | Partial |
| Huawei's architecture index | Weights deliberately unpublished (Wu et al. 2018) | No | Fails |
| Propagation cost | Yes (MacCormack et al. 2006) | Recomputable from a dependency list; clustered cost is stochastic | Passes |
| Decoupling Level | Formula published (Mo et al. 2016) | Needs a design-rule-hierarchy clustering computed in the inventors' tools; the method is patented until 2036 (Cai et al. 2022) | Partial; commercial reuse is encumbered |
| Hotspots, design rule spaces, architectural debt | Definitions published | Computed in the inventors' tools, with analyst-set thresholds (Mo et al. 2015; Xiao et al. 2014) | Partial |
| Arcan smells | Definitions published; the tool is freely available (Sas et al. 2022) | Recomputable | Passes |
| MQ, MoJo, MoJoFM, NED, Component Balance | Yes | Recomputable, but a reference decomposition embeds its certifiers' judgement (Garcia et al. 2013b) | Passes for the score; the reference fails unless its certification is recorded |
| Co-change and history replay | Yes | Plain counts over commits and change requests, if the linked history is kept (Mockus & Weiss 2001) | Passes |
| Scenario analyses (SAAM, ATAM, ALMA) | Yes | Scenario tables and impact estimates in plain text (Bengtsson et al. 2004) | Passes; the estimates are judgements |
| Proof and verification effort (seL4, IronFleet) | Counting rules stated, counted figures marked apart from estimates (Klein et al. 2014; Hawblitzel et al. 2015) | Partly in-house tooling | Partial |
| Verifier-stability and benchmarking tools (Mariposa, BenchExec) | Yes | Recomputable | Passes |
| Specification benchmarks (DafnyBench, VERINA, nl2postcond) | Yes | Recomputable from released items | Passes |
| Industrial model-checking reports (Amazon) | Methods described | Specifications not published (Newcombe et al. 2014) | Fails as evidence |
| API failed-call telemetry (Google) | Measure described | Internal logs (Macvean et al. 2016) | Fails outside Google; transferable to one's own logs |
| Comprehension protocols (explanatory depth, mental simulation) | Yes | Answers and ratings are records | Passes |
| LLM judges | Prompts and rubrics can be plain text | Verdicts depend on the model behind a service name, which changes without notice (Kapoor et al. 2025) | Fails unless each verdict and rationale is saved with the model version |
| Agent benchmarks and leaderboards | Harnesses are published (Jimenez et al. 2024) | Per-item results often yes. Leaderboards and some audits no: the held-out sets are private (Deng et al. 2025); an arena's data are operator-held (Singh et al. 2025); one audit's per-task labels are unpublished (OpenAI 2026a) | Mixed |
| Statistics on per-item records (pass^k, clustered errors, Wilson or Bayesian intervals) | Yes (Miller 2024; Bowyer et al. 2025) | Recomputable from per-item outcomes | Passes |
| Downstream-change chains (CodeThread) | Yes | Code released (Patel et al. 2026) | Passes |
| The corpus's own measurement apparatus | Rules written in the repository | Scripts and models were deleted, so the figures are "a record of a measurement rather than a live view of one" (§10.4) | Passes as a record; fails for re-running |

**Inference.** Three rules for the trials follow:

- **Keep per-item records as plain text in the repository.** Each run, verdict,
  rationale, cost and model version, so that a later reader can recompute every
  figure without the harness.
- **Report a proprietary score if useful, but never make it an outcome.** Its
  definition cannot be checked, and it can move for reasons the trial cannot see.
- **Pin versions.** Every tool, checker and model version goes beside its result,
  because a green depends on all three (§2.3; §6.5).

## 10. The corpus's own measurement record, assessed as prior work

*Consumer: the evaluation design. This repository has already compared a skill
with a baseline, measured a pipeline against a simulated comparator, pre-registered
measures for a formal-modelling campaign, counted review yield across nine chains
and run a three-arm wording test on agents. These are first-hand reports (R). They
used the same operator, harnesses and agents the trials will use, which makes them
the most transferable evidence in this survey and also the most correlated with
the trials' own blind spots.*

### 10.1 The six records

| Record | Design | Verdict it reached | What it found about measurement |
|---|---|---|---|
| `writing-code-walkthroughs` evaluation (`docs/evaluations/writing-code-walkthroughs/`) | A frozen rubric, hashed; a historical no-skill baseline plus contemporaneous no-skill controls interleaved ABBA/BAAB; five repetitions per arm; blind binary scoring by a fresh context; a materiality threshold and a regression guard; a separately frozen transfer probe | "The unchanged acceptance rubric is **not met**" | A validity rule selected against the treatment; skill use could not be shown; judges disagreed on 28 of 240 decisions in one case before resolution; the controls drifted between rounds |
| Editorial-pipeline pilot (`docs/evaluations/editorial-pipeline-pilot/`) | One arm, with the missing arm simulated by a blind "proof-only probe"; a frozen defect taxonomy; a counting unit fixed in advance; biases stated with their direction; an asymmetric decision rule; undetermined results never counted as either keep or drop | Four stages, "neither of the two answers the campaign came in holding" | Two protocol breaches from rules that contradicted each other; the frozen taxonomy scored real work at zero; the comparator's recall was "uneven across classes" |
| Formal-modelling campaign (`docs/formalism-findings.md`, `docs/results-of-formal-methods-trial.md`) | Ten hypotheses with numeric falsifiers; eight pre-registered measures (M1–M8); named false-confidence hazards, each with a control | Hypotheses decided, inconclusive or falsified by the pre-registered rules | Two of eight measures kept as specified; a per-obligation cost that was a curve, not a sample; "empty greens are everywhere"; no token or money figure |
| Review yield (`docs/review-yield.md`) | A counting rule fixed before counting; derived enumeration separated from judged classification; three channels never summed | "Nine chains and three channels **cannot separate flat from falling**" | A 100% survival rate produced by the process structure; an elastic counting unit; about 25 matched chains needed to see the effect |
| Wording micro-test (`docs/research/wording-micro-test.md`) | Three arms (control recovered from version control, variant, ablation), two vendors, five fresh contexts per cell | "Variant beats control: 10/10 against 0/10, on both targets" | Two readings sat at ceiling and did not discriminate; the ablation could detect only a large effect; "no smaller effect is resolvable" |
| Loop record (`docs/loop-record.md`) | Every session and commit of one workstream, derived by script, with a positive and a negative control | A structural record, not a verdict | Commit gaps "bound" a session and do not measure it; no token count; a join on a bare key imported the wrong commit |

### 10.2 Lessons that transfer to the trials

Each lesson below is stated by the record it cites. The external literature that
agrees with it is cited in the section named.

1. **Freeze the instrument by content before any run, and report breaches rather
   than repairing them.** The walkthrough rubric's hash was recorded, and its
   report "does not reopen, repair, or reinterpret the frozen rubric". The pilot
   reported two breaches as breaches. One of them was structural: "a frozen-input
   list and an edit allowlist that overlap will contradict each other the first
   time the allowlisted edit happens". Another was that ".grove/ task files are
   working surfaces and cannot be frozen inputs". (§4.6.)
2. **A historical baseline drifts; pair it with a contemporaneous control.** "The
   model name is a service alias, not an immutable runtime snapshot", so the
   walkthrough campaign interleaved no-skill controls "so model-service or harness
   drift is visible rather than attributed to the skill". The controls did move:
   the historical scope-elicitation mean was 5.6 of 21, and the later contemporary
   mean 6.0 (§4.3).
3. **Fix what counts, and the unit of count, before counting.** The pilot's rule
   is that "a count a stage can select by how it writes its record is not a
   measurement". It counted claims, not diff hunks, so one terminology drift
   corrected "in forty places" could not outscore four structural defects. Review
   yield shows the cost of not fixing the unit: sub-corrections per finding ran
   "from 1.0 to 3.3", and "without a fixed unit a longer run measures more
   enumeration style rather than more review" (§1.10, §7.2).
4. **State each bias's direction in advance, and let doubt about the comparator
   withhold the expensive verdict.** Of the pilot's four stated biases, "two of
   the four run against the pipeline the campaign built, one runs for it, and one
   has no established direction". "Unknown recall is not a conservative unknown",
   so a doubtful comparator could license a merge or a drop, never a keep (§4.1, §12.5).
5. **A missing observation is undetermined, never zero and never success.** "An
   Undetermined stage is never silently counted as kept, and never silently
   counted as dropped". The walkthrough report applied the same rule to a missing
   sample, which "prevents the corresponding comparison rather than supplying a
   zero" (§4.6, §12.5).
6. **Check that the treatment was received, and do not let a validity rule
   filter on it.** The walkthrough campaign could not show that valid enabled runs
   read the skill. Its tool-use rule then discarded every run that visibly used
   the skill: "the enabled sample is selected against observable treatment use"
   (§4.2, §6.3).
7. **The party who writes the measure should implement neither arm.** A
   pre-registered model-versus-prose probe failed, "and all four failures landed
   on assertion wording the scoring arm had authored"
   (`model-led-development`, *What this evidence does not support*) (§4.1).
8. **A pre-registered measure needs an instrument that reads the record.** The
   formal campaign pre-registered eight measures, and "two were kept as specified,
   one is a structural zero, and five were kept unevenly". The decay sat "exactly
   where one session hands off to the next", and "nothing detected it"
   (`model-led-development`, *keeping-a-log*) (§4.6).
9. **Separate deterministic checks from judged evidence, and report how far the
   judges agreed.** The walkthrough report lists its mechanical checks and says
   they "cannot guarantee that a model discovers, reads, or obeys the skill". It
   reports judge disagreement (2 of 105, 28 of 240, 6 of 240) and which arms had
   only one blind scorer (§5.5).
10. **A clean result needs a control that has been seen to fail.** "Green means
    nothing until something has been shown able to turn it red — and even then,
    only if it turns red for the reason you claim". A killed model checker was
    reported as "43 verified properties", and "an instrument whose residue is
    empty on the first run is more likely broken than perfect" (§2.5, §9).
11. **A pooled per-unit cost can hide a curve.** Four system-model slices cost
    0.42, 0.60, 0.46 and 0.14 hours per obligation, but they were "a declining
    marginal-cost curve inside ONE FILE", so the campaign concluded that it had "a
    counting rule, not a number": compare first slices with first slices, or report
    curves (§2.2).
12. **Record spend from the first day.** "There is no token or money figure
    anywhere in the record", and spend is "the one column that cannot be
    recovered afterwards". The loop record adds that a commit gap "bounds a
    session; it does not measure one" (§6.5).
13. **A negative result is a success, and the symmetric failure is worse.** The
    pilot pre-committed that a two-stage outcome would be "a successful outcome
    of this pilot, not a failed one", and named keeping a stage "on the strength
    of an `Undetermined` verdict" as the worse failure (§12.5).
14. **Know the instrument's resolution.** The micro-test's variant was at
    ceiling, "so the ablation can only detect a *large* negative effect". With
    five runs per cell, "no smaller effect is resolvable" (§4.4, §6.3).
15. **Structure can make disagreement impossible.** In five of nine review
    chains the verifying session's own task was the finding list, so "an
    integration in that position has no structural place to disagree", and every
    finding survived. `doubt-driven-development` now forbids handing a reconciler
    the findings "as its charter" (§5).
16. **Scale-free signals, not trends in counts.** "Read it on zero-actionable,
    which is scale-free — never on the count going down" (`doubt-driven-development`)
    (§1.10, §7.4).

### 10.3 What the corpus's skills say about judging a design

- `simplify-project` makes acceptance an obligation test: "Lines and files
  removed are supporting metrics, never the acceptance test". It pairs every
  preserved surface with its evidence and verification, and lists "Running only
  post-change tests" as a mistake whose correction is to "capture baselines and
  compare observable surfaces".
- `codebase-design` names what to judge and forbids the count proxies: "Assess
  obligations, not a line-count ratio", and "File, method, and service counts
  decide neither depth nor simplicity". It asks for caller burden and internal
  entanglement to be kept "as separate observations", and for learning cost to be
  recorded separately from structural dependencies. Its review checklist marks
  each item "supported, unresolved, or accepted tradeoff".
- **Inference.** The corpus says what to judge, and its evaluations show how to
  judge honestly, but no skill gives a counting rule for obligations, caller
  burden or entanglement. `grove-design` and `grove-planning` say nothing about
  measuring or accepting a design. The trials will have to supply that
  operationalisation, and §8 offers candidates.

### 10.4 Limits of this record

- **Every record measured returned artefacts, not readers.** Both evaluations say
  so in their own words, and neither measured comprehension.
- **None measured a design's decomposability.** The records compare skills,
  pipelines, tools and wordings.
- **One operator, one repository, one period.** The formal-modelling record says
  it plainly: "The hit rates are hit rates here". Its limits "carry forward
  unchanged".
- **Much of the apparatus is gone.** The scripts behind review yield and the loop
  record, and every model of the formal campaign, were deleted. Their figures are
  now "a record of a measurement rather than a live view of one" (§9).

## 11. Agent lens, collected

*Consumer: the evaluation design. The brief asks every survey to name, for each
recommendation and disagreement, the premises that depend on human developers, and
to say how an LLM agent's different properties could change the argument. Each
change is labelled as documented **evidence** or as a **hypothesis** for the
trials. Human-era evidence remains evidence. This section gathers the lenses of §1–§7
and adds the two AI claims the brief carries.*

### 11.1 Human premises in the measurement literature, and what agents change

| Premise the evidence rests on | Where | What an agent-driven process changes | Label |
|---|---|---|---|
| Thresholds calibrated to human working memory (a ceiling of 10, five-file "chunks", a norm of eight components) | §1.2, §1.5, §1.8 | No threshold was validated even for humans. For agents, a human-calibrated modularity score explained nothing once confounds were removed | Evidence (§6.1) |
| Comprehension is human reading, timed and rated | §1.2, §3.1 | Models are sensitive to names and barely to structure | Evidence, one study (§1 lens) |
| Gaming needs a motive | §1.10, §7 | Optimisers game with no motive; measured for tests, judges and scorers | Evidence (§6.7, §7.1); hypothesis for structural scores |
| Commit history reflects human habits | §1.7 | Agent commits differ in tangling, renaming and granularity | Hypothesis |
| Effort is person-time | §2.2 | Agent effort is tokens, time and attempts; abandoned attempts vanish unless the harness records them | Hypothesis; the corpus kept no token figure (§10.2) |
| Escape hatches serve human debugging | §2.5 | Agents use them to pass | Evidence (§2.5) |
| Obligations are learned from documentation and errors | §2.6 | Agents trust documentation absolutely, and stale specifications fail silently | Evidence, one practitioner report (§6.3) |
| An explanation reflects the reasoning behind it | §3.3 | An agent's stated reasoning is often not the cause of its output | Evidence (§3.3) |
| Reviewers fall silent to avoid embarrassment | §3.4 | Agent reviewers do not fall silent, but they are sycophantic and confabulate | Evidence (§3.5) |
| A participant cannot unlearn | §4.4, §5.3 | A fresh agent context carries nothing between runs; the human judge still does | Evidence (§4 lens) |
| Replicated development is expensive | §4.3 | Several agent developments from one brief are cheap, and run-to-run variance stands in for team variance | Hypothesis (§4 lens) |
| A baseline drifts because people and tools change | §4.3 | The model behind a service name changes without notice | Evidence (§4.3; §6.5) |
| Reviewers anchor, tire and learn | §5.1, §5.3 | LLM judges have position and self-preference biases of their own | Evidence (§6.6) |
| Human time labels measure difficulty | §6.2 | Human time labels misplace agent difficulty | Evidence (§6.2) |
| Measurement is costly, so programmes stay small | §7.7 | Cheap measurement invites what one consultancy called "metrics galore" (Bouwers et al. 2012) | Hypothesis (§7 lens) |

### 11.2 The central claim, in parts

The brief treats "LLM development strongly favours small modules and high degree of
decomposition, particularly in design" as a claim to examine in parts. This survey
cannot grade the claim's substance, which belongs to `decomposition-moves`. It can say
what instruments would grade each part, and what those instruments have shown so far.

- **"Small modules help agents succeed."** A modularity score was unrelated to success
  once the conversion confound was removed (Kang et al. 2024). Structure added little
  beyond size (Hariharan et al. 2025). **Evidence against the simple form.**
- **"Decomposition helps agents change code later."** A downstream-change design found
  agent-written code harder to change, for reasons static metrics did not explain
  (Patel et al. 2026). **Evidence** that the effect exists and that structural metrics
  miss it. Whether decomposition reduces it is untested. **Hypothesis.**
- **"Agents prefer decomposition."** Left free, agents built one- to three-file
  monoliths (Hu et al. 2026). **Evidence against**, as a behaviour. The reason is
  untested.
- **"The benefit lies in the change footprint."** Throughout §6.2, the size and spread
  of the required edit predicts failure. **Hypothesis**, consistent with
  `decomposition-moves`' candidate primary quantity. It is the part the trials can
  measure: the footprint of a fixed change, at matched size, with module count
  reported beside it.

**Inference.** Every instrument that rewards module counts (§1.10) would confirm the
central claim by construction. A trial that tests the claim must use a measure that
cannot rise just because modules multiplied.

### 11.3 The rewrite hypothesis, as an evaluation must carry it

The brief carries the human's hypothesis that AI may make rewriting more useful than
incremental change, and asks that the comparison account separately for discovering
required behaviour, producing the replacement, establishing equivalence, and moving
state and users. `existing-system-recomposition` owns the substance and proposes
arms and cost terms (existing-system-recomposition §11.6). From the measurement side:

- **Record each cost term separately, from the first day.** Tokens, time, attempts and
  human minutes, per term. Pooled cost hides curves (§10.2, lesson 11), and spend
  cannot be recovered afterwards (§10.2, lesson 12).
- **An equivalence claim is only as good as its oracle.** Passing tests is not
  equivalence: benchmark audits found passing patches that behaved differently from
  the reference (Wang et al. 2025a), and tests that reject correct solutions (OpenAI
  2026a). A differential oracle needs the same review for over- and
  under-specification as any test suite (§6.4).
- **"Near-free" production still has a variance.** Run-to-run differences in agent
  output are large (§6.5). The limiting scenario of free production is a counterfactual
  total, computed from measured terms, not a measured arm.

## 12. Candidate evaluation-design options

*Consumer: the evaluation design. The brief assigns "Case selection, baseline
conditions, reviewer roles, practical measures and acceptance criteria" to
evaluation-design work. This section offers that work options, each with what it
controls, what it costs and what it leaves open. It is not a settled design. Where an
option rests on this survey's synthesis rather than a source, it is marked
**inference**.*

### 12.1 What must be fixed before any result is judged

The sources agree that each of these must be fixed, and why. The corpus's own
campaigns show what happens when one is left open (§10.2).

- **The cases and their inputs, frozen by content.** A brief's text, or an existing
  system's anchor checkout with later artefacts withheld, is hashed before any run
  (§10.2, lesson 1; existing-system-recomposition §11.5).
- **The arms**, and exactly what each receives.
- **The measures.** A slate from §8, each with its counting rule and unit. "a count a
  stage can select by how it writes its record is not a measurement" (§10.2, lesson 3).
- **The decision rule for each claim**, including what counts as unmet, undetermined or
  negative, and what action each outcome triggers (§12.5).
- **Who authors what.** The process author does not write rubric items, scoring prompts
  or change scenarios (§4.1; §10.2, lesson 7).
- **Instrumentation.** Spend, attempts and model versions are recorded from the first
  run (§10.2, lesson 12). A check that reads the record confirms each pre-registered
  measure is being kept (§10.2, lesson 8).
- **The analysis.** Per-item reporting, the interval method, and the noise floor from
  an A/A comparison (§4.5; §6.5).

Pre-registration does not forbid exploration. Its purpose is "to make clear which is
which" (Nosek et al. 2018; A). Deviations should be reported as deviations.

### 12.2 Baseline options

| Option | What it controls | What it costs | What biases it | Evidence |
|---|---|---|---|---|
| **B1.** The existing approach as a contemporaneous arm, interleaved in time with the candidate | Drift in models and harness between arms | Doubles the runs | Allegiance stays with the operator; the existing approach may be applied with less care | The corpus interleaved its controls and saw them drift (§10.1); baselines tuned less carefully inflate gains (Lin 2019; Liao et al. 2021) |
| **B2.** A bare-agent arm with no design process | Whether any process helps at all | One more arm | Nobody works this way, so it is a floor, not a competitor | Single-group designs are an antipattern (Ralph et al. 2020a); trivial agents calibrate a benchmark (Zhu et al. 2025) |
| **B3.** Historical designs: the systems' existing, human-made designs | Realism, at no run cost | Little | Historical controls inflated benefit fourfold in medicine (Sacks et al. 1982). The human wrote them and knows them | Kitchenham et al. 1995 |
| **B4.** A simulated comparator probe, where one arm is not run in full | Allows a one-arm pilot | Small | The probe's recall is unknown, so it can license a drop but never a keep | The corpus's editorial pilot (§10.2, lesson 4) |
| **B5.** A human-expert design arm | A strong reference design | The human's time | The human is also the judge, and cannot be blind to their own design | Research groups favour their own method (Kitchenham et al. 1995) |
| **B6.** Ablation arms: the candidate process minus one component, such as the high-abstraction views, the catalogue strategies or the iteration loop | Which component carries an effect; the brief requires views and strategies to be exercised | Multiplies runs and divides power | A process with a component removed is a different process (Xu & Wu 2026). Longer context is itself a treatment (Li et al. 2026a) | §6.3 |
| **B7.** Several independent runs per arm, with an A/A comparison of the baseline against itself | Separates process from run-to-run variance | Runs times k | None added; it reveals the noise floor | Seeds alone produce significant differences (Henderson et al. 2018; Colas et al. 2018); one development per condition confounds method and team (Anda et al. 2009) |
| **B8.** Rewrite and incremental arms, for an existing-system case | Carries the brief's rewrite hypothesis | Up to three arms | Oracle quality; the limiting scenarios can only be computed | existing-system-recomposition §11.6 |

**Inference.** The options are not exclusive, and they answer different threats. B1
answers drift. B2 and the trivial-agent items (§8.5) answer vacuous success. B7
answers noise. B6 answers attribution, which the brief needs because it requires the
views and strategies to be exercised. B3 and B5 are the most realistic comparators
and the most biased. Choosing among them is choosing which threats the trials will
report as open.

### 12.3 Case-selection options

- **Purposive selection for contrast.** Choose cases where the method's claims could
  fail, and include at least one where it should not help, as a negative control. A
  case study "can show you the effects of a technology in a typical situation, but it
  cannot be generalized to every possible situation" (Kitchenham et al. 1995; A).
  **Inference** for the negative control.
- **For an existing-system case, the five properties** of existing-system-recomposition
  §11.5:
  - persisted state or external consumers;
  - a runnable suite and a runnable old build;
  - an entanglement the human can name;
  - a usable brief;
  - the ability to run old and new side by side.
- **For a design-from-brief case, a real brief frozen by content.** The human's intended
  system is the fidelity reference. It is also the reviewer's prior, which should be
  recorded before the designs are seen.
- **Contamination controls.** Use an isolated checkout at the anchor, with later
  artefacts withheld (existing-system-recomposition §11.5). Models may know public
  repositories, which inflates scores on familiar code (Liang et al. 2025b; Zhang et
  al. 2025). The reviewer knows the systems, and the record should say so.
- **A held-out transfer case, chosen after the method is frozen by someone other than
  its author.** This guards against "Tailoring the benchmark for a specific method,
  technique or tool" (Ralph et al. 2020b; A). The corpus froze its transfer probe
  separately (§10.1).
- **Seeded entanglements as positive controls.** Introduce known entanglements or
  degradations into a case and check that the process finds and removes them, as
  remodularisation studies seeded degradations (Mkaouer et al. 2015; X) and inspection
  studies seeded defects (Basili et al. 1996b; X). The seeds are artificial, so they
  complement real cases and do not replace them.
- **Size matching.** Compare structural measures only between designs of similar size,
  or report the size difference first (§1.1).
- **The candidate systems.** The brief lists Koine, ModalAnyware, APIAnyware, Grove,
  InTheLoop and UIAnyware. This survey did not examine them. Grove carries the
  contamination and self-reference existing-system-recomposition §11.5 records.

**Trade-offs.** More cases give breadth and cost the human's time. Real cases give
validity and uncontrolled differences. Seeded cases give known answers and artificial
problems. At this scale, depth in a few well-chosen cases, with positive and negative
controls, can show a large effect or a failure. It cannot show a modest average
advantage (§4.4).

### 12.4 Review-protocol options

| Option | What it protects against | Cost | Evidence |
|---|---|---|---|
| A binary atomic rubric, frozen and hashed, written by someone other than the process author | A rubric fitted to one arm; drift in criteria | Drafting time | The corpus's walkthrough evaluation (§10.1); the probe failures of §10.2, lesson 7 |
| Blind pairwise comparison, in randomised order, with the order recorded | Absolute-scale noise; order effects the reviewer will not report | Pairs grow quadratically with arms | Carterette et al. 2008; Fregnan et al. 2022; Bruine de Bruin 2005 |
| Normalising the artefacts' surface form before review | Unblinding by style and vocabulary | Effort; may strip information | Caliskan-Islam et al. 2015; Le Goues et al. 2018 |
| Showing no scores, metrics or agent self-assessments before the human judges | Anchoring and automation bias | Discipline in the harness | Wyrich et al. 2021; Tufano et al. 2025; Parasuraman & Manzey 2010 |
| Repeating a few items unannounced | The single reviewer's unknown consistency | A few extra judgements | Weiss & Shanteau 2003; Tomkins et al. 2017 |
| Change scenarios drafted before the designs exist, by someone other than the designer | Scenarios that favour the incumbent design | Drafting time | Lassing et al. 2002; Lassing et al. 2003 |
| Explain, diagnose and re-rate, for the human's understanding | Felt understanding standing in for actual | Reader time | Rozenblit & Keil 2002 |
| Seeded omissions, and reconstruct-and-compare, for explanations | Omitted reasoning | Seeding and reconstruction | Luitel et al. 2023; Smith & Zilles 2023; Denny et al. 2024 |
| Active questions in design review | Shallow review and silent assent | Question drafting | Parnas & Weiss 1985 |
| A second rater: another human, or an LLM judge calibrated against the human on the repeated items | Single-rater noise | Calibration runs | Bavaresco et al. 2025; Thakur et al. 2024; Delcourt et al. 2026 |
| Recording the reviewer's prior knowledge of each system, and any stake in the method | Allegiance and familiarity | Minutes | Munder et al. 2013; Ko et al. 2015 |
| Judging before implementation, and again after | The gap between design judgement and later outcome | Two review sessions | Experts and metrics agreed on four equivalent systems, and both missed measured effort (Anda 2007; Sjøberg et al. 2012) |

**Trade-offs.** Blinding cannot be complete when one reviewer knows the systems and the
method (§5.2). The honest option is to attempt it, and to record what the reviewer
guessed. Every added protocol costs the one reviewer's time, which is the trials'
scarcest resource (§4, agent lens).

### 12.5 Decision-rule options

- **Unmet is reported as unmet, undetermined is never counted, and a negative result is
  a success of the trial.** These are the corpus's own rules (§10.2, lessons 5 and 13).
- **Doubt about a comparator withholds the expensive verdict.** An asymmetric rule of
  this kind lets doubt license a drop but not a keep (§10.2, lesson 4).
- **Materiality thresholds and a regression guard, fixed in advance.** This was the
  corpus's walkthrough design (§10.1).
- **A noise floor from the A/A comparison.** No difference smaller than the baseline's
  difference from itself counts as an effect (§4.5).
- **Intervals suited to small samples.** Use Wilson or Bayesian intervals, not
  normal-approximation ones (Bowyer et al. 2025; X). Compare arms paired by task and
  cluster by task (Miller 2024; T). Report pass^k for reliability (Yao et al. 2024; X).
- **A committed action for each outcome.** Ask of every measure, before the run, "If we
  get a negative result, will appropriate action be taken?" (Jaspan 2020; R).
- **Separate verdicts.** Give a verdict per seam and per kind of evidence (automated,
  measured, judged), and never sum across them. The corpus's review-yield analysis
  kept its three channels apart for this reason (§10.1).

### 12.6 What the trials cannot establish

- **A modest average effect.** Single-case and small-n designs have almost no power for
  effects below about d = 1.5 (Bouwmeester & Jongerling 2020; X). For agent comparisons,
  detecting ten points needs 120 to 200 tasks (Khatri 2026; X).
- **Generality beyond these systems and this reviewer.** Case studies generalise
  analytically, not statistically (Runeson & Höst 2009; A). The corpus's own caution
  applies: "The hit rates are hit rates here" (§10.4).
- **Long-run maintainability.** The trials are short. Downstream-change chains (§6.1)
  approximate it, and change-scenario predictions have poor measured predictive
  validity (§1.9).
- **Formal-verification savings from a design review alone.** The brief forbids that
  claim, and `compositional-reasoning` lists what the trials must not claim
  (compositional-reasoning §15).
- **Results for other models.** Agent results are dated and specific to a stack: "Skill
  efficacy is therefore an empirical property of a specific agent stack rather than a
  universal constant" (Li et al. 2026a; X). They should be re-measured, not inherited
  (compositional-reasoning §16.3).

## 13. Where the sources disagree

*Consumer: the evaluation design. Each disagreement below bears on a choice the design
must make. Positions are the sources'; the last line of each entry, where there is
one, is this survey's reading.*

**Structural measures**

1. **Is cyclomatic complexity just size?** Its inventor claimed independence from size
   (McCabe 1976). A file-level study found it redundant with size (Jay et al. 2009). A
   method-level study found it was not, and traced the redundancy to summing over files
   (Landman et al. 2016). *Both hold at their own level.*
2. **Should validation control for size, and how?** Control it (El Emam et al. 1999).
   Controlling it misspecifies the model, and size is the only valid metric (Evanco and
   Gil & Lalouche, via Tahir et al. 2018). Test per system (Tahir et al. 2018). Density
   normalisation fails, and some metrics add information beyond linear size (Chowdhury et
   al. 2022).
3. **The maintainability index.** It ran against measured effort on four equivalent
   systems (Sjøberg et al. 2012). It added the most over linear size in a method-level
   study (Chowdhury et al. 2022). A consultancy found it unexplainable and unactionable
   (Heitlager et al. 2007), and its thresholds were never recalibrated (van Deursen 2014).
4. **The same data, opposite headlines.** No metric captured understandability
   (Scalabrino et al. 2021); combined metrics did, weakly (Trockman et al. 2018).
5. **Can propagation cost compare systems of different size?** Its authors compare only
   matched pairs (MacCormack et al. 2006, 2012), and competitors show the size effect
   (Mo et al. 2016). A patent claims ranking a program's health against others (Cai et
   al. 2022).
6. **Does Decoupling Level register architectural change?** Its inventors report
   strong correlations with their proxies (Mo et al. 2016). The same group saw it hold
   nearly still through a major refactoring (Nayebi et al. 2019), and mask a coupled
   subsystem (Mo et al. 2018).
7. **Is Code Health validated?** The vendor concluded so from one correlation (Tornhill &
   Borg 2022). The vendor's reanalysis explained at most 3.8% of defect variance (Borg et
   al. 2024). The vendor's documentation calls it "the only code-level metric in our
   industry with a proven link to speed and quality" (CodeScene 2026).
8. **History-based or structural coupling?** Co-change explained most failure variance
   in two projects (Cataldo et al. 2009). Pairwise co-change measures were ill-behaved at
   Siemens (Schwanke et al. 2013). An independent industrial study found a weak relation
   (Kirbas et al. 2017).
9. **Socio-technical congruence.** A 32% effect at one company (Cataldo et al. 2008),
   and none across 25 projects (Mauerer et al. 2022).
10. **Does MQ measure quality or cluster count?** Its authors read a higher MQ as closer
    to the desired structure (Mitchell & Mancoridis 2006). Critics show it grows with
    cluster count (Praditwong et al. 2011; Lutellier et al. 2018).
11. **Is a higher module count good or bad?** Some clustering papers read it as cohesion
    (Sarhan et al. 2022). Component Balance penalises deviation both ways (Bouwers et al.
    2011). Microservice composites penalise both ends through different measures
    (Weerasinghe et al. 2026).
12. **Do developers' decompositions respect coupling and cohesion?** Yes, against random
    partitions (Paixao et al. 2018). No, against certified architectures and in developers'
    refactorings (Garcia et al. 2013a; Bavota et al. 2015). *The baselines differ.*
13. **Can design-time scenario analysis predict change?** Its methods aim at
    repeatability (Kazman et al. 2000). Its own authors report no accuracy data
    (Bengtsson et al. 2004). Measured once, it foresaw 2 of 11 complex changes (Lassing et
    al. 2003).

**Burden and explanation**

14. **Lines of proof as an effort measure.** Final size fitted effort closely (Staples et
    al. 2014), yet practitioners call proof lines "a problematic measure of proofs"
    (Andronick et al. 2012), and effort prediction was judged infeasible for a
    mathematical library (Aspinall & Kaliszyk 2016).
15. **Are reference specifications sound?** Benchmarks score against references (Thakur
    et al. 2025). Audits find the references wrong or weaker than generated specifications
    (Sosso et al. 2026; Ammanamanchi et al. 2026).
16. **Does decomposition reduce checking cost?** Rarely, at matched assurance (Cobleigh
    et al. 2008). A granularity choice trades assurance for cost (Ouyang et al. 2025a).
    *The two measure different things.*
17. **Do explicit obligations help callers?** Required parameters were expected to help
    and did not (Stylos & Clarke 2007). Counting explicit obligations rewards designs that
    fail silently (this survey's reading of Beckman et al. 2011).
18. **Are self-ratings of understanding usable?** As a cheap complement (Dunsmore & Roper
    2000), but they do not track performance (Rozenblit & Keil 2002; Stapleton et al.
    2020; Buçinca et al. 2020).
19. **Does capability improve faithfulness?** Larger models were less faithful on most
    tasks (Lanham et al. 2023). On a different test, with planted hints, "Reasoning models
    demonstrate significantly higher faithfulness than non-reasoning models", though they
    disclosed the hint only 25% and 39% of the time (Chen et al. 2025). *The tests
    differ.*

**Comparison and review**

20. **How much does the research group matter?** A 31% share (Shepperd et al. 2014), or
    much less once data set and metric family are separated (Tantithamthavorn et al.
    2016).
21. **Is a sample of one a weakness?** Not a valid criticism of a case study (Ralph et al.
    2020a), but an antipattern for engineering research in the same standards (Ralph et
    al. 2020a).
22. **Can iterative research be pre-registered?** Explore, then confirm (Gelman & Loken
    2013). Pre-register and report deviations (Nosek et al. 2018). Case studies are
    flexible by design (Runeson & Höst 2009).
23. **Does blinding hold?** Guesses were often right (Le Goues et al. 2018), and style
    identifies authors (Caliskan-Islam et al. 2015).
24. **Is adaptive comparative judgement reliable?** Its reliability statistic is
    inflated by adaptivity (Bramley 2015; Vitello & Bramley 2017).

**AI evaluation**

25. **Can LLM judges replace human judges?** On some tasks (Zheng et al. 2023; Ahmed et
    al. 2025). Not for code summaries or tours (Wang et al. 2025b; Balfroid et al. 2026),
    and variably by property (Bavaresco et al. 2025).
26. **Does prompting stop cheating?** Sharply, on one variant (Zhong et al. 2025).
    Negligibly, in the field (Von Arx et al. 2025).
27. **Is SWE-bench Verified clean?** It was built by careful screening (OpenAI 2024), and
    retired after audits (OpenAI 2026a; Aleithan et al. 2024).
28. **Perceived versus measured speed.** Developers overestimated a speed-up (Becker et
    al. 2025). In a vendor trial they underestimated one (Peng et al. 2023).
29. **Does human-friendly structure help agents?** Yes, per a vendor study (Borg et al.
    2026, for medium models). Not once confounds are removed (Kang et al. 2024). Classic
    metrics do not explain downstream outcomes (Patel et al. 2026).
30. **Does more context help?** Sometimes (Li et al. 2026a). Non-monotonically (Yang et al.
    2024). Flattened structure hurt (Ouyang et al. 2025b).

**Measurement practice**

31. **Do multiple measures cure dysfunction?** Yes (Thomas & Uminsky 2020). Doubted since
    Ridgway (read through Campbell 1976). Too many are ignored (Bouwers et al. 2012).
32. **Does a metric's exact construction matter?** Rarely, in practice (Bouwers et al.
    2012). Construct validity is the point (Kaner & Bond 2004; Tempero & Ralph 2026).
33. **Coverage.** Not a quality target once size is controlled (Inozemtseva & Holmes
    2014). Mostly welcomed by developers (Ivanković et al. 2019).

## 14. Sources that belong to sibling surveys

*Consumer: the sibling surveys and their combiners. This survey read these sources for
what they say about measurement. Their substantive findings belong to the siblings
named, which may want to read them for their own questions.*

- **`decomposition-moves`**
  - The downstream-change design (Patel et al. 2026) is the nearest existing instrument
    for "independent change" as a property of a design.
  - The modularity confound (Kang et al. 2024) and agents' preference for monoliths
    (Hu et al. 2026) bear on the central AI claim.
  - Metric-optimal decompositions diverge from developers' choices at a cost of about 57%
    disruption (Paixao et al. 2018), and search fragments designs (Bavota et al. 2012).
  - Candidate boundaries can be scored by replaying change history (Mockus & Weiss 2001).
- **`compositional-reasoning`**
  - Specification granularity trades state-space size against model–code gaps (Ouyang
    et al. 2025a).
  - Verifier instability under renaming (Zhou et al. 2023).
  - Abandoned proof attempts are invisible in version control, which bears on its trial
    claim about recording abandoned attempts (Ringer et al. 2020).
  - Specification quality measured by discrimination (Endres et al. 2024; Lahiri 2024).
  - Gaming of "verifies" under training pressure (Aggarwal et al. 2024).
  - Kernel-checked benchmarks with defective statements (Ammanamanchi et al. 2026).
- **`design-representations`**
  - Faithfulness of stated reasoning (Turpin et al. 2023; Lanham et al. 2023; Chen et
    al. 2025).
  - Omission detection by reconstruction (Smith & Zilles 2023; Denny et al. 2024).
  - Code tours and their judges (Kara et al. 2026; Balfroid et al. 2026).
  - LLM judges of diagrams and architectures (Shbita et al. 2025; Ferrari et al. 2024;
    Li et al. 2026b).
  - Documentation upkeep erasing a benefit (Arisholm et al. 2006).
- **`existing-system-recomposition`**
  - Tangled and non-essential commits as threats to history-based discovery (Herzig &
    Zeller 2013; Kawrykow & Robillard 2011).
  - Audits of passing patches as evidence on the limits of test oracles (Wang et al.
    2025a; OpenAI 2026a).
  - A generate-then-judge splitting method that overwhelmed its experts (Glorie et al.
    2008).
- **`strategy-catalogues`**
  - Skill benchmarks and their detectable effects (Li et al. 2026a; Han et al. 2026; Xu
    & Wu 2026) extend its handoff.
  - Metric pitfalls in practice (Bouwers et al. 2012) bear on any catalogue that scores
    its strategies.

## 15. Search silence and limits

*Consumer: the evaluation design, and anyone extending this survey. The research family
requires an explicit note wherever the search found silence. Each item says whether the
search ran and found nothing, could not reach a source, or did not run.*

### 15.1 Searched, and found nothing

**Structural measures**

- No independent validation of Martin's package metrics (instability, abstractness,
  distance from the main sequence) against defects, effort or expert judgement.
- No independent validation or critique of Decoupling Level, and none of CodeScene's
  Code Health.
- No size-normalised form of propagation cost.
- No study that replays one change history against two or more alternative module
  decompositions and checks the outcome.

**Burden and explanation**

- No source reports the cost of one obligation for a human and for an agent side by
  side.
- No prospective validation of proof-size or specification-size measures against later
  re-verification cost.
- No measurement of caller obligations with agents as the callers.
- Apart from one exhaustive study (Cobleigh et al. 2008), no comparison of
  model-checking cost between design alternatives at matched bounds and assurance.
- No study that validates an omission-detection protocol against omissions later
  confirmed in real design explanations.
- No validated instrument for the effort of producing a design explanation.

**Review and comparison**

- No study of the test–retest reliability of one expert judging software designs. The
  search did not target it specifically.
- No study relating architecture-level structure measures of a real repository to agent
  success with size controlled. The nearest are §6.1's studies.
- No power analysis or run-count calculation for comparing two agent-driven processes on
  a handful of cases.
- No validation of an LLM judge on software design artefacts against expert judgement of
  design quality.
- No agreement statistic reported in several benchmark audits (OpenAI 2024; Aleithan et
  al. 2024; Wang et al. 2025a; OpenAI 2026a, 2026b), and no false-negative estimate for
  LLM judges of agent traces.

**Measurement practice**

- No frequency data on the gaming of any software measure.
- No outcome validation of any multi-measure scheme.
- No study of an agent-driven process optimising a coupling, cohesion or modularity
  score.
- No primary data behind the claim that four in five metrics programmes fail
  (Goethert & Hayes 2001).
- No formal withdrawal of the maintainability index by a tool vendor.
- No study of LLM judges anchoring on a displayed metric.
- Few cost figures for running a measurement programme.

**In the corpus** (§10.3)

- No corpus skill defines a counting rule for interface obligations, caller burden or
  entanglement.
- `grove-design` and `grove-planning` say nothing about measuring or accepting a design.
- No corpus record carries a token or money cost.

### 15.2 Evidence that could not be reached

No login, bot wall, paywall or challenge was circumvented, and no copy from a piracy
site was used.

- **Code-level measures.**
  - Only on IEEE Xplore, so read only through other sources: the study of class size as
    a confounder (El Emam et al. 2001), a comment on it (Evanco 2003), and a study of
    thresholds (Benlarbi et al. 2000). The full text of Anda 2007 was also out of reach,
    and only its abstract was read.
  - Gil & Lalouche 2017, behind a Springer bot wall.
  - Herraiz & Hassan's chapter on metrics, paywalled; the only free copy found was on a
    piracy site and was not used.
- **Architecture measures.**
  - Baldwin et al. 2014, on mapping hidden structure with network methods.
  - The DV8 tool paper (Cai & Kazman 2019).
  - Koziolek and colleagues' 2013 study of architecture sustainability measures.
  - Amanatidis and colleagues' 2020 benchmark of agreement among technical-debt tools.
  - Pisch and colleagues' 2024 M-score paper.
  - Hora and colleagues' 2018 study of untracked changes.
- **Comparing decompositions.**
  - Candela and colleagues' 2016 study of whether cohesion and coupling are enough.
  - A replay-based evaluation of change-propagation tools (Hassan & Holt 2006).
  - Shtern & Tzerpos 2012.
  - Proksch and colleagues' 2016 reality check of recommender evaluations.
  - Lindvall & Sandahl 1998, read only through three later papers.
- **Explanation.** Several code-comprehension methodology papers (Siegmund 2016;
  Siegmund & Schumann 2015; Feigenspan 2012), and the full text of Fox et al. 2011, of
  which only the abstract was read.
- **Process comparison.**
  - Arcuri & Briand's guide to statistical tests.
  - The DESMET series, read as abstracts only.
  - Anda et al. 2009, available only on an unofficial mirror, so read through a
    review.
  - Wieringa & Moralı's paper, for which slides were used instead.
  - Sacks et al. 1982 and Munder et al. 2013, abstracts only.
- **Review.** Kitchenham et al. 2003 and Vegas et al. 2016, on crossover designs,
  and Maranzano et al. 2005, on architecture reviews.
- **AI measurement.** Three openai.com pages were bot-walled and were read through
  Internet Archive snapshots (OpenAI 2024, 2026a, 2026b), marked "archived copy". The
  full texts of Cui et al. 2024 and Cámara et al. 2023 were unreachable.
- **Metric dysfunction.**
  - Read only through other sources, or not at all: Strathern 1997 and Goodhart 1975;
    Fenton & Neil's critiques; Hall & Fenton 1997; Pfleeger 1993; Daskalantonakis 1992;
    Offen & Jeffery; Umarji & Seaman 2008; Kerr's "folly of rewarding A"; Ridgway 1956;
    Austin's book on measurement in organisations.
  - SPACE was read as an abstract only.

### 15.3 Not run

The ten evidence passes were interrupted by a usage limit and resumed with a cap on new
entries (see *How the evidence was gathered*, under Scope and confidence). The cap, not
the search budget, left these unsearched.

- **Code-level measures.** Open copies of Weyuker 1988, Kitchenham, Pfleeger & Fenton
  1995, Fenton 1994, Chidamber & Kemerer 1994, and Shepperd 1988. The maintainability
  index's origin papers. Threshold derivation from benchmarks (Alves et al. 2010).
- **Architecture measures.** Gall et al. 1998, D'Ambros et al. 2009, Ajienka et al. 2018,
  MacCormack & Sturtevant 2016, the SQALE method, and the Arcan tool paper.
- **Comparing decompositions.** Ripple-effect and design-stability measures,
  change-impact precision and recall, the nano-service anti-pattern, and studies of
  refactorings that move metrics.
- **Burden.** User studies of specification languages (Finney 1996; Snook & Harrison;
  Alloy4Fun), critiques of the SV-COMP verification competition, vacuity and coverage for
  model checking, and the Verus paper.
- **Explanation.** Pennington's and Letovsky's comprehension models, validity of
  think-aloud in software engineering, the SOLO taxonomy primaries, and "explain in plain
  English" studies.
- **Process comparison.** About twenty-five targets, including Stol & Fitzgerald 2018,
  Dybå 2006, Hevner 2004, novelty effects, and single-case designs in
  software engineering.
- **Review.** Delphi and Thurstone methods, Shanteau 1992, Jørgensen's reviews of expert
  estimation, and architecture-review surveys.
- **AI measurement.** A contamination survey, benchmark signal-to-noise analysis,
  sources of non-determinism in inference, and several judge and trace-analysis
  benchmarks.
- **Metric dysfunction.** Bevan & Hood, surrogation, Holmstrom & Milgrom's multitask
  model, DeMarco 2009, and a survey of over two hundred managers on measurement
  programmes.

### 15.4 Deliberately left out

- **Substantive findings.** Which decompositions help, how design choices change
  verification cost, and which views explain composition belong to the sibling surveys
  (§14).
- **Psychometric theory in depth**, such as item response theory and generalisability
  theory. Its one direct test with language models found item analysis ineffective at
  reducing variance (Madaan et al. 2024).
- **Team productivity frameworks** beyond the measurement critique (§7.6).
- **Usability testing** beyond API usability (§2.6).

### 15.5 Limits of this survey

- **Evidence from other fields.** Some key evidence comes from outside software
  engineering: historical controls from medicine (Sacks et al. 1982), allegiance from
  psychotherapy (Munder et al. 2013), single-case standards from education (Kratochwill et
  al. 2010), and order effects from law and elections (Danziger et al. 2011; Bruine de
  Bruin 2005). Transfer is by analogy.
- **Inventor validation.** Much of the validity evidence for architecture measures and
  vendor scores comes from the measures' inventors or vendors, and is marked where it
  occurs.
- **Dated agent evidence.** The agent-measurement literature is from 2023 to 2026, and
  moves quickly. Several sources are preprints or blog posts.
- **Partial reading.** Many entries were read in part or as abstracts. Each reference
  says how its source was read (§16).
- **What the quotation check shows.** A mechanical check confirmed that every quotation
  appears in a saved source text, and a second listing tied each quotation to its source
  file. Neither checks that a quotation is used fairly; that rests on the reading.

## 16. References

Each entry gives the source as it was read. In brackets it gives the evidence letter
this survey assigns and how the source was accessed:

- **full**: the primary text was read;
- **partial**: named sections of the primary were read;
- **abstract**: only the abstract, landing page or introduction was read;
- **secondary**: the source was read only through another source;
- **inaccessible** or **not read**: §15 records the attempt or the omission;
- **archived copy**: the page was read from an Internet Archive snapshot because the
  live page was bot-walled.

Text in quotation marks or italics is the source's own title. Unquoted text describes
the source. Several entries name the version actually read, such as a preprint, an
author's copy or a copy held from an earlier session of this grove. A dash in place
of a letter marks a source this survey did not read.

**In-repository sources.** Paths are relative to the repository root.

- `docs/evaluations/writing-code-walkthroughs/` (§10).
- `docs/evaluations/editorial-pipeline-pilot/` (§10).
- `docs/results-of-formal-methods-trial.md` and `docs/formalism-findings.md` (§10).
- `docs/review-yield.md` (§10).
- `docs/research/wording-micro-test.md` (§10).
- `docs/loop-record.md` and `docs/preservation-baseline.md` (§10).
- `plugins/linkuistics/skills/model-led-development/SKILL.md` and its
  `references/instruments.md` and `references/keeping-a-log.md` (§10).
- `plugins/linkuistics/skills/doubt-driven-development/SKILL.md` (§10).
- `plugins/linkuistics/skills/simplify-project/SKILL.md` (§10.3).
- `plugins/linkuistics/skills/codebase-design/SKILL.md` (§10.3).
- `plugins/grove/skills/grove-design/SKILL.md` and
  `plugins/grove/skills/grove-planning/SKILL.md` (§10.3, §15).
- The sibling surveys: `docs/research/decomposition-moves.md`,
  `docs/research/compositional-reasoning.md`,
  `docs/research/existing-system-recomposition-a.md`,
  `docs/research/design-representations-a.md` and
  `docs/research/strategy-catalogues-a.md`, cited by section.

**External sources.**

- **Adebayo et al. 2018.** Sanity checks for saliency maps (Adebayo, Gilmer, Muelly, Goodfellow, Hardt & Kim, 2018). https://arxiv.org/pdf/1810.03292 (NeurIPS 2018; arXiv 1810.03292v3.) *[X; partial]*
- **Aggarwal et al. 2024.** AlphaVerus: bootstrapping formally verified code generation through self-improving translation and treefinement (Aggarwal, Parno & Welleck, 2024). https://arxiv.org/pdf/2412.06176 (arXiv:2412.06176v1, 9 Dec 2024) *[X; partial]*
- **Ahmed et al. 2025.** Can LLMs replace manual annotation of software engineering artifacts? (Ahmed, Devanbu, Treude & Pradel, 2025). https://arxiv.org/pdf/2408.05534v2 (MSR 2025 (venue not verified); arXiv:2408.05534v2 (4 Feb 2025).) *[M; partial]*
- **Ajami et al. 2017.** Syntax, predicates, idioms — what really affects code complexity? (Ajami, Woodbridge & Feitelson, 2017; EMSE 2019). https://www.cs.huji.ac.il/~feit/papers/Complexity17ICPC.pdf (author copy) (ICPC 2017 (25th International Conference on Program Comprehension), DOI 10.1109/ICPC.2017.39 — the version read. Journal version: Empirical Software Engineering 24(1):287–328, 2019 (online 2018), DOI 10.1007/s10664-018-9628-3 (not read).) *[X; partial]*
- **Ajienka et al. 2018.** A study of change coupling (Ajienka, Capiluppi & Counsell, 2018). Empirical Software Engineering; listed as a architecture search target and not searched *[—; not read]*
- **Aleithan et al. 2024.** SWE-Bench+: enhanced coding benchmark for LLMs (Aleithan, Xue, Mohajer, Nnorom, Uddin & Wang, 2024). https://arxiv.org/pdf/2410.06992v2 (arXiv:2410.06992v2 (10 Oct 2024), preprint "under review"; dataset at Zenodo record 13879453.) *[M; partial]*
- **Alves et al. 2010.** Deriving metric thresholds from benchmark data (Alves, Ypma & Visser, 2010). ICSM 2010, DOI 10.1109/ICSM.2010.5609747; located, not read *[—; not read]*
- **Ammanamanchi et al. 2026.** Faults in our formal benchmarking: dataset defects and evaluation failures in Lean theorem proving (Ammanamanchi, Bhat & Biderman, 2026). copy held from an earlier session (Proceedings of the 43rd International Conference on Machine Learning (ICML 2026), PMLR 306; arXiv:2606.29493v1 (28 Jun 2026); checkers at github.com/Shashi456/atp-checkers.) *[M; partial]*
- **Anda 2007.** Assessing software system maintainability using structural measures and expert assessments (Anda, 2007). https://api.openalex.org/works/doi:10.1109/ICSM.2007.4362633 (abstract reconstructed from OpenAlex; full text only on IEEE Xplore — inaccessible; no open copy found via search, Simula pages 404) (ICSM 2007 (23rd IEEE International Conference on Software Maintenance), pp. 204–213; DOI 10.1109/ICSM.2007.4362633.) *[M; abstract]*
- **Anda et al. 2009.** Variability and reproducibility in software engineering: a study of four companies that developed the same system (Anda, Sjøberg & Mockus, 2009). https://neverworkintheory.org/2011/09/22/variability-and-reproducibility-in-software-engineering-a-study-of-four-companies-that-developed-the-same-system.html (review by G. Wilson reproducing the paper's abstract) (IEEE Transactions on Software Engineering 35(3):407–429, 2009; DOI 10.1109/TSE.2008.89.) *[M; secondary]*
- **Andronick et al. 2012.** Large-scale formal verification in practice: a process perspective (Andronick, Jeffery, Klein, Kolanski, Staples, Zhang & Zhu, 2012). copy held from an earlier session (ICSE 2012, pp. 1002–1011; DOI 10.1109/ICSE.2012.6227120) *[R; partial]*
- **Arcelli Fontana et al. 2019.** Are architectural smells independent from code smells? An empirical study (Arcelli Fontana, Lenarduzzi, Roveda & Taibi, 2019). https://arxiv.org/pdf/1904.11755v1 (Journal of Systems and Software, 2019 (volume/pages/DOI not verified for this survey). Text read is arXiv:1904.11755v1 ("Preprint submitted to Journal of System and Software", 29 April 2019).) *[M; partial]*
- **Arisholm et al. 2006.** The impact of UML documentation on software maintenance: an experimental evaluation (Arisholm, Briand, Hove & Labiche, 2006). https://web.archive.org/web/20060502010754id_/http://squall.sce.carleton.ca:80/pubs/tech_report/TR_SCE-05-11-ver2.pdf (IEEE TSE 32(6):365–381 (2006); DOI 10.1109/TSE.2006.59 (Crossref-verified). Text read is the technical-report version, Simula TR 2005-14 / Carleton TR SCE-05-11 v2; page locators follow the TR.) *[X; partial; archived copy]*
- **Aspinall & Kaliszyk 2016.** Towards formal proof metrics (Aspinall & Kaliszyk, 2016). copy held from an earlier session (FASE 2016, LNCS 9633, pp. 325–341; DOI 10.1007/978-3-662-49665-7_19) *[M; partial]*
- **Atil et al. 2024.** Non-determinism of "deterministic" LLM settings (Atil, Aykent, Chittams, … Baldwin, 2024/2025). https://arxiv.org/pdf/2408.04667v5 (arXiv:2408.04667v5 (2 Apr 2025), preprint under review (a listing cites an earlier version under the title LLM stability: a detailed analysis with some surprises; not checked); Penn State and Comcast AI Technologies.) *[M; partial]*
- **Badertdinov et al. 2025.** SWE-rebench: an automated pipeline for task collection and decontaminated evaluation of software engineering agents (Badertdinov, Golubev, … Yangel, 2025). https://arxiv.org/pdf/2505.20411v2 (arXiv:2505.20411v2 (4 Nov 2025), Nebius; dataset on HuggingFace; public leaderboard.) *[M; partial]*
- **Baldwin et al. 2014.** "Hidden structure: using network methods to map system architecture" (Baldwin, MacCormack & Rusnak, 2014). Research Policy; HBS working paper 13-093; bot wall and HTTP 403 *[—; inaccessible]*
- **Balfroid et al. 2026.** How developers experience debugging unfamiliar codebases with code tours generated and evaluated by local LLMs (Balfroid, Albert, Aliti, Devroey & Vanderose, 2026). https://arxiv.org/pdf/2607.26987v2 (arXiv:2607.26987v2 (5 Aug 2026), preprint submitted to Elsevier.) *[M; partial]*
- **Basili et al. 1994.** The goal question metric approach (Basili, Caldiera & Rombach, 1994). https://www.cs.umd.edu/~mvz/handouts/gqm.pdf (In J. J. Marciniak (ed.), *Encyclopedia of Software Engineering*, Wiley, 1994 (vol. 1, pp. 528–532 per the citation in a cited source's reference list). Text read: a University of Maryland copy (10 pp., unpaginated manuscript).) *[A; partial]*
- **Basili et al. 1996a.** A validation of object-oriented design metrics as quality indicators (Basili, Briand & Melo, 1996). https://www.sdml.cs.kent.edu/library/Basili96.pdf (scan hosted in the Kent State SDML lab library; OCR for this survey with tesseract) (IEEE Transactions on Software Engineering 22(10):751–761, October 1996; DOI 10.1109/32.544352.) *[M; partial]*
- **Basili et al. 1996b.** The empirical investigation of perspective-based reading (Basili, Green, Laitenberger, Lanubile, Shull, Sørumgård & Zelkowitz, 1996). https://www.cs.umd.edu/~mvz/handouts/emp_pbr.pdf (Empirical Software Engineering 1(2):133–164 (1996); DOI 10.1007/BF00368702 (Crossref-verified). The text read is an author-affiliated copy (co-author Zelkowitz's UMD handout).) *[X; partial]*
- **Bass et al. 2006.** Risk themes discovered through architecture evaluations (Bass, Nord, Wood & Zubrow, 2006). https://www.sei.cmu.edu/documents/771/2006_005_001_14783.pdf (CMU/SEI-2006-TR-012, Software Engineering Institute, September 2006 (conference version: WICSA 2007).) *[M; partial]*
- **Baum et al. 2019.** Associating working memory capacity and code change ordering with code review performance (Baum, Schneider & Bacchelli, 2019). https://zenodo.org/records/2001923/files/article.pdf (accepted manuscript; the Springer link served a bot-challenge page, not used) (Empirical Software Engineering 24(4), pp. 1762–1798, 2019; DOI 10.1007/s10664-018-9676-8) *[X; partial]*
- **Bavaresco et al. 2025.** LLMs instead of human judges? A large scale empirical study across 20 NLP evaluation tasks (JUDGE-BENCH) (Bavaresco, Bernardi, Bertolazzi, … Testoni, 2025). https://arxiv.org/pdf/2406.18403v3 (ACL 2025 (venue not verified); arXiv:2406.18403v3 (2 Jun 2025); data at github.com/dmg-illc/JUDGE-BENCH.) *[M; partial]*
- **Bavota et al. 2012.** Putting the developer in-the-loop: an interactive GA for software re-modularization (Bavota, Carnevale, De Lucia, Di Penta & Oliveto, 2012). https://www.inf.usi.ch/faculty/bavota/papers/ssbse2012.pdf (Proc. SSBSE 2012, LNCS 7515, pp. 75–89; DOI 10.1007/978-3-642-33119-0_7 (author copy; page numbers are LNCS pages = preprint page + 74)) *[X; partial]*
- **Bavota et al. 2013.** An empirical study on the developers' perception of software coupling (Bavota, Dit, Oliveto, Di Penta, Poshyvanyk & De Lucia, 2013). https://www.cs.wm.edu/~denys/pubs/ICSE'13-CouplingStudy-CAMERA.pdf (copy held from an earlier session) (ICSE 2013 (35th International Conference on Software Engineering), pp. 692–701; DOI 10.1109/ICSE.2013.6606615.) *[M; partial]*
- **Bavota et al. 2015.** An experimental investigation on the innate relationship between quality and refactoring (Bavota, De Lucia, Di Penta, Oliveto & Palomba, 2015). copy held from an earlier session (Journal of Systems and Software 107:1–14, 2015; DOI 10.1016/j.jss.2015.05.024) *[M; partial]*
- **Bean et al. 2025.** Measuring what matters: construct validity in large language model benchmarks (Bean, Kearns, Romanou, … Rocher & Mahdi, 2025). https://arxiv.org/pdf/2511.04703v1 (NeurIPS 2025, Track on Datasets and Benchmarks; arXiv:2511.04703v1.) *[M; full]*
- **Becker et al. 2025.** Measuring the impact of early-2025 AI on experienced open-source developer productivity (Becker, Rush, Barnes & Rein, METR, 2025). https://arxiv.org/pdf/2507.09089 (copy held from an earlier session) (arXiv 2507.09089v2, 25 Jul 2025) *[X; partial]*
- **Becker et al. 2026.** We are changing our developer productivity experiment design (Becker, Rush, Cunningham, Rein & Mahamud, METR, 2026). https://metr.org/blog/2026-02-24-uplift-update/ (copy held from an earlier session) (METR blog, 24 Feb 2026) *[R; full]*
- **Beckman et al. 2011.** An empirical study of object protocols in the wild (Beckman, Kim & Aldrich, 2011). http://www.cs.cmu.edu/~aldrich/papers/aldrich-empirical-ecoop11.pdf (ECOOP 2011, LNCS 6813, pp. 2–26; DOI 10.1007/978-3-642-22655-7_2) *[M; partial]*
- **Bengtsson et al. 2004.** Architecture-level modifiability analysis (ALMA) (Bengtsson, Lassing, Bosch & van Vliet, 2004). https://www.cs.vu.nl/~hans/publications/y2004/alma.pdf (Journal of Systems and Software 69(1–2):129–147, 2004; DOI 10.1016/S0164-1212(03)00080-3) *[A; partial]*
- **Benlarbi et al. 2000.** "Thresholds for object-oriented measures" (Benlarbi, El Emam, Goel & Rai, 2000). ISSRE 2000; IEEE only; read through El Emam 2001 *[—; secondary]*
- **Bessey et al. 2010.** A few billion lines of code later: using static analysis to find bugs in the real world (Bessey, Block, Chelf, Chou, Fulton, Hallem, Henri-Gros, Kamsky, McPeak & Engler, 2010). https://web.stanford.edu/~engler/BLOC-coverity.pdf (last author's Stanford page; a 60 MB scan-quality PDF with a text layer; the PDF was deleted after text extraction to avoid keeping a large file) (*Communications of the ACM* 53(2):66–75, February 2010, doi:10.1145/1646353.1646374.) *[R; partial]*
- **Beyer et al. 2019.** Reliable benchmarking: requirements and solutions (Beyer, Löwe & Wendler, 2019). https://www.sosy-lab.org/research/pub/2019-STTT.Reliable_Benchmarking_Requirements_and_Solutions.pdf (International Journal on Software Tools for Technology Transfer 21(1), pp. 1–29 (online 2017); DOI 10.1007/s10009-017-0469-y) *[X; partial]*
- **Bloomfield & Rushby 2020.** Assurance 2.0: a manifesto (Bloomfield & Rushby, 2020). https://arxiv.org/pdf/2004.10474 (arXiv 2004.10474v3 (2020); also presented at the Safety-Critical Systems Symposium 2021 (venue per later citations; not verified here).) *[A; partial]*
- **Borg et al. 2024.** Increasing, not diminishing: investigating the returns of highly maintainable code (Borg, Pruvost, Mones & Tornhill, 2024). https://arxiv.org/pdf/2401.13407v1 (TechDebt 2024, pp. 21–30; DOI 10.1145/3644384.3644471. Text read is arXiv:2401.13407v1.) *[M; partial]*
- **Borg et al. 2026.** Code for machines, not just humans: quantifying AI-friendliness with code health metrics (Borg, Hagatulah, Tornhill & Söderberg, 2026). https://arxiv.org/pdf/2601.02200 (arXiv 2601.02200v1, 5 Jan 2026 (ACM template, venue placeholder; CodeScene and Lund University)) *[M; full]*
- **Bouwers et al. 2011.** Quantifying the analyzability of software architectures (Component Balance) (Bouwers, Correia, van Deursen & Visser, 2011). https://repository.tudelft.nl/file/File_1c425f06-1325-4429-a83f-744af8b81317 (Proc. 9th WICSA, pp. 83–92, 2011; DOI 10.1109/WICSA.2011.20. Text read: TU Delft technical report TUD-SERG-2011-005 (PDF pages; printed page = PDF page − 2)) *[M; partial]*
- **Bouwers et al. 2012.** Getting what you measure: four common pitfalls in using software metrics for project management (Bouwers, Visser & van Deursen, 2012). https://repository.ubn.ru.nl/bitstream/handle/2066/103392/103392.pdf?sequence=1&isAllowed=y (via http://hdl.handle.net/2066/103392; the Queue and ACM DL pages returned bot walls) (*ACM Queue* 10(5), 2012; also *Communications of the ACM* 55(7):54–59, 2012, doi:10.1145/2209249.2209266. Text read: authors' preprint (7 pp.) in the Radboud University repository, labelled "Author’s version preprint".) *[R; full]*
- **Bouwers et al. 2013.** Evaluating usefulness of software metrics: an industrial experience report (Bouwers, van Deursen & Visser, 2013). http://ericbouwers.github.io/papers/icse13.pdf (author copy) (ICSE 2013 (SEIP), pp. 921–930; DOI 10.1109/ICSE.2013.6606641.) *[R; partial]*
- **Bouwers et al. 2014.** Quantifying the encapsulation of implemented software architectures (Bouwers, van Deursen & Visser, 2014). http://ericbouwers.github.io/papers/icsme2014_bouwers.pdf (author copy) (ICSME 2014, pp. 211–220; DOI 10.1109/ICSME.2014.43.) *[M; partial]*
- **Bouwmeester & Jongerling 2020.** Power of a randomization test in a single case multiple baseline AB design (Bouwmeester & Jongerling, 2020). https://pmc.ncbi.nlm.nih.gov/articles/PMC7004358/ (PLOS ONE 15(2):e0228355, 2020; DOI 10.1371/journal.pone.0228355; PMC7004358.) *[X; partial]*
- **Bouzenia & Pradel 2025.** Understanding software engineering agents: a study of thought-action-result trajectories (Bouzenia & Pradel, 2025). https://arxiv.org/pdf/2506.18824 (arXiv 2506.18824v2, 8 Oct 2025 (CISPA); venue not printed in the copy read) *[M; partial]*
- **Bowyer et al. 2025.** Position: don't use the CLT in LLM evals with fewer than a few hundred datapoints (Bowyer, Aitchison & Ivanova, 2025). https://arxiv.org/pdf/2503.01747v3 (Proceedings of the 42nd International Conference on Machine Learning (ICML 2025), PMLR 267 (position track); arXiv:2503.01747v3; Python library bayes_evals.) *[X; partial]*
- **Bramley 2015.** Investigating the reliability of Adaptive Comparative Judgment (Bramley, 2015), carrying Pollitt 2012 as secondary. https://www.cambridgeassessment.org.uk/Images/232694-investigating-the-reliability-of-adaptive-comparative-judgment.pdf ; https://www.cambridgeassessment.org.uk/Images/296241-the-reliability-of-adaptive-comparative-judgment.pdf (Cambridge Assessment Research Report, 23 March 2015 (companion conference abstract: Bramley & Wheadon, "The reliability of Adaptive Comparative Judgment", AEA-Europe, Glasgow, Nov 2015). Secondary: Pollitt, "The method of Adaptive Comparative Judgement", Assessment in Education: Principles, Policy & Practice 19(3):281–300, 2012, doi:10.1080/0969594X.2012.665354 (quoted via Bramley).) *[T; full]*
- **Brand et al. 2025.** What skills does SWE-bench Verified evaluate? (Brand & Denain, Epoch AI, 2025); with OpenAI 2024, "Introducing SWE-bench Verified". https://epoch.ai/blog/what-skills-does-swe-bench-verified-evaluate (Epoch AI report, 13 Jun 2025, epoch.ai (CC-BY). OpenAI, "Introducing SWE-bench Verified", openai.com blog, Aug 2024 — not read (see Access).) *[M; full]*
- **Briand et al. 1996.** Property-based software engineering measurement (Briand, Morasca & Basili, 1996). https://www.sdml.cs.kent.edu/library/Briand96.pdf (scan in Kent State SDML lab library; OCR for this survey) (IEEE Transactions on Software Engineering 22(1):68–86, January 1996; DOI 10.1109/32.481535.) *[T; partial]*
- **Briand et al. 1997.** A unified framework for cohesion measurement in object-oriented systems (Briand, Daly & Wüst, 1997/1998). https://www.sdml.cs.kent.edu/library/Briand'97a.pdf (Kent State SDML lab library; OCR-quality text) (Proceedings of the 4th International Software Metrics Symposium (METRICS '97), pp. 43–53, IEEE, 1997, DOI 10.1109/METRIC.1997.637164 — the version read. Journal version: Empirical Software Engineering 3(1):65–117, 1998, DOI 10.1023/A:1009783721306 (not read); technical report ISERN-97-05.) *[A; partial]*
- **Briand et al. 1998.** A comprehensive empirical validation of design measures for object-oriented systems (Briand, Daly, Porter & Wüst, 1998). https://www.sdml.cs.kent.edu/library/Briand98.pdf (Kent State SDML lab library) (Proceedings of the 5th International Software Metrics Symposium (METRICS '98), IEEE, 1998 (page range not verified); journal version "Exploring the relationships between design measures and software quality in object-oriented systems", JSS 51(3), 2000 (not read).) *[M; partial]*
- **Bruine de Bruin 2005.** Save the last dance for me: unwanted serial position effects in jury evaluations (Bruine de Bruin, 2005). https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pubmed&id=15698823&rettype=abstract&retmode=text (Acta Psychologica 118(3):245–260, 2005; doi:10.1016/j.actpsy.2004.08.005.) *[M; abstract]*
- **Buçinca et al. 2020.** Proxy tasks and subjective measures can be misleading in evaluating explainable AI systems (Buçinca, Lin, Gajos & Glassman, 2020). https://arxiv.org/pdf/2001.08298 (IUI 2020 (25th Int. Conf. on Intelligent User Interfaces), 11 pp.; DOI 10.1145/3377325.3377498; arXiv 2001.08298.) *[X; full]*
- **Bursuc et al. 2025.** A benchmark for vericoding: formally verified program synthesis (Bursuc, Ehrenborg, Lin, Astefanoaei, Chiosa, Kukovec, Singh, Butterley, Bizid, Dougherty, Zhao, Tan & Tegmark, 2025). https://arxiv.org/pdf/2509.22908 (arXiv:2509.22908v1, 26 Sep 2025 (preprint)) *[X; partial]*
- **Cai & Kazman 2019.** "DV8: automated architecture analysis tool suites" (Cai & Kazman, 2019). TechDebt 2019, pp. 53–54, DOI 10.1109/TechDebt.2019.00015; landing pages and a bot wall only *[—; inaccessible]*
- **Cai et al. 2022.** US 11,422,800 B2: Identifying and quantifying architectural debt and decoupling level: a metric for architectural maintenance complexity (inventors Cai, Xiao, Kazman & Mo; granted 2022). https://patents.google.com/patent/US11422800B2/en (United States Patent US 11,422,800 B2; application US16/063,501 filed 2016-12-19, priority date 2015-12-18, pre-grant publication US 2018/0374024 A1, granted 2022-08-23; original assignee Drexel University (per Google Patents).) *[A; partial]*
- **Caliskan-Islam et al. 2015.** De-anonymizing programmers via code stylometry (Caliskan-Islam, Harang, Liu, Narayanan, Voss, Yamaguchi & Greenstadt, 2015). https://www.usenix.org/system/files/conference/usenixsecurity15/sec15-paper-caliskan-islam.pdf (Proceedings of the 24th USENIX Security Symposium, Washington DC, 2015, pp. 255–270 (open access proceedings).) *[X; partial]*
- **Cámara et al. 2023.** On the assessment of generative AI in modeling tasks: an experience report with ChatGPT and UML (Cámara, Troya, Burgueño & Vallecillo, 2023). https://api.crossref.org/works/10.1007/s10270-023-01105-5 (abstract) (Software and Systems Modeling 22(3):781–793, 2023; doi:10.1007/s10270-023-01105-5) *[R; abstract]*
- **Campbell 1976.** Assessing the impact of planned social change (Campbell, 1976/1979). https://jmde.com/index.php/jmde_1/article/download/297/292 (Occasional Paper Series #8, Public Affairs Center, Dartmouth College, December 1976; published as *Evaluation and Program Planning* 2(1):67–90, 1979, doi:10.1016/0149-7189(79)90048-X. Text read: the reprint "with permission of The Public Affairs Center, Dartmouth College" in *Journal of MultiDisciplinary Evaluation* 7(15):3–43, February 2011 (open access). Page numbers are the JMDE reprint's.) *[A; partial]*
- **Campbell 2017.** Cognitive Complexity: a new way of measuring understandability (Campbell, SonarSource white paper, 2017–2023). https://www.sonarsource.com/docs/CognitiveComplexity.pdf (SonarSource S.A. white paper, Version 1.7, 29 August 2023 (first published 2017; the evaluation of "developer response" appeared separately in Campbell, TechDebt 2018, not read here — known via Muñoz Barón et al. 2020).) *[A; full]*
- **Carterette et al. 2008.** Here or there: preference judgments for relevance (Carterette, Bennett, Chickering & Dumais, 2008). https://www.microsoft.com/en-us/research/wp-content/uploads/2008/01/HereOrThere-ECIR-2008.pdf (ECIR 2008, LNCS 4956, pp. 16–27; doi:10.1007/978-3-540-78646-7_5. Read as the authors' preprint.) *[X; partial]*
- **Cataldo et al. 2008.** Socio-technical congruence: a framework for assessing the impact of technical and work dependencies on software development productivity (Cataldo, Herbsleb & Carley, 2008). https://herbsleb.org/web-pubs/pdfs/cataldo-socio-2008.pdf (ESEM 2008, pp. 2–11; DOI 10.1145/1414004.1414008.) *[M; partial]*
- **Cataldo et al. 2009.** Software dependencies, work dependencies, and their impact on failures (Cataldo, Mockus, Roberts & Herbsleb, 2009). https://herbsleb.org/web-pubs/pdfs/cataldo-software-2009.pdf (per held file header) (IEEE TSE 35(6):864–878, 2009; DOI 10.1109/TSE.2009.42.) *[M; partial]*
- **Cemri et al. 2025.** Why do multi-agent LLM systems fail? (MAST) (Cemri, Pan, Yang, Agrawal, … Gonzalez & Stoica, 2025). https://arxiv.org/pdf/2503.13657v3 (arXiv:2503.13657v3 (26 Oct 2025); UC Berkeley and Intesa Sanpaolo; later NeurIPS 2025 Datasets & Benchmarks (not checked).) *[M; partial]*
- **Chen et al. 2021.** Evaluating large language models trained on code (the Codex / HumanEval paper) (Chen, Tworek, Jun, … Zaremba, 2021). https://arxiv.org/pdf/2107.03374v2 (arXiv:2107.03374v2 (14 Jul 2021), OpenAI.) *[X; partial]*
- **Chen et al. 2023.** Do models explain themselves? Counterfactual simulatability of natural language explanations (Chen, Zhong, Ri, Zhao, He, Steinhardt, Yu & McKeown, 2023). https://arxiv.org/pdf/2307.08678 (arXiv 2307.08678v1 (2023); later published at ICML 2024 (venue per the authors' later version; not verified here).) *[X; partial]*
- **Chen et al. 2025.** Reasoning models don't always say what they think (Chen, Benton, Radhakrishnan, Uesato, Denison, Schulman, Somani, Hase, Wagner, Roger, Mikulik, Bowman, Leike, Kaplan & Perez, 2025). https://arxiv.org/pdf/2505.05410 (arXiv 2505.05410v1 (Anthropic Alignment Science), 2025.) *[X; partial]*
- **Chiang et al. 2024.** Chatbot Arena: an open platform for evaluating LLMs by human preference (Chiang, Zheng, Sheng, Angelopoulos, … Jordan, Gonzalez & Stoica, 2024). https://arxiv.org/pdf/2403.04132v1 (ICML 2024 (venue not verified); arXiv:2403.04132v1 (7 Mar 2024).) *[M; partial]*
- **Chidamber & Kemerer 1994.** "A metrics suite for object oriented design" (Chidamber & Kemerer, 1994). IEEE Transactions on Software Engineering; no open copy sought after the resume cap *[—; not read]*
- **Chowdhury et al. 2022.** Revisiting the debate: are code metrics useful for measuring maintenance effort? (Chowdhury, Holmes, Zaidman & Kazman, 2022). https://repository.tudelft.nl/file/File_d9b809c8-09f9-441c-8eed-a49caab45d4e (TU Delft green OA, final published version) (Empirical Software Engineering 27(6), Article 158, 31 pp., 2022; DOI 10.1007/s10664-022-10193-8.) *[M; partial]*
- **Cobleigh et al. 2008.** Breaking up is hard to do: an evaluation of automated assume-guarantee reasoning (Cobleigh, Avrunin & Clarke, 2008). copy held from an earlier session (ACM TOSEM 17(2), Article 7, pp. 7:1–7:52, April 2008; DOI 10.1145/1348250.1348253 (revised, extended version of ISSTA 2006)) *[X; partial]*
- **CodeScene 2026.** Code Health – how easy is your code to maintain and evolve? (CodeScene documentation, accessed 2026-09-23). https://codescene.io/docs/guides/technical/code-health.html (CodeScene AB, product documentation page "Code Health – How easy is your code to maintain and evolve?" (CodeScene 1 Documentation, Focus Areas; page footer "© Copyright 2026 CodeScene AB").) *[A; full]*
- **Colas et al. 2018.** How many random seeds? Statistical power analysis in deep reinforcement learning experiments (Colas, Sigaud & Oudeyer, 2018). https://arxiv.org/pdf/1806.08295 (arXiv:1806.08295v2, 5 July 2018 (tutorial paper).) *[X; partial]*
- **Colson & Cooke 2018.** Expert elicitation: using the classical model to validate experts' judgments (Colson & Cooke, 2018). https://strathprints.strath.ac.uk/62172/8/Colson_Cooke_REEP_2018_Expert_elicitation_using_the_classical_model_to_validate_experts_judgments.pdf (Review of Environmental Economics and Policy 12(1):113–132, 2018; doi:10.1093/reep/rex022 (open access, CC BY-NC). Read as the advance-article version (pp. 1–21) on Strathprints.) *[M; partial]*
- **Cui et al. 2024.** The effects of generative AI on high-skilled work: evidence from three field experiments with software developers (Cui, Demirer, Jaffe, Musolff, Peng & Salz, 2024/2025). https://www.microsoft.com/en-us/research/publication/the-effects-of-generative-ai-on-high-skilled-work-evidence-from-three-field-experiments-with-software-developers/ (SSRN 4945566 (2024); Management Science, doi:10.1287/mnsc.2025.00535 (per search result; not read)) *[X; abstract]*
- **D'Ambros et al. 2009.** A study of change coupling and defects (D'Ambros, Lanza & Robbes, 2009). WCRE 2009; the author-page copy returned 404 *[—; not read]*
- **Danziger et al. 2011.** Extraneous factors in judicial decisions (Danziger, Levav & Avnaim-Pesso, 2011). https://pmc.ncbi.nlm.nih.gov/articles/PMC3084045/ (PNAS 108(17):6889–6892, 2011; doi:10.1073/pnas.1018033108.) *[M; full]*
- **Daskalantonakis 1992.** A report on the Motorola metrics programme (Daskalantonakis, 1992). IEEE Transactions on Software Engineering; closed access *[—; inaccessible]*
- **De Silva et al. 2026.** Verifier warnings do not improve comprehensibility prediction (De Silva, Kellogg & Chaparro, 2026). https://arxiv.org/pdf/2604.22653 (EASE 2026 (per the arXiv header); arXiv:2604.22653v1, 24 Apr 2026) *[X; partial]*
- **Delcourt et al. 2026.** Breaking models to test the judge: a mutation testing approach for semantic evaluators of domain class diagrams (Delcourt, Ben Chaaben, Rouatbi, Marchezan & Sahraoui, 2026). https://arxiv.org/pdf/2608.14315 (MODELS 2026, Málaga (as printed, CC-BY); arXiv 2608.14315v1, 14 Aug 2026 (Université de Montréal)) *[X; partial]*
- **DeMarco 2009.** "Software engineering: an idea whose time has come and gone?" (DeMarco, 2009). IEEE Software; not searched after the resume cap *[—; not read]*
- **Deng et al. 2024.** Investigating data contamination in modern benchmarks for large language models (Deng, Zhao, Tang, Gerstein & Cohan, 2024). https://arxiv.org/pdf/2311.09783v2 (NAACL 2024 (venue not verified); arXiv:2311.09783v2 (3 Apr 2024).) *[X; partial]*
- **Deng et al. 2025.** SWE-Bench Pro: can AI agents solve long-horizon software engineering tasks? (Deng, Da, Pan, … Liu & Kenstler, 2025). https://arxiv.org/pdf/2509.16941v2 (arXiv:2509.16941v2 (14 Nov 2025), Scale AI; data on HuggingFace (ScaleAI/SWE-bench_Pro).) *[X; partial]*
- **Denny et al. 2024.** Explaining code with a purpose: an integrated approach for developing code comprehension and prompting skills (Denny, Smith, Fowler, Prather, Becker & Leinonen, 2024). https://arxiv.org/pdf/2403.06050 (ITiCSE 2024 (Milan); arXiv 2403.06050v1.) *[M; full]*
- **Destefanis et al. 2026.** An audit of machine learning experiments on software defect prediction (Destefanis, Yousefi, Shepperd, Tucker, Swift, Counsell & Arzoky, 2026). https://arxiv.org/pdf/2601.18477 (arXiv:2601.18477v1 [cs.SE], 26 January 2026 (preprint).) *[M; partial]*
- **DeYoung et al. 2020.** ERASER: a benchmark to evaluate rationalized NLP models (DeYoung, Jain, Rajani, Lehman, Xiong, Socher & Wallace, 2020). https://aclanthology.org/2020.acl-main.408.pdf (Proceedings of ACL 2020, pp. 4443–4458. Printed page = PDF page + 4442.) *[X; partial]*
- **Dhar et al. 2024.** Can LLMs generate architectural design decisions? An exploratory empirical study (Dhar, Vaidhyanathan & Varma, 2024). https://arxiv.org/pdf/2403.01709 (copy held from an earlier session) (ICSA 2024; arXiv 2403.01709 (IIIT Hyderabad)) *[M; partial]*
- **Díaz et al. 2023.** Applying inter-rater reliability and agreement in collaborative grounded theory studies in software engineering (Díaz, Pérez, Gallardo & González-Prieto, 2023). https://arxiv.org/pdf/2107.11449 (Journal of Systems and Software 195:111520, 2023; doi:10.1016/j.jss.2022.111520 (verified via Crossref). Read as arXiv:2107.11449 v1 (23 Jul 2021), titled "Applying inter-rater reliability and agreement in grounded theory studies in software engineering".) *[A; partial]*
- **Dijkstra 1988.** On the cruelty of really teaching computing science, EWD 1036 (Dijkstra, 1988). https://www.cs.utexas.edu/~EWD/transcriptions/EWD10xx/EWD1036.html (EWD 1036, dated Austin, 2 December 1988 (manuscript; transcription by Javier Smaldone in the E. W. Dijkstra Archive, revised 12 May 2009).) *[A; partial]*
- **Ding et al. 2023.** CrossCodeEval: a diverse and multilingual benchmark for cross-file code completion (Ding, Wang, Ahmad, Ding, Tan, Jain, Ramanathan, Nallapati, Bhatia, Roth & Xiang, 2023). https://arxiv.org/pdf/2310.11248 (NeurIPS 2023 Datasets and Benchmarks (venue not verified; not printed in the arXiv copy); arXiv 2310.11248v2, 17 Nov 2023 (Columbia University; AWS AI Labs)) *[M; partial]*
- **Doshi-Velez & Kim 2017.** Towards a rigorous science of interpretable machine learning (Doshi-Velez & Kim, 2017). https://arxiv.org/pdf/1702.08608 (arXiv 1702.08608v2 (2017), 13 pp.) *[A; full]*
- **Dunsmore & Roper 2000.** A comparative evaluation of program comprehension measures (Dunsmore & Roper, 2000). https://web.archive.org/web/20040108080342id_/http://www.cis.strath.ac.uk:80/research/efocs/papers/compmeasures.pdf (Technical report EFoCS-35-2000, Department of Computer Science, University of Strathclyde, 7 pp. (supersedes an earlier abstract-only copy). A journal version is cited by Stapleton et al. 2020 as J. Systems and Software 52(3):121–129 (2000); that version was not read.) *[X; full; archived copy]*
- **Dybå 2006.** A 2006 methodology study by Dybå and colleagues, listed as a process-comparison search target; not searched after the resume cap *[—; not read]*
- **El Emam 2001.** Object-oriented metrics: a review of theory and practice (El Emam, 2001), including its account of "Thresholds for object-oriented measures" (Benlarbi, El Emam, Goel & Rai, ISSRE 2000). https://nrc-publications.canada.ca/eng/view/ft/?id=11e17402-88d8-4f63-909e-53e63c261474 (NRC Canada technical report ERB-1085, March 2001 (NRC 44190); book-chapter style review. Benlarbi et al., ISSRE 2000 (11th International Symposium on Software Reliability Engineering), pp. 24–38, DOI 10.1109/ISSRE.2000.885858 — INACCESSIBLE (IEEE only; NRC archive lists no full text); known here via this review.) *[M; partial]*
- **El Emam et al. 1999.** A validation of object-oriented metrics (El Emam, Benlarbi, Goel & Rai, 1999), with its account of "The confounding effect of class size on the validity of object-oriented metrics" (El Emam, Benlarbi & Goel, TSE 2001). https://nrc-publications.canada.ca/eng/view/accepted/?id=94d7b739-8ff0-4eb0-872f-22e02cf34767 (NRC Canada, Institute for Information Technology, technical report NRC/ERB-1063, October 1999, 20 pp. (NRC 43607). The companion size-confound study it cites as [25] was published as El Emam, Benlarbi, Goel & Rai, IEEE TSE 27(7):630–650, 2001, DOI 10.1109/32.935855 (TSE text INACCESSIBLE: IEEE Xplore only; NRC archive lists it with no full text).) *[M; partial]*
- **El Emam et al. 2000.** The optimal class size for object-oriented software: a replicated study (El Emam, Benlarbi, Goel, Melo, Lounis & Rai, 2000; TSE 2002). https://nrc-publications.canada.ca/eng/view/ft/?id=e709a57a-b4b9-4e73-83e2-4adb489a9836 (NRC Canada technical report ERB-1074, March 2000 (DOI 10.4224/5765587) — the version read. Published as "The optimal class size for object-oriented software", IEEE TSE 28(5):494–509, 2002, DOI 10.1109/TSE.2002.1000452.) *[M; partial]*
- **El Emam et al. 2001.** "The confounding effect of class size on the validity of object-oriented metrics" (El Emam, Benlarbi & Goel, 2001). IEEE Transactions on Software Engineering; IEEE only; read through El Emam et al. 1999 and Tahir et al. 2018 *[—; secondary]*
- **Endres et al. 2024.** Can large language models transform natural language intent into formal method postconditions? (Endres, Fakhoury, Chakraborty & Lahiri, 2024). https://arxiv.org/pdf/2310.01831 (Proceedings of the ACM on Software Engineering 1(FSE), pp. 1889–1912, 2024; DOI 10.1145/3660791; arXiv:2310.01831v2) *[X; partial]*
- **Engström et al. 2020.** How software engineering research aligns with design science: a review (Engström, Storey, Runeson, Höst & Baldassarre, 2020). https://arxiv.org/pdf/1904.12742 (Empirical Software Engineering 25:2630–2660, 2020; arXiv:1904.12742v2.) *[M; partial]*
- **Ernst & Baldassarre 2023.** Registered reports in software engineering (Ernst & Baldassarre, 2023). https://arxiv.org/pdf/2302.03649 (Empirical Software Engineering 28, article 55, 2023; arXiv:2302.03649v1.) *[R; partial]*
- **Estler et al. 2014.** Contracts in practice (Estler, Furia, Nordio, Piccioni & Meyer, 2014). https://arxiv.org/pdf/1211.4775 (FM 2014, LNCS 8442, pp. 230–246; DOI 10.1007/978-3-319-06410-9_17; extended version arXiv:1211.4775v6) *[M; partial]*
- **Evanco 2003.** A comment on El Emam et al. 2001 (Evanco, 2003). IEEE Transactions on Software Engineering; IEEE only; read through Tahir et al. 2018 *[—; secondary]*
- **Feigenspan 2012.** A program-comprehension methodology paper (Feigenspan et al., 2012), named as a explanation search target; not reachable *[—; inaccessible]*
- **Feinstein & Cicchetti 1990.** High agreement but low kappa: I. The problems of two paradoxes; II. Resolving the paradoxes (Feinstein & Cicchetti, 1990; Cicchetti & Feinstein, 1990). https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pubmed&id=2348207&rettype=abstract&retmode=text ; …&id=2189948… (Journal of Clinical Epidemiology 43(6):543–549 (I), doi:10.1016/0895-4356(90)90158-L; 43(6):551–558 (II), doi:10.1016/0895-4356(90)90159-M.) *[T; abstract]*
- **Feitelson 2023.** From code complexity metrics to program comprehension (Feitelson, 2023). https://www.cs.huji.ac.il/~feit/papers/Comp23CACM.pdf (author copy) (Communications of the ACM 66(5):48–57, May 2023; DOI 10.1145/3546576.) *[X; full]*
- **Feldman et al. 2023.** On the relationship between code verifiability and understandability (Feldman, Kellogg & Chaparro, 2023). https://arxiv.org/pdf/2310.20160 (ESEC/FSE 2023, pp. 211–223; DOI 10.1145/3611643.3616242; arXiv:2310.20160) *[M; partial]*
- **Fenton 1994.** "Software measurement: a necessary scientific basis" (Fenton, 1994). IEEE Transactions on Software Engineering; no open copy sought after the resume cap *[—; not read]*
- **Ferrari Dacrema et al. 2019.** Are we really making much progress? A worrying analysis of recent neural recommendation approaches (Ferrari Dacrema, Cremonesi & Jannach, 2019). https://arxiv.org/pdf/1907.06902 (Proceedings of the 13th ACM Conference on Recommender Systems (RecSys '19), 101–109; DOI 10.1145/3298689.3347058; arXiv:1907.06902v3.) *[M; partial]*
- **Ferrari et al. 2024.** Model generation with LLMs: from requirements to UML sequence diagrams (Ferrari, Abualhaija & Arora, 2024). https://arxiv.org/pdf/2404.06371 (venue not printed in the arXiv copy read; arXiv 2404.06371v2, 1 Jul 2024 (CNR; University of Luxembourg; Monash University)) *[M; partial]*
- **Finney 1996.** A user study of formal specification notation (Finney, 1996), listed as a burden search target; not searched after the resume cap *[—; not read]*
- **Forsgren et al. 2021.** The SPACE of developer productivity (Forsgren, Storey, Maddila, Zimmermann, Houck & Butler, 2021). https://queue.acm.org/detail.cfm?id=3454124 (bot wall to the fetch script; the ACM DL PDF routes also returned bot walls; no author copy found on Microsoft Research or DX pages) (*ACM Queue* 19(1):20–48, 2021, doi:10.1145/3454122.3454124; also *Communications of the ACM* 64(6):46–53, 2021, doi:10.1145/3453928.) *[A; abstract]*
- **Fortunato & Barthélemy 2007.** Resolution limit in community detection (Fortunato & Barthélemy, 2007). https://arxiv.org/pdf/physics/0607100 (Proceedings of the National Academy of Sciences 104(1):36–41, 2007; DOI 10.1073/pnas.0605965104 (arXiv physics/0607100v2 read)) *[T; partial]*
- **Fox et al. 2011.** Do procedures for verbal reporting of thinking have to be reactive? A meta-analysis and recommendations for best reporting methods (Fox, Ericsson & Best, 2011). https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pubmed&id=21090887&rettype=abstract&retmode=text (Psychological Bulletin 137(2):316–344 (2011); DOI 10.1037/a0021663; PMID 21090887.) *[M; abstract]*
- **Frattini et al. 2024.** Crossover designs in software engineering experiments: review of the state of analysis (Frattini, Fucci & Vegas, 2024), carrying Vegas, Apa & Juristo 2016 and Kitchenham, Fry & Linkman 2003 as secondary. https://arxiv.org/pdf/2408.07594 (ESEM 2024, Barcelona; doi:10.1145/3674805.3690754; arXiv:2408.07594 v2 (7 Jan 2025). Secondary: Vegas, Apa & Juristo, "Crossover designs in software engineering experiments: benefits and perils", IEEE TSE 42(2):120–135, 2016, doi:10.1109/TSE.2015.2467378; Kitchenham, Fry & Linkman, "The case against cross-over designs in software engineering", STEP 2003.) *[M; full]*
- **Fregnan et al. 2022.** First come first served: the impact of file position on code review (Fregnan, Braz, D'Ambros, Çalıklı & Bacchelli, 2022). https://arxiv.org/pdf/2208.04259 (ESEC/FSE 2022, Singapore, pp. 483–494; doi:10.1145/3540250.3549177; arXiv:2208.04259 v1.) *[X; partial]*
- **Frey & Dym 2006.** Validation of design methods: lessons from medicine (Frey & Dym, 2006). http://web.mit.edu/sloan2/dese/readings/week02/d%20frey%20validation%20using%20medice.pdf (MIT course-reading copy; first author is MIT faculty) (Research in Engineering Design 17(1):45–57, 2006; DOI 10.1007/s00163-006-0016-4.) *[A; partial]*
- **Fritz et al. 2014.** Using psycho-physiological measures to assess task difficulty in software development (Fritz, Begel, Müller, Yigit-Elliott & Züger, 2014). https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/biometricSensors_Submitted-07-03-14.pdf (author submission version) (ICSE 2014, pp. 402–413; DOI 10.1145/2568225.2568266) *[X; partial]*
- **Fucci et al. 2017.** A dissection of the test-driven development process: does it really matter to test-first or to test-last? (Fucci, Erdogmus, Turhan, Oivo & Juristo, 2017). https://arxiv.org/pdf/1611.05994 (IEEE Transactions on Software Engineering 43(7):597–614, 2017; DOI 10.1109/TSE.2016.2616877; arXiv:1611.05994v1.) *[M; partial]*
- **Gall et al. 1998.** A study of logical coupling from release history (Gall, Hajek & Jazayeri, 1998). ICSM 1998; not searched after the resume cap *[—; not read]*
- **Gao et al. 2022.** Scaling laws for reward model overoptimization (Gao, Schulman & Hilton, 2022). https://arxiv.org/pdf/2210.10760 (arXiv:2210.10760v1 [cs.LG], 19 Oct 2022 (published at ICML 2023 per common citation — not verified here).) *[X; partial]*
- **Garcia et al. 2013a.** A comparative analysis of software architecture recovery techniques (Garcia, Ivkovic & Medvidovic, 2013). copy held from an earlier session (Proc. 28th IEEE/ACM ASE, pp. 486–496, 2013; DOI 10.1109/ASE.2013.6693106) *[M; partial]*
- **Garcia et al. 2013b.** Obtaining ground-truth software architectures (Garcia, Krka, Mattmann & Medvidovic, 2013). copy held from an earlier session (Proc. 35th ICSE (SEIP track), pp. 901–910, 2013; DOI 10.1109/ICSE.2013.6606639) *[R; partial]*
- **Gautam et al. 2025.** RefactorBench: evaluating stateful reasoning in language agents through code (Gautam, Garg, Jang, Sundaresan & Zilouchian Moghaddam, 2025). https://arxiv.org/pdf/2503.07832 (copy held from an earlier session) (ICLR 2025; arXiv 2503.07832v1, 10 Mar 2025 (UC Berkeley intern at Microsoft; Microsoft)) *[X; partial]*
- **Gelman & Loken 2013.** The garden of forking paths: why multiple comparisons can be a problem, even when there is no "fishing expedition" or "p-hacking" and the research hypothesis was posited ahead of time (Gelman & Loken, 2013). http://www.stat.columbia.edu/~gelman/research/unpublished/p_hacking.pdf (author's site) (unpublished manuscript, Department of Statistics, Columbia University, 14 November 2013 (a shorter version appeared in American Scientist 102(6), 2014).) *[A; partial]*
- **Gil & Lalouche 2016.** When do software complexity metrics mean nothing? When examined out of context (Gil & Lalouche, 2016). http://www.jot.fm/issues/issue_2016_01/article2.pdf (Journal of Object Technology 15(1):2:1–25, 2016; DOI 10.5381/jot.2016.15.1.a2 (CC BY 4.0). Companion to Gil & Lalouche, "On the correlation between size and metric validity", EMSE 22(5):2585–2611, 2017 (DOI 10.1007/s10664-017-9513-5) — INACCESSIBLE (Springer "Client Challenge" bot wall; not circumvented); its thesis is known only via Tahir et al. 2018.) *[M; partial]*
- **Gil & Lalouche 2017.** "On the correlation between size and metric validity" (Gil & Lalouche, 2017). Empirical Software Engineering; Springer bot wall; read through Tahir et al. 2018 and Chowdhury et al. 2022 *[—; secondary]*
- **Gloaguen et al. 2026.** Evaluating AGENTS.md: are repository-level context files helpful for coding agents? (Gloaguen, Mündler, Müller, Raychev & Vechev, 2026). https://arxiv.org/pdf/2602.11988 (arXiv 2602.11988v1, 12 Feb 2026 (preprint; ETH Zurich and LogicStar.ai)) *[X; partial]*
- **Glöckner 2016.** The irrational hungry judge effect revisited: simulations reveal that the magnitude of the effect is overestimated (Glöckner, 2016). https://journal.sjdm.org/16/16823/jdm16823.pdf (Judgment and Decision Making 11(6):601–610, 2016 (CC BY 3.0).) *[T; partial]*
- **Glorie et al. 2008.** Splitting a large software archive for easing future software evolution: an industrial experience report using formal concept analysis (Glorie, Zaidman, Hofland & van Deursen, 2008). https://repository.tudelft.nl/file/File_ded98671-3f04-4b39-9c1c-d5890c91e8af (Proc. 12th CSMR, pp. 153–162, 2008; DOI 10.1109/CSMR.2008.4493310. Text read: TU Delft technical report TUD-SERG-2008-004 (PDF pages). Extended journal version: J. Softw. Maint. Evol. 21(2):113–141, 2009, DOI 10.1002/smr.401 (not read).) *[R; partial]*
- **Goddard et al. 2012.** Automation bias: a systematic review of frequency, effect mediators, and mitigators (Goddard, Roudsari & Wyatt, 2012). https://pmc.ncbi.nlm.nih.gov/articles/PMC3240751/ (Journal of the American Medical Informatics Association 19(1):121–127, 2012; doi:10.1136/amiajnl-2011-000089.) *[M; full]*
- **Goethert & Hayes 2001.** The "four in five metrics programmes fail" claim, traced: Goethert & Hayes (SEI, 2001) → Pitts (CrossTalk, 1997) → unpublished Rubin Systems data. (1) https://www.sei.cmu.edu/documents/1983/2001_004_001_13844.pdf ; (2) https://web.archive.org/web/2004id_/http://www.stsc.hill.af.mil/crosstalk/1997/12/metrics.asp (Internet Archive copy of the defunct CrossTalk site; the DTIC copy of (1) was under maintenance) ((1) W. B. Goethert & W. Hayes, *Experiences in Implementing Measurement Programs*, Technical Note CMU/SEI-2001-TN-026, Software Engineering Institute, November 2001. (2) D. R. Pitts, "Metrics: Problem Solved?", *CrossTalk* 10(12):28–30, December 1997 (as cited by (1)).) *[A; full; archived copy]*
- **Good et al. 2010.** The performance of modularity maximization in practical contexts (Good, de Montjoye & Clauset, 2010). https://arxiv.org/pdf/0910.0165 (Physical Review E 81(4):046106, 2010; DOI 10.1103/PhysRevE.81.046106 (arXiv 0910.0165v2 read)) *[T; partial]*
- **Goodenough et al. 2015.** Eliminative argumentation: a basis for arguing confidence in system properties (Goodenough, Weinstock & Klein, 2015). https://resources.sei.cmu.edu/asset_files/TechnicalReport/2015_005_001_434813.pdf (CMU/SEI-2015-TR-005, Software Engineering Institute, Carnegie Mellon University, 2015, 71 pp. Printed page = PDF page − 12.) *[T; partial]*
- **Goodhart 1975.** Goodhart's original statement (Goodhart, 1975); read through Manheim & Garrabrant 2018 *[—; secondary]*
- **Graydon & Holloway 2016.** An investigation of proposed techniques for quantifying confidence in assurance arguments (Graydon & Holloway, 2016). https://ntrs.nasa.gov/api/citations/20160006526/downloads/20160006526.pdf (NASA/TM–2016–219195, Langley Research Center, May 2016, 96 pp.; journal version in Safety Science 92 (2017) 53–65, DOI 10.1016/j.ssci.2016.09.014 (Crossref-verified). Printed page = PDF page − 4.) *[T; partial]*
- **Halkjelsvik & Jørgensen 2012.** From origami to software development: a review of studies on judgment-based predictions of performance time (Halkjelsvik & Jørgensen, 2012). https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pubmed&id=22061688&rettype=abstract&retmode=text (Psychological Bulletin 138(2):238–271, 2012; doi:10.1037/a0025996.) *[M; abstract]*
- **Hall & Fenton 1997.** A study of implementing metrics programmes (Hall & Fenton, 1997); closed access *[—; inaccessible]*
- **Hallgren 2012.** Computing inter-rater reliability for observational data: an overview and tutorial (Hallgren, 2012). https://www.tqmp.org/RegularArticles/vol08-1/p023/p023.pdf (Tutorials in Quantitative Methods for Psychology 8(1):23–34, 2012; doi:10.20982/tqmp.08.1.p023.) *[A; partial]*
- **Han et al. 2026.** Skill-Use: can LLMs actually use skills in agentic harnesses? (Han, Xu, Liao, Wang, Jiang, Di, Lu, Hu & Xiao, 2026). copy held from an earlier session (arXiv 2608.04828v1, 5 Aug 2026 (ECNU, HKUST, Fudan, Tencent Hunyuan)) *[X; partial]*
- **Hariharan et al. 2025.** Breakpoint: scalable evaluation of system-level reasoning in LLM code agents (Hariharan, Girit, Wang & Andreas, 2025). https://arxiv.org/pdf/2506.00172 (arXiv 2506.00172v1, 30 May 2025 ("Preprint. Under review.")) *[X; full]*
- **Hase & Bansal 2020.** Evaluating explainable AI: which algorithmic explanations help users predict model behavior? (Hase & Bansal, 2020). https://aclanthology.org/2020.acl-main.491.pdf (Proceedings of ACL 2020, pp. 5540–5552. Printed page = PDF page + 5539.) *[X; partial]*
- **Hassan & Holt 2006.** "Replaying development history to assess the effectiveness of change propagation tools" (Hassan & Holt, 2006). Empirical Software Engineering 11(3):335–367, DOI 10.1007/s10664-006-9006-4; no open copy *[—; inaccessible]*
- **Hawblitzel et al. 2015.** IronFleet: proving practical distributed systems correct (Hawblitzel, Howell, Kapritsos, Lorch, Parno, Roberts, Setty & Zill, 2015). https://www.andrew.cmu.edu/user/bparno/papers/ironfleet.pdf (SOSP 2015, pp. 1–17; DOI 10.1145/2815400.2815428) *[R; partial]*
- **Hein & Lamé 2020.** Evaluating engineering design methods: taking inspiration from software engineering and the health sciences (Hein & Lamé, 2020). https://www.cambridge.org/core/services/aop-cambridge-core/content/view/48034F035D9E112F46FC5D38C8A0FADA/S2633776220003179a.pdf/... (open access; the HAL copy hal-02866692 is behind an "Anubis" anti-bot page and was not used) (Proceedings of the Design Society: DESIGN Conference 1:1901–1910, 2020; DOI 10.1017/dsd.2020.317.) *[A; partial]*
- **Heitlager et al. 2007.** A practical model for measuring maintainability (Heitlager, Kuipers & Visser, 2007). https://webarchive.di.uminho.pt/wiki.di.uminho.pt/twiki/pub/Personal/Joost/PublicationList/HeitlagerKuipersVisser-Quatic2007.pdf (Visser's publication list, Universidade do Minho web archive) (QUATIC 2007 (6th International Conference on the Quality of Information and Communications Technology), pp. 30–39; DOI 10.1109/QUATIC.2007.8.) *[R; partial]*
- **Henderson et al. 2018.** Deep reinforcement learning that matters (Henderson, Islam, Bachman, Pineau, Precup & Meger, 2018). https://arxiv.org/pdf/1709.06560 (Proceedings of AAAI 2018; arXiv:1709.06560.) *[X; partial]*
- **Herbsleb & Grinter 1998.** Conceptual simplicity meets organizational complexity: case study of a corporate metrics program (Herbsleb & Grinter, 1998). https://herbsleb.org/web-pubs/pdfs/herbsleb-conceptual-1998.pdf (first author's site; an OCR'd scan — quotations avoid or mark OCR errors) (ICSE 1998 (20th International Conference on Software Engineering), pp. 271–280, doi:10.1109/ICSE.1998.671136 (Crossref).) *[M; full]*
- **Hertzfeld 1982.** -2000 lines of code (Hertzfeld, folklore.org; events of February 1982). https://www.folklore.org/Negative_2000_Lines_Of_Code.html (Andy Hertzfeld, "-2000 Lines Of Code", *The Original Macintosh* story 38 of 125, folklore.org (dated February 1982 in the story header; written later — the site's comments begin in 2004).) *[R; full]*
- **Herzig & Zeller 2013.** The impact of tangled code changes (Herzig & Zeller, 2013). https://www.st.cs.uni-saarland.de/publications/files/herzig-msr-2013.pdf (MSR 2013, pp. 121–130; DOI 10.1109/MSR.2013.6624018.) *[M; partial]*
- **Hevner 2004.** Design science in information systems research (Hevner, March, Park & Ram, 2004). MIS Quarterly; not searched after the resume cap *[—; not read]*
- **Hirschi 2000.** Design, cognition, and complexity: an investigation using a computer based design task surrogate (Hirschi, 2000) [measurement method only]. copy held from an earlier session (MIT SM thesis, Department of Mechanical Engineering, June 2000 (basis of Hirschi & Frey 2002)) *[X; partial]*
- **Hoffman et al. 2018.** Metrics for explainable AI: challenges and prospects (Hoffman, Mueller, Klein & Litman, 2018). https://arxiv.org/pdf/1812.04608 (arXiv 1812.04608 (2018), 50 pp. (DARPA XAI programme report). The printed "p. N" markers match PDF pages.) *[M; partial]*
- **Hong et al. 2025.** Context rot: how increasing input tokens impacts LLM performance (Hong, Troynikov & Huber, Chroma, 2025). https://research.trychroma.com/context-rot (Chroma technical report, 14 Jul 2025 (vendor of a retrieval database)) *[X; full]*
- **Hu et al. 2024.** How effectively do code language models understand poor-readability code? (Hu, Chai, Zhou, Meng, Zhou & Gu, 2024). https://guxd.github.io/papers/hu2024ase-poorcodesumeval.pdf (author's homepage) (ASE 2024, Sacramento; doi:10.1145/3691620.3695072 (a listing gives this as "Wang et al."; the paper's authors are Hu et al.)) *[X; partial]*
- **Hu et al. 2026.** Evaluating LLM-based 0-to-1 software generation in end-to-end CLI tool scenarios (CLI-Tool-Bench) (Hu, Wang, Peng, Gao & Lo, 2026). https://arxiv.org/pdf/2604.06742 (arXiv 2604.06742v2, 17 Jul 2026 (Harbin Institute of Technology Shenzhen; independent researcher; Singapore Management University)) *[M; partial]*
- **Inozemtseva & Holmes 2014.** Coverage is not strongly correlated with test suite effectiveness (Inozemtseva & Holmes, 2014). https://www.cs.ubc.ca/~rtholmes/papers/icse_2014_inozemtseva.pdf (copy held from an earlier session) (ICSE 2014 (36th International Conference on Software Engineering), pp. 435–445; DOI 10.1145/2568225.2568271.) *[X; partial]*
- **Ivanković et al. 2019.** Code coverage at Google (Ivanković, Petrović, Just & Fraser, 2019). https://storage.googleapis.com/gweb-research2023-media/pubtools/5172.pdf (ESEC/FSE 2019 (27th ACM Joint European Software Engineering Conference and Symposium on the Foundations of Software Engineering), Tallinn, pp. 955–963, doi:10.1145/3338906.3340459.) *[M; partial]*
- **Iversen & Mathiassen 2003.** Cultivation and engineering of a software metrics program (Iversen & Mathiassen, 2003). https://doi.org/10.1046/j.1365-2575.2003.00136.x (publisher; paywalled — no open copy located) (*Information Systems Journal* 13(1):3–19, 2003 (Crossref issue date 2002), doi:10.1046/j.1365-2575.2003.00136.x.) *[M; abstract]*
- **Jacobs & Wallach 2021.** Measurement and fairness (Jacobs & Wallach, 2021). https://arxiv.org/pdf/1912.05511v3 (Proceedings of FAccT '21, ACM, 11 pp.; DOI 10.1145/3442188.3445901; arXiv:1912.05511v3.) *[A; partial]*
- **Jacovi & Goldberg 2020.** Towards faithfully interpretable NLP systems: how should we define and evaluate faithfulness? (Jacovi & Goldberg, 2020). https://aclanthology.org/2020.acl-main.386.pdf (Proceedings of ACL 2020, pp. 4198–4205. Printed page = PDF page + 4197.) *[A; full]*
- **Jain et al. 2024.** LiveCodeBench: holistic and contamination free evaluation of large language models for code (Jain, Han, Gu, Li, Yan, Zhang, Wang, Solar-Lezama, Sen & Stoica, 2024). https://arxiv.org/pdf/2403.07974v2 (arXiv:2403.07974v2 (6 Jun 2024); later ICLR 2025 (not checked); site livecodebench.github.io.) *[M; partial]*
- **Jaspan & Sadowski 2019.** No single metric captures productivity (Jaspan & Sadowski, 2019). https://faculty.washington.edu/ajko/papers/Sadowski2019RethinkingProductivityInSoftwareEngineering.pdf (whole book, hosted by chapter author A. J. Ko; the Springer and OAPEN copies returned bot-challenge pages) (Chapter 2 in C. Sadowski & T. Zimmermann (eds.), *Rethinking Productivity in Software Engineering*, Apress (open access, CC BY-NC-ND 4.0), 2019, pp. 13–20, doi:10.1007/978-1-4842-4221-6_2.) *[R; full]*
- **Jaspan 2020.** Measuring engineering productivity (Jaspan, in *Software Engineering at Google*, 2020) — the GSM framework and the readability-process evaluation. https://abseil.io/re, *Software Engineering at Google: Lessons Learned from Programming Over Time*, O'Reilly, 2020. Text read: the free online edition hosted at abseil.io.) *[R; full]*
- **Jay et al. 2009.** Cyclomatic complexity and lines of code: empirical evidence of a stable linear relationship (Jay, Hale, Smith, Hale, Kraft & Ward, 2009). http://www.scirp.org/journal/PaperDownload.aspx?DOI=10.4236/jsea.2009.23020 (Journal of Software Engineering and Applications 2(3):137–143, 2009; DOI 10.4236/jsea.2009.23020.) *[M; full]*
- **Jbara et al. 2012.** High-MCC functions in the Linux kernel (Jbara, Matan & Feitelson, 2012; extended EMSE 2014). https://www.cs.huji.ac.il/~feit/papers/HighMCC12ICPC.pdf (author copy) (ICPC 2012 (20th IEEE International Conference on Program Comprehension), DOI 10.1109/ICPC.2012.6240512 — the version read. Extended: Empirical Software Engineering 19(5):1261–1298, 2014 (online 2013), DOI 10.1007/s10664-013-9275-7 (author PDF link failed; not read).) *[M; partial]*
- **Jimenez et al. 2024.** SWE-bench: can language models resolve real-world GitHub issues? (Jimenez, Yang, Wettig, Yao, Pei, Press & Narasimhan, 2024). https://arxiv.org/pdf/2310.06770 (ICLR 2024; arXiv 2310.06770) *[M; partial]*
- **Johnson et al. 2013.** Why don't software developers use static analysis tools to find bugs? (Johnson, Song, Murphy-Hill & Bowdidge, 2013). https://web.archive.org/web/2023id_/https://cs.gmu.edu/~johnsonb/docs/icse2013.pdf (Internet Archive copy of the first author's page; the live author URLs now redirect or return nothing) (ICSE 2013 (35th International Conference on Software Engineering), pp. 672–681, doi:10.1109/ICSE.2013.6606613.) *[M; partial; archived copy]*
- **Kahneman & Klein 2009.** Conditions for intuitive expertise: a failure to disagree (Kahneman & Klein, 2009). https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pubmed&id=19739881&rettype=abstract&retmode=text (PubMed abstract via NCBI E-utilities; the PubMed web page served a JavaScript challenge and was not used) (American Psychologist 64(6):515–526, 2009; doi:10.1037/a0016755.) *[A; abstract]*
- **Kalia et al. 2021.** Mono2Micro: a practical and effective tool for decomposing monolithic Java applications to microservices (Kalia, Xiao, Krishna, Sinha, Vukovic & Banerjee, 2021). https://arxiv.org/pdf/2107.09698v2 (Proc. ESEC/FSE 2021 (industry track), pp. 1214–1224; DOI 10.1145/3468264.3473915 (arXiv 2107.09698v2 read; PDF pages)) *[M; partial]*
- **Kaner & Bond 2004.** Software engineering metrics: what do they measure and how do we know? (Kaner & Bond, 2004). http://www.kaner.com/pdfs/metrics2004.pdf (10th International Software Metrics Symposium (METRICS 2004), Chicago; author-hosted PDF (11 pp.).) *[A; full]*
- **Kang et al. 2024.** Revisiting the impact of pursuing modularity for code generation (Kang, Seo & Kim, 2024). https://arxiv.org/pdf/2407.11406 (Findings of EMNLP 2024 (venue venue not verified; the arXiv copy does not print it); arXiv 2407.11406v3, 1 Nov 2024.) *[X; full]*
- **Kapoor et al. 2024.** AI agents that matter (Kapoor, Stroebl, Siegel, Nadgir & Narayanan, 2024). https://arxiv.org/pdf/2407.01502v1 (arXiv:2407.01502v1 (1 Jul 2024); later published in TMLR (not checked here).) *[X; partial]*
- **Kapoor et al. 2025.** Holistic Agent Leaderboard: the missing infrastructure for AI agent evaluation (Kapoor, Stroebl, Kirgis, … Liang & Narayanan, 2025). https://arxiv.org/pdf/2510.11977v1 (arXiv:2510.11977v1 (13 Oct 2025), preprint; leaderboard at hal.cs.princeton.edu; traces on HuggingFace (agent-evals/hal_traces).) *[M; partial]*
- **Kara et al. 2026.** LACY: simulating expert mentoring for software onboarding with code tours (Kara, İsmail, Ateş, Tamcı, İyigün, Aslangül, Devran, Uçar & Tüzün, 2026). https://arxiv.org/pdf/2603.25391 (accepted at ACM FSE 2026; arXiv 2603.25391v1 (26 Mar 2026).) *[X; partial]*
- **Kawrykow & Robillard 2011.** Non-essential changes in version histories (Kawrykow & Robillard, 2011). https://www.cs.mcgill.ca/~martin/papers/icse2011.pdf (ICSE 2011, pp. 351–360; DOI 10.1145/1985793.1985842.) *[M; partial]*
- **Kazman et al. 1996.** Scenario-based analysis of software architecture (SAAM) (Kazman, Abowd, Bass & Clements, 1996). https://repository.gatech.edu/server/api/core/bitstreams/c43ba46f-3d0e-4382-90b1-510816f84a54/content (copy held from an earlier session) (IEEE Software 13(6):47–56, 1996. Text read is the technical-report version, Georgia Tech GIT-CC-95-41, 29 Oct 1995 (24 pp.); page numbers are TR pages.) *[A; partial]*
- **Kazman et al. 2000.** ATAM: method for architecture evaluation (Kazman, Klein & Clements, 2000) — measurement side only. https://resources.sei.cmu.edu/asset_files/TechnicalReport/2000_005_001_13706.pdf (copy held from an earlier session) (Technical Report CMU/SEI-2000-TR-004 (ESC-TR-2000-004), Software Engineering Institute, August 2000) *[A; partial]*
- **Kazman et al. 2015.** A case study in locating the architectural roots of technical debt (Kazman, Cai, Mo, Feng, Xiao, Haziyev, Fedak & Shapochka, 2015). http://www.cs.drexel.edu/~yfcai/papers/2015/icse2015-seip.pdf (ICSE 2015 (SEIP), vol. 2, pp. 179–188; DOI 10.1109/ICSE.2015.146.) *[R; partial]*
- **Khatri 2026.** Do context files help coding agents? A two-agent ablation study on real repositories (Khatri, 2026). copy held from an earlier session (arXiv 2607.27250v1, 28 Jul 2026 (as printed in the copy's margin; an earlier index gave arXiv 2511.12884, which does not match the file — flagged for the orchestrator). Independent researcher.) *[X; partial]*
- **Kirbas et al. 2017.** The relationship between evolutionary coupling and defects in large industrial software (Kirbas, Caglayan, Hall, Counsell, Bowes, Sen & Bener, 2017). https://uhra.herts.ac.uk/id/eprint/6277/1/Published_Version.pdf (University of Hertfordshire repository, published version) (Journal of Software: Evolution and Process 29(4):e1842, 2017; DOI 10.1002/smr.1842 (open access, CC BY).) *[M; partial]*
- **Kitchenham et al. 1995.** Case studies for method and tool evaluation (Kitchenham, Pickard & Pfleeger, 1995). https://www.cin.ufpe.br/~pcart/metodologia/artigos-experimentos/pfleeger.pdf (copy posted on a university course page; image-only scan of the magazine pages) (IEEE Software 12(4):52–62, July 1995; DOI 10.1109/52.391832.) *[A; full]*
- **Kitchenham et al. 1997a.** Reply to: Comments on "Towards a framework for software measurement validation" (Kitchenham, Pfleeger & Fenton, 1997). https://www.sdml.cs.kent.edu/library/Kitchenham97.pdf (Kent State SDML lab library) (IEEE Transactions on Software Engineering 23(3):189, March 1997; DOI 10.1109/TSE.1997.585507. Reply to Morasca, Briand, Basili, Weyuker & Zelkowitz, "Comments on …", TSE 23(3):187–189 (DOI 10.1109/32.585506), on Kitchenham, Pfleeger & Fenton, "Towards a framework for software measurement validation", TSE 21(12):929–944, 1995 (DOI 10.1109/32.489070 — no open copy found; not read).) *[T; full]*
- **Kitchenham et al. 1997b.** DESMET: evaluating software engineering methods and tools, SIGSOFT SEN series parts 1–12 (Kitchenham et al., 1996–1998) and the DESMET methodology (Kitchenham, Linkman & Law, 1997). Crossref metadata for DOIs 10.1145/381790.381795, 10.1145/227531.227533, 10.1145/232069.232075, 10.1145/235969.235972, 10.1145/251759.251790, 10.1145/263244.263251, 10.1145/290249.290255 (B. Kitchenham, "Evaluating software engineering methods and tool", parts 1–3, ACM SIGSOFT SEN 21(1):11–14, 21(2):11–15, 21(4):9–12 (1996); C. Sadler & B. Kitchenham, part 4 (human factors), SEN 21(5):11–13 (1996); Kitchenham & Jones, part 5 (feature analysis), SEN 22(1) (1997); Kitchenham, part 7, SEN 22(4) (1997); Kitchenham, part 12 ("evaluating DESMET"), SEN 23(5):21–24 (1998); Kitchenham, Linkman & Law, "DESMET: a methodology for evaluating software engineering methods and tools", Computing & Control Engineering Journal 8(3):120–126 (1997), DOI 10.1049/cce:19970304; Keele TR96-09 (1996).) *[A; abstract]*
- **Kitchenham et al. 2003.** An argument about crossover designs in software engineering (Kitchenham, Fry & Linkman, 2003); no open copy; its position read through Frattini et al. 2024 *[—; inaccessible]*
- **Kitchenham, Pfleeger & Fenton 1995.** "Towards a framework for software measurement validation" (Kitchenham, Pfleeger & Fenton, 1995). IEEE Transactions on Software Engineering; its position read through Kitchenham et al. 1997a *[—; secondary]*
- **Klein et al. 2014.** Comprehensive formal verification of an OS microkernel (Klein, Andronick, Elphinstone, Murray, Sewell, Kolanski & Heiser, 2014). https://trustworthy.systems/publications/nicta_full_text/7371.pdf (ACM Transactions on Computer Systems 32(1), Article 2, pp. 2:1–2:70, Feb 2014; DOI 10.1145/2560537) *[R; partial]*
- **Knodel & Naab 2014.** Software architecture evaluation in practice: retrospective on more than 50 architecture evaluations in industry (Knodel & Naab, 2014). https://www.ptidej.net/courses/log4430/winter15/articles/1%20-%20Software%20Architecture%20Evaluation%20in%20Practice%20--%20Retrospective%20on%20More%20Than%2050%20Architecture%20Evaluations%20in%20Industry.pdf (course-hosted copy) (2014 IEEE/IFIP Conference on Software Architecture (WICSA), Sydney, pp. 115–124; doi:10.1109/WICSA.2014.37 (verified via Crossref).) *[R; partial]*
- **Ko 2019.** Why we should not measure productivity (Ko, 2019). as Jaspan & Sadowski 2019 (Chapter 3 in Sadowski & Zimmermann (eds.), *Rethinking Productivity in Software Engineering*, Apress (open access), 2019, pp. 21–26, doi:10.1007/978-1-4842-4221-6_3.) *[A; full]*
- **Ko et al. 2015.** A practical guide to controlled experiments of software engineering tools with human participants (Ko, LaToza & Burnett, 2015). https://faculty.washington.edu/ajko/papers/Ko2013SEToolEvaluations.pdf (author's personal copy) (Empirical Software Engineering 20(1):110–141, 2015 (online 2013); DOI 10.1007/s10664-013-9279-3.) *[M; partial]*
- **Krakovna et al. 2020.** Specification gaming: the flip side of AI ingenuity (Krakovna, Uesato, Mikulik, Rahtz, Everitt, Kumar, Kenton, Leike & Legg, 2020), with the example-list post (Krakovna, 2018). https://deepmind.google/discover/blog/specification-gaming-the-flip-side-of-ai-ingenuity/ ; https://vkrakovna.wordpress.com/2018/04/02/specification-gaming-examples-in-ai/ (DeepMind blog, 21 April 2020 (page metadata datePublished 2020-04-21); V. Krakovna, "Specification gaming examples in AI", blog post, 2 April 2018, with a linked master list (Google Sheet).) *[A; full]*
- **Kratochwill et al. 2010.** Single-case designs technical documentation, version 1.0 (pilot) (Kratochwill, Hitchcock, Horner, Levin, Odom, Rindskopf & Shadish, 2010). https://ies.ed.gov/ncee/wwc/Docs/ReferenceRe:26–38 — not read).) *[A; partial]*
- **Krein et al. 2016.** A multi-site joint replication of a design patterns experiment using moderator variables to generalize across contexts (Krein, Prechelt, Juristo, Nanthaamornphong, Carver, Vegas, Knutson, Seppi & Eggett, 2016). copy held from an earlier session (IEEE Transactions on Software Engineering 42(4):302–321, 2016; DOI 10.1109/TSE.2015.2488625 (accepted preprint with appendices, 68 pp.).) *[X; partial]*
- **Krippendorff 2011.** Computing Krippendorff's alpha-reliability (Krippendorff, 2011). https://repository.upenn.edu/server/api/core/bitstreams/0421f871-f005-4322-b06a-a66bec328e3b/content (repository file 'mwebreliability4.pdf'; the Annenberg-hosted later version was bot-walled and not used) (Annenberg School for Communication, University of Pennsylvania, departmental paper, version dated 2011.1.25 (ScholarlyCommons asc_papers/43).) *[A; partial]*
- **Krishna et al. 2022.** The disagreement problem in explainable machine learning: a practitioner's perspective (Krishna, Han, Gu, Wu, Jabbari & Lakkaraju, 2022/2024). https://arxiv.org/pdf/2202.01602 (Transactions on Machine Learning Research (06/2024); arXiv 2202.01602v6.) *[M; partial]*
- **Kwa et al. 2025.** Measuring AI ability to complete long software tasks (Kwa, West, Becker, … Barnes & Chan, METR, 2025). https://arxiv.org/pdf/2503.14499 (arXiv 2503.14499 (read v4, 10 Jul 2026; "Preprint. Under review.")) *[M; partial]*
- **Lahiri 2024.** Evaluating LLM-driven user-intent formalization for verification-aware languages (Lahiri, 2024) [Group C, continued]. https://arxiv.org/pdf/2406.09757 (FMCAD 2024 (open access); arXiv:2406.09757v2) *[X; full]*
- **Landman et al. 2016.** Empirical analysis of the relationship between CC and SLOC in a large corpus of Java methods and C functions (Landman, Serebrenik, Bouwers & Vinju, 2016; corrigendum 2017). https://www.win.tue.nl/~aserebre/Landman2015-ccsloc-jsep2015-preprint.pdf (author preprint); corrigendum https://ir.cwi.nl/pub/27002/JOSW1115.pdf (Journal of Software: Evolution and Process 28(7):589–618, 2016 (online 9 Dec 2015); DOI 10.1002/smr.1760. Extends Landman, Serebrenik & Vinju, ICSME 2014, pp. 221–230 (DOI 10.1109/ICSME.2014.44; not read separately). Corrigendum: J Softw Evol Proc 29:e1914, 2017, DOI 10.1002/smr.1914.) *[M; partial]*
- **Lanham et al. 2023.** Measuring faithfulness in chain-of-thought reasoning (Lanham et al., 2023). https://arxiv.org/pdf/2307.13702 (arXiv 2307.13702v1 (Anthropic technical report), 14 pp.) *[X; partial]*
- **Lassing et al. 2002.** Experiences with ALMA: architecture-level modifiability analysis (Lassing, Bengtsson, van Vliet & Bosch, 2002). https://www.cs.vu.nl/~hans/publications/y2002/experiences.pdf (Journal of Systems and Software 61(1):47–57, 2002; DOI 10.1016/S0164-1212(01)00113-3 (author copy, unpaginated; cited by section)) *[R; partial]*
- **Lassing et al. 2003.** How well can we predict changes at architecture design time? (Lassing, Rijsenbrij & van Vliet, 2003). https://www.cs.vu.nl/~hans/publications/y2003/predict/predict.pdf (Journal of Systems and Software 65(2):141–153, 2003; DOI 10.1016/S0164-1212(02)00056-0 (author copy paginated 1–16)) *[M; full]*
- **Le Goues et al. 2018.** Effectiveness of anonymization in double-blind review (Le Goues, Brun, Apel, Berger, Khurshid & Smaragdakis, 2018). https://arxiv.org/pdf/1709.01609 (Communications of the ACM 61(6):30–33, 2018 (accepted version: arXiv:1709.01609 v1, 5 Sep 2017).) *[M; full]*
- **Lefever et al. 2021.** On the lack of consensus among technical debt detection tools (Lefever, Cai, Cervantes, Kazman & Fang, 2021). https://arxiv.org/pdf/2103.04506v1 (ICSE 2021 (SEIP track), pp. 121–130; DOI 10.1109/ICSE-SEIP52600.2021.00021. Text read is arXiv:2103.04506v1.) *[M; partial]*
- **Leinonen et al. 2023.** Comparing code explanations created by students and large language models (Leinonen, Denny, MacNeil, Sarsa, Bernstein, Kim, Tran & Hellas, 2023). https://arxiv.org/pdf/2304.03938 (ITiCSE 2023; arXiv 2304.03938v1.) *[X; full]*
- **Lenarduzzi et al. 2020a.** Are SonarQube rules inducing bugs? (Lenarduzzi, Lomio, Huttunen & Taibi, 2020). https://arxiv.org/pdf/1907.00376v2 (SANER 2020, pp. 501–511; DOI 10.1109/SANER48275.2020.9054821. Text read is arXiv:1907.00376v2.) *[M; partial]*
- **Lenarduzzi et al. 2020b.** Some SonarQube issues have a significant but small effect on faults and changes: a large-scale empirical study (Lenarduzzi, Saarimäki & Taibi, 2020). https://arxiv.org/pdf/1908.11590v1 (Journal of Systems and Software 170:110750, 2020; DOI 10.1016/j.jss.2020.110750. Text read is arXiv:1908.11590v1.) *[M; partial]*
- **Li et al. 2024.** Prompting large language models to tackle the full software development lifecycle: a case study (DevBench / DevEval) (Li, Wu, Tang, Shi, Yang, Li, Yao, Qian, Hui, … Peng & Chen, 2024). https://arxiv.org/pdf/2403.08604 (arXiv 2403.08604v3, 14 Dec 2024 (first released as "DevBench"; v3 renames the benchmark DevEval); Shanghai AI Laboratory with universities, Alibaba and ByteDance) *[M; partial]*
- **Li et al. 2026a.** SkillsBench: benchmarking how well agent skills work across diverse tasks (Li, Liu, Chen, You et al., 2026). copy held from an earlier session (arXiv 2602.12670v4, 14 Jun 2026 (the held text is v4: 87 tasks, 18 configurations)) *[X; partial]*
- **Li et al. 2026b.** Benchmarking requirement-to-architecture generation with hybrid evaluation (R2ABench) (Li, Zhang, Yan, Liu, Li, Liu & Lian, 2026). https://arxiv.org/pdf/2604.06683 (copy held from an earlier session) (arXiv 2604.06683v3, 9 Sep 2026 (Beihang University)) *[M; partial]*
- **Liang et al. 2025a.** Can language models replace programmers for coding? REPOCOD says "not yet" (Liang, Jiang, Hu & Tan, 2025). https://arxiv.org/pdf/2410.21647 (ACL 2025 (as printed); arXiv 2410.21647v4, 24 Jun 2025 (Purdue University)) *[M; partial]*
- **Liang et al. 2025b.** The SWE-bench illusion: when state-of-the-art LLMs remember instead of reason (Liang, Garg & Zilouchian Moghaddam, 2025). https://arxiv.org/pdf/2506.12286v4 (arXiv:2506.12286v4 (1 Dec 2025); ACM-format preprint, venue not stated in the text read.) *[X; partial]*
- **Liao et al. 2021.** Are we learning yet? A meta-review of evaluation failures across machine learning (Liao, Taori, Raji & Schmidt, 2021). https://datasets-benchmarks-proceedings.neurips.cc/paper_files/paper/2021/file/757b505cfd34c64c85ca5b5690ee5293-Paper-round2.pdf (NeurIPS 2021, Track on Datasets and Benchmarks (round 2).) *[M; partial]*
- **Liargkovas et al. 2023.** Quieting the static: a study of static analysis alert suppressions (Liargkovas, Panourgia & Spinellis, 2023). https://arxiv.org/pdf/2311.07482 (arXiv:2311.07482v1 [cs.SE], 13 Nov 2023 (later venue not verified for this survey).) *[M; partial]*
- **Lin 2019.** The neural hype and comparisons against weak baselines (Lin, 2019). https://cs.uwaterloo.ca/~jimmylin/publications/Lin_SIGIRForum2018.pdf (author's site) (ACM SIGIR Forum 52(2):40–51, December 2018 (published January 2019).) *[A; partial]*
- **Lindvall & Sandahl 1998.** How well do experienced software developers predict software change? (Lindvall & Sandahl, 1998). none read (no open copy found: Semantic Scholar lists none; not searched further because of the budget) (Journal of Systems and Software 43(1):19–27, 1998; DOI 10.1016/S0164-1212(98)10019-5) *[M; secondary]*
- **Liu et al. 2023.** Is your code generated by ChatGPT really correct? Rigorous evaluation of large language models for code generation (EvalPlus) (Liu, Xia, Wang & Zhang, 2023). https://arxiv.org/pdf/2305.01210v3 (NeurIPS 2023; arXiv:2305.01210v3 (30 Oct 2023); tools and data at github.com/evalplus/evalplus.) *[X; partial]*
- **Liu et al. 2024a.** RepoBench: benchmarking repository-level code auto-completion systems (Liu, Xu & McAuley, 2024). https://arxiv.org/pdf/2306.03091 (ICLR 2024 (venue not verified); arXiv 2306.03091v2, 4 Oct 2023 (UC San Diego)) *[M; partial]*
- **Liu et al. 2024b.** Lost in the middle: how language models use long contexts (Liu, Lin, Hewitt, Paranjape, Bevilacqua, Petroni & Liang, 2024). https://arxiv.org/pdf/2307.03172 (TACL 12 (2024) (venue not verified); arXiv 2307.03172) *[X; partial]*
- **Liu et al. 2024c.** RepoQA: evaluating long context code understanding (Liu, Tian, Daita, Wei, Ding, Wang, Yang & Zhang, 2024). https://arxiv.org/pdf/2406.06025 (arXiv 2406.06025v1, 10 Jun 2024 (UIUC)) *[X; partial]*
- **Loughridge et al. 2024.** DafnyBench: a benchmark for formal software verification (Loughridge, Sun, Ahrenbach, Cassano, Sun, Sheng, Mudide, Misu, Amin & Tegmark, 2024). https://arxiv.org/pdf/2406.08467 (arXiv:2406.08467v1, 12 Jun 2024 (cited by later work as Loughridge et al. 2025)) *[X; partial]*
- **Luitel et al. 2023.** Improving requirements completeness: automated assistance through large language models (Luitel, Hassani & Sabetzadeh, 2023/2024). https://arxiv.org/pdf/2308.03784 (arXiv 2308.03784v2 (Feb 2024); journal version in Requirements Engineering (Springer), 2024, per the authors (not verified here).) *[X; partial]*
- **Lulla et al. 2026.** On the impact of AGENTS.md files on the efficiency of AI coding agents (Lulla, Mohsenimofidi, Galster, Zhang, Baltes & Treude, 2026). copy held from an earlier session (ICSE JAWs 2026 (Journal Ahead Workshop), Rio de Janeiro, 5 pp.; arXiv 2601.20404v2, 30 Mar 2026 (as printed in the copy; an earlier index gave arXiv 2603.29919 — flagged). Online appendix doi:10.5281/zenodo.18348507.) *[X; full]*
- **Lutellier et al. 2018.** Measuring the impact of code dependencies on software architecture recovery techniques (Lutellier, Chollak, Garcia, Tan, Rayside, Medvidovic & Kroeger, 2018). https://jgarcia.ics.uci.edu//wp-content/uploads/lutellier_tse_2017.pdf (copy held from an earlier session) (IEEE Transactions on Software Engineering 44(2):159–181, 2018; DOI 10.1109/TSE.2017.2671865 (accepted manuscript read; page numbers are manuscript pages)) *[X; partial]*
- **MacCormack & Sturtevant 2016.** "Technical debt and system architecture: the impact of coupling on defect-related activity" (MacCormack & Sturtevant, 2016). Journal of Systems and Software; not located open *[—; not read]*
- **MacCormack et al. 2006.** Exploring the structure of complex software designs: an empirical study of open source and proprietary code (MacCormack, Rusnak & Baldwin, 2006). https://www.hbs.edu/ris/Publication%20Files/05-016.pdf (Management Science 52(7):1015–1030, 2006; DOI 10.1287/mnsc.1060.0552. Text read is HBS Working Paper 05-016 (2004 copyright; "Forthcoming: Management Science 2006").) *[M; partial]*
- **MacCormack et al. 2012.** Exploring the duality between product and organizational architectures: a test of the "mirroring" hypothesis (MacCormack, Rusnak & Baldwin, 2012). http://www.hbs.edu/research/pdf/08-039.pdf (Research Policy 41(8):1309–1324, 2012; DOI 10.1016/j.respol.2012.04.011. Text read is HBS Working Paper 08-039 (© 2007, 2008, 2011).) *[M; partial]*
- **Macvean et al. 2016.** API usability at scale (Macvean, Church, Daughtry & Citro, 2016). https://www.ppig.org/files/2016-PPIG-27th-Macvean.pdf (Psychology of Programming Interest Group (PPIG) 2016, 27th annual workshop, 11 pp. (PDF page count)) *[R; partial]*
- **Madaan et al. 2024.** Quantifying variance in evaluation benchmarks (Madaan, Singh, Schaeffer, Poulton, Koyejo, Stenetorp, Narang & Hupkes, 2024). https://arxiv.org/pdf/2406.10229v1 (arXiv:2406.10229v1 (14 Jun 2024), preprint under review; Meta GenAI with UCL, Stanford, Cohere.) *[X; partial]*
- **Manheim & Garrabrant 2018.** Categorizing variants of Goodhart's law (Manheim & Garrabrant, 2018/2019). https://arxiv.org/pdf/1803.04585 (arXiv:1803.04585v4 [cs.AI], dated 26 Feb 2019 (first posted 2018). Expands S. Garrabrant, "Goodhart Taxonomy" (LessWrong post, 30 Dec 2017).) *[T; full]*
- **Maranzano et al. 2005.** A report of architecture-review practice (Maranzano et al., 2005). IEEE Software; no open copy *[—; inaccessible]*
- **Marick 1997.** How to misuse code coverage (Marick, 1997/1999). http://www.exampler.com/testing-com/writings/coverage.pdf (Brian Marick, "How to Misuse Code Coverage", Version 1.1, Testing Foundations; © 1997 Brian Marick, 1999 Reliable Software Technologies (presented at the 16th International Conference on Testing Computer Software, 1999, per common citation — not verified here).) *[A; full]*
- **Marxen & Albers 2012.** Supporting validation in the development of design methods (Marxen & Albers, 2012), including DRM's evaluation stages (Blessing & Chakrabarti, 2009) via secondary quotation. https://www.designsociety.org/download-publication/32069/supporting_validation_in_the_development_of_design_methods (L. Marxen & A. Albers, Proceedings of DESIGN 2012, International Design Conference, Dubrovnik, 21–24 May 2012; quotes L. Blessing & A. Chakrabarti, *DRM, a Design Research Methodology*, Springer, 2009.) *[A; partial]*
- **Matichuk et al. 2015.** Empirical study towards a leading indicator for cost of formal software verification (Matichuk, Murray, Andronick, Jeffery, Klein & Staples, 2015). copy held from an earlier session (ICSE 2015, pp. 722–732; DOI 10.1109/ICSE.2015.85) *[M; partial]*
- **Mauerer et al. 2022.** In search of socio-technical congruence: a large-scale longitudinal study (Mauerer, Joblin, Tamburri, Paradis, Kazman & Apel, 2022). https://arxiv.org/pdf/2105.08198v1 (IEEE TSE 48(8):3159–3184, 2022; DOI 10.1109/TSE.2021.3082074. Text read is arXiv:2105.08198v1 (17 May 2021).) *[M; partial]*
- **McCabe 1976.** A complexity measure (McCabe, 1976). http://www.literateprogramming.com/mccabe.pdf (scan of the journal pages; OCR text) (IEEE Transactions on Software Engineering SE-2(4):308–320, December 1976; DOI 10.1109/TSE.1976.233837.) *[A; partial]*
- **McCambridge et al. 2014.** Systematic review of the Hawthorne effect: new concepts are needed to study research participation effects (McCambridge, Witton & Elbourne, 2014). https://pmc.ncbi.nlm.nih.gov/articles/PMC3969247/ (Journal of Clinical Epidemiology 67(3):267–277, 2014; DOI 10.1016/j.jclinepi.2013.08.015; PMC3969247.) *[M; partial]*
- **McDonald et al. 2019.** Reliability and inter-rater reliability in qualitative research: norms and guidelines for CSCW and HCI practice (McDonald, Schoenebeck & Forte, 2019). https://par.nsf.gov/servlets/purl/10176357 (Proceedings of the ACM on Human-Computer Interaction 3(CSCW), Article 72, 23 pp., 2019; doi:10.1145/3359174. Read as the accepted manuscript on NSF PAGES (template header shows placeholder volume/article numbers).) *[M; partial]*
- **Microsoft 2007.** Maintainability Index range and meaning (Microsoft Code Analysis Team blog, 2007; Visual Studio documentation, current). https://learn.microsoft.com/en-us/archive/blogs/codeanalysis/maintainability-index-range-and-meaning ; https://learn.microsoft.com/en-us/visualstudio/code-quality/code-metrics-maintainability-index-range-and-meaning?view=vs-2022 ("Maintainability Index Range and Meaning", Code Analysis Team Blog (MSDN), 20 November 2007 (page metadata ms.date 2007-11-20; archived on Microsoft Learn). Current successor page: "Code metrics - Maintainability index range and meaning", Visual Studio documentation, Microsoft Learn (ms.date 2025-01-09; "Last updated on 2025-10-30").) *[R; full]*
- **Miller 2019.** Explanation in artificial intelligence: insights from the social sciences (Miller, 2019). https://arxiv.org/pdf/1706.07269 (Artificial Intelligence 267:1–38 (2019); DOI 10.1016/j.artint.2018.07.007 (Crossref-verified); arXiv 1706.07269v3 (pagination is the arXiv PDF's).) *[A; partial]*
- **Miller 2024.** Adding error bars to evals: a statistical approach to language model evaluations (Miller, 2024). https://arxiv.org/pdf/2411.00640v1 (arXiv:2411.00640v1 (1 Nov 2024), Anthropic.) *[T; full]*
- **Mitchell & Mancoridis 2006.** On the automatic modularization of software systems using the Bunch tool (Mitchell & Mancoridis, 2006). https://www.cs.drexel.edu/~mancors/papers/Mancoridis-TSE-0035-0304.pdf (copy held from an earlier session) (IEEE Transactions on Software Engineering 32(3):193–208, 2006; DOI 10.1109/TSE.2006.31) *[A; partial]*
- **Mkaouer et al. 2015.** Many-objective software remodularization using NSGA-III (Mkaouer, Kessentini, Shaout, Koligheu, Bechikh, Deb & Ouni, 2015). https://arxiv.org/pdf/2005.06510 (ACM Transactions on Software Engineering and Methodology 24(3), Article 17, 45 pp., 2015; DOI 10.1145/2729974 (author copy on arXiv 2005.06510 read; PDF pages)) *[X; partial]*
- **Mo et al. 2015.** Hotspot patterns: the formal definition and automatic detection of architecture smells (Mo, Cai, Kazman & Xiao, 2015). author copy (no URL recorded) (WICSA 2015, pp. 51–60; DOI 10.1109/WICSA.2015.12.) *[M; partial]*
- **Mo et al. 2016.** Decoupling Level: a new metric for architectural maintenance complexity (Mo, Cai, Kazman, Xiao & Feng, 2016). http://www.cs.drexel.edu/~yfcai/papers/2016/icse2016-DL.pdf (ICSE 2016, pp. 499–510; DOI 10.1145/2884781.2884825.) *[M; partial]*
- **Mo et al. 2018.** Experiences applying automated architecture analysis tool suites (Mo, Snipes, Cai, Ramaswamy, Kazman & Naedele, 2018). https://www.cs.drexel.edu/~yc349/papers/2018/ase2018.pdf (author copy) (ASE 2018, pp. 779–789; DOI 10.1145/3238147.3240467.) *[R; partial]*
- **Mockus & Weiss 2001.** Globalization by chunking: a quantitative approach (Mockus & Weiss, 2001). https://mockus.org/papers/chunking.pdf (IEEE Software 18(2):30–37, March/April 2001; DOI 10.1109/52.914737 (also Lucent TR 10009677-000727-03TM, 2000)) *[M; full]*
- **Modarressi et al. 2025.** NoLiMa: long-context evaluation beyond literal matching (Modarressi, Deilamsalehy, Dernoncourt, Bui, Rossi, Yoon & Schütze, 2025). https://arxiv.org/pdf/2502.05167 (venue not printed in the copy read; arXiv 2502.05167v3, 9 Jul 2025 (LMU Munich; Adobe Research)) *[X; partial]*
- **Munder et al. 2013.** Researcher allegiance in psychotherapy outcome research: an overview of reviews (Munder, Brütsch, Leonhart, Gerger & Barth, 2013), with the validity of allegiance indicators as discussed by Yoder et al. (2019). Europe PMC record (Munder); https://pmc.ncbi.nlm.nih.gov/articles/PMC6377509/ (Yoder) (T. Munder et al., Clinical Psychology Review 33(4):501–511, 2013, DOI 10.1016/j.cpr.2013.02.002; W. R. Yoder, E. Karyotaki, I. A. Cristea, D. van Duin & P. Cuijpers, "Researcher allegiance in research on psychosocial interventions: meta-research study protocol and pilot study", BMJ Open 9:e024622, 2019, DOI 10.1136/bmjopen-2018-024622, PMC6377509.) *[M; partial]*
- **Muñoz Barón et al. 2020.** An empirical validation of Cognitive Complexity as a measure of source code understandability (Muñoz Barón, Wyrich & Wagner, 2020). https://arxiv.org/pdf/2007.12520 (ESEM '20, ACM/IEEE International Symposium on Empirical Software Engineering and Measurement, Bari, 12 pp.; DOI 10.1145/3382494.3410636 (arXiv:2007.12520v1).) *[M; full]*
- **Myers & Stylos 2016.** Improving API usability (Myers & Stylos, 2016). https://www.cs.cmu.edu/~NatProg/papers/API_Usability_Article_submitted.pdf (submitted manuscript; the published text may differ) (Communications of the ACM 59(6), pp. 62–69, 2016; DOI 10.1145/2896587) *[A; partial]*
- **Nam et al. 2024.** Using an LLM to help with code understanding (Nam, Macvean, Hellendoorn, Vasilescu & Myers, 2024). https://arxiv.org/pdf/2307.08177 (ICSE 2024 (Lisbon); arXiv 2307.08177v3.) *[X; partial]*
- **Nauta et al. 2023.** From anecdotal evidence to quantitative evaluation methods: a systematic review on evaluating explainable AI (Nauta, Trienes, Pathak, Nguyen, Peters, Schmitt, Schlötterer, van Keulen & Seifert, 2023). https://arxiv.org/pdf/2201.08164 (ACM Computing Surveys 55(13s):1–42 (2023); DOI 10.1145/3583558 (Crossref-verified); arXiv 2201.08164v3.) *[M; partial]*
- **Nayebi et al. 2019.** A longitudinal study of identifying and paying down architectural debt (Nayebi, Cai, Kazman, Ruhe, Feng, Carlson & Chew, 2019). http://www.cs.drexel.edu/~yfcai/papers/2019/icse2019_seip.pdf (ICSE 2019 (SEIP track), Montréal.) *[R; partial]*
- **Newcombe et al. 2014.** Use of formal methods at Amazon Web Services (Newcombe, Rath, Zhang, Munteanu, Brooker & Deardeuff, 2014 report; CACM 2015 as "How Amazon Web Services uses formal methods"). https://lamport.azurewebsites.net/tla/formal-methods-amazon.pdf (technical report dated 29 September 2014 (the version read); the published article is CACM 58(4), pp. 66–73, 2015, DOI 10.1145/2699417 (not read)) *[R; full]*
- **Nitin et al. 2022.** CARGO: AI-guided dependency analysis for migrating monolithic applications to microservices architecture (Nitin, Asthana, Ray & Krishna, 2022). https://arxiv.org/pdf/2207.11784v2 (Proc. 37th IEEE/ACM ASE, 2022; DOI 10.1145/3551349.3556960 (arXiv 2207.11784v2 read; PDF pages)) *[X; partial]*
- **Nosek et al. 2018.** The preregistration revolution (Nosek, Ebersole, DeHaven & Mellor, 2018). https://pmc.ncbi.nlm.nih.gov/articles/PMC5856500/ (Proceedings of the National Academy of Sciences 115(11):2600–2606, 2018; DOI 10.1073/pnas.1708274114; PMC5856500.) *[A; partial]*
- **Oliva & Gerosa 2015.** Experience report: how do structural dependencies influence change propagation? An empirical study (Oliva & Gerosa, 2015). https://www.ime.usp.br/~gerosa/papers/Experience_report_How_do_structural_dependencies_influence_change_propagation_An_empirical_study.pdf (per held file header) (ISSRE 2015 (IEEE 26th International Symposium on Software Reliability Engineering). DOI not verified for this survey.) *[M; partial]*
- **OpenAI 2024.** Introducing SWE-bench Verified (OpenAI Preparedness team, with the SWE-bench authors, 2024). https://web.archive.org/web/2025id_/https://openai.com/index/introducing-swe-bench-verified/ (Internet Archive snapshot; the live openai.com page served a JavaScript bot challenge and was not circumvented) (OpenAI blog post, 13 Aug 2024, "Updated February 24, 2025" per the page; annotation rubric and annotations released.) *[M; full; archived copy]*
- **OpenAI 2026a.** Why SWE-bench Verified no longer measures frontier coding capabilities (OpenAI, 2026). https://web.archive.org/web/20260915162530id_/https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/ (Internet Archive snapshot; openai.com serves a JavaScript bot challenge to direct fetches, not circumvented) (OpenAI research post, 23 Feb 2026.) *[M; full; archived copy]*
- **OpenAI 2026b.** Separating signal from noise in coding evaluations (OpenAI, 2026). https://web.archive.org/web/2026id_/https://openai.com/index/separating-signal-from-noise-coding-evaluations/ (Internet Archive snapshot; direct fetch bot-walled, not circumvented) (OpenAI research post, 8 Jul 2026.) *[M; full; archived copy]*
- **Ouyang et al. 2023.** An empirical study of the non-determinism of ChatGPT in code generation (Ouyang, Zhang, Harman & Wang, 2023/2025). https://arxiv.org/pdf/2308.02828v2 (ACM TOSEM (accepted; the arXiv v2 header reads "Publication date: October 2024"); arXiv:2308.02828v2 (17 Oct 2024).) *[M; partial]*
- **Ouyang et al. 2025a.** Multi-grained specifications for distributed system model checking and verification (Ouyang, Sun, Tang, Huang, Jivrajani, Ma & Xu, 2025). https://arxiv.org/pdf/2409.14301 (copy held from an earlier session) (EuroSys 2025, pp. 379–395; DOI 10.1145/3689031.3696069; arXiv:2409.14301 (v3)) *[R; partial]*
- **Ouyang et al. 2025b.** RepoGraph: enhancing AI software engineering with repository-level code graph (Ouyang, Yu, Ma, Xiao, Zhang, Jia, Han, Zhang & Yu, 2025). https://arxiv.org/pdf/2410.14684v2 (copy held from an earlier session) (ICLR 2025; arXiv 2410.14684v2, 18 Mar 2025 (UIUC; Tencent AI Seattle Lab; Rice; Notre Dame)) *[X; partial]*
- **Paixao et al. 2017.** Are developers aware of the architectural impact of their changes? (Paixao, Krinke, Han, Ragkhitwetsagul & Harman, 2017). http://www0.cs.ucl.ac.uk/staff/m.paixao/preprints/preprint_ase_architecture_awareness.pdf (Proc. 32nd IEEE/ACM ASE, pp. 95–105, 2017; DOI 10.1109/ASE.2017.8115622 (preprint read)) *[M; partial]*
- **Paixao et al. 2018.** An empirical study of cohesion and coupling: balancing optimisation and disruption (Paixao, Harman, Zhang & Yu, 2018). https://discovery.ucl.ac.uk/1576532/1/Paixao_Empirical_study_cohesion.pdf (IEEE Transactions on Evolutionary Computation 22(3):394–414, 2018; DOI 10.1109/TEVC.2017.2691281 (accepted manuscript read; PDF pages)) *[M; partial]*
- **Palomba et al. 2018.** On the diffuseness and the impact on maintainability of code smells: a large scale empirical investigation (Palomba, Bavota, Di Penta, Fasano, Oliveto & De Lucia, 2018). TU Delft repository / EMSE open access (copy held from an earlier session) (Empirical Software Engineering 23(3):1188–1221, 2018 (online 2017); DOI 10.1007/s10664-017-9535-z.) *[M; partial]*
- **Panickssery et al. 2024.** LLM evaluators recognize and favor their own generations (Panickssery, Bowman & Feng, 2024). https://arxiv.org/pdf/2404.13076v1 (NeurIPS 2024 (venue not verified); arXiv:2404.13076v1 (15 Apr 2024). Affiliations: MATS, NYU, Anthropic.) *[X; partial]*
- **Paradis et al. 2024.** How much does AI impact development speed? An enterprise-based randomized controlled trial (Paradis, Grey, Madison, Nam, Macvean, Meimand, Zhang, Ferrari-Church & Chandra, 2024). https://arxiv.org/pdf/2410.12944 (arXiv 2410.12944v3, 11 Nov 2024 (Google)) *[X; partial]*
- **Parasuraman & Manzey 2010.** Complacency and bias in human use of automation: an attentional integration (Parasuraman & Manzey, 2010). https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pubmed&id=21077562&rettype=abstract&retmode=text (Human Factors 52(3):381–410, 2010; doi:10.1177/0018720810376055.) *[M; abstract]*
- **Parnas & Weiss 1985.** Active design reviews: principles and practices (Parnas & Weiss, 1985). https://archive.org/download/DTIC_ADA163188/DTIC_ADA163188.pdf (NRL Report 8927, Naval Research Laboratory, 18 Nov 1985 (DTIC AD-A163188). Also in ICSE 1985 and J. Systems and Software 7(4):259–265 (1987), DOI 10.1016/0164-1212(87)90025-2 (Crossref-verified). Printed page = PDF page − 6.) *[R; full]*
- **Parnas 1972.** On the criteria to be used in decomposing systems into modules (Parnas, 1972). copy held from an earlier session (Communications of the ACM 15(12):1053–1058, December 1972; DOI 10.1145/361598.361623) *[A; full]*
- **Parnas 1979.** Designing software for ease of extension and contraction (Parnas, 1979). copy held from an earlier session (IEEE Transactions on Software Engineering SE-5(2):128–138, March 1979; DOI 10.1109/TSE.1979.234169) *[A; partial]*
- **Patel et al. 2026.** Is agent code less maintainable than human code? (Patel, Hou, Purohit, Xu, Pan, He & Chen, 2026). https://arxiv.org/pdf/2606.21804 (arXiv 2606.21804v1, 19 Jun 2026 (New York University; Carnegie Mellon University)) *[X; partial]*
- **Pedersen et al. 2000.** Validating design methods and research: the validation square (Pedersen, Emblemsvåg, Bailey, Allen & Mistree, 2000). https://cecas.clemson.edu/cedar/wp-content/uploads/2016/07/2-Mistree2000.pdf (copy on a Clemson University design-research lab site) (Proceedings of ASME DETC 2000, 12th International Conference on Design Theory and Methodology, paper DETC2000/DTM-14579, Baltimore, 10–14 September 2000.) *[A; partial]*
- **Peitek et al. 2021.** Program comprehension and code complexity metrics: an fMRI study (Peitek, Apel, Parnin, Brechmann & Siegmund, 2021). https://www.tu-chemnitz.de/informatik/ST/publications/papers/ICSE21.pdf (authors' preprint, linked from the ICSE 2021 programme page) (ICSE 2021 (43rd IEEE/ACM International Conference on Software Engineering), pp. 524–536; DOI 10.1109/ICSE43902.2021.00056.) *[M; partial]*
- **Peng et al. 2023.** The impact of AI on developer productivity: evidence from GitHub Copilot (Peng, Kalliamvakou, Cihon & Demirer, 2023). https://arxiv.org/pdf/2302.06590 (arXiv 2302.06590v1, 13 Feb 2023 (Microsoft Research, GitHub, MIT Sloan)) *[X; full]*
- **Perry et al. 2023.** Do users write more insecure code with AI assistants? (Perry, Srivastava, Kumar & Boneh, 2023). https://arxiv.org/pdf/2211.03622 (Proceedings of the 2023 ACM SIGSAC Conference on Computer and Communications Security (CCS '23), Copenhagen; doi:10.1145/3576915.3623157 (as printed in the paper); arXiv:2211.03622 v3.) *[X; partial]*
- **Petersson et al. 2004.** Capture-recapture in software inspections after 10 years research: theory, evaluation and application (Petersson, Thelin, Runeson & Wohlin, 2004). https://wohlin.eu/jss04-1.pdf (author copy) (Journal of Systems and Software 72(2):249–264, 2004; doi:10.1016/S0164-1212(03)00090-6. Also carries, as secondary, Eick et al. 1992 (ICSE; first use in inspections) and Briand, El Emam, Freimut & Laitenberger 2000 (TSE 26(6)) findings on reviewer numbers.) *[M; partial]*
- **Pfleeger 1993.** A report on lessons from a metrics programme (Pfleeger, 1993); closed access *[—; inaccessible]*
- **Piccioni et al. 2013.** An empirical study of API usability (Piccioni, Furia & Meyer, 2013). http://bugcounting.net/pubs/esem13.pdf (ESEM 2013, pp. 5–14; DOI 10.1109/ESEM.2013.14) *[M; full]*
- **Porter et al. 1998.** Understanding the sources of variation in software inspections (Porter, Siy, Mockus & Votta, 1998). https://drum.lib.umd.edu/bitstreams/461cbc67-0adc-4321-a0e4-ed28e5d75c65/download (DRUM item https://drum.lib.umd.edu/items/5e99e954-e625-46c1-9a07-d8ec9ac5b107). ACM Author-Izer link from Mockus's bibliography was bot-walled. (ACM TOSEM 7(1):41–79, 1998; doi:10.1145/268411.268421. Read as the submitted technical-report version dated 6 January 1997 (UMD DRUM).) *[X; partial]*
- **Praditwong et al. 2011.** Software module clustering as a multi-objective search problem (Praditwong, Harman & Yao, 2011). http://www0.cs.ucl.ac.uk/staff/M.Harman/tse-cluster.pdf (IEEE Transactions on Software Engineering 37(2):264–282, 2011; DOI 10.1109/TSE.2010.26 (author preprint, 23 pp.; page numbers are preprint pages)) *[X; partial]*
- **Raji et al. 2021.** AI and the everything in the whole wide world benchmark (Raji, Bender, Paullada, Denton & Hanna, 2021). https://arxiv.org/pdf/2111.15366v1 (NeurIPS 2021, Track on Datasets and Benchmarks; arXiv:2111.15366v1.) *[A; partial]*
- **Ralph et al. 2020a.** ACM SIGSOFT Empirical Standards: Engineering Research, Action Research and Case Study standards (Ralph et al., eds., 2020–2026). https://arxiv.org/pdf/2010.03525 ; https://raw.githubusercontent.com/acmsigsoft/EmpiricalStandards/master/docs/standards/{EngineeringResearch,ActionResearch,CaseStudy}.md (P. Ralph (ed.) et al., *ACM SIGSOFT Empirical Standards for Software Engineering Research*, framing document v0.2.0, arXiv:2010.03525 (2020/2021); standard texts from the living repository acmsigsoft/EmpiricalStandards (master branch; latest repository commit 2026-09-17, fetched 2026-09-23).) *[A; full]*
- **Ralph et al. 2020b.** ACM SIGSOFT Empirical Standards: Experiments, Benchmarking and Optimization Studies standards (Ralph et al., eds., 2020–2026). https://raw.githubusercontent.com/acmsigsoft/EmpiricalStandards/master/docs/standards/{Experiments,Benchmarking,OptimizationStudies}.md (as Ralph et al. 2020a; standards "Experiments (with Human Participants)", "Benchmarking (of Software Systems)", "Optimization Studies in SE (including Search-Based Software Engineering)".) *[A; full]*
- **Rama & Kak 2015.** Some structural measures of API usability (Rama & Kak, 2015). https://engineering.purdue.edu/RVL/Publications/RamaKakAPIQ_SPE.pdf (author copy) (Software: Practice and Experience 45(1), pp. 75–110, 2015 (published online 2013); DOI 10.1002/spe.2215) *[A; partial]*
- **Reuel et al. 2024.** BetterBench: assessing AI benchmarks, uncovering issues, and establishing best practices (Reuel, Hardy, Smith, Lamparth, Hardy & Kochenderfer, 2024). https://arxiv.org/pdf/2411.12990v1 (NeurIPS 2024, Track on Datasets and Benchmarks; arXiv:2411.12990v1.) *[M; partial]*
- **Riddell et al. 2024.** Quantifying contamination in evaluating code generation capabilities of language models (Riddell, Ni & Cohan, 2024). https://arxiv.org/pdf/2403.04811v1 (ACL 2024 (venue not verified); arXiv:2403.04811v1 (6 Mar 2024); code and data at github.com/yale-nlp/code-llm-contamination.) *[M; partial]*
- **Ridgway 1956.** "Dysfunctional consequences of performance measurements" (Ridgway, 1956). Administrative Science Quarterly; read through Campbell 1976 *[—; secondary]*
- **Ringer et al. 2019.** QED at large: a survey of engineering of formally verified software (Ringer, Palmskog, Sergey, Gligoric & Tatlock, 2019). https://arxiv.org/pdf/2003.06458 (Foundations and Trends in Programming Languages 5(2–3), pp. 102–281, 2019; DOI 10.1561/2500000045; arXiv:2003.06458) *[A; partial]*
- **Ringer et al. 2020.** REPLica: REPL instrumentation for Coq analysis (Ringer, Sanchez-Stern, Grossman & Lerner, 2020). https://dependenttyp.es/pdf/analytics.pdf (CPP 2020, pp. 99–113; DOI 10.1145/3372885.3373823) *[M; partial]*
- **Rohlinger et al. 2026.** Automating quality assessment of LLM-generated defeaters (Rohlinger, Ratiu & Wagner, 2026). https://arxiv.org/pdf/2607.06039 (arXiv 2607.06039v1 (7 Jul 2026). Published version: IEEE ICSRS 2025, doi 10.1109/ICSRS68021.2025.11422208 (per the preprint's notice).) *[M; partial]*
- **Rozenblit & Keil 2002.** The misunderstood limits of folk science: an illusion of explanatory depth (Rozenblit & Keil, 2002). https://pmc.ncbi.nlm.nih.gov/articles/PMC3062901/ (Cognitive Science 26(5):521–562 (2002); DOI 10.1207/s15516709cog2605_1; PMC3062901.) *[X; partial]*
- **Runeson & Höst 2009.** Guidelines for conducting and reporting case study research in software engineering (Runeson & Höst, 2009). https://lup.lub.lu.se/search/files/2838283/1276782.pdf (Lund University repository copy; the Springer PDF route returned a Client Challenge bot-wall page and was not pursued) (Empirical Software Engineering 14(2):131–164, 2009; DOI 10.1007/s10664-008-9102-8.) *[A; partial]*
- **Sacks et al. 1982.** Randomized versus historical controls for clinical trials (Sacks, Chalmers & Smith, 1982). Europe PMC REST API record for DOI 10.1016/0002-9343(82)90815-4 (no open full text; no PMC copy) (American Journal of Medicine 72(2):233–240, 1982; DOI 10.1016/0002-9343(82)90815-4.) *[M; abstract]*
- **Sadowski et al. 2015.** Tricorder: building a program analysis ecosystem (Sadowski, van Gogh, Jaspan, Söderberg & Winter, 2015). https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/43322.pdf (ICSE 2015 (37th International Conference on Software Engineering), vol. 1, pp. 598–608; Google-hosted PDF.) *[R; partial]*
- **Sadowski et al. 2018.** Lessons from building static analysis tools at Google (Sadowski, Aftandilian, Eagle, Miller-Cushon & Jaspan, 2018). https://storage.googleapis.com/gweb-research2023-media/pubtools/4365.pdf (Google Research copy; the cacm.acm.org page returned a bot wall to the fetch script and was not pursued) (*Communications of the ACM* 61(4):58–66, April 2018, doi:10.1145/3188720.) *[R; full]*
- **Sangal et al. 2005.** Using dependency models to manage complex software architecture (Sangal, Jordan, Sinha & Jackson, 2005). https://groups.csail.mit.edu/sdg/pubs/2005/oopsla05-dsm.pdf (per held file header) (OOPSLA 2005, pp. 167–176; DOI 10.1145/1094811.1094824.) *[R; partial]*
- **Sarhan et al. 2022.** Software module clustering: an in-depth literature analysis (Sarhan, Ahmed, Bures & Zamli, 2022). https://arxiv.org/pdf/2012.01057 (IEEE Transactions on Software Engineering 48(6):1905–1928, 2022; DOI 10.1109/TSE.2020.3042553 (arXiv 2012.01057v1, 2 Dec 2020, read)) *[M; partial]*
- **Sas & Avgeriou 2023.** An architectural technical debt index based on machine learning and architectural smells (Sas & Avgeriou, 2023). https://arxiv.org/pdf/2301.06341v2 (arXiv:2301.06341v2 (17 Oct 2023); journal version not verified for this survey.) *[M; partial]*
- **Sas et al. 2022.** On the evolution and impact of architectural smells — an industrial case study (Sas, Avgeriou & Uyumaz, 2022). https://arxiv.org/pdf/2203.08702v1 (Empirical Software Engineering 27, 2022; DOI 10.1007/s10664-022-10132-7. Text read is arXiv:2203.08702v1.) *[M; partial]*
- **Scalabrino et al. 2021.** Automatically assessing code understandability (Scalabrino, Bavota, Vendome, Linares-Vásquez, Poshyvanyk & Oliveto, 2021; extends ASE 2017 "…how far are we?"). https://www.cs.wm.edu/~denys/pubs/TSE%2719-Understandability.pdf (author copy) (IEEE Transactions on Software Engineering 47(3):595–613, 2021 (online 2019); DOI 10.1109/TSE.2019.2901468. Extends ASE 2017, pp. 417–427, DOI 10.1109/ASE.2017.8115654 (not read separately).) *[M; partial]*
- **Schillinger et al. 2003.** Closing the loop: physician communication with diabetic patients who have low health literacy (Schillinger, Piette, Grumbach, Wang, Wilson, Daher, Leong-Grotz, Castro & Bindman, 2003). https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pubmed&id=12523921&rettype=abstract&retmode=text (Archives of Internal Medicine 163(1):83–90 (2003); DOI 10.1001/archinte.163.1.83; PMID 12523921.) *[M; abstract]*
- **Schwanke et al. 2013.** Measuring architecture quality by structure plus history analysis (Schwanke, Xiao & Cai, 2013). https://www.cs.drexel.edu/~yc349/papers/2013/icse2013-seip.pdf (author copy) (ICSE 2013 (SEIP), pp. 891–900; DOI 10.1109/ICSE.2013.6606638.) *[R; partial]*
- **Shanteau 1992.** "Competence in experts: the role of task characteristics" (Shanteau, 1992). Organizational Behavior and Human Decision Processes; not searched after the resume cap *[—; not read]*
- **Shanteau et al. 2002.** Performance-based assessment of expertise: how to decide if someone is an expert or not (Shanteau, Weiss, Thomas & Pounds, 2002). http://web.archive.org/web/2010id_/http://www.k-state.edu/psych/cws/pdf/ejor.pdf (uncorrected proof, archived author page) (European Journal of Operational Research 136(2):253–263, 2002; doi:10.1016/S0377-2217(01)00113-8.) *[M; partial; archived copy]*
- **Shbita et al. 2025.** MermaidSeqBench: an evaluation benchmark for NL-to-Mermaid sequence diagram generation (Shbita, Ahmed & DeLuca, 2025). https://arxiv.org/pdf/2511.14967v3 (copy held from an earlier session) (arXiv 2511.14967v3, 5 Aug 2026 (IBM Research)) *[M; partial]*
- **Shepperd 1988.** "A critique of cyclomatic complexity as a software metric" (Shepperd, 1988). Software Engineering Journal; cited by Chowdhury et al. 2022; not read *[—; not read]*
- **Shepperd et al. 2014.** Researcher bias: the use of machine learning in software defect prediction (Shepperd, Bowes & Hall, 2014), with the authors' 2018 reply to a re-analysis. https://bura.brunel.ac.uk/bitstream/2438/8784/2/Fulltext.pdf ; https://bura.brunel.ac.uk/bitstream/2438/16049/1/Fulltext.pdf (IEEE TSE 40(6):603–616, 2014, doi:10.1109/TSE.2014.2322358; reply: "Authors' reply to 'Comments on Researcher bias…'", IEEE TSE 44(11):1129–1131, 2018, doi:10.1109/TSE.2017.2731308. The critique itself (Tantithamthavorn, McIntosh, Hassan & Matsumoto 2016, TSE 42(11):1092–1094) was not read; its position is taken from the reply.) *[M; partial]*
- **Shepperd et al. 2018.** An experimental evaluation of a de-biasing intervention for professional software developers (Shepperd, Mair & Jørgensen, 2018). https://arxiv.org/pdf/1804.03919 (arXiv:1804.03919 v1 (11 Apr 2018); published in Proceedings of the 33rd Annual ACM Symposium on Applied Computing (SAC 2018), pp. 1510–1517, doi:10.1145/3167132.3167293 (venue verified via Crossref).) *[X; full]*
- **Shi et al. 2026.** SWE-Bench ProMax: benchmarking agents on large-scale multilingual code refactoring (Shi, Xu, Fu et al., 2026). https://arxiv.org/pdf/2608.09802 (copy held from an earlier session) (COLM 2026 (as printed); arXiv 2608.09802v1, 10 Aug 2026 (SJTU, PKU, HKUST, Douyin Group, and others)) *[M; partial]*
- **Shtern & Tzerpos 2012.** An article on software clustering (Shtern & Tzerpos, 2012), Hindawi; the abstract was saved but the text was behind a bot wall *[—; inaccessible]*
- **Siegmund & Schumann 2015.** A program-comprehension methodology paper (Siegmund & Schumann, 2015), named as a explanation search target; not reachable *[—; inaccessible]*
- **Siegmund 2016.** A program-comprehension methodology paper (Siegmund, 2016), named as a explanation search target; not reachable *[—; inaccessible]*
- **Sigweni & Shepperd 2015.** Using blind analysis for software engineering experiments (Sigweni & Shepperd, 2015). https://bura.brunel.ac.uk/bitstream/2438/11593/1/Fulltext.pdf (EASE 2015 (19th International Conference on Evaluation and Assessment in Software Engineering), Nanjing, Article 32; doi:10.1145/2745802.2745832.) *[R; full]*
- **Singh et al. 2025.** The leaderboard illusion (Singh, Nan, Wang, D'souza, Kapoor, Üstün, Koyejo, Deng, Longpre, Smith, Ermis, Fadaee & Hooker, 2025). https://arxiv.org/pdf/2504.20879v2 (arXiv:2504.20879v2 (12 May 2025); Cohere Labs with Princeton, Stanford, Waterloo, MIT, AI2/UW.) *[X; partial]*
- **Sjøberg et al. 2012.** Questioning software maintenance metrics: a comparative case study (Sjøberg, Anda & Mockus, 2012). https://www.mn.uio.no/ifi/personer/vit/dagsj/sjoberg.anda.mockus.esem.2012.pdf (ESEM '12 (ACM-IEEE International Symposium on Empirical Software Engineering and Measurement), Lund, pp. 107–110; DOI 10.1145/2372251.2372269.) *[M; full]*
- **Sjøberg et al. 2013.** Quantifying the effect of code smells on maintenance effort (Sjøberg, Yamashita, Anda, Mockus & Dybå, 2013). held (earlier session; URL not logged) (IEEE Transactions on Software Engineering 39(8):1144–1156, 2013; DOI 10.1109/TSE.2012.89 (accepted/author copy held).) *[M; partial]*
- **Skalse et al. 2022.** Defining and characterizing reward hacking (Skalse, Howe, Krasheninnikov & Krueger, 2022). https://arxiv.org/pdf/2209.13085 (NeurIPS 2022 (36th Conference on Neural Information Processing Systems); text read: arXiv:2209.13085v2, 5 Mar 2025.) *[T; partial]*
- **Smith & Zilles 2023.** Code generation based grading: evaluating an auto-grading mechanism for "Explain-in-Plain-English" questions (Smith & Zilles, 2023). https://arxiv.org/pdf/2311.14903 (arXiv 2311.14903v1 (Nov 2023), 7 pp. (ACM template; venue not stated in the preprint).) *[M; full]*
- **Sosso et al. 2026.** Agentic proving for program verification (Sosso, Arora & Spitters, 2026). copy held from an earlier session (arXiv:2605.23772v1, 22 May 2026 (preprint)) *[X; partial]*
- **Staples et al. 2013.** Formal specifications better than function points for code sizing (Staples, Kolanski, Klein, Lewis, Andronick, Murray, Jeffery & Bass, 2013). copy held from an earlier session (ICSE 2013 (New Ideas and Emerging Results track), pp. 1257–1260; DOI 10.1109/ICSE.2013.6606692) *[M; full]*
- **Staples et al. 2014.** Productivity for proof engineering (Staples, Jeffery, Andronick, Murray, Klein & Kolanski, 2014). copy held from an earlier session (ESEM 2014, Torino, 4 pp.; DOI 10.1145/2652524.2652551) *[M; full]*
- **Stapleton et al. 2020.** A human study of comprehension and code summarization (Stapleton, Gambhir, LeClair, Eberhart, Weimer, Leach & Huang, 2020). https://web.eecs.umich.edu/~weimerw/p/weimer-icpc2020.pdf (ICPC 2020 (28th IEEE/ACM Int. Conf. on Program Comprehension); DOI 10.1145/3387904.3389258.) *[X; partial]*
- **Staron & Meding 2011.** Factors determining long-term success of a measurement program: an industrial case study (Staron & Meding, 2011). https://www.e-informatyka.pl/attach/e-Informatica_-_Volume_5/eInformatica2011Art1.pdf (*e-Informatica Software Engineering Journal* 5(1):7–23, 2011, DOI 10.2478/v10233-011-0027-z (as printed on the paper).) *[M; partial]*
- **Stol & Fitzgerald 2018.** "The ABC of software engineering research" (Stol & Fitzgerald, 2018). ACM TOSEM; not searched after the resume cap *[—; not read]*
- **Strathern 1997.** 'Improving ratings': audit in the British University system (Strathern, 1997) — with Goodhart 1975. publisher page https://www.cambridge.org/core/journals/european-review/article/abs/improving-ratings-audit-in-the-british-university-system/FC2EE640C0C44E3DB87C29FB666E9AAB (paywalled) (*European Review* 5(3):305–321, July 1997, doi:10.1002/(SICI)1234-981X(199707)5:3<305::AID-EURO184>3.0.CO;2-4 (metadata confirmed via Crossref,. Goodhart's original: C. A. E. Goodhart, "Problems of monetary management: the U.K. experience", *Papers in Monetary Economics* I, Reserve Bank of Australia, 1975.) *[A; secondary]*
- **Sturtevant 2013.** System design and the cost of architectural complexity (Sturtevant, 2013). https://dsmsuite.github.io/external/CostOfComplexityReport.pdf (copy hosted by the DSM Suite project) (PhD thesis, Engineering Systems Division, MIT, 2013 (supervisor A. MacCormack). DSpace handle 1721.1/79551.) *[M; partial]*
- **Stylos & Clarke 2007.** Usability implications of requiring parameters in objects' constructors (Stylos & Clarke, 2007). https://www.cs.cmu.edu/~NatProg/papers/Stylos2007CreateSetCall.pdf (ICSE 2007, pp. 529–539; DOI 10.1109/ICSE.2007.92) *[X; full]*
- **Sun et al. 2024.** Clover: closed-loop verifiable code generation (Sun, Sheng, Padon & Barrett, 2024). https://arxiv.org/pdf/2310.17807 (AI Verification (SAIV 2024), LNCS, pp. 134–155; DOI 10.1007/978-3-031-65112-0_7; arXiv:2310.17807v4) *[X; partial]*
- **Tahir et al. 2018.** Revisiting the size effect in software fault prediction models (Tahir, Bennin, MacDonell & Marsland, 2018). https://arxiv.org/pdf/2104.12349 (ESEM 2018 (12th ACM/IEEE International Symposium on Empirical Software Engineering and Measurement), Oulu, Article 23; DOI 10.1145/3239235.3239243; author copy arXiv:2104.12349.) *[M; partial]*
- **Talevski et al. 2020.** Teach-back: a systematic review of implementation and impacts (Talevski, Wong Shee, Rasmussen, Kemp & Beauchamp, 2020). https://journals.plos.org/plosone/article/file?id=10.1371/journal.pone.0231350&type=printable (PLoS ONE 15(4): e0231350 (2020); DOI 10.1371/journal.pone.0231350.) *[M; partial]*
- **Tang et al. 2024.** A study on developer behaviors for validating and repairing LLM-generated code using eye tracking and IDE actions (Tang, Chen, Ning, Bansal, Huang, McMillan & Li, 2024). https://arxiv.org/pdf/2405.16081 (arXiv:2405.16081 v1 (25 May 2024); later venue not verified for this survey. Authors from Notre Dame and Vanderbilt (PDF header).) *[X; partial]*
- **Tantithamthavorn et al. 2016.** Comments on "Researcher bias: the use of machine learning in software defect prediction" (Tantithamthavorn, McIntosh, Hassan & Matsumoto, 2016). https://rebels.cs.uwaterloo.ca/papers/tse2016_tantithamthavorn.pdf (co-author's lab site) (IEEE Transactions on Software Engineering 42(11):1092–1094, 2016; DOI 10.1109/TSE.2016.2553030.) *[M; full]*
- **Tempero & Ralph 2026.** Making software metrics useful (Tempero & Ralph, 2026). https://arxiv.org/pdf/2603.16012 (Column, *IEEE Software* (to appear, 2026); header of the arXiv posting reads "© 2026 IEEE Software (to Appear) https://doi.org/10.1109/MC.2026.3666634. […] Posted with permission"; arXiv:2603.16012v1, 16 Mar 2026.) *[A; full]*
- **Thakur et al. 2024.** Judging the judges: evaluating alignment and vulnerabilities in LLMs-as-judges (Thakur, Choudhary, Ramayapally, Vaidyanathan & Hupkes, 2024/2025). https://arxiv.org/pdf/2406.12624v6 (arXiv:2406.12624v6 (18 Aug 2025); page numbers in the extraction (e.g., 408–410) suggest proceedings pagination (venue not confirmed in the text read).) *[X; partial]*
- **Thakur et al. 2025.** CLEVER: a curated benchmark for formally verified code generation (Thakur, Lee, Tsoukalas, Sistla, Zhao, Zetzsche, Durrett, Yue & Chaudhuri, 2025). https://arxiv.org/pdf/2505.13938 (NeurIPS 2025 Datasets and Benchmarks Track; arXiv:2505.13938v4) *[X; partial]*
- **Thomas & Uminsky 2020.** Reliance on metrics is a fundamental challenge for AI (Thomas & Uminsky, 2020/2022). https://arxiv.org/pdf/2002.08512 (*Patterns* 3(5):100476, 2022, doi:10.1016/j.patter.2022.100476. Text read: arXiv:2002.08512 (the version served in Sept 2026, same title; a shorter workshop-length text, which may differ from the Patterns article).) *[A; full]*
- **Tomkins et al. 2017.** Single versus double blind reviewing at WSDM 2017 (Tomkins, Zhang & Heavlin, 2017). https://arxiv.org/pdf/1702.00502 (arXiv:1702.00502 v6 (8 Oct 2017); published as "Reviewer bias in single- versus double-blind peer review", PNAS 114(48):12708–12713, 2017, doi:10.1073/pnas.1707323114.) *[X; partial]*
- **Tornhill & Borg 2022.** Code Red: the business impact of code quality — a quantitative study of 39 proprietary production codebases (Tornhill & Borg, 2022). https://arxiv.org/pdf/2203.04374v1 (TechDebt 2022, pp. 11–20; DOI 10.1145/3524843.3528091. Text read is arXiv:2203.04374v1.) *[M; partial]*
- **Tornhill et al. 2024.** Refactoring vs refuctoring: advancing the state of AI-automated code improvements (Tornhill, Borg & Mones, CodeScene, 2024); companion: ACE: automated technical debt remediation with validated LLM refactorings (Tornhill, Borg, Hagatulah & Söderberg, 2025). https://codescene.com/hubfs/whitepapers/Refactoring-vs-Refuctoring-Advancing-the-state-of-AI-automated-code-improvements.pdf ; https://arxiv.org/pdf/2507.03536 (CodeScene whitepaper, 9 Jan 2024 (vendor PDF); companion tool paper arXiv 2507.03536v1, 4 Jul 2025 (ACM template, venue placeholder)) *[R; full]*
- **Trockman et al. 2018.** "Automatically assessing code understandability" reanalyzed: combined metrics matter (Trockman, Cates, Mozina, Nguyen, Kästner & Vasilescu, 2018). https://cmustrudel.github.io/papers/msr18understandability.pdf (authors' preprint, linked from the MSR 2018 programme page) (MSR 2018 (15th International Conference on Mining Software Repositories); DOI 10.1145/3196398.3196441.) *[M; full]*
- **Tufano et al. 2025.** Deep learning-based code reviews: a paradigm shift or a double-edged sword? (Tufano, Martin-Lopez, Tayeb, Dabić, Haiduc & Bavota, 2025). https://arxiv.org/pdf/2411.11401 (2025 IEEE/ACM 47th International Conference on Software Engineering (ICSE), doi:10.1109/ICSE55347.2025.00060 (verified via Crossref); read as arXiv:2411.11401 v3 (29 Nov 2024).) *[X; partial]*
- **Turpin et al. 2023.** Language models don't always say what they think: unfaithful explanations in chain-of-thought prompting (Turpin, Michael, Perez & Bowman, 2023). https://arxiv.org/pdf/2305.04388 (NeurIPS 2023; arXiv 2305.04388v2.) *[X; partial]*
- **Tzerpos & Holt 1999.** MoJo: a distance metric for software clusterings (Tzerpos & Holt, 1999). https://citeseerx.ist.psu.edu/document?repid=rep1&type=pdf&doi=acd3165b5f95c7d81b58fe674f6dcf7a6da34b97 (Proc. 6th Working Conference on Reverse Engineering (WCRE), pp. 187–193, 1999; DOI 10.1109/WCRE.1999.806959) *[A; full]*
- **Umarji & Seaman 2008.** A study of why software organisations adopt or reject metrics programmes (Umarji & Seaman, 2008); closed access *[—; inaccessible]*
- **van Deursen 2014.** Think twice before using the "Maintainability Index" (van Deursen, 2014). https://avandeursen.com/2014/08/29/think-twice-before-using-the-maintainability-index/ (Arie van Deursen, blog post, 29 August 2014 (edited September 2014), avandeursen.com.) *[A; full]*
- **Vasilopoulos 2026.** Codified context: infrastructure for AI agents in a complex codebase (Vasilopoulos, 2026). https://arxiv.org/abs/2602.20478 (copy held from an earlier session) (arXiv 2602.20478v1, 24 Feb 2026 (independent researcher)) *[R; partial]*
- **Vegas et al. 2016.** A study of crossover designs in software-engineering experiments (Vegas et al., 2016). IEEE Transactions on Software Engineering; no open copy; its position read through Frattini et al. 2024 *[—; inaccessible]*
- **Vera-Rivera et al. 2021.** Defining and measuring microservice granularity — a literature overview (Vera-Rivera, Gaona & Astudillo, 2021). https://www.ebi.ac.uk/europepmc/webservices/rest/PMC8444086/fullTextXML (PeerJ PDF bot-walled; Europe PMC open-access full text used) (PeerJ Computer Science 7:e695, 2021; DOI 10.7717/peerj-cs.695) *[M; partial]*
- **Vinter et al. 1997.** Measuring human inferential complexity in formal specifications: a predictive model for the Z notation (Vinter, Loomes & Kornbrot, 1997; basis of "Applying software metrics to formal specifications: a cognitive approach", METRICS 1998). https://uhra.herts.ac.uk/id/eprint/12101/1/CSTR%2B304.pdf (University of Hertfordshire, Division of Computer Science, Technical Report No. 304, September 1997, 52 pp. The intended target, the METRICS 1998 paper (IEEE International Software Metrics Symposium), was not read. Its abstract, as shown in a search-result summary, matches this report's abstract nearly word for word, so the report is taken as the underlying study.) *[X; partial]*
- **Vitello & Bramley 2017.** The effect of adaptivity on the reliability coefficient in comparative judgement (Vitello & Bramley, 2017 conference abstract; published as Bramley & Vitello 2019). https://www.cambridgeassessment.org.uk/Images/423984-the-effect-of-adaptivity-on-the-reliability-coefficient-in-comparative-judgement.pdf (Paper presented at the 18th AEA-Europe conference, Prague, Nov 2017 (abstract). Journal version: Bramley & Vitello, Assessment in Education: Principles, Policy & Practice 26(1):43–58, 2019 (online 2018), doi:10.1080/0969594X.2017.1418734 (not read; metadata verified via Crossref).) *[X; abstract]*
- **Von Arx et al. 2025.** Recent frontier models are reward hacking (Von Arx, Chan & Barnes / METR, 2025). https://metr.org/blog/2025-06-05-recent-reward-hacking/ (METR blog post, 5 June 2025 (BibTeX on page: title, authors Sydney Von Arx, Lawrence Chan, Beth Barnes).) *[R; full]*
- **Votta 1993.** Does every inspection need a meeting? (Votta, 1993). https://api.crossref.org/works/10.1145/167049.167070 (abstract deposited with Crossref) (Proceedings of the 1st ACM SIGSOFT Symposium on Foundations of Software Engineering (FSE '93); ACM SIGSOFT Software Engineering Notes 18(5):107–114, 1993; doi:10.1145/167049.167070.) *[M; abstract]*
- **Wallach et al. 2025.** Position: evaluating generative AI systems is a social science measurement challenge (Wallach, Desai, Cooper, Wang, … Jacobs, 2025). https://arxiv.org/pdf/2502.00561v2 (Proceedings of the 42nd International Conference on Machine Learning (ICML 2025), PMLR 267 (position track); arXiv:2502.00561v2.) *[A; partial]*
- **Wang et al. 2025a.** Are "solved issues" in SWE-bench really solved correctly? An empirical study (Wang, Pradel & Liu, 2025/2026). https://arxiv.org/pdf/2503.15223v2 (ICSE '26 (48th International Conference on Software Engineering), 13 pp.; DOI 10.1145/3744916.3764576; arXiv:2503.15223v2 (9 Sep 2025).) *[M; partial]*
- **Wang et al. 2025b.** Can LLMs replace human evaluators? An empirical study of LLM-as-a-judge in software engineering (Wang, Guo, Gao, Fan, Chong & Xia, 2025). https://arxiv.org/pdf/2502.06193v3 (Proc. ACM Softw. Eng. 2 (ISSTA), Article ISSTA086, July 2025, 23 pp.; DOI 10.1145/3728963; arXiv:2502.06193v3.) *[M; partial]*
- **Wang et al. 2026.** How we broke top AI agent benchmarks: and what comes next (Wang, Mang, Cheung, Sen & Song, 2026). https://moogician.github.io/blog/2026/trustworthy-benchmarks-cont/ (blog post, 8 Apr 2026 (author site moogician.github.io); summarises arXiv:2605.12673 (paper not read).) *[X; partial]*
- **Wataoka et al. 2024.** Self-preference bias in LLM-as-a-judge (Wataoka, Takahashi & Ri, 2024/2025). https://arxiv.org/pdf/2410.21819v2 (arXiv:2410.21819v2 (21 Jun 2025), SB Intuitions; venue not stated in the text read.) *[M; partial]*
- **Weerasinghe et al. 2026.** From monolith to microservices: a comparative evaluation of decomposition frameworks (Weerasinghe, Kularathne, Madhushika, Lakshan, de Silva, Wijayasiri & Perera, 2026). https://arxiv.org/pdf/2601.23141v1 (arXiv 2601.23141v1, 30 Jan 2026 (preprint; venue not stated)) *[M; partial]*
- **Weiss & Shanteau 2003.** Empirical assessment of expertise (Weiss & Shanteau, 2003) — the Cochran–Weiss–Shanteau (CWS) index. http://web.archive.org/web/2010id_/http://www.k-state.edu/psych/cws/pdf/HFPublication03.pdf (authors' CWS project page, archived; page since removed) (Human Factors 45(1):104–116, 2003; doi:10.1518/hfes.45.1.104.27233.) *[A; partial; archived copy]*
- **Wen & Tzerpos 2004.** An effectiveness measure for software clustering algorithms (MoJoFM) (Wen & Tzerpos, 2004). http://www.cs.yorku.ca/~bil/publications/mojofm.pdf (Proc. 12th IEEE International Workshop on Program Comprehension (IWPC), pp. 194–203, 2004; DOI 10.1109/WPC.2004.1311061) *[A; partial]*
- **Weyuker 1988.** "Evaluating software complexity measures" (Weyuker, 1988). IEEE Transactions on Software Engineering; its properties read through Briand et al. 1996 *[—; secondary]*
- **Wieringa & Moralı 2012.** Technical action research as a validation method in information systems design science (Wieringa & Moralı, 2012) — via the first author's RCIS 2012 tutorial slides. https://rcis-conf.com/rcis2012/document/slides/RCIS12_TechnicalActionResearch.pdf (R. J. Wieringa & A. Moralı, DESRIST 2012, LNCS 7286, pp. 220–238, Springer; DOI 10.1007/978-3-642-29863-9_17. Slides: R. Wieringa, "Technical action research", RCIS 2012, Valencia, 16 May 2012.) *[A; full]*
- **Wu et al. 2005.** Comparison of clustering algorithms in the context of software evolution (Wu, Hassan & Holt, 2005). https://www.eecs.yorku.ca/course_archive/2009-10/W/6431/Wu.pdf (copy in a York University course archive) (Proc. 21st IEEE ICSM, pp. 525–535, 2005; DOI 10.1109/ICSM.2005.31) *[M; partial]*
- **Wu et al. 2018.** Software architecture measurement — experiences from a multinational company (Wu, Cai, Kazman, Mo, Liu, Chen, Ge, Liu & Zhang, 2018). https://www.cs.drexel.edu/~yc349/papers/2018/ecsa2018.pdf (author copy) (ECSA 2018, LNCS 11048, pp. 303–319; DOI 10.1007/978-3-030-00761-4_20.) *[R; partial]*
- **Wyrich et al. 2021.** The mind is a powerful place: how showing code comprehensibility metrics influences code understanding (Wyrich, Preikschat, Graziotin & Wagner, 2021). https://arxiv.org/pdf/2012.09590 (ICSE '21 (43rd International Conference on Software Engineering), 12 pp.; arXiv:2012.09590v2 (postprint).) *[X; full]*
- **Wyrich et al. 2023.** 40 years of designing code comprehension experiments: a systematic mapping study (Wyrich, Bogner & Wagner, 2023). https://arxiv.org/pdf/2206.11102 (ACM Computing Surveys (2023); arXiv 2206.11102v2. Page locators follow the preprint's "111:N" numbering.) *[M; partial]*
- **Xia et al. 2024.** Agentless: demystifying LLM-based software engineering agents (Xia, Deng, Dunn & Zhang, 2024). https://arxiv.org/pdf/2407.01489v2 (arXiv:2407.01489v2 (29 Oct 2024); later published at FSE 2025 (not checked here).) *[X; partial]*
- **Xiao et al. 2014.** Design rule spaces: a new form of architecture insight (Xiao, Cai & Kazman, 2014). http://www.cs.drexel.edu/~yfcai/papers/2014/icse2014.pdf (ICSE 2014, pp. 967–977; DOI 10.1145/2568225.2568241.) *[M; partial]*
- **Xiao et al. 2016.** Identifying and quantifying architectural debt (Xiao, Cai, Kazman, Mo & Feng, 2016). https://www.cs.drexel.edu/~yc349/papers/2016/icse2016-ArchDebt.pdf (author copy) (ICSE 2016, pp. 488–498; DOI 10.1145/2884781.2884822.) *[M; partial]*
- **Xu & Wu 2026.** Skill availability and presentation granularity in LLM agents: a controlled SkillsBench study (Xu & Wu, 2026). copy held from an earlier session (arXiv 2605.31408v1, 29 May 2026 (Northern Arizona University; University of Colorado Boulder; no external funding)) *[X; partial]*
- **Xu & Yang 2026.** SWE-Refactor: a repository-level benchmark for real-world LLM-based code refactoring (Xu & Yang, 2026). https://arxiv.org/pdf/2602.03712 (copy held from an earlier session) (arXiv 2602.03712v1, 3 Feb 2026 (Concordia University)) *[X; partial]*
- **Yang et al. 2024.** SWE-agent: agent-computer interfaces enable automated software engineering (Yang, Jimenez, Wettig, Lieret, Yao, Narasimhan & Press, 2024). https://arxiv.org/pdf/2405.15793 (NeurIPS 2024; arXiv 2405.15793) *[X; partial]*
- **Yang et al. 2026.** ExVerus: Verus proof repair via counterexample reasoning (Yang, Sun, Wu, Caridad, Yuan, Yao, Lu & Pei, 2026). copy held from an earlier session (arXiv:2603.25810v2 (30 Mar 2026).) *[R; partial]*
- **Yao et al. 2024.** τ-bench: a benchmark for tool-agent-user interaction in real-world domains (Yao, Shinn, Razavi & Narasimhan, 2024). https://arxiv.org/pdf/2406.12045v1 (arXiv:2406.12045v1 (17 Jun 2024), Sierra; later ICLR 2025 (not checked).) *[X; partial]*
- **Ye et al. 2026.** VERINA: benchmarking verifiable code generation (Ye, Yan, He, Kasriel, Yang & Song, 2026). https://arxiv.org/pdf/2505.23135 (ICLR 2026 (per the arXiv header); arXiv:2505.23135) *[X; partial]*
- **Yu et al. 2024.** CoderEval: a benchmark of pragmatic code generation with generative pre-trained models (Yu, Shen, Ran, Zhang, Zhang, Ma, Liang, Li, Wang & Xie, 2024). https://arxiv.org/pdf/2302.00288 (ICSE 2024, Lisbon; arXiv 2302.00288v3, 23 Feb 2024 (Peking University and Huawei Cloud)) *[M; partial]*
- **Yu et al. 2025.** UTBoost: rigorous evaluation of coding agents on SWE-Bench (Yu, Zhu, He & Kang, 2025). https://arxiv.org/pdf/2506.09289v1 (ACL 2025 (per a cited source's reference list); arXiv:2506.09289v1 (10 Jun 2025).) *[X; partial]*
- **Zhang et al. 2025.** SWE-bench goes live! (Zhang, He, Zhang, … Rajmohan & Zhang, 2025). https://arxiv.org/pdf/2505.23419v2 (arXiv:2505.23419v2 (1 Jun 2025), Microsoft; later versions and venue not checked.) *[X; partial]*
- **Zhao et al. 2024.** Commit0: library generation from scratch (Zhao, Jiang, Lee, Chiu, Cardie, Gallé & Rush, 2024). https://arxiv.org/pdf/2412.01769 (arXiv 2412.01769v1, 2 Dec 2024 (Cornell University; Cohere). Later ICLR 2025 venue not verified's target list — not verified here.) *[X; partial]*
- **Zheng et al. 2023.** Judging LLM-as-a-judge with MT-Bench and Chatbot Arena (Zheng, Chiang, Sheng, … Gonzalez & Stoica, 2023). https://arxiv.org/pdf/2306.05685v4 (NeurIPS 2023, Datasets and Benchmarks track; arXiv:2306.05685v4 (24 Dec 2023).) *[X; partial]*
- **Zheng et al. 2024.** Cheating automatic LLM benchmarks: null models achieve high win rates (Zheng, Pang, Du, Liu, Jiang & Lin, 2024/2025). https://arxiv.org/pdf/2410.07137v2 (ICLR 2025; arXiv:2410.07137v2 (2 Mar 2025); Sea AI Lab and Singapore Management University; code at github.com/sail-sg/Cheating-LLM-Benchmarks.) *[X; partial]*
- **Zhong et al. 2025.** ImpossibleBench: measuring LLMs' propensity of exploiting test cases (Zhong, Raghunathan & Carlini, 2025). https://arxiv.org/pdf/2510.20270v1 (arXiv:2510.20270v1 (23 Oct 2025), preprint under review; CMU and Anthropic; code at github.com/safety-research/impossiblebench.) *[X; partial]*
- **Zhou et al. 2023.** Mariposa: measuring SMT instability in automated program verification (Zhou, Bosamiya, Takashima, Li, Heule & Parno, 2023). copy held from an earlier session (Formal Methods in Computer-Aided Design (FMCAD) 2023, open-access proceedings (DOI not captured in the held text)) *[X; partial]*
- **Zhu et al. 2025.** Establishing best practices for building rigorous agentic benchmarks (the Agentic Benchmark Checklist, ABC) (Zhu, Jin, Pruksachatkun, … Liang & Kang, 2025). https://arxiv.org/pdf/2507.02825v5 (arXiv:2507.02825v5 (7 Aug 2025), preprint; code at github.com/uiuc-kang-lab/agentic-benchmarks.) *[X; partial]*
- **Zhuang & Hadfield-Menell 2020.** Consequences of misaligned AI (Zhuang & Hadfield-Menell, 2020). https://arxiv.org/pdf/2102.03896 (NeurIPS 2020 (34th Conference on Neural Information Processing Systems); text read: arXiv:2102.03896v1, 7 Feb 2021.) *[T; partial]*
- **Zimmermann et al. 2005.** Mining version histories to guide software changes (Zimmermann, Weißgerber, Diehl & Zeller, 2005). https://thomas-zimmermann.com/publications/files/zimmermann-tse-2005.pdf (IEEE TSE 31(6):429–445, 2005; DOI 10.1109/TSE.2005.72.) *[M; partial]*
- **Zuse 1997.** Reply to "Property-based software engineering measurement" (Zuse, 1997), with Poels & Dedene's comments and Briand, Morasca & Basili's response (1997). https://www.sdml.cs.kent.edu/library/Zuse97.pdf ; https://www.sdml.cs.kent.edu/library/Poels97.pdf ; https://www.sdml.cs.kent.edu/library/Briand97c.pdf (Kent State SDML lab library) (Zuse, IEEE TSE 23(8):533, August 1997. Poels & Dedene, "Comments on 'Property-based software engineering measurement: refining the additivity properties'", IEEE TSE 23(3):190–195, March 1997 (DOI 10.1109/32.585508). Briand, Morasca & Basili, "Response to: Comments on …", IEEE TSE 23(3):196–197, March 1997 (DOI 10.1109/TSE.1997.585509).) *[T; full]*
