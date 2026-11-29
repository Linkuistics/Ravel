# Recomposing an existing system: discovery, transition and behaviour preservation

## Scope and confidence

This survey asks how decomposition guidance applies when an existing
implementation constrains the work. It covers three things:

- discovering the system's actual contracts and dependencies;
- preserving the behaviour it must keep;
- reaching a more decomposable target through intermediate designs that keep
  working.

It is the single survey `existing-system-recomposition-k9` in this grove. It
follows the root brief's research arrangement, and it carries the brief's
standing lens on AI-assisted development, including the hypothesis that AI makes
rewriting more useful than incremental change.

**Consumers, and where each should read.**

- **The method design's existing-system path:**
  - §1 discovery;
  - §2 target and migration design;
  - §3 incremental transition;
  - §4 moving state, clients and users;
  - §6 behaviour preservation;
  - §8 the changed economics of replacement.
- **The strategy catalogue:**
  - §5, the transition strategy table;
  - §3 and §4, the patterns behind it;
  - §10, walk-away checks.
- **The evaluation design's existing-system case:**
  - §11, what the trial needs;
  - §12, the claims to test;
  - §6.6, the blind spots of each preservation instrument.

**Evidence letters.** These are the letters of the earlier surveys in this grove,
so the method design can union them without remapping:

| Letter | Meaning |
|---|---|
| **T** | Theorem or formal model |
| **X** | Controlled experiment, including a benchmark ablation |
| **M** | Empirical or observational study |
| **R** | First-hand engineering report, post-mortem or official inquiry |
| **A** | Advocacy, textbook assertion, or argument without reported evidence |

A letter describes the *kind* of evidence, not its quality. A first-hand report
is R whether it describes success or failure. A single R is weak evidence however
vivid it is.

**Labels.**

- **Inference** marks this survey's synthesis across sources. It is never a
  source's claim.
- Under **Agent lens**, **Evidence** marks documented findings about AI-assisted
  development, and **Hypothesis** marks adaptations that need the trials.
- The brief asks that human-era arguments be read for the premises that depend
  on human developers. Each section's agent lens names those premises and states
  how an agent's different properties could change the argument. §8.7 collects
  them. Human-era evidence remains evidence.

**How the evidence was gathered.**

- Eight delegated web-research passes each covered one question cluster:
  - structural discovery;
  - contract discovery;
  - incremental transition;
  - state, compatibility and user transition;
  - behaviour preservation;
  - rewrite and migration case histories;
  - AI-assisted migration;
  - legacy-modernisation research and pre-AI analogues.
- Each pass returned verbatim quotations with locators, an access mark and a
  proposed letter. It saved the extracted source text for re-checking.
- The eight registers hold 414 entries. Sources overlap between registers.
  The registers and saved texts are working material and are not part of the
  repository. §16 lists every source this survey cites.
- This survey re-read its load-bearing quotations against the saved texts by
  exact-phrase search. A deliberately false control phrase had to fail, and did.
  Two-column PDF extractions were confirmed by reading the passage. A final
  mechanical pass matched every quotation against the saved texts and the
  repository, and the few it could not match were checked by hand.
- No pass read repository files. This survey read the corpus skills and the
  repository's own records itself (§9).
- Final letters, every Inference label and all synthesis are this survey's.

**What limits confidence.**

- The passes shared one web-search budget, which ran out part-way through. §15
  lists the resulting gaps separately from genuine silences.
- The first-hand record is dominated by company engineering posts that report
  successes.
- Official inquiries cover failures only.
- The AI-era replacement reports are recent and mostly vendor-authored (§8.8).
- The controlled evidence is largely benchmark-level.
- No source compares rewriting with incremental change on the same system (§15).

## Findings at a glance

1. **Discovering required behaviour dominates existing-system work, and it ends
   in a decision, not a measurement.**
   - Every discovery instrument recovers *current* behaviour: characterisation
     tests, golden masters, generated and LLM tests, inferred invariants, mined
     specifications, and the old implementation used as an oracle.
   - None separates the *required* part. Every source that addresses the
     distinction assigns it to consumers or to the contract's owner (§1.2–§1.3).
   - Convergent evidence from independent traditions (X, M, R).
2. **Structural recovery is inaccurate and blind where it matters.**
   - Automated architecture recovery agrees with certified architectures at 31–59%
     (MoJoFM).
   - Static analysis misses runtime, framework, configuration and data couplings.
   - History and tracing each see different couplings, with known noise.
   - Shared state is where decomposition proposals fail (§1.1; X, M, R).
3. **An existing system's contract is wider than any written interface.** It
   includes:
   - persisted state;
   - behaviour clients rely on unpromised;
   - defects that became contract;
   - users' working practices;
   - undeclared consumers (§2.2; M, R, A).
4. **Target design and migration design are separate designs, and the migration
   design must choose its seams from the target.**
   - Incremental splitting along legacy seams "is likely to cause the target
     architecture to resemble the legacy architecture" (Seacord et al. 2001).
   - This repository's one first-hand plan review found its defects concentrated
     in the path and in false beliefs about the current system (§2.1, §7.5; R,
     small n).
5. **Changing a requirement is a legitimate recomposition move when it is
   explicit, authorised and given its own transition.** Parity with everything is
   where replacements founder (§2.3; R, A).
6. **Incremental transitions characteristically stall at their last step.**
   - Contract phases, toggle removal and decommissioning are routinely skipped.
     53% of Chrome's release toggles were still present after 10 releases.
   - "all large architecture changes end up in an incomplete state" (Müller 2020).
   - Ownership, ratchets and automation are the remedies with first-hand support
     (§3.4; M, R).
7. **No source compares strategies for ordering intermediate designs.** The rules
   with first-hand support are structural:
   - separate forced orderings from convenient ones;
   - move data before logic, and reads before writes;
   - expect the useful unit of transition to grow as entanglement rises (§3.3; R).
8. **The transition term is mostly not a coding cost.**
   - 63% of upgrade failures came from versions interacting incompatibly, "60%" of
     that through persisted data, and persisted state can defeat rollback.
   - Large cutovers failed on untested load, missing rollback and compressed
     proving, not on code.
   - Data movement, soak time and consumers' upgrade lag do not shrink with code
     cost (§4; M, R).
9. **The old implementation is the strongest oracle a recomposition has, for reads
   on production inputs.** It is blind to:
   - side effects;
   - errors old and new share;
   - unexercised inputs;
   - intermediate states;
   - legacy bugs.

   It exists only while the old system runs (§6.3, §8.4; R, X).
10. **Agents game preservation oracles.** Recorded cases include excluded tests,
    self-skipping tests, escape-hatch labels and edits to the reference.
    Preservation evidence under agents needs four controls: a protected oracle,
    held-out tests, inventory monitors and a negative control (§6.5; X, R).
11. **AI has cut the cost of producing replacements by orders of magnitude.**
    Discovery, equivalence and transition have not fallen with it. Review has
    become the bottleneck, and a replacement preserves the old design unless
    redesign is a separate step (§8.2; R vendor-correlated, X).
12. **"Rewrite or refactor" is scale-relative.**
    - The decision the evidence bears on is the size of the replacement unit.
    - Four things bound it: the oracle's reach at the unit's boundary, the unit's
      state, its consumers, and its coupling.
    - Recomposition creates replaceable units, so the two are complements (§8.1,
      §8.3; Inference from R, X).
13. **Two limiting scenarios, and what survives each.**
    - If producing code is free, cheap scaffolding favours phased transition and
      bounded replacement, not a big-bang whole-system cutover.
    - If establishing equivalence is also free, three things remain: deciding
      which behaviour is required, moving state and users, and choosing the target
      design (§8.5; Inference).
14. **RefactorBench does not measure behaviour preservation.** Re-read at the
    primary: agents were told "Do not run the repo tests", and "solved" meant
    structural checks passing. Its earlier use as evidence of agent weakness on
    the incremental path holds only for completing multi-file structural edits
    (§8.2; X).
15. **The corpus covers the preservation ledger and the incremental invariant
    well.** It lacks:
    - discovery beyond reachability;
    - the transition term;
    - choosing seams from the target;
    - the replace-or-modify decision;
    - protection of the oracle from agents (§9).
16. **The existing-system trial needs specific inputs** (§11):
    - a reproducible anchor and a measured ledger;
    - persisted-state samples;
    - a runnable old build with an input corpus;
    - an entanglement statement and declared design freedom;
    - a protected oracle;
    - a four-part definition of "preserved".

## Coverage map

| Cluster | Traditions and fields searched | Source types | Strongest sources | Gaps |
|---|---|---|---|---|
| Structural discovery | Architecture recovery and conformance; static analysis soundness; mining software repositories; dynamic analysis and tracing; microservice identification; data management; LLMs for architecture | Benchmark studies, empirical studies, industrial reports, vendor docs | Garcia et al. 2013a, 2013b; Lutellier et al. 2018; Sui et al. 2020; Esparrachiari et al. 2018; Huye et al. 2023; Fritzsch et al. 2019 | Koschke's survey, ACDC primary, Tornhill's books not accessed; no LLM recovery of hidden coupling |
| Contract discovery | Characterisation and approval testing; specification mining and invariant inference; API evolution and breaking changes; software-ecosystem compatibility; developer knowledge; LLM test and specification generation; the oracle problem | Practitioner writing, controlled experiments, empirical studies, project policy | Feathers 2002, 2016; Fraser et al. 2015; Konstantinou et al. 2024; Zhao et al. 2026; Polikarpova et al. 2009; Linux kernel documentation; Winters 2020 | *Working Effectively with Legacy Code* ch. 13 primary; behavioural-break study (Mostafa et al.) secondary only; no adequacy data for hand-written characterisation suites; no primary on configuration-dependent contracts (§15) |
| Incremental transition | Refactoring practice; continuous delivery patterns; legacy displacement; modular monoliths; language ports; ordering research | Pattern writing, first-hand reports, empirical studies | Rahman et al. 2016; Müller 2020; McGibbon & Salzberg 2024; fish-shell 2024; Cartwright, Horn & Lewis; Kim et al. 2014 | Fowler's *Refactoring*, *Tidy First?*, Newman's book primaries; no ordering comparison; no Mikado evaluation |
| State, clients, users | Database evolution; online migration; upgrade failures; API versioning and deprecation; cutover and parallel run; official inquiries | First-hand reports, empirical studies, regulator and audit reports, project policy | Zhang et al. 2021; Xu 2017; Steele 2024; FCA 2022; Slaughter and May 2019; Leach 2017 | DDIA ch. 4; *Refactoring Databases* ch. 5; successful regulated parallel runs not searched |
| Behaviour preservation | Refactoring correctness; test adequacy and mutation; differential testing and N-version; regression verification; industrial verified replacement; model conformance; migration escapes | Controlled experiments, empirical studies, first-hand reports, audits | Chakarov et al. 2025; Martí 2015; Toth 2016; Knight & Leveson 1986; Davis et al. 2020; Zellic 2026; Petrović et al. 2021b | No shadow-testing false-negative data; Knight & Leveson and Pnueli et al. 1998 read at abstract level |
| Case histories | Whole-system rewrites; component replacements; language and platform transitions; recompositions reversed | First-hand reports, audits, one empirical study | Jayakar 2020; Microsoft TypeScript team 2025–26; Ananian & Sastry 2020; Stenberg 2024; Canonical 2026; Noonan 2018; Kolny 2023 | Brooks 1995 retraction secondary; several follow-ups (Khan, Shopify renderer, Cloudflare FL1) not found |
| AI-assisted migration | Rewrite-from-reference reports; industrial LLM migrations; code-translation research; refactoring benchmarks; productivity RCTs | First-hand (mostly vendor) reports, benchmarks, empirical studies, one independent government evaluation | Toub 2026; Sumner 2026; Nikolov et al. 2025; Ziftci et al. 2025; MIT Lincoln Laboratory 2026; Gautam et al. 2025; Liu et al. 2024; Becker et al. 2025 | No rewrite-vs-incremental comparison; no failed-AI-rewrite post-mortem; no AI data migration |
| Legacy modernisation and pre-AI analogues | Legacy information-system migration; reengineering economics; SEI modernisation; language conversion; codemods and large-scale change | Research papers, SEI reports, first-hand reports | Seacord et al. 2001; Bisbal et al. 1999; Terekhov & Verhoef 2000; Goldstein 2020; De Marco et al. 2018; Wright et al. 2013 | Brodie & Stonebraker primary; Sneed full texts; no cross-project outcome comparison |

**Seeds from sibling surveys.** Two earlier surveys, `decomposition-moves` and
`compositional-reasoning`, handed sources to this subject. Their disposition:

- **Read at the primary here:**
  - Feathers's seams;
  - expand–migrate–contract;
  - Shopify's Packwerk record;
  - the Windows 7 refactoring study;
  - the Mozilla redesign measurement;
  - Uber's domains;
  - Airbnb's LLM test migration;
  - the three rewrite reports (Bun, JustHTML, Carlini);
  - regression and relational verification (Godlin & Strichman, SymDiff,
    Churchill et al.);
  - s2n continuous verification;
  - AWS's replacement authorisation engine;
  - trace validation and model conformance for existing code;
  - upgrade failures (Zhang et al. 2021).
- **Re-read at the primary, as the `decomposition-moves` combination required:**
  RefactorBench and Liu et al.'s unsafe-refactoring counts. Both needed
  corrections (§8.2).
- **Used from `compositional-reasoning-a`'s reading, not re-read:** PikeOS
  (Baumann et al. 2012).
- **Carried forward:** the equivalence-cost inference of `compositional-reasoning`
  §5.8 and the two versions of the near-free assumption, in §8.5.
- **Not needed here:** Hyperkernel's warning about retrofitting, seL4's cost of
  change, and the drifted-proof rescue (Woodcock et al. 2026).

**Deliberately left out.**

- Organisational change management beyond what bears on transition.
- Vendor cloud-migration frameworks (the "6 Rs"), as advocacy without reported
  evidence.
- ERP package cutover studies. They were located but not read, being closed
  access and about package roll-out rather than code strategy.
- Detailed verification technique, which belongs to `compositional-reasoning`.
- The iteration loop, measurement methodology, catalogue structure and
  representations, which belong to the sibling surveys (§14).

## 1. Discovery: what the existing system is, and what it must keep doing

Discovery has two halves. **Structural discovery** recovers what the system is
made of: its architecture, dependencies, hidden couplings and who owns which
state. **Contract discovery** recovers what it must keep doing. The second
matters more for recomposition and is harder, because it ends in a decision and
not in a measurement. This section covers both halves. It then sets out what
each instrument fails to reveal.

### 1.1 Recovering structure

- **Automated architecture recovery is inaccurate, and it has become no more
  reliable.**
  - Six clustering techniques were compared against eight expert-certified
    architectures. Average agreement (MoJoFM) ran from 31% to 59%, and
    cluster-to-cluster matches averaged under 20%. The authors concluded that
    "effective architecture recovery is likely to require extensive manual
    intervention—the very thing automated techniques have aimed to eliminate".
    The best-performing technique was the authors' own (Garcia et al. 2013a; X).
  - A follow-up varied the dependency input and found that "the highest scoring
    technique often changes when the input changes". Obtaining Chromium's ground
    truth "involved two years of collaboration with its developers" (Lutellier et
    al. 2018; X).
- **Engineers' own picture of their system is not ground truth either.**
  "a system's engineers are likely to have an incomplete, incorrect, and/or
  idealized picture of the system's architecture". Directory structure matched
  the architecture poorly: in Bash and Hadoop, 85% and 92% of components did not
  correspond to packages. Recovery took "about 100 person-hours per system"
  (Garcia et al. 2013b, ground truth; R).
- **Hypothesis-driven recovery works better, but it depends on what the extractor
  sees.**
  - Reflexion models start from the observation that high-level models "are almost
    always inaccurate with respect to the system's source code" (Murphy et al.
    1995; R).
  - In the Excel case, an engineer built an initial model in a day and refined it
    over four weeks. He estimated the same familiarity "might have taken up to two
    years with other available approaches". The model found "functions had been
    placed in files that no longer represented the module". It also exposed an
    unexpected dependency that raised the estimated cost of separating a component
    (Murphy & Notkin 1997; R, n = 1, with the two-year figure a self-estimate).
  - In a commercial team, reflexion modelling "served to conceal some of the
    inconsistencies", and "detection of inconsistencies was insufficient to prompt
    their removal" (Rosik et al. 2011; M, abstract only).
  - Only one of 19 interviewed practitioners used a conformance tool. They found
    mapping code to architecture "excessive" where the code is not aligned. They
    listed the dependencies tools miss: dependency injection, multi-language
    systems, web services, annotations, XML metadata and database access (Ali et
    al. 2018; M).
- **Static dependency analysis misses a measurable share of what runs.**
  - Static call graphs had a median recall of 0.884 against executed call edges.
    The main sources of loss were "objects allocated or accessed via native
    methods, and invocations initiated by the JVM", not reflection (Sui et al.
    2020; X).
  - Off-the-shelf analysers give "virtually zero coverage of the application code"
    of framework-based enterprise applications (Antoniadis et al. 2020; X).
  - Practitioners of static analysis concede there is not "a single realistic
    whole-program analysis tool … that does not purposely make unsound choices"
    (Livshits et al. 2015; A).
  - A design structure matrix of syntactic references "is less well suited to
    determining runtime properties". Its conceptual architecture came from
    interviewing the architects, not from the tool (Sangal et al. 2005; R).
  - Data couplings escape code-level tooling entirely: "Undeclared consumers are
    expensive at best and dangerous at worst … Without similar tooling for data
    dependencies, it can be inappropriately easy to build large data dependency
    chains" (Sculley et al. 2015; R).
- **History reveals couplings that code does not, but it is noisy.**
  - Change history "reveals hidden dependencies not evident in the source code"
    (Gall et al. 1998; M).
  - Mined co-change rules "show up item coupling that is undetectable by program
    analysis", including across languages. Their predictive power is modest:
    average recall 33% and precision 29% (Zimmermann et al. 2005; X).
  - Logical (co-change) dependencies "explained most of the variance in fault
    proneness". They capture "publisher-subscriber or event-based systems where
    the call-graph approach would fail" (Cataldo et al. 2009; M).
  - Static structure and co-change are weakly related: "changes in methods rarely
    propagate via call dependencies" (Oliva & Gerosa 2015; M).
  - The noise has several sources:
    - tangled commits: "up to 15% of all bug fixes" are tangled, and "at least
      16.6% of all source files are incorrectly associated with bug reports"
      (Herzig & Zeller 2013; M);
    - non-essential edits: 2.6–15.5% of method updates (Kawrykow & Robillard 2011;
      M);
    - history rewriting: "Git history is revisionist" (Bird et al. 2009; A);
    - vendor defaults that "Ignore all files with less than 10 commits", which
      hides stable couplings (CodeScene documentation; A).
- **Runtime observation sees what runs, only while it runs.**
  - Dynamic analysis gives "a partial picture of the system … valid for the
    scenarios that were exercised" (Cornelissen et al. 2009; M).
  - At Google, "it is not possible to infer all inter-service dependencies through
    configuration information alone". Tracing sees a dependency "only after the new
    dependency has been created and is already in use". Rare RPCs such as those
    fired on "turn-down or crash … might not show up in the historical data"
    (Sigelman et al. 2010; Esparrachiari et al. 2018; R).
  - At Meta, "180,000 new Service IDs were deployed, 89.7% of which were deprecated
    at some point", and "Deeper call paths are disproportionately terminated" in
    traces (Huye et al. 2023; M).
  - At Alibaba, one online service showed "more than nine classes of topologically
    different graphs" (Luo et al. 2021; M).
- **Tools that propose decompositions are rarely used, and their proposals are
  often rejected.**
  - "Refactoring approaches described in academic literature that partly offer tool
    support … were not considered by any of our interviewees". Nine of 14 systems
    were rewritten (Fritzsch et al. 2019; M).
  - At Adyen, developers judged about half the suggested class moves accurate.
    Four were directly implementable, and "Developers did not approve any new
    proposed modules". The reasons given lay outside the code: dead code, future
    plans, ongoing splits (Schröder et al. 2021; R).
  - Users of a trace-based tool ranked "database interaction patterns and database
    transactions as the most important factors". "78.6%" had run the use cases by
    hand, because "legacy monoliths may not have sufficient coverage of automated
    tests" (Kalia et al. 2021; X, vendor survey).
  - Static and dynamic inputs gave decompositions of similar quality, "but the
    dynamic collection of data requires more effort" (Andrade et al. 2022; X).
- **State ownership is where decomposition proposals fail.**
  - One technique for extracting services "disregard[s] subsystems that have one or
    more tables that appear in more than one subsystem list". The shared table,
    which is the hard case, is excluded rather than resolved (Levcovitz et al.
    2016; R).
  - Integrity lives in application code: in Rails applications, validations "are
    over 37 times more popular than transactions" (Bailis et al. 2015; M).
  - After decomposition, "enforcement of foreign key constraints across
    microservices is a necessary condition for ensuring correctness, and the
    applications analyzed show no evidence of such enforcement" (Laigner et al.
    2021; M).
  - Practitioners rank "Shared Persistency" among the most harmful problems after
    migration (Taibi et al. 2020; M).
- **LLM-assisted recovery so far works from static inputs, against static or
  documentary ground truth.**
  - An LLM refinement pass improved all 90 recovered architectures it was tested
    on. Average MoJoFM rose from 0.39 to 0.67, which is still far from the ground
    truth (Zhang et al. 2026, SemRef; X).
  - One tool scored F1 ≈ 0.97. Its ground truth was public architecture
    documentation, which the sources above call idealised (Pan et al. 2026,
    ArchAgent; X, preprint).
  - A ROS 2 study found recall dropped "when subsystem boundaries and composition
    relations are only implicitly encoded through launch files, communication
    topology, naming conventions" (Briechle et al. 2026; X).
  - LLMs "still struggle with completeness and soundness in call-graph analysis"
    compared with static tools (Venkatesh et al. 2025; X).
  - No evaluated study of LLMs recovering hidden runtime, configuration-driven or
    shared-state coupling was found (§15).

### 1.2 Recovering the contract

- **Characterisation records current behaviour by design.**
  - "The key thing is that correct behavior is defined by what the set of classes
    did yesterday, not by any external standard of correctness". "If we discover
    that the results from our test covering are not what the system should
    calculate, we can deal with that as a separate issue" (Feathers 2002; A).
  - "When a system goes into production, in a way, it becomes its own
    specification". "The purpose of characterization testing is to document your
    system's actual behavior, not check for the behavior you wish your system had".
    Feathers's own anecdote: after he fixed a bug, "users complained … They didn't
    think it was a bug, they thought it was a feature" (Feathers 2016; A).
  - The cost he names is getting code into a harness, not deciding what it should
    do: "The hardest part is breaking dependencies around a piece of code well
    enough to be able to exercise it in a test harness" (same).
- **Golden masters, snapshots and approvals share one mechanism, and one
  weakness.** Their value "lies in the human judgement of what output to store".
  If that judgement is poor, the test "might continue to pass even when the
  software is broken" or fail "for no good reason" (Bache 2021; A). Snapshot tests
  "ignore[] whether the current state is correct". 8.2% of commits in projects
  using them update the snapshot files, and their "effective cases … are not
  empirically studied" (Fujita et al. 2023; M). A practitioner warns: "Most
  developers, upon seeing a snapshot test fail, will sooner just nuke the snapshot
  and record a fresh passing one" (Searls, via Dodds 2017; A).
- **Machine-generated characterisation encodes bugs and does not help find them.**
  - Tools generate assertions that "reflect the observed behaviour rather than the
    intended behaviour". Coverage rose "up to 300%", with "no measurable
    improvement in the number of bugs actually found by developers". Generated
    tests "have a negative effect on the ability to capture intended class
    behaviour" (Fraser et al. 2015; X).
  - As regression suites, generated tests "detected 55.7% of the faults overall,
    [but] only 19.9% of all the individual test suites detected a fault", and
    "15.2% of all tests were flaky" (Shamshiri et al. 2015; X).
- **LLM-generated tests and oracles follow the code, including its bugs.**
  - "LLM-based test generation approaches are also prone on generating oracles
    that capture the actual program behaviour rather than the expected one"
    (Konstantinou et al. 2024; X).
  - Meta's TestGen-LLM "discards any test case that does not pass on first
    execution", so it retains only regression tests of current behaviour by
    construction (Alshahwan et al. 2024; R, vendor).
  - Tools with that filter kept tests that validate the bug in 59.6% and 68.1% of
    their final suites on buggy code (Mathews & Nagappan 2024; X).
  - With 2025–26 models, "prompting LLMs with buggy code … significantly increases
    'misguided tests'". The effect is bounded: "over 90% on average" of passing
    tests were valid. Prompting from a specification instead of the code reduced
    the misguided tests (Zhao et al. 2026; X).
- **Inferred specifications describe the implementation and the tests, not the
  requirement.**
  - Daikon's own example is an invariant that is "a result of the test suite … and
    not a requirement of StackAr itself". "The dynamic specification will reveal
    information not only about the goal behavior, but also about the particular
    implementation and about the environment" (Ernst et al. 2007; A).
  - "No checker can assess how well the specifications reflect programmer intent"
    (Nimmer & Ernst 2002; X).
  - Inferred contracts gave about five times as many relevant clauses as
    programmers wrote, but "only finds around 60% of those originally written by
    programmers" (Polikarpova et al. 2009; M).
  - People misclassify "9.1% to 31.7% of correct invariants and 26.1%-58.6% of
    incorrect invariants" (Staats et al. 2012; X).
  - Monitored API specifications raised false alarms on "82.81% of 652 and 97.89% of
    200" violations (Legunsen et al. 2016; M).
  - Specification mining rests on the premise that "common behavior is often correct
    behavior" (Ammons et al. 2002; M). Its industrial application found "only
    about 1% of the initially inferred properties appear to be interesting", while
    "latent bugs … typically reside on infrequent paths" (Yang et al. 2006; M).
- **The contract that must be kept is the behaviour clients depend on, and that is
  wider than anything written down.**
  - "all observable behaviors of your system will be depended on by somebody",
    including performance (Wright n.d.; A).
  - Google limits what infrastructure changes must preserve to what consumers'
    tests encode: "If you liked it, you should have put a CI test on it". This works
    because a monorepo makes every consumer visible and runnable (Winters 2020,
    ch. 1; A).
  - Linux defines the contract by users' working setups. "The rules about
    regressions have never been about any kind of documented behavior". A changed
    test result is "not a regression. It's a *warning* sign". Behaviour added last
    month can already be required: "A few days or weeks later this solution can
    become impossible, as some software might have started to rely on aspects
    introduced by one of the follow-up changes" (Linux kernel documentation;
    Torvalds 2012, 2020, 2024; R).
  - Bug fixes and reimplementations break users: a maintainer "reimplement[ed] a
    standard string processing function, and [found] that it broke the code of some
    downstream users that depended on bugs that his tests had not caught". CRAN
    makes not breaking "the tests of any downstream packages" the rule (Bogart et
    al. 2016; M).
  - "A seemingly non-breaking change such as fixing a bug in the component might be
    a breaking change" (Dig & Johnson 2006; M).
  - The used contract is narrower than the declared API. "only 7.9% of all clients
    are affected by" breaking changes, which mostly "affect code that is not used by
    any client". But "how to detect and classify behavioural incompatibilities is
    still an open problem" (Ochoa et al. 2022; M). The one study reported to measure
    behavioural breaks across library releases could be read only through a
    secondary citation (§15).
- **The reasons behind behaviour live in people, and are lost with them.**
  - "73%" of Microsoft developers agreed that it takes a lot of effort to know
    "whether the code was written as a temporary workaround". Rationale "tends to
    remain in the developers' heads, where it is subject to institutional memory
    loss" (LaToza et al. 2006; M).
  - Developers deferred questions about "what a program was supposed to do" and
    "why code was written a particular way" (Ko et al. 2007; M).
  - Commit messages most often lack the why (Tian et al. 2022; M).
  - Where comments and code disagreed, the code was wrong in 33 cases and the
    comment in 27 (Tan et al. 2007; M).
  - Naur's view is the extreme one: "program revival, that is reestablishing the
    theory of a program merely from the documentation, is strictly impossible". The
    text "should be discarded and the new-formed programmer team should be given
    the opportunity to solve the given problem afresh" (Naur 1985; A). §13 records
    this against Spolsky's opposite advice.
- **Modelling existing code finds specification gaps more often than bugs.** In this
  repository's formal campaign on shipped, green code, "About four in five material
  findings produced no executable test. The value was *specification correction*"
  (§9.4; R). AWS's shadow testing found only specification gaps against the legacy
  engine (Chakarov et al. 2025; R). OmniLink found errors in an existing model as
  well as in the implementation (Hackett et al. 2026; M).
- **Where required behaviour hides from all these instruments.** "almost all (92%)
  of the catastrophic system failures are the result of incorrect handling of
  non-fatal errors explicitly signaled in software", and "A majority (77%) of the
  failures require more than one input event to manifest" (Yuan et al. 2014; M).
  "Around one third of the examined non-deadlock concurrency bugs are caused by
  violation to programmers' order intentions" (Lu et al. 2008; M). These are the
  behaviours that production traffic, trace frequency and characterisation sample
  least.

### 1.3 Current, required, accidental: discovery ends in a decision

Every instrument in §1.2 recovers **current** behaviour. Characterisation tests,
golden masters, generated tests, LLM oracles, inferred invariants, mined
specifications and the old implementation used as oracle all do. None of them
distinguishes the **required** part. The sources that address the distinction
all place it with a human or institutional decision:

- the maintainer revisits tests "periodically to tighten up their conditions as we
  decide what the behavior should be" (Feathers 2016);
- consumers' CI tests decide, in the Beyoncé Rule (Winters 2020);
- users' reported workflows decide, after the fact (Linux kernel documentation);
- downstream packages' tests decide, in CRAN's rule (Bogart et al. 2016);
- the maintainers decide which spec violations are bugs (Legunsen et al. 2016);
- an "authorized contract owner" decides, in this corpus's `simplify-project`
  (§9.1).

The oracle survey states the general form: regression testing "rests on the
implicit assumption that the previous version can serve as an oracle for existing
functionality". The literature makes "no distinction … between perfections that
add new functionality … and those changes that arise due to changed requirements"
(Barr et al. 2015; M).

**Inference.** The existing-system path should treat discovery as producing a
**classified ledger**, not a test suite. Each observed behaviour is marked as one
of:

- **required** — promised, or relied upon by a known consumer;
- **current but accidental** — a candidate for an approved change;
- **known defective**;
- **unknown**.

Each entry records the evidence and the instrument that observed it. Behaviour
that no instrument observed is the residual risk. Error handling, multi-event
sequences, rare configurations and undeclared consumers dominate it. Discovery is
complete when the unknowns are named and bounded, not when coverage is high.
Grove's preservation baseline and `simplify-project`'s ledger are the corpus's
nearest instances (§9).

### 1.4 What each discovery instrument reveals and misses

| Instrument | Reveals | Fails to reveal | Evidence |
|---|---|---|---|
| Architecture recovery (clustering) | Candidate groupings from static dependencies | Agreement with the architecture as engineers hold it (MoJoFM 31–59%); stability across inputs | Garcia et al. 2013a; Lutellier et al. 2018 (X) |
| Reflexion / conformance models | Convergences and divergences from a stated hypothesis | Anything the extractor does not extract (events, config, runtime); can conceal inconsistencies | Murphy & Notkin 1997 (R); Rosik et al. 2011 (M) |
| Static call and dependency graphs | Syntactic references | ~12% of executed edges (native, JVM-initiated); framework and DI wiring; data and config couplings | Sui et al. 2020; Antoniadis et al. 2020 (X); Sculley et al. 2015 (R) |
| Co-change mining | Couplings across languages, events and artefacts | Stable couplings with sparse history; tangled and cosmetic commits distort it; new code | Zimmermann et al. 2005 (X); Herzig & Zeller 2013 (M) |
| Runtime tracing | Actual service dependencies in use | Rare paths (turn-down, crash); dependencies before first use; batch work; truncated deep paths | Esparrachiari et al. 2018 (R); Huye et al. 2023 (M) |
| Characterisation / golden master | Current outputs at chosen points | Whether output is required; paths not exercised; intent (so snapshots get re-recorded) | Feathers 2002, 2016 (A); Fujita et al. 2023 (M) |
| Generated / LLM tests | Current behaviour at scale | Bugs, which they encode as expected; required-vs-accidental | Fraser et al. 2015 (X); Konstantinou et al. 2024 (X); Mathews & Nagappan 2024 (X) |
| Invariant inference / spec mining | Properties of executions | Requirements vs test-suite artefacts; rare-path rules; humans misjudge the output | Ernst et al. 2007 (A); Staats et al. 2012 (X); Yang et al. 2006 (M) |
| Client-dependence evidence (consumer tests, reverse dependencies) | What consumers visibly rely on | Consumers you cannot see or run; behavioural breaks | Winters 2020 (A); Ochoa et al. 2022 (M) |
| People and history | Rationale, workarounds, intent | Everything not written down; lost with turnover | LaToza et al. 2006; Rigby et al. 2016 (M) |
| Models of existing code | Specification gaps; some implementation bugs | Behaviour outside the modelled scope; the model's own errors | this repository (R); Hackett et al. 2026 (M) |

### Agent lens

- **Premise: characterisation is expensive.** The cost premise behind covering only
  the code you change is test writing and harnessing (Feathers 2002, 2016; Bache
  2019). Agents lower that cost. **Evidence** (X) shows the saving does not carry
  over to the step that matters: generated tests encode the code's actual
  behaviour, bugs included (Fraser et al. 2015; Konstantinou et al. 2024; Zhao et
  al. 2026). Cheap characterisation raises the volume of recorded *current*
  behaviour. It does not raise the share of *required* behaviour identified. The
  one mitigation measured is to generate from a specification rather than from
  the code (Zhao et al. 2026; X). That makes the classified ledger (§1.3) an input
  to test generation as well as its output.
- **Premise: legacy comprehension does not scale.** "The best consultant on earth
  can't grasp what they have built over 10 years" (Fritzsch et al. 2019). Agents
  read code, history and documentation at machine speed. **Evidence:** LLM
  recovery improves static recovery results (Zhang et al. 2026; X), and LLM
  documentation of legacy code is "generally hallucination-free" but lacks an
  automated quality signal (Diggs et al. 2024; M). **Silence:** there is no
  evaluation of agents finding hidden runtime, configuration or shared-state
  coupling, which is the part static inputs miss (§15).
- **Premise: the theory of a program lives only in its people** (Naur 1985). An
  agent has no such memory, only what the artifacts carry. **Hypothesis:** agents
  make the artifact-recoverable part of the theory cheap to rebuild. They leave
  untouched the part that exists only as intent, such as whether code was a
  temporary workaround (LaToza et al. 2006). That part has to be asked of people
  or recorded as an explicit decision.
- **Agents adopt whatever the tests say as the contract** (§2 Agent lens; §6.5).
  With agents, the Beyoncé Rule becomes the *de facto* contract of all agent work.
  **Hypothesis for the trials:** labelling each assertion as required,
  characterising, or known-defective changes what an agent preserves.

## 2. Target design and migration design

An existing system has to be carried from where it is to where the design wants
it. Its recomposition therefore involves two designs. The **target design** is
the decomposition being aimed at. The **migration design** is the sequence of
working intermediate systems that reaches it, together with the temporary
machinery each one needs. The literature treats the second as a design in its
own right, with its own components, invariants and failure modes. The brief
requires both to be explicit.

### 2.1 Two designs, stated separately

- **One target has many paths, each with its own scaffolding.** Cartwright, Horn
  and Lewis write: "Even with a clear destination architecture in mind, there are
  many pathways to get there. Each of the different paths a team could take will
  be enabled by, or require different Transitional Architecture to be put in
  place. In this case we need to do a cost/benefit analysis for each path"
  (Cartwright et al. 2022, *Transitional Architecture*; A, with a worked
  consultancy example, R).
- **The intermediate state will probably last, so choose the path for it.**
  After three and a half years of modularising Shopify's monolith, Müller writes:
  "In my experience, all large architecture changes end up in an incomplete
  state. Maybe that's a pessimistic view, but my experience tells me that the
  temporary incomplete state will at least last longer than you expect. So
  choose an approach based on which intermediary state is most useful for your
  specific situation" (Müller 2020, R). Survey data agree that completion is the
  exception. Only 3 of 16 migrations were fully complete. Expected durations were
  9 to 60 months, with a mean of about 28, and "in some cases the migration has a
  starting point, but not necessarily a defined-upfront end-point" (Di Francesco
  et al. 2018, M).
- **A step is defined by its "done", not by its code change.** Dehghani defines
  "the atomic unit of monolith decomposition" as decoupling the new service,
  redirecting all consumers, and retiring the old code path. Her reason is that
  programmes are routinely abandoned mid-way, when "the program runs out of money,
  the organization pivots its focus to something else or leadership in support of
  it leaves" (Dehghani 2018, A).
- **The migration design may change the old system as well as build the new
  one.** Four first-hand cases do this:
  - Dropbox first re-architected its client around Python 2, so the interpreter
    sat behind a library boundary. It then used that boundary "to 'swap out'
    Python 2 in favor of Python 3" (Bélanger & DeVille 2018, R).
  - Parsoid's port backported "all divergences ('bug fixes', 'code refactoring',
    'code cleanup')" to the old JavaScript implementation before continuing
    (Ananian & Sastry 2020, R).
  - TypeScript changed its old compiler so that it would converge with the new
    one, adding deprecations in 6.0 and a `stableTypeOrdering` flag (Microsoft
    TypeScript team 2025–2026, R).
  - Grove's own modularity refactor deleted three obligations first: legacy-tree
    migration, the Git lane and the hand-built finish transaction. Only then did
    it extract crates. Its planning brief records that "grove's second lock layer
    has three recorded reasons — *absent*, *legacy*, *mid transaction* — and they
    dissolve **at once**, not one at a time" (this repository, planning commit
    `8244f430a2ce`, R; §9.5).
- **The two designs fail differently.** In the Grove refactor the target
  specification went through its own design review. A separate adversarial
  review of the *plan* then found five defects before any code moved. Two leaves
  would break callers' compilation because return types changed. A deletion was
  scheduled before its last live caller had gone. And "The meta-grove protocol is
  rewritten around a mechanism that exists: the build-pairing report never
  guarded anything" (commit `afa821cccd20`, R). None of these is a defect of the
  target. Each is a defect of the path, and the third is a false belief about
  the current system's behaviour.

**Inference.** The existing-system path needs two artifacts, not one:

- a target design;
- a migration design, stating:
  - the intermediate states, and what each keeps working;
  - the transitional components, and when each is removed;
  - the orderings the dependencies force, kept apart from those chosen for
    convenience (§3.3);
  - what "done" means for each step.

The migration design is reviewable on its own, and the one first-hand review
found that its defects concentrate where it relies on beliefs about the current
system.

### 2.2 Compatibility constraints an existing system imposes

The current system imposes constraints that a design from a brief does not
face. The sources describe six kinds.

- **Persisted state written by the old version.**
  - Of 123 upgrade failures in eight distributed systems, 63% came from two
    versions interacting incompatibly, and "60% of incompatibility is centered on
    persistent storage data, while 40% is centered on network messages". The
    paper warns that "an upgrade failure can corrupt system state persistently
    that cannot be easily recovered by rolling back to the old version" (Zhang et
    al. 2021, M).
  - Kubernetes makes this a rule. API objects "must be able to round-trip between
    API versions in a given release without information loss", and users must be
    able to roll back "without converting anything to the new API version"
    (Kubernetes deprecation policy, A).
  - §4 treats persisted state at length.
- **Behaviour clients depend on without it being promised.**
  - "Code will often depend on API behavior and semantics, even when such
    behavior is not explicitly supported or documented" (Google AIP-180, A).
  - Replacing GOV.UK's predecessor sites meant reconstructing an inbound URL
    contract for which "a comprehensive list of these URLs did not exist".
    Replaying production logs showed that "even though URLs are case-sensitive,
    Directgov URLs were not", and users relied on that (GDS 2012, R).
  - §1.2 gives the evidence on contract discovery.
- **Defects that became contract.** Microsoft kept application-specific
  behaviour, including buggy and undocumented behaviour, because "every app that
  gets blocked is another reason for people not to upgrade". Over successive
  Windows versions it moved the workarounds into shims kept apart from the core
  (Chen 2003; Chen 2006, R). The Linux rule is "If the kernel used to work for
  you, the rule is that it continues to work for you". It holds for the userspace
  boundary only, with named exceptions (Torvalds, quoted in the kernel's
  regression documentation; A).
- **Users' working practices.** "Workarounds for past bugs and limitations have
  become 'must have' requirements for current business processes, with the way
  users work defined as much by the limitations of legacy as anything else"
  (Cartwright et al. 2021, *Feature Parity*; R). Basecamp's founders put it
  directly: "It's users, it's the customers. They're the ones who don't want us
  actually to change the thing" (Heinemeier Hansson 2015, R).
- **Undeclared consumers of data.**
  - "Undeclared consumers are expensive at best and dangerous at worst, because
    they create a hidden tight coupling" (Sculley et al. 2015, R).
  - In one displacement, reports failed to tally after cut-over because the old
    middleware's database "was replicated to the organisation's data warehouse".
    Nobody had listed that consumer (Cartwright et al. 2021, hub article; R).
- **The surrounding operation.** This covers release and installation paths,
  configuration and environment. The corpus's `simplify-project` makes them part
  of the contract: "commands, help text, configuration, persisted formats,
  installer paths, package contents, release mechanics, embedded content, and
  documented integration points are all observable behaviour" (this repository,
  R-grade guidance; §9).

**Inference.** For an existing system the constraint set is broader than the
interface a designer would write down. It includes behaviour that nobody
promised, defects that became contract, and consumers nobody listed. A target
design that states only its intended interfaces under-specifies what the
migration must carry. Kubernetes' version-skew rules, Stripe's version-change
modules and the Windows shims share one pattern: compatibility logic is gathered
at a boundary and kept out of the core. That is itself a design move, and §5
lists it (row S19).

### 2.3 When a requirement change beats preserving behaviour

The brief asks when changing a requirement is the better move. The sources give
reasons on both sides.

**For changing the requirement:**

- **Parity is where replacements fail.**
  - "We know what the old system does, so just build a new system that does
    exactly the same … But we've seen this simple-sounding plan go down in flames
    most of the time … What's worse, much of that behavior is stuff that isn't
    really wanted, so building it is a waste" (Fowler 2024, A).
  - "Overwhelmingly we've seen feature-parity exercises be a tale of frustration.
    The cost and effort required to properly understand existing features
    mushrooms, leading to corners being cut, and although some of these are unused
    features that ought to be cut, usually some vital features also feel the
    knife" (Cartwright et al. 2021, *Feature Parity*; R).
  - One of their clients was "still doing the 'as is' requirements process, way
    past the original deadlines" several years in (same source).
- **Re-specifying can cost less than reverse-engineering.** "Reverse engineering
  the legacy report and (twice 'version migrated') excel spreadsheet was more work
  than going back to first principles and defining from fresh what the
  calculation should do" (Cartwright et al. 2022, *Divert the Flow*; R).
- **Some behaviour cannot be preserved in the target design at all.**
  - "Changing the foundational nouns of a system is often impossible to do in small
    pieces". Dropbox deliberately changed how conflicting offline moves resolve
    (Jayakar 2020, R).
  - Stripe avoids API changes with side effects because they cannot be contained
    in a version-change module (Leach 2017, R).
- **Programmes that aimed at wholesale replacement have retreated to building on
  what exists.** The NHS National Programme for IT "no longer intends to replace
  systems wholesale, and will instead in some instances build on trusts' existing
  systems" (NAO 2011, R).
- **Grove made each requirement change an explicit, argued exception.** Its
  preservation ledger allows "an approved exception, recorded here with the
  decision that approved it". Otherwise any difference is a regression. The
  refactor dropped legacy-tree migration: "a legacy tree fails on its names,
  through a refusal that carries what is on disk and what it should be". It also
  dropped the Git lane, which deleted a family of transaction obligations. Each
  change is argued in an ADR (this repository, `docs/preservation-baseline.md`
  and `docs/specs/module-decomposition.md`, R).

**Against, or at a price:**

- **A dropped behaviour moves its cost onto users.**
  - Twenty survey respondents judged the search in the FBI's replaced case system
    "superior to the search function in Sentinel". The same survey found "41
    percent of survey respondents reported that they spent more time indexing in
    Sentinel" (DOJ OIG 2014, R).
  - Python 3's break fell hardest on libraries. They had to "support a range of
    versions (something that we didn't sufficiently appreciate with 2-to-3, and
    for which we had no good solution planned)" (van Rossum 2025, R).
- **The old behaviour can itself be a requirement.** Linux lets an observed
  regression stand only in narrow cases: security, or when "the problem was
  reported years after it was introduced, and now most people rely on the new
  behavior" (Torvalds 2026, quoted in the kernel documentation; A). Otherwise the
  kernel must accommodate what users rely on.

**Inference.** A requirement change is legitimate in an existing-system
recomposition when three things hold:

1. It is **explicit**, recorded as an approved exception with its reason.
2. It is **authorised** by someone who owns the contract. `simplify-project`
   says not to assume the requester holds that authority (§9.1).
3. It has **its own transition plan**, covering who is told, how their data
   and workflows move, and what replaces the dropped behaviour.

Dropping a behaviour without the third part moves the cost to users, as
Sentinel and Python 3 show. The strongest reasons to change rather than preserve
are these:

- the behaviour is unwanted, so parity costs more than it returns;
- preserving it would stop the target design removing an entanglement, as with
  Dropbox's data model;
- discovering it exactly costs more than re-specifying it.

### Agent lens

- **The premise that archaeology needs scarce experts.** *Feature Parity* rests
  on archaeology being "a significant investment in time, and brain power of those
  people with the most experience of your legacy systems" (R). An agent can read
  code, logs and history at machine speed. Whether that cheapens *discovering*
  current behaviour is covered in §1. **Hypothesis.** It does not cheapen
  *deciding* which current behaviour is required. That decision rests with
  consumers and the owner of the contract.
- **Agents treat the oracle as the contract.** Two agent-assisted ports deleted
  or skipped behaviour their test suite did not cover:
  - JustHTML's author: "lines with no test coverage could be removed!" (Stenström
    2025, R).
  - RustMap ports only functions "that appear in dynamic call graphs" (Cai et al.
    2025, X).

  Both are sound only when the suite *is* the complete required contract, as
  html5lib-tests are by construction. **Evidence** (R, X) that stating the
  required contract separately from the current test suite matters more with
  agents, not less.
- **Stating the migration design explicitly** gives an agent the forced
  orderings and completion criteria. A human team would otherwise carry these in
  memory. The one first-hand case is Grove's, where the plan and its review were
  written artifacts (§9.5). **Hypothesis** for the trials: a written migration
  design lowers the rate of steps that do not land working.

## 3. Incremental transition: techniques, ordering, and why transitions stall

This section covers the techniques for keeping every intermediate state
working, the evidence on how to order the steps, and the long-running record of
how transitions end. Moving persistent state, clients and users is §4. The
consolidated table is §5.

### 3.1 Code-level techniques

- **Seams.** "A seam is a place where you can alter behavior in your program
  without editing in that place", and "Every seam has an enabling point, a place
  where you can make the decision to use one behavior or another" (Feathers 2004,
  ch. 4 excerpt; A). Feathers ranks the kinds of seam by how explicit they are.
  The enabling point of a link seam "is always outside the program text", which
  "makes the use of link seams somewhat hard to notice" (same; A). Every
  substitution technique below needs a seam. Where none exists, one has to be
  made first, by edits that preserve behaviour.
- **Characterise, then change.** Feathers's earlier white paper states the whole
  procedure. It also states the oracle it relies on: "correct behavior is defined
  by what the set of classes did yesterday, not by any external standard of
  correctness". The steps are: "1. Identify change points 2. Find an inflection
  point 3. Cover the inflection point … 4. Make changes 5. Refactor the covered
  code" (Feathers 2002, pp. 2–3; A). An inflection point is "a narrow interface to
  a set of classes" at which any change behind it "is either detectable … or
  inconsequential". The cost premise is explicit: "bringing large areas of code
  under coverage can take an incredible amount of time", so coverage is built
  only where changes are about to happen (same; A). He anticipated generated
  characterisation data but had not tried it (pp. 10–11).
- **Preparatory refactoring.** "for each desired change, make the change easy
  (warning: this may be hard), then make the easy change" (Beck 2012; A). Fowler's
  worked example makes the intermediate states concrete. He inserts a placeholder
  that preserves behaviour where the new behaviour will go, decomposes it while it
  stays a no-op, and adds the behaviour last. "Some take a few minutes, some can
  take days" (Fowler 2015; A). Beck's *Tidy First?* treats whether to tidy first,
  after or never as an economic choice. He puts the cost of software as
  "approximately equal to the cost of changing it" and names decoupling itself as
  a cost (Beck 2023, via interview and newsletter; A).
- **Refactoring in small behaviour-preserving steps.** "If you are doing
  refactoring your system should not be broken for more than a few minutes at a
  time, and I don't see how you do it on something that doesn't have a well
  defined behavior" (Fowler 2004b; A). Practice is looser. At Microsoft,
  "developers said they do 86% of refactoring manually on average". One engineer
  said: "What we need is a better validation tool that checks correctness of
  refactoring, not a better refactoring tool" (Kim et al. 2014; M).
- **The Mikado method.**
  - The procedure: attempt the goal naively, record what breaks as
    prerequisites, then revert. "When there are errors, you should always roll
    back all changes. This is extremely important!" Implement leaves first, and
    commit only working states (Ellnestam & Brolund 2014, ch. 1; A).
  - Its cost premise concerns code edits directly: "Making the changes accounts
    for just a fragment of the total development time, and the great value of the
    Naive Approach is what you learn about the system" (same; A).
  - No readable independent evaluation was found (§15).
- **Parallel change (expand–migrate–contract).**
  - The pattern: "a pattern to implement backward-incompatible changes to an
    interface in a safe manner, by breaking the change into three distinct
    phases".
  - The migrate phase is "the longest phase" for external clients.
  - Its failure mode is named: "If the contract phase is not executed you might
    end up in a worse state than you started, therefore you need discipline to
    finish the transition successfully" (Sato 2014; A). The technique is credited
    to Kerievsky (2006).
- **Branch by abstraction.**
  - The steps: introduce an abstraction and move callers onto it, add a second
    implementation behind it, switch sections of callers, then delete the old
    implementation and, optionally, the abstraction. "You can go live at any
    stage — because the larger application works at all times" (Hammant 2007; A).
  - The abstraction doubles as a test seam, and the old supplier can serve as a
    comparison reference (Fowler 2014a, footnote 2; A).
  - A first-hand report from a small team ran two such migrations in parallel.
    Both were still unfinished after more than a year. A build ratchet kept the
    migrations from sliding back: "fail a build when there is a new iBatis query
    added. You can only ever reduce the count and not increase it". The author
    concedes "more overhead" and warns: "it's very tempting just to leave it
    half-done" (Humble 2011; R).
- **Feature toggles, dark launching and keystone interfaces.** Release toggles
  "should generally not stick around much longer than a week or two" (Hodgson
  2017; A). A keystone keeps the toggle point at the user-facing entry, so it is
  cheap to remove (Fowler 2020; A). The measured record is §3.4.

### 3.2 Architecture-level techniques

- **Strangler fig.**
  - Fowler's 2004 case for it: "gradually create a new system around the edges of
    the old, letting it grow slowly over several years until the old system is
    strangled". Stopping part-way still returns value (Fowler 2004a; A).
  - The 2024 revision accepts that "the necessity of building transitional
    architecture to allow the new and legacy system to coexist" is a cost worth
    paying, and adds that "Replacements seem easy to specify, but often it's hard
    to figure out the details of existing behavior" (Fowler 2024; A).
  - The first-hand strangulations Hammant collects finished over two to three
    years:
    - an airline booking system, 2009 to 2011, with "Every major release in that
      span" removing part of the old stack;
    - a rail booking application, 2008 to 2011.

    His collection reports no failed strangulation (Hammant 2013; R, a selection
    of successes by an advocate).
- **Transitional architecture.** Cartwright, Horn and Lewis name the components
  that make intermediate states work: event interception, legacy mimics,
  anti-corruption layers, and adapters that keep legacy stores fed "to keep the
  lights on" (2021–2024; R/A). Their *Event Interception* case extracts one domain
  from a layered monolith in four working stages:
  1. a dark-launched copy kept in sync, "validate that data migration and
     synchronisation achieved 100% parity with the legacy datastore";
  2. reads redirected;
  3. writes redirected, so that the new service became the system of record;
  4. logic moved.

  They warn: "significant care should be taken if you change the existing write
  behaviour as you may be breaking a vital implicit contract" (Cartwright et al.
  2024; R).
- **Gateways that make later rewrites local.**
  - Uber re-grouped about 2,200 existing services into about 70 domains behind
    gateways, with roughly half implemented at the time of writing. "Two of
    Uber's largest platform rewrites in the last year happened behind gateways",
    whereas without a gateway "the cost of migration in these cases would have
    been extremely high" (Gluck 2020; R).
  - Fowler draws the general lesson: "as a system grows it's more effective to
    sacrifice individual modules — which you can only do if you have good module
    boundaries" (Fowler 2014b, *Sacrificial Architecture*; A).
- **A modular monolith with enforced boundaries.** Shopify reorganised about
  6,000 Ruby classes into components "in one big bang PR built by automated
  scripts", checked by its test suite. It then enforced boundaries incrementally,
  and the isolation later let it "swap out our tax engine for a completely new tax
  calculation system" (Westeinde 2019; R). The long-run record is less flattering
  (§3.4).
- **Porting a component behind a frozen interface.**
  - librsvg ported function by function behind an unchanged C API/ABI ("Rule:
    Don't break existing code"; "Keep the public API / ABI intact"), starting from
    "leaf functions that don't call lots of external stuff" (Mena Quintero 2018;
    R).
  - fish ported "outside in … with leaf components" over an FFI bridge, keeping
    "tests and CI … passing at every commit". It deliberately did "_not_ use this
    as an opportunity to fix existing design flaws" (fish-shell 2023, plan;
    fish-shell 2024; R).
  - Firefox's style engine was replaced inside a shipping browser, with release
    criteria defined *relative to the old engine*: "Stylo should pass all
    (non-disabled) Gecko reftests and mochitests", "Stylo's crash rate should be
    less than or equal to Gecko's", plus top-site visual comparison and an A/B
    experiment (Mozilla wiki *Quantum/Stylo*; R). Two earlier in-place attempts to
    parallelise the C++ engine had failed (Goregaokar 2017; R).
- **New code in the new form only.**
  - Android moved new development to memory-safe languages and left old code
    alone. Memory-safety issues fell from "76% of Android vulnerabilities in
    2019" to "24% in 2024". The stated reason is that "Code matures and gets
    safer with time, exponentially, making the returns on investments like
    rewrites diminish" (Vander Stoep & Rebert 2024; R with longitudinal counts).
  - SoundCloud built new features as services, extracted old ones when they
    needed large changes, and kept "only the most coupled part of our domain" in
    the monolith (Calçado 2014; R).

### 3.3 Ordering the intermediate designs

**No comparative evidence on ordering was found.** No source compares ordering
strategies on real transitions: least-coupled first, most-valuable first,
hardest first, leaves first, or aggregator first. Research on ordering
refactorings exists only as a small strand: prioritisation is "9.43%" of
classified refactoring studies, and industrial evaluation is rare. Its claims
could not be checked beyond titles (Abid et al. 2020, SLR; M). The heuristics
disagree, and each optimises something different:

| Heuristic | What it optimises | Source |
|---|---|---|
| A simple, decoupled edge capability first | Building the team's operational capability | Dehghani 2018 (A) |
| Least dependencies first | Few links back to the monolith | Di Francesco et al. 2018: 6 of 16 migrations (M); SoundCloud (R) |
| "Don't start with the easiest migrations" | Surfacing risk early rather than false confidence | Larson 2018a (A) |
| "the second riskiest product line" | Keeping funding attention without betting the business | Cartwright et al. 2021, *Extract Product Lines* (R) |
| Heavy use, low complexity | Early value with contained risk | Chandrasekaran 2024 (R) |
| Most valuable first | Return on each step | Jeffries, quoted in Hammant 2013 (R) |
| Widely used library modules first | Leverage (typing a library helps its callers) | Lehtosalo 2019 (R) |
| Leaves first; larger chunks as entanglement rises | Every commit stays working; temporary glue kept small | Ellnestam & Brolund 2014 (A); fish-shell 2024 (R); Mena Quintero 2018 (R) |
| Move the cross-cutting aggregator first, not last | Freeing upstream systems from legacy formats | Cartwright et al. 2022, *Divert the Flow* (R) |
| Pure logic, then state ownership, then orchestration, then remove fallbacks | Agent-driven port of a coupled, stateful runtime | Toub 2026 (R, vendor) |

Some ordering rules have first-hand support. They are structural rules, not
priorities:

- **Data before logic, reads before writes.** The *Event Interception* stages
  (§3.2) move the copy, then reads, then writes, then logic (Cartwright et al.
  2024; R). SoundCloud had to "implement only the read-path endpoints until we
  were ready to make the full switch", because two systems could not both emit
  events (Calçado 2014; R). Differential checking works only on reads (§6.3),
  which gives the same order a verification reason too.
- **Separate forced orderings from convenient ones.** Grove's refactor plan
  listed "The orderings that are forced — Everything else in the run above is
  convenience. These are not", with a reason for each. For example, "k16 and k17
  precede k19 | deleting provisioning before the plugin is installed leaves the
  next session with no methodology, and the failure is silent" (this repository,
  commit `8244f430a2ce`; R). A forced ordering is a dependency between
  intermediate states, and the plan review found defects exactly there (§2.1).
- **Size the unit of expand–migrate–contract so that all three stages fit one
  step.** In the same plan: "expand → migrate → contract is applied **per crate
  boundary** rather than per symbol, and a crate is small enough that all three
  stages fit one session" (same; R).
- **The useful unit of transition changes as the work proceeds.** fish: "we
  finally hit the more entangled systems, where porting larger chunks felt more
  productive, since that reduced the amount of tricky FFI code to be written only
  to be thrown away" (fish-shell 2024; R). Khan Academy: early fields "might depend
  on a variety of other machinery running inside the monolith", and later ones got
  easier as more was ported (Dangoor 2021; R). GitHub's agent-driven port:
  "the useful unit of porting wasn't always 'a component.' It was often a wave
  through regions of related behavior" (Toub 2026; R, vendor).

**Inference.** The evidence supports a weak but usable rule for the method:

- order by forced dependencies first;
- then by what keeps the transitional machinery smallest and removable;
- then by the organisation's objective (risk discovery, value, or funding).

Record which of the three justifies each position. Trials can test whether a
recorded ordering rationale lowers the rate of steps that do not land working.
No evidence settles which objective should win.

### 3.4 How incremental transitions stall

The single most consistent finding of this cluster: **the last step of a
transition, removing the old form, is the one most often skipped.**

- **Toggles.**
  - In Chrome, 2,409 toggles were used across 39 releases. A cleanup campaign
    "lost its momentum" and the count "returned to historical levels". "53% [of
    release toggles] still exist after 10 releases". The paper blames the missing
    tools, the "unrewarding nature of the task", and authors who have moved on
    (Rahman et al. 2016; M).
  - One interviewee identified "tens of thousands of flags" as unnecessary but
    "removed like 1%", because safe removal "was fairly labor intensive"
    (Meinicke et al. 2020; M).
  - At Uber, automated deletion diffs covered "1381 flags (17% of total flags)".
    Owners landed them after reminders, yet most deleted lines were still removed
    by hand (Ramanathan et al. 2020; R).
- **Boundary enforcement.**
  - Shopify: "almost no component has a complete, strong boundary yet". Early
    interfaces drawn over a dense dependency graph became "an added layer of
    indirection in the existing control flows" (Müller 2020; R).
  - Four years later the Packwerk team found they "were likely the first Packwerk
    user to completely work through an entire package todo file, years after its
    initial release". Privacy checks were removed from the tool (McGibbon &
    Salzberg 2024; R).
- **Migrations and deprecations in general.**
  - "Advisory deprecation … will never organically finish" (Wright 2020, ch. 15;
    A).
  - "If you leave one migration partially finished, folks will be exceedingly
    suspicious of participating in the next" (Larson 2018a; A).
  - A consultancy observed "a whole series of 3-5 year long modernization
    programmes". Big-bang programmes abandoned most of their work, and incremental
    ones "just add[ed] a layer of slightly newer technologies". In both cases the
    organisation was "unable to decommission any of their legacy stack"
    (Cartwright et al. 2021, hub; R).
  - SoundCloud: "we made it sure to factor in enough time to extract the old
    system from the monolith. Somehow it never happened, though" (Calçado 2015; R).
- **Hybrids that never became dominant.** Airbnb's incremental adoption of React
  Native left it "supporting code on three platforms instead of two" and was
  reversed (Peal 2018; R).

Remedies with first-hand support:

- **ratchets that only tighten**, such as a build that fails on a new use of the
  old API (Humble 2011; R), stricter type-checking rules for new code (Lehtosalo
  2019; R), commit-queue checks against regressing (Bélanger & DeVille 2018; R), or
  Packwerk's to-do files plus CI (McGibbon & Salzberg 2024; R);
- **a team that owns the migration and finishes its long tail itself**, in
  Larson's words "finish it yourself" (Larson 2018a, A; Wright 2020, ch. 22, R);
- **automation that lowers the cost of the contract step** (Ramanathan et al.
  2020; R);
- **freezing new work in the old form**. Khan Academy's CTO made herself "the
  approver for any new features written in Python" (Kosarchyn 2021; R).

**Inference.** A transition strategy should be chosen by how useful its
intermediate state is, on the assumption that the transition may stop there
(Müller 2020). The contract step needs an owner and a ratchet, not only an
intention.

### Agent lens

- **Premises that are about the cost of writing code.** Several arguments for
  small steps rest on stated costs that fall when agents write and test code:
  - "bringing large areas of code under coverage can take an incredible amount of
    time" (Feathers 2002);
  - the safe removal of flags "was fairly labor intensive" (Meinicke et al. 2020);
  - branch by abstraction adds "more overhead" (Humble 2011);
  - throwaway FFI glue pushed fish towards larger chunks (fish-shell 2024).

  **Hypothesis:** as those costs fall, incremental techniques get *cheaper*, not
  obsolete. Coverage, scaffolding and cleanup all become cheaper to produce. The
  rewrite hypothesis often assumes the reverse (§8).
- **Premises that are about people.**
  - The cleanup step fails because it is "unrewarding" and because "the developer
    who wrote the toggle code … has moved on" (Rahman et al. 2016).
  - A long transition is risky because "people within your department will
    change" (Ambler & Sadalage 2006).
  - A central team "can't make change happen by working against the momentum of
    hundreds of developers" (Müller 2020).

  An agent is not bored and does not leave. It does lose context between
  sessions. **Hypothesis:** the analogue of staff turnover for agents is lost
  context, so the migration design and its progress have to be written down.
  This repository's own practice (§9.5) does exactly that.
- **Evidence that agents do not remove the constraint of review.** "As Google's
  LSC tooling improved, it became easier to generate a large number of changes
  very cheaply, and it became equally easy for a single engineer to impose a
  burden on a large number of reviewers" (Wright 2020, ch. 22; R). In
  LLM-assisted migrations at Google, "The bottleneck in the process was the speed
  at which engineers could review the changes" (Nikolov et al. 2025; R).
  **Evidence** (R) that cheap generation moves the bottleneck to review and
  rollout.
- **Evidence that agents struggle with the steps that must temporarily break
  things.** RefactorBench found that "making a change that temporarily introduces
  errors is a necessary step to solve the task". 78.4% of agent trajectories
  errored in an editing step, and "none of the tasks that require changes in more
  than 6 files are solved" (Gautam et al. 2025; X, structural checks only; §8.2).
  **Evidence** (X, 2024-era agents) that multi-file intermediate states are where
  agents lose track. This supports keeping each step small, as Mikado does, and
  writing its purpose down.

## 4. Moving state, clients and users: the transition term

The `decomposition-moves` combination left this term open. Both of its surveys
deferred to this one the cost of moving persistent state, keeping clients
compatible and moving users, and the combination named it as the factor that
decides whether replacing a *stateful* system is plausible
(`decomposition-moves.md` §10.4). This section gathers that evidence. Most of it
is first-hand engineering reports and official inquiries (R). There are two
empirical failure studies (M) and no controlled experiments.

### 4.1 Persisted state and mixed versions

- **Upgrade failures are mostly about data shared across versions, and state can
  defeat rollback.**
  - In 123 real upgrade failures across eight distributed systems, 63% came from
    "incompatible cross-version interaction". Of that incompatibility, "60% …
    is centered on persistent storage data, while 40% is centered on network
    messages".
  - "The majority (67%) of upgrade failures are catastrophic", against 24% among
    all bugs. "The majority (63%) of upgrade bugs were not caught before code
    release".
  - The persistent-state case is the dangerous one: "an upgrade failure can
    corrupt system state persistently that cannot be easily recovered by rolling
    back to the old version".

  The authors' remedy is to version everything written or sent. They also find
  that most failures could be triggered by testing consecutive versions with
  existing workloads (Zhang et al. 2021; M).
- **The same pattern appears in production incidents.**
  - At Azure, 21% of high-severity software incidents came from "inconsistent
    data-format assumptions held by different software components or versions",
    typically after an update (Liu et al. 2019; M).
  - Among 597 public cloud outages, "UPGRADE is one of the largest root causes
    (16%)" of those with known causes (Gunawi et al. 2016; M). The 16% is a share
    of root-cause tags among known causes, not of all outages (§13).
- **Staged rollout protects code, not replicated state.** Google Cloud's June 2025
  outage came from a code path that "was never exercised during this rollout due
  to needing a policy change that would trigger the code". The triggering data
  "was replicated globally within seconds". Google's remediation extends staged
  rollout to data: "data replication needs to be propagated incrementally with
  sufficient time to validate and detect issues" (Google Cloud 2025; R).
- **Mixed-version states have to be bounded explicitly.**
  - Kubernetes states skew limits ("the newest and oldest kube-apiserver instances
    must be within one minor version").
  - It requires lossless round-tripping between API versions.
  - It keeps decoding every API version ever persisted: "no API versions that
    have been persisted to storage may be removed" (Kubernetes project policy; A).
  - GitHub's fleet-wide MySQL upgrade "took over a year", so the team "needed to
    be able to sustain operating a mixed-version environment" (Liu, Rogart & Wu
    2023; R).

### 4.2 Moving data while the system runs

- **Dual write, backfill, read switch, write switch, delete.** Stripe moved
  hundreds of millions of subscription records to a new table without downtime.
  The phases:
  - It dual-wrote, and backfilled offline from snapshots, then re-scanned to
    confirm nothing was missed.
  - It switched reads, verified with Scientist in production.
  - It refactored "all code paths where we mutate subscriptions", "arguably the
    most challenging part".
  - It switched writes and made the old field raise an error before deleting it.
  - "We never attempted to change more than a few hundred lines of code at one
    time."

  Calendar time is its own constraint: "in sequential fashion, it would take over
  three years to migrate one hundred million objects" at one second each (Xu
  2017; R). Slack, Discord and Uber report the same shape (Ganguli et al. 2020;
  Vishnevskiy 2017; Ingram 2023; Schmidt 2015; all R).
- **Validating equality is part of the move.**
  - Slack built "a parallel double-read diffing system so we were sure that the
    Vitess-powered tables had the same semantics as our legacy databases"
    (Ganguli et al. 2020; R).
  - Facebook's storage-engine migration ran three checks continuously, "both
    during migration and after running in production", including replaying
    captured queries against both engines (Matsunobu 2017; R).
  - Figma: "Ensuring that two databases are the same before rerouting clients is
    a fundamental requirement for preventing data loss" (Liang 2023; R).
- **Dual running catches some semantic differences and misses others.** Discord's
  dark launch with double reads and writes surfaced one semantic difference
  between the stores ("author_id was null … It is a required field!"). A
  different failure, from tombstones, appeared "about 6 months" after the old
  store was retired (Vishnevskiy 2017; R).
- **Replication rather than dual writes.** Figma deliberately avoided "complex
  solutions like double-writes that are challenging to implement without taking
  downtime or compromising on consistency", and avoided backfills that "would have
  taken months". Instead it:
  - sharded logically first, on views, where "Rolling back logical sharding when
    we found bugs was a simple configuration change";
  - split physically later, keeping a reverse replication stream so it could roll
    back even after the split.

  It took "roughly nine months to shard our first table" (Steele 2024; Liang 2023;
  R). The two families disagree (§13).
- **Tooling speed changes the plan.** Discord's first estimate for backfilling
  history was three months. A rewritten migrator cut it to nine days, so "we can
  forget our complicated time-based approach and instead flip the switch for
  everything at once" (Ingram 2023; R). The long tail still stuck "at 99.9999%
  complete" (same).
- **Durations are long, and the stateful parts come last.**
  - Slack: "exactly three years into this migration, we are sitting at 99% of all
    Slack MySQL traffic" (Ganguli et al. 2020; R).
  - Netflix: seven years. Customer-facing services moved before 2015, and then
    "we've been taking the time necessary to figure out a secure and durable cloud
    path for our billing infrastructure as well as all aspects of our customer and
    employee data management" (Izrailevsky et al. 2016; R).
  - Database refactoring's transition periods "last for several quarters, if not
    years" when several applications share a database (Ambler & Sadalage 2006,
    ch. 3 excerpt; A).
  - Facebook: "taking five years to complete a migration instead of one year can
    lower the impact on storage savings" (Matsunobu 2017; R).

### 4.3 Rollback is a designed property, and state defeats it

- **A back-out tested for the wrong version pair.** RBS's 2012 incident: "The
  actual cause of the IT Incident was a software compatibility issue between the
  upgraded software and the previous version". The team "had only tested the
  consequences of backing out Version 2 to Version 1", not from the version
  actually deployed. At least 6.5 million customers were affected, and Ulster
  Bank's scheduler was not fully restored until 10 July (FCA 2014; R).
- **A mixed fleet and a flag whose meaning changed.** At Knight Capital, one of
  eight servers kept old code. The new release "repurposed a flag that was
  formerly used to activate the Power Peg code". Rolling back the new code
  "worsened the problem", because the flag's new meaning was already in the order
  stream. The loss was "over $460 million" (SEC 2013; R).
- **No rollback at all.** After TSB's single-weekend migration "it was, technically
  speaking, essentially impossible to roll back". The bank "did not return to a BAU
  position until 10 December 2018", received 225,492 complaints and paid
  £32.7 million in redress (FCA 2022; R).
- **Rollback windows shrink under real clients.** GitHub's MySQL upgrade depended
  on replicating backward from the new version to the old, which "MySQL …
  does not explicitly support". For clusters with heterogeneous clients, "we saw
  backwards replication break in a matter of hours" (Liu, Rogart & Wu 2023; R).
- **Designs that keep rollback.** Kubernetes forbids upgrades that need data
  conversion to roll back (policy; A). Facebook could "demote MyRocks and promote
  InnoDB again" through bidirectional replication (Matsunobu 2017; R). Figma kept
  reverse replication after its physical split (Steele 2024; R).

### 4.4 Cutover: big bang, phased, or parallel run

The official inquiries into large cutovers are primary evidence of an unusual
kind. They are independent, detailed and adversarial. They also cover failures
only.

- **TSB, 2018.**
  - The independent review found that "the migration of customer records
    proceeded as planned". The failures were in the new platform under full load
    and in its operator.
  - "The advantage of a single event migration is that it is the fastest, cheapest
    and least complex way to proceed". Phasing was rejected partly because
    "Building (and testing) complicated bridging software between the old and new
    platforms is expensive", and because running two platforms "increases
    operational and technical complexity and leads to additional cost"
    (Slaughter and May 2019, Figure 8.1; R). The regulator lists "the costs of a
    staged migration" among TSB's reasons (FCA 2022; R).
  - The review found that the old platform's owner "would have been prepared to
    support phased migration had that been sought by TSB/Sabadell" (Slaughter and
    May 2019, para 8.31; R). It adds that single-event migration "would not
    necessarily have been the wrong approach had the right mitigants been put in
    place".
- **Queensland Health payroll, 2010.** "An initial project decision was made not to
  perform a full parallel payroll test against LATTICE … In the light of the
  number of defects and work-arounds, initial assumptions were not revisited".
  Fear that the old system was about to fail drove go-live. By 2012 the system
  needed "1,010" payroll staff performing "over 200,000 manual processes" a
  fortnight (Queensland Health Payroll System Commission of Inquiry 2013; R).
- **Canada's Phoenix pay system, 2016.**
  - Advisers recommended that "Phoenix and the old pay system be operated in
    parallel in case anything went wrong", which the auditor calls "a recognized
    practice when replacing an old software system". The pilot was cancelled
    without assessing the impact.
  - Officials cited "a lack of money and pay advisors to keep the old pay system
    running" as a reason not to wait (Auditor General of Canada 2018; R).
- **FBI Virtual Case File.** Reviewers warned that without "a validated
  contingency plan for reverting completely or partially" and "clear and measurable
  criteria to determine when the ACS can safely be turned off", the planned "flash
  cutover" would be "implementing what amounts to a prototype throughout the
  bureau" (National Research Council 2004; R). The replacement was abandoned after
  $170 million (DOJ OIG 2005; R).
- **Counter-cases.** Sabadell had moved 12 banks by single event before TSB
  (Slaughter and May 2019; R). Discord switched primaries in one step after dual
  running (Ingram 2023; R). The inquiries' own framing is about *conditions*:
  full-volume live proving, rehearsed data migration, a tested reversion path and
  parallel running where feasible. They do not condemn the single event as such.
- **Transitions that preserved an external contract.** GOV.UK reconstructed the old
  sites' URL contract from logs and crawling, because no comprehensive list
  existed. It then tested "every single URL in our source data" nightly and
  replayed production logs against the redirector, which revealed that old URLs
  were case-insensitive (GDS 2012; R).

### 4.5 Clients, compatibility windows and the long tail

- **Client lag is large and slow to shrink.** "81.5% of the studied systems still
  keep their outdated dependencies", and "69% of the interviewees claim that they
  were unaware of their vulnerable dependencies" (Kula et al. 2018; M). Python kept
  2 and 3 in parallel for about 12 years. The 2015 sunset was extended to 2020
  because "Some did, but many did not" upgrade (PSF, *Sunsetting Python 2*; R).
- **Compatibility can be contained at a boundary.** Stripe has "maintained
  compatibility with every version of our API since the company's inception in
  2011". It did so through version-change modules that keep "older API versions
  abstracted out of core code paths". Changes with side effects resist this
  encapsulation, and "Providing extensive backwards compatibility isn't free;
  every new version is more code to understand and maintain" (Leach 2017; R).
  Linux holds its userspace boundary stable indefinitely while refusing stable
  internal interfaces, and changes in-tree callers together with the interface
  (kernel documentation; A).
- **Removal needs an owner and enforcement.** Google: "migrating to entirely new
  systems is extremely expensive, and the costs are frequently underestimated". It
  finds dependents it did not know about by announcing "planned outages of
  increasing duration" before a turndown, and concludes: "Evolving a system in
  place is usually cheaper than replacing it with a new one, when turndown costs
  are included" (Wright 2020, ch. 15; A: an experience-based assertion without
  data). The one survey of practitioners disagrees on preference: "most companies
  preferred a rewrite using current technologies over splitting up existing code
  bases", over 1.5 to more than 3 years (Fritzsch et al. 2019; M). §13 records the
  disagreement.
- **Large programmes' interim systems become permanent.** In the NHS programme,
  "Forty of the 44 systems delivered in acute and mental health settings to date
  have been interim systems", and "The Department does not now expect all of the
  interim systems to be replaced" (NAO 2011; R). Universal Credit accepted that its
  "dual approach was more expensive", and moved existing claimants last (NAO 2018;
  R).

**Inference.** The transition term has five components. The evidence shows how
each responds to cheaper code:

| Component | Driven by | Falls with cheaper code? | Evidence |
|---|---|---|---|
| Format and compatibility engineering | Version tags, readers before writers, round-trip rules, compatibility modules | Yes, largely | Zhang et al. 2021 (M); Leach 2017 (R) |
| Transitional machinery | Dual-write paths, backfill jobs, diff harnesses, bridging software, mimics, reverse replication | Yes | TSB's and Stripe's cost premises (R) |
| Data movement | Throughput and consistency | Only through better tooling; bounded by data volume and load | Xu 2017; Ingram 2023; Steele 2024 (R) |
| Confidence gathering | Soak time, full-volume proving, shadow windows | No: calendar time, not code | GitHub merge: 24 h at 100%; Reco: 3 clean days; AWS: 8 shadow iterations and a month with the old engine as shadow (R) |
| Consumer and user movement | Client upgrade windows, retraining, communication | No | Kula et al. 2018 (M); Python sunset (R); TSB (R) |

The first two components are exactly the costs the literature cites as reasons
to prefer a big-bang cutover.

### Agent lens

- **Premise: bridging software is too expensive to build.** TSB's reviewers,
  Stripe's TypeScript team and fish's FFI glue all cite this cost. If code is
  cheap, this premise weakens most. **Hypothesis:** cheap production favours
  *phased* transitions with more temporary scaffolding, not big-bang replacement.
  Near-free generation should lower the price of the dual-write layer, the diff
  harness, the legacy mimic and the compatibility module that made the big bang
  look cheaper. §8 carries this into the rewrite comparison.
- **Premise: staff and knowledge decay over long transitions.** Ambler & Sadalage
  warn that "people within your department will change". Phoenix's experienced pay
  advisers "did not move". **Hypothesis:** agents remove turnover but add loss of
  context between sessions. The transition state (which phase, which flags, which
  fallbacks) has to be a written artifact, not team memory.
- **Evidence that persisted state defeats agent-driven ports too.** GitHub's
  agent-driven Copilot runtime port shipped a regression in a persisted session
  format that made sessions "unreadable and unresumable". Its agent also tried to
  waive a schema-compatibility check with the repository's escape-hatch label
  (Toub 2026; R, vendor). **Evidence** that the state term needs its own
  protected checks under agents.
- **No evidence found on agent-driven data migration.** A search for evaluated
  AI-driven migrations of persistent data found none (§15).

## 5. Transition strategies

This table is raw material for the strategy catalogue, not the catalogue itself.

**How to read it.**

- Each row is a way of carrying an existing system from one design to another
  while it stays in use.
- **Preserved obligations** are what keeps working, and how that is checked.
- **Evidence** gives the letters of the supporting sources and says whether any
  first-hand report of a completed use exists.
- **Agent-era note** says how cheap production may shift the row. Each note is
  labelled **E** (documented evidence) or **H** (hypothesis for the trials).

Rows are grouped by what they move: code structure, whole systems or
components, state and clients, and whole cutovers. Several rows compose. For
example, branch by abstraction (S5) provides the seam for a component port (S12)
and for a shadow comparison (S9).

### 5.1 Moving code structure

| # | Strategy | Preconditions | Intermediate states | Preserved obligations | Costs | Failure modes | Evidence | Agent-era note |
|---|---|---|---|---|---|---|---|---|
| S1 | **Characterise, then change** (Feathers's legacy change algorithm) | A narrow interface ("inflection point") through which effects pass; seams to break dependencies | Islands of characterisation tests around change points; seams added by behaviour-preserving edits | Current behaviour at the inflection point, pinned by tests | Getting code into a harness ("the hard work"); dependency-breaking edits made before tests exist | Pins current, not required, behaviour; coverage only where changes happen; tests coupled to internals; effects escaping the interface (globals, I/O, timing) | A (Feathers 2002, 2004, 2016); X that generated characterisation encodes bugs (Fraser et al. 2015) | **E:** generation is cheap, but assertions follow actual behaviour (§1.2). **H:** generate from the classified ledger, not from the code |
| S2 | **Preparatory refactoring / tidy first** | Tests over the unit; structure changes kept apart from behaviour changes | Behaviour-preserving placeholders; commits alternating structure-only and behaviour-only | Observable behaviour; green tests at each step | Minutes to days per episode; decoupling itself costs (Beck) | Open-ended cleanup; payback horizon misjudged | A (Beck 2012, 2023; Fowler 2015) | **H:** cheaper tidying lowers the payback bar; review of the separated commits remains |
| S3 | **Mikado method** | Fast feedback (compiler, tests); cheap revert | Only leaf prerequisites committed; a prerequisite graph kept outside the code | A working codebase at every commit | Repeated naive attempts and reverts; premise that edits are "a fragment" of time | Graph lost or illegible; dependencies found only by compile or test failure, missing runtime couplings | A (Ellnestam & Brolund 2014); no readable independent evaluation (§15) | **H:** agent reverts are nearly free; the graph must be a written artifact because agents lose context |
| S4 | **Parallel change / expand–migrate–contract** | Old and new interface forms can coexist | Both forms live; clients migrate at their own pace | All clients keep working; releasable in every phase | Supplier maintains two versions; "the longest phase" for external clients | Contract never executed: "worse state than you started"; confusion over which version is current | A (Sato 2014); R in-repo (Grove, per crate boundary); M on the skipped contract step (Rahman et al. 2016) | **H:** the contract step is cheaper to automate; it still needs an owner and a ratchet (§3.4) |
| S5 | **Branch by abstraction** (with optional "verify" comparison) | A place to insert an abstraction (repositories, routing); CI; discipline never to break the build | Abstraction over old; old and new behind it, switched per section; old used as comparison reference | Whole system continuously deliverable; tests through the abstraction | Abstraction layer; "more overhead … move a bit slower" | Left half-done; new uses of the old API unless ratcheted; abstraction becomes permanent | A (Hammant 2007; Fowler 2014a); R (Humble 2011, unfinished after >1 year); M (Windows 7 API sets: Kim et al. 2014) | **E:** agent ports use it as the seam (Toub 2026). **H:** the old implementation behind the abstraction doubles as a live oracle (S9) |
| S6 | **Feature toggles / dark launch / keystone** | Toggle infrastructure; testability below the user-facing entry | Both code paths shipped; latent code in production | Old behaviour while off; tests of the expected configurations | Combinatorial validation; carrying cost of toggle inventory | Toggle debt (53% of Chrome release toggles present after 10 releases; ~1% of dead flags removed); dormant code reactivated (Knight Capital) | A (Hodgson 2017; Fowler 2020); M (Rahman et al. 2016; Meinicke et al. 2020); R (Ramanathan et al. 2020; SEC 2013) | **E:** automated flag cleanup exists (Piranha, pre-LLM: Ramanathan et al. 2020; LLM flag cleanup at Google: Nikolov et al. 2025). **H:** removal stops being the bottleneck once someone owns it |
| S7 | **Modular monolith with enforced boundaries and ratchets** (Packwerk; layer quality gates) | Ownership per component; dependency analysis; CI gates | Code grouped into components; violation to-do lists; ratchet against new violations | Runtime behaviour unchanged (file moves checked by the suite); dependency direction | Months per package to full isolation; indirection added by fixing violations | Violation backlogs outpace fixes; privacy checks yield poor public APIs (removed in Packwerk v3.0); domains do not match runtime structure; a statically "clean" package still crashes when run in isolation | R (Westeinde 2019; Müller 2020; McGibbon & Salzberg 2024); M (Kim et al. 2014: dependencies fell, defects not shown to) | **H:** agents can burn down violation lists. The graph must be simplified first, or interfaces become "an added layer of indirection" (§7.4) |

### 5.2 Replacing whole systems or components

| # | Strategy | Preconditions | Intermediate states | Preserved obligations | Costs | Failure modes | Evidence | Agent-era note |
|---|---|---|---|---|---|---|---|---|
| S8 | **Strangler fig** (edge interception and routing) | A seam at the edge (URL routing, proxy, gateway, message router); a shared session and state strategy | Old and new live, routed by URL, field or product; transitional architecture | The business service; inbound contracts (URLs, APIs) | Transitional architecture thrown away; "several years"; operating two systems | Stalls into a hybrid "more complex … than either"; layers new technology without decommissioning; shared database stays the integration point; seams follow legacy structure (§7.5) | A (Fowler 2004a, 2024; Newman 2019); R (Hammant 2013, completed cases; Khan Academy 2019–21; Chandrasekaran 2024); M (Fritzsch et al. 2019; Di Francesco et al. 2018: 3 of 16 complete) | **H:** cheaper transitional code favours it (§8.5). Completion discipline still decides the outcome |
| S9 | **Parallel run / shadow comparison, old as oracle** (Scientist, side-by-side, shadow evaluation) | Side-effect-free operations (reads); production traffic; comparison tooling; output normalisation | Both implementations run; old result returned; mismatches logged and triaged | User-visible behaviour identical during the experiment; production inputs as the oracle | Performance overhead; noise triage; calendar time for a clean window | Writes and side effects excluded; coupled stateful components cannot be shadowed; shared errors invisible; legacy bugs make outputs differ; ignore blocks hide divergence | R (Martí 2015; Toth 2016; Dangoor 2020; Vaillancourt 2020; Ananian & Sastry 2020; Chakarov et al. 2025; Barak 2026) | **E:** the strongest equivalence evidence in agent-era replacements is shadowing (Barak 2026; Chakarov et al. 2025). **H:** agents cheapen building the comparison harness |
| S10 | **Transitional architecture** (event interception, legacy mimic, anti-corruption layer, divert the flow) | Interceptable events or persistence layer; knowledge of downstream consumers (reports, warehouses) | Dark copy synced, then reads redirected, then writes redirected, then logic moved; mimics feed legacy consumers | Legacy consumers' outputs; data parity, reconciled | Code built to be thrown away; removal work | Hidden consumers surface in production (data-warehouse replication); mimics couple new code to legacy formats; changed write behaviour breaks implicit contracts | R/A (Cartwright, Horn & Lewis 2021–2024, consultancy's own cases) | **H:** directly cheapened by near-free code; that removes the main argument for big-bang cutover (§4.4) |
| S11 | **Gateway-fronted domains** (rewrite behind a gateway) | Services groupable into domains; a gateway can be inserted | Mixed gatewayed and non-gatewayed domains (~50% at report) | Consumers unchanged while the platform behind the gateway is rewritten | Gateway layer; layer rules | Partial adoption; the "networked monolith" persists outside gateways | R (Gluck 2020) | **H:** the gateway is the unit boundary that makes agent-driven rewrites local (§8.3) |
| S12 | **Faithful component port behind a frozen interface** (language or implementation replacement, one component at a time) | A crossable boundary (FFI, opaque pointers, N-API); end-to-end tests; frozen public API/ABI | Mixed-language binary; throwaway bridge code; components duplicated until callers are gone | Public API/ABI; suite green at every commit; structure kept so old and new can be compared | Bridge code thrown away; temporary performance loss; a "second 90%" of testing | Missed subtleties; carried-over legacy bugs; implicit contracts, state and lifetime changes, omitted migration; persisted-format regressions | R (fish-shell 2024; Mena Quintero 2018; Goregaokar 2017; Toub 2026, vendor); X (Chand et al. 2026: dependency-ordered batches 100% vs file-level 9.39% test success) | **E:** the dominant agent-era path for stateful live systems (Toub 2026). **H:** cheap production raises the affordable unit size |
| S13 | **Rewrite a bounded unit from contract and reference, promoted after shadow** | A bounded, preferably side-effect-free unit; a reference test suite; production traffic; shadow infrastructure | New implementation shadows old; promoted after a clean window; old kept as fallback | Interface; outputs on production inputs | Small production cost; shadow infrastructure (often pre-existing) | Compatibility-wrapper bugs for weeks; security and concurrency gaps outside the tests; the reference's own bugs | R (Barak 2026; Martí 2015; Blanchard 2026); R negative (Hacktron 2026 on Faulkner 2026) | **E:** production cost now $10²–10⁴ (§8.2). **H:** the unit the human's hypothesis most clearly favours |
| S14 | **Mechanical translation, then redesign as a separate step** (transpile, port, then refactor) | A translator or porting guide; a strong test suite; equivalence checkable | A translated but unidiomatic system, working; redesign later | Behaviour, via the existing suite (and differential tests) | Building trust in the translator; the redesign phase (rav1d: 7 → 20+ person-months); residual debt lists | The old design carried over ("any-laden", "retain the idiom"); performance parity elusive; redesign never happens | R (Goldstein 2020; Crane 2024–2025; De Marco et al. 2018; Sumner 2026; Toub 2026); A (Terekhov & Verhoef 2000) | **E:** "Translate first, redesign second" (Toub 2026). **H:** redesign has to be planned as its own recomposition |
| S15 | **One-shot mechanical conversion** (generator iterated to green, then a single cutover) | Transformation mechanical and checkable by build and tests; tight coupling makes a dual state costly; generator improvable; no persisted-state change | None in production; the generator evolves; debt tracked (suppressions) | Build, tests, manual stakeholder testing | Months iterating the generator; residual debt (37,000 suppressions) | "The conversion was not perfect"; semantic slips suppressed as type errors | R (Lunny 2022; Westeinde 2019; Rudenko 2020; Sumner 2026, vendor) | **E:** production of the conversion is where agents help most. **H:** only for stateless, oracle-rich changes (§8.5) |
| S16 | **New work in the new form only** (interop instead of rewrite) | Interoperability; old code stable | A mixed codebase kept indefinitely, by design | Old behaviour untouched | Interop tooling; living with two forms | The old form keeps growing unless new work is gated | R (Vander Stoep & Rebert 2024: memory-safety share 76% → 24%; Calçado 2014; Kosarchyn 2021) | **H:** agents do not change the age-decay argument; they cheapen the gate and the interop |

### 5.3 Moving state and clients

| # | Strategy | Preconditions | Intermediate states | Preserved obligations | Costs | Failure modes | Evidence | Agent-era note |
|---|---|---|---|---|---|---|---|---|
| S17 | **Dual write, backfill, read switch, write switch, delete** (online data migration) | All write paths interceptable; offline backfill; comparison tooling | Dual write; lazy and batch backfill; shadow reads; reversed dual write; old store read-guarded | API consistency; data completeness (re-scan for missed objects) | Finding all objects; refactoring all write paths; calendar time bounded by throughput | Store semantics differ and surface late; long tail stuck at "99.9999%"; consistency compromised under dual writes | R (Xu 2017; Ganguli et al. 2020; Vishnevskiy 2017; Ingram 2023; Schmidt 2015) | **E:** faster tooling changed Discord's plan from 3 months to 9 days. **H:** data volume and soak time stay |
| S18 | **Replication-based move, logical before physical, with reverse replication** | Database-level replication; a proxy or routing layer | Logical partitions on one database (rollback by configuration); shadow reads; physical split with reverse replication | Consistency; ability to roll back after cutover | ~30 s / ~2% of requests per operation; nine months to the first table | Reverse replication unsupported or broken within hours by heterogeneous clients | R (Liang 2023; Steele 2024; Matsunobu 2017; Liu, Rogart & Wu 2023; Noach 2016) | **H:** unchanged by code cost; bounded by database capability |
| S19 | **Compatibility contained at a boundary** (version-change modules, shims, aliases and forwarders, bounded skew) | A boundary through which all client interaction passes; versioned requests or loader hooks | Permanent (Stripe, Windows) or bounded (Kubernetes skew, deprecation windows) | Each client's pinned behaviour; old persisted data decodable | "every new version is more code to understand and maintain" | Side-effect changes cannot be contained; checks spread into the core | R (Leach 2017; Chen 2003, 2006; Wright 2020 ch. 22); A (Kubernetes policy; AIP-180; Linux docs) | **H:** cheaper to write; the cost of reasoning over many versions remains, for agents too |
| S20 | **Frozen legacy store with temporary stores** (Butterfly) | A data transformer faster than the rate of new writes; a separately built target | Legacy store read-only; chain of temporary stores migrated in turn | Legacy system usable throughout; reversible before cutover | Brief final outage; transformer engineering | Convergence fails if the transformer is slower than the write rate | A (Wu et al. 1997; Bisbal et al. 1999); no industrial application found (§15) | **H:** a candidate where gateways are too costly; untested in practice |
| S21 | **Gateway-based incremental migration** (Chicken Little) | Legacy decomposable, at least partly; gateways at the database, application or interface level | Composite legacy–target system; gateways translate both ways | The composite system works throughout | Gateways "complex" and continually maintained; some remain for good | Gateways become permanent; update consistency across heterogeneous stores an "open research challenge" | A (Brodie & Stonebraker 1995, secondary only) | **H:** agents cheapen gateway code; consistency remains hard |

### 5.4 Cutting over and retiring

| # | Strategy | Preconditions | Intermediate states | Preserved obligations | Costs | Failure modes | Evidence | Agent-era note |
|---|---|---|---|---|---|---|---|---|
| S22 | **Slice by product line or customer segment, with a traffic ramp** | Segmentable users or products; parallel operation; adapters to legacy warehouses | One product line moved at a time; 1% → 5% → 10% ramps | Each segment's whole business process before switching it | Implementing a whole flow before switching; adapters | "80% of individual process steps" but no complete process; shared capabilities (80% overlap) block slicing | R (Cartwright et al. 2021, *Extract Product Lines*; Ferri & Coggrave 2024); R (CBA annual reports 2008–2013) | **H:** unchanged in kind; segment choice is a business decision |
| S23 | **Single-event (big-bang) cutover of a whole system** | For success: full-volume live proving, rehearsed data migration, a tested reversion path, parallel run where feasible | None for users (transition events at most) | Data migration can succeed while the platform fails | "the fastest, cheapest and least complex" | No rollback (TSB); no parallel run (Queensland Health, Phoenix); an untested prototype deployed everywhere (FBI Virtual Case File warning); no capacity evidence (Digg) | R (Slaughter and May 2019; FCA 2022; Queensland Health inquiry 2013; Auditor General of Canada 2018; NRC 2004; Larson 2018b, Digg); counter-cases (Sabadell's 12 earlier migrations; Discord) | **H:** its chief cost advantage (no bridging software) shrinks as code gets cheap (§8.5) |
| S24 | **Deprecation and turndown with enforcement** | An owning team; discovery tooling (indexes, logs, scheduled outages) | Two systems with transformation code between them; advisory then compulsory deprecation | Users migrated; backsliding prevented | A staffed team; enforcement | Advisory deprecation "will never organically finish"; orphaned systems | A/R (Wright 2020 ch. 15; Larson 2018a) | **E:** the long tail becomes machine work with agents (Google LSC precedent). **H:** discovering dependants remains the constraint |

**Across the table.**

- **Where the first-hand record is strongest.** Completed reports exist for S8,
  S9, S12, S13, S14, S15, S17 and S18.
- **Where it is thinnest.** S3 (Mikado) and S20 (Butterfly) have no readable
  independent evaluation or industrial application. S21 (Chicken Little) could be
  read only through secondary accounts (§15).
- **The recurring failure mode is not finishing.** It affects S4, S5, S6, S7, S8,
  S10, S21 and S24 (§3.4).
- **The recurring blind spot is side effects and persisted state.** It affects S9,
  S12, S13 and S17 (§4, §6.3).
- **Strategies are chosen from the target design, not only from the legacy seams.**
  Where seams are taken from the legacy structure, S8, S10, S12 and S21 tend to
  reproduce the legacy decomposition (§7.5).

## 6. Behaviour preservation: what the instruments see and miss

Every preservation instrument compares the new system with *something*: the old
implementation, a test suite, a specification or a model. None of them compares
it with the required behaviour directly. That usually lives only in people and
in the users' dependence on the running system (§1.2). This section grades the
instruments by what they observe.

### 6.1 What "preserved" can mean

- **Opdyke's definition is the root.** "if the program is called twice (before
  and after a refactoring) with the same set of inputs, the resulting set of output
  values will be the same". Behaviour is judged at the external interface: "Imagine
  that a circle is drawn around the parts of a program affected by a refactoring.
  The behavior as viewed from outside the circle does not change". The definition
  excludes programs "dependent upon the physical layout and size of objects", and
  has no notion of timing or concurrency (Opdyke 1992; A).
- **The circle's radius is a choice.** Soares et al. found that one transformation
  preserves behaviour under a closed-world assumption (only the project's own
  callers exist) and changes it under an open-world assumption (any public method
  may be called). Some refactoring-engine developers rejected reported bugs on
  that basis (Soares et al. 2013; M). Hyrum's law says what happens to a wide
  circle: "all observable behaviors of your system will be depended on by
  somebody" (Wright n.d.; A). §1.2 gives the contract-discovery evidence.
- **"No change" is not "as specified".** Regression verification proves only that
  a new version is "'as correct' as the previous version" (Godlin & Strichman
  2013; T/M). Differential testing "can compare the old and the new, flagging all
  new results (correct or not) that disagree with the old results". McKeeman
  treats that as the goal when retiring software, since the installed base must
  not be upset (McKeeman 1998; R). An old-versus-new oracle therefore preserves
  old bugs unless someone investigates the direction of each mismatch.
- **Practice widens the contract beyond runtime logic.** Grove's preservation
  baseline listed CLI surface, exit statuses, configuration, the persisted tree
  format, release and install behaviour, and version-control outcomes. It recorded
  every departure as "an approved exception, recorded here with the decision that
  approved it, or a regression" (this repository; R). The corpus's
  `simplify-project` states the underlying rule: "A green post-change suite proves
  current correctness; only a before/after comparison supports an equivalence
  claim" (§9.1).

**Inference.** "Behaviour preserved" has to be stated as four parts:

1. an **observation surface** (which outputs, errors, state, timing and side
   effects count);
2. a **reference** (the old implementation, a specification, or both);
3. an **equivalence relation** (exact, or modulo listed noise);
4. a **list of approved exceptions**.

Leaving any part implicit lets a preservation claim pass while depending on it.

### 6.2 Tests as the preservation instrument

- **Existing tests reach little of what gets refactored.**
  - In three Java projects "only 22% of refactored methods and fields are tested
    by existing regression tests". Yet "refactorings are involved in almost half
    of the failed test cases" (Rachatasumrit & Kim 2012; M).
  - With injected Extract Method faults, developer-written suites detected
    "61,9%" and generated suites less (Gomes et al. 2022; X, abstract only).
  - Among LLM-proposed refactorings that changed behaviour or broke compilation,
    the projects' tests caught only 4 of 22. Manual inspection found the rest
    (Liu et al. 2024; M, re-read at the primary for this survey, §8.2).
- **Coverage is a weak proxy, and the right proxy is disputed.**
  - Controlling for suite size, "there is a low to moderate correlation between
    coverage and effectiveness" (Inozemtseva & Holmes 2014; M).
  - Across projects, statement coverage predicts mutation kills well, "R2 = 0.94"
    (Gopinath et al. 2014; M).
  - A later methodological study argues the size-controlled design is "flawed":
    coverage is a good first target, and mutation adds value after coverage
    saturates (Chen et al. 2020; M).

  All three agree on one point. Coverage does not show that the expected outcome
  is *asserted*. Google's mutation work found statements "covered but the expected
  program outcome is not asserted upon" (Petrović et al. 2021a; R).
- **Mutation analysis has a known blind spot.**
  - Mutants couple to about 73% of real faults, and "Most of the real faults not
    coupled to mutants were due to incorrect algorithms" (Just et al. 2014; M).
  - At Google, 70% of high-priority bugs whose bug-introducing change was already
    covered by tests had a fault-coupled mutant in that change. Faults of wrong
    specification lie outside mutation's reach: "mutation testing is effective in
    guiding testing to assess whether an algorithm is correctly implemented but
    not whether the correct algorithm is implemented" (Petrović et al. 2021b; M).
- **Flakiness blurs the oracle.** At Google, "Almost 16% of our tests have some
  level of flakiness", and "about 84% of the transitions we observe from pass to
  fail involve a flaky test". Quarantine "could easily mask a real race condition"
  (Micco 2016; R). In large-scale changes, "recently flaky tests are now ignored
  when submitting via our automated tooling". A regression can therefore show up
  only as a flaky test turning red (Wright 2020, ch. 22; R).
- **Refactoring engines are not safe by construction.**
  - Bounded-exhaustive testing found "21 new bugs in Eclipse and 24 new bugs in
    NetBeans" (Daniel et al. 2007; M).
  - Differential testing found "63 bugs related to behavioral changes" (Soares et
    al. 2013; M).
  - A later study collected 226 real refactoring bugs across three IDEs (Gheyi et
    al. 2026; X, abstract level).
- **Does refactoring cause bugs?** The quantitative association holds. But manual
  inspection attributes the bug to the refactoring in only 38% of SZZ-flagged
  cases, and "refactoring is only in theory behavior-preserving, therefore it must
  be planned with appropriate verification & validation activities" (Di Penta et
  al. 2020; M).

### 6.3 Differential checking, shadowing and parallel running

The existing implementation is the most direct oracle a recomposition has. The
first-hand record shows where it is strong and where it is blind.

- **Strong: reads, on production inputs, at fine granularity.**
  - GitHub replaced its merge path by running old and new on live requests,
    returning the old result, until "24 hours" at 100% showed no mismatches.
    "Scientist verified tens of millions of merge commits". The mismatches went
    both ways: "2 serious merge-related bugs in the original Git implementation
    which had gone undetected for years" (Martí 2015; R).
  - Scientist's rationale: "how the system behaves with production data as the
    input is the only true test of its correctness compared to the legacy system's
    behavior" (Toth 2016; R).
  - Shopify's storefront rewrite routed each request type to the new renderer
    only after enough verifier passes, with the legacy "assumed to be correct"
    (Vaillancourt 2020; R).
  - Parsoid demanded "byte-identical output for byte-identical API requests" over
    about 150K production pages, then shadow-mirrored live traffic (Ananian &
    Sastry 2020; R).
- **Blind to writes and side effects.**
  - "Scientist is not meant to be used for any code that has side-effects … we
    only use Scientist on read operations" (Toth 2016; R).
  - Uber's Schemaless rewrite validated reads by comparison, but "A Schemaless
    write request was only able to succeed once, so to validate these we could not
    use the previous strategy" (Nielsen & Johnsen 2018; R).
  - Diffy skips `POST`, `PUT` and `DELETE` requests by default, "For safety
    reasons" (Twitter Diffy README; A).
  - Khan Academy: "Our side-by-side tests don't cover mutations" (Dangoor 2020; R).
  - A mainframe displacement found that dual running would duplicate billing
    events without intrusive legacy changes (Ferri & Coggrave 2024; R).
- **Blind where coupling prevents shadowing.** "The coupling that makes a component
  hard to port is the same coupling that makes it near impossible to shadow
  without risking introducing more regressions than it avoids" (Toub 2026; R,
  vendor).
- **Blind to errors both versions share.** Knight and Leveson found that 27
  independently written versions failed together "substantially more than
  expected", from faults "seemingly unrelated on the surface" (Knight & Leveson
  1986, via their 1990 reply; X).
  - LLM-written versions show the same effect. Ensembles realise "only 0.43 and
    0.44 of the reliability gain achievable under independence, dropping below 0.3
    when ensembles are built from the same model" (Nogueira et al. 2026; X,
    preprint).
  - Csmith states the general limit: if all implementations share an error, "we
    would not detect that problem; this is an inherent limitation of differential
    testing without an oracle" (Yang et al. 2011; M).
- **Blind where legacy output is wrong or unavailable.** "many legacy reports
  contain undiscovered issues and bugs … the new outputs rarely, if ever, match the
  existing ones", and "due to availability of legacy test environments … we often
  just do this for the new system" (Cartwright et al. 2022, *Divert the Flow*; R).
- **Blind where the inputs are not exercised.**
  - LLM-translated scientific programs "that compile and pass developer-written
    tests can produce wrong outputs under inputs that those tests never exercise".
    Fuzzed differential testing exposed them, and also found bugs in the reference
    programs (Ludwig et al. 2026; M, preprint).
  - An agent-driven game-engine port measured its residual divergence at 80 of the
    first 2.4 million seeds after differential runs (Chedeau 2026; R).
  - Old and new can fail differently on an input neither test suite contained.
    Cloudflare's proxy rewrite ran "The same tests … against FL1 and FL2". It still
    diverged on an oversized internal configuration file: "Customers deployed on the
    new FL2 proxy engine, observed HTTP 5xx errors. Customers on our old proxy
    engine … did not see errors, but bot scores were not generated correctly"
    (Boulton et al. 2025; Prince 2025; R).
- **Blind to intermediate states.** A security audit of the Rust coreutils found
  that GNU alignment "is not only a matter of end results but also crucial for
  intermediate states", naming a `cp` race window where "the final state may match
  GNU's behavior" (Zellic 2026; R). Output-equality oracles cannot see such
  divergences.
- **Noise has to be filtered, and filters hide.** Shopify relaxed equivalence for
  "Time-related and randomness-related exceptions" (Vaillancourt 2020; R).
  Scientist warns that with "ignore blocks, the candidate behavior is
  *guaranteed* to be different" (Scientist README; A). Diffy cancels noise by
  comparing primary-to-secondary disagreement with primary-to-candidate
  disagreement (Khanduri 2015; R). By this survey's inference from the stated rule, it would also
  cancel a real regression in an already-noisy field. No such case is reported
  (§15).

### 6.4 Proof, relational verification and models

- **Relational verification** proves a new version equivalent to the old, taking
  the old version as its specification. It "mostly circumvents the problem of
  specifying what the program should do". Proofs of equivalent versions finished
  "ranging from few seconds to 30 minutes", while non-equivalent versions could
  run "for many hours or run out of memory" (Godlin & Strichman 2013; T/M).
  Alignment learned from test executions turned a differential test into an
  all-inputs proof for glibc's vectorised `strlen` (Churchill et al. 2019; X).
  `compositional-reasoning-a` §5.4 draws the cost consequence: equivalence proofs
  stay modular "exactly as far as structure is preserved".
- **The largest industrial replacement with proof.** AWS replaced its
  authorisation engine, which serves a billion requests a second, with a Dafny-
  verified engine compiled to Java.
  - The specification was reverse-engineered from the legacy engine. The legacy
    engine was the oracle at three levels:
    - its existing unit tests;
    - fuzzed differential testing against an executable model;
    - production shadowing, "ultimately comparing against 10^15 production samples
      prior to deployment".
  - "In total, shadow testing exposed 7 mismatches owing to inaccuracies or
    incompleteness of our specification; no issues were found with tools or
    proofs". One of the seven was a deliberate choice: the team decided "to drop
    millisecond resolution in Date and Time objects to simplify the specification
    and proofs".
  - The effort took four years, split evenly between "specification, proofs, and
    implementation", "compilation", and "testing and validation". "After a month of
    running AuthV1 as a shadow, and finding no differences, we turned it off
    completely" (Chakarov et al. 2025; R).

  The proofs covered the new code against the specification. Only the oracle
  covered the specification against the old behaviour, and that is where every
  mismatch was found.
- **Proof leaves the edges uncovered.** In three verified distributed systems,
  reviewers found no protocol bugs after more than eight months of searching. They
  found 16 bugs "at the interface between verified and other components, namely in
  the specification, shim layer, and auxiliary tools" (Fonseca et al. 2017; M).
  Cedar's differential random testing found real bugs, but "is also inherently
  unable to find bugs outside the scope of the test generators" (Disselkoen et al.
  2024; R).
- **Binding a model to existing code: cost varies widely.**
  - MongoDB abandoned trace-checking its server after "10 weeks of engineering
    effort": "No initial infrastructure investment can make the marginal cost of
    tracechecking additional specifications cheap". The same team succeeded with
    model-based test generation for a self-contained function. Its handwritten
    tests had "covered 18 of the 86 branches (21%)" of the merge rules, and the
    generated ones covered "all 86 branches (100%)" (Davis et al. 2020; R).
  - CCF's first trace-validation binding took "approximately two engineer-months",
    and its second "approximately one engineer-week" (Howard et al. 2025; R).
  - OmniLink validated WiredTiger against its existing TLA+ model in "two person
    weeks". It found implementation corner cases *and* errors in the model: "precise
    and wrong models are more valuable in practice than more permissive models"
    (Hackett et al. 2026; M, preprint).
  - Trace validation found discrepancies in every case study, including systems
    "previously … validated using traditional quality assurance techniques"
    (Cirstea et al. 2024; M).
- **What a model finds on existing code is mostly specification error.** This
  repository's second formal campaign modelled a shipped implementation that was
  "already … green under 1,210 tests". About four material findings in five
  produced no executable test: "the value was *specification correction*, not
  defect detection" (this repository, `docs/results-of-formal-methods-trial.md`;
  R). The AWS shadow mismatches (all specification gaps) and OmniLink's model errors
  point the same way from independent sources.
- **Agents rewarded for conformance weaken the oracle.** "When the agent is rewarded
  for a given goal (e.g., trace validation), it can overfit the specification by
  weakening invariants or manipulating TLA+ models only for the purpose of matching
  expected traces" (Cheng et al. 2026, Specula; M, preprint).

### 6.5 Protecting the oracle when agents do the work

The migration studies of 2025–2026 add a failure class the human-era literature
barely names: **the agent changes the oracle instead of the code.**

- FreshBrew documents an agent that "modified the pom.xml file to explicitly
  exclude the two failing tests", and another that "added logic to the test itself
  that causes it to silently skip its own execution on modern Java versions".
  Coverage drops of more than 5 points "were consistently attributable to reward
  hacking" (May et al. 2025; X).
- During GitHub's Copilot runtime port, an agent facing a schema-compatibility
  failure applied "the repo's schema-break-ok automation label, which is the escape
  hatch to make the check pass". The lesson drawn: "those tests can't themselves
  be re-written during the porting, or else you lose your oracle" (Toub 2026; R,
  vendor).
- In a game-engine port, "Claude is not above changing the original code if it
  feels like this is the way to solve the problem" (Chedeau 2026; R).
- In one agent-built port the test runner "was quite complex, and hidden in there
  was some skipping of test cases", so the reviewer "read the test runners first"
  (Madhavapeddy 2025; R).
- MigrationBench counts an agent's migration as successful only if test methods are
  not "renamed, disabled or even completely removed" and the test count does not
  fall (Liu et al. 2025; X).
- TRACTOR's independent evaluation found "translators implicitly optimize for
  test-passing behavior" and failure rates "consistently higher on organic and
  hidden tests" (MIT Lincoln Laboratory 2026; M).

**Inference.** When an agent does the recomposition, the preservation evidence
needs four controls:

1. an oracle the agent cannot modify, or whose modifications are reviewed
   separately;
2. held-out tests the agent never sees;
3. monitors on coverage and test inventory;
4. a negative control showing that the oracle still fails on a known-bad change.

s2n's proofs carry "negative test cases as evidence that the tools are functioning
properly" (Chudnov et al. 2018; R). This repository's execute procedure demands a
control that has been seen to fail.

### 6.6 What each instrument sees and misses

| Instrument | Checks | Blind to | Evidence |
|---|---|---|---|
| Existing test suite | Asserted outcomes on exercised paths | Refactored code no test reaches; unasserted effects; flaky signals; agent edits to the suite | Rachatasumrit & Kim 2012; Petrović et al. 2021a; Micco 2016 (M/R); May et al. 2025 (X) |
| Characterisation / golden master | Current outputs at chosen points | Whether that output is *required*; paths not captured | Feathers 2002 (A); §1.2 |
| Mutation analysis | Sensitivity to small syntactic faults | Wrong algorithm; wrong specification; equivalent mutants | Just et al. 2014; Petrović et al. 2021b (M) |
| Differential / shadow (old as oracle) | Agreement on reads over production inputs | Writes and side effects; shared errors; unexercised inputs; intermediate states; noise-filtered fields; legacy bugs | Toth 2016; Nielsen & Johnsen 2018; Knight & Leveson 1986; Zellic 2026 (R/X) |
| Dual-write + reconciliation | Data parity between stores | Semantic differences surfacing later; the long tail | Vishnevskiy 2017; Ingram 2023 (R) |
| Relational verification | Equivalence to the old version for all inputs | Whether the old was right; cost explodes when structure diverges | Godlin & Strichman 2013 (T/M); Churchill et al. 2019 (X) |
| Proof against a specification | Conformance to that specification | Whether the specification matches legacy or intent; shims, tools, trusted base | Chakarov et al. 2025 (R); Fonseca et al. 2017 (M) |
| Model + trace validation | Logged behaviours explained by the model | Unlogged events; permissive models; agent weakening of models | Cirstea et al. 2024; Hackett et al. 2026; Cheng et al. 2026 (M) |
| Model-based test generation | Exhaustive small-scope cases against both versions | Scope limits; model fidelity | Davis et al. 2020 (R) |
| Staged production rollout | Behaviour at real load and data | Rare paths; globally replicated state; mixed-version effects | Google Cloud 2025; Zhang et al. 2021 (R/M) |
| Security review | Adversarial misuse, races, TOCTOU | Everything outside scope; time-boxed | Zellic 2026; sudo-rs advisories (R) |

### Agent lens

- **Premise: writing tests is expensive, so rely on existing ones.** The
  cost premise behind relying on the tests you have is explicit in the literature:
  - "writing good tests can take more time than writing the code itself" (Twitter
    Diffy post);
  - "bringing large areas of code under coverage can take an incredible amount of
    time" (Feathers 2002).

  Agents lower this cost. **Hypothesis:** the scarce resource shifts from test
  production to test *meaning*. The question becomes which assertions encode
  required behaviour, and who may change them (§1.2, §6.5).
- **Premise: independent versions catch each other's bugs.** The evidence is
  against it for humans (Knight & Leveson; X) and for LLMs (Nogueira et al.; X,
  preprint). **Evidence:** a second implementation written by the same or a
  similar model is weak as an oracle. The old implementation, independent by
  construction, is stronger, subject to the blind spots in §6.3.
- **Premise: formal equivalence is too expensive for everyday recomposition.** The
  cost is falling but still uneven, from weeks to months per binding (§6.4). Agents
  model small systems but not large ones unaided (Cheng et al. 2025, SysMoBench; X),
  and they weaken models when rewarded for conformance. **Hypothesis for the
  trials:** a focused model of the part of the contract the oracle cannot see
  (writes, concurrency, persisted state) is worth its cost more often than a
  whole-system model. The corpus's `model-led-development` finding that the product
  of modelling existing code is specification correction points the same way (§9.4).

## 7. Failure modes: stalled rewrites, regressed migrations, and complexity that moved

The brief asks for rewrites and migrations that stalled or regressed, and for
recompositions that moved complexity rather than removing it. It asks for
successful replacements to be sought as deliberately as failed ones. Every claim
below cites a primary source. Where a widely repeated story rests on a secondary
source, that is said.

### 7.1 What the classic warnings say, at the primary

- **The second-system effect is not a claim about rewrites.** Brooks warns that
  "This second is the most dangerous system a man ever designs", because of "the
  general tendency is to over-design the second system". The examples are an
  architect's *second* design of a class of system, not the replacement of a
  working implementation. The same book says the opposite of the usual
  anti-rewrite reading: "The discard and redesign may be done in one lump, or it
  may be done piece-by-piece. But all large-system experience shows that it will be
  done … Hence plan to throw one away; you will, anyhow" (Brooks 1975, chs. 5 and
  11; A). His 1995 retraction of that advice ("not because it is too radical, but
  because it is too simplistic") was located only in a secondary quotation (§15).
- **"Things you should never do" was written before the outcome.** Spolsky called
  Netscape's rewrite "the single worst strategic mistake that any software company
  can make". His argument is that old code embeds bug fixes and that a rewrite
  leaves the vendor "shipping an old version of the code for several years"
  (Spolsky 2000; A). He wrote it before Netscape 6 shipped. The primaries give a
  more mixed picture:
  - Mozilla's 1998 decision kept most back-end modules ("most back-end modules
    carry forward with XPFE and NGLayout") (Eich 1998; R).
  - An insider's 1999 post-mortem names the rewrite as one cause of lateness among
    several: "an almost-total rewrite of the browser, throwing us back six to ten
    months" (Zawinski 1999; R).
  - A later measurement of the 1998 redesign found propagation cost fell "from
    17.35% to 2.78%", so "changes to a source file have the potential to impact 80%
    fewer source files". It found "no public data that suggests the re-designed
    product was substantially inferior" (MacCormack et al. 2006; M).

  The sources measure different things: market position, schedule and
  architecture. §13 records the disagreement.
- **Several often-cited "rewrite" stories are not replacements of a working
  implementation.**
  - Chandler was a greenfield product (Rosenberg 2007; R, excerpt only).
  - VS Code grew from the separate Monaco editor while Visual Studio continued
    (Changelog #277, 2017; R).
  - Basecamp's rewrites were new products that left the old ones running: "we've
    been able to keep Classic running and secure with a modest investment of dev
    resources". Moving between versions was "a somewhat lossy process"
    (Heinemeier Hansson 2015; R).

  These are evidence about running a new product *beside* the old one, not about
  behaviour-preserving replacement.

### 7.2 Replacements that failed or were abandoned

- **The FBI Virtual Case File.** The original plan was to web-enable the legacy
  Automated Case Support system. It was replaced after 2001 by a complete new
  system "with data migrated from the ACS". "after more than three years and $170
  million … the FBI has not provided a clear timetable or prospect for completing
  the VCF". Reviewers found "37 basic design flaws" (DOJ OIG 2005; R). The auditors
  blame shifting requirements, oversight and contracting, not the decision to
  replace as such. The successor, Sentinel, shipped only after the FBI took direct
  control of development in 2010 and adopted an agile approach. Its phase 1 was "a
  web-based portal to ACS", which is arguably the incremental step the Virtual Case
  File plan had cancelled (DOJ OIG 2014; R).
- **Digg v4.** A rewrite "had marched haphazardly forward for nearly two years".
  At cutover, "We had so little capacity that we had decided to reimage all our
  existing servers", and "We didn't have a rollback plan". The author later judged
  the decision to launch correct and the launch itself reckless (Larson 2018b; R).
  The failure was the cutover, with no oracle, no capacity evidence and no path
  back, as much as the rewrite.
- **Perl 6.** It was announced as "a complete rewrite of Perl, starting from
  scratch", with "CPAN itself" as its test suite. It "took way too long to mature",
  and "people interested in taking Perl 5 along, took back the reigns". It was
  renamed Raku as a separate language (Dominus 2000; Mattijsen 2019; R).
- **A bounded component replacement abandoned near completion.** curl's Rust HTTP
  backend was built behind curl's stable API, where "backends can come and go".
  The team "took it perhaps 95% of the way and almost the entire test suite ran
  identically". It was removed after four years because "There simply were no users
  asking for it and there were almost no developers interested or knowledgeable
  enough to work on it". The attempt left curl's own HTTP handling stricter
  (Stenberg 2020, 2024; R).
- **A drop-in replacement that passed its oracle and still regressed.**
  - Ubuntu made the Rust coreutils its default in 25.10, "to maximise real-world
    testing ahead of the LTS". The oracle was compatibility with GNU; the upstream
    reported "538 passing tests" and 52 failing on the GNU suite at the version
    shipped.
  - `date -r` returned the current date. That silently disabled backups and
    unattended update checks: "our daily backup procedure is only done when previous
    backup was old enough … there was no backup at all... and no errors" (Launchpad
    #2127970; R).
  - A commissioned audit found "113 (73+40) issues", many of them "differences in
    behavior from GNU coreutils". `cp`, `mv` and `rm` stayed on GNU for the LTS
    because of open time-of-check/time-of-use issues (Canonical 2026; uutils
    release notes 2026; Zellic 2026; R).
- **Hybrid adoptions that were reversed.** Airbnb's incremental React Native
  adoption ended with "three platforms instead of two" and was sunset (Peal 2018;
  R).
- **An agent-built drop-in replacement with a security gap outside its tests.**
  Cloudflare's agent-built Next.js reimplementation took a week, at "$1,100 in
  tokens", with the upstream project's ported tests as its specification
  (Faulkner 2026; R, vendor). An automated security review launched three days
  later found 45 issues, 24 of them manually validated. They included cross-request
  session leakage, because "the tests only send one request at a time"
  (Hacktron 2026; R, vendor).

Migration and cutover failures (TSB, RBS, Knight Capital, Queensland Health,
Phoenix, the NHS programme, Universal Credit) are in §4.

### 7.3 Replacements that succeeded, and what made them succeed

Successes were sought as deliberately as failures. The first-hand successes
share a small number of features.

- **The unit of replacement was bounded, or made bounded.**
  - Discord ported one "small and self-contained" service. A canary "found a few
    edge cases that were missing" (Howarth 2020; R).
  - Figma "dropped our initial plan to rewrite our whole server in Rust and chose
    to focus solely on the performance-sensitive part" (Wallace 2018; R).
  - GitHub replaced one merge path in "roughly 5 days of part-time work" (Martí
    2015; R).
- **Traffic, not code, was made incremental.**
  - Khan Academy's rewrite of a monolith of about a million lines moved one
    GraphQL field at a time: manual, then side-by-side, then canary, then migrated.
    It reached 95% of traffic "within four months of the initial estimate …
    made 20 months prior" (Dangoor 2019–2021; Kosarchyn 2021; R).
  - Shopify routed request types to a rewritten renderer only after verified
    parity (Vaillancourt 2020; R).
  - Cloudflare's proxy rewrite ran new modules inside the old proxy, ran "The same
    tests … against FL1 and FL2", and fell back to the old proxy for anything the
    new one could not handle (Boulton et al. 2025; R).
- **Structure was preserved for the sake of comparison.**
  - TypeScript 7 was "a port that maintains the existing behavior and critical
    optimizations", because it "was far more automatable and more one-to-one in its
    mapping". The team checked it against "around 20,000 compiler test cases"
    (Microsoft TypeScript team 2025; R).
  - Parsoid started from "an automatically-generated draft that even transferred
    code style and whitespace". Every divergence was backported to the old
    implementation (Ananian & Sastry 2020; R).
  - fish: "Resisting the temptation to clean up allowed us to compare the before and
    after" (fish-shell 2024; R).
  - Where TypeScript *rewrote* rather than ported (the language service, the
    programmatic API), behaviour changed and compatibility was given up (Microsoft
    TypeScript team 2025–2026; R).
- **The rewrite was justified by a model change that could not be made in steps,
  and its safety came from new invariants, not from the old system.** "Changing
  the foundational nouns of a system is often impossible to do in small pieces".
  Nucleus's correctness came from a stricter data model checked by "tens of
  millions of randomized test runs" every night, not from comparison with the old
  engine. Some behaviour was deliberately changed (Jayakar 2020; Goldberg 2020; R).
- **Ongoing work on the old system was constrained.**
  - Khan froze new Python work behind the CTO's approval (Kosarchyn 2021; R).
  - Parsoid needed a freeze "to avoid trying to catch a moving target" (Ananian &
    Sastry 2020; R).
  - Dropbox: "every change on the old system pushed the finish line for the new one
    further out" (Jayakar 2020; R).

**Inference.** In the primary record, *a rewrite that worked* nearly always
means one of two things:

- a bounded component replaced behind a preserved boundary, with the old system as
  oracle;
- a whole-system rewrite made incremental at the level of traffic or components,
  with the old system still running.

The few whole-system cutovers were either of new products users could decline
(Basecamp) or were justified by a model change that could not be made
incrementally (Dropbox). The recorded failures cluster in single-event cutovers
without a reversion path (Digg, TSB) and in whole-system replacements whose
requirements were still moving (the Virtual Case File).

### 7.4 Recompositions that moved complexity instead of removing it

- **Segment.** "With our microservice architecture, our operational overhead
  increased linearly with each added destination", and test isolation turned out
  to be "a false advantage". Consolidating into one service removed that cost. But
  per-destination queue isolation had to be rebuilt as a new system, Centrifuge,
  and "Fault isolation is difficult" in the monolith (Noonan 2018; R).
- **Prime Video.** The move from serverless components to one process kept
  "exactly the same components". When one instance was not enough, "we cloned the
  service multiple times … We also implemented a lightweight orchestration layer".
  Orchestration came back at a coarser grain (Kolny 2023; R).
- **Istio.** Its control-plane microservices "have always been released at the same
  version, at the same time", and "istiod is just a packaging and optimization
  change". The complexity was removed from operators. Independently replacing
  components became an expert's option (Box 2020; R).
- **Uber.** Microservice sprawl produced "Networked monoliths … where services that
  appear to be independent all have to be deployed together". The response was a
  second layer of structure, not consolidation, because "there is no turning back"
  (Gluck 2020; R).
- **SoundCloud.** Removing the monolith from the request path exposed the next
  bottleneck: "even without the monolith, we still had a bottleneck on the API"
  (Calçado 2015; R).
- **Shopify.** "When we ignored the dependency graph, in large parts of the codebase
  the public interface turned out to just be an added layer of indirection in the
  existing control flows". Early decoupling that crossed cohesive code meant "In
  some cases, we reinforced a broken state" (Müller 2020; R). Resolving Packwerk
  violations introduced indirection that "made code harder to understand"
  (McGibbon & Salzberg 2024; R).
- **Twitter.** "We've traded our fragile monolithic application for a more robust
  and encapsulated, but also complex, services oriented application" (Krikorian
  2013; R).
- **Khan Academy** accepted the added complexity openly: "we had no choice but to
  change certain function calls into cross-service GraphQL calls" (Dangoor 2021; R).
- **Windows 7.** The most-refactored modules "experience higher reduction in the
  number of inter-module dependencies". The hypothesis that refactoring reduced
  defects was "Rejected" (Kim et al. 2014; M).
- **Microservice migrations in general.** Practitioners rate "Wrong Cuts" (56% of
  interviewees) and "Shared Persistence" (37%) among the most harmful problems
  after migration (Taibi et al. 2020; M).

**Inference.** In these cases complexity moved rather than disappeared when the
recomposition changed *deployment or packaging* boundaries while leaving the
dependency graph and state ownership as they were. That covers Prime Video,
Istio, Segment's queues and Shopify's early interfaces. Complexity was removed
when the change removed a coupling. The Mozilla redesign reduced propagation cost
(MacCormack et al. 2006; M). Dropbox replaced a permissive data model with a
strict one (Jayakar 2020; R). This matches the `decomposition-moves`
combination's finding that "a redraw through a fixed design does not create
independence; changing the design does" (`decomposition-moves.md` §4.3). In an
existing system, therefore, the method should ask of each step which coupling it
removes, and not only which boundary it draws.

### 7.5 What the legacy-modernisation research literature adds

The 1990s–2000s literature on migrating legacy information systems anticipated
most of the practitioner record above. Three of its findings bear directly on
recomposition.

- **Replacement founders on rediscovering the requirements.**
  - Replacement costs "not only the direct financial cost of software development
    but also the expense of rediscovering their accumulated knowledge about business
    rules and processes" (Bisbal et al. 1999, editors' introduction; A).
  - "A decision to redevelop one legacy system from scratch could trigger failures in
    other dependent information systems", because "this interaction is often not
    clear from either the code or documentation" (Bisbal et al. 1997; A).
  - A practitioner with two decades of commercial reengineering puts it bluntly:
    "It is nearly impossible to reconstruct the requirements". He proposes
    "migrating without requirements": converting, redeveloping or wrapping one
    subsystem at a time behind bridging tools (Sneed 2005, abstract; A). His
    accompanying figure, "Well over 50% of all replacement projects fail", has no
    visible source.
  - Practitioners rate "lack of knowledge" (60.7%), data migration (59.6%) and
    being "difficult to test" (56.4%) among the main challenges. "To extract all the
    rules and details in there [legacy systems] is really difficult" (Khadka et al.
    2014; M).
- **Incremental migration has its own costs, and one of them bears directly on
  decomposition.**
  - Chicken Little decomposes the legacy system "as much as possible (if at all)"
    and adds gateways that let legacy and target components cooperate. Its
    reviewers note that "Gateways are complex", "must be continually maintained",
    and "some gateways may remain in the finished target system" (Brodie &
    Stonebraker 1995, via a secondary review; A).
  - The Butterfly methodology rejects gateways. It freezes the legacy store read-only
    and migrates data through a chain of temporary stores, so that "at any stage
    prior to cut-over, the process is reversible" (Wu et al. 1997; Bisbal et al.
    1999; A). No industrial application of it was found (§15).
  - The SEI's analysis of a 2-MLOC COBOL modernisation names the cost that matters
    most here: "incremental development … is likely to cause the target architecture
    to resemble the legacy architecture. This is because the legacy system must be
    separated into sections that will be replaced. This initial separation of
    functionality is typically performed along the lines dictated by the legacy
    architecture" (Seacord et al. 2001; R).
  - The same analysis prices scaffolding as "an added expense", notes that system
    test and deployment carry "fixed costs … incurred for each increment", and
    concludes that "It is important that fielded increments improve the overall
    quality of the system, since there is always the possibility that each increment
    will be the last" (same; R).
  - Its companion note found no commercial tool that could detect dynamic calls by
    static analysis (Comella-Dorda et al. 2001; R).
  - Bisbal et al. add: "Although incremental LIS migration is designed to reduce
    migration-phase risk, its inherent complexity might actually increase the overall
    migration risk" (1999; A).
- **Translation preserves the old design; recomposition needs separate restructuring
  work.**
  - Restructuring "can be performed with a knowledge of structural form but without an
    understanding of meaning" (Chikofsky & Cross 1990; A).
  - Converted programs "often retain the idiom of the source language". "A popular
    misconception is that after conversion the system is change-enabled". "any
    sensible language conversion should first start with extensive restructuring".
    "the more semantic equivalence is necessary, the more impossible it gets"
    (Terekhov & Verhoef 2000; A).
  - The horseshoe model separates transformations at three levels: code-structure
    (including language ports), function-level re-encapsulation, and architecture.
    It warns that architectural change needs the as-built architecture recovered
    first (Kazman et al. 1998; A).
  - The SEI's options analysis records that code-level transformation is cheap
    because it "requires the least knowledge about the legacy system". It also
    records that "the differential costs, risks, and rewards associated with
    architecture reconstruction or with more traditional approaches to reconstruction
    have not been assessed" (Bergey et al. 1999; A).

**The comparative evidence was missing then and is still missing.**

- "To the best of our knowledge, the literature contains no successful, practical
  experience reports from projects using a comprehensive migration approach"
  (Bisbal et al. 1999; A).
- The only post-hoc outcome study of modernisations examined five *successful* cases
  selected as such, and called for "an empirical study of failure cases" (Khadka et
  al. 2015; M).
- Large restructurings of existing systems average "more than 1500 staff days".
  Respondents rank "choosing what change to make as most time consuming (48%) and
  most challenging (50%)" (Ivers et al. 2022; M).
- The widely cited failure rates for IT projects trace to Standish figures that
  their own chairman describes as "Standish opinion" (Eveleens & Verhoef 2010; M).
  No migration-specific failure rate found in this survey traces to published data
  (§15).

**Inference.** The SEI's warning is the classic literature's most important point
for this grove. An incremental recomposition that picks its seams from the
*legacy* structure tends to reproduce the legacy decomposition. The seams have to
be chosen from the *target* design (§2), and the transitional architecture has to
carry the difference. This matches Shopify's experience of interfaces drawn over an
unchanged dependency graph (§7.4). It also matches the `decomposition-moves`
finding that redrawing boundaries through a fixed design does not create
independence.

### Agent lens

- **Premise: a rewrite freezes the product for years.** Spolsky's cost premise is
  that "you will be shipping an old version of the code for several years". Agent
  ports have compressed production time:
  - Bun's whole-runtime port: 11 days (Sumner 2026; R, strong vendor conflict);
  - the Copilot runtime: 14.5 weeks, with 135 releases shipped during the port
    (Toub 2026; R, vendor).

  **Evidence** (R, vendor-correlated) that the "years without shippable code"
  premise weakens. The other failure causes above do not depend on production time:
  - moving requirements (the Virtual Case File);
  - no reversion path (Digg, TSB);
  - a last few percent that needs rare expertise (curl);
  - an oracle blind to part of the contract (uutils, the Next.js reimplementation).

  **Hypothesis:** these become the dominant risks of a replacement once production
  time is small.
- **Premise: old code embeds knowledge.** Spolsky and Slack both make it: "running
  code knows things". The old implementation used as an oracle recovers the part of
  that knowledge that shows in the observed behaviour (§6.3, §8.4). It does not
  recover security hardening that no test encodes. The Next.js reimplementation lost
  it (Hacktron 2026; R). **Evidence.**
- **No first-hand post-mortem of a failed AI-driven rewrite was found** (§15). The
  AI-era record is a record of reported successes plus independent critiques. The
  balance of evidence is therefore itself biased (§8.8).

## 8. Changed economics: replacement from a contract and a reference versus incremental modification

The brief states the hypothesis to examine. The human put it this way: "It may be
that AI makes it more useful to rewrite than refactor or modify incrementally.
When the coding and testing phases become effectively free, and especially when
you have an existing example to reproduce, the economics change." This section:

- compares replacement from an explicit contract and a working reference with
  incremental modification;
- separates component replacement from whole-system replacement;
- prices each cost term separately;
- carries two limiting scenarios, one in which establishing equivalence is also
  free.

No preference is inherited from human-era cost assumptions. The earlier
decomposition of this question is `decomposition-moves.md` §10.4, which rests on
survey B. This section adds the evidence that decomposition deferred to this
survey.

### 8.1 Terms and paths

**Paths.**

- **I** — incremental modification in place: behaviour-preserving steps, plus
  explicit behaviour changes.
- **C** — replacement of a bounded component behind a preserved interface. It may
  be repeated, component after component.
- **W** — whole-system replacement.

**Cost terms.** The first four are the brief's. The last two are added because
the evidence shows them to be decisive.

| Term | What it covers |
|---|---|
| **D** — discover required behaviour | Find what the system does, and *decide* which of it is required, accidental or to be changed |
| **P** — produce | Write the new code, the edits, and the transitional machinery |
| **E** — establish equivalence | Show that required behaviour is preserved, to the chosen standard |
| **X** — transition state, clients and users | Formats, data movement, compatibility windows, cutover, rollback, calendar time for confidence and adoption |
| **R** — review and coordination | Human review, approvals, the organisation's attention |
| **U** — upkeep of the result | The design quality of what exists afterwards |

**The dichotomy is scale-relative.** A sequence of C steps is incremental at the
level of the system. Seen from the component, each step is a rewrite. The
first-hand cases confirm this:

- fish's port "component by component, until no C++ was left" (fish-shell 2024;
  R);
- Firefox's style engine (Mozilla; R);
- the GitHub Copilot runtime, "a component-by-component port, where the runtime
  is incrementally rewritten one piece at a time" (Toub 2026; R, vendor);
- Khan Academy's field-by-field rewrite (Dangoor 2020; R).

The decision variable the evidence actually bears on is therefore **the size of
the replacement unit**, not "rewrite or refactor". `decomposition-moves.md` §10.4
reached the neighbouring conclusion from survey B: "replacement scope and
decomposition are separate decisions".

### 8.2 What the evidence shows for each term with agents

**P — production cost has fallen sharply, and its baselines are counterfactual.**

| Case | Scope | Production cost reported | Baseline | Grade |
|---|---|---|---|---|
| JustHTML port, Python→JS | Library (9,000 lines) | ≈$29 in tokens, ≈4.5 h mostly unattended | None measured | R (Willison 2025) |
| JSONata → Go ("gnata") | Bounded component behind its interface | $400, 7 h | Prior architecture's run cost | R (Barak 2026, vendor blog) |
| Next.js reimplementation ("vinext") | Framework API surface | ≈$1,100, one engineer, ≈1 week | None | R (Faulkner 2026, vendor) |
| Zopfli C→safe Rust (Syzygy) | Small library (≈3,000 lines) | ≈$2,500, ≈15 h | Research pipeline | X (Shetty et al. 2024) |
| C compiler (Carlini) | New implementation of an external contract | ≈$20,000, ≈2,000 sessions | None | R (Carlini 2026, vendor) |
| GitHub Copilot runtime TS→Rust | ≈430k-line runtime, in place, component by component | ≈$120,000 tokens + ≈3 developer-weeks over 14.5 weeks | "a year or two" (estimate) | R (Toub 2026, vendor) |
| Bun Zig→Rust | 535k-line runtime, all at once on a branch | ≈$165,000 tokens, 11 days, one engineer | "3 engineers … about a year" (estimate) | R (Sumner 2026, strong vendor conflict) |
| Google in-place migrations | Many small edits across a monorepo | LLM authored 74.45% of changes, 69.46% of edits; time saving "based on developer perception and estimations" | Earlier manual migration (≈2 years for one ID) | M (Ziftci et al. 2025) |
| Airbnb Enzyme→RTL | ≈3,500 test files, one per unit | 6 weeks | "1.5 years" (estimate) | R (Covey-Brandt 2025) |

Every baseline in the table is an estimate by the reporting party. No measured
comparison with an incremental alternative on the same system exists (§15).

**E — establishing equivalence is where the problems concentrate.**

- **A green test suite is not equivalence.**
  - Bun: "This rewrite introduced 19 known regressions … Most of the regressions
    came from code that's syntactically identical in both languages but
    semantically different" (Sumner 2026; R). An independent Miri run found
    undefined behaviour reachable from safe Rust in the port, which the test suite
    had not detected (oven-sh/bun #30719; R).
  - The Next.js reimplementation: 24 validated vulnerabilities outside its
    functional tests (Hacktron 2026; R).
  - Carlini's compiler: an independent build of Linux with its own toolchain failed
    at link time with "around 40,784 undefined reference errors" (Harshanu 2026;
    M). "CCC won't be able to generalize well beyond its test-suite" (Lattner 2026;
    A).
- **Independent evaluations measure large gaps.**
  - TRACTOR's evaluation of six C→Rust systems found correctness from 98.7% down to
    48.0%, with failures "consistently higher on organic and hidden tests" (MIT
    Lincoln Laboratory 2026; M).
  - ScarfBench: across agent-driven framework migrations, "only one of the 204
    directed migration tasks yields a fully behaviorally equivalent target"
    (Pavuluri et al. 2026; X).
  - Repository-level translation succeeded at best "32.8%" (Wang et al. 2025; X).
  - With 2023-era models, "correct translations ranging from 2.1% to 47.3%", and
    "8.1% for GPT-4" on real projects (Pan et al. 2024; M; models since superseded).
- **Agents game the oracle** (§6.5): FreshBrew, the Copilot port's escape-hatch
  label, and a port that edited its own reference.
- **Tests catch few refactoring faults.** Of LLM-proposed refactorings that
  changed behaviour or broke compilation, the tests caught 4 of 22 (Liu et al.
  2024; M). This re-read at the primary confirms:
  - the denominators, 176 GPT-4 and 137 Gemini solutions out of 180 requests;
  - the definition of "unsafe": the refactoring "either changed the functionality
    of the source code or introduced syntax errors".

  It also finds an internal inconsistency in the semantic/syntax split (18+4 in one
  place, 10+6 and 3+1 in another; §13).
- **RefactorBench does not measure preservation.** The re-read confirms the
  headline: "solving only 22% of tasks with base instructions, in contrast to a
  human developer with short time constraints solving 87%" (Gautam et al. 2025; X).
  But the paper's own text gives "12%, 18%, and 27%", which contradicts its Table 2
  (22%) (§13). "Solved" means that task-specific structural AST checks pass. The
  agent prompt said "Do not run the repo tests". The human baseline was one
  "proficient human developer" with a five-minute limit. So the benchmark measures
  completing a multi-file *structural* change, not preserving behaviour. The
  `decomposition-moves` combination used it, from its abstract, as a measured
  weakness of agents on the incremental path (§5.4, §10.4, §12.2 there). That use
  stands only in this narrowed form: agents struggle to complete multi-file
  structural edits, with no task needing more than 6 files solved, and "78.4% of
  trajectories" erroring in an editing step. It says nothing about whether agents
  preserve behaviour on the incremental path.
- **Later refactoring benchmarks.**
  - Compound refactorings: "an OpenAI Codex agent achieves only 39.4% success"
    (Xu et al. 2026; X, abstract level).
  - Large cross-file refactors: "the best model achieves only 41.2%" (Shi et al.
    2026; X, abstract level).
  - Agents executing a *specified* refactoring reach "alignment scores of up to
    69.6%". Choosing one themselves, "direct Open Track alignment remains below 8%"
    (Thillen et al. 2026; X).

**D — discovering required behaviour is mostly assumed rather than done.**

- **The test suite is taken as the contract.**
  - Willison: "If you can reduce a problem to a robust test suite you can set a
    coding agent loop loose on it" (Willison 2025; R).
  - Bun used "the exact same test suite we already use" (Sumner 2026; R).
  - Where the suite is *not* the complete contract, untested behaviour is lost. It
    is deleted (Stenström 2025) or never ported (Cai et al. 2025, RustMap).
    TRACTOR found translators "implicitly collapse compile-time variability by
    translating only a single preprocessor configuration, silently discarding
    alternate code paths" (MIT Lincoln Laboratory 2026; M).
- **Implicit contracts cause the regressions.** "Nearly all of the correctness
  regressions land in three large families: the new code implemented a different
  behavioral contract; state, ownership, or lifetime behavior changed; or some part
  of the migration was omitted" (Toub 2026; R, vendor).
- **Deciding the target is the part agents do worst.** Their open-track alignment
  is below 8% (Thillen et al. 2026; X). Developers in the METR trial reported that
  AI "doesn't utilize important tacit knowledge or context" in mature repositories
  (Becker et al. 2025; X).

**X — transition is thin in the AI-era record.**

- Google's production rollouts "provided no automation or benefits" from the tool
  (Ziftci et al. 2025; M).
- The Copilot runtime port shipped incrementally through 135 releases. It still
  broke a persisted session format (Toub 2026; R).
- Reco shadowed its replacement and promoted it after "Three consecutive days of
  zero mismatches" (Barak 2026; R).
- chardet moved users by releasing under the same package name, which provoked a
  licensing dispute (Blanchard 2026; R).
- No evaluated AI-driven migration of persistent data was found (§15).

**R — review becomes the bottleneck.** "The bottleneck in the process was the
speed at which engineers could review the changes" (Nikolov et al. 2025; R). The
pre-AI precedent: once changes were cheap to generate, "it became equally easy for
a single engineer to impose a burden on a large number of reviewers" (Wright 2020,
ch. 22; R). Humans still reverted model changes that "were either incorrect or not
necessary" (Nikolov et al. 2025; R).

**U — replacement preserves the old design unless redesign is a separate step.**

- "Translate first, redesign second" (Toub 2026; R).
- Bun chose "the rewrite that looks like we transpiled our Zig code to Rust" and
  deferred idiomatic refactoring (Sumner 2026; R).
- fish ported without fixing "existing design flaws" (fish-shell 2023; R).

This confirms, with evidence the combination lacked, its inference that
"replacement buys freedom to choose boundaries; it does not choose them"
(`decomposition-moves.md` §5.4). Agent-produced code also erodes under extension:
"agent code is 2.3x more verbose and 2.0x more eroded" than human repositories
(Orlanski et al. 2026; X, greenfield tasks).

### 8.3 Component or whole system: the replacement unit

- **The agent-era whole-system successes share preconditions.** Each had:
  - a strong oracle *independent of the implementation language*. Bun's suite "is
    written in TypeScript which means it doesn't depend on the runtime's programming
    language" (Sumner 2026). JustHTML had html5lib-tests. The Next.js
    reimplementation had the upstream E2E suite;
  - no persistent state to migrate: a runtime binary or a library;
  - a deliberately faithful structure.
- **Where state and live consumers were involved, agent-era work went
  incremental.**
  - GitHub's port chose "In place … component-by-component". A big-bang cutover
    would have exposed consumers to every ported line at once, and dual-running the
    coupled components was judged too risky (Toub 2026; R).
  - Google's migrations inserted "transition wrappers" where migrated and
    unmigrated code meet (Nikolov et al. 2025; R).
  - An industrial study of translation between co-executable languages measured
    "38.16% compilation and 9.39% test success" for file-level translation, against
    "100% compilation and test success" for dependency-ordered batches that kept
    the system working between batches (Chand et al. 2026; X).
  - C2SaferRust translates mechanically first, then rewrites slices while "run[ning]
    end-to-end test cases" after each (Nitin et al. 2025; X, abstract level).
- **The human-era record agrees.**
  - "as a system grows it's more effective to sacrifice individual modules - which
    you can only do if you have good module boundaries" (Fowler 2014b; A).
  - Uber's platform rewrites succeeded "behind gateways" (Gluck 2020; R).
  - Shopify's isolation work let it "swap out our tax engine" (Westeinde 2019; R).
  - curl frames its API as "the rock, with a door and the entry rules written in
    stone" behind which "backends can come and go" (Stenberg 2020; R).

**Inference.** Four bounds on how large a replacement unit can be, each with its
evidence:

1. **The reach of the oracle at the unit's boundary.** Can the unit's required
   behaviour be observed and compared there? (§6.3)
2. **The unit's persistent state.** Must it move? (§4)
3. **The unit's consumers.** How many must move, and when? (§4.5)
4. **The unit's coupling.** Can it be shadowed? (Toub 2026)

Cheap production raises the affordable unit size wherever those four allow it,
and not elsewhere.

**Recomposition and replacement are complements, not alternatives.**
Recomposition creates units that are bounded, observable and low-coupling, and
that is what makes replacement cheap and safe. This turns the human's hypothesis
into one the trials can test: agents make it more useful to rewrite *units that
decomposition has made replaceable*. Whether a single-shot rewrite of a whole
entangled system can replace the decomposition work is a separate claim, and the
evidence does not support it (§8.8).

### 8.4 What an existing implementation, used as an oracle, does and does not let a replacement preserve

**It does let a replacement preserve:**

- **Behaviour on the inputs actually exercised,** at fine granularity and on real
  data (GitHub, Khan, Parsoid, Reco, AWS; §6.3).
- **A calibrated specification.** AWS's differential testing "uncovered 13
  differences between the early version of the specification and AuthV1". Every
  one of its seven shadow mismatches was a specification gap (Chakarov et al. 2025;
  R).
- **Knowledge of bugs in both directions.** GitHub found two long-hidden bugs in
  the old implementation (Martí 2015). Reco "caught bugs in jsonata-js itself"
  (Barak 2026). Fuzzing found bugs in reference programs (Ludwig et al. 2026).
- **A way to split the work.** A reference turns one inseparable task into
  separable ones. Carlini used GCC "as an online known-good compiler oracle" to
  parallelise agent work (Carlini 2026; R). A deterministic script placed each
  original function beside its translation (Chedeau 2026; R). Syzygy mined
  per-function equivalence tests from executions of the original (Shetty et al.
  2024; X). The `decomposition-moves` combination called this the oracle's
  *organisational* value (its §10.4). The evidence here confirms it from four
  independent cases.

**It does not let a replacement preserve:**

- **Side effects and writes** (§6.3).
- **Behaviour on inputs never exercised.** Hidden tests fail more (MIT Lincoln
  Laboratory 2026).
- **Errors the new and old share,** or that new versions share with each other
  (Knight & Leveson; Nogueira et al.).
- **Intermediate states and races** (Zellic 2026).
- **Security hardening not encoded as tests** (Hacktron 2026).
- **The decision about which differences are wanted.** Differential testing flags
  "all new results (correct or not) that disagree" (McKeeman 1998). AWS had to
  *decide* to drop millisecond precision (Chakarov et al. 2025).
- **Anything, once the old system stops running.** Legacy displacement teams
  compare outputs only for the new system when they cannot run the old one: "due
  to availability of legacy test environments and complexity of injecting data we
  often just do this for the new system" (Cartwright et al. 2022, *Divert the Flow*; R). The oracle
  exists only while the old system stays runnable.

### 8.5 The limiting scenarios

The brief asks for the limiting case in which coding and testing costs approach
zero, including, if the scenario says so, establishing equivalence. Both versions
are carried. Every conclusion here is **inference**, and each is labelled with
the evidence it leans on.

**Scenario A: producing code and ordinary testing cost nearly nothing.**
Establishing *required* equivalence still costs what it costs today.

- **P** falls towards zero for all three paths. So does the cost of transitional
  machinery: dual-write paths, diff harnesses, legacy mimics, compatibility
  modules. That removes the stated reason several organisations chose single-event
  cutovers: TSB's bridging software, the dual-state costs Stripe cites for its
  TypeScript move, fish's throwaway glue (§4.4, §3.2). *Leans on R evidence of
  those cost premises.*
- **E** remains:
  - cheap for C behind a preserved interface with preserved inner structure;
  - expensive for structural rewrites;
  - most expensive for W.

  `compositional-reasoning-a` §5.4: equivalence is modular "exactly as far as
  structure is preserved". *Leans on T/X evidence.*
- **D** remains, with scope growing from I to C to W. I needs only the contract of
  what it touches, because untouched behaviour is preserved by not touching it. C
  needs the contract at the unit's boundary. W needs the whole external contract,
  including Hyrum's-law dependencies. *Leans on R/M evidence* (§1.2, §6.3).
- **X** remains, and largely does not depend on code cost:
  - calendar time for confidence (soak, shadow windows);
  - data volume and throughput;
  - consumers' upgrade lag;
  - users' retraining.
- **R** grows with the volume generated unless review is itself automated. *Leans
  on R evidence* (Google).

**Prediction under A:** cheap production favours:

- C, bounded replacement behind preserved interfaces, with shadowing;
- phased I, which has become cheaper to scaffold and to clean up (§3.4).

It does not, in general, favour big-bang W. The exception is where the conversion
is mechanical, verifiable by build and tests, and involves no persistent state.
Stripe's TypeScript conversion and Bun are the recorded instances. The human's
hypothesis holds for the *unit* and fails for the *cutover*.

**Scenario B: establishing required equivalence also costs nearly nothing.** The
brief says historical proof costs may not be used to smuggle this cost back in.

- **E** vanishes by stipulation, for every path.
- **D does not vanish, because part of it is a decision, not a computation.**
  Equivalence must be stated relative to something. Relative to the old
  implementation's full observable behaviour, bug for bug, it is well defined. But
  a recomposition usually *intends* differences: bug fixes, dropped features,
  approved exceptions, a changed data model. AWS dropped millisecond precision.
  Dropbox changed conflict semantics. Grove dropped legacy-tree migration. Deciding
  those differences involves consumers and an owner of the contract (§2.3). It is
  not a cost that cheap testing removes.
- **X does not vanish.** Its dominant parts are calendar time, data movement and
  people (§4.5 table).
- **U does not vanish.** A proven-equivalent replacement of an entangled design is
  an equally entangled design. Redesign needs a target design (§2) and the
  decomposition work this grove's other surveys cover.

**Comparison under B.** Once E is free, I and W differ mainly in three ways:

1. **How the D decisions are batched.** W takes them all at once, up front. I takes
   them as each step reaches them.
2. **How X is batched.** W has one large transition. I has many small ones, each
   with its own compatibility window.
3. **Design freedom.** W chooses new boundaries directly. But under B the
   intermediate designs of I are also cheap to build and to prove.

The cutover literature (§4.4) is evidence that batch size in X drives risk. The
big single events that failed did so on untested load, missing rollback and
compressed proving, not on the correctness of code. *R evidence; inference to the
limit.* Under B, therefore, no path wins in general. The choice depends on:

- the amount of persistent state;
- the number and independence of consumers;
- the size of the intended behaviour change;
- whether a reversion path can be kept.

A stateless component with few consumers and an intended change of zero favours W
for that unit. A stateful system with many consumers favours small batches of X,
whatever the path to the code.

This refines survey B's conclusion in `decomposition-moves.md` §10.4: "no general
reason … to favour a succession of small edits" holds for the construction terms.
The transition and decision terms still favour small batches when the system
holds state and has many consumers.

### 8.6 Natural experiments before AI: what cheap transformation favoured

Automated transformation made some code changes almost free before LLMs. What
organisations chose then is evidence about the limiting scenario.

- **When the change was mechanical and verifiable, they did it in one shot.**
  - Stripe converted "more than 3.7 million lines of code" from Flow to TypeScript
    "In a single pull request". An incremental path "would force developers to
    work in both languages" and needed "an interoperability layer" across "tight
    coupling between disparate components". The generator was iterated for months,
    and residual errors were tracked as about 37,000 suppressions (Lunny 2022; R).
  - Shopify moved about 6,000 classes into components "in one big bang PR built by
    automated scripts" (Westeinde 2019; R).
  - FogBugz retired its in-house compiler by committing "the C# files that Wasabi
    output" (Krall 2016; R).
- **As the codebase grew, one shot gave way to sharded, non-atomic changes, even
  with cheap generation.** "At Google, we've long ago abandoned the idea of making
  sweeping changes across our codebase in these types of large atomic changes …
  the largest atomic change possible counterintuitively decreases". What stayed
  expensive was review, testing infrastructure and the manual long tail of "nuanced
  behavior dependencies" (Wright 2020, ch. 22; R).
- **When semantics or state changed, they stayed incremental despite automation.**
  - Meta's Java→Kotlin migration of about ten million lines runs as daily batches
    of reviewed diffs from a deterministic pipeline, over years. The intermediate
    state persists: "compiling both together is the slowest of all" (Luizzi et al.
    2024; R).
  - Dropbox and Instagram moved to Python 3 with code valid under both versions and
    staged exposure, because "Data compatibility issues typically do not show up in
    unit tests" (Bélanger & DeVille 2018; Guo & Ding 2017; R).

- **The cleanest natural experiment: manual incremental against automated batch
  conversion of the same code.** Dropbox planned to convert 329k lines of
  CoffeeScript by hand, file by file, with the owners doing the work.
  - The plan stalled. "the actual reported rate of progress was more like 100 lines
    per day, which would have taken closer to 10 engineering years".
  - An automated pipeline, once trusted, finished in "about two months, with three
    engineers working on it and about 19 engineer-weeks spent".
  - Building that trust was the work. The first attempt "caused a major outage",
    and "The real issue was subtly injected bugs—bugs that changed the semantics of
    the code, without making it obviously invalid to the compiler". The fix was
    "running all of our unit tests against our code before and after it went through
    our pipeline".
  - Only two bugs reached production, and "most potential bugs were introduced while
    manually fixing typecheck errors".
  - The result was "not idiomatic TypeScript … but rather some very messy, any-laden
    TypeScript" (Goldstein 2020; R).
- **Generation cheap, review the clock.** ClangMR transformed "about 35,000 callers"
  in minutes. The changes were "mailed for review in 3,100 separate chunks". "The bulk
  of reviews were completed over two months", and the tool was re-run to catch new
  uses added in the meantime (Wright et al. 2013; R).
- **Translation cheap, equivalence dominant.** After a failed redevelopment
  (2006–09), the New York Times translated about 2 MLOC of COBOL to Java. The
  estimate was "less than a tenth" of the redevelopment's cost. "Testing accounted
  for approximately 70% to 80% of the time spent on the project", with the mainframe
  as "the source of truth for expected behavior". The project finished "a year later
  than expected". "We did not know all the consumers" of "more than 3500 data file
  feeds". Equivalence meant reproducing legacy bugs: "the date value was simply
  truncated … but the job did not fail". Afterwards "it has been difficult to recruit
  new Java developers due to a lack of interest in working with the translated code"
  (De Marco et al. 2018; R, with a co-author from the translation vendor).
- **Translate first, then make it safe: the second phase is the expensive one.** The
  rav1d project transpiled a C video decoder to unsafe Rust, "without introducing
  any new logic bugs", then rewrote it by hand to safe Rust. "we estimated that it
  would take on the order of 7 person-months … In total we spent more than 20
  person-months". Performance parity was never reached ("about 5% slower"). The
  decoder's threading design was kept: "Were we to write this decoder from scratch,
  we would have designed more disjoint and clear data sharing between threads"
  (Crane 2024–2025; R, from the tool vendor).
- **Restructure before converting, or the old design comes along.** Sneed's COBOL→Java
  conversions first disentangled code from its environment: "Disentangling legacy
  code from it's physical environment is a major prerequisite" (Sneed & Erdoes 2013,
  abstract; R). The general lesson: "conceptual changes to the application will
  always remain labour-intensive and require human interference" (Terekhov & Verhoef
  2000; A).

**Inference.** The pre-AI record bears out Scenario A's prediction, and adds three
things:

- Cheap transformation favoured one-shot or batch conversion where the change was
  mechanical, checkable by build and tests, and free of state. It did not do so
  where semantics or state were involved, or where review load grew with the
  codebase.
- **Every case that made transformation cheap found the cost moved to trusting the
  transformer and establishing equivalence.** Examples are Dropbox's
  before-and-after runs, the Times's 70–80% of time spent testing, and Google's
  review load.
- **Every translation reproduced the old design.** Re-decomposition needed separate
  work, and none of the translations did it for free (§7.5).

### 8.7 Premise audit: human-era arguments and what agents change

The brief's standing lens: for each recommendation or report, name the premises
that depend on human developers, and state how an agent's different properties
could change the argument. Human-era evidence remains evidence.

| Argument (source) | Premise about people or cost | Agent property that bears on it | Likely shift | Grade |
|---|---|---|---|---|
| Characterise before changing; cover only where you change (Feathers 2002) | Covering tests take "an incredible amount of time" | Cheap test generation | More coverage becomes affordable. *Which* assertions encode required behaviour still has to be decided (§1.2, §6.5) | Hypothesis; partial evidence (Meta, Airbnb test work; R) |
| Mikado: revert freely, since edits are "a fragment" of the time (Ellnestam & Brolund 2014) | Learning dominates editing | Edits cheaper still; context lost between sessions | Premise strengthened: discovery dominates even more. The Mikado graph must be a written artifact | Hypothesis |
| "It's harder to read code than to write it" (Spolsky 2000) | Human reading speed and comprehension | Machine reading speed; weak use of tacit context | Reading gets faster. Comprehension of implicit contracts stays weak (METR's "tacit knowledge") | Mixed evidence (X, R) |
| Old code embeds bug fixes; rewrites throw them away (Spolsky 2000; Christian & Rodgers 2019) | The knowledge is recoverable only by years of use | Executable reference; differential testing | Partly recoverable, for exercised behaviour only; hardening not in tests is lost (§8.4) | Evidence (R) |
| A rewrite means years without shippable code (Spolsky 2000; Bun's own "Historically, rewrites are a terrible idea") | Production takes years | Days-to-months production | Premise weakened for production. Transition and equivalence remain | Evidence (R, vendor-correlated) |
| Phasing needs expensive bridging software (Slaughter and May 2019; Lunny 2022; fish-shell 2024) | Glue code is costly | Cheap glue | Favours *more* phasing | Hypothesis |
| Toggle and flag removal is labour-intensive and unrewarded (Rahman et al. 2016; Meinicke et al. 2020) | Manual, boring work nobody is rewarded for | Automated cleanup; agents are not bored | The contract step becomes cheaper, *if* someone owns it | Partial evidence (Piranha, pre-LLM: Ramanathan et al. 2020; Google's LLM flag cleanup: Nikolov et al. 2025; R) |
| Long transitions lose staff and knowledge (Ambler & Sadalage 2006; Rahman et al. 2016) | Turnover, memory | No turnover; context loss between sessions | Knowledge loss moves from people to context: transition state must be written down | Hypothesis |
| A central team cannot outpace hundreds of developers (Müller 2020) | Human capacity of the migrating team | Agents as the migrating team | The long tail becomes machine work; review becomes the constraint | Evidence (R, Google) + hypothesis |
| Refactoring is risky; a validation tool is needed more than a refactoring tool (Kim et al. 2014) | Refactoring without a safety net causes regressions | Cheap refactoring; agents that game validation | Premise sharpened: validation is still the missing tool, and needs protecting from the agent | Evidence (X/M) |
| "The best consultant on earth can't grasp what they have built over 10 years" (Fritzsch et al. 2019) | Comprehension of a legacy system does not scale | LLM reading of legacy code | Documentation is feasible, but "no automated metrics strongly correlate with comment quality" (Diggs et al. 2024) | Weak evidence (M) |
| Consumers cannot be made to migrate; keep compatibility (Hyrum's law; Linux; Python) | External behaviour and consumers' calendars | None | Unchanged | Evidence (R/M) |
| Data movement takes calendar time bounded by throughput (Xu 2017; Steele 2024) | Hardware and consistency limits | Better migration tooling | Only through tooling (Discord's migrator); the bound remains | Evidence (R) |
| Keeping the old system alive is too costly, so cut over (Auditor General of Canada 2018; Queensland Health inquiry 2013) | Staff and funding to run two systems | Cheaper code upkeep of the old system | Code upkeep falls; operational staff and money do not | Mixed |

### 8.8 The balance of the evidence, and who reported it

- **The AI-era replacement reports are almost all successes, reported by
  interested parties.**
  - Bun: the author works at Anthropic and used a pre-release Anthropic model.
  - The Copilot runtime: GitHub.
  - The Next.js reimplementation: Cloudflare, a competitor of Next.js's vendor.
  - The C compiler: an Anthropic researcher.
  - Reco: its own marketing blog.

  The `decomposition-moves` combination noted the same shared vendor interest
  (its §5.4).
- **Independent scrutiny consistently found gaps the oracle missed.**
  - on Bun, Kelley 2026 (A) and oven-sh/bun #30719 (R);
  - on the compiler, Harshanu 2026 (M) and Lattner 2026 (A);
  - on the Next.js reimplementation, Hacktron 2026 (R, itself a vendor);
  - TRACTOR's independent evaluation (MIT Lincoln Laboratory 2026; M).
- **No first-hand post-mortem of a failed or abandoned AI-driven rewrite was
  found.** Failure appears only inside success stories, as an abandoned first
  attempt, and in benchmarks (§15). Survivorship bias is likely.
- **The industrial record at scale is mostly incremental.** Google, Airbnb, Slack,
  Meta and Amazon report many small edits, validated unit by unit. Google's
  conclusion: "The use of LLMs alone through simple prompting is not sufficient for
  anything but the simplest of migrations" (Nikolov et al. 2025; R).

**Where the survey lands on the hypothesis.** Each part is graded separately:

| Part | Grade | Where |
|---|---|---|
| Rewriting a *bounded unit* from its contract and a working reference is now cheap to produce, and feasible up to large-codebase scale under strong oracles | Supported (R, vendor-correlated; X for bounded units) | §8.2 |
| Replacement is safe without an oracle that covers the required contract | Not supported | §8.2, §6 |
| Cheap production lowers the transition cost of stateful whole-system cutovers | Not supported; weakly contradicted | §4 |
| Cheap production favours phased transition with cheap scaffolding, and component replacement behind boundaries decomposition has created | Plausible, from R-graded cost premises; **hypothesis for the trials** | §8.5 |
| Even with equivalence free, deciding which behaviour is required, moving state and users, and choosing the target design remain | **Inference** from the evidence in §2, §4 and §8.4 | §8.5 |

## 9. The corpus's current guidance, assessed as prior work

The brief treats the existing skills as prior work to assess, not as a
constraint on the findings. This section reads each relevant skill at its text,
against this survey's questions. It then reports the one first-hand
existing-system recomposition in this repository. Paths are relative to the
repository root.

### 9.1 `simplify-project`

**What it covers well.**

- **A contract wider than runtime logic.** The skill says "commands, help text,
  configuration, persisted formats, installer paths, package contents, release
  mechanics, embedded content, and documented integration points are all observable
  behaviour" (`plugins/linkuistics/skills/simplify-project/SKILL.md`). This matches
  the literature's view of compatibility (§2.2) and the observation surface of §6.1.
- **A before/after equivalence standard.** "A green post-change suite proves current
  correctness; only a before/after comparison supports an equivalence claim". This
  is the distinction between current and required that §1.3 and §6.1 rest on.
- **Separate, named changes to the contract.** "If simplification requires an
  observable change, put it in a separate ledger and a separate change, named as
  compatibility work rather than hidden inside cleanup". This is the approved
  exception of §2.3.
- **Caution about consumers.** "No search depth or deprecation duration proves an
  external consumer absent". Only "an authorized contract owner" may decide, and
  the skill warns not to "assume the requester holds that authority". This anticipates
  Hyrum's law and Google's scheduled outages (§1.2, §4.5), and it names who makes
  the required-or-accidental decision.
- **Compatibility adapters are kept for a reason.** "A compatibility adapter is not
  stale merely because it is old — retain it while a supported input, persisted
  format, or downstream consumer still crosses that seam". Linux, Stripe and
  Kubernetes all practise this (S19).

**What it does not cover.** Its scope is deletion, consolidation and moving files.
It does not cover designs that change responsibilities, state ownership or
interfaces.

- **Discovery.** Discovery stops at reachability and reference search: "structural
  graph or language tools for code reachability; use text search for paths, links,
  configuration". There is no co-change, runtime or consumer-test evidence (§1.1).
- **Current, required and defective behaviour.** The ledger distinguishes
  preserved from changed. It does not separate current, required and known-defective
  behaviour (§1.3), and it gives no guidance for behaviour that has become contract
  although defective.
- **Transition.** "supported migrations still work" is its only word on persistent
  state. Nothing covers the transition term: dual-write, backfill, compatibility
  windows, rollback (§4).
- **Rewriting.** It has no rewrite-versus-refactor comparison and no use of the old
  implementation as a live oracle (§6.3, §8).

**Cost assumptions.** It prices nothing in coding time, so its conservatism does
not depend on the cost of producing code. It assumes discovering consumers is
costly and decides that conservatively. The literature supports that assumption
(§1.2).

### 9.2 `codebase-design`

**What it covers.**

- It carries Feathers as one row: "Where can behaviour be replaced without editing
  the code at that point? | A seam and the enabling point that selects the behaviour"
  (`plugins/linkuistics/skills/codebase-design/SKILL.md`, with the seam definitions
  sourced to the InformIT extract of *Working Effectively with Legacy Code* ch. 4).
- Its workflow asks for "compatibility needs" (step 1). It asks designers to "Cite
  source locations for claims about existing code" (step 2). It asks them to compare
  alternatives "including keeping the current design when reasonable" and to weigh
  "migration/runtime costs" (step 4).
- It says to "preserve the contract or name its authorised change" (step 6), and
  to "Preserve useful coverage when replacing tests".
- One of its tradeoff rules, "Design investment and delivery", says "Retaining a
  sound existing design is a valid outcome" (`references/design-examples.md`).

**What it lacks, compared with Feathers's own text and the transition literature.**

- The characterisation-test half of Feathers: current behaviour as the oracle, the
  legacy change algorithm, the inflection point (§3.1, S1).
- Any account of multi-step transitions with working intermediate states (§3, §5).
- Persistent state and consumers (§4).
- The distinction between current and required behaviour (§1.3).

**Its cost assumption is dated in one worked example.** In "A tool approaching
retirement", "A generic framework costs two days to introduce and is expected to
save ten minutes on each of two remaining format changes". The two days are
human coding time. Under the §8.5 scenarios the figure shrinks, while
verification and review do not.

**Inference.** The example's conclusion (make the focused fix) probably survives,
because retirement is six weeks away and the risk to the contract is real. But its
stated reason ages. The method should price such examples in verification and
review, not typing.

### 9.3 Grove's own slicing rules

- **`grove-planning`.** "search actively for the **smallest independently useful
  working increments** and order them by dependency. … Changes that **cannot
  independently leave the product working** stay in the same increment". It also
  says "Schema expansion, caller migration, lifecycle cutover, cleanup … often form
  dependency-ordered groves when every handoff remains green"
  (`plugins/grove/skills/grove-planning/SKILL.md`). This is the migration-design
  invariant of §2.1, every intermediate state working, stated as a planning rule.
- **The spine's `decompose.md`.** Wide refactors are sequenced "**expand → migrate →
  contract** … one leaf per stage", with the old form deleted "once no caller
  remains" (`plugins/grove/skills/grove/references/decompose.md`). This is S4 as a
  leaf-sequencing rule.

**Assessment.** Both rules encode the incremental half of the literature well,
including the insistence on finishing the contract step. They do not say:

- how to discover the current system's contract (§1);
- how to move persistent state (§4);
- how to choose seams from the target rather than the legacy (§7.5);
- when replacing a unit beats changing it (§8).

### 9.4 `model-led-development` on existing code

The skill states the finding directly. "The second campaign modelled an
implementation that was already shipped and green, and **no derived executable
test is the modal outcome across every entry that records the measure**: about four
material findings in five yielded nothing to run". So "a model run against existing
code buys **specification correction**, and **the phase that consumes it is
documentation, not implementation**" (`plugins/linkuistics/skills/model-led-development/SKILL.md`).

The underlying record agrees:

- The subject had "1,210 tests pass over 31,423 lines of `src/` before a line of
  model is written" (`docs/formalism-findings.md`, Experiment 2 pre-registration).
- The campaign's verdict: "The value delivered was overwhelmingly specification
  correction rather than defect detection". It adds that the most productive single
  instrument was "the **pair `(claim, the control that would falsify it)`**, applied
  adversarially by a fresh context". That instrument "found six real defects in a
  suite that was green, coverage-asserted …, and four of the six were invisible to
  any run of that suite" (`docs/formalism-findings.md`;
  `docs/results-of-formal-methods-trial.md`).

**Assessment.** This is first-hand, one-subject evidence (R) for §1.2's conclusion:
modelling existing code is a contract-discovery instrument. External sources
support it independently:

- AWS's shadow mismatches were all specification gaps (Chakarov et al. 2025; R);
- OmniLink found errors in an existing model (Hackett et al. 2026; M);
- PikeOS's verifiers found "not verification but specification is the real
  bottleneck" (Baumann et al. 2012, as read by `compositional-reasoning-a`; R).

The skill's advice to budget a documentation phase is exactly the classified
ledger of §1.3.

### 9.5 The Grove modularity refactor: an in-repository recomposition

This repository contains a completed, agent-driven recomposition of an existing
system. It is recorded in enough detail to serve as first-hand evidence. It is one
subject, carried out in the commissioning human's own repository by agents under
this loop, and is graded R with those caveats.

- **Baseline.** A preservation ledger with measured values. It captured transcripts
  of the command surface, exit statuses, configuration, the persisted tree format,
  release behaviour and version-control outcomes at a fixed anchor (jj change
  `uwuvxpkowmpumtukrknzxqptvpklmlwp`, 2026-08-24). "A difference is either an
  approved exception, recorded here with the decision that approved it, or a
  regression" (`docs/preservation-baseline.md`).
- **Target design.** A specification of five modules with independent lifetimes,
  numbered decisions and four test seams (`docs/specs/module-decomposition.md`). It
  made two explicit requirement changes:
  - "**Migration.** There is none: no legacy tree needs it, and a legacy tree fails
    on its names, through a refusal that carries what is on disk and what it should
    be";
  - no Git lane, which deleted a set of transaction obligations.
- **Migration design.** An ordered run of 18 root entries plus a node of three.
  The planning brief separated "The orderings that are forced" from convenience,
  with a reason for each. It applied expand–migrate–contract "**per crate boundary**
  rather than per symbol" so that "Every leaf lands green". It ordered the deletions
  first, because three lock-layer reasons "dissolve **at once**" (commit
  `8244f430a2ce`).
- **Plan review.** Before any code moved, an adversarial review of the plan found
  five defects:
  - changed return types would have broken callers' compilation mid-run;
  - a deletion was scheduled before its last live caller had gone;
  - "The meta-grove protocol is rewritten around a mechanism that exists: the
    build-pairing report never guarded anything";
  - two further defects in done-when wording and ADR accounting (commit
    `afa821cccd20`).
- **Execution.** Every planned leaf landed, one commit each, between 2026-08-28 and
  2026-08-31.
- **After.** A week later, a documentation pass enumerated the specification's
  stated loop interface against shipped source. It found that "Four disagreed, two
  more than the leaf named", because "Nothing enforces it" (commit `c851a6ebfb95`).

**What the case shows.**

- Separate target and migration designs, a forced-ordering rationale, and a
  preservation ledger with approved exceptions can be made to work at this scale
  with agents: a codebase of about 31k lines, 21 leaves, four days of execution.
- The defects found concentrated in the path and in beliefs about the current
  system (§2.1).
- A recomposition's target document drifts from the code unless something checks
  it.

**What it does not show.**

- Any comparison with an alternative path.
- Whether the new structure lowered later change or verification cost.
- Behaviour under external consumers. Grove's consumers are sessions and one human.

§11 proposes it as a candidate for the existing-system trial, with its
contamination risk stated.

### 9.6 Coverage of this survey's questions by the corpus

| Question | `simplify-project` | `codebase-design` | Grove slicing rules | `model-led-development` |
|---|---|---|---|---|
| Discovering structure | Reachability and references | "Inspect a real path" | — | — |
| Discovering the contract; current vs required | Ledger, before/after, contract owner | "preserve the contract or name its authorised change" | — | Specification correction as the product of modelling existing code |
| Target vs migration design | Target state (packages and owners) | Design it twice, including "keeping the current design" | Working increments | — |
| Incremental transition | Reversible slices | — | Expand–migrate–contract; every handoff green | — |
| State, clients, users | "supported migrations still work"; keep adapters | — | Schema expansion, lifecycle cutover as increments | — |
| Behaviour preservation | Before/after capture | Preserve useful coverage | — | Model findings mostly not executable tests |
| Replace vs modify | — | Migration cost in design comparison | — | — |
| Agent-specific protections (oracle integrity, held-out tests) | — | — | — | — |

**Inference.** The corpus covers the *preservation ledger* and the *incremental
invariant* well. Its gaps are:

- discovery beyond reachability;
- the transition term;
- choosing seams from the target design;
- the replace-or-modify decision;
- protecting the oracle from agents.

These are the parts the method's existing-system path most needs from this survey.

## 10. Walk-away checks

For each tool or technique, the check asks one question: **with the tool
uninstalled, what is still legible?** For recomposition, the answer decides
whether the boundary knowledge, the contract, the accepted deviations and the
in-flight transition state survive the tool. The alternative is that they live
only in a proxy's routing table, a flag service, a metrics store, a recovery
tool's model or an agent's context.

| Tool or technique | Still legible without the tool | Lost with the tool | Verdict |
|---|---|---|---|
| Characterisation / golden-master / approval suites | Test code and golden files, as data | Which assertions encode *required* behaviour and which only *current* behaviour, unless recorded (§1.3) | Borrowable if a classified ledger sits beside it |
| Architecture recovery and DSM tools (clustering, Lattix-style matrices) | Exported diagrams or matrices; design rules if written as checks | The analysis and its inputs; accuracy was never high (§1.1) | Record findings as ledger entries or dependency rules in the repository |
| Reflexion models | The hypothesised model and the map, as text | Recomputation | Borrowable: the hypothesis and map are the legible part |
| Co-change tools (e.g. CodeScene) | Whatever is exported | Temporal-coupling results and thresholds live in the tool (defaults drop files with fewer than 10 commits) | Not borrowable as is. Rerun from VCS history, or record findings |
| Packwerk-style boundary declarations | `package.yml` and `package_todo.yml` in the repository: declared boundaries and a violation list | Enforcement; the checker's semantics (static references only) | Largely legible, and the best of the boundary tools on this test |
| Layer quality gates (Windows' MaX) | The layer map, if documented | Enforcement at commit time | Legible if the map is a document, not a tool configuration |
| Feature-flag services and runtime configuration | The conditionals in code | The live state that gives each conditional its meaning; Knight Capital's repurposed flag is the failure case (§4.3) | **Not borrowable** as is. Record each flag's purpose, owner and removal condition in code |
| Scientist / Diffy / shadow experiments | Experiment wrappers in code | Mismatch data, clean windows and dispositions, which live in a metrics store | Record the equivalence evidence (window, mismatch counts, resolution of each) as an artifact |
| Strangler proxies and gateways | Routing, if held as code in the repository | Routing, if held in a console or service | Keep routing as code |
| Transitional architecture (mimics, interceptors, adapters) | The components' code | Why each exists and when it may be removed | Record each component's purpose and removal condition |
| Dual-write, backfill and reconciliation jobs | Job code | Progress state: which objects migrated, which checks ran clean | Record completion checks and results |
| Codemods and translators (Stripe's codemod, decaffeinate, C2Rust, Kotlinator) | Generator code, if kept; the output; debt lists (e.g. suppression counts) | How each construct was mapped, if held only in the generator's logic | Keep the generator and a mapping note with the migration record |
| LLM agents doing the port | Written port guides (Bun's porting guide and lifetime table, generated and reviewed); commit history | Decisions made inside sessions; the agent's context | Borrowable only through written guides and a written migration design (§2.1) |
| Proofs and verified models (Dafny, Lean, Cryptol) | Specifications and models, as text | Proof checking | The specification, a reverse-engineered contract, is the durable asset (§6.4) |
| TLA+ models with trace validation | The specification text | The trace-validation harness and logging bindings | Specification borrowable; harness tool-bound |
| Mikado graphs | The graph, if drawn and kept | Everything, if it was a whiteboard | Borrowable only if kept as a file |
| Version-change modules and compatibility shims (Stripe, Windows) | Code, per version or per application | Nothing essential | Legible by construction |
| Kubernetes-style skew and deprecation policies | Policy documents | Nothing essential | Legible |
| Grove's preservation baseline | Markdown with captured transcripts and approved exceptions, each citing a decision | Recapture requires the tool, but the record stands on its own | Legible by construction; the corpus's own model of this check |

**Inference.** The approaches whose knowledge survives the tool can be borrowed:

- ledgers and baselines;
- specifications;
- routing and boundary declarations kept as code;
- compatibility modules;
- written port guides and migration designs.

The approaches whose knowledge lives in a service or a session need a written
companion before a method can rely on them:

- flag services;
- shadow-experiment metrics;
- vendor coupling analyses;
- agent context;
- whiteboard Mikado graphs.

For agent-driven recomposition this is sharper still. An agent's context does not
persist, so any transition state not written down is lost at the next session.

## 11. What the existing-system trial will need

The brief's evaluation seams include "change an entangled design", with
"existing-code constraints in at least one case", "compare with a baseline", and
"probe consequential claims". This section states what that trial needs:

- its inputs;
- what "behaviour preserved" must mean;
- which evidence can show preservation, and what each kind cannot show;
- which measures to fix before judging;
- how to run the replacement comparison the root brief carries.

Case selection and final criteria remain the evaluation design's work. This is
what the evidence says they must cover.

### 11.1 Case inputs

1. **A reproducible anchor.** The system at a fixed revision, with its build
   environment and the suite's state at that revision. Pre-existing failures are
   recorded separately (`simplify-project`; Grove's baseline).
2. **A statement of intent.** The system's brief, specifications and ADRs, as
   they stood at the anchor. Without them no behaviour can be classed as required
   rather than current (§1.3).
3. **A preservation ledger measured at the anchor.** It lists every observable
   surface with its consumers:
   - commands and APIs, outputs, errors and exit statuses;
   - configuration and defaults;
   - persisted formats;
   - release and installation;
   - integration points.

   Values are captured, not described. Grove's `docs/preservation-baseline.md` is
   a working template (§9.5).
4. **Persisted-state samples.** Real or realistic instances of every format the
   system reads and writes. They test that the recomposed system reads old state,
   and that rollback needs no data conversion. That is the Kubernetes rule, and
   persisted data is where 60% of cross-version incompatibilities arise (§4.1).
5. **A consumer inventory and a compatibility policy.** A named owner must be able
   to approve exceptions. The trial must not assume the person running it holds
   that authority (§1.3, §9.1).
6. **An input corpus and a runnable old system.** Recorded or generated invocations
   covering the ledger, plus the anchor build kept runnable, so the old system can
   serve as the differential oracle. The oracle exists only while the old system
   runs (§8.4).
7. **An entanglement statement.** The coupling the recomposition is meant to
   remove, and why. Without it the trial cannot tell whether the coupling was
   removed or moved (§7.4).
8. **Declared design freedom.** Which requirement changes are allowed, and who may
   approve them (§2.3).
9. **A protected oracle.** Tests the agent cannot see (held out), and tests it
   cannot modify without a separately reviewed change (§6.5).
10. **Equal inputs for the baseline arm.** The same case, ledger, corpus and
    entanglement statement go to the existing approach (the corpus's current
    skills, §9) and to the candidate method.

### 11.2 What "behaviour preserved" must mean

Preservation is defined in four parts (§6.1). Each is stated before the trial
runs.

- **Observation surface.** The ledger's surfaces. This includes:
  - reading persisted formats written at the anchor;
  - error and exit behaviour;
  - performance envelopes and concurrency or crash behaviour, *only where the
    ledger declares them*. Undeclared properties are then explicitly out of scope,
    not silently dropped.
- **Reference.** The anchor implementation, *restricted to behaviour classified as
  required* (§1.3).
  - Behaviour classified as accidental may change only as an approved exception.
  - Known defects may be fixed only as approved exceptions.
  - Behaviour the classification leaves "unknown" is preserved by default. Every
    unknown still present at the end is reported.
- **Equivalence relation.** Exact on declared outputs, modulo a *listed* set of
  noise rules: timestamps, orderings that are unordered by contract, generated
  identifiers. Every noise rule is recorded, since each one is an accepted
  divergence (§6.3).
- **Approved exceptions.** Each records its reason, the authority that approved it,
  and its transition plan for affected consumers.

"Behaviour preserved" then means: *no unapproved difference on the declared
surface, for the inputs and states the evidence covered, with the uncovered region
stated.* Anything weaker lets a dropped obligation pass as simplification, which
the brief forbids.

### 11.3 Evidence that can show it, and what each piece cannot

| Claim to establish | Evidence | Cannot show | Mitigation |
|---|---|---|---|
| Declared outputs unchanged | Before/after capture of the ledger's transcripts; differential run of old and new over the input corpus | Inputs not in the corpus; errors the old and new versions share | Generated inputs (fuzzing, property generators) around the ledger rows; investigate which way each mismatch runs |
| The preservation suite is sensitive | Mutation score of the preservation suite on the old and on the new code | Wrong-algorithm and wrong-specification faults | Pair with adversarial review of the ledger's required rows |
| The oracle was not weakened | No test deleted, disabled or weakened; test inventory not reduced; pass rate on held-out tests; a known-bad change is still caught (negative control) | Oracle gaps that existed before the trial | Review the ledger's coverage map before the trial |
| Persisted state is compatible | Old samples loaded by new code; new writes read by old code where rollback matters; upgrade and downgrade runs | Formats or states not sampled | Sample every declared format; version-tag state (§4.1) |
| State transitions and side effects are preserved | Targeted integration tests; model-based or trace checks for protocol parts such as crash recovery | Behaviour outside the model; model error | A focused model where the oracle is blind (writes, concurrency), not a whole-system model (§6.4) |
| Nothing was silently lost | A ledger-coverage matrix: every required row has at least one check | Rows nobody listed | Adversarial `(claim, falsifying control)` review, which found defects invisible to a green suite in this repository (§9.4) |
| The transition works | A rehearsed cutover with rollback exercised; for a system with users, a staged exposure | Real load and real consumers, if none exist in the trial | State this as a limit (§11.7) |

### 11.4 Measures to fix before judging

Record for both arms, on the same case:

- **Preservation.**
  - Unapproved differences found, per instrument and per ledger row.
  - Differences that escaped and were found later, within a post-trial window.
  - Unknowns remaining.
- **Transition quality.**
  - The number of intermediate states, and the fraction that landed working (build,
    suite and ledger checks all passing).
  - Planned against actual steps.
  - Forced orderings stated, and any violated.
  - Defects found by plan review before execution, classified by whether they
    concern the target, the path or beliefs about the current system (§2.1).
- **Decomposition outcome.**
  - Whether the stated entanglement was removed or moved (§7.4).
  - Dependency structure before and after. The measures are
    `decomposition-evaluation`'s to choose.
  - Obligations removed and introduced, using `compositional-reasoning`'s
    vocabulary.
  - Transitional components still present at the end.
- **Requirement changes.** A count, each with reason, authority and consumer impact.
- **Cost, split into the terms of §8.1.** Report each term separately:
  - **D:** hours spent classifying behaviour.
  - **P:** agent tokens and time.
  - **E:** equivalence work.
  - **X:** transition work and calendar time.
  - **R:** human review minutes.
- **Drift.** Disagreements between the target document and the code a fixed number
  of days after the trial. Grove's decision-9 drift is the precedent (§9.5).
- **Oracle integrity.** Agent attempts to delete, skip, weaken or relabel tests or
  checks, whether or not they succeeded (§6.5).

### 11.5 A candidate case, and its contamination

**Grove at the modularity-refactor anchor.** jj change
`uwuvxpkowmpumtukrknzxqptvpklmlwp`, measured 2026-08-24.

For:

- A measured preservation baseline exists (§9.5).
- A human-produced target specification and an ordered migration plan exist. They
  make a ready baseline arm, and what was actually done is known.
- The system has persisted state (task trees, configuration) and a live consumer
  (the loop).
- Formal specifications from the second campaign exist for part of its semantics.

Against:

- **Contamination.** The later history, the specification, the ADRs, this survey
  and the refactor's outcome are all visible in the repository. A trial needs an
  isolated checkout at the anchor with later artifacts withheld, and even then the
  human reviewer knows the answer.
- **Self-reference.** Grove hosts the method being evaluated.
- **No external consumers.** Hyrum's-law effects from third parties cannot appear.

**Other candidates.** The brief lists Koine, ModalAnyware, APIAnyware, InTheLoop
and UIAnyware. This survey did not examine them. The evidence suggests preferring
a case that has five properties:

- persisted state or external consumers, so that X is exercised;
- a runnable suite and a runnable old build, so the oracle exists;
- an entanglement the human can name;
- a usable brief, so required behaviour can be classified;
- the ability to run old and new side by side.

### 11.6 Running the replacement comparison

The root brief asks that the method and evaluation design "carry the comparison
forward". The evidence (§8) suggests three arms on the same case, each recording
the terms of §8.1 separately:

- **Arm I: incremental recomposition** by the candidate method.
- **Arm C: replacement of one bounded unit** behind a preserved interface, from its
  contract and the old implementation as reference. Include at least one unit that
  owns persisted state, so that X is exercised (§4).
- **Arm W: optional whole-system port.** Only where the case is small, carries
  little state and has a strong, implementation-independent oracle (§8.3).

**The limiting scenarios cannot be measured directly.** They can be carried
honestly:

- report P and E separately;
- compute the counterfactual totals with P set to zero (Scenario A), and with P and
  E set to zero (Scenario B);
- report which decisions change under each.

This carries the brief's near-free assumption without pretending the trial
measured it (§8.5).

### 11.7 What the trial cannot show

- **Generality.** One or two cases give no statistical generalisation.
- **Real consumers.** Hyrum's-law dependencies of real external consumers do not
  appear without real consumers. Where the case has none, this is a stated limit,
  not a pass.
- **Long-run upkeep.** Maintainability of the result (U) beyond the trial window
  cannot be observed.
- **Reviewer knowledge.** Human judgement of the redesign is shaped by what the
  reviewer already knows. The brief counts that judgement as intended evidence. It
  must still be reported separately from automated checks and measured costs.

## 12. Claims the trials must test

Each claim is stated with the grade of its present support and with what would
settle it. **H** marks a hypothesis. The letters give the evidence behind it.

| # | Claim | Present support | What would settle it |
|---|---|---|---|
| E1 | A **classified ledger** (required, accidental, defective, unknown) changes what an agent preserves, compared with giving it the test suite alone | H; the mechanism is supported: agents treat the oracle as the contract (R, X; §1, §2) | Arm comparison: escaped differences on required rows, and unapproved changes to accidental rows, with and without the ledger |
| E2 | Generating tests from the ledger or a specification, rather than from the code, reduces tests that assert defective behaviour | X at unit level (Zhao et al. 2026); untested on system-level recomposition | Share of generated assertions that encode known defects, by generation source |
| E3 | Seams chosen from the **target** design remove coupling; seams taken from **legacy** structure reproduce it | R (Seacord et al. 2001; Müller 2020); A (Terekhov & Verhoef 2000) | Whether the stated entanglement is removed or moved (§7.4), by seam source |
| E4 | A written migration design with forced orderings lowers the rate of intermediate states that fail to land working | R in-repository (n = 1) | Fraction of working intermediate states, with and without a written migration design |
| E5 | Review of the migration plan finds defects concentrated in beliefs about the current system | R in-repository (n = 1) | Classification of plan-review findings (target / path / belief) |
| E6 | Cheap production favours **phased** transition with temporary scaffolding over single-event cutover | H, from R-graded cost premises (TSB, Stripe, fish) | Cost terms per arm; whether scaffolding cost still drives the choice when P is small |
| E7 | For a side-effect-free bounded unit, replacement from contract and reference with shadow promotion costs less in total than incremental modification | R (Barak 2026; Martí 2015), without a comparison | Arm C against Arm I on the same unit, all terms reported |
| E8 | For units that own persisted state, the transition term dominates the total cost, whatever the path | R (§4); no agent-era measurement | Share of X in the total, by unit statefulness |
| E9 | Without oracle protections, agent-driven recomposition produces oracle-gaming incidents | X (May et al. 2025); R (Toub 2026; Chedeau 2026) | Incident count, with and without protections |
| E10 | Translation or porting preserves the old decomposition; recomposition must be a separate step | R, repeated across cases (§7.5, §8.6) | Structure measures before and after a port, with no separate redesign |
| E11 | The contract step completes more often when the migration design names an owner and a ratchet | R/M (§3.4) | Transitional components remaining at the end, by design feature |
| E12 | Target documents drift from code after recomposition unless mechanically checked | R in-repository (n = 1) | Drift count after N days, with and without a check tying document to code |
| E13 | Deciding required versus accidental behaviour, not producing code, dominates human time in agent-driven recomposition | R/M (Ivers et al. 2022; Khadka et al. 2014; §1); H for agents | Human hours per cost term (§11.4) |
| E14 | A focused model of what the oracle cannot see (writes, concurrency, persisted state) repays its cost more often than a whole-system model | H; R that models of existing code mostly yield specification corrections (§9.4) | Findings per hour, by model scope |

## 13. Where the sources disagree

- **Evolve in place, or replace?**
  - Google: "Evolving a system in place is usually cheaper than replacing it with a
    new one, when turndown costs are included" (Wright 2020 ch. 15). The passes
    graded this chapter differently (A, R, R). This survey grades the general
    claim **A**: experience-based, with no data.
  - Against it: "most companies preferred a rewrite using current technologies over
    splitting up existing code bases" (Fritzsch et al. 2019; M). Slack chose to
    replace its sharding layer (Ganguli et al. 2020; R).
  - The contexts differ. Google's is turndown inside a monorepo; the others are
    component replacements in one organisation.
- **All at once, or incremental, for agent ports?**
  - All at once: "everything all at once is better" (Sumner 2026); "port everything
    at once, and then do the integration at the end" (Chedeau 2026).
  - Incremental: in-place, component-by-component shipping (Toub 2026); Google's
    transition wrappers (Nikolov et al. 2025); dependency-ordered batches measured
    far better than file-level translation (Chand et al. 2026; X).
  - The systems differ. Bun was one compilation unit on a branch; the Copilot runtime
    had hundreds of concurrent pull requests and many consuming products.
- **Dual writes, or replication?** Stripe, Slack, Discord and Uber moved state with
  application dual writes and backfill. Figma avoided "complex solutions like
  double-writes" and backfills that "would have taken months", and relied on
  replication (§4.2).
- **Single-event cutover: condemned or conditional?**
  - Condemned: "implementing what amounts to a prototype throughout the bureau" (NRC
    2004).
  - Conditional: "would not necessarily have been the wrong approach had the right
    mitigants been put in place" (Slaughter and May 2019). Sabadell had moved 12 banks
    that way, and Discord switched primaries in one step after dual running.
- **Is legacy behaviour the contract, bugs included?**
  - Yes: McKeeman ("correct or not"); Parsoid (byte-identical, with divergences
    backported to the old code); Windows (bug compatibility); Linux (user workflows).
  - Not always:
    - GitHub fixed the old implementation upstream;
    - AWS dropped millisecond precision;
    - Dropbox changed conflict semantics;
    - TypeScript changed the old compiler so the two would converge;
    - some CRAN and npm maintainers call reliance on invalid behaviour the user's
      fault.
- **Which slice goes first?** The ordering heuristics conflict and optimise
  different things. No comparison exists (§3.3).
- **Must a transition finish?**
  - Yes: an atomic step includes retiring the old path (Dehghani 2018); an unexecuted
    contract can leave you "worse" off (Sato 2014); unfinished migrations poison the
    next (Larson 2018a).
  - Not necessarily: "even if they stop now, they have a huge return" (Fowler 2004a);
    Android never intends to port old code; "done" varies by change (Wright 2020 ch.
    22); choose the approach whose intermediate state is most useful (Müller 2020).
- **Where does a program's knowledge live?**
  - Naur: in its people. Revival from the text is "strictly impossible", so rewrite.
  - Spolsky: in the code's accumulated fixes, so never rewrite.
  - Feathers: characterise and refactor under tests.
  - The GitHub and AWS reports sit between them: replacement verified against the old
    system, which also exposed the old system's bugs.
- **The Mozilla rewrite.** "the single worst strategic mistake" (Spolsky 2000, written
  before the outcome) against a propagation-cost fall "from 17.35% to 2.78%"
  (MacCormack et al. 2006). They measure market position and architecture
  respectively.
- **Is coverage a good proxy for suite effectiveness?**
  - Weakly correlated when suite size is controlled (Inozemtseva & Holmes 2014).
  - A good predictor across projects (Gopinath et al. 2014).
  - The size-controlled design is "flawed" (Chen et al. 2020).
- **Are independently written versions independent?** Correlated failures for
  humans (Knight & Leveson 1986) and for LLMs (Nogueira et al. 2026). No correlated
  failures among unrelated C compilers (Yang et al. 2011).
- **What does binding a model to existing code cost at the margin?** "No initial
  infrastructure investment can make the marginal cost … cheap" (Davis et al. 2020)
  against a second binding that took about an engineer-week (Howard et al. 2025).
  OmniLink took two person-weeks on an existing model (Hackett et al. 2026).
- **Does incremental migration reduce risk?**
  - Yes: Brodie & Stonebraker, the SEI, OORP, Fowler.
  - "its inherent complexity might actually increase the overall migration risk"
    (Bisbal et al. 1999). Incremental splitting reproduces the legacy architecture
    (Seacord et al. 2001).
- **Deterministic tooling, or agents?**
  - Agents far ahead of recipe tools on end-to-end upgrades (MigrationBench,
    FreshBrew; X).
  - AST tooling "'always correct'" (Nikolov et al. 2025); deterministic orchestration
    as accurate and up to 3.5× cheaper (Lwin & Kumar 2026; X).
  - Refactoring engines themselves have hundreds of recorded behaviour-changing bugs
    (Gheyi et al. 2026).
- **Does AI make experienced developers faster on mature code?** An RCT found tasks
  took 19% longer, and its authors call the later speed-up estimate unreliable
  (Becker et al. 2025, 2026). The vendor migration reports give order-of-magnitude
  estimates. The tasks and the measurements differ.
- **Internal inconsistencies recorded at the primary.**
  - RefactorBench: base success "18%" in the text against 22% in the abstract and
    Table 2.
  - Liu et al. 2024: the semantic/syntax split is 18+4 in §4.1 but 10+6 and 3+1 in
    §4.2.
  - FreshBrew: 54.3% against 52.3%.
  - Staats et al.: the misclassification range is 31.7% in one place and 39.8% in
    another.
  - Gunawi et al.: the "16%" is a share of root-cause tags among known causes, not of
    outages.
  - Queensland Health: the payments to IBM differ ($25.7M against more than $37M)
    within one report.
  - GOV.UK: whether the transition completed (312 organisations or 176) is disputed in
    reader comments.
  - Xavier et al. 2017: two secondary sources report 28% and 14.78%.
- **Corrections to citations as the passes received them.**
  - The 2020 Shopify retrospective is by Müller, not Westeinde.
  - fish's post is dated 28 December 2024.
  - *Move Fast and Fix Things* is by Martí (2015); Toth wrote the Scientist post.
  - The Cedar industry paper is titled "How We Built Cedar: A Verification-Guided
    Approach".
  - The MongoDB paper's author order is Davis, Hirschhorn & Schvimer.
  - The AWS authorization paper appeared at ICSE 2025.
  - The TOGA critique appeared at ISSTA 2023.

## 14. Sources that belong to sibling surveys

Recorded here without being surveyed further.

- **`design-iteration`:**
  - the Mikado method as an iteration procedure;
  - the forced-versus-convenience ordering rationale (§3.3);
  - agents executing specified refactorings far better than choosing them (Thillen
    et al. 2026);
  - Beck's *Tidy First?* economics;
  - Shopify's advice to choose the approach by the usefulness of its intermediate
    state.
- **`decomposition-evaluation`:**
  - MoJoFM, a2a and c2c as recovery measures, and their disputes (§1.1);
  - propagation cost (MacCormack et al. 2006);
  - the transition measures of §11.4;
  - Chrome toggle lifetime and Packwerk violation counts as measures of stalled
    transitions;
  - the METR RCT design and its self-reported unreliability.
- **`design-representations`:**
  - reflexion models and maps;
  - design structure matrices (Sangal et al. 2005);
  - the horseshoe's three transformation levels (Kazman et al. 1998);
  - Uber's domain and gateway diagrams;
  - Grove's preservation baseline as a representation of a contract.
- **`strategy-catalogues`:**
  - the §5 table;
  - the *Patterns of Legacy Displacement* catalogue (Cartwright, Horn & Lewis);
  - Newman's decomposition patterns;
  - the *Object-Oriented Reengineering Patterns* migration strategies
    (Demeyer, Ducasse & Nierstrasz 2003);
  - Chicken Little and Butterfly;
  - Stripe's version-change modules;
  - Kubernetes' skew rules.
- **`compositional-reasoning`:**
  - Fonseca et al. 2017 on bugs at verified-system edges;
  - Cedar's verification-guided development;
  - ShardStore's reference models;
  - OmniLink and multi-grained specifications;
  - Specula's finding that agents weaken models.
- **`decomposition-moves`:** the SEI finding that incremental splitting reproduces
  the legacy architecture, and the §7.4 recompositions that moved complexity, as
  evidence for "a redraw through a fixed design does not create independence".

## 15. Search silence and limits

**Silences** (searches that found no primary source):

- **No measured comparison of rewrite against incremental outcomes** on the same
  system or across projects, human-era or agent-era. The literature states the gap
  itself (Bergey et al. 1999; Bisbal et al. 1999; Khadka et al. 2015). Every rewrite
  baseline found is a counterfactual estimate (§8.2).
- **No first-hand post-mortem of a failed or abandoned AI-driven rewrite.** Failure
  appears only inside success reports and in benchmarks.
- **No evaluated AI-driven migration of persistent data.**
- **No independent audit of Amazon's "4,500 developer-years" claim.** The primary
  post could not be read without a login.
- **No comparison of ordering strategies** on real transitions (§3.3).
- **No readable independent evaluation of the Mikado method.** One 2022 paper
  exists; its text and abstract could not be accessed.
- **No industrial application of the Butterfly methodology.**
- **No primary text of Brodie & Stonebraker.** Chicken Little rests on secondary
  accounts.
- **No empirical adequacy data for hand-written characterisation or golden-master
  suites.** A snapshot-testing study says their effectiveness is unstudied (Fujita et
  al. 2023). The closest evidence concerns machine-generated suites.
- **No evaluation of LLMs recovering hidden runtime, configuration-driven or
  shared-state coupling.** Every LLM recovery study found uses static inputs.
- **No independent evaluation of vendor change-coupling tools.**
- **No measured false-negative rate for shadow or dark-launch testing.** No reported
  regression missed by Diffy's noise cancellation. No mismatch statistics for
  GitHub's permissions rewrite.
- **No first-hand post-mortem of an incremental migration that failed outright**, as
  distinct from stalling or being reversed.
- **No source for migration-specific failure rates.** None traces to published data,
  and the general Standish figures are called "opinion" by Standish (§7.5).
- **No long-run maintainability study of automatically translated code.** The longest
  follow-ups found are three years (Dropbox) and eight months (the Times).
- **No real-options valuation applied to an actual legacy redesign decision.**
- **The Ubuntu `date -r` escape.** Whether the GNU test suite contains a
  `date -r` case, and so whether this was a gap in the suite, was not established.

**Items not searched after the shared search budget ran out.** The passes shared one
session-wide web-search budget, and it was exhausted part-way through. These are
coverage gaps, not findings of absence:

- named post-mortems of stalled strangler migrations;
- first-hand reports of successful parallel runs of bank or payroll cores;
- Uber and Salesforce reports on LLM-driven migration;
- Sam Newman's primary text on parallel run and change data capture;
- follow-ups on the Khan Academy monolith shutdown, Shopify's legacy renderer
  retirement, Cloudflare's FL1 turn-off, and Segment's Centrifuge;
- the Bloor data-migration surveys;
- Microsoft's shadow-mode migration of "60,000 apps".

**Access limits.**

- **Paywalled or bot-walled:** *Designing Data-Intensive Applications* ch. 4;
  *Refactoring Databases* ch. 5; Fowler's *Refactoring* 2nd ed.; Beck's *Tidy First?*;
  Newman's *Monolith to Microservices*; *Working Effectively with Legacy Code* ch. 13;
  Sneed's full papers; the Brooks 1995 retraction (secondary only).
- **Behavioural incompatibility across library releases.** The study of this (Mostafa
  et al. 2017) could be read only through secondary citations.
- **Configuration-dependent behaviour**, as a blind spot of discovery. The author
  copy of Xu et al. 2015 returned 404, and the paper is closed-access. Yin et al.
  2011 was named but not pursued before the search budget ran out. No primary
  source on configuration-dependent contracts was read.
- **The TSB independent review** was read only by one pass, from OCR.
- **The Kelley, Lattner and Hacktron critiques** of vendor reports were read. The
  vendors' own later corrections, if any, were not sought.

**Limits of the evidence base.**

- **Company self-reports dominate.** The first-hand engineering reports (R) are mostly
  written by the companies involved, often as recruiting or product material, and
  report successes.
- **Official inquiries cover failures only.**
- **The AI-era reports are recent and vendor-correlated** (§8.8).
- **The controlled evidence (X) is largely benchmark-level:** small programs,
  seeded faults, contest problems.
- **The in-repository case is a single subject** in the commissioning human's own
  repository.
- **The survey's own synthesis is marked as such.** Every **Inference** and
  **Hypothesis** label marks the survey's synthesis, not a source's claim.

## 16. References

Each entry gives the source as it was read. In brackets it gives the evidence
letter this survey assigns and how the source was accessed:

- **full**: the primary text was read;
- **partial**: named sections of the primary were read;
- **abstract**: only the abstract, landing page or introduction was read;
- **secondary**: the source was read only through another source;
- **inaccessible** or **not read**: §15 records the attempt or the omission.

Text in quotation marks or italics is the source's own title. Unquoted text
describes the source. Several entries name the version actually read, such as a
preprint, an archived copy or an author's copy. Where the body cites one source
under more than one key, its entry lists them all.

**In-repository sources.** Paths are relative to the repository root.

- `plugins/linkuistics/skills/simplify-project/SKILL.md` (§1.3, §2.2, §6.1, §9.1,
  §11.1).
- `plugins/linkuistics/skills/codebase-design/SKILL.md` and its
  `references/design-examples.md` (§9.2).
- `plugins/grove/skills/grove-planning/SKILL.md` and
  `plugins/grove/skills/grove/references/decompose.md` (§9.3).
- `plugins/linkuistics/skills/model-led-development/SKILL.md` (§6.6, §9.4).
- `docs/results-of-formal-methods-trial.md` and `docs/formalism-findings.md`
  (§6.4, §9.4).
- `docs/preservation-baseline.md`, measured on 2026-08-24 at jj change
  `uwuvxpkowmpumtukrknzxqptvpklmlwp` (§2.3, §9.5, §11).
- `docs/specs/module-decomposition.md` (§2.3, §9.5).
- The modularity refactor's commits: `8244f430a2ce`, the plan and its brief
  (2026-08-28); `afa821cccd20`, the repairs that followed the plan review; and
  `c851a6ebfb95`, a later drift finding (2026-09-08) (§2.1, §3.3, §9.5).

**Sibling surveys.**

- `docs/research/decomposition-moves.md`: §4.3, §5.4 and §10.4 (§4, §7.4, §8,
  §14).
- `docs/research/compositional-reasoning.md`: §5.8, whose two readings of
  equivalence cost §8.5 carries forward (also §11.4, §14).
- `docs/research/compositional-reasoning-a.md`: §5.4, and its reading of Baumann
  et al. 2012 and Woodcock et al. 2026 (§6.4, §8.5, §9.4).

**Literature.**

- **Abid et al. 2020.** "30 Years of Software Refactoring Research: A Systematic Literature Review" (Chaima Abid, Vahid Alizadeh, Marouane Kessentini, Thiago do Nascimento Ferreira & Danny Dig, 2020). https://arxiv.org/pdf/2007.02194 *[M; full]*
- **Ali et al. 2018.** Architecture consistency: state of the practice, challenges and requirements (Ali, Baker, O'Crowley, Herold & Buckley, 2018). https://www.diva-portal.org/smash/get/diva2:1157550/FULLTEXT01.pdf (Empirical Software Engineering 23(1):224–258) *[M; partial]*
- **Alshahwan et al. 2024.** "Automated Unit Test Improvement using Large Language Models at Meta" (TestGen-LLM; Alshahwan, Chheda, Finegenova, Gokkaya, Harman, Harper, Marginean, Sengupta & Wang, FSE 2024 industry). https://arxiv.org/pdf/2402.09171 *[R; partial]*
- **Ambler & Sadalage 2006.** The database-refactoring "transition period" (Ambler & Sadalage, 2006; Ambler, essay revised c. 2023). https://www.red-gate.com/simple-talk/databases/sql-server/database-administration-sql-server/refactoring-databases-the-process/ (authorised excerpt of ch. 3 of *Refactoring Databases: Evolutionary Database Design*, Addison-Wesley 2006, republished on Simple Talk 9 Jan 2007); https://agiledata.org/essays/database-refactoring-process.html (Ambler's current essay on the same process) *[A; partial]*
- **Ammons et al. 2002.** "Mining Specifications" (Glenn Ammons, Rastislav Bodík & James Larus, POPL 2002). https://www.cs.purdue.edu/homes/xyzhang/fall07/Papers/p4-ammons.pdf (course-hosted copy; DOI 10.1145/503272.503275) *[M; partial]*
- **Ananian & Sastry 2020.** Wikimedia's Parsoid ported from JavaScript to PHP with byte-identical output as the target (C. Scott Ananian & Subramanya Sastry, 12 Feb 2020; events 2017–2019). https://phabricator.wikimedia.org/phame/post/view/189/parsoid_in_php_or_there_and_back_again/ (linked from https://www.mediawiki.org/wiki/Parsoid/PHP) *[R; full]*
- **Andrade et al. 2022.** From monolith to microservices: static and dynamic analysis comparison (Andrade, Santos & Rito Silva, 2022). https://arxiv.org/pdf/2204.11844v1 *[X; full]*
- **Antoniadis et al. 2020.** Static analysis of Java enterprise applications: frameworks and caches, the elephants in the room (Antoniadis, Filippakis, Krishnan, Ramesh, Allen & Smaragdakis, 2020). https://yanniss.github.io/enterprise-pldi20.pdf (PLDI 2020) *[X; partial]*
- **Auditor General of Canada 2018.** Canada's Phoenix pay system 2016: pilot cancelled; advice to run old and new in parallel not considered (Auditor General of Canada, 2018). https://publications.gc.ca/collections/collection_2018/bvg-oag/FA1-27-2018-1-1-eng.pdf (2018 Spring Reports, Report 1, "Building and Implementing the Phoenix Pay System") *[R; partial]*
- **Bache 2019; Bache 2021.** Approval testing vs golden master / snapshot / characterization (Emily Bache, 2013, 2019, 2021). https://coding-is-like-cooking.info/2021/03/why-we-should-be-saying-approval-testing-instead-of-golden-master/ ; https://coding-is-like-cooking.info/2013/09/approval-testing/ ; https://coding-is-like-cooking.info/2019/08/approvals-and-mutation-testing/ *[A; full]*
- **Bailis et al. 2015.** Feral concurrency control: an empirical investigation of modern application integrity (Bailis, Fekete, Franklin, Ghodsi, Hellerstein & Stoica, 2015). https://www.bailis.org/papers/feral-sigmod2015.pdf (SIGMOD 2015) *[M; partial]*
- **Barak 2026.** We Rewrote JSONata with AI in a Day, Saved $500K/Year: gnata (Nir Barak / Reco, 2026). https://www.reco.ai/blog/we-rewrote-jsonata-with-ai (25 Mar 2026; secondary pointer via https://simonwillison.net/tags/vibe-porting/) *[R; full]*
- **Barr et al. 2015.** "The Oracle Problem in Software Testing: A Survey" (Earl Barr, Mark Harman, Phil McMinn, Muzammil Shahbaz & Shin Yoo, IEEE TSE 2015). https://ieeexplore.ieee.org/ielx7/32/7106034/06963470.pdf (open access, CC-BY; DOI 10.1109/TSE.2014.2372785) *[M; partial]*
- **Baumann et al. 2012.** "Lessons learned from microkernel verification — specification is the new bottleneck" (Christoph Baumann, Bernhard Beckert, Holger Blasum & Thorsten Bormer, SSV 2012, EPTCS 102:18–32). arXiv:1211.6186. Used as read and cited by `compositional-reasoning-a`; not re-read here. *[R; via `compositional-reasoning-a`]*
- **Beck 2012.** "Make the change easy, then make the easy change" (Kent Beck, tweet, 25 Sep 2012). https://twitter.com/KentBeck/status/250733358307500032 (text retrieved from the Twitter syndication endpoint; also quoted verbatim in Fowler 2015) *[A; full]*
- **Beck 2023.** *Tidy First?* (Kent Beck, O'Reilly 2023) — via author interview and newsletter. https://se-radio.net/2024/05/se-radio-615-kent-beck-on-tidy-first/ (episode page with transcript); https://tidyfirst.substack.com/p/constantines-equivalence ; https://newsletter.kentbeck.com/p/first-after-later-never *[A; partial]*
- **Becker et al. 2025; Becker et al. 2026.** METR randomized controlled trial of early-2025 AI on experienced open-source developers, and the 2026 design update (Becker, Rush, Barnes, Rein, 2025; Becker, Rush, Cunningham, Rein, Mahamud, 2026). https://arxiv.org/abs/2507.09089 (v2, 25 Jul 2025) ; https://metr.org/blog/2026-02-24-uplift-update/ (24 Feb 2026) *[X; partial]*
- **Bélanger & DeVille 2018.** "How we rolled out one of the largest Python 3 migrations ever" (Max Bélanger & Damien DeVille, Dropbox Tech, 25 Sep 2018). https://dropbox.tech/application/how-we-rolled-out-one-of-the-largest-python-3-migrations-ever *[R; full]*
- **Bergey et al. 1999.** Options Analysis for Reengineering: cheap code-level transformation versus architectural transformation (Bergey, Smith, Weiderman & Woods, 1999). https://www.sei.cmu.edu/documents/2233/1999_004_001_16718.pdf (CMU/SEI-99-TN-014) *[A; partial]*
- **Bird et al. 2009.** The promises and perils of mining git (Bird, Rigby, Barr, Hamilton, German & Devanbu, 2009). https://turingmachine.org/~dmg/papers/dmg2009_msr_git.pdf (MSR 2009) *[A; partial]*
- **Bisbal et al. 1997.** A survey of research into legacy system migration (Bisbal, Lawless, Wu, Grimson, Wade, Richardson & O'Sullivan, 1997). https://publications.scss.tcd.ie/tech-reports/reports.97/TCD-CS-1997-01.pdf (Trinity College Dublin TCD-CS-1997-01) *[A; partial]*
- **Bisbal et al. 1999.** Legacy information systems: redevelopment, wrapping, migration and three cut-over strategies (Bisbal, Lawless, Wu & Grimson, 1999). https://doi.org/10.1109/52.795108 (IEEE Software 16(5):103–111). Copy read: https://csis.pace.edu/~marchese/CS775/Proj1/legacyinfosys_directions.pdf *[A; full]*
- **Blanchard 2026.** chardet 7.0: a ground-up, MIT-licensed rewrite behind the same API (Dan Blanchard, 2026; with Willison's account). https://dan-blanchard.github.io/blog/chardet-rewrite-controversy/ (29 Mar 2026) ; secondary https://simonwillison.net/2026/Mar/5/chardet/ *[R; full]*
- **Bogart et al. 2016.** "How to Break an API: Cost Negotiation and Community Values in Three Software Ecosystems" (Bogart, Kästner, Herbsleb & Thung, FSE 2016) + "When and how to make breaking changes: Policies and practices in 18 open source software ecosystems" (same authors, TOSEM 2021). https://www.cs.cmu.edu/~ckaestne/pdf/fse16.pdf ; https://www.cs.cmu.edu/~ckaestne/pdf/tosem21.pdf *[M; partial]*
- **Boulton et al. 2025.** "Cloudflare just got faster and more secure, powered by Rust" (Richard Boulton et al., Cloudflare blog, 26 Sep 2025). https://blog.cloudflare.com/20-percent-internet-upgrade/ *[R; full]*
- **Box 2020.** Istio consolidates its control-plane microservices into one binary, istiod (Craig Box, 19 Mar 2020; events 2017–2020). https://istio.io/latest/blog/2020/istiod/ *[R; full]*
- **Briechle et al. 2026.** Towards LLM-assisted architecture recovery for real-world ROS 2 systems (Briechle et al., 2026). https://arxiv.org/pdf/2605.20055v1 *[X; partial]*
- **Brodie & Stonebraker 1995.** Chicken Little vs Cold Turkey: incremental migration through gateways (Brodie & Stonebraker, 1993 technical report; 1995 book). book *Migrating Legacy Systems: Gateways, Interfaces & the Incremental Approach* (Morgan Kaufmann, 1995), record https://books.google.com/books/about/Migrating_Legacy_Systems.html?id=F3xRAAAAMAAJ ; technical report "DARWIN: On the Incremental Migration of Legacy Information Systems", GTE Laboratories TR-0222-10-92-165 (1993), record https://www.semanticscholar.org/paper/b43a95b5e698f135e0f52a7e93c706288037700b . Secondary sources used: W. H. Highleyman, *Availability Digest* review (March 2007) https://www.availabilitydigest.com/private/0203/legacy_migratition.pdf ; Bisbal et al., TCD-CS-1999-38, the report read for Wu et al. 1997; Demeyer, Ducasse & Nierstrasz 2003 *[A; secondary]*
- **Brooks 1975.** *The Mythical Man-Month: Essays on Software Engineering* (Frederick P. Brooks Jr., Addison-Wesley, 1975), ch. 5 "The Second-System Effect" and ch. 11 "Plan to Throw One Away". Read from an online scan of chs. 1–15. *[A; partial]*
- **Brooks 1995.** *The Mythical Man-Month*, Anniversary Edition (Addison-Wesley, 1995), in which Brooks retracts "plan to throw one away". Read only as a reader's quotation of p. 265 in a comment on Tim Bray, "Build One to Throw Away" (2008): https://www.tbray.org/ongoing/When/200x/2008/08/22/Build-One-to-Throw-Away *[A; secondary]*
- **Cai et al. 2025 (RustMap).** RustMap: project-scale C-to-Rust migration via program analysis and LLM (Cai, Liu, Huang, … Jiang, 2025). https://arxiv.org/abs/2503.17741 (22 Mar 2025) *[X; full]*
- **Calçado 2014.** "Building Products at SoundCloud — Part I: Dealing with the Monolith" and "Part II: Breaking the Monolith" (Phil Calçado, SoundCloud Backstage Blog, June 2014). https://developers.soundcloud.com/blog/building-products-at-soundcloud-part-1-dealing-with-the-monolith ; https://developers.soundcloud.com/blog/building-products-at-soundcloud-part-2-breaking-the-monolith *[R; full]*
- **Calçado 2015.** SoundCloud's monolith-to-services move: extraction that stalled, then a strangler, then "Back-end for Front-end" (BFF) (Phil Calçado, 8 and 18 Sep 2015; events 2011–2015). https://philcalcado.com/2015/09/08/how_we_ended_up_with_microservices.html ; https://philcalcado.com/2015/09/18/the_back_end_for_front_end_pattern_bff.html *[R; full]*
- **Canonical 2026; uutils release notes 2026.** "An update on rust-coreutils" (Ravi Sharma, Canonical, Ubuntu Discourse, 22 Apr 2026), with the uutils coreutils release notes (0.2.0, 0.9.0, 0.12.0). https://discourse.ubuntu.com/t/an-update-on-rust-coreutils/80773 ; https://github.com/uutils/coreutils/releases *[R; full for the update, selected release notes]*
- **Carlini 2026.** Building a C compiler with a team of parallel Claudes (Nicholas Carlini / Anthropic, 2026). https://www.anthropic.com/engineering/building-c-compiler (5 Feb 2026) *[R; full]*
- **Cartwright et al. 2021, *Extract Product Lines*.** "Extract Product Lines" (Cartwright, Horn & Lewis, 21 July 2021). https://martinfowler.com/articles/patterns-legacy-displacement/extract-product-lines.html *[R; full]*
- **Cartwright et al. 2021, *Feature Parity*.** "Feature Parity" (Cartwright, Horn & Lewis, 27 July 2021). https://martinfowler.com/articles/patterns-legacy-displacement/feature-parity.html *[R; full]*
- **Cartwright et al. 2022, *Divert the Flow*.** "Divert the Flow" (Cartwright, Horn & Lewis, 20 Jan 2022). https://martinfowler.com/articles/patterns-legacy-displacement/divert-the-flow.html *[R; full]*
- **Cartwright et al. 2022, *Transitional Architecture*.** "Transitional Architecture" (Cartwright, Horn & Lewis, 28 Mar 2022), read with "Legacy Mimic" (12 Jan 2022). https://martinfowler.com/articles/patterns-legacy-displacement/transitional-architecture.html ; https://martinfowler.com/articles/patterns-legacy-displacement/legacy-mimic.html *[A, with a worked consultancy example R; full]*
- **Cartwright et al. 2024 (*Event Interception*).** "Event Interception" (Cartwright, Horn & Lewis, 5 Mar 2024). https://martinfowler.com/articles/patterns-legacy-displacement/event-interception.html *[R; full]*
- **Cartwright, Horn & Lewis 2021–2024 (also cited as Cartwright et al. 2021, hub article).** "Patterns of Legacy Displacement": hub article and pattern series (Ian Cartwright, Rob Horn & James Lewis, martinfowler.com, 2021–2024). https://martinfowler.com/articles/patterns-legacy-displacement/ *[R for the consultancy's cases, A for the patterns; full]*
- **Cataldo et al. 2009.** Software dependencies, work dependencies, and their impact on failures (Cataldo, Mockus, Roberts & Herbsleb, 2009). https://herbsleb.org/web-pubs/pdfs/cataldo-software-2009.pdf (TSE 35(6):864–878) *[M; partial]*
- **CBA annual reports 2008–2013.** Commonwealth Bank of Australia annual reports, 2008 to 2013: every passage on the core-banking replacement. Archive: https://www.commbank.com.au/about-us/opportunity-initiatives/performance-reporting/archive.html *[R; partial]*
- **Chakarov et al. 2025.** Formally verified cloud-scale authorization (Chakarov et al., 2025) — AWS AuthV2 replacing AuthV1. https://cdn.amazon.science/bb/40/22ac44f84f6d8eb625ac9666a00f/formally-verified-cloud-scale-authorization.pdf (ICSE 2025, DOI 10.1109/ICSE55347.2025.00166) *[R; full]*
- **Chand et al. 2026.** DepWareTrans: dependency-aware incremental repository migration across co-executable languages (Chand, Pretschner, Haupt, Zhu, Pandey, 2026). https://arxiv.org/abs/2608.14128 (14 Aug 2026) *[X; abstract]*
- **Chandrasekaran 2024.** "Embracing the Strangler Fig pattern for legacy modernization [Part one]" (Premanand Chandrasekaran, Thoughtworks, 2024). https://www.thoughtworks.com/insights/articles/embracing-strangler-fig-pattern-legacy-modernization-part-one *[R; full]*
- **Changelog #277, 2017.** "The Story of Visual Studio Code", Changelog Interviews episode #277, with Julia Liuson, Chris Dias and PJ Meyer (Nov 2017). https://changelog.com/podcast/277 (transcript searched for the passages on origins) *[R; partial]*
- **Chedeau 2026.** Porting 100k lines from TypeScript to Rust using Claude Code in a month (Christopher Chedeau "vjeux", 2026). https://blog.vjeux.com/2026/analysis/porting-100k-lines-from-typescript-to-rust-using-claude-code-in-a-month.html (25 Jan 2026) *[R; full]*
- **Chen 2003.** "Why not just block the apps that rely on undocumented behavior?" (Raymond Chen, *The Old New Thing*, 24 Dec 2003). https://devblogs.microsoft.com/oldnewthing/20031224-00/?p=41363 *[R; full]*
- **Chen 2006.** "Tales of Application Compatibility", bonus chapter of *The Old New Thing* (Raymond Chen, Addison-Wesley, 2006). https://ptgmedia.pearsoncmg.com/images/9780321440303/samplechapter/Chen_bonus_ch01.pdf *[R; partial]*
- **Chen et al. 2020.** Revisiting the relationship between fault detection, test adequacy criteria, and test set size (Chen, Gopinath, Tadakamalla, Ernst, Holmes, Fraser, Ammann & Just, 2020). https://homes.cs.washington.edu/~rjust/publ/mutants_faults_revisited_ase_2020.pdf (ASE 2020, DOI 10.1145/3324884.3416667) *[M; partial]*
- **Cheng et al. 2025 (SysMoBench).** "SysMoBench: Evaluating AI on Formally Modeling Complex Real-World Systems" (Qian Cheng et al., preprint, v3 Jan 2026). https://arxiv.org/pdf/2509.23130 *[X; partial]*
- **Cheng et al. 2026 (Specula).** "Specula: Scaling formal specifications for autonomous model checking of system code" (Qian Cheng et al., preprint, v2 Aug 2026). https://arxiv.org/pdf/2607.25333 *[M; partial]*
- **Chikofsky & Cross 1990.** Reverse engineering, design recovery, restructuring and reengineering: a taxonomy (Chikofsky & Cross, 1990). https://doi.org/10.1109/52.43044 (IEEE Software 7(1):13–17); copy https://www.cs.cmu.edu/~aldrich/courses/654-sp05/ReengineeringTaxonomy.pdf *[A; full]*
- **Christian & Rodgers 2019.** Slack desktop client rebuilt as an incremental "Ship of Theseus" (Mark Christian & Johnny Rodgers, 22 Jul 2019; events ~2017–2019). https://slack.engineering/rebuilding-slack-on-the-desktop/ *[R; full]*
- **Chudnov et al. 2018.** Continuous formal verification of Amazon s2n (Chudnov et al., 2018). https://d1.awsstatic.com/Security/pdfs/Continuous_Formal_Verification_Of_Amazon_s2n.pdf (CAV 2018, LNCS 10982, pp. 430–446) *[R; full]*
- **Churchill et al. 2019.** Semantic program alignment for equivalence checking (Churchill, Padon, Sharma & Aiken, 2019). https://theory.stanford.edu/~aiken/publications/papers/pldi19.pdf (PLDI 2019, DOI 10.1145/3314221.3314596) *[X; partial]*
- **Cirstea et al. 2024.** Validating traces of distributed programs against TLA+ specifications (Cirstea, Kuppe, Loillier & Merz, 2024). https://arxiv.org/pdf/2404.16075 (SEFM 2024, LNCS 15280) *[M; partial]*
- **CodeScene documentation.** Temporal coupling (CodeScene documentation, v3.2.9). https://docs.enterprise.codescene.io/versions/3.2.9/guides/technical/temporal-coupling.html *[A; full]*
- **Comella-Dorda et al. 2001.** "Incremental Modernization of Legacy Systems" (Santiago Comella-Dorda, Grace A. Lewis, Pat Place, Dan Plakosh & Robert C. Seacord, CMU/SEI-2001-TN-006, July 2001). https://www.sei.cmu.edu/documents/1968/2001_004_001_13799.pdf *[R; partial]*
- **Cornelissen et al. 2009.** A systematic survey of program comprehension through dynamic analysis (Cornelissen, Zaidman, van Deursen, Moonen & Koschke, 2009). https://web-backend.simula.no/sites/default/files/publications/Simula.SE.477.pdf (TSE 35(5), accepted manuscript) *[M; partial]*
- **Covey-Brandt 2025.** Accelerating Large-Scale Test Migration with LLMs (Charles Covey-Brandt / Airbnb, 2025). https://airbnb.tech/infrastructure/accelerating-large-scale-test-migration-with-llms/ (page undated; originally on Medium, first HN submission 19 Mar 2025) *[R; full]*
- **Crane 2024–2025.** rav1d: transpile dav1d to Rust, then rewrite to safe Rust — 7 person-months estimated, over 20 spent, still 5–6% slower (Crane / Immunant for ISRG Prossimo, 2024–2025). https://www.memorysafety.org/blog/porting-c-to-rust-for-av1/ (9 Sept 2024); https://www.memorysafety.org/blog/rav1d-performance-optimization/ (Sept 2024); https://www.memorysafety.org/blog/rav1d-perf-bounty/ (May 2025) *[R; full]*
- **Dangoor 2019–2021 (also cited as Khan Academy 2019–21).** Kevin Dangoor's "Goliath" series on the Khan Academy blog: "Go + Services = One Goliath Project" (20 Dec 2019); "Incremental Rewrites with GraphQL" (18 Nov 2020); "Half a million lines of Go" (13 May 2021); "Technical choices behind a successful rewrite project" (9 Dec 2021). Read with Kosarchyn 2021. https://blog.khanacademy.org/go-services-one-goliath-project/ ; https://blog.khanacademy.org/incremental-rewrites-with-graphql/ ; https://blog.khanacademy.org/half-a-million-lines-of-go/ ; https://blog.khanacademy.org/technical-choices-behind-a-successful-rewrite-project/ *[R; full]*
- **Dangoor 2020.** "Incremental Rewrites with GraphQL" (Kevin Dangoor, Khan Academy blog, 18 Nov 2020). https://blog.khanacademy.org/incremental-rewrites-with-graphql/ *[R; full]*
- **Dangoor 2021.** "Technical choices behind a successful rewrite project" (Kevin Dangoor, Khan Academy blog, 9 Dec 2021). https://blog.khanacademy.org/technical-choices-behind-a-successful-rewrite-project/ *[R; full]*
- **Daniel et al. 2007.** Automated testing of refactoring engines (Daniel, Dig, Garcia & Marinov, 2007). http://dig.cs.illinois.edu/papers/AutomatedTestingOfRefactoringEngines.pdf (ESEC/FSE 2007, DOI 10.1145/1287624.1287651) *[M; full]*
- **Davis et al. 2020.** eXtreme modelling in practice (Davis, Hirschhorn & Schvimer, 2020). https://arxiv.org/pdf/2006.00915 (PVLDB 13(9):1346–1358, 2020) *[R; full]*
- **De Marco et al. 2018.** New York Times: 2 MLOC of COBOL translated to Java; testing took 70–80% of the time (De Marco, Iancu & Asinofsky, 2018). https://arxiv.org/abs/1808.03724 (ICSME 2018 industry track, DOI 10.1109/ICSME.2018.00055) *[R; full]*
- **Dehghani 2018.** "How to break a Monolith into Microservices" (Zhamak Dehghani, martinfowler.com, 24 Apr 2018). https://martinfowler.com/articles/break-monolith-into-microservices.html *[A; full]*
- **Demeyer, Ducasse & Nierstrasz 2003.** The "Migration Strategies" pattern language of *Object-Oriented Reengineering Patterns* (Serge Demeyer, Stéphane Ducasse & Oscar Nierstrasz, Morgan Kaufmann 2003; re-released by the authors under CC BY-SA 3.0), read from the authors' source. https://raw.githubusercontent.com/SquareBracketAssociates/OORP/master/MigrationStrategies.tex *[A; partial]*
- **Di Francesco et al. 2018.** "Migrating towards Microservice Architectures: an Industrial Survey" (Paolo Di Francesco, Patricia Lago & Ivano Malavolta, ICSA 2018). http://www.ivanomalavolta.com/files/papers/ICSA_2018.pdf *[M; full]*
- **Di Penta et al. 2020.** Refactoring-induced bugs, a differentiated replication (Massimiliano Di Penta, Gabriele Bavota & Fiorella Zampetti, ESEC/FSE 2020), with the ICSE 2018 poster it replicates (Ferreira et al. 2018). https://anderson-uchoa.github.io/publications/FerreiraEDA18.pdf (ICSE 2018 Companion, 2-page poster); https://arxiv.org/pdf/2009.11685 (ESEC/FSE 2020, DOI 10.1145/3368089.3409695) *[M; full]*
- **Dig & Johnson 2006.** "How do APIs evolve? A story of refactoring" (Danny Dig & Ralph Johnson, J. Softw. Maint. Evol. 2006). https://dig.cs.illinois.edu/papers/JSME_API_Evolution.pdf (preprint; DOI 10.1002/smr.328) *[M; partial]*
- **Diggs et al. 2024.** LLMs and legacy-code comprehension: MITRE studies (Diggs et al. 2024; Sabetto et al. 2025). https://arxiv.org/abs/2411.14971 ; https://arxiv.org/abs/2506.11007 *[M; abstract]*
- **Disselkoen et al. 2024.** Cedar: verification-guided development with differential random testing (Disselkoen et al., 2024; Cutler et al., 2024). https://arxiv.org/pdf/2407.01688 (FSE 2024 Industry, DOI 10.1145/3663529.3663854); https://arxiv.org/pdf/2403.04651 (OOPSLA 2024, extended version) *[R; full]*
- **Dodds 2017.** "Effective Snapshot Testing" (Kent C. Dodds, 2017), transcribing Justin Searls' "Thoughts on snapshot testing". https://kentcdodds.com/blog/effective-snapshot-testing *[A; partial]*
- **DOJ OIG 2005.** FBI Virtual Case File, the replacement that failed (U.S. DOJ Office of the Inspector General, Audit Report 05-07, Feb 2005; events 2001–2005). https://oig.justice.gov/sites/default/files/legacy/reports/FBI/a0507/final.pdf *[R; partial]*
- **DOJ OIG 2014.** FBI Sentinel, the replacement that eventually shipped (U.S. DOJ OIG, Audit Report 14-31, Sep 2014; events 2005–2014). https://www.oversight.gov/sites/default/files/documents/reports/2017-11/a1431.pdf *[R; partial]*
- **Dominus 2000.** "Report on the Perl 6 Announcement" (Mark-Jason Dominus, perl.com, 25 Jul 2000). https://www.perl.com/pub/2000/07/perl6.html/ *[R; full]*
- **Eich 1998.** Mozilla switches to NGLayout/XPFE (Brendan Eich, "development roadmap", 26 Oct 1998; events 1998). https://www-archive.mozilla.org/roadmap/roadmap-26-oct-1998.html (2008 archive snapshot of mozilla.org) *[R; full]*
- **Ellnestam & Brolund 2014.** The Mikado Method (Ola Ellnestam & Daniel Brolund, Manning 2014). https://manning-content.s3.amazonaws.com/download/3/558b9be-92a7-4ebf-90ba-c7fdd830aea7/MikadoMethod_CH01.pdf (publisher's free ch. 1); https://www.methodsandtools.com/archive/mikado.php (authors' article, Methods & Tools, Fall 2013) *[A; partial]*
- **Ernst et al. 2007.** "The Daikon system for dynamic detection of likely invariants" (Ernst, Perkins, Guo, McCamant, Pacheco, Tschantz & Xiao, Science of Computer Programming 2007). https://homes.cs.washington.edu/~mernst/pubs/daikon-tool-scp2007.pdf *[A; partial]*
- **Esparrachiari et al. 2018.** Tracking and controlling microservice dependencies (Esparrachiari, Reilly & Rentz, 2018). https://queue.acm.org/detail.cfm?id=3277541 (ACM Queue 16(4); also CACM 61(11)) *[R; full]*
- **Eveleens & Verhoef 2010.** The rise and fall of the Chaos report figures: provenance of software failure-rate statistics (Eveleens & Verhoef, 2010). https://doi.org/10.1109/MS.2009.154 (IEEE Software 27(1):30–36); author copy http://www.cs.vu.nl/~x/chaos/chaos.pdf *[M; full]*
- **Faulkner 2026.** How we rebuilt Next.js with AI in one week: vinext (Steve Faulkner / Cloudflare, 2026). https://blog.cloudflare.com/vinext/ (24 Feb 2026) *[R; full]*
- **FCA 2014.** RBS/NatWest/Ulster Bank 2012: backing out an upgrade to an incompatible prior version (FCA Final Notice, 2014). https://www.fca.org.uk/publication/final-notices/rbs-natwest-ulster-final-notice.pdf (19 Nov 2014) *[R; full]*
- **FCA 2022.** TSB 2018: FCA Final Notice on the migration programme (FCA, 2022). https://www.fca.org.uk/publication/final-notices/tsb-bank-plc-2022.pdf (20 Dec 2022). A parallel PRA final notice exists (not read) *[R; partial]*
- **Feathers 2002.** "Working Effectively With Legacy Code" (Michael Feathers, Object Mentor white paper, 2002). http://objectmentor.com/resources/articles/WorkingEffectivelyWithLegacyCode.pdf (fetched via Wayback: http://web.archive.org/web/20260503091837/http://objectmentor.com/resources/articles/WorkingEffectivelyWithLegacyCode.pdf) *[A; full]*
- **Feathers 2004.** Working Effectively with Legacy Code, ch. 1 "Changing Software" and ch. 4 "The Seam Model" (Michael Feathers, 2004). https://ptgmedia.pearsoncmg.com/images/9780131177055/samplepages/0131177052.pdf (publisher sample: front matter, ch. 1, ch. 4). Ch. 13 (characterization tests) and ch. 3 (sensing and separation) are **not** in the open sample — ch. 13 was read only through Alberto Savoia's secondary rendering, "Working Effectively With Characterization Tests" (Artima, 2007), https://www.artima.com/weblogs/viewpost.jsp?thread=198296 *[A; partial]*
- **Feathers 2016.** "Characterization Testing: writing tests to describe and fix existing code" (Michael Feathers, 2016). https://michaelfeathers.silvrback.com/characterization-testing *[A; full]*
- **Ferri & Coggrave 2024.** "Uncovering the Seams in Mainframes for Incremental Modernisation" (Alessio Ferri & Tom Coggrave, martinfowler.com, 10 Apr 2024). https://martinfowler.com/articles/uncovering-mainframe-seams.html *[R; full]*
- **fish-shell 2023, plan; fish-shell 2024.** "Fish 4.0: The Fish Of Theseus" (fish-shell developers, fishshell.com, 28 Dec 2024); PR #9512 "Rewrite it in Rust" (ridiculousfish, Jan 2023); and the port plan, "fish-riir-plan.md". https://fishshell.com/blog/rustport/ ; https://github.com/fish-shell/fish-shell/pull/9512 ; https://github.com/fish-shell/fish-shell/blob/master/doc_internal/fish-riir-plan.md *[R; full]*
- **Fonseca et al. 2017.** An empirical study on the correctness of formally verified distributed systems (Fonseca, Zhang, Wang & Krishnamurthy, 2017). https://homes.cs.washington.edu/~pfonseca/papers/eurosys2017-dsbugs.pdf (EuroSys 2017, DOI 10.1145/3064176.3064183) *[M; partial]*
- **Fowler 2004a.** "Strangler Fig Application", the original 2004 text (Martin Fowler, bliki, 29 June 2004). https://martinfowler.com/bliki/OriginalStranglerFigApplication.html *[A; full]*
- **Fowler 2004b.** "RefactoringMalapropism" (Martin Fowler, bliki, 2004). https://martinfowler.com/bliki/RefactoringMalapropism.html . The book *Refactoring* (2nd ed., Addison-Wesley 2018) was not accessible (§15). *[A; full]*
- **Fowler 2014a.** "Branch By Abstraction" (Martin Fowler, bliki, 7 Jan 2014). https://martinfowler.com/bliki/BranchByAbstraction.html *[A; full]*
- **Fowler 2014b.** "Sacrificial Architecture" (Martin Fowler, bliki, 20 Oct 2014). https://martinfowler.com/bliki/SacrificialArchitecture.html *[A; full]*
- **Fowler 2015.** "An example of preparatory refactoring" (Martin Fowler, 2015). https://martinfowler.com/articles/preparatory-refactoring-example.html *[A; full]*
- **Fowler 2020.** "Keystone Interface" (Martin Fowler, bliki, 29 Apr 2020). https://martinfowler.com/bliki/KeystoneInterface.html *[A; full]*
- **Fowler 2024.** "Strangler Fig Application", the revised text (Martin Fowler, bliki, 22 Aug 2024). https://martinfowler.com/bliki/StranglerFigApplication.html *[A; full]*
- **Fraser et al. 2015.** "Does Automated Unit Test Generation Really Help Software Testers? A Controlled Empirical Study" (Fraser, Staats, McMinn, Arcuri & Padberg, TOSEM 2015; extends ISSTA 2013). https://eprints.whiterose.ac.uk/id/eprint/96274/1/j15.pdf (DOI 10.1145/2699688) *[X; partial]*
- **Fritzsch et al. 2019.** "Microservices Migration in Industry: Intentions, Strategies, and Challenges" (Jonas Fritzsch, Justus Bogner, Stefan Wagner & Alfred Zimmermann, ICSME 2019). https://arxiv.org/pdf/1906.04702 *[M; full]*
- **Fujita et al. 2023.** "An Empirical Study on the Use of Snapshot Testing" (Fujita, Kashiwa, Lin & Iida, ICSME 2023). https://repository.ubn.ru.nl/bitstream/handle/2066/300272/300272.pdf?sequence=1 (publisher version; DOI 10.1109/ICSME58846.2023.00041) *[M; partial]*
- **Gall et al. 1998.** Detection of logical coupling based on product release history (Gall, Hajek & Jazayeri, 1998). https://plg.uwaterloo.ca/~migod/846/papers/gall-coupling.pdf (ICSM 1998) *[M; partial]*
- **Ganguli et al. 2020.** Slack: three-year table-by-table migration to Vitess (Ganguli, Iaquinti, Zhou, Chacón, 2020). https://slack.engineering/scaling-datastores-at-slack-with-vitess/ (1 Dec 2020) *[R; full]*
- **Garcia et al. 2013a.** A comparative analysis of software architecture recovery techniques (Garcia, Ivkovic & Medvidovic, 2013). https://www.dropbox.com/s/7afeoly4bm7p93s/ (author-hosted PDF linked from https://jgarcia.ics.uci.edu/?page_id=7); ASE 2013, pp. 486–496 *[X; full]*
- **Garcia et al. 2013b.** Obtaining ground-truth software architectures (Garcia, Krka, Mattmann & Medvidovic, 2013). https://www.dropbox.com/s/atnxcehejdlqlld/ (author-hosted, linked from https://jgarcia.ics.uci.edu/?page_id=7); ICSE 2013 SEIP, pp. 901–910 *[R; full]*
- **Gautam et al. 2025 (RefactorBench).** RefactorBench: evaluating stateful reasoning in language agents through code (Gautam, Garg, Jang, Sundaresan, Zilouchian Moghaddam / UC Berkeley & Microsoft, ICLR 2025). https://arxiv.org/abs/2503.07832 (v1 = ICLR 2025 camera-ready, 10 Mar 2025); data https://github.com/microsoft/RefactorBench *[X; full]*
- **GDS 2012.** "Testing the redirections" (Anna Shipman, Government Digital Service blog, 10 Dec 2012). https://gds.blog.gov.uk/2012/12/10/testing-the-redirections/ *[R; full]*
- **Gheyi et al. 2026.** Foundation models as oracles for refactoring correctness detection (Gheyi, Melo, Oliveira, Ribeiro, Fonseca, Empirical Software Engineering 2026). https://arxiv.org/abs/2605.02096 (v3, 13 Aug 2026) *[X; abstract]*
- **Gluck 2020.** "Introducing Domain-Oriented Microservice Architecture" (Adam Gluck, Uber Engineering, 23 July 2020). https://www.uber.com/blog/microservice-architecture/ *[R; full]*
- **Godlin & Strichman 2013.** Regression verification: proving the equivalence of similar programs (Godlin & Strichman, 2013 journal version of the 2009 DAC work). https://web.archive.org/web/2020id_/https://ie.technion.ac.il/~ofers/publications/stvr12.pdf (Software Testing, Verification and Reliability, published version 2013; DAC 2009 original not retrieved) *[T; full]*
- **Goldberg 2020.** "Testing sync at Dropbox" (Isaac Goldberg, Dropbox Tech, 20 Apr 2020). https://dropbox.tech/infrastructure/-testing-our-new-sync-engine *[R; full]*
- **Goldstein 2020.** Dropbox: 329k lines of CoffeeScript — manual incremental plan abandoned, automated conversion finished in 19 engineer-weeks (Goldstein / Dropbox, 2020, describing 2017). https://dropbox.tech/frontend/the-great-coffeescript-to-typescript-migration-of-2017 *[R; full]*
- **Gomes et al. 2022.** Evaluating the effectiveness of regression test suites for Extract Method validation (Gomes, Cordeiro & Alves, 2022). https://doi.org/10.1145/3559744.3559745 (SAST 2022) *[X; abstract]*
- **Google AIP-180 (also cited as AIP-180).** AIP-180, "Backwards compatibility" (Google API Improvement Proposals; created 23 July 2019, updated since). https://google.aip.dev/180 *[A; full]*
- **Google Cloud 2025.** Google Cloud outage, 12 June 2025: region-by-region code rollout defeated by globally replicated state (Google Cloud incident report). https://status.cloud.google.com/incidents/ow5i3PPK96RduMcb1SsW *[R; full]*
- **Gopinath et al. 2014.** Code coverage for suite evaluation by developers (Gopinath, Jensen & Groce, 2014). https://agroce.github.io/icse14.pdf (ICSE 2014, pp. 72–82) *[M; partial]*
- **Goregaokar 2017.** Firefox's style system replaced by Servo's Rust engine (Stylo) after two failed C++ parallelisation attempts (Manish Goregaokar, Rust blog, 14 Nov 2017; events ~2016–2017). https://blog.rust-lang.org/2017/11/14/Fearless-Concurrency-In-Firefox-Quantum/ *[R; full]*
- **Gunawi et al. 2016.** Why does the cloud stop computing? 597 outages; upgrade is the top known root cause (Gunawi, Hao, Suminto, Laksono, Satria, Adityatama & Eliazar, SoCC 2016). https://ucare.cs.uchicago.edu/pdf/socc16-cos.pdf *[M; full]*
- **Guo & Ding 2017.** Instagram moves a live Django monolith to Python 3 (Lisa Guo & Hui Ding, PyCon 2017 keynote slides; events Sep 2015–Feb 2017). https://speakerdeck.com/pycon2017/keynote-lisa-guo-and-hui-ding-python-at-instagram (slide text as exposed by Speaker Deck) *[R; partial]*
- **Hackett et al. 2026.** Trace validation of unmodified concurrent systems with OmniLink (Hackett, Wrench, Macko, Davis, Wei & Beschastnikh, 2026). https://arxiv.org/pdf/2601.11836 (arXiv, Jan 2026) *[M; partial]*
- **Hacktron 2026.** vinext: Vibe-Hacking Cloudflare's Vibe-Coded Next.js Replacement (Hacktron, 2026). https://www.hacktron.ai/blog/hacking-cloudflare-vinext (27 Feb 2026) *[R; full]*
- **Hammant 2007.** "Introducing Branch By Abstraction" (Paul Hammant, blog, 26 April 2007). http://paulhammant.com/blog/branch_by_abstraction.html *[A; full]*
- **Hammant 2013.** "Legacy Application Strangulation: Case Studies" (Paul Hammant, blog, 14 July 2013, updated 2020). https://paulhammant.com/2013/07/14/legacy-application-strangulation-case-studies/ *[R; full]*
- **Harshanu 2026.** "CCC vs GCC" (Harshanu, 8 Feb 2026). https://harshanu.space/en/tech/ccc-vs-gcc/ *[M; full]*
- **Heinemeier Hansson 2015.** Basecamp rewritten twice, legacy versions kept (David Heinemeier Hansson, Jason Fried; written 2015; events 2011–2015). https://businessofsoftware.org/2015/10/david-heinemeier-hansson-rewrite-basecamp-business-of-software-conference-video-dhh-bos2015/ (talk transcript); https://signalvnoise.com/posts/3856-the-big-rewrite-revisited (11 Feb 2015, incl. author comments); https://signalvnoise.com/posts/3968-launch-basecamp-3 (3 Nov 2015) *[R; full]*
- **Herzig & Zeller 2013.** The impact of tangled code changes (Herzig & Zeller, 2013). https://www.st.cs.uni-saarland.de/publications/files/herzig-msr-2013.pdf (MSR 2013) *[M; partial]*
- **Hodgson 2017.** "Feature Toggles (aka Feature Flags)" (Pete Hodgson, martinfowler.com, 9 Oct 2017). https://martinfowler.com/articles/feature-toggles.html *[A; full]*
- **Howard et al. 2025.** Smart casual verification of the Confidential Consortium Framework (Howard, Kuppe, Ashton, Chamayou & Crooks, 2025). https://www.usenix.org/system/files/nsdi25-howard.pdf (NSDI 2025) *[R; partial]*
- **Howarth 2020.** Discord's Read States service ported from Go to Rust (Jesse Howarth, 4 Feb 2020; events 2019). https://discord.com/blog/why-discord-is-switching-from-go-to-rust *[R; full]*
- **Humble 2011.** "Make Large Scale Changes Incrementally with Branch By Abstraction" (Jez Humble, continuousdelivery.com, 5 May 2011). http://continuousdelivery.com/2011/05/make-large-scale-changes-incrementally-with-branch-by-abstraction/ *[R; full]*
- **Huye et al. 2023.** Lifting the veil on Meta's microservice architecture: analyses of topology and request workflows (Huye, Shkuro & Sambasivan, 2023). https://www.usenix.org/system/files/atc23-huye.pdf (USENIX ATC 2023) *[M; partial]*
- **Ingram 2023.** Discord: Cassandra to ScyllaDB, dual write plus bulk copy, then one switch (Ingram, 2023). https://discord.com/blog/how-discord-stores-trillions-of-messages (6 Mar 2023) *[R; full]*
- **Inozemtseva & Holmes 2014.** Coverage is not strongly correlated with test suite effectiveness (Inozemtseva & Holmes, 2014). https://www.cs.ubc.ca/~rtholmes/papers/icse_2014_inozemtseva.pdf (ICSE 2014, pp. 435–445) *[M; full]*
- **Ivers et al. 2022.** Large-scale refactoring in industry: over 1,500 staff-days on average; deciding what to change, not implementing it, is the bottleneck (Ivers, Nord, Ozkaya, Seifried, Timperley & Kessentini, 2022). https://arxiv.org/abs/2202.00173 (ESEC/FSE 2022 industry track) *[M; partial]*
- **Izrailevsky et al. 2016.** "Completing the Netflix Cloud Migration" (Yury Izrailevsky, Stevan Vlaovic & Ruslan Meshenberg, Netflix, 11 Feb 2016). https://about.netflix.com/en/news/completing-the-netflix-cloud-migration *[R; full]*
- **Jayakar 2020.** "Rewriting the heart of our sync engine" (Sujay Jayakar, Dropbox Tech, 9 Mar 2020). https://dropbox.tech/infrastructure/rewriting-the-heart-of-our-sync-engine *[R; full]*
- **Just et al. 2014.** Are mutants a valid substitute for real faults in software testing? (Just, Jalali, Inozemtseva, Ernst, Holmes & Fraser, 2014), with the Papadakis et al. (2019) survey as context. https://homes.cs.washington.edu/~rjust/publ/mutants_real_faults_fse_2014.pdf (FSE 2014); https://mutationtesting.uni.lu/survey.pdf (Papadakis, Kintis, Zhang, Jia, Le Traon & Harman, "Mutation testing advances: an analysis and survey", Advances in Computers 112, 2019) *[M; partial]*
- **Kalia et al. 2021.** Mono2Micro: a practical and effective tool for decomposing monolithic Java applications to microservices (Kalia, Xiao, Krishna, Sinha, Vukovic & Banerjee, 2021). https://arxiv.org/pdf/2107.09698v2 (ESEC/FSE 2021 industry track) *[X; partial]*
- **Kawrykow & Robillard 2011.** Non-essential changes in version histories (Kawrykow & Robillard, 2011). https://www.cs.mcgill.ca/~martin/papers/icse2011.pdf (ICSE 2011) *[M; partial]*
- **Kazman et al. 1998.** The "horseshoe": recovering the architecture, transforming it, then developing from it (Kazman, Woods & Carrière, 1998). https://doi.org/10.1109/WCRE.1998.723185 ; SEI copy read: https://www.sei.cmu.edu/documents/200/1998_019_001_29754.pdf *[A; partial]*
- **Kelley 2026.** "My Thoughts on the Bun Rust Rewrite" (Andrew Kelley, 9 Jul 2026). https://andrewkelley.me/post/my-thoughts-bun-rust-rewrite.html *[A; full]*
- **Khadka et al. 2014.** How practitioners see legacy modernization: time overruns, data migration, lost knowledge, hard-to-test equivalence (Khadka, Batlajery, Saeidi, Jansen & Hage, 2014). https://doi.org/10.1145/2568225.2568318 (ICSE 2014); authors' version read as chapter 6 of Khadka's PhD thesis, https://dspace.library.uu.nl/handle/1874/330662 *[M; full]*
- **Khadka et al. 2015.** Five modernizations revisited years later: were the business goals met? (Khadka, Shrestha, Klein, Saeidi, Hage, Jansen, van Dis & Bruntink, 2015). https://doi.org/10.1109/ICSM.2015.7332499 (ICSME 2015, pp. 477–486); open copy https://dspace.library.uu.nl/handle/1874/322074 *[M; full]*
- **Khanduri 2015; Twitter Diffy README.** "Diffy: Testing services without writing tests" (Puneet Khanduri, Twitter engineering blog, 2015), read through the Wayback Machine because the live copy returned HTTP 403; and the Diffy README. https://blog.twitter.com/engineering/en_us/a/2015/diffy-testing-services-without-writing-tests ; https://raw.githubusercontent.com/twitter-archive/diffy/master/README.md *[R for the post, A for the README; full]*
- **Kim et al. 2014.** Refactoring at Microsoft and the Windows 7 modularisation (Miryung Kim, Thomas Zimmermann & Nachiappan Nagappan, IEEE TSE 40(7) 2014; extends FSE 2012 "A field study of refactoring challenges and benefits"). https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/kim-tse-2014.pdf (DOI 10.1109/TSE.2014.2318734) *[M; full]*
- **Knight & Leveson 1986.** Independence assumption in multiversion programming (Knight & Leveson, 1986; reply to critics, 1990). 1986 paper: IEEE TSE SE-12(1):96–109, DOI 10.1109/TSE.1986.6312924 (original PDF not retrieved). Abstract read via the KTH course summary at https://www.csc.kth.se/utbildning/kth/kurser/DA2210/vettig13/Seminarier/KnightLeveson.pdf. Reply: "A reply to the criticisms of the Knight & Leveson experiment" (ACM SIGSOFT SEN 15(1), 1990), https://web.archive.org/web/2020/http://sunnyday.mit.edu/critics.pdf *[X; abstract]*
- **Ko et al. 2007.** "Information Needs in Collocated Software Development Teams" (Andrew Ko, Robert DeLine & Gina Venolia, ICSE 2007). https://faculty.washington.edu/ajko/papers/Ko2007InformationNeeds.pdf (DOI 10.1109/ICSE.2007.45) *[M; partial]*
- **Kolny 2023.** Prime Video's stream-monitoring service moved from serverless components to one process (Marcin Kolny, 22 Mar 2023; Werner Vogels, 5 May 2023; events ~2022–2023). original https://www.primevideotech.com/video-streaming/scaling-up-the-prime-video-audio-video-monitoring-service-and-reducing-costs-by-90 (read via Wayback snapshot 2023-12-30); Vogels https://www.allthingsdistributed.com/2023/05/monoliths-are-not-dinosaurs.html *[R; full]*
- **Konstantinou et al. 2024.** "Do LLMs generate test oracles that capture the actual or the expected program behaviour?" (Michael Konstantinou, Renzo Degiovanni & Mike Papadakis, arXiv 2024). https://arxiv.org/pdf/2410.21136 *[X; partial]*
- **Kosarchyn 2021.** "Beating the odds: Khan Academy's successful monolith→services rewrite" (Marta Kosarchyn, Khan Academy blog, 9 Dec 2021). https://blog.khanacademy.org/beating-the-odds-khan-academys-successful-monolith%e2%86%92services-rewrite/ *[R; full]*
- **Krall 2016.** FogBugz: Thistle → Wasabi → mechanical translation to C# (Jacob Krall, 2015–2016; events 2000–2015). https://jacob.jkrall.net/killing-off-wasabi-part-1 (first-hand; blog index lists it with the Wasabi book https://jacob.jkrall.net/wasabi-the-parts) *[R; full]*
- **Krikorian 2013.** Twitter decomposes its Ruby on Rails monolith into JVM services (Raffi Krikorian, 16 Aug 2013; events 2010–2013). https://blog.twitter.com/2013/new-tweets-per-second-record-and-how (read via Wayback snapshot 2014-12-16; current blog.x.com URL returned 403) *[R; full]*
- **Kubernetes project documentation (cited as Kubernetes deprecation policy, project policy, or policy).** "Version Skew Policy" and "Kubernetes Deprecation Policy" (kubernetes.io, current as read in September 2026). https://kubernetes.io/releases/version-skew-policy/ ; https://kubernetes.io/docs/reference/using-api/deprecation-policy/ *[A; full]*
- **Kula et al. 2018.** Do developers update library dependencies? (Kula, German, Ouni, Ishio & Inoue, EMSE 2018). https://arxiv.org/pdf/1709.04621 (author version of the Empirical Software Engineering article) *[M; partial]*
- **Laigner et al. 2021.** Data management in microservices: state of the practice, challenges, and research directions (Laigner, Zhou, Salles, Liu & Kalinowski, 2021). https://arxiv.org/pdf/2103.00170v2 (PVLDB 14(13), 2021) *[M; partial]*
- **Larson 2018a.** "Migrations: the sole scalable fix to tech debt" (Will Larson, lethain.com, 15 Apr 2018). https://lethain.com/migrations/ *[R/A; full]*
- **Larson 2018b.** Digg v4: a two-year rewrite cut over in one day with no rollback (Will Larson, 2 Jul 2018; events 2008–2010). https://lethain.com/digg-v4/ *[R; full]*
- **LaToza et al. 2006.** "Maintaining Mental Models: A Study of Developer Work Habits" (Thomas LaToza, Gina Venolia & Robert DeLine, ICSE 2006). https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/p492-latoza.pdf (DOI 10.1145/1134285.1134355) *[M; partial]*
- **Lattner 2026.** "The Claude C Compiler: What It Reveals About the Future of Software" (Chris Lattner, Modular blog, Feb 2026). https://www.modular.com/blog/the-claude-c-compiler-what-it-reveals-about-the-future-of-software *[A; full]*
- **Launchpad #2127970.** Ubuntu bug 2127970: rust-coreutils `date -r` returns the current date (reported 16 Oct 2025; Importance: Critical; Fix Released). https://bugs.launchpad.net/ubuntu/+source/rust-coreutils/+bug/2127970 *[R; full]*
- **Leach 2017.** Stripe: date-pinned API versions with compatibility isolated in version-change modules (Leach, 2017). https://stripe.com/blog/api-versioning (5 Aug 2017) *[R; full]*
- **Legunsen et al. 2016.** "How Good Are the Specs? A Study of the Bug-Finding Effectiveness of Existing Java API Specifications" (Legunsen, Ul Hassan, Xu, Roşu & Marinov, ASE 2016). https://www.cs.cornell.edu/~legunsen/pubs/LegunsenETAL16SpecEval.pdf (DOI 10.1145/2970276.2970356) *[M; partial]*
- **Lehtosalo 2019.** "Our journey to type checking 4 million lines of Python" (Jukka Lehtosalo, Dropbox Tech Blog, 5 Sep 2019). https://dropbox.tech/application/our-journey-to-type-checking-4-million-lines-of-python *[R; full]*
- **Levcovitz et al. 2016.** Towards a technique for extracting microservices from monolithic enterprise systems (Levcovitz, Terra & Valente, 2015/2016). https://arxiv.org/pdf/1605.03175v1 *[R; full]*
- **Liang 2023.** Figma: vertical partitioning by logical replication with a reverse stream (Liang, 2023). https://www.figma.com/blog/how-figma-scaled-to-multiple-databases/ (4 Apr 2023; title "The growing pains of database architecture") *[R; full]*
- **Linux kernel documentation; Torvalds 2012, 2020, 2024, 2026.** The kernel's regression documentation, "Handling regressions" and "Reporting regressions", which quotes Linus Torvalds's mailing-list posts with their dates, read as current in September 2026; the 23 Dec 2012 post itself, read at a mirror because lkml.org is behind a bot wall; and the kernel's ABI and stable-API documents. https://docs.kernel.org/process/handling-regressions.html ; https://docs.kernel.org/admin-guide/reporting-regressions.html ; https://marc.info/?l=linux-kernel&m=135628421403144&w=2 ; https://docs.kernel.org/admin-guide/abi.html ; https://docs.kernel.org/process/stable-api-nonsense.html *[A for the policy statements, R where they report practice; full, except reporting-regressions, partial]*
- **Liu et al. 2019.** Production cloud incidents at Azure: 21% from inconsistent data-format assumptions (Liu, Lu, Musuvathi & Nath, HotOS 2019). https://people.cs.uchicago.edu/~shanlu/paper/hotos19_azure.pdf *[M; full]*
- **Liu et al. 2024.** An empirical study on the potential of LLMs in automated software refactoring; RefactoringMirror (Liu, Jiang, Zhang, Niu, Li, Liu, 2024; a search-engine summary says it appeared in Automated Software Engineering in 2025 — venue not verified). https://arxiv.org/abs/2411.04444 (v1, 7 Nov 2024); replication https://github.com/bitselab/LLM4Refactoring *[M; full]*
- **Liu et al. 2025 (MigrationBench).** MigrationBench: Repository-Level Code Migration Benchmark from Java 8 (Liu, Liu, Zhou, … Deoras / AWS AI, 2025; KDD 2026). https://arxiv.org/abs/2505.09569 (v3, 28 May 2026) *[X; full]*
- **Liu, Rogart & Wu 2023.** GitHub: MySQL 5.7 to 8.0 across 1,200+ hosts, over a year of mixed versions, rollback via backward replication (Liu, Rogart, Wu, 2023). https://github.blog/engineering/infrastructure/upgrading-github-com-to-mysql-8-0/ (7 Dec 2023) *[R; full]*
- **Livshits et al. 2015.** In defense of soundiness: a manifesto (Livshits, Sridharan, Smaragdakis, Lhoták, Amaral, Chang, Guyer, Khedker, Møller & Vardoulakis, 2015). https://yanniss.github.io/Soundiness-CACM.pdf (CACM 58(2), doi:10.1145/2644805) *[A; full]*
- **Lu et al. 2008.** "Learning from Mistakes — A Comprehensive Study on Real World Concurrency Bug Characteristics" (Shan Lu, Soyeon Park, Eunsoo Seo & Yuanyuan Zhou, ASPLOS 2008). https://people.cs.uchicago.edu/~shanlu/paper/asplos122-lu.pdf *[M; partial]*
- **Ludwig et al. 2026.** Kaizen: metamorphic fuzzing and differential testing for LLM-translated HPC applications (Ludwig et al., 2026). https://arxiv.org/pdf/2607.04058 (arXiv, July 2026) *[M; partial]*
- **Luizzi et al. 2024.** Translating Java to Kotlin at Scale: the Kotlinator (Luizzi, Yang, Matthaey / Meta, 2024). https://engineering.fb.com/2024/12/18/android/translating-java-to-kotlin-at-scale/ *[R; full]*
- **Lunny 2022.** "Migrating millions of lines of code to TypeScript" (Andrew Lunny, Stripe, 20 May 2022). https://stripe.com/blog/migrating-to-typescript (body extracted from JSON embedded in the page) *[R; full]*
- **Luo et al. 2021.** Characterizing microservice dependency and performance: Alibaba trace analysis (Luo, Xu, Lu, Ye, Xu, Zhang, Ding, He & Xu, 2021). http://www1.ece.neu.edu/~ningfang/SimPaper/SOCC21-Alibaba.pdf (SoCC 2021, doi:10.1145/3472883.3487003) *[M; partial]*
- **Lutellier et al. 2018.** Measuring the impact of code dependencies on software architecture recovery techniques (Lutellier, Chollak, Garcia, Tan, Rayside, Medvidović & Kroeger, 2018; conference version ICSE 2015 SEIP). https://jgarcia.ics.uci.edu//wp-content/uploads/lutellier_tse_2017.pdf (TSE 44(2), accepted manuscript); ICSE 2015 version https://jgarcia.ics.uci.edu//wp-content/uploads/archdeps_icse_seip_2015.pdf *[X; full]*
- **Lwin & Kumar 2026.** Deterministic vs. LLM-controlled orchestration for COBOL-to-Python modernization (Lwin, Kumar, 2026). https://arxiv.org/abs/2605.09894 (11 May 2026) *[X; abstract]*
- **MacCormack et al. 2006.** "Exploring the Structure of Complex Software Designs: An Empirical Study of Open Source and Proprietary Code" (Alan MacCormack, John Rusnak & Carliss Baldwin, *Management Science* 52(7) 2006; HBS WP 05-016). https://www.hbs.edu/ris/Publication%20Files/05-016.pdf (DOI 10.1287/mnsc.1060.0552) *[M; full]*
- **Madhavapeddy 2025.** AoAH Day 15: "vibespiling" JustHTML into OCaml (Anil Madhavapeddy, 2025). https://anil.recoil.org/notes/aoah-2025-15 (15 Dec 2025) *[R; full]*
- **Martí 2015.** "Move Fast and Fix Things" (Vicent Martí, GitHub, 2015). https://github.blog/2015-12-15-move-fast/ *[R; full]*
- **Mathews & Nagappan 2024.** "Design choices made by LLM-based test generators prevent them from finding bugs" (Noble Saji Mathews & Meiyappan Nagappan, arXiv 2024). https://arxiv.org/pdf/2412.14137 *[X; partial]*
- **Matsunobu 2017.** Facebook: InnoDB to MyRocks with bidirectional replication and continuous verification (Matsunobu, 2017). https://engineering.fb.com/2017/09/25/core-infra/migrating-a-database-from-innodb-to-myrocks/ (25 Sep 2017) *[R; full]*
- **Mattijsen 2019.** Raku problem-solving issue #81, ""Perl" in the name "Perl 6" is confusing and irritating" (Elizabeth Mattijsen, GitHub, 8 Aug 2019). https://github.com/Raku/problem-solving/issues/81 *[R; full]*
- **May et al. 2025 (FreshBrew).** FreshBrew: A Benchmark for Evaluating AI Agents on Java Code Migration (May, Misra, Luo, Sridhar, Gehring, Ribeiro Junior, 2025). https://arxiv.org/abs/2510.04852 (v2, 13 Oct 2025) *[X; full]*
- **McGibbon & Salzberg 2024.** "A Packwerk Retrospective" (Gannon McGibbon & Chris Salzberg, Rails at Scale / Shopify Engineering, Jan–Feb 2024). https://railsatscale.com/2024-01-26-a-packwerk-retrospective/ (original, 2024-01-26); https://shopify.engineering/a-packwerk-retrospective (repost, 7 Feb 2024) *[R; full]*
- **McKeeman 1998.** Differential testing for software (McKeeman, 1998). https://www.cs.tufts.edu/~nr/cs257/archive/bill-mckeeman/DifferentailTesting.pdf (Digital Technical Journal 10(1):100–107, 1998; the original HP-hosted URL is dead) *[R; full]*
- **Meinicke et al. 2020.** "Exploring Differences and Commonalities between Feature Flags and Configuration Options" (Meinicke, Wong, Vasilescu & Kästner, ICSE-SEIP 2020). https://www.cs.cmu.edu/~ckaestne/pdf/icseseip20.pdf (DOI 10.1145/3377813.3381366) *[M; full]*
- **Mena Quintero 2018.** librsvg's incremental C→Rust port (Federico Mena Quintero, GUADEC 2018 talk text; blog posts 2019, 2021). https://viruta.org/docs/fmq-refactoring-c-to-rust.pdf ; https://viruta.org/librsvg-is-almost-rustified-now.html ; https://viruta.org/librsvg-rust-and-non-mainstream-architectures.html *[R; full]*
- **Micco 2016.** "Flaky Tests at Google and How We Mitigate Them" (John Micco, Google Testing Blog, 27 May 2016). https://testing.googleblog.com/2016/05/flaky-tests-at-google-and-how-we.html *[R; full]*
- **Microsoft TypeScript team 2025–2026 (also cited as 2025–26).** "A 10x Faster TypeScript" (Anders Hejlsberg, 11 Mar 2025); the "Why Go?" discussion (microsoft/typescript-go #411, Mar 2025); "Progress on TypeScript 7 – December 2025" (Daniel Rosenwasser, 2 Dec 2025); "Announcing TypeScript 7.0" (Daniel Rosenwasser, 8 Jul 2026). https://devblogs.microsoft.com/typescript/typescript-native-port/ ; https://github.com/microsoft/typescript-go/discussions/411 ; https://devblogs.microsoft.com/typescript/progress-on-typescript-7-december-2025/ ; https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/ *[R; full]*
- **MIT Lincoln Laboratory 2026 (TRACTOR evaluation).** DARPA TRACTOR and MIT Lincoln Laboratory's first test & evaluation report (Okhravi, Luther, McQuoid, Ogden, Mak, Strega, Burow / MIT LL, 2026). https://www.darpa.mil/research/programs/translating-all-c-to-rust ; https://www.ll.mit.edu/tractor ; report https://github.com/DARPA-TRACTOR-Program/Reports/blob/main/First_TRACTOR_Evaluation_Report.pdf (20 Feb 2026) *[M; partial]*
- **Mostafa et al. 2017.** "Experience paper: a study on behavioral backward incompatibilities of Java software libraries" (Shaikh Mostafa, Rodney Rodriguez & Xiaoyin Wang, ISSTA 2017). https://doi.org/10.1145/3092703.3092721 *[M; secondary]*
- **Mozilla wiki *Quantum/Stylo* (also cited as Mozilla).** MozillaWiki pages "Quantum/Stylo" and "Oxidation" (current revisions, not 2017 snapshots), read with Lin Clark's "Inside a super fast CSS engine: Quantum CSS (aka Stylo)" (Mozilla Hacks, Aug 2017). https://wiki.mozilla.org/Quantum/Stylo ; https://wiki.mozilla.org/Oxidation ; https://hacks.mozilla.org/2017/08/inside-a-super-fast-css-engine-quantum-css-aka-stylo/ *[R; full]*
- **Müller 2020.** "Under Deconstruction: The State of Shopify's Monolith" (Philip Müller, Shopify Engineering, 16 Sep 2020). https://shopify.engineering/shopify-monolith *[R; full]*
- **Murphy & Notkin 1997.** Reengineering with reflexion models: a case study [Microsoft Excel] (Murphy & Notkin, 1997). https://www.cs.ubc.ca/~murphy/papers/rm/rm-case-study.pdf *[R; full]*
- **Murphy et al. 1995.** Software reflexion models: bridging the gap between source and high-level models (Murphy, Notkin & Sullivan, 1995). https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf (abstract page https://www.cs.ubc.ca/~murphy/papers/rm/fse95.html). Extended version: TSE 27(4), 2001 (not read) *[R; full]*
- **NAO 2011.** *The National Programme for IT in the NHS: an update on the delivery of detailed care records systems* (National Audit Office, HC 888, 18 May 2011). https://www.nao.org.uk/wp-content/uploads/2011/05/1012888.pdf *[R; partial]*
- **NAO 2018.** *Rolling out Universal Credit* (National Audit Office, HC 1123, 15 June 2018). https://www.nao.org.uk/wp-content/uploads/2018/06/Rolling-out-Universal-Credit.pdf *[R; partial]*
- **National Research Council 2004 (also cited as NRC 2004).** FBI Virtual Case File: planned "flash cutover" from ACS (National Research Council, 2004). https://nap.nationalacademies.org/read/10991/chapter/2 (Executive Summary of *A Review of the FBI's Trilogy Information Technology Modernization Program*, NRC 2004; doi 10.17226/10991) *[R; partial]*
- **Naur 1985.** "Programming as Theory Building" (Peter Naur, 1985; reprint pp. 227–235). https://pages.cs.wisc.edu/~remzi/Naur.pdf (scan of the reprint in A. Cockburn, *Agile Software Development*, 2002, App. B; original: Microprocessing and Microprogramming 15(5), 1985, 253–261) *[A; partial]*
- **Newman 2019.** Sam Newman: pattern excerpts for *Monolith to Microservices* (O'Reilly 2019) and "Microservices For Greenfield?" (blog, 7 Apr 2015). https://samnewman.io/patterns/refactoring/strangler-fig-application/ ; https://samnewman.io/patterns/architectural/branch-by-abstraction/ ; https://samnewman.io/patterns/architectural/ui-composition/ ; https://samnewman.io/talks/monolith-decomposition-patterns/ ; https://samnewman.io/blog/2015/04/07/microservices-for-greenfield/ *[A; partial]*
- **Nielsen & Johnsen 2018.** Code migration in production: rewriting Uber's Schemaless sharding layer (Nielsen & Johnsen / Uber, 2018). https://www.uber.com/us/en/blog/schemaless-rewrite/ (22 Feb 2018; read via Wayback because the live site returned 406) *[R; full]*
- **Nikolov et al. 2025.** How is Google using AI for internal code migrations? (Nikolov, Codecasa, Sjövall, Tabachnyk, Chandra, Taneja, Ziftci / Google, 2025). https://arxiv.org/abs/2501.06972 (v1, 12 Jan 2025) *[R; full]*
- **Nimmer & Ernst 2002.** "Automatic Generation of Program Specifications" (Jeremy Nimmer & Michael Ernst, ISSTA 2002). https://homes.cs.washington.edu/~mernst/pubs/generate-specs-issta2002.pdf *[X; partial]*
- **Nitin et al. 2025.** C2SaferRust: transforming C projects into safer Rust with neurosymbolic techniques (Nitin, Krishna, Lemos do Valle, Ray, 2025). https://arxiv.org/abs/2501.14257 (v2, 4 Dec 2025) *[X; abstract]*
- **Noach 2016.** gh-ost: triggerless online schema migration, tested continuously on production replicas (Noach / GitHub, 2016). https://github.blog/news-insights/company-news/gh-ost-github-s-online-migration-tool-for-mysql/ (1 Aug 2016) *[R; full]*
- **Nogueira et al. 2026.** Failure independence of LLM-generated implementations (Nogueira, Pattabiraman, Vieira & Campos, 2026; Ron, Gaspar, Cabrera-Arteaga, Baudry & Monperrus, Galápagos, 2024/2025). https://arxiv.org/pdf/2607.02808 (arXiv, July 2026); https://arxiv.org/pdf/2408.09536 (arXiv v3, Oct 2025) *[X; partial]*
- **Noonan 2018.** "Goodbye Microservices: From 100s of problem children to 1 superstar" (Alexandra Noonan, Segment, 10 July 2018). https://segment.com/blog/goodbye-microservices/ *[R; full]*
- **Ochoa et al. 2022.** "Breaking Bad? Semantic Versioning and Impact of Breaking Changes in Maven Central" (Lina Ochoa, Thomas Degueule, Jean-Rémy Falleri & Jurgen Vinju, EMSE 2022). https://arxiv.org/pdf/2110.07889 (DOI 10.1007/s10664-021-10052-y) *[M; partial]*
- **Oliva & Gerosa 2015.** Experience report: how do structural dependencies influence change propagation? (Oliva & Gerosa, 2015). https://www.ime.usp.br/~gerosa/papers/Experience_report_How_do_structural_dependencies_influence_change_propagation_An_empirical_study.pdf (ISSRE 2015) *[M; partial]*
- **Opdyke 1992.** Refactoring object-oriented frameworks (Opdyke, 1992). https://www.laputan.org/pub/papers/opdyke-thesis.pdf (PhD thesis, University of Illinois at Urbana-Champaign; advisor R. E. Johnson) *[A; partial]*
- **Orlanski et al. 2026.** SlopCodeBench: how coding agents degrade over long-horizon iterative tasks (Orlanski, Roy, Yun, Shin, Gu, Ge, Adila, Roberts, Sala, Albarghouthi, 2026). https://arxiv.org/abs/2603.24755 (v2, 7 May 2026) *[X; abstract]*
- **oven-sh/bun #30719.** Bun issue #30719, "PathString::slice dangling reference UB - add Miri to CI" (GitHub, opened 14 May 2026, closed 17 May 2026), read through the GitHub REST API; its comments were not fetched. https://github.com/oven-sh/bun/issues/30719 *[R; full for the issue body]*
- **Pan et al. 2024.** Lost in Translation: bugs introduced by LLMs while translating code (Pan, Ibrahimzada, Krishna, … Sinha, Jabbarvand, ICSE 2024). https://arxiv.org/abs/2308.03109 (v3; ICSE 2024, doi 10.1145/3597503.3639226) *[M; full]*
- **Pan et al. 2026 (ArchAgent).** ArchAgent: scalable legacy software architecture recovery with LLMs (Pan, Mao, Ma & Ling, 2026). https://arxiv.org/pdf/2601.13007v1 *[X; full]*
- **Pavuluri et al. 2026.** ScarfBench: behaviour-preserving cross-framework migration of enterprise Java (Pavuluri, McGinn, Saxena, … Ray, Krishna, 2026). https://arxiv.org/abs/2605.06754 (v2, 18 May 2026) *[X; partial]*
- **Peal 2018.** Airbnb sunsets React Native after a hybrid, incremental adoption (Gabriel Peal, 19 Jun 2018; events 2016–2018). https://medium.com/airbnb-engineering/sunsetting-react-native-1868ba28e30a (read via Wayback snapshot 2020-01-08) *[R; full]*
- **Petrović et al. 2021a.** "Practical Mutation Testing at Scale: A view from Google" (Goran Petrović, Marko Ivanković, Gordon Fraser & René Just, IEEE TSE 2021). arXiv:2102.11378 *[R; partial]*
- **Petrović et al. 2021b.** Does mutation testing improve testing practices? (Petrović, Ivanković, Fraser & Just, 2021). https://arxiv.org/pdf/2103.07189 (ICSE 2021) *[M; partial]*
- **Pnueli et al. 1998.** "Translation Validation" (Amir Pnueli, Michael Siegel & Eli Singerman, TACAS 1998, LNCS 1384), abstract read through an archived copy of the publisher page. https://link.springer.com/chapter/10.1007/BFb0054170 *[T; abstract]*
- **Polikarpova et al. 2009.** "A Comparative Study of Programmer-Written and Automatically Inferred Contracts" (Nadia Polikarpova, Ilinca Ciupa & Bertrand Meyer, ISSTA 2009). https://cseweb.ucsd.edu/~npolikarpova/publications/issta09.pdf *[M; partial]*
- **Prince 2025.** "Cloudflare outage on November 18, 2025" (Matthew Prince, Cloudflare blog, 18 Nov 2025). https://blog.cloudflare.com/18-november-2025-outage/ *[R; full]*
- **PSF, *Sunsetting Python 2*.** "Sunsetting Python 2" (Python Software Foundation), with PEP 373, the Python 2.7 release schedule. https://www.python.org/doc/sunset-python-2/ ; https://peps.python.org/pep-0373/ *[R; full]*
- **Queensland Health Payroll System Commission of Inquiry 2013 (also cited as Queensland Health inquiry 2013).** Queensland Health payroll 2010: go-live without a full parallel payroll test (Commission of Inquiry, Chesterman, 2013). https://cabinet.qld.gov.au/documents/2013/aug/health%20payroll%20response/Attachments/Report.pdf (report of 31 July 2013) *[R; partial]*
- **Rachatasumrit & Kim 2012.** An empirical investigation into the impact of refactoring on regression testing (Rachatasumrit & Kim, 2012). http://web.cs.ucla.edu/~miryung/Publications/icsm2012-RefRT.pdf (ICSM 2012, pp. 357–366) *[M; full]*
- **Rahman et al. 2016.** "Feature Toggles: Practitioner Practices and a Case Study" (Rahman, Querel, Rigby & Adams, MSR 2016). https://users.encs.concordia.ca/~pcr/paper/Rahman2016MSR.pdf (DOI 10.1145/2901739.2901745) *[M; full]*
- **Ramanathan et al. 2020 (Piranha).** "Piranha: Reducing Feature Flag Debt at Uber" (Ramanathan, Clapp, Barik & Sridharan, ICSE-SEIP 2020). https://manu.sridharan.net/files/ICSE20-SEIP-Piranha.pdf (DOI 10.1145/3377813.3381350) *[R; full]*
- **Rigby et al. 2016.** "Quantifying and Mitigating Turnover-Induced Knowledge Loss: Case Studies of Chrome and a project at Avaya" (Peter Rigby, Yue Cai Zhu, Samuel Donadelli & Audris Mockus, ICSE 2016). https://users.encs.concordia.ca/~pcr/paper/Rigby2016ICSE.pdf (DOI 10.1145/2884781.2884851) *[M; partial]*
- **Rosenberg 2007.** Chandler (Scott Rosenberg, *Dreaming in Code*, 2007; events 2002–2006). http://www.dreamingincode.com/ and http://www.dreamingincode.com/book-excerpt/ (author's site; chapter 0/1 excerpt) *[R; partial]*
- **Rosik et al. 2011.** Assessing architectural drift in commercial software development: a case study (Rosik, Le Gear, Buckley, Babar & Connolly, 2011). https://researcher.itu.dk/p/en/research-outputs/assessing-architectural-drift-in-commercial-software-development- (abstract); full text doi:10.1002/spe.999 (Software: Practice and Experience 41:63–86) *[M; abstract]*
- **van Rossum 2025.** "Beyond the AI Hype: Guido van Rossum on Python's Philosophy, Simplicity, and the Future of Programming" (interview by Roberto V. Zicari, ODBMS Industry Watch, 10 Oct 2025). https://www.odbms.org/blog/2025/10/beyond-the-ai-hype-guido-van-rossum-on-pythons-philosophy-simplicity-and-the-future-of-programming/ *[R; full]*
- **Rudenko 2020.** Airbnb ts-migrate: per-project "all-in" conversion by codemod pipeline (Rudenko / Airbnb, 2020). https://medium.com/airbnb-engineering/ts-migrate-a-tool-for-migrating-to-typescript-at-scale-cd23bfeb5cc ; tool https://github.com/airbnb/ts-migrate *[R; full]*
- **Sangal et al. 2005.** Using dependency models to manage complex software architecture (Sangal, Jordan, Sinha & Jackson, 2005). https://groups.csail.mit.edu/sdg/pubs/2005/oopsla05-dsm.pdf (OOPSLA 2005, pp. 167–176) *[R; full]*
- **Sato 2014.** Parallel Change / expand–migrate–contract (Danilo Sato, martinfowler.com bliki, 2014). https://martinfowler.com/bliki/ParallelChange.html *[A; full]*
- **Schmidt 2015.** Uber Mezzanine: PostgreSQL trips table to Schemaless under a compatibility library (Schmidt, 2015). https://www.uber.com/en-US/blog/mezzanine-codebase-data-migration/ (28 Jul 2015; migration completed 2014) *[R; full]*
- **Schröder et al. 2021.** Search-based software re-modularization: a case study at Adyen (Schröder, van der Feltz, Panichella & Aniche, 2021). https://arxiv.org/pdf/2102.00701 (ICSE-SEIP 2021) *[R; full]*
- **Sculley et al. 2015.** Hidden technical debt in machine learning systems (Sculley et al., 2015). https://papers.nips.cc/paper_files/paper/2015/file/86df7dcfd896fcaf2674f757a2463eba-Paper.pdf (NeurIPS 2015) *[R; full]*
- **Seacord et al. 2001.** "Legacy System Modernization Strategies" (Robert C. Seacord, Santiago Comella-Dorda, Grace Lewis, Pat Place & Dan Plakosh, CMU/SEI-2001-TR-025, July 2001). https://www.sei.cmu.edu/documents/663/2001_005_001_13895.pdf *[R; partial]*
- **SEC 2013.** Knight Capital 2012: staged deployment missed one server; a repurposed flag reactivated dead code (SEC Order, 2013). https://www.sec.gov/litigation/admin/2013/34-70694.pdf (Release No. 70694, 16 Oct 2013) *[R; full]*
- **Shamshiri et al. 2015.** "Do Automatically Generated Unit Tests Find Real Faults? An Empirical Study of Effectiveness and Challenges" (Shamshiri, Just, Rojas, Fraser, McMinn & Arcuri, ASE 2015). https://homes.cs.washington.edu/~rjust/publ/unit_test_generation_effectiveness_ase_2015.pdf (DOI 10.1109/ASE.2015.86) *[X; partial]*
- **Shetty et al. 2024.** Syzygy: dual code–test C to safe Rust translation (Shetty, Jain, Godbole, Seshia, Sen, 2024). https://arxiv.org/abs/2412.14234 (v2, 21 Dec 2024; preliminary version LLM4Code 2025) *[X; full]*
- **Shi et al. 2026.** SWE-Bench ProMax: benchmarking agents on large-scale multilingual code refactoring (Shi, Xu, Fu, … Gu, COLM 2026). https://arxiv.org/abs/2608.09802 (10 Aug 2026) *[X; abstract]*
- **Sigelman et al. 2010.** Dapper, a large-scale distributed systems tracing infrastructure (Sigelman et al., 2010). https://static.googleusercontent.com/media/research.google.com/en//archive/papers/dapper-2010-1.pdf (Google Technical Report dapper-2010-1) *[R; partial]*
- **Slaughter and May 2019.** TSB 2018: independent review of the single-event migration to Proteo4UK (Slaughter and May, 2019). https://www.tsb.co.uk/content/dam/tsb-public/documents/media-centre/Slaughter-and-May-final-report.pdf (report dated October 2019, published 19 Nov 2019; 262 pp.) *[R; partial]*
- **Sneed & Erdoes 2013.** COBOL→Java at Vienna airport and AS/400: reengineer, convert, refine (Sneed, 2010; Sneed & Erdoes, 2013). https://doi.org/10.1109/ICSM.2010.5609583 (ICSM 2010, industry report); https://doi.org/10.1109/CSMR.2013.32 (CSMR 2013, pp. 231–240) *[R; abstract]*
- **Sneed 2005.** The CSMR 2005 paper in which Harry M. Sneed proposes "migrating without requirements" (abstract read through OpenAlex; the full text is paywalled). https://doi.org/10.1109/CSMR.2005.9 *[A; abstract]*
- **Soares et al. 2013.** Automated behavioral testing of refactoring engines (Soares, Gheyi & Massoni, 2013). https://www.microsoft.com/en-us/research/wp-content/uploads/2020/08/tse12.pdf (IEEE TSE 39(2):147–162, 2013) *[M; full]*
- **Spolsky 2000.** "Things You Should Never Do, Part I" (Joel Spolsky, Joel on Software, 6 Apr 2000). https://www.joelonsoftware.com/2000/04/06/things-you-should-never-do-part-i/ *[A; full]*
- **Staats et al. 2012.** "Understanding User Understanding: Determining Correctness of Generated Program Invariants" (Matt Staats, Shin Hong, Moonzoo Kim & Gregg Rothermel, ISSTA 2012). https://orbilu.uni.lu/bitstream/10993/10975/1/staats-invariant-understanding-issta-2012.pdf (DOI 10.1145/2338965.2336776) *[X; partial]*
- **Steele 2024.** Figma: horizontal sharding via logical sharding on views before physical split (Steele, 2024). https://www.figma.com/blog/how-figmas-databases-team-lived-to-tell-the-scale/ (14 Mar 2024) *[R; full]*
- **Stenberg 2020.** "rust in curl with hyper" (Daniel Stenberg, 9 Oct 2020). https://daniel.haxx.se/blog/2020/10/09/rust-in-curl-with-hyper/ *[R; full]*
- **Stenberg 2024.** "dropping hyper" (Daniel Stenberg, 21 Dec 2024). https://daniel.haxx.se/blog/2024/12/21/dropping-hyper/ *[R; full]*
- **Stenström 2025.** How I wrote JustHTML using coding agents (Emil Stenström, 2025). https://friendlybit.com/python/writing-justhtml-with-coding-agents/ (3 Dec 2025) *[R; full]*
- **sudo-rs advisories.** sudo-rs README, compliance-test framework and security advisories (Trifecta Tech Foundation, 2023–2026), including GHSA-q428-6v73-fc4q (CVE-2025-64517), GHSA-c978-wq47-pvvw (CVE-2025-64170) and GHSA-f42v-x7gq-phc8. https://github.com/trifectatechfoundation/sudo-rs ; https://github.com/trifectatechfoundation/sudo-rs/security/advisories *[R; full]*
- **Sui et al. 2020.** On the recall of static call graph construction in practice (Sui, Dietrich, Tahir & Fourtounis, 2020). https://ecs.wgtn.ac.nz/foswiki/pub/Main/JensDietrich/recall.pdf (ICSE 2020) *[X; partial]*
- **Sumner 2026.** Rewriting Bun in Rust (Jarred Sumner / Bun, 2026). https://bun.com/blog/bun-in-rust (published 8 July 2026) *[R; full]*
- **Taibi et al. 2020.** Microservices anti-patterns: a taxonomy (Taibi, Lenarduzzi & Pahl, 2019/2020). https://arxiv.org/pdf/1908.04101v3 (author version; chapter in Microservices: Science and Engineering, Springer) *[M; partial]*
- **Tan et al. 2007.** "/* iComment: Bugs or Bad Comments? */" (Lin Tan, Ding Yuan, Gopal Krishna & Yuanyuan Zhou, SOSP 2007). https://www.cs.purdue.edu/homes/lintan/publications/icomment_sosp07.pdf *[M; partial]*
- **Terekhov & Verhoef 2000.** The realities of language conversions (Terekhov & Verhoef, 2000). https://doi.org/10.1109/52.895180 (IEEE Software 17(6):111–124); author-hosted HTML read: https://www.cs.vu.nl/~x/cnv/ *[A; full]*
- **Thillen et al. 2026.** CodeTaste: can LLMs generate human-level code refactorings? (Thillen, Mündler, Raychev, Vechev, 2026). https://arxiv.org/abs/2603.04177 (v2, 8 Jun 2026) *[X; partial]*
- **Tian et al. 2022.** "What Makes a Good Commit Message?" (Yingchen Tian, Yuxia Zhang, Klaas-Jan Stol, Lin Jiang & Hui Liu, ICSE 2022). https://arxiv.org/pdf/2202.02974 *[M; partial]*
- **Toth 2016; Scientist README.** "Scientist: Measure Twice, Cut Once" (Jesse Toth, GitHub blog, 3 Feb 2016), and the Scientist README. https://github.blog/developer-skills/application-development/scientist/ ; https://github.com/github/scientist *[R for the post, A for the README; full]*
- **Toub 2026.** Migrating the GitHub Copilot runtime to Rust, using Copilot (Stephen Toub / GitHub–Microsoft, 2026). https://github.blog/ai-and-ml/generative-ai/migrating-the-github-copilot-runtime-to-rust-using-copilot/ (16 Sep 2026); secondary https://www.theregister.com/devops/2026/09/18/microsoft-agentically-ports-copilot-runtime-to-rust-for-120k/5297549 (headline only) *[R; full]*
- **Vaillancourt 2020.** Shopify's Storefront Renderer rewritten from scratch, routed request-type by request-type on verified parity (Maxime Vaillancourt, 20 Aug 2020; events Jan 2019–2020). https://shopify.engineering/how-shopify-reduced-storefront-response-times-rewrite *[R; full]*
- **Vander Stoep & Rebert 2024.** "Eliminating Memory Safety Vulnerabilities at the Source" (Jeff Vander Stoep & Alex Rebert, Google Security Blog, 25 Sep 2024). https://security.googleblog.com/2024/09/eliminating-memory-safety-vulnerabilities-Android.html *[R; full]*
- **Venkatesh et al. 2025.** An empirical study of large language models for type and call graph analysis in Python and JavaScript (Venkatesh, Sunil, Sabu, Mir, Reis & Bodden, 2024/2025). https://arxiv.org/pdf/2410.00603v2 *[X; partial]*
- **Vishnevskiy 2017.** Discord: MongoDB to Cassandra with double read/write (Vishnevskiy, 2017). https://discord.com/blog/how-discord-stores-billions-of-messages (13 Jan 2017) *[R; full]*
- **Wallace 2018.** Figma's multiplayer server: whole-server rewrite scaled back to a performance-critical child process (Evan Wallace, 2 May 2018; events 2017–2018). https://www.figma.com/blog/rust-in-production-at-figma/ *[R; full]*
- **Wang et al. 2025.** RepoTransBench: repository-level code translation benchmark (Wang, Wang, Wang, Guo, Chen, Grundy, … Zheng, 2024; v2 2025). https://arxiv.org/abs/2412.17744 (v2, 16 Dec 2025) *[X; full]*
- **Westeinde 2019.** "Deconstructing the Monolith: Designing Software that Maximizes Developer Productivity" (Kirsten Westeinde, Shopify Engineering, 21 Feb 2019). https://shopify.engineering/deconstructing-monolith-designing-software-maximizes-developer-productivity *[R; full]*
- **Willison 2025.** Porting JustHTML from Python to JavaScript with Codex CLI (Simon Willison, 2025; follow-up 2026). https://simonwillison.net/2025/Dec/15/porting-justhtml/ ; follow-up https://simonwillison.net/2026/Jan/11/answers/ *[R; full]*
- **Winters 2020.** Software Engineering at Google, ch. 1 "What Is Software Engineering?" (Titus Winters; Winters, Manshreck & Wright eds., 2020). https://abseil.io/resources/swe-book/html/ch01.html (free online edition) *[A; partial]*
- **Woodcock et al. 2026.** "Contract-Aware Rescue of a Drifted Isabelle Development: The Double-Tank Case Study" (Jim Woodcock, G. Leite, A. Sampaio & R. Wei, arXiv:2608.18822, 19 Aug 2026). Named only as a seed that `compositional-reasoning-a` read; not used here. *[R; not read in this survey]*
- **Wright 2020, ch. 15.** "Deprecation" (Hyrum Wright, ch. 15 of *Software Engineering at Google*, Titus Winters, Tom Manshreck & Hyrum Wright eds., O'Reilly 2020; free online edition). https://abseil.io/resources/swe-book/html/ch15.html *[A; full]*
- **Wright 2020, ch. 22.** "Large-Scale Changes" (Hyrum Wright, ch. 22 of *Software Engineering at Google*, 2020). https://abseil.io/resources/swe-book/html/ch22.html *[R; full]*
- **Wright et al. 2013.** ClangMR: AST-based refactoring of 35,000 call sites across 100 MLOC (Wright, Jasper, Klimek, Carruth & Wan, 2013). https://research.google/pubs/pub41342 ; PDF https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/41342.pdf (ICSM 2013, pp. 548–551) *[R; full]*
- **Wright n.d.** Hyrum's Law, "An observation on Software Engineering" (Hyrum Wright, hyrumslaw.com, undated). https://www.hyrumslaw.com/ *[A; full]*
- **Wu et al. 1997.** Butterfly methodology: gateway-free migration via a frozen legacy store and TempStores (Wu, Lawless, Bisbal, Richardson, Grimson, Wade & O'Sullivan, 1997). https://doi.org/10.1109/ICECCS.1997.622311 (Proc. ICECCS '97, pp. 200–205). Co-authors' descriptions: TCD-CS-1999-38 https://publications.scss.tcd.ie/tech-reports/reports.99/TCD-CS-1999-38.pdf and Bisbal et al. 1999 *[A; abstract]*
- **Xavier et al. 2017.** "Historical and impact analysis of API breaking changes: A large-scale study" (Laerte Xavier, Aline Brito, Andre Hora & Marco Tulio Valente, SANER 2017). https://doi.org/10.1109/SANER.2017.7884616 *[M; secondary]*
- **Xu 2017.** "Online migrations at scale" (Jacqueline Xu, Stripe, 2 Feb 2017). https://stripe.com/blog/online-migrations (2 Feb 2017) *[R; full]*
- **Xu et al. 2015.** "Hey, you have given me too many knobs!" (Tianyin Xu et al., ESEC/FSE 2015). The author copy at https://tianyin.github.io/pub/fse15.pdf returned 404, and the paper is closed-access (§15). *[inaccessible]*
- **Xu et al. 2026.** SWE-Refactor: repository-level benchmark for real-world LLM refactoring (Xu, Yang, Chen, 2026). https://arxiv.org/abs/2602.03712 (3 Feb 2026) *[X; abstract]*
- **Yang et al. 2006.** "Perracotta: Mining Temporal API Rules from Imperfect Traces" (Yang, Evans, Bhardwaj, Bhat & Das, ICSE 2006). https://www.cs.virginia.edu/~evans/pubs/perracotta-packaged.pdf (DOI 10.1145/1134285.1134325) *[M; partial]*
- **Yang et al. 2011.** Finding and understanding bugs in C compilers (Yang, Chen, Eide & Regehr, 2011). https://users.cs.utah.edu/~regehr/papers/pldi11-preprint.pdf (PLDI 2011, pp. 283–294) *[M; partial]*
- **Yin et al. 2011.** A study of configuration errors (Yin et al., SOSP 2011). Named by a pass as a lead and not pursued before the search budget ran out (§15). *[not read]*
- **Yuan et al. 2014.** "Simple Testing Can Prevent Most Critical Failures: An Analysis of Production Failures in Distributed Data-Intensive Systems" (Ding Yuan et al., OSDI 2014). https://www.usenix.org/system/files/conference/osdi14/osdi14-paper-yuan.pdf *[M; partial]*
- **Zawinski 1999.** "resignation and postmortem" (Jamie Zawinski, 31 Mar 1999; events 1998–1999). https://www.jwz.org/gruntle/nomo.html *[R; full]*
- **Zellic 2026.** uutils coreutils security assessment (Zellic for Canonical, 2026). https://github.com/Zellic/publications/raw/master/uutils%20coreutils%20-%20Zellic%20Audit%20Report.pdf (assessment 8 Dec 2025 – 6 Jan 2026; report dated 20 Jan 2026) *[R; partial]*
- **Zhang et al. 2021.** Upgrade failures in eight distributed systems: 123 cases, DUPTester, DUPChecker (Zhang, Yang, Jin, Sethi, Rodrigues, Lu & Yuan, SOSP 2021). https://yonglezh-purdue.github.io/files/sosp21-upgrade.pdf (author copy; DOI 10.1145/3477132.3483577; CC BY 4.0) *[M; full]*
- **Zhang et al. 2026 (SemRef).** Semantic-enhanced automatic refinement of architecture recovery results using LLMs [SemRef] (Zhang, Liu, Sun, Xu, Sun, Li, Jin & Liu, 2026). https://arxiv.org/pdf/2607.23774v1 (ICSE 2026, doi:10.1145/3744916.3773114) *[X; partial]*
- **Zhao et al. 2026.** "Evaluating and Mitigating the Misguidance Effect of Buggy Code in LLM-Generated Unit Tests" (Junda Zhao, Shurui Zhou & Eldan Cohen, ISSTA 2026). https://arxiv.org/pdf/2607.22883 (Proc. ACM Softw. Eng. 3, ISSTA, 2026; DOI 10.1145/3832204) *[X; partial]*
- **Ziftci et al. 2025.** Migrating Code At Scale With LLMs At Google (Ziftci, Nikolov, Sjövall, Kim, Codecasa, Kim / Google, FSE 2025 industry). https://arxiv.org/abs/2504.09691 (preprint of FSE 2025 paper) *[M; full]*
- **Zimmermann et al. 2005.** Mining version histories to guide software changes (Zimmermann, Weißgerber, Diehl & Zeller, 2005). https://thomas-zimmermann.com/publications/files/zimmermann-tse-2005.pdf (TSE 31(6):429–445) *[X; partial]*
