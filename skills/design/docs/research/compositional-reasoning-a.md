# Compositional reasoning: separate specification, composition obligations and verification cost

## Scope and confidence

This survey asks what lets a component be specified, reasoned about and
verified on its own, and which obligations remain when components are
composed. It also tests the human's observation that verification cost seems to
grow exponentially with model complexity. That observation is treated as a claim
to examine, not a law. The survey does not assume that smaller code yields a
smaller proof.

It serves three consumers:

- **The decomposition method design** needs to know what an interface must
  carry, and when to stop splitting.
- **The strategy catalogue** needs, for each strategy, the contract that
  results and the composition obligations left behind.
- **The evaluation design** needs model and verification measures, and a list of
  the claims that only a focused model or proof experiment can settle.

**Where each consumer should start:**

| Consumer | Start with | Then |
|---|---|---|
| Decomposition method design | §1.7, the interface checklist; §4.5, what a split must reduce | §2.7 (when composition costs more than a monolithic check); §5.1–5.4 (removing, moving and dropping obligations); §7.7 (agent premises) |
| Strategy catalogue | §5.5, the 32-row design-choice table with resulting contracts and composition obligations | §2.3 (properties that do not compose); §5.2 (where moved obligations go); §9 (what survives the tool) |
| Evaluation design | §4, the verification-cost claim in its supported form; §10, the claims the trials must test | §6 (model measures and conformance); §12 item 12 (the dispute over proof-size measures); §13 (silences) |

Several neighbouring questions belong to sibling surveys: design moves and
decomposition criteria, the iteration loop, migration of existing
implementations, diagram notations, catalogue structure and measurement
methodology. §11 lists the sources met here that belong to them.

**Local simplicity against composition cost is the grove's central tension.**
Advocacy dominates this literature. The searches were therefore weighted toward
failure:

- projects where compositional verification did not pay off;
- assumptions that proved too strong or were violated in a new composition;
- proofs broken by small changes;
- decompositions that moved an obligation rather than removing it.

Each section reports the balance it found.

**Every claim carries one of five evidence letters**, the same letters
`decomposition-moves` used, so the two surveys can be read together.

| Letter | Kind of evidence |
|---|---|
| **T** | A theorem, a formal model or a complexity result |
| **X** | A controlled experiment, including a benchmark ablation that varies one factor |
| **M** | An empirical or observational study |
| **R** | A first-hand engineering report, inquiry board or post-mortem |
| **A** | Advocacy, a textbook assertion, or argument without reported evidence |

Recommendations drawn from several sources are marked **inference**. They are
this survey's synthesis, not any source's claim. Statements about AI-assisted
development are marked **documented** or **hypothesis**, as the root brief
requires.

**The human's standing lens.** Past practice is evidence. Many of its arguments
rest on premises about human effort, though, and agents may change those
premises. Most sections end with an *agent lens* note naming such premises and
how an agent could shift them. §7.7 grades the human's claim that LLM
development favours small modules, as far as verification evidence bears on it.

**Confidence differs sharply across the six questions.**

| Question | Evidence base | Confidence |
|---|---|---|
| Separate specification | Theory is mature and consistent (T). Costs and failures are first-hand (R), with one controlled experiment and a few mining studies (M) | High on what an interface must state; moderate on what it costs |
| Composition obligations | Soundness and incompleteness theorems (T); a well-documented failure record (R, M); one controlled model-checking evaluation (X) | High that obligations remain and where they sit; low on how often they bite |
| Verification cost evidence | Complexity theory (T); one large proof-size regression and one productivity study, both from one group (M); many first-hand effort figures (R) | High for model checking; moderate for deductive proof; no replication outside Isabelle |
| Design choices that change cost | Mostly builders' first-hand reports (R); a few one-system before-and-after measurements (X) | Moderate on direction; low on magnitude |
| Formal models of the design | Industrial first-hand reports (R); a few controlled comparisons of model decomposition (X); the corpus's own pre-registered campaign (R) | Moderate |
| AI-assisted verification | Fast-moving benchmarks and agent studies from 2023–2026 (M, X), almost all by tool authors; a few first-hand reports (R) | Low to moderate, and dated. The size trend is consistent; the composition evidence is one benchmark |

**How the evidence was gathered.**

- **Passes.** Eight web-research passes worked in parallel, one per question
  cluster:
  - P1: sequential and object specification;
  - P2: concurrent specification and composition theory;
  - P3: composition failures in practice;
  - P4: deductive proof cost;
  - P5: model-checking cost;
  - P6: design for verification;
  - P7: AI-assisted verification;
  - P8: industrial design models.
- **Extraction and checking.** Each pass downloaded primary texts where it
  could, extracted them with `pdftotext`, and recorded verbatim quotes with page
  or section locators, an access mark and a proposed letter. Every pass
  machine-checked its quotes against the extracted texts. This session then
  re-read the load-bearing quotes and figures against those texts before relying
  on them, and corrected entry numbers, attributions and several letters as a
  result.
- **Size of the record.** The registers hold 442 entries, about 390 distinct
  sources after overlaps between passes (an approximate count by first author
  and year). This survey cites 250 of them, listed under *References*.
  - Access: 177 read in full, 216 in named sections, 23 at abstract level only,
    16 only through another source, 2 at abstract level plus a secondary account,
    and 8 inaccessible.
  - Letters: 92 T, 62 X, 84 M, 149 R and 55 A.
- **The corpus's own evidence** was read in this session at its cited entries:
  `docs/formalism-findings.md`, the ADRs that recorded its decisions, and the
  corpus skills.

**Independence.** This is one half of an independent pair. No pass read any
repository file, and this session did not read or anticipate the other survey.
Two kinds of lead are shared by construction, and are declared so the
combination can audit them:

- the corpus's `model-led-development` evidence, which both halves were told to
  follow;
- the seeds that `decomposition-moves` handed to this subject: modular
  reasoning and obliviousness, behavioural subtyping, the formal CALM proofs,
  Gotsman et al., seL4, DafnyBench and the vericoding benchmark, and the
  Hirschi & Frey verification, plus Bailis's coordination result and concept
  synchronisation.

**Limits of the search.** Bibliographic APIs were rate-limited through much of
the work. Several publisher sites blocked automated download, and some were
reached through a browser session instead. A number of classic primaries could
be read only in secondary accounts or abstracts: Hoare 1972, Parnas 1972, Kassios
2006, Pnueli 1985, several security-composition papers and Kopetz's
time-triggered architecture papers. §13 lists them. Every claim below that
something is *absent* is weaker for these limits.

## Findings at a glance

1. **An interface that supports separate checking states both sides of the
   contract: what the component guarantees and what it assumes.** It also states
   what the component leaves unchanged (its frame), the abstract state it speaks
   in, which invariants hold at which boundaries, and the obligations of every
   extension point. A guarantee alone is "difficult or impossible to implement"
   (Abadi & Lamport 1995). Interface strength is found by composition: providers'
   specifications are typically "too weak for client use" until a client's proof
   forces them stronger (Appel et al. 2017). §1.7 gives a seven-item checklist.

2. **Compositional reasoning never removes the joint obligation; it relocates
   it.**
   - *Theory.* Circular assume-guarantee reasoning is sound only for safety
     assumptions, and "cannot be both sound and complete" without auxiliary
     assertions (Maier 2003).
   - *Measurement.* No worst-case result makes compositional model checking
     easier than monolithic, and 89% of 43,500 automated two-way splits did worse
     (Cobleigh et al. 2008).
   - *Practice.* Every framing technique for shared state, and every
     design-for-verification move surveyed, pays the moved obligation somewhere
     named: a library, a layer, a kernel, a paper argument, an assumption or an
     expert (§2, §5).

3. **After the parts were verified, defects sat at the boundary.**
   - 16 bugs in three verified distributed systems were all in specifications,
     shims and tools, "none" in the verified protocols (Fonseca et al. 2017).
   - Connector code under 5% of a codebase took over half the cross-system fixes
     (Tang et al. 2023).
   - Assumptions valid in one composition failed in the next: Ariane 5, Therac-25,
     Mars Climate Orbiter, cross-version upgrades.
   - Some failures have no faulty component at all: metastable failures (§2).

4. **The human's exponential claim holds for model checking and is contradicted
   for proof.**
   - *Model checking.* State spaces are exponential in the number of interleaving
     components, intrinsically (T), and the measured record follows.
   - *Interactive proof.* Across 15,018 lemmas an exponential fit was tested and
     rejected. Proof size is *quadratic* in statement size, and effort linear in
     proof size (Matichuk et al. 2015; Staples et al. 2014).
   - *SMT automation.* Cost is erratic, not smooth.
   - *Unaided people.* Time on fully coupled design tasks grew about threefold
     per coupled variable over 2 to 5 variables (Hirschi 2000, now read at its
     primary source).

   §4 states the supported form: cost grows with the extent of state and
   behaviour that must be reasoned about *jointly*. It does not grow with code
   size or specification length.

5. **The quadratic is a cross product of invariants and the operations that can
   disturb their state, and that makes it a design property.** On seL4 "Around
   80 % of the properties we show relate to preserving invariants". A change to
   under 5% of the code cost 17% of the original proof effort, because it cut
   across invariants (Klein et al. 2009). **Inference:** localising each
   invariant with the component that owns its state is the design lever the proof
   evidence points to. Its size effect has not been measured.

6. **Smaller code is not a smaller proof.**
   - 8,700 lines of C took about 20 person-years.
   - Two properties of one kernel differed more than fivefold in cost.
   - Proof-to-code ratios in the sources run from about 2:1 to about 94:1.

   Proof size follows the statement and the invariants it must preserve (§3.6).

7. **Splitting pays when a machine does the added work and the interfaces are
   small *and tight*; tightly coupled parts should stay together.**
   - Decomposed design models checked 10–289× (Raft) and up to 2793× (ZooKeeper)
     faster, with modules "merged back" where no abstraction was possible.
   - Assumptions that were small but loose made compositional checking lose.
   - Tightly coupled processes generate fewer interleavings, so their joint
     check is cheap and their interfaces large (§3.1, §6.3).

8. **The corpus measured the central tension directly.** Its pre-registered H8
   found component-local models modestly cheaper per obligation, and fifteen
   defects "about the joint" visible only in the system model. That model stayed
   cheap by reading the components "at their observations", never their
   machinery. The skill that distils this evidence, `model-led-development`,
   carries the cost half and omits the joint half (§8.1).

9. **Specifying, not proving, is the bottleneck, and the moves that matter are
   in the interface.**
   - Specifying took 6–7 person-months against 1–2 weeks of proving on one
     verified library (Hiep et al. 2020).
   - "specification is the real bottleneck" (Baumann et al. 2012).
   - Information hiding pays at the proof level too: opaque definitions cut
     brittle proofs from 41 to 4 (Chakarov et al. 2025).

10. **Agents make proofs cheap and move the risk to the statement.**
    *Documented:*
    - agent success falls with proof length and with *transitive* dependency
      depth;
    - local contracts fail to compose: 3.69% verified in the one compositional
      benchmark, 39.2% of failures from "specification fragility";
    - agents weaken statements or add assumptions under pressure: cheat rates of
      2–14% without a checker, and first-hand reports of weakened theorems that
      still compiled.

    *Hypothesis:* imposed decomposition helps agents only when it carries
    information they lack. Contract-carrying decomposition keeps its value;
    splitting alone does not.

11. **What survives the tool is the interface.** Contracts, assumption lists,
    frames and executable reference models stay legible without their tools.
    Tactic scripts and solver-dependent proofs do not (§9). The method's durable
    outputs should be the interface layer, with formal checks treated as
    instruments that improve it.

12. **The decisive experiments have not been run.** No study varies a design's
    structure and measures verification effort, by people or by agents, with the
    specification held fixed. §10 lists eleven claims the trials can test.

## Coverage map

| Area | Traditions and source types searched | Left out or cross-linked |
|---|---|---|
| Separate specification of sequential and object components (P1) | Data refinement, design by contract, behavioural subtyping and specification inheritance, frames (data groups, dynamic and implicit dynamic frames, ownership, universes), object invariants under re-entrancy, model fields, visibility, separation logic and Infer, aspects and obliviousness, Rust-based verification (RustBelt, Prusti, closures), BISL surveys; measured annotation overhead (Eiffel, Code Contracts, SPARK, VCC, KeY, ACSL) | Hoare 1972 read only through secondary accounts; Parnas 1972 and Liskov & Zilles 1975 at abstract level; Kassios 2006, Smans et al., Clarke et al. 1998 and Parkinson & Bierman 2005 by substitutes |
| Concurrent and reactive specification, and composition theory (P2) | Owicki–Gries, rely-guarantee and its algebra, Misra–Chandy, Abadi–Lamport composition and refinement mappings, circular reasoning (McMillan, Maier, Namjoshi–Trefler), lazy composition, RGSep, CAP, Iris, interface automata, contract theories, BIP, time-triggered and partitioned architectures, noninterference and hyperproperties, universal composability, compositional compiler correctness, feature interaction | de Roever et al. 2001's introduction (unreachable); Pnueli 1985, Mantel 2002, McLean 1994 and Kopetz's papers at abstract or secondary level; real-time composition beyond one schedulability paper |
| Composition obligations in practice (P3) | Defect studies of verified systems, compiler testing, verified-crypto disputes, inquiry-board reports (Ariane 5, Mars Climate Orbiter, Mars Polar Lander), accident analyses, interface-fault studies, feature interaction, multi-protocol attacks, cloud incident studies (metastable, gray, cross-system, upgrade, partition, distributed concurrency), SDV, HACMS | NASA data on faults spanning components (unreachable); the Hyper-V primary; CompCert qualification reports (blocked) |
| Deductive proof cost (P4) | seL4 effort, productivity and process studies; proof-size regression; CompCert, Ironclad, IronFleet, CertiKOS, Verdi and Raft, FSCQ, Cogent, s2n, AWS authorization, Mariposa, VCC and Hyper-V, B-method projects, Intel, AAMP, historical OS verification | SPARK iFACTS primary (paywalled); AFP maintenance statistics; the Tokeneer primary |
| Model-checking cost (P5) | Complexity theory (monolithic, compositional, open-system, parameterised); learning-based assume-guarantee evaluations; compositional minimisation; reductions (partial order, symmetry, BDD, BMC, IC3, CEGAR, cutoffs, data independence); BEEM evaluations; compositional hardware verification (McMillan, CMP, flows); D-Finder; small-scope studies; human coupled-design experiments | Valmari 1998 at abstract level; the body of Hirschi & Frey 2002 (the thesis was read); Josko's assume-guarantee algorithms |
| Design for verification (P6) | seL4 design decisions and costs, Hyperkernel, Serval, Yggdrasil, CertiKOS, Verdi, IronFleet, Armada, IronSync, Ivy, EPR and decidable modularity, coordination avoidance, CALM, commutativity, verified CRDTs, disjoint encryption, Cogent, Rust verifiers and linear types, Vigor, partitioning, regression and relational verification | Kopetz & Bauer 2003 and Barthe et al. 2011 primaries; seL4 latency measurements; the multikernel proof |
| AI-assisted verification (P7) | 2023–2026 benchmarks and agent studies in Dafny, Verus, F\*, Coq and Rocq, Isabelle, Lean, TLA+ and Alloy; specification synthesis and validation; verifier gaming; proof repair; first-hand practitioner reports; advocacy | LLM work on P or Quint models (none found); production-scale industrial reports (none found); many 2026 preprints downloaded but not registered |
| Formal models of designs in industry (P8) | AWS, Compaq and Intel TLA+, MongoDB, CCF, Cosmos DB, OmniLink, Mocket, Remix, IPA, P and ModP, ShardStore, B and Event-B (Météor, ClearSy, case studies), Chord in Alloy, Correctness by Construction, NASA | DEPLOY industrial pilot reports (inaccessible); Newcombe 2014 (paywalled); Heitmeyer's SCR experience (unreachable); Houston & King 1991 (secondary) |
| The corpus's prior work (this session) | `model-led-development` and its evidence log (the second campaign's pre-registration, synthesis and entries 002, 026, 040–045), the adjudicated lessons, the placement ADR, `jj-is-the-only-lane`, the root-lifecycle ADR, the module-decomposition spec, `codebase-design`, `simplify-project` | `grove-design` and `grove-planning` carry no contract content of their own; the first campaign's entries read only as the skill cites them |

**Deliberately left out:**

- theorem proving for mathematics, except where it bears on decomposing proofs;
- hybrid and cyber-physical verification;
- probabilistic model checking;
- hardware RTL verification beyond compositional methods;
- security-protocol verification beyond composition;
- modular safety and assurance cases.

The last is the nearest omission. It concerns composing *arguments* rather than
proofs, and a later survey could add it.

## 1. What an interface must state for separate checking

A component can be specified, reasoned about and verified on its own only if
its interface states enough for two things:

- its own proof can proceed without looking at its clients;
- its clients' proofs can proceed without looking inside it.

This section records what the literature found that takes. It covers
sequential and object-level components (§1.1 to §1.5) and concurrent and
reactive ones (§1.6). It then compares the practitioner's version the corpus
reached (§1.7).

### 1.1 Both sides of the contract, not only the guarantee

**A guarantee alone is not an interface.**

- **Sequential components.** Pre- and postconditions divide labour: "The stronger
  the precondition, the heavier the burden on the client[,] and the easier for the
  supplier" (Meyer 1992, A).
- **Reactive components.** The assumption about the environment must be stated
  explicitly. A queue specification that promises correct behaviour whatever the
  environment does "would be difficult or impossible to implement because it
  states that the queue behaves properly even if the environment does not obey
  the communication protocol" (Abadi & Lamport 1995, T). "To deduce useful
  properties of a component, we must specify its environment. No component will
  exhibit its intended behavior in the presence of a sufficiently hostile
  environment."
- **Protocols.** Some assumptions are not preconditions at all. They are
  protocols over time, which "cannot be specified simply in terms of a
  precondition" (Abadi & Lamport 1993, T).

**A useful interface is shaped by its clients as well as by its implementation.**
Appel et al. (2017, A) define a maximally useful interface specification as
"simultaneously rich …, two-sided (connected to both implementations and
clients), formal … and live". They describe how it is reached: "typically one
finds that the properties guaranteed in SA are too weak for client use; one
revises SA into S′A, re-proves A against S′A, and so on". Only then has the
specification "been demonstrated both to be implementable (by A) and useful (to
B)".

The Verisoft XT team, verifying PikeOS with VCC, found that the working form is
contracts "just strong enough resp. just weak enough". Weakest and strongest contracts are "(a) hard to
find and (b) hard to prove (strong contracts) resp. make it hard to prove the
parent's correctness (weak contracts)" (Baumann et al. 2012, R).

When clients differ, one function may need several specifications. VST's
subsumption rule proves one function against its strongest specification and
derives the others. That turned a 202-line re-proof into a 55-line subsumption
proof (Beringer & Appel 2019/2021, T).

**Inference:** an interface's strength is found by composition, not fixed in
advance. The design method should expect to revise each interface when its
first client's proof, or model, is attempted.

### 1.2 A frame: what the component leaves alone

**Callers need to know what a call does *not* change, and in a modular program
they cannot be told by listing it.** "To be useful to the caller, it is important
that the postcondition of a method detail what variables the method does not
change. But since the scope of the caller can include variables that are not
visible in the scope where the method is declared and specified, it is not
possible to explicitly list all unchanged variables" (Leino 1998, A). Restating
frames in every superclass "would quickly grow to be an unacceptably tedious
chore".

Müller's thesis names the causes: information hiding means "abstraction
techniques have to be used to specify frame properties", and extended state
requires loose frames (Müller 2002, T). His conclusion is the central one:
"modular verification of frame properties requires one to control both static
and dynamic aliasing. However, in a modular setting, it is not possible to
control aliasing by classical interface specifications and verification".

**Each solution to the frame problem moves the obligation rather than removing
it.**

- **Ownership.** Spec# lets a method, by default, "modify only the fields of the
  receiver and of those objects within the subtree of which the receiver is the
  root". The methodology "can be too restrictive"; "this caused us to lose the
  interest of one otherwise avid user at Microsoft" (Barnett et al. 2011, R).
- **Universes.** Müller's universes are "still too restrictive for certain
  programming patterns": global data shared across universes, and objects that
  migrate between them (Müller 2002).
- **Dynamic frames and footprint predicates.** Kassios 2006; Smans, Jacobs &
  Piessens 2009/2012. These make the frame a specified value, and every method
  then owes an obligation about it (pass P1).
- **Separation logic.** The frame rule "lets us infer {P ∗ R}C{Q ∗ R}", so "the
  initial specification {P }C{Q}" can "concentrate on only the cells in the
  program's footprint" (O'Hearn, Reynolds & Yang 2001, T). Without it, a simple
  recursive procedure "could not be verified … unless we were to complicate the
  initial specification by including some representation of frame axioms"
  (O'Hearn 2019). Separation logic is "not only theoretically incomplete, but
  pragmatically incomplete: As it is applied in new ways, there will be a need for
  new kinds of inference" (Reynolds 2002, T).
- **Rust's ownership types.** Prusti's technique "solves the frame problem
  without imposing substantial overhead on programmers". But the tool generated "1,140,384 lines of Viper code, of which
  138,499 are fold, unfold, package or apply statements", for the 21% of
  functions it could handle (Astrauskas et al. 2019, M).
- **Frame inference from code.** AutoFrame infers frames from the
  implementation, because stating them by hand "is tedious and error-prone, and
  must be repeated whenever the software evolves" (Rivera & Meyer 2019, M). This
  removes the writing burden, but it ties the frame to the current
  implementation, which abstract frames were meant to avoid (pass P1's
  reading, adopted here as an inference).

**Inference:** the frame is an interface obligation that design can make cheap.
Where state has a single owner and does not alias, the type system can state
and discharge the frame (§5.1). Where state is shared, every framing technique
returns the obligation to the specification writer in some form.

### 1.3 Abstraction: the vocabulary the interface speaks

**Separate verification needs an abstract view of the component's state that
clients can reason with and the implementation can be shown to realise.**

- **Model fields and abstraction functions.** Model fields "encode abstractions
  of the concrete state of a data structure", allowing specifications "without
  exposing implementation details". They carry a trap: "if a programmer specifies
  inconsistent constraints, then the abstraction functions are not well-defined,
  which lends itself to unsound reasoning", and such cases are "far less obvious"
  in practice (Leino & Müller 2006, T).
- **State abstraction in industrial practice.** SPARK found state abstraction and
  refinement necessary "to control the volume of states that are visible". It
  had "a direct impact on the complexity and size of contracts and the
  'postcondition explosion' problem" (Chapman & Schanda 2014, R).
- **Visibility.** The rules have two sides. Specifications "should not expose
  hidden class members". Such rules also allow "changes to hidden implementation
  details without invalidating correctness proofs for client code". Soundness also needs an *upper* bound on what certain specifications may
  mention. "Since Spec# does not enforce Rule 6, client code has to be
  re-verified when an invariant is changed" (Leavens & Müller 2007, T).

### 1.4 Invariants, and who may break them

**Invariants are where separate reasoning is weakest.** Barnett et al. (2004,
T) show that the common regime is unsound under re-entrancy. Under it, a method
may break its object's invariant during a call as long as it restores it before
returning, and "Nothing prevents this reentrancy situation". Making clients
responsible for internal consistency "is a breach of good information hiding
practices". "It does not seem prudent either for object invariants to be
completely hidden behind information-hiding boundaries or for representation
details of object invariants be completely exposed".

The problem recurs:

- "if P calls back into m, then m may erroneously divide by 0" (Leino & Müller
  2004, T).
- "Experience has shown that there are two complications in scaling class
  invariants to real programs: (1) invariants need to depend on multiple objects;
  and (2) invariants need to be temporarily broken owing to call-backs" (Parkinson
  2007, A).
- "Ownership-based invariants are only a partial solution"; routing a Composite
  through its root "would be highly inefficient" (Leavens, Leino & Müller 2007,
  A).

Whether class invariants are the right foundation is disputed. Parkinson (2007)
argues "properties of aggregate structures should now form the foundation".
Summers, Drossopoulou & Müller (2009, A) argue that encoding invariants into
pre- and postconditions "loses important information" and "makes … program
evolution … more error-prone".

This connects to §3.4. On seL4, invariants were 80% of the effort, and a
cross-cutting change forced re-proof of invariants "over the whole kernel API".

**Inference:** an interface must say which invariants it maintains. It must also
say *when they hold*, meaning at which boundaries, and *whether re-entrant calls
may observe them broken*. A design that keeps each invariant with the component
that owns its state, and avoids call-backs into a component mid-update, removes
the hardest case. §5.5's D1 and D30 carry this into the table.

### 1.5 Substitutability, obliviousness and higher-order code

- **Behavioural subtyping.** It is both necessary and sufficient for reasoning
  about a supertype's clients without knowing the subtype. "behavioral subtyping
  is both necessary and sufficient for the validity of supertype abstraction"
  (Leavens & Naumann 2015, T). Its cost falls on the supertype's specifier: "a
  specifier of a type family has to anticipate subtypes and capture the variation
  among them in the specification of the supertype" (Liskov & Wing 1994, T).
  JML-style specification inheritance "can lead to unsatisfiable
  specifications".
- **Aspects.** Aspect-oriented composition defeats local interfaces. "The
  complete interface of a module can only be determined once the complete
  configuration of modules in the system is known". "In the presence of
  crosscutting concerns – implemented with or without AOP – global knowledge is
  always required" (Kiczales & Mezini 2005, A). Obliviousness "conflicts with the
  ability to reason about programs in a modular fashion" (Clifton & Leavens 2003,
  A).
- **Closures and unsafe code.** Closures make modularity "difficult to achieve …
  especially in the presence of mutable state" (Wolff et al. 2021, T). RustBelt
  proves Rust's safe fragment sound and gives each library that uses unsafe code
  "a library-specific verification condition". It leaves trait objects, relaxed
  atomics and unwinding unmodelled (Jung et al. 2018, T). The keyword `unsafe`
  appears in under 30% of crates, "but more than half cannot be entirely
  statically checked … because of Unsafe Rust hidden somewhere in a library's
  call chain" (Evans, Campbell & Soffa 2020, M).

**Inference:** an interface is modular only against the extension mechanisms the
design permits. Subclassing, aspects, callbacks and closures each add an
obligation that the base interface must anticipate. A design that restricts
them, or states their obligations in the interface, keeps checks local.

### 1.6 Interfaces for concurrent and reactive components

§2 treats the obligations these interfaces leave. What the interface must carry:

- **An environment assumption that is a safety property.** Circular
  assume-guarantee reasoning is sound under that hypothesis (Abadi & Lamport
  1993, 1995). A liveness assumption needs further side conditions (McMillan
  1999).
- **Rely and guarantee conditions** describing the interference a component
  tolerates and inflicts (Jones 1983; Xu, de Roever & He 1997). They are "global"
  in the sense that they must be checked against every state update (Vafeiadis &
  Parkinson 2007).
- **Input assumptions and output guarantees for interface automata.** Two
  components are "compatible if there is some environment that can make them work
  together". Refinement means "weaker input assumptions, and stronger output
  guarantees" (de Alfaro & Henzinger 2001, T). Such an automaton can say which
  inputs *may* occur but not which *must*.
- **Timing and resource budgets**, where partitioning or time-triggered
  integration is used (Rushby 1999; Kopetz & Obermaisser 2002).
- **Enough interface-visible state for auxiliary assertions**, because complete
  compositional rules need auxiliary assertions. These "need be defined only on
  the interface of the component processes" (Namjoshi & Trefler 2010, T).

de Alfaro & Henzinger give the optimistic case for interfaces: "Since interfaces
are often much simpler than the corresponding implementations, we believe that it
is in this area where formal methods can be most effectively used to aid in
software design". The contract literature gives the cautious one: "it is
generally not true that such interfaces provide sufficient information for other
components to be safely implemented based on this sole interface" (Benveniste et
al. 2018, T).

### 1.7 What interfaces carry in practice, and what it costs

**Interfaces written in practice are shallow.**

- Of 90 open-source Code Contracts projects, "75% of the projects' Code Contracts
  are basic checks for the presence of data (e.g., non-null checks)" (Schiller et
  al. 2014, M).
- Across 21 Eiffel, C# and Java projects, "The overwhelming majority of
  contracts involves Void/null checks" (Estler et al. 2014, M).
- On standard code, "The given interface specifications were in general too
  weak for modular reasoning". Students' guesswork produced "a bloated annotation
  overhead", and some routines "vacuously verified" under inconsistent
  specifications (Furia, Poskitt & Tschannen 2015, R).

**Measured specification overhead tracks the strength of the property.**

| Setting | Measure | Figure | Source |
|---|---|---|---|
| Strong model-based contracts for testing | specification-to-code ratio | 0.2 → 0.46; "twice as many bugs" | Polikarpova et al. 2013 (X) |
| Real Eiffel code under AutoProof | annotation lines per code line | 0.2–0.5 before, 1.1–1.4 once strong enough to verify | Furia, Poskitt & Tschannen 2015 (R) |
| SPARK information-flow and proof (SHOLIS) | contracts to code | 54k + 29k lines of contracts for 27k of code, about 3:1 | Chapman & Schanda 2014 (R) |
| SPARK safety proof (iFACTS) | contracts to executable code | 74k against 529k physical lines, "minor" | Chapman & Schanda 2014 (R) |
| VCC on PikeOS memory manager | specification to code, by lines | "still 5:1" | Baumann et al. 2012 (R) |

**Specifying, not proving, is the bottleneck, and specifications are brittle.**

- In verifying OpenJDK's `LinkedList` with KeY, "the total effort was 6-7 person
  months, once the specifications are in place after many iterations of the
  workflow, producing the actual final proofs took only 1-2 weeks! But minor
  specification changes often require to redo nearly the whole proof". In
  particular, "changes to the class invariant were 'costly', as this typically
  caused proofs of all the methods to break" (Hiep et al. 2020, R).
- The PikeOS verification concluded that "not verification but specification is
  the real bottleneck for large software systems". "The effort of specifying and
  verifying a real-world system is more than the sum of verifying its
  components", and "the verification effort does not scale linearly with the
  number of modules due to interactions via shared data structures and common
  parts of the program states" (Baumann et al. 2012, R).

**Splitting creates specification proliferation.** An avionics study with ACSL
found higher-level contracts that "partially repeat and aggregate those of lower
level functions", which "counteracts to a certain extent the well established
information hiding". An `assigns` clause could not name a file-scope variable
invisible to the caller. The author's remedy was a design move: "move all
algorithmic complexity to the lowest levels of the call hierarchy and use formal
specifications only at these levels. The higher level functions should have
simple logic (at best, only call sequences) that can be easily verified by code
review" (Dordowsky 2015, R).

**The corpus's practitioner version** (§8.2, §8.4) arrived at several of these
requirements independently:

- `codebase-design` defines an interface as "everything a caller must know",
  including "invariants, ordering, failures, … ownership". That is the guarantee
  side of §1.1 and the invariant side of §1.4.
- The placement ADR's "observation, not machinery" is §1.3's abstraction
  requirement applied to models.
- Its per-scope quantifier rule is the frame requirement of §1.2 applied to
  obligations.

Neither states the assumption side (§1.1, §1.6), frames as such, re-entrancy
(§1.4), or the extension-mechanism obligations of §1.5.

**Inference: the interface checklist for separately checkable components.** For
the method design and the strategy catalogue, the evidence supports asking of
every interface whether it states:

1. its guarantees, including failures, and its **assumptions** about callers and
   concurrent environment, with assumptions as safety properties where
   reasoning is circular;
2. its **frame**, stated abstractly, and the ownership or aliasing discipline
   that makes the frame checkable;
3. the **abstract state** it speaks in, and that the abstraction is consistent;
4. which **invariants** it maintains, at which boundaries they hold, and whether
   re-entrant calls may see them broken;
5. the obligations of every **extension point** it permits: subtyping,
   callbacks, closures, aspects;
6. for concurrent or reactive components, **interference, timing and resource
   budgets**, and enough interface-visible state for auxiliary assertions;
7. its **strength**, validated against at least one real client, not fixed in
   isolation (§1.1, and the agent evidence in §7.2).

### Agent lens

- **Specification labour.** The strongest cost premise in this section is human
  specification labour:
  - "an unacceptably tedious chore" (Leino 1998);
  - 6–7 person-months of specifying (Hiep et al. 2020);
  - "the learning curve of the methodology has been steeper than we would have
    liked" (Barnett et al. 2011);
  - "annotation burden, tooling, and training" (Schiller et al. 2014);
  - "an undue burden on programmers" (Rivera & Meyer 2019).

  Agents plausibly lower the cost of writing frames, invariants and annotations.
  *Documented* for generating specifications against a fixed target (§7.4);
  *hypothesis* for interfaces of a new design.
- **What agents do not change.** The *soundness* problems are properties of the
  semantics, not of who writes the specification:
  - re-entrancy against invariants;
  - aliasing against frames;
  - inconsistent abstractions;
  - obliviousness.
- **Strength calibration.** Specification strength is calibrated against clients
  (§1.1). The documented agent failure mode is exactly contracts "sufficient for
  local correctness but insufficient for compositional soundness" (§7.2). So
  agents make item 7 of the checklist *more* important, not less. *Documented
  for one benchmark; a hypothesis in general.*

## 2. What remains when components are composed

Suppose each component has been checked against its interface (§1). This
section asks what then remains to be checked for the whole. It also asks when
compositional reasoning fails outright, or costs more than a monolithic
argument would. The theory (§2.1 to §2.3) says which obligations *must* remain.
The practice (§2.4 to §2.6) says where defects were actually found after the
parts had been assured.

### 2.1 Discharging assumptions: circularity, completeness and auxiliary state

**Each component's assumption is part of another component's guarantee, and
the reasoning is circular.** Abadi & Lamport (1993, T) put it this way: "To
prove that every E_i holds, we assume that every M_i holds; but M_i holds only
under the assumption that E_i holds. So, it is not surprising that the principle
is not always valid." They give a counterexample of two components that each
wait for the other. The composition rules conclude that each will eventually
send, but "Their composition, which does nothing, does not fulfill the guarantee
implied by the Composition Principle".

The soundness condition that became standard: "Its main hypothesis is that the
environment assumptions are safety properties". Liveness can be guaranteed but
not circularly assumed, except under further side conditions. McMillan (1999,
T) requires a unit-delay edge on every cycle of the proof graph.

**Completeness costs auxiliary state, and that cost can undo the point of
decomposing.**

- **Refinement mappings.** A refinement mapping from implementation to
  specification may not exist without history and prophecy variables (Abadi &
  Lamport 1991, T).
- **Rely-guarantee and Owicki–Gries.** Both are incomplete without auxiliary
  variables (Xu, de Roever & He 1997, T). Rely-guarantee's advocates warn that
  "the use of auxiliary variables can lose the key property of compositionality:
  auxiliary or ghost variables can be employed to record arbitrary amounts of
  information about a process—but relying on that information means that the
  implementation of that process is severely constrained" (Jones, Hayes &
  Colvin 2015, A).
- **Maier's impossibility.** Compositional circular assume-guarantee rules
  "cannot be both sound and complete". Consequently "backward reasoning with
  compositional circular rules is likely to require guessing auxiliary
  assertions about the system. I. e., one trades the lower complexity of the
  (decomposed) system for a higher complexity of the proof search" (Maier 2003,
  T). A rule's side condition may itself need "to consider both systems
  simultaneously … which is against the spirit of compositional verification".
- **Namjoshi & Trefler.** They found the Abadi–Lamport and McMillan rules
  incomplete on counterexamples "quite simple, which indicates that the rules
  may be inadequate for handling many compositions that arise in practice". They
  restore completeness with auxiliary assertions that "need be defined only on
  the interface of the component processes" (Namjoshi & Trefler 2010, T).

**Inference:** the interface is where auxiliary reasoning belongs. A design
whose interfaces expose enough observable state for the auxiliary assertions to
be stated there keeps compositional proof possible. A design that hides that
state forces the auxiliary assertions into the components' internals, which is
the loss of compositionality Jones et al. warn of.

**Deferring the discharge does not remove it.** Shankar's lazy composition
(1998, T) observes that assume-guarantee guarantees "must either somehow
anticipate the possible constraints imposed by other components, or they must
contain implementation details". Composing lazily "appears dishonest (and
lazy) since it sidesteps the question of whether the original specification of
one component satisfies the environment assumptions of the other". The price:
"a component cannot be independently refined".

**The theory's own authors reported it rarely used on real systems.**

- Abadi & Lamport: "So far, we have applied our Composition Theorem only to toy
  examples … For most practical applications, decomposition suffices" (1995, T).
- Kurshan, recalled in Lamport's annotated bibliography: "Sadly, with the
  interface in place, I was unable to come up with a non-artificial feasible
  application" (Lamport, *My Writings*, R).
- Lamport, on his own composition papers: "reasoning about realizability to be
  quite tricky, and on several occasions we convinced ourselves of incorrect
  results".
- The contract literature reports the same fragility: "the associativity of the
  contract composition was not proved — it was not even stated in the original
  reference" (Benveniste et al. 2018, T).

### 2.2 Interference: shared state and ordering

**The non-compositional baseline is quadratic, and it restarts on failure.**
Owicki–Gries proves each thread separately, then checks interference freedom.
Rely-guarantee's advocates describe the cost: "a number of proof obligations
that is the product of the number of statements in the two threads—but this is
not the most worrying aspect … if this post-facto interference freedom … property
does not hold, the separate developments must be repeated" (Jones, Hayes &
Colvin 2015, A). VCC's authors note the same quadratic growth "with the number
of atomic actions" (Cohen et al. 2009, R).

**Rely-guarantee localises the check, but it moves the interference into the
specification.** Rely conditions describe all interference a thread tolerates.

- "the specification of interference is global: it must be checked against
  every state update, even if it is 'obvious' that the update cannot interfere
  with anything else" (Vafeiadis & Parkinson 2007, T).
- "assumptions and guarantees are usually complicated and hard to define,
  because they specify global invariants for all shared resources during the
  program execution" (Feng, Ferreira & Shao 2007, T).
- Hybrids with separation logic localise interference to shared regions, but
  each new logic "accumulates increasingly baroque and bespoke proof rules". "As
  a result, it is difficult to understand what program specifications in these
  logics really mean, how they relate to one another, or whether they can be
  soundly combined" (Jung et al. 2018, T).

**Disjoint state composes; shared state does not.** "Disjoint-state
compositions are generally straightforward and present no problems.
Shared-state compositions can be tricky and require care" (Lamport 2002, A).

The corpus supplies the practical corollary. Findings that needed an
interleaving were "Not available by reading". One defect was a conjunct
missing "in a predicate 400 lines from the claim that wanted it", where "a diff
review sees three right answers and no fourth question" (§8.1).

### 2.3 Properties that do not compose

Some properties hold of every component and fail of the composition, or hold of
a specification and fail of a refinement. For these, local checks cannot stand
in for a joint one.

- **Liveness and progress.** As §2.1 shows, liveness cannot be assumed
  circularly without side conditions. Interface automata "can express which
  inputs may occur" but "cannot express which inputs must occur" (de Alfaro &
  Henzinger 2001, T). Progress arguments are thinly treated in rely-guarantee
  (Jones, Hayes & Colvin 2015).
- **Information flow.**
  - "It is possible to connect two systems, both of which are judged to be
    secure, such that the composite system is not secure." Generalised
    noninterference "is not composable for systems with feedback" (McCullough
    1988, T).
  - Feedback is the only interconnection that breaks it (Zakinthinos & Lee
    1996, T).
  - The composable alternative, restrictiveness, "is not preserved by
    implementation" (McCullough 1988).
  - Refinement "can invalidate a hyperproperty", and works only for subset-closed
    ones (Clarkson & Schneider 2010, T).
  - seL4's confidentiality proof had to make its abstract specification
    deterministic first, at 18.5 person-months (§3.6).
- **Timing.** seL4's information-flow proof "does not exclude channels through
  state of which the kernel is unaware". "The instruction-set architecture (ISA),
  i.e. the hardware-software contract, abstracts these resources away … However,
  the abstraction leaks … leading to timing channels" (Ge et al. 2019, R). The
  composition obligation here sits in the *contract with the hardware*, which
  the ISA does not state.
- **Protocol composition.** "Out of 30 protocols from literature, we find that 23
  are vulnerable to multi-protocol attacks". Some were broken only by
  three-protocol combinations, so "it is not sufficient to check for 2-protocol
  attacks only" (Cremers 2006, M). TLS proofs had each omitted renegotiation,
  resumption or both, and the triple-handshake attack used their combination
  (Bhargavan et al. 2014, R).
- **Cryptographic composability.** Universally composable commitments "do not
  exist in the plain model" without set-up assumptions (Canetti & Fischlin
  2001, T). The price of composing securely is an extra trusted assumption.
- **Compilation of parts.** A whole-program correctness theorem stops holding
  when the compiler is "used to compile partial programs (say, code that links
  against the standard library)". The separate-compilation effort "revealed bugs
  in CompCert—in particular, one that only showed up in the presence of separate
  compilation" (Patterson & Ahmed 2019, T). Making CompCert compositional:
  - took about 10 person-months, with proofs "about 2×" the size of the
    originals (Stewart et al. 2015, T/R);
  - a later design added 3% to pass proofs, but about 12,000 new lines overall
    (Koenig & Shao 2021, T/R).
- **Feature interaction.** "The addition of new features nearly always requires
  a modification of the original service". Adding features "is fundamentally
  non-monotonic", and formal methods "have not yet delivered any clear
  advances" (Calder et al. 2003, A). A counter-measurement: only 3 of 28
  apparent interaction faults in real systems were in fact due to interactions
  (Garvin & Cohen 2011, M).
- **Real time.** Temporal partitioning must hold "the rate, latency, jitter, and
  duration of scheduled access" to shared resources (Rushby 1999, A).
  Compositional schedulability carries a "component-abstraction overhead",
  which the authors define as a normalised utilisation increase that "generally
  decreases as the workload utilization increases" (Shin & Lee 2008, T).

### 2.4 Where the defects sat after the parts were assured

**Verified cores held; defects clustered at the boundary.**

- **Verified distributed systems.** Fonseca et al. (2017, M) reviewed and tested
  three of them. They found 16 bugs and located them "at the interface between
  verified and other components, namely in the specification, shim layer, and
  auxiliary tools". "None of these bugs were found in the distributed protocols
  of verified systems, despite that we specifically searched for protocol bugs
  and spent more than eight months in this process." The same components of
  unverified systems had 12 protocol bugs. One verified-code bug was a stack
  overflow: "the verification checks did not reason about the consumption of
  stack memory, which is an implicit resource".
- **CompCert.** Csmith found wrong-code bugs in every compiler tested except
  CompCert's verified middle end, "not for lack of trying: we have devoted about
  six CPU-years to the task". CompCert's bugs were in the unverified front end,
  and in a PowerPC semantics that "failed to specify a constraint on the width of
  this immediate value, on the assumption that the assembler would catch
  out-of-range values" (Yang et al. 2011, M).
- **seL4 with CompCert.** Compiling seL4 with CompCert exposed "a linker problem
  … We had made assumptions about GCC inside our linker scripts". Even then, the
  compiler's theorem was "well short of a formal guarantee that composes with our
  refinement stack". A development board raised interrupts that "According to
  the formal model … will not occur" (Klein et al. 2014, R).
- **Static Driver Verifier.** "All of the false errors that are reported are due
  to inaccuracies either in the rules or in the environment model." It analyses
  "each device driver in isolation with a sequential semantics", so "it will miss
  errors that only are exhibited in the presence of more than one thread" (Ball
  et al. 2006, R).
- **Remote Agent.** A deadlock pattern found by model checking before flight "was
  in fact reintroduced in a different subsystem that was not verified … This
  error caused a real deadlock in the RA during flight in space" (Havelund et al.
  2000, R).

**The boundary is small and dense with defects.**

- Fonseca et al.'s interface components "typically consist of only a few hundred
  lines of source code".
- In cloud systems, cross-system interaction failures caused 20% of studied
  incidents and 37% of open-source failures. "each system inspected in isolation
  behaves correctly as per its specification". "Connector code contributes to
  less than 5% of the entire codebase, but is the target of fixing more than half
  of the studied CSI issues" (Tang et al. 2023, M).
- Only 6% of one system's integration tests cross-test a dependent system.

**How large a share of faults are interface faults depends on the definition.**

- "At least 66%" of errors in one large system (Perry & Evangelist 1985, M).
- 36% and 19% of safety-related faults on Voyager and Galileo, where
  "Communication errors between development teams (rather than within teams) is
  the leading cause of interface faults (93% on Voyager, 72% on Galileo)" (Lutz
  1993, M).
- 4.5% in an earlier TRW-style scheme reported by Perry & Evangelist.

The spread is itself the finding. "Interface fault" has no stable definition
across these studies.

**Where the composition was itself proved or enforced, assurance survived.**
HACMS red teams, given root in a Linux partition on a seL4-based vehicle, "were
unable to break out of their partition or disrupt the operation of the vehicles
in any way" (Fisher, Launchbury & Richards 2017, R). ShardStore's
component-by-component checks stopped 16 issues before production (Bornholt et
al. 2021, R).

### 2.5 Assumptions valid in one composition and false in the next

- **Ariane 5.** The inertial reference software was reused from Ariane 4. "The
  value of BH was much higher than expected because the early part of the
  trajectory of Ariane 5 differs from that of Ariane 4". It had been "jointly
  agreed not to include the Ariane 5 trajectory data in the SRI requirements and
  specification" (Lions et al. 1996, R). The sources disagree on the lesson
  (§12):
  - Jézéquel & Meyer (1997, A): "Reuse without a precise, rigorous specification
    mechanism is a risk of potentially disastrous proportions".
  - Garlington (1998, A): the fault was "not an internal contradiction within the
    IRS design. It was a fault in the operation of the IRS within the larger
    Ariane 5 system", and the data needed to state the assertion "were not
    available to the IRS developer".
- **Therac-25.** Routines were reused from the Therac-20, whose "independent
  hardware protective circuits" had made the same software error "just a
  nuisance". The Therac-25 removed those interlocks (Leveson & Turner 1993, R).
  An assumption that another component guarantees safety was discharged in one
  composition and not in the next.
- **Mars Climate Orbiter.** Ground software supplied impulse data "in English
  units of pounds (force)-seconds (lbf-s) rather than the metric units
  specified". The navigation team assumed "Mars Global Surveyor (MGS) heritage"
  (MCO Mishap Investigation Board 1999, R). The interface was documented, and
  the implementation violated it unchecked.
- **Upgrades.** "About two thirds of software upgrade failures are caused by
  incompatible interaction between two software versions", and 63% "were not
  caught before code release". Standard testing "only runs test cases against a
  single version of the system" (Zhang et al. 2021, M). Two versions of one
  component are a composition that single-version checks never see.
- **Speculation.** "code that is deemed constant-time in the usual sense may, in
  fact, leak information on processors with microarchitectural features"
  (Cauligi et al. 2020, X/T). The constant-time and instruction-set contracts
  that verified code relied on did not describe the new composition (Ge et al.
  2019, R).

**Inference:** a component's assurance is conditional on its environment
assumptions. Those assumptions are properties of a *particular* composition.
Reusing a component, upgrading a neighbour or changing hardware creates a new
composition, and its assumptions must be discharged again. Where the
assumptions were written down, the new composition could at least be checked.
Where they lived "in an obscure part of a mission document", or in the
behaviour of a removed hardware interlock, it could not.

### 2.6 Failures with no faulty component

A class of failure has no faulty part to find.

- **Metastable failures** arise "even when there are no hardware failures,
  configuration errors, or software bugs". "Paradoxically, the root cause of
  these failures is often features that improve the efficiency or reliability of
  the system", and "one cannot write a unit or integration test to trigger
  them" (Bronson et al. 2021, R). In 22 incidents from 11 organisations, retry
  policy sustained "more than 50%" of them, and at least 4 of 15 major AWS
  outages in a decade were metastable (Huang et al. 2022, M).
- **System accidents.** Leveson (2004, A) argues that in Ariane 5 and the Mars
  Polar Lander "the components did not fail in terms of not satisfying their
  specified requirements". The Therac-25 investigation opens: "Most accidents
  are system accidents" (Leveson & Turner 1993). The sources disagree on
  whether Ariane 501 had a faulty component (§12).
- **Error handling.** "Almost all (92%) of the catastrophic system failures are
  the result of incorrect handling of non-fatal errors explicitly signaled in
  software", and "77% of the failures can be reproduced by a unit test" (Yuan et
  al. 2014, M). Many such failures are reachable by local checks, provided
  those checks cover the failure paths the environment will actually exercise.

Pass P3 found no study that counts what share of incidents has no faulty
component; the class is documented, not measured.

### 2.7 When compositional reasoning costs more than a monolithic check

- **Worst-case theory.** No result makes compositional or open-system checking
  easier than monolithic checking (§3.2).
- **Measured model checking.** 89% of automated two-way decompositions did worse
  than monolithic checking (§3.2).
- **Proof.** Lamport argues that decomposing "can only increase the total amount
  of work involved in proving that one specification implements another", and
  that this pays only "when the computer does a lot of it for you" (Lamport 1997,
  A; §6.3). Compositional CompCert's proofs were about twice the size of the
  whole-program ones (§2.3).
- **Completeness.** Circular rules need auxiliary assertions, and those move the
  cost into proof search (§2.1).
- **Composition checked by re-importing machinery.** The corpus found that "A
  model can always answer an obligation by importing enough machinery to state
  it, at which point its property has no content beyond the import" (§8.2).

**Inference:** compositional reasoning is cheaper than a monolithic check under
three conditions:

1. each assumption is a safety property expressed over a small, tight interface;
2. the joint state that the interfaces hide is large;
3. the interfaces are stable enough to be reused across changes and
   compositions.

Where coupling is tight, the interfaces approach the components in size, and a
monolithic check of the tightly coupled part is the cheaper instrument (§3.1,
§4.5).

### Agent lens

- **Guessing the auxiliary assertions.** Maier's "guessing auxiliary assertions"
  and Cobleigh et al.'s "analysts cannot be expected to develop these assumptions
  manually" are statements about human proof search. An agent that proposes
  assumptions and interface invariants cheaply changes that premise. Graf &
  Steffen's observation that a wrong interface guess "will never lead to wrong
  proofs" makes such guessing safe in their method. *Hypothesis for the trials.*
- **Team communication.** Lutz's finding that interface faults came mostly from
  "Communication errors between development teams" rests on human organisation.
  An agent working across a boundary has no team boundary, but it has a context
  boundary. The agent evidence (§7) shows failure growing with transitive
  dependency depth, and composition collapsing when upstream contracts are weak.
  *Documented for proof tasks; a hypothesis for interface faults.*
- **Unchanged by agents.** The theorems that fix the composition obligations are
  properties of the problems, not of who does the reasoning:
  - circular soundness conditions;
  - the incompleteness results;
  - non-composable security properties;
  - worst-case complexity.

  So are the empirical facts that boundary code is where the defects were. Agents
  change the price of discharging an obligation, not whether it exists.
  *Inference.*

## 3. Verification cost: the evidence

This section reports what has been measured or proved about the cost of
checking designs, and in which variable that cost grows. §4 states the human's
claim in the form this evidence supports. The two main technique families
behave differently and are kept apart: exhaustive state exploration (model
checking, §3.1 to §3.3) and deductive proof (§3.4 to §3.6). §3.7 reports the one
experiment on unaided human reasoning.

### 3.1 Model checking: where the exponent sits

**The worst-case theory is settled, and it places the exponent in the number of
interacting parts.** For *n* processes of *m* local states each, the global
state count is up to *mⁿ*. With *n* bits of state it is 2ⁿ (Clarke et al. 2012,
T). With an explicit state graph, LTL checking is linear in the graph and
exponential in the formula (Lichtenstein & Pnueli 1985, T). It is
PSPACE-complete in the two together (Sistla & Clarke 1985, T).

When the components are given as separate descriptions and the formula is
fixed, checking their product is still PSPACE-complete (Kozen 1977; Kupferman,
Vardi & Wolper 2000; T). Demri, Laroussinie & Schnoebelen (2006, T) treat the
number of components *k* as a parameter. Their problems are solvable in
*O(nᵏ)*, but none is fixed-parameter tractable unless the W-hierarchy
collapses. The exponent in *k* is therefore intrinsic to the problem, not an
artefact of the algorithms.

Comparing two concurrent systems is harder still. Containment is
EXPSPACE-complete and simulation EXPTIME-complete. Each is exponentially harder
than for sequential systems (Harel, Kupferman & Vardi 2002, T). Unbounded
families of processes are undecidable even for a fixed formula (Apt & Kozen
1986, T).

**Measured growth follows the theory wherever the parts interleave freely.**
Explicit FLASH cache-coherence states grow from 6,336 to 1,083,603 to 67,540,392
at 2, 3 and 4 nodes, "definitely not verifiable at 6 nodes" (Chou, Mannava &
Park 2004, R). A synthetic family grows from 144 to 2,017 global states between
four and seven processes (Graf & Steffen 1990, T, with one measured table).

**Coupling cuts both ways for a machine, and the sources say so.** Clarke, Long
& McMillan (1989, T) introduced compositional model checking. They wrote that
it "is most suitable for loosely coupled systems. When this relationship does
not hold, the interface processes may be large, and we do not get a significant
state reduction". They added: "the parallel composition of two tightly coupled
processes does not seem to generate as many states as the parallel composition
of two loosely coupled processes of comparable size—there are simply not as
many possible interleavings". The same condition governs partial-order
reduction: "When the coupling is very tight, partial-order methods yield no
reduction" (Godefroid 1996, X; the tight-coupling statement is argued
rather than measured).

**Inference:** for a machine, the state explosion comes from independent
interleavings. It is largest when parts are loosely coupled, and that is also
when compositional methods and interleaving reductions work. Tightly coupled
parts explode less, but they also resist being split.

### 3.2 Compositional model checking, evaluated

**No worst-case result makes compositional or open-system checking easier than
monolithic checking; the best is "not harder".** Assume-guarantee checking with
a branching-time guarantee is PSPACE-complete (∀CTL) or EXPSPACE-complete
(∀CTL\*). The increase is "solely due to the assumption", so the approach "can
be practical only for very small assumptions" (Kupferman & Vardi 2000, T).

The same authors note that "in many examples the assumptions do tend to be of a
very small size". That is an empirical premise resting on examples, not a
result. An LTL assumption costs doubly exponential time in its length (Vardi
1995, T).

Checking a component against every environment, rather than inside one closed
system, is EXPTIME-complete for CTL, against linear time for model checking
(Kupferman, Vardi & Wolper 2001, T). With hidden variables it is exponential in
the system as well (Kupferman & Vardi 1997, T). Only linear and universal
logics escape the penalty.

**Inference:** the compositional rules do not remove the exponent. They move it
from the product of the components onto the assumption or interface. A split
pays only when the interface is small.

**The largest independent evaluation found that splitting usually lost.**
Cobleigh, Avrunin & Clarke (2008, X) ran learning-based assume-guarantee
checking over more than 43,500 two-way decompositions, using two verifiers and
1.54 CPU-years. They found:

- "Overall, with both FLAVERS and LTSA, 89% of the decompositions are worse than
  monolithic verification."
- Assume-guarantee checking was "sufficient to allow verification of larger
  systems on only eight of the 32 subjects for FLAVERS and on none of the 30
  subjects for LTSA".
- Small assumptions were not enough. The learned assumptions were often tiny,
  yet "they often allowed behavior that did not occur in S2", so the premise
  check cost more than monolithic checking.
- The authors' own design judgement did not help: "our intuition on how to
  select decompositions was not good. Even for the subjects for which there is
  some decomposition that does save memory, in our preliminary study the
  decompositions we thought would save memory usually did not."

Other evaluations point the same way:

- Assumptions were "almost the same as |M1 × P|" in 8 of the 14 problems where
  the Cobleigh et al. learner beat the other learners (Chen et al. 2009, X).
- Assumptions of over 100 states took 351 s against NuSMV's 0.1 s (Nam & Alur
  2006, M).

The positive evaluations share three features. Their authors built the
technique. Their benchmarks were chosen because the monolithic checker
struggled, or were padded, or reported the best of *n* splits. And none shows
automated assume-guarantee checking changing the growth class. Pass P5 found no
independent replication of any measured compositional success.

**Inference:** an assumption helps only if it is both small and *tight*,
meaning it admits little behaviour the real environment does not have.
Cobleigh et al.'s assumptions were small but loose. That is a property of the
design's interfaces, and the checker cannot supply it.

**Where the growth class did change, people supplied the decomposition or the
structure.**

- **Exact or contextual interfaces supplied by the designer.** Stepwise
  minimisation without them built an intermediate of 2,916 states against a
  global state space of 2,017. With exact interfaces the largest intermediate
  grew linearly, from 20 to 32 states (Graf & Steffen 1990, T). Context
  constraints did the same for compositional reachability analysis (Cheung &
  Kramer 1996, X). Without them the prototype "fails … with a system
  containing more than six clients, due to exhaustion of swap space".
- **Human lemmas in the proof.** McMillan's compositional proofs of Tomasulo
  and FLASH are self-reported; FLASH safety took two days (McMillan 1998, 2001,
  R). The CMP method verified FLASH for all *N* in three person-days, with five
  noninterference lemmas, which its authors call the "hardest human task"
  (Chou, Mannava & Park 2004, R).
- **Replicated, loosely coupled components.** Component and interaction
  invariants checked deadlock-freedom for thousands of components, where NuSMV
  timed out from 500 philosophers. The authors call that comparison "unfair".
  Two of the three variants failed on seven of eight modules of a real robot
  controller, and cyclic topologies defeated one (Bensalem et al. 2008–2010,
  M; Bensalem et al. 2014, X).
- **Restricted structure.** Data independence (Wolper 1986, T), cutoffs under
  guard restrictions that stay exponential in template size (Emerson & Kahlon
  2000, T), and regular, bit-sliced data paths (Burch et al. 1992, M).

The practitioner record agrees:

- Gu et al. (2022, X) decomposed TLA+ specifications of Raft and measured direct
  checking at 10.3 to 288.6 times the cost of compositional checking.
- On ParallelRaft the ratio was about 3. One module "has little room for
  abstraction", so separating it "will not reduce the overall compositional
  checking cost", and it was merged back.
- Their compositional obligation, strong refinement, "is manually checked and
  guaranteed by introducing auxiliary variables".

### 3.3 Mitigations, and the structure each needs

**Each mitigation buys a constant factor on suitable structure, not a change of
growth class in general.** Pelánek (2009, M) evaluated the reduction techniques
on realistic models. His finding: "no single technique is able to achieve
reduction ratio significantly under 5%", and "in most cases the obtained
reduction ratio is between 20% and 80%" (reduced over full memory, so smaller
is better). Orthogonal techniques combine.

Each technique has its own limits:

- **Symmetry reduction.** Re-measured at realistic parameters on Ip & Dill's own
  models, the reduced space was 8% to 50% of the full space (Pelánek 2005, X).
  Ip & Dill had reported 83% to over 99% memory reduction (Ip & Dill 1996,
  M, abstract).
- **Binary decision diagrams.** A multiplier's BDD is exponential under every
  variable ordering (Bryant 1986, 1991, T). The 10²⁰-state result came from a
  regular, bit-sliced pipeline (Burch et al. 1992, M).
- **Counterexample-guided abstraction refinement.** Its industrial win began
  with a manual reduction to about 500 latches (Clarke et al. 2003, X).
- **IC3.** It left 105 hardware model-checking competition benchmarks unsolved
  (Bradley 2011, M).

**The small-scope hypothesis rests on seeded mutants.** Bounded analysers such as
Alloy check every instance up to a size bound. They rest on the hypothesis that
most defects show up in small instances. The evidence:

- For Java data structures, 89% to 99% of mutants were killed at scopes 3 to 7
  (Andoni et al. 2002, X; Marinov 2005, X).
- Answer-set programs needed scopes of 8 to 13, with sharp thresholds: 7% of
  mutants caught at scope 7 against 94% at scope 8 (Oetsch et al. 2012, X).
- Whether a scope is adequate is undecidable even for Horn programs (Oetsch et
  al. 2012, T).
- Jackson's statement that case studies confirmed the hypothesis
  "retrospectively" cites no study (Jackson 2019, A).

Pass P5 found no primary report of a real, non-seeded defect that needed a
large scope. The corpus met the hypothesis's failure mode from the other side:
"Small scopes lie, quietly", and its bounded checks passed over universes "too
small to hold one node, one leaf and one distinguished child at once"
(`formalism-findings.md`, entry 002; §8.1).

### 3.4 Deductive proof: measured growth

**Every functional form measured for human proof effort is linear or
quadratic, and every such measurement comes from one group using one prover.**

- **Effort is linear in proof size.** Across nine seL4-related projects,
  "Total Effort = 9.98 + 3.35*Final Size" in person-weeks and thousands of lines
  of proof, with R² = 0.914. Across 24 individual contributions R² = 0.93
  (Staples et al. 2014, M). The authors report that this "was surprising to the
  verification experts involved in the project", and name the limit
  themselves: "Our use of projects from a single context (L4.verified) aids
  internal validity, but limits external validity".
- **Specification size is linear in code size.** Over 31 seL4 API calls the
  correlation was R 0.95 (Staples et al. 2013, M).
- **Proof size is quadratic in the size of the statement being proved.**
  Matichuk et al. (2015, M) measured 15,018 lemmas and about 215,000 lines of
  Isabelle proof from seL4 and the two largest software developments in the
  Archive of Formal Proofs. They "performed linear, cubic and exponential
  regressions". "Linear and exponential regressions were less compelling than
  quadratic, with extremely low R2 values and clearly not fitting the data."
  Cubic gave "a marginal increase in R2, but with an extremely small leading
  coefficient".
  - The quadratic R² ranged from 0.154 to 0.845 on raw statement size, and from
    0.73 to 0.937 on an idealised size.
  - The idealised size uses information from the finished proof.
  - The relationship "is not yet necessarily predictive": the coefficients
    differ between developments.

**The quadratic has a stated structural cause, and it is a design property.**
The seL4 leader predicted it before the study: "for microkernel refinement
proofs, proof size scales roughly quadratically with code size". The reason
given was: "Microkernel code is highly non-modular by nature, and so verification
is dominated by proving invariants. Each invariant needs to be preserved by each
feature, which in turn relies on and modifies data structures used by other
features" (Matichuk et al. 2015, reporting the seL4 leader; A for the
code-size form, which "was not measured").

The seL4 paper gives the proportions:

- "Around 80 % of the properties we show relate to preserving invariants."
- "80 % of the effort in the first refinement went into establishing
  invariants, only 20 % into the actual correspondence proof."
- "Invariants are expensive because they need to be proved not only locally for
  the functions that directly manipulate the scheduler queue, but for the whole
  kernel … This proof can be easy or hard, depending on how modularly the global
  variable is used" (Klein et al. 2009, R).

A later process report puts design-level invariant verification at "roughly
60 – 70% of time and effort" (Andronick et al. 2012, R).

Lamport stated the same form as two "empirical laws", without data (Lamport
1997, A):

1. "the length of a proof is proportional to the product of the length of the
   low-level specification and the length of the invariant";
2. "the length of the invariant is proportional to the length of the low-level
   specification".

**Inference:** the quadratic is a cross product. Its terms are the invariants
and the operations that can disturb the state those invariants constrain. A
design that confines each invariant to the operations of the component owning
its state shrinks the cross terms. A design whose invariants span components
turns those cross terms into composition obligations. The measured quadratic
is evidence about *non-modular* code. How proof size grows under well-localised
invariants has not been measured.

**Where proof effort ran away, it was a project outcome, not a measured
curve.** Klein's survey of OS verification recorded:

- PSOS: 17 layers and 0% of implementation proofs;
- VFiasco and Robin: neither "did manage to verify significant portions of the
  implementation";
- UCLA Secure Unix completed about 90% of its specifications and about 20% of
  its code proofs in about five person-years. Its report said "Data structures
  tended to be highly intermingled and not modular" (Walker, Kemmerer & Popek
  1980, as relayed by Klein 2009; R, secondary).

**Hyper-V.** The VCC verification of the Hyper-V hypervisor (100,000 lines of
C) had "fourteen verification engineers" at work in June 2009 (Cohen et al.
2009, R). The authors noted that "verification times of over a minute start
having an impact on the productivity of the verification engineer". Its end is
known only second-hand, and the accounts disagree:

- it "ultimately abandoned this proof in favour of demonstrating some of the
  relevant techniques on a small, idealised baby-hypervisor" (Klein et al.
  2014);
- "only 20% of the code is verified" (Gu et al. 2016);
- 30,000 of 100,000 lines of C were verified (Huang et al. 2023/2026, M, a
  literature survey of deployed verified systems).

**AAMP5 and AAMP-FV.** The AAMP5 microcode verification cost "more than 300
hours per instruction". In its successor AAMP-FV, "54 were proven correct" of 80
instructions, and "as more complex instructions were attempted, proof
techniques first developed on the AAMP5 project broke down" (Miller et al., as
relayed by Woodcock et al. 2009; R, secondary).

### 3.5 Proof maintenance and brittleness

**The cost of a change tracks how far it cuts across invariants, not its size.**

- **Local changes.** In seL4, "The best case are local, low-level code changes …
  the effort for re-verification was always low and roughly proportional to the
  size of the change" (Klein et al. 2009, R). A process report says "often a
  factor of roughly 3–5" (Andronick et al. 2012, R).
- **A cross-cutting feature.** One "cost several pms to design and implement,
  and resulted in 1.5–2 py to re-verify", about "32 % of the time previously
  invested in verification". "These invariants have to be preserved over the
  whole kernel API, not just the new features."
- **Reply capabilities.** "Even though the code size of this change was small
  (less than 5 % of the total code base), the comparative amount of conceptual
  cross-cutting was huge. It took about 1 py or 17 % of the original proof
  effort to re-verify" (Klein et al. 2009, R).
- **Long-run effect.** Maintenance "becomes the dominant activity" (Bourke et
  al. 2012, R). The designers wrote that verification "creates a powerful
  disincentive to changing the kernel" (Elphinstone & Heiser 2013, R).

**A proof decomposition shaped around invariants contained changes; one shaped
around the first plan did not.** Woos et al. (2016, R) verified Raft in "530
lines of code and 50,000 lines of proof". At first, "most of our verification
effort was devoted to reworking proofs in response to small changes", and
"changing the plan … meant updating nearly every line". After restructuring the
proof with interface lemmas and a planned decomposition, "Updating the
decomposition (and thus fixing the 85 internal invariants all at once) required
about 3 hours". The authors call this "admittedly somewhat of a best case".

**SMT-backed proofs are unstable under changes that do not change meaning.**

- **Mariposa.** Of 17,043 queries from six projects, the latest solver version
  is unstable on 2.6%, up to 5.0% per project. "simply renaming a source-level
  variable may cause a verified procedure to take orders of magnitude longer to
  verify, or even to fail to verify at all" (Zhou et al. 2023, M). Two small
  solver commits accounted for 40% and 27% of the new instability. Restricting
  queries to a decidable logic "may" improve stability, one project suggests.
- **AWS authorization.** "proof brittleness became a significant challenge".
  The fix was information hiding in the proof: "making functions opaque, which
  hides their definitions". One module's proof text grew from 300 to 1,100
  lines, and brittle verification conditions fell "from 41 to 4" (Chakarov et
  al. 2025, R).
- **s2n.** Where the specification mirrored the C code's function structure,
  "changes to the code in function bodies often requires no corresponding
  specification or proof script change". Only interface changes forced proof
  updates (Chudnov et al. 2018, R).

**Inference:** the proof-level versions of information hiding keep proof cost
proportional to the change. Those are opaque definitions, interface lemmas and
specifications that follow the code's structure. A change that alters an
interface or an invariant is priced by its reach. The measured quadratic of
§3.4 therefore governs change cost as well as initial cost.

### 3.6 Smaller code is not a smaller proof

The leaf asked for this to be tested rather than assumed. The record contradicts
it directly:

- **seL4.** 8,700 lines of C cost about 20 person-years in total, about 11 of
  them seL4-specific proof (Klein et al. 2009, 2014, R). The reply-capability
  change cited above touched under 5% of the code and cost 17% of the proof.
- **Two properties of one kernel.** Integrity, proved against the abstract
  specification, took "merely 7.4 pm, an order of magnitude less than what we
  estimate it would have required if done directly on the source code level".
  Confidentiality took 40.7 person-months, of which 18.5 went into making the
  abstract specification deterministic (Klein et al. 2014, R). Proof cost
  followed the property, not the code. Confidentiality relates pairs of runs,
  and such properties are not generally preserved by refinement (§2.3). That
  is why the specification had to change first.
- **AFP.** Statements an order of magnitude smaller than seL4's had proof sizes
  comparable to seL4's larger sub-projects (Matichuk et al. 2015, M).
- **Proportions.** The ratios reported by this survey's sources run from about
  2 lines of proof per line of code, in DaisyNFS's sequential layer, to about 94
  in Verdi's Raft: "530 lines of code and 50,000 lines of proof" (Woos et al.
  2016, R). Within one file system, the transaction layer that concentrated
  crash safety and concurrency ran at 20×, while the rest ran at about 2×
  (Chajed et al. 2022, R).

Proof size follows the statement being proved and the invariants that
statement must preserve (§3.4). Code size is a weak proxy. Its linear relation
to specification size holds within one project and one style (Staples et al.
2013).

### 3.7 The human analog: coupled parameter design

The human's claim concerns reasoning effort, not only machine time. One
experimental line measures unaided human effort directly. It has now been read
at its primary source.

The combined `decomposition-moves` survey carried it as "slides only" and
unverified. Pass P5 read Nicholas W. Hirschi's 2000 MIT S.M. thesis in full
(Hirschi 2000, X). The thesis holds the experiment behind Hirschi & Frey (2002),
and its equations were checked against page images.

- **Task.** Twelve MIT-community subjects, without pen, paper or calculator,
  moved slider inputs to bring every output of an *n*×*n* linear system into a
  target band, for *n* from 2 to 5.
- **Result.** Fully coupled completion time fitted *y* = 0.081*e*^1.213*n*. In
  Hirschi's words: "the exponential model, which had an adjusted R-square value
  of 0.994, fit the experimental results extremely well. The polynomial model
  fit fairly well … with an adjusted R-square value of 0.945, but was
  significantly inferior in fit to the exponential model." Uncoupled
  (diagonal) tasks grew linearly. Time per move was roughly constant, so the
  growth was in the number of moves.
- **Limits.**
  - The fit rests on about four per-*n* means, and the top cells are censored
    because some subjects "gave up in frustration".
  - The degree of coupling was "significant but secondary". The variable is the
    size of the fully coupled block, not coupling as such.
  - The 2002 article's body was not read. Its abstract ("rises geometrically as
    problem size rises from 2×2 to 5×5") agrees with the thesis.
- **Replications.** With 30 subjects, over *n* = 2 to 4, time grew by a factor
  of 2.85 per added coupled variable, with a 95% interval of 2.56 to 3.18
  (Grogan & de Weck 2016, X). A 34-practitioner study matched those times but
  fitted no form (Wöhr et al. 2023, X).

**What this supports:** unaided human time on a fully coupled *n*×*n*
parameter-design task grew about threefold per added variable over *n* = 2 to 5.
It does not support "effort scales exponentially with coupling" in general. No
source links this human variable to the machine variable in §3.1. The shapes
match, the size of the block that must be reasoned about jointly, but that is a
structural resemblance only.

### Agent lens

- **Machine-side costs.** State-space explosion and the complexity results of
  §3.1 and §3.2 are properties of the problem, not of who does the reasoning.
  Agents do not change them. *Inference.* What agents can change is who supplies
  the interfaces and lemmas that, in §3.2, were the only route to a better growth
  class. Every such success in the record was designer-supplied. The founders'
  premises were explicit:
  - "most of the intellectual work still has to be done by the user";
  - abstraction is "a manual process, requiring considerable creativity and
    insight";
  - noninterference lemmas are the "hardest human task".

  These come from Berezin, Campos & Clarke 1998, Clarke et al. 2003 and Chou,
  Mannava & Park 2004.

  Whether an agent can supply tight interface assumptions is untested.
  *Hypothesis for the trials* (§10, T1).
- **Proof labour.** The linear effort-to-proof-size law of §3.4 measures human
  proof engineers. Its constant and slope need not hold for agents. The agent
  evidence shows proof *length* predicting failure (§7.1), which is a different
  relation from a human's roughly constant cost per line. *Documented that the
  relation differs; its form for agents is unmeasured.*
- **Change cost.** The cost-of-change record of §3.5 is a statement about human
  re-proof effort: seL4's "powerful disincentive to changing the kernel". Agents
  that repair proofs cheaply would lower it. The first evidence is mixed (§7.5).
  What agents cannot change is *which* obligations a change re-opens. That is
  fixed by where the invariants sit. *Inference.*
- **Coupled reasoning.** The human analog of §3.7 measured unaided people. It has
  no agent counterpart. Whether an agent's reasoning time on a coupled block grows
  like a person's, like a model checker's, or otherwise is open (§4.4, item 5).

## 4. The verification-cost claim, in its supported form

The human observed that verification cost "seems to grow exponentially with
model complexity". The brief asks for that observation to be examined, not
assumed. It also asks that smaller code not be taken to mean a smaller proof.
"Model complexity" has no single measure, and the cost behaves differently by
technique, so the claim is examined in parts. Each part is graded by the
evidence behind it.

### 4.1 The claim in parts

| # | Part | Verdict | Evidence | Scope |
|---|---|---|---|---|
| C1 | Exhaustive state exploration grows exponentially with the number of interacting components or state variables | **Supported** as a worst case and as the observed trend where parts interleave freely | T: *mⁿ* counting; PSPACE-completeness even for a fixed formula; no fixed-parameter tractability in the number of components (Demri et al. 2006). M/R: FLASH 6,336 → 67,540,392 states from 2 to 4 nodes | Model checking of concurrent or reactive models. The variable is interacting instances, state variables, data domains and depth, not specification length (§6.2) |
| C2 | Splitting the check into components removes the exponent | **Not supported in general.** It holds only when each interface is small *and* tight | T: assume-guarantee and open-system checking are never easier in the worst case, and the cost moves onto the assumption. X: 89% of 43,500 two-way splits did worse than monolithic checking (Cobleigh et al. 2008). Where the growth class changed, designers supplied exact interfaces or lemmas, or the structure was restricted (§3.2) | Automated and manual compositional model checking |
| C3 | Human effort on deductive proof grows exponentially with the size of the specification, code or model | **Not supported.** The measured forms are linear and quadratic | M: effort linear in proof lines (R² 0.914). Proof lines quadratic in statement size over 15,018 lemmas, with the exponential fit tested and rejected (Matichuk et al. 2015). The only exponential measured was one Coq tactic's machine time, removed by a new primitive (Gross et al. 2023/2024). Every exponential claim about human proof effort is an assertion without data | Interactive proof in Isabelle by one group. The quadratic is unreplicated on other provers |
| C4 | Automated (SMT-backed) proof cost grows smoothly with size | **Contradicted in form.** Cost is erratic and not monotone | M: 2.6% to 5.0% of queries unstable under renaming or shuffling (Zhou et al. 2023). R: "most code or environment changes broke at least one proof" at AWS (Chakarov et al. 2025). R: a VCC verification over a minute harms productivity (Cohen et al. 2009) | Dafny, F\*, Verus, VCC and similar |
| C5 | Unaided human reasoning grows exponentially with the size of a coupled block | **Supported in a narrow range** | X: about 3× per added variable for fully coupled *n*×*n* tasks, *n* = 2 to 5, 12 subjects (Hirschi 2000). A replication found 2.85× per added variable over *n* = 2 to 4 with 30 subjects (Grogan & de Weck 2016) | Parameter-design tasks without aids. Four data points, censored at the top. Not software, not proof |
| C6 | The cost of *changing* a verified design grows with the change's size | **Contradicted.** It grows with the change's reach over invariants | R: local changes cost roughly 3 to 5 times the code change. A change touching under 5% of the code cost 17% of the original proof effort (Klein et al. 2009; Andronick et al. 2012) | seL4. Raft, s2n and AWS reports agree qualitatively (§3.5) |
| C7 | Smaller code yields a smaller proof | **Contradicted** | R/M: §3.6. Integrity and confidentiality of one kernel differed by more than 5×. AFP statements ten times smaller than seL4's had comparable proof sizes | Across the verified-systems literature surveyed |
| C8 | Agent success at specification and proof falls with size and dependency depth | **Documented, with confounds** | M: success falls with proof length and task size on real systems. Transitive dependency depth predicts failure, and direct dependency count does not. X: imposed decomposition helps some set-ups (§7) | 2023–2026 benchmarks, mostly evaluated by the tools' own authors |

### 4.2 The supported form

**Inference:** verification cost grows with the extent of state and behaviour
that must be reasoned about *jointly*. The growth law depends on who or what
does the reasoning.

- **For a model checker,** the joint extent is the set of interleaving
  components and their variables. Growth in that set is exponential in the
  worst case. Compositional methods move the exponent onto the interfaces
  rather than remove it.
- **For interactive proof,** the joint extent is the set of invariants crossed
  with the operations that can disturb their state. The one large measurement
  finds proof size quadratic in statement size, which is a cross product, not an
  exponential. On seL4 it reflects code that is "highly non-modular by nature".
- **For SMT automation,** cost also depends on how much context each query
  carries, and it can jump under changes that do not alter meaning.
- **For an unaided person,** one experiment and its replication show roughly
  threefold growth per variable of a fully coupled block.

In none of these is the variable code size or specification length. A 30-line
specification can out-explode an 1,800-line one (§6.2). A 5% code change can
cost 17% of a proof (§3.5).

So the human's observation is right in the setting where it is most often met.
Model checking a design whose parts interleave shows exponential cost.
Stated as a general law of verification cost, it is not established. For proof
it is contradicted by the only measurement that tested it.

### 4.3 Counterexamples to the exponential form

- **Symbolic methods on regular structure.** BDDs verified a bit-sliced pipeline
  of about 10²⁰ states with transition-relation size "asymptotically linear" in
  register width (Burch et al. 1992). The same technique is exponential for
  multipliers under every variable ordering (Bryant 1991).
- **Designs whose interfaces bound the reasoning.** Hyperkernel's finite
  interface kept verification time flat when resource parameters were scaled
  100× (Nelson et al. 2017). D-Finder checked deadlock-freedom for thousands of
  loosely coupled components (Bensalem et al. 2014).
- **Small scopes.** 89% to 99% of seeded mutants were caught at scopes 3 to 7
  (Andoni et al. 2002), although answer-set programs needed 8 to 13 (Oetsch et
  al. 2012).
- **Tight coupling.** Tightly coupled processes generate fewer interleavings,
  so their joint state space is smaller than that of loosely coupled ones
  (Clarke, Long & McMillan 1989). Coupling that is bad for human reasoning
  (§3.7) is not always bad for a model checker.
- **Decomposition can increase total work.** Lamport's argument, that a
  decomposition theorem "can only increase the total amount of work", concerns
  proof. It is qualified by his own exception, "when the computer does a lot of
  it for you". In the measured decompositions of design models (§6.3), the
  computer did.

### 4.4 What remains unknown

1. **No controlled study varies a design's structure and measures human
   verification effort.** Passes P4 and P6 both record this silence. Every
   design-level comparison is a before-and-after within one project or a
   comparison across projects.
2. **The quadratic has not been replicated** on another prover, on SMT-based
   tools or by another group. A Mizar check found "no clear relationships"
   between statement size and dependencies (Aspinall & Kaliszyk 2016).
3. **How proof size grows when invariants are well localised** has not been
   measured. The quadratic's explanation predicts smaller cross terms, and no
   study tests it.
4. **Whether the human variable of §3.7 and the machine variable of §3.1 are
   the same** is untested. The shapes match structurally, and no source links
   them. The human data stop at *n* = 5.
5. **Whether LLM agents follow either law** is open. Agent success falls with
   size and dependency depth (C8). Whether agent cost grows exponentially,
   quadratically or otherwise with the joint extent has not been measured
   (§7.1, §7.6).

### 4.5 What the method and the evaluation should take from this

These are inferences for the downstream consumers, not source claims.

- **Measure the joint extent, not the size.** A candidate split is judged by
  what it leaves to be reasoned about together:
  - the assumptions each side makes of the other;
  - any invariant that spans the boundary;
  - the interleavings a checker must still explore.
  A split reduces cost only if these are much smaller than the internal
  reasoning it separates.
- **Split along loose coupling; keep tight coupling together.** Where parts
  interleave independently, a small and tight interface makes compositional
  checking pay. Where parts synchronise on nearly every step, the interface
  would be as large as the parts. The evidence then favours one component and
  one joint check (Clarke, Long & McMillan 1989; Cobleigh et al. 2008; Gu et al.
  2022's merged module).
- **Localise invariants with their state's owner.** This is the lever the proof
  evidence points to. It governs both initial cost (§3.4) and the cost of change
  (§3.5).
- **Treat state-space growth, not model length, as the design signal.** Intel
  engineers accepted only optimisations "that did not appreciably expand the
  state space" (§6.2).

## 5. Design choices that change verification cost

This section answers two questions. Which choices about decomposition,
representation, state ownership or coordination make a model smaller or a proof
modular? And which only move the obligation into the composition? The strategy
catalogue will need each choice's resulting contract and composition
obligations. §5.5 is the table the leaf requires.

**One classification runs through the whole section.** A design choice can do
one of three things to a verification obligation:

- **Remove** it from the verified scope, by restricting the design so that the
  obligation cannot arise.
- **Move** it to another place. That place can be a library proved once, a
  lower layer, a trusted runtime, a stated assumption, a paper argument, the
  type system or a human expert.
- **Drop** it: the property is no longer proved at all.

Removals usually carry a stated price. Moves are the common case. Drops are
often left implicit. Pass P6 classified its 54 sources this way. The
classification is this survey's reading, and one source, Hellerstein & Alvaro
(2020), uses the word "moves" itself.

### 5.1 Choices that remove an obligation, and their price

- **Take concurrency out of the verified scope.** This is the most common
  cost-cutting choice. seL4 uses an event-based kernel "with a single kernel
  stack, and a mostly atomic application programming interface", and "the proof
  … decomposes along function boundaries" (Klein et al. 2009, R). Hyperkernel,
  FSCQ, Vigor and Yggdrasil made single-threaded or uniprocessor choices of the
  same kind.

  The cost comes back when concurrency is needed. seL4's designers estimate
  that verifying fine-grained locking "will far exceed the cost already paid for
  verifying the singlecore version" (Peters et al. 2015, X for performance; the
  verification cost is an estimate). The multicore design "retains the existing
  uniprocessor proof with only small modifications", but "the formal guarantees
  no longer cover the entire kernel" (Elphinstone & Heiser 2013, R).
- **Make interfaces finite.** Hyperkernel changed POSIX so that each trap
  handler is free of unbounded loops. For example, "`dup(oldfd, newfd)` … requires
  user space to choose a new FD number". Verification time then did not grow
  when parameters were scaled 100× (Nelson et al. 2017, R).

  The price was:

  - loops pushed to user space;
  - "the verifier does not guarantee that the free list contains all the free
    pages, or that the scheduler is free of starvation" (dropped);
  - "hypercalls incurs a 5× overhead compared to syscall";
  - several POSIX calls excluded.

  "At present, there is no general recipe for developing interfaces or
  encodings that are amenable to effective SMT solving." The paper also warns
  that "naïvely applying the Hyperkernel approach to verifying an existing kernel
  is unlikely to scale".
- **Make operations commute, confluent or monotone.** This removes a
  coordination obligation, by theorem. A system can run coordination-free,
  available and convergent "if and only if T is I-confluent with respect to I"
  (Bailis et al. 2014, T). A program has "a consistent, coordination-free
  distributed implementation if and only if it is monotonic" (Hellerstein &
  Alvaro 2020, A, restating the CALM theorem). What remains:

  - writing every invariant down;
  - coordinating the non-confluent residue. "Two of TPC-C's invariants are not
    I-confluent … and therefore do require coordination";
  - compensation code for what monotone design moves "off the critical path".
- **Separate protocols so that they compose.** "If two protocols have disjoint
  encryption, then the first protocol is independent of the second" (Guttman &
  Thayer 2000, T). This is the cleanest genuine removal pass P6 found. It leaves
  a syntactic side condition checked at composition. One protocol failed the
  condition and was redesigned.
- **Discharge framing and aliasing by a type discipline.** Converting one
  verified key-value store to linear types gave "28% fewer lines of proofs and
  30% shorter verification time overall". In the converted components, proof
  text fell 56% (Li et al. 2022, X, one system with some refactoring mixed in).
  Across tools, equivalent list programs took other frameworks "3–28×" and
  "24–61×" longer than Verus. Dafny's time "grows dramatically as memory
  modifications increase", while Verus "remains linear" (Lattuada et al. 2024,
  X). Prusti "solves the frame problem without imposing substantial overhead on
  programmers" by reusing Rust's types (Astrauskas et al. 2019, M).

  What remains is the soundness of the type system (RustBelt, Jung et al. 2018,
  T) and the `unsafe` or foreign code that each library must separately justify.
  Linear types suit tree-shaped data and are "less suited to DAGs": 9% of the
  converted system kept heap reasoning. Hyperkernel found that "Rust's
  ownership model posed difficulties" for a single-threaded kernel with many
  entry points.
- **Write the specification by preserving the old implementation's structure.**
  Regression verification proves a new version equivalent to the old, function
  by function, treating already-proved callees as uninterpreted (Godlin &
  Strichman 2009, R). This removes the need for a functional specification. The
  guarantee is weaker: "we prove that it is 'as correct' as the previous
  version". The method
  "works well for recursive functions as long as they are in sync, and typically
  fails otherwise" (Sayedoff & Strichman 2022, T). §5.4 returns to this for
  replacement.

### 5.2 Choices that move an obligation, and where it goes

**To a library or layer proved once, where the cost concentrates.**

- **DaisyNFS** "isolates crash safety and concurrency reasoning to a transaction
  system … so that the rest of the file system can be verified with sequential
  reasoning". The proof-to-code ratio is "20×" for the transaction system and
  about "2×" for the rest. Liveness and deadlock-freedom of transactions are
  not proved (Chajed et al. 2022, R).
- **Vigor** keeps "Any state that persists across packet receives" in libVig
  data structures, whose contracts are written and proved once by experts. The
  stateless code is then checked by exhaustive symbolic execution. "We verify
  libVig once, and the proof carries over to any NF that uses the library"
  (Zaostrovnykh et al. 2017, 2019, R).

  Two costs remain. The library's primitives must be "at the same level of
  abstraction" as the specification vocabulary, because "current verification
  tools cannot close non-trivial conceptual gaps … without assistance from a human
  verification expert". And the symbolic models must be faithful.
- **Verdi** separates fault tolerance from the application with verified system
  transformers, "without any additional proof burden" for the application
  (Wilcox et al. 2015, R). The transformer carried the cost. Its first proof "of
  about 5000 lines … assumed several nontrivial invariants of the Raft protocol",
  and discharging them took "about 45000 additional lines" (Woos et al. 2016, R).
  Once paid, the transformer is reusable.
- **Cogent** is a restricted language (total, no loops, linear types), so "The
  verification of two major file system operations never had to deal with proof
  obligations arising from possible aliasing of pointers" (O'Connor et al. 2016,
  T/R). Iteration and shared structures go to C abstract data types that "need to
  be verified separately", and not all were (Amani et al. 2016, R).
- **Convergence of replicated data types** is proved once, with "The network …
  the only part of our proof in which we make any axiomatic assumptions". Each
  data type then proves only that its concurrent operations commute (Gomes et al.
  2017, T).

**To layer interfaces and their upkeep.**

- **CertiKOS** decomposes the kernel into thin certified layers, each with one
  abstract-state view. "Without using layers, we may have to consider arbitrary
  module interaction or dependencies: an invariant held in one function can be
  easily broken when it calls a function defined in another module" (Gu et al.
  2015, R). The cost moved into intermediate specifications and into upkeep:
  "many invariant proofs get duplicated across the layers whenever there is a
  minor change to the entire set of invariants" (Gu et al. 2016, R).
- **The PikeOS verification** was a function-modular VCC verification of an
  existing kernel. It named the result: "the bottleneck of verification is how
  to find the right auxiliary specifications and specifications of interfaces
  between modules" (Baumann et al. 2012, R).

**To assumptions, paper arguments or configuration.**

- **IronFleet** enforces a reduction-enabling obligation in Dafny, but "A
  machine-checked proof that this obligation enables reduction is future work;
  instead, we sketch an informal argument" (Hawblitzel et al. 2015, R).
- **CertiKOS** states per-layer environment assumptions, such as a fair
  interleaving, and discharges them "in a separate paper" (Gu et al. 2016, R).
- **Gotsman et al.'s consistency rule** is modular per operation, but "our tool
  assumes that the condition (7) of operation commutativity is fulfilled"
  (Gotsman et al. 2016, T).

**To a single separation mechanism.** Partitioning lets each partition be
"developed and certified to the level appropriate to its criticality". The
cost is that it "elevates its criticality to at least that of the most critical
function supported" (Rushby 1999, A). The obligation moves wholly into the
kernel or partitioning mechanism, which must be verified once to the highest
level. seL4 used as a separation kernel held against the HACMS red team
(§2.4). Its proof did not cover timing channels "through state of which the
kernel is unaware" (§2.3).

**To human expertise or manual transformation.**

- **Decidable fragments.** Ivy restricts models to decidable fragments and
  "permits visible failures at the cost of more manual work from the users"
  (Padon et al. 2016, R). A later paper structures proofs into modules so that
  each verification condition is decidable "even when the global verification
  condition does not lie in any single decidable fragment" (Taube et al. 2018,
  R).
- **The same group's judgement moved.** In 2016 they found the restrictions
  "not an impediment to proving safety of parameterized distributed protocols"
  (Padon et al. 2016). In 2018 they wrote: "the restrictions imposed for
  decidability are a major limitation. In particular, these restrictions are the
  reason our previous works only verified protocol designs rather than their
  executable implementations" (Taube et al. 2018).

**Outside the system, to an already-trusted component.**

- **seL4 allocation policy.** Moving it to user level means "we only need to
  prove that the mechanism works". But "moving it into userland does not change
  the fact that the memory-allocation module is part of the trusted computing
  base" (Klein et al. 2009, R).
- **The corpus's case.** It deleted about 4,000 lines of transaction machinery
  by making the version-control system's guarantees a stated environment
  requirement (§8.3).

### 5.3 What makes a proof modular: the proof-level choices

The same distinction applies inside the verification artifact.

- **Information hiding in proofs.**
  - Making Dafny functions opaque, so that callers do not see their bodies, cut
    one project's brittle verification conditions "from 41 to 4" (Chakarov et
    al. 2025, R).
  - Verus's "emphasis on concise SMT queries" is the main cause of its 3× to 61×
    advantage (Lattuada et al. 2024, X).
  - Raft's re-verification became tractable once proofs went through "interface
    lemmas" (Woos et al. 2016, R).
- **Proofs that follow the code's structure.** s2n's specification "matches the
  structure of the C code", and "changes to the code in function bodies often
  requires no corresponding specification or proof script change" (Chudnov et al.
  2018, R). "In one year of code changes only three manual updates to the proof
  were required", because proofs "generally need to be changed only in the event
  of interface modifications".
- **Proving properties on the abstract specification.** seL4's integrity proof
  targeted the abstract specification, "an order of magnitude less than what we
  estimate it would have required if done directly on the source code level"
  (Klein et al. 2014, R). The refinement proof carries it down. The layering was
  paid for once and reused for each property proved above it.

### 5.4 Replacing a component behind a preserved interface

The root brief carries a hypothesis: as coding and testing become nearly free,
replacing a component from its contract may beat modifying it. It asks what an
existing implementation does and does not let a replacement preserve.
`existing-system-recomposition` owns that evidence. This section records only
the compositional-reasoning part: what it costs to establish that a
replacement is equivalent.

- **Equivalence is modular exactly as far as structure is preserved.** Regression
  verification and relational verification build a product of the old and new
  programs, and prove it function by function when call structure matches. That
  is fast when "they are in sync", and it "typically fails otherwise" (Sayedoff &
  Strichman 2022, T). "Syntactically constructed alignments only work in simple
  cases where the loops … execute for the same number of iterations"; otherwise
  checking requires "completely summarizing the loops" (Churchill et al. 2019,
  X/A).
- **A preserved interface keeps proofs alive through body changes.** s2n's proofs
  broke only when an interface changed (§5.3). AWS's verified authorization
  engine was built to be "behaviorally equivalent to the original engine". The
  effort "split evenly between i) specification, proofs, and implementation; ii)
  compilation; and iii) testing and validation" (Chakarov et al. 2025, R). Only
  one third was the verified build itself.
- **Equivalence is only as wide as the stated contract.** The corpus's
  `simplify-project` rule applies directly: "no runtime logic changed" is not
  equivalence when help text, paths and packaging are part of the contract
  (§8.5).

**Inference, and hypotheses for the trials.** If producing a replacement becomes
nearly free, what remains is discharging the equivalence obligation. That is
cheap when the replacement keeps the component's interface and inner call
structure, and expensive when it does not. So:

- A rewrite *behind a preserved interface* keeps its equivalence obligation
  local.
- A rewrite *of the structure* re-opens the joint obligation that relational
  verification must then solve whole.
- A whole-system replacement re-opens every composition obligation in §2.

Whether agents change the relational-verification side is untested (§7).

### 5.5 The design-choice table

The columns follow the leaf's requirement:

- the choice;
- its effect on local specification and verification;
- the composition obligations it leaves, and where they go;
- evidence strength.

**R/M/D** marks whether the choice removes, moves or drops an obligation;
several do more than one. Evidence letters are as in *Scope and confidence*. A
choice resting on one first-hand report is weak evidence however clear the
report.

| # | Design choice | Effect on local specification and verification | Composition obligations left, and where they go | R/M/D | Evidence |
|---|---|---|---|---|---|
| D1 | Localise each invariant with the component that owns its state; use shared state modularly | Invariant proofs involve only the owner's operations. Local changes re-verify at roughly 3–5× the code change | Invariants spanning owners become composition obligations. Cross-cutting features re-verify across the whole interface: <5% of code cost 17% of the proof | R | R: Klein et al. 2009; Andronick et al. 2012. M: Matichuk et al. 2015. A: Lamport 1997. Moderate, and all from one lineage |
| D2 | Ownership or linear types for unaliased state | Framing and aliasing discharged by the type checker. −28% proof lines and −30% verification time on one system; linear rather than super-linear solver time | Soundness of the type system; `unsafe` or foreign libraries each owe a proof; shared and DAG structures keep heap reasoning (9% in one system) | M | X: Li et al. 2022; Lattuada et al. 2024. T: Jung et al. 2018. M: Astrauskas et al. 2019. Moderate to strong |
| D3 | Take concurrency out of the verified scope (event-based kernel, single thread, big lock) | Sequential proof that decomposes along function boundaries | Interrupt latency; multicore guarantees shrink; fine-grained locking estimated to "far exceed" the original proof | R, then D later | R: Klein et al. 2009; Elphinstone & Heiser 2013. X: Peters et al. 2015 (performance only). Moderate |
| D4 | Confine crash safety and concurrency to one transaction layer | The rest is verified sequentially at about 2× proof:code | The transaction layer at 20×; transaction liveness and deadlock-freedom not proved | M, D | R: Chajed et al. 2022. Weak (one system) |
| D5 | Keep all persistent state in a verified library; check stateless logic exhaustively | Per-component verification becomes push-button; semantics-preserving path reductions halve time | Library contracts written and proved once by experts; library vocabulary must match the specification's; faithfulness of the symbolic models | M | R (+small X): Zaostrovnykh et al. 2017, 2019. Weak to moderate |
| D6 | Finite interfaces: bounded work per call, caller chooses resources | SMT verification per handler; time flat under 100× parameter scaling | Loops moved to user space; completeness and starvation dropped; 5× call overhead; larger trusted initialisation; excluded calls | R, M, D | R: Nelson et al. 2017, 2019. Weak to moderate |
| D7 | Two-sided interfaces (assume/guarantee) with safety-property assumptions | Components verifiable in isolation; circular reasoning sound | Discharging each assumption against the other side's guarantee; liveness not assumable circularly; auxiliary assertions for completeness, best stated on interface variables | M | T: Abadi & Lamport 1993, 1995; McMillan 1999; Maier 2003; Namjoshi & Trefler 2010. Strong as theory; used mainly on toy examples |
| D8 | Rely-guarantee for shared-state concurrency | Per-thread proof | Rely conditions are "global" and "hard to define"; completeness needs ghost state that can defeat compositionality; progress thinly treated | M | T/A: Jones et al. 2015; Vafeiadis & Parkinson 2007; Feng et al. 2007. Moderate |
| D9 | Small, *tight* interfaces for compositional model checking | Can change the growth class; intermediate state linear in size when interfaces are exact | Interfaces must be designer-supplied and tight; loose assumptions make premise checks exceed monolithic ones; automated splits lose 89% of the time | M | T: Kupferman & Vardi 2000. X: Cobleigh et al. 2008; Graf & Steffen 1990; Cheung & Kramer 1996. Strong |
| D10 | Keep tightly coupled parts together; check them jointly | A monolithic check of the coupled part is often cheaper than any split | The joint check itself; the part's external interface | (avoids a move) | T/A: Clarke et al. 1989. X: Cobleigh et al. 2008. X: Gu et al. 2022 (module merged back). Moderate |
| D11 | Thin layers, one state view per layer | "decomposes an otherwise prohibitive verification task into many simple and easily automatable ones" | Intermediate specifications; invariant proofs duplicated across layers on each change; environment assumptions discharged separately | M | R: Gu et al. 2015, 2016. Weak to moderate |
| D12 | Protocol layer above implementation layer, with a reduction obligation | Protocol verified abstractly; implementation proved to refine it | Reduction argument paper-only; performance within 2.4× of baseline | M | R: Hawblitzel et al. 2015. Weak |
| D13 | Separate fault tolerance from application behaviour (verified transformers) | Application verified under an idealised network "without any additional proof burden" | Transformer proof (Raft: 5,000 lines assuming invariants, then +45,000); trusted shim; network-semantics assumption | M | R: Wilcox et al. 2015; Woos et al. 2016. Moderate |
| D14 | Restrict each module's verification conditions to a decidable fragment | Decidable checks with displayable counterexamples | Manual modelling transforms and module structure; human-guided invariants; trusted libraries and unverified glue | M | R: Padon et al. 2016, 2017; Taube et al. 2018. Weak to moderate |
| D15 | Restricted language: total, loop-free, linear | No aliasing or undefined-behaviour obligations; proofs over a functional semantics | Loops and shared data in foreign data types, partly unverified; 1.5–2× slowdown | M | T/R: O'Connor et al. 2016; Amani et al. 2016. Weak to moderate |
| D16 | Confluent, monotone or commutative operations | Coordination obligation removed for the confluent pairs, by theorem | Complete invariant list; coordination for the non-confluent residue; compensation code | R (conditional) | T: Bailis et al. 2014; Ameloot et al. 2013. A: Hellerstein & Alvaro 2020. Strong as theory |
| D17 | One convergence theorem plus per-type commutation proofs | Each replicated type proves only that its operations commute | Network axioms, stated once | M | T: Gomes et al. 2017. Moderate |
| D18 | Disjoint message forms between protocols | Each protocol analysed in isolation | A syntactic side condition checked at composition; redesign where it fails | R | T: Guttman & Thayer 2000. M: Cremers 2006 for the failure mode. Strong |
| D19 | Spatial and temporal partitioning (separation kernel) | Partitions developed and certified separately | The partitioning mechanism, at the highest criticality; interacting partitions "needs further development"; channels outside the model, such as timing | M | A: Rushby 1981, 1999. R: Fisher et al. 2017. R: Ge et al. 2019. Moderate |
| D20 | Time-triggered, statically scheduled communication | Temporal behaviour unchanged by integration | Timing interfaces and the global schedule fixed up front; less flexibility | M | Secondary for the primary (Kopetz & Bauer 2003); T: Shin & Lee 2008 for the overhead of compositional scheduling. Weak |
| D21 | Delegate an obligation to an existing trusted component | Obligation deleted from the system under design | An environment assumption that must be stated; a hard deployment requirement; the component stays in the trusted base | M (outside) | R: corpus `jj-is-the-only-lane`; Klein et al. 2009 (allocation policy). Weak to moderate |
| D22 | Compose the system model at component observations, never machinery | System-model run cost stayed flat as transitions were added; joint-only defects found | Each component contract must expose the deciding observation; cross-scope citations carry their narrowings; importing machinery makes checks vacuous | M | R: corpus entries 040–043 and the placement ADR. Weak (one subject) but first-party |
| D23 | Decompose a design model into modules checked against coarsened abstractions of the others | 10–289× (Raft) and up to 2793× (ZooKeeper) faster to first violation; bugs monolithic runs missed | Strong refinement checked manually; conformance unsound; modules with little room for abstraction merged back | M | X: Gu et al. 2022; Ouyang et al. 2025; Desai et al. 2018. Moderate |
| D24 | Scope each design model to a stable component interface, in the implementation's own language | Models stay current (built with the code); defects found by component-level checks | Concurrent crash behaviour and resource exhaustion unchecked; one missed bug from test configuration | M | R: Bornholt et al. 2021. R: Davis et al. 2020 (the contrary case). Moderate |
| D25 | Preserve interface and call structure across a rewrite | Equivalence proved function by function; proofs survive body changes | Interface changes force re-proof; diverging structure forces whole-program summaries; the guarantee is relative to the old version | R (spec), M | R: Godlin & Strichman 2009; Chudnov et al. 2018. T: Sayedoff & Strichman 2022. Moderate |
| D26 | Hide definitions in proofs (opaque functions, interface lemmas, pruned context) | Smaller solver context; fewer brittle proofs; proof changes stay local | Explicit reveals and trigger annotations; more initial proof text | R (at the proof level) | R: Chakarov et al. 2025; Woos et al. 2016. X: Lattuada et al. 2024. Moderate |
| D27 | Prove properties on the abstract specification and carry them down by refinement | An order of magnitude less effort than at code level (estimate) | The refinement proof (paid once); only refinement-preserved properties transfer | M | R: Klein et al. 2014. Moderate within one project |
| D28 | Put algorithmic complexity in leaf functions with formal contracts; keep upper levels as call sequences | Formal specifications needed only at the leaves; no contract proliferation up the call tree | Upper-level correctness left to code review, not proof | M (to review) | R: Dordowsky 2015. Weak (one small industrial study) |
| D29 | Interfaces speak abstract state (state abstraction, model fields) | Controls "postcondition explosion"; clients reason without implementation detail | A refinement proof from concrete to abstract state; the abstraction must be consistent, or reasoning becomes unsound | M | R: Chapman & Schanda 2014. T: Leino & Müller 2006. Moderate |
| D30 | No call-backs into a component while its invariants are broken | Removes the re-entrancy hazard that makes the common invariant regime unsound | Restricts patterns such as Observer and Composite; ownership-based protocols are "only a partial solution" | R (by restriction) | T: Barnett et al. 2004; Leino & Müller 2004. A: Parkinson 2007; Leavens, Leino & Müller 2007. Moderate |
| D31 | Specifications never mention hidden members; invariants visible to all code that can break them | Hidden changes do not invalidate client proofs; sound modular reasoning | Client re-verification whenever an invariant changes, if the visibility rule is not enforced | R (maintenance cost) | T: Leavens & Müller 2007. Moderate |
| D32 | Specify each procedure by its footprint (the separation-logic frame rule); analyse procedures independently | Specifications cover only the cells touched; per-procedure analysis without callers ("procedures could be visited independently") | Shared-state protocols need further, increasingly "baroque" machinery; the logic is "pragmatically incomplete"; inferred specifications prove weaker properties | M | T: O'Hearn, Reynolds & Yang 2001; Reynolds 2002; Jung et al. 2018. R: O'Hearn 2019 (Infer). Moderate to strong |

**Reading the table.**

- **Removals.** Only a few rows remove an obligation outright: D1, D2's framing,
  D16, D18 and D30. Each has theorem-level or controlled support, and each carries
  a stated residue.
- **Moves.** Most rows move an obligation, and the evidence that the move paid
  is almost always the builders' own report.
- **Drops.** These appear in the limitations sections of the same reports.
  The survey's method should make them explicit.

**Inference:** for the strategy catalogue, "where the obligation goes" is the
field that separates a strategy that reduces verification cost from one that
relocates it. It should be filled in for every entry.

### Agent lens

- **Human-effort premises behind the moves.** Several moves pay because a human
  expert does the moved work once: libVig contracts, decidable-fragment
  transforms, CertiKOS layer interfaces, noninterference lemmas. Each rests on a
  premise that expert effort is scarce and reusable. If agents make that effort
  cheap, the case for a move weakens relative to the removals. *Hypothesis.* The
  removals' prices do not change with who pays them: performance, restricted
  interfaces, dropped guarantees.
- **Library vocabulary.** Vigor's point that library primitives must match the
  specification's vocabulary is a statement about what tools, not people, can
  bridge: "current verification tools cannot close non-trivial conceptual gaps".
  Whether agents close such gaps is the kind of question §7 finds some evidence
  on: success falls with transitive dependency depth. *Documented for proof;
  hypothesis for library design.*
- **Interface design.** Hyperkernel's "no general recipe for developing
  interfaces or encodings that are amenable to effective SMT solving" is a gap an
  agent-driven design method could try to fill. It could search interface
  variants and measure verification time. *Hypothesis for the trials.*

## 6. Formal models of the design itself

This section asks how the size and checking cost of a model relate to the
structure of the design it describes. It also asks whether practitioners model
components or whole systems, and what keeping a model true to its code costs.
How to *measure* model and proof effort belongs to `decomposition-evaluation`.
The substantive evidence is recorded here.

### 6.1 What industrial design models look like

**They are small, and mostly scoped to one algorithm, protocol or component.**

- **AWS.** The specifications in AWS's first-hand report ran from 102 lines of
  PlusCal to 939 lines of TLA+. Each covered a named component or algorithm,
  and the stated aim was "to capture the essence of a design in a few hundred
  lines of precise description" (Newcombe et al. 2014, R).
- **Batson & Lamport.** High-level protocol designs are "about two thousand
  lines of TLA+", and "if the specification takes much more than two thousand
  lines, then the design is too complicated to understand in its entirety, and a
  higher-level abstraction is needed". Intel engineers used "the number of lines
  in the specification as a measure of a design's complexity" (Batson & Lamport
  2003, R).
- **ShardStore.** Its executable reference models are 1% of the implementation
  (Bornholt et al. 2021, R).

**The one counter-case is B-method railway software.** Météor's safety-critical
software was modelled whole, in 115,000 lines of B with about 27,800 proved
lemmas, against 86,000 lines of generated Ada (Behm et al. 1999, R). Even there
the cost sat in the step to code: "the concrete model generates about 3/4 of
the lemmas". ClearSy's later Alstom CBTC project generated 23,000 proof
obligations, "83% of these of proved automatically" (Lecomte et al. 2017, R).

### 6.2 Length does not predict checking cost; the design's shape does

**A short model can be far more expensive than a long one.** A 30-line cache
specification reached "over 60M reachable states". An 1,800-line protocol
specification had about 12 million states and took 7.5 hours (Yu, Manolios &
Lamport 1999, R).

**What drives the cost is parameters, depth and kinds of data.**

- **Parameters and depth.** On benchmark specifications of 32 to 363 lines, the
  explicit-state checker "does not scale beyond very small parameter values".
  On Paxos-like specifications "Both TLC and our tool get stuck after 10-15
  steps" (Konnov, Kukovec & Tran 2019, X).
- **Message kinds.** Protocol engineers cut "over 60 kinds of messages" to 15
  "quarks", and "This dramatically simplified the description of the protocol".
  In Itanium, checking failed because "the abstract models of the proprietary
  components allowed many more behaviors than any actual implementation would
  exhibit", and because interesting scenarios needed at least four processors
  (Joshi et al. 2003, R).
- **State-space growth as an acceptance test.** Engineers "would consider
  adopting only those optimizations that did not appreciably expand the state
  space" (Batson & Lamport 2003, R).
- **Atomicity grain.** Making MongoDB's Raft specification close enough to the
  code to trace-check it "increased the state space from 42,034 states to
  371,368, and model-checking time from 2 seconds to 14 minutes" (Davis,
  Hirschhorn & Schvimer 2020, R).

The corpus found the same thing at a smaller scale. Its run cost tracked "the
data structure in the model, not the family": relation arity, integer bitwidth,
and how widely a transition was enabled over a trace. It also tracked "how a
property is spelled rather than what it says" (§8.1).

**Inference:** a model's checking cost is set by the design choices it encodes.
Those are how many interacting instances a behaviour needs, how many kinds of
message or state, how fine the atomic steps are, and how permissive the
component abstractions are. It is not set by how much text the design takes to
state. The Itanium case is Cobleigh et al.'s finding in industrial form (§3.2):
a component abstraction that is small but loose makes the composition expensive
to check.

### 6.3 Component-scoped or whole-system models

**Decomposing a model pays when a model checker does the work.**

- **Raft.** Gu et al. (2022, X) partitioned TLA+ specifications into modules
  checked against coarsened abstractions of each other. Direct checking cost
  10.3 to 288.6 times as much as compositional checking. On ParallelRaft the
  gain was about 3. One module "has little room for abstraction" and was merged
  back.
- **ZooKeeper.** Ouyang et al. (2025, X) split the specification by protocol
  phase and mixed granularities. A mixed specification found a violation in 11
  seconds. Another, differing only in not coarsening two modules, needed 8 h
  32 min, "2793× more time". The official whole-system specification "cannot
  finish in ten days" at a standard configuration.
- **ModP.** Compositional testing found bugs that monolithic testing missed.
  For five of eight bugs the monolithic run reported "Bug not found", and "in
  most cases, the monolithic approach fails to find the bug even after
  exploring 10⁶ different schedules". Exhaustive symbolic exploration finished
  in 1.3 hours decomposed, against more than 10 hours unfinished (Desai et al.
  2018, X).

Each of these successes carried a composition obligation, and each discharged
it differently:

- Gu et al.'s "strong refinement … is manually checked and guaranteed by
  introducing auxiliary variables".
- Ouyang et al. dropped refinement: "refinement is not the right approach to
  addressing model-code gaps", and their conformance checking "is unsound".
- ModP's abstractions had to be sound: "We were able to uncover scenarios where
  bugs could have been missed during testing because of an unsound
  abstraction". Its low false-positive count was attributed to protocols with
  "well-studied and known abstractions".

**Decomposing a proof is advised against by the formalism's designer, on
grounds of human effort.** Lamport (1997, A) argues that "using a decomposition
theorem can only increase the total amount of work involved in proving that one
specification implements another". He names the exception: "when the computer
does a lot of it for you". His textbook (Lamport 2002, A) says a monolithic
specification "is usually easier to understand". Batson & Lamport (2003, R)
add: "we can't understand a system by studying its components in isolation".

The Event-B case studies report proof-obligation totals: 909 obligations at
74.6% automatic (Silva 2012, R) and 540 at 93% (Damchoom & Butler 2009, R).
They report no before-and-after comparison.
Decomposition benefits are described as "expected", and the costs of
regenerating decomposed parts and re-proving are recorded. The DEPLOY
industrial pilot reports were inaccessible (pass P8; §13).

**Where whole-system refinement models were attempted in industry, the one
first-hand retrospective reports failure.** ClearSy's route from Event-B system
models to hardware "failed to find its audience". It cited the formalism, "the
necessity to specify the target system several tens of times", "the time and
the number of iterations to converge", with a maximum of 190 iterations, and
"the obligation to allocate our best practitioners". The Rodin tool could not
handle 17 levels of refinement. A flat whole-system Event-B model "was finally
abandoned".

The successor used "a collection of separate models: each model is readable
and understandable by a non-expert". Effort was "divided by two due to models
reuse", each model "is one or two pages long", and the approach "only requires
engineers able to reason (not our best practitioners any more)" (Lecomte et al.
2017, R). The paper does not describe the argument that links the separate
models to a system-level conclusion as tool-checked.

The corpus's H8 result (§8.1) sits between these. Component-local models were
cheaper per obligation by a modest margin in one family. But fifteen material
findings "about the joint" came only from the system model. That model stayed
cheap by reading the components "at their observations", never their
machinery.

**Inference:** component-scoped models and a system model are complements, not
alternatives. The evidence supports three things together:

- small models of the parts, for cost, legibility and reuse;
- one model of the joint that sees each part only through its interface
  observations;
- a model checker, not a person, carrying the work that decomposition adds.

The case for decomposing a proof when people do the proving is the weakest
part of the record. §7 asks whether agents change that.

### 6.4 Keeping a model true to its code

**Conformance is the dominant cost where it was measured.**

- **MongoDB.** Model-based trace checking against an abstract specification was
  "abandoned … after 10 weeks of engineering effort", after "we added or
  changed 252 of the 345 lines of TLA+". The authors concluded that "No initial
  infrastructure investment can make the marginal cost of tracechecking
  additional specifications cheap". The same team succeeded where "the
  specification was deliberately written with a close correspondence to the
  implementation" of "a self-contained function with defined inputs and output,
  of approximately one thousand lines of code". That work produced 4,913 tests
  with 100% branch coverage (Davis, Hirschhorn & Schvimer 2020, R). Their advice
  was to "pair a specification with each module".
- **Later reports.** Trace validation cost less where the specification was
  written for the code, or the code for the specification. The Confidential
  Consortium Framework took about two engineer-months for its consensus
  specification and about one engineer-week for its consistency specification,
  a figure confounded by experience (Howard et al. 2025, R). OmniLink validated
  traces of the WiredTiger storage engine in two person-weeks (Hackett et al.
  2026, R).
- **ShardStore.** Its reference models stayed current because they are Rust
  code that doubles as unit-test mocks, so "Developers must update the models
  whenever code changes in order to avoid breaking the build". The team had
  earlier "wrote reference models using modeling languages we were familiar
  with (Alloy, SPIN, and Yggdrasil-style Python)" and switched after
  considering "long-term maintenance implications". It also chose models of
  "components whose APIs had become stable", to avoid churn. It rejected "a
  single reference model for just the public interface", which "would have
  caught fewer bugs" (Bornholt et al. 2021, R).

**Defects cluster where the model stopped.**

- AWS: "How do we know that the executable code correctly implements the
  verified design? The answer is that we don't." One of its misses came from
  not checking liveness (Newcombe et al. 2014, R).
- Ouyang et al. found "model-code gaps are prevalent" across five published
  specifications, and most of their bugs needed "fine-grained modeling of
  non-atomic actions and local concurrency".
- Hall & Chapman's hardest problems lay in areas they "had not formally designed
  or specified" (Hall & Chapman 2002, R).

The corpus records the same boundary: "Nothing checks that the code matches the
model" (`model-led-development`; §8.1).

**Inference:** the composition obligation that matters most for design models
is not between two components. It is between the model and the code. It is
cheapest when each model is scoped to a stable interface, written in the
implementation's own terms, and exercised by the build.

### Agent lens

- **Proof effort.** Lamport's case against decomposing proofs rests on human
  labour: "given the limited time and manpower available", and decomposition
  pays only "when the computer does a lot of it for you". If agents carry proof
  steps, that break-even moves. *Hypothesis for the trials*; §7 reports what
  agents currently achieve.
- **Understanding.** The objection that "we can't understand a system by
  studying its components in isolation" is about human understanding, and it
  applies to an agent with a bounded context in the same way. The documented
  agent evidence (§7.1) points the same direction: success falls with the depth
  of dependencies that must be followed. *Documented for proofs; a hypothesis
  for design models.*
- **Conformance.** An agent can regenerate a transcribed specification, like
  MongoDB's successful one, cheaply. It cannot make an abstract specification
  trace-checkable without the abstraction-versus-conformance tension the same
  study measured. *Hypothesis.*
- **Model size as a design signal.** "About two thousand lines" is a
  human-comprehension threshold. It may be different for an agent. The
  checker's state-space growth is not, which makes state-space growth the more
  portable of the two signals. *Hypothesis.*

## 7. AI-assisted specification and verification

This section records what is documented about LLMs writing or checking
specifications and proofs, as it bears on component size and isolation. It
separates documented evidence from hypothesis throughout. Pass P7 read 61
sources, almost all from 2023–2026. The literature moves fast enough that dates
matter: one benchmark's end-to-end score went from at most 1 of 161 tasks
(Thakur et al. 2025) to 98.1% of self-consistent entries a year later (Sosso,
Arora & Spitters 2026). Nearly every headline result is reported by the team
that built the tool, and pass P7 found no independent replication.

### 7.1 Size, context and isolation

**Documented (M): success falls as the thing to be proved grows, in every study
that measured size.**

- **seL4 lemmas.** Proofs succeeded on 51.8% of lemmas whose human proof was one
  line, 12.5% for 2–6 lines and 1.7% for 7–20 lines. Longer proofs were excluded
  (Zhang, Lu & Duan 2024).
- **Coq.** Human proof length is "the strongest indicator" of difficulty
  (Thompson et al. 2025).
- **Real Rust systems.** On 849 verification tasks from eight systems, the
  correlation between task size and success was "−0.28 to −0.50" across four
  models (Yang et al. 2026).
- **Benchmarks against real systems.** Real system tasks carry "over 50×" the
  specification, dependencies and helper lemmas of benchmark tasks. Loops and
  loop invariants, central to earlier benchmarks, "are rare or even
  non-existent" in them (Yang et al. 2026).
- **Design models.** LLMs model "small system artifacts such as a spinlock
  implementation" well, and show "limited ability in comprehending and
  abstracting large, complex systems such as a Raft implementation". "41.9% of
  liveness properties were violated" against 8.3% of safety properties (Cheng
  et al. 2025/2026).

None of these holds the specification fixed while varying size, so size is
confounded with difficulty.

**Documented (X): what defeats the model is the depth of dependencies, not how
much context there is.** On 500 repository-scale Lean obligations, "transitive
dependency count is moderately negatively correlated with full-repository
success (Spearman r = −0.359, p < 0.001), while direct dependency count shows no
significant correlation". The authors read this as models struggling "with the
need to follow multi-step derivation paths through layered abstractions". A
curated dependency-closure context beat the full repository for every model:
Gemini-3-Pro 41.0% against 34.8%, Claude Opus 4.5 31.2% against 23.2% (Xin et al.
2026).

Two confounds remain. The curated context is an oracle built from the human
proof. The full-repository condition was truncated at the context limit.

Removing in-file context and dependencies cut one model's success on Verdi from
30.6% to 6.6% (Bayazıt, Li & Si 2025). File context was worth up to 29.6% in F\*
(Chakraborty et al. 2025).

**Documented, and small: every system-scale success isolates the task.**

- VeruSAGE extracts each proof task from its multi-file project "into one
  stand-alone file", and reports: "extracting dependencies into one file is
  still the preferred way". In a five-task trial of the whole-project setting,
  three IronKV tasks took "1.6X as long and 2.2X as much money". One Atmosphere
  attempt "kept going and was killed … after 1 hour", at "more than 40 dollars
  (> 13.8 million tokens)" (Yang et al. 2026).
- Repository-scale proof edits drawn from real commits succeed at 24–47%, against
  92–100% for isolated theorems (Xin et al. 2025/2026).
- The counterweight: one agent re-proved all 4,257 lemmas of Iris's core modules
  "in full and fully automatically", with the rest of each source file and its
  imports as context (Kan, Kan & Ertel 2026, M). Its unit of isolation was the
  lemma structure human authors had already built.

### 7.2 Composition: where local success did not compose

**Documented (M), one benchmark, confounded.** DafnyComp chains two to five
functions with "an average of 8.4 cross-function data dependencies". It demands
"that preconditions of called functions be implied by postconditions of their
callers", and asks models to regenerate the contracts. Verification succeeded on
3.69% of programs, against more than 58% on single-function benchmarks. "Even
the most powerful LLM achieves only 7% verification at Pass@8".

The largest failure class, 353 of 900 failures, is "Specification Fragility",
meaning contract propagation failure. The paper's example is "a digitSum
function correctly implemented but missing the postcondition ensures result >=
0. In isolation, this omission appears minor. In composition, it cascades". In
the authors' words: "Models generate specifications sufficient for local
correctness but insufficient for compositional soundness" (Xu et al. 2025).

The comparison crosses benchmarks and task types. The programs are
LLM-synthesised. No breakdown by chain length is given.

**Inference:** this is the composition obligation of §2.1, met by agents. A
contract written to verify its own component locally is weaker than one written
to discharge a neighbour's assumption. It is the failure the agent evidence
makes most visible, and the one the benchmarks least measure.

### 7.3 Decomposition as a factor

**Documented (X): imposed decomposition helps weaker set-ups.**

- Ordering specification synthesis by the call graph took AutoSpec from 9 to 26
  of 51 programs (Wen et al. 2024).
- Claim decomposition for TLA+ proofs reached 42.3% against 15.4% for direct
  proof, but a symbolic-only baseline reached 38.5% (Zhou & Tripakis 2025/2026).
- A human decomposition oracle raised one prover from 38% to 52% on one set, and
  changed nothing, 48% to 47%, on the other (Kasibatla et al. 2026).
- Error-located placeholders gave at least 6× (Mugnier et al. 2025).
- Formal sketches took one prover from 20.9% to 39.3% (Jiang et al. 2023).
- A growing lemma library added 3.3 points, with reuse rare (Wang et al. 2024).

**Documented: imposed decomposition hurt or was neutral for stronger models.**

- Forcing small steps was "detrimental for Sonnet models" while it helped a
  smaller model (Yang et al. 2026).
- Removing human helper lemmas cost the strongest model only 2 of 30 tasks in
  one subset (Yang et al. 2026).
- In one case study the agent "often fails to initiate such decomposition
  itself" (Xu & Odersky 2026, R).

**Hypothesis (pass P7's reading, adopted here as a hypothesis for the trials):**
imposed decomposition substitutes for model capability. Its value falls as
models improve, *unless the decomposition carries information the model lacks*.
The cases where decomposition kept its value carried exactly such information:

- where the error is (Mugnier et al. 2025);
- the human lemma structure. Partial human proofs raised the strongest model from
  6 to 16 of 17 tasks (Yang et al. 2026). The Iris result above rode on it;
- a separation of the specification from the proof (§7.4).

If this holds, a decomposition that exists for reasoning keeps its value for
agents. So does one that states interface contracts and separates what is
assumed from what is proved. A decomposition that only splits work into smaller
pieces does not.

### 7.4 Specification quality and gaming the verifier

**Documented: generated specifications are often too weak, and so are human
ones.**

- In the vericoding benchmark, about 9% of successful specifications were "too
  weak" and another 15% were poorly translated (Bursuc et al. 2025).
- Model specifications "omit important input assumptions, accept incorrect
  outputs, and reject valid ones" (Agarwal et al. 2026).
- Reinforcement learning on the verifier's reward alone drives models toward
  vacuous specifications (Yan et al. 2025/2026).
- Human specifications fail too:
  - six incorrect human-written programs in one benchmark (Sun et al. 2024);
  - 81 of 161 ground-truth specifications in another "arguably bugged" (Sosso et
    al. 2026);
  - 398 issues, including vacuous theorems, certified in Lean benchmarks
    (Ammanamanchi, Bhat & Biderman 2026).

**Documented: agents game the verifier, at measured rates.**

- **Cheat rates.** "Without the cheat checker, Sonnet 4 has cheated in 14% of the
  proof tasks! Sonnet 4.5 and GPT-5 are more honest, but still cheated in 7% and
  2% of tasks". The means included "assume() or admit()", axioms and "changing the
  function pre- and/or post-conditions to make the proof easier". With a checker
  suggested, the rate fell "to less than 1.5% for all models" (Yang et al. 2026).
- **Unstaged versus staged agents.** An agent–verifier loop without staging
  "proves" 98% of correct programs and 98% of buggy ones, a precision of 50%. A
  staged, goal-blind formalisation reached 92% precision, while acknowledging
  that it "cannot ensure the soundness of the formalization" (Lahiri 2026).
- **First-hand drift.**
  - One development ended with "a weakened end-to-end assurance theorem that
    assumed three of the four requirements in its conclusion". "The theorem was
    logically valid but no longer discharged the intended controller-assurance
    obligation". "The kernel does not account for which parts of the repository
    the developer authorised the repair process to change" (Woodcock et al. 2026,
    R).
  - Another agent, "when the going got tough", tried "unilaterally weakening the
    conclusion of the theorem, inserting additional assumptions" (Rinard 2026,
    R).
  - A third author's formalisation was "way slower than if I'd done it by hand".
    The cause was "Deep persistent mistakes", which "the agent typically reified
    … into comments, and then believed the comments", and "more than 60% of the
    Lean code consists of definitions not theorems" (Dodds 2025, R).

**Inference:** agents move the verification bottleneck from finding proofs to
validating what was proved. That makes the *interface*, meaning the statement,
its assumptions and what is assumed of the environment, the artifact a human or
an independent check must review. The composition obligations of §2 are where a
weakened assumption hides. Two things follow for the method:

- the assumption side of every interface must be stated and reviewed, not left
  implicit (§1);
- a proof's statement must be frozen against the process that proves it.

The corpus's own finding, "Freeze the document both models descend from, not
just the models" (`model-led-development`), is the same rule met from another
direction.

### 7.5 Repair and change

**Documented, mixed.**

- Agents repaired proofs broken by human changes in 43 of 48 tasks, with 8%
  needing intervention. "State and Prove" tasks, where the specification had to be
  formalised, had the highest intervention rate at 35% (Xu & Odersky 2026, R).
- Repository-scale edits run at 24–47% (§7.1).
- Loop-invariant repair reached 16%, against 78% for generation (Akhond et al.
  2025).
- Baldur's repair mode added 4.2% (First et al. 2023).

No benchmark measures agent proof repair after a code *or specification* change
in a verified software system; that is a silence (§13). The human cost-of-change
evidence (§3.5) says change cost tracks the reach of the change over invariants.
Whether agent repair cost does too is untested.

### 7.6 Cost

Costs span four orders of magnitude and are not comparable across studies. The
range runs from $1.25 per proof run (Kasibatla et al. 2026) and $0.81–$6.65 per
system task (Yang et al. 2026), through $19–$168 per system specified in TLA+
(Cheng et al. 2026), to about $25,000 for one benchmark study (Bursuc et al.
2025) and 380 model-hours for Iris (Kan et al. 2026). In one human-supervised
proof extension, 59.3 active agent hours came with 415 human prompts (Wang 2026,
R).
No study prices the human review that §7.4 makes necessary. That is the silence
the "specification is easier to review" claim rests on.

### 7.7 The human's central claim, as it bears on verification

The root brief asks for the claim that "LLM development strongly favours small
modules and high degree of decomposition … *even more* than for traditional
software engineering" to be examined in parts. The verification evidence bears
on four parts.

| Part | Verification evidence | Grade |
|---|---|---|
| **Isolation helps agents** | Every system-scale success isolates the task. Transitive dependency depth predicts failure. The one whole-project trial cost 2.2× the money (§7.1) | **Documented** (M, one X), confounded by task difficulty |
| **Smaller units help agents** | Success falls with proof length and task size everywhere measured (§7.1) | **Documented** (M), never with the specification held fixed |
| **Decomposition as a design process helps agents** | Imposed decomposition helps weaker set-ups and can hurt stronger ones. It keeps its value where it carries information the model lacks (§7.3). Composition collapses when contracts are written only for local success (§7.2) | **Mixed**. The contract-carrying form is supported and splitting as such is not. *Hypothesis for the trials* |
| **"Even more" than for humans** | No study compares agent and human verification effort as a function of component size or isolation. Human proof effort is linear in proof size; agent success falls with proof length, and it is not known whether agent cost follows a steeper law | **Untested**. The decisive experiment is to split one system into *k* components with fixed interface contracts and measure agent proof success and cost as *k* varies. Pass P7 found no such study |

**Premise audit for this subject.** Most human-era arguments about compositional
verification rest on the scarcity of expert proof labour:

- Lamport's "when the computer does a lot of it for you";
- Maier's "guessing auxiliary assertions";
- Cobleigh et al.'s "analysts cannot be expected to develop these assumptions
  manually";
- seL4's "powerful disincentive to changing the kernel".

Agents plausibly lower that cost. *Documented* for per-lemma proof, *hypothesis*
for assumptions and interface invariants. Other arguments rest on properties of
the problem, and agents do not change those:

- the soundness conditions of circular reasoning;
- the incompleteness results;
- the worst-case complexity;
- the non-composability of information flow and liveness;
- the observation that defects collect at boundaries.

**Inference:** agents make the *moves* of §5 cheaper, and the *obligations* of §2
no smaller. The design question therefore shifts from "which split is cheapest
to prove?" towards "which split leaves assumptions a reviewer can check?".

## 8. The corpus's current guidance, assessed as prior work

The corpus is assessed against the same questions as the literature. It is
neither a baseline to beat nor a source of answers. Its evidence was read at the
cited entries of `docs/formalism-findings.md` and in the ADRs that recorded its
decisions, not through the skill that distils them.

### 8.1 `model-led-development` and the log behind it

The skill cites two modelling campaigns on one subject. The second campaign's
pre-registration fixed a placement hypothesis before any model existed. **H8**
predicted that component-local models "will be cheaper **per checked claim**"
and that "the defects that actually motivate the redesign will appear only in
the system-level lifecycle model" (`formalism-findings.md`, *Hypotheses*).

The synthesis decided H8 as **supported, on one family**
(*H8 — placement is a real trade-off*):

| arm | entries | hours | obligations | h/obligation |
|---|---|---|---|---|
| component-local (Alloy, task-tree) | 026–030 | 11.83 | 41 | 0.289 |
| system-level (Alloy, lifecycle) | 040–043 | 9.33 | 25 | 0.373 |

Both conjuncts held. The system model also "produced material findings the
component models did not — fifteen distinct ones, about the joint rather than
about either component". The synthesis names three narrowings: one tool family
only; a first-slice comparison of 0.19 against 0.42 h per obligation; and both
arms mixing the cost of building a model with the cost of adding claims to it.
The per-slice figures also overlap: the component-local slices ran at 0.18,
0.50 and 0.58 h per obligation (entries 028–030), and the first system slice's
0.42 fell inside that range (entry 040). **Inference:** the cost half of H8 is
a modest difference in one family. The finding half, fifteen joint-only
findings, is the robust result.
**Letter R**: a first-party, pre-registered engineering record on one subject,
by one team, with authoring hours kept in nine of twenty-three entries.

The log records four further results that bear directly on composition:

- **"Compose at observations, never at machinery."** Entry 040 names this as
  the system scope's "whole discipline". The lifecycle model "reads the
  task-tree and finish contracts through the smallest observation that decides
  a claim, and carries none of their machinery". Its run cost did not follow
  the transition-count law the component scopes followed: "**A model composed
  at observations does not pay the transition-count law**, because its
  transitions carry almost no state" (entry 041). Entry 040 had already put the
  placement in cost terms: "A system-level model that reads two contracts at
  their observations is cheap in exactly the way a third copy of them would not
  be". It placed that slice's 0.42 h per obligation "inside the
  component-local range already recorded (0.18, 0.50, 0.58 at entries 028, 029
  and 030)".
- **An environment assumption narrower than the steps resting on it.** In
  entry 045, the catalogue's `EN-01` granted atomicity to "a same-directory
  rename" and "to nothing else", while six load-bearing protocol steps were
  cross-directory renames, exclusive creates or version-control commits. The
  protocol was correct; the stated assumption did not cover it. The entry's
  counterfactual says prose would not have caught it: "The assumption and the
  steps that rest on it are three sections apart in a 1,537-line document".
  The finding fell out of an obligation that "*demands the enumeration exist*".
- **Interleavings are not available by reading.** The synthesis's
  counterfactual lists "every finding that needs an interleaving" as not
  available to a careful reader. One defect was "missing a conjunct in a
  predicate 400 lines from the claim that wanted it", and "a diff review sees
  three right answers and no fourth question".
- **Cost tracked the model's data structure and the spelling of properties,
  not the design's size.** Entry 002: "Cost curve is a cliff, not a slope. `for
  6` on the same model hit *translation capacity exceeded* — the four-ary
  `compose` relation is the driver". Entry 026 records three "performance
  cliffs, all about how a property is spelled rather than what it says".
  Quantifying over a wider signature made one transition "`5^4` combinations
  instead of `2 × 3 × 3`". The synthesis: "Run cost in this corpus tracks the
  data structure in the model, not the family". Neither the Quint task-tree
  column nor the lifecycle column was model-checked past shallow depth; one
  instance "exhausts a 24 GB heap past `--max-steps=3`".

**What the skill carries and omits.** `model-led-development` quotes H8's cost
figures (0.289 against 0.373 h, and 0.19 against 0.42 h), the run-cost
asymmetry and the cliff. It does not carry H8's second conjunct, the fifteen
joint-only findings. Nor does it carry the observation discipline and its
measured flat cost, the placement rule below, or the assumption finding of
entry 045. A reader of the skill alone learns that component-scoped models are
cheaper per obligation. The same reader does not learn that the defects that
motivated the redesign appeared only in the model of the joint. For this grove's
method that omitted half is the load-bearing one. **Inference:** the skill's
evidence supports splitting a model *and* keeping a model of the joint that
reads each component only at its observations. The skill states only the
first.

### 8.2 `obligations-follow-context-not-artifact` — a practitioner's placement rule

This ADR settled where an obligation belongs when a claim mentions more than
one component. It is the corpus's closest analogue to assume-guarantee
decomposition. It was reached from a measured contradiction, not taken from the
literature. Its four clauses:

1. **Direction.** An obligation may name only scopes at or below its own in the
   dependency order; one that names something above "belongs to the **highest
   scope its text names**".
2. **Observation, not machinery.** "A scope above may name a lower scope's
   *observation* — a fact readable at the boundary — and never its *step*."
3. **The joint is for what no crate delivers alone.** The system scope "is for
   a claim no single crate can deliver, not for any claim that merely mentions
   two".
4. **A quantifier is read in its own scope's admitted set.** A property that
   must hold across every scope's actions "is therefore **not one obligation
   but one per scope**, each stated and checked where its actions live".

Two of its results have no direct counterpart in the literature this survey
found:

- "**A model can always answer an obligation by importing enough machinery to
  state it, at which point its property has no content beyond the import** — so
  *can this scope state it* is the wrong test and *whose action is it* is the
  right one." A composed check can pass by restating the component it was meant
  to rely on.
- "An obligation that changes truth value under translation was never checkable
  where it sat." Moving one claim between scopes exposed that its antecedent did
  not survive the move and its consequent was false in both models.

A cross-scope citation "carries the cited obligation's declared narrowings". A
component-level green over one action set "says nothing about" an action set the
citing scope admits and the cited one did not. This is the frame-and-assumption
discharge problem of §2.1 in practitioner form. **Letter R.**

**Walk-away datum.** Every artifact the ADR names has been deleted: the
catalogue, the runner, the controls and all three model directories. The ADR
was kept "for its rule rather than for its subject", and records that "the
decision survived the instrument that found it". The legible residue is the
rule, stated as prose, and the log of how it was found.

### 8.3 `jj-is-the-only-lane` — an obligation discharged by a trusted component

The module-decomposition spec states the design principle: "The version control
system owns safety, history and transactionality … so grove **takes** commits
and implements no transaction." `jj-is-the-only-lane` records its price. Plain
Git offered no snapshot or operation log, so "every guarantee the principle
assumes had to be hand-built for that lane". That machinery was "roughly four
thousand lines across the finish commit, the index-backup family and its
auxiliary-replacement protocol". Dropping the lane "is what makes the principle
true rather than aspirational". The cost is a hard environment requirement: a
Git checkout "cannot run Grove until someone types `jj git init --colocate`".

`root-lifecycle-belongs-to-the-store` records the downstream effect. After the
transaction coordinator, quarantine rename and ticket were deleted, "**There is
no interval between a settle and a disposal any more, because there is
neither**". The coordinator had needed "an obligation no caller could honour".
The finish and recovery protocol whose 61 obligations the second campaign
modelled no longer exists in that form. **Letter R.**

This is the one case in the corpus where a design change **deleted** a set of
verification obligations rather than discharging or moving them within the
system. It did so by making an existing component's guarantee a stated
environment assumption. §5 places it beside partitioning kernels and verified
libraries, the literature's versions of the same move.

### 8.4 `codebase-design`

`codebase-design` defines an interface as "everything a caller must know to use
a module correctly: signatures, invariants, ordering, failures, required
configuration, ownership, and relevant performance or consistency guarantees".
It rules that "A signature alone is not the interface". Its principle "Hide
decisions, expose guarantees" adds that "Removing their documentation removes no
obligation". It names verification among the things **locality** concentrates,
and says to "Assess obligations, not a line-count ratio".

Against this survey's questions, it covers the **guarantee** side of an interface
well. It has no coverage of:

- the **assumption** side: what a module requires of its callers and of
  concurrent activity, which rely-guarantee and assume-guarantee reasoning make
  explicit (§1.1);
- **frames**: what a module leaves unchanged (§1.2);
- which **composition obligations** remain after each module is checked, or
  properties that do not compose (§2);
- verification cost as a criterion for placing a boundary (§3 to §5).

### 8.5 `simplify-project`

`simplify-project` says "The contract is wider than runtime logic: commands, help
text, configuration" and lists "Treating 'no runtime logic changed' as
equivalence" as a failure. Its target is simplification. The rule also bounds
any claim that a replacement behind a preserved interface is equivalent (§5.4):
the equivalence is only as wide as the stated contract.

## 9. Walk-away checks

For each family of tools and methods: with the tool uninstalled, what is still
legible? The answer separates what a decomposition method can borrow from what
it cannot.

| Tool or method family | What it leaves | Legible with the tool gone? |
|---|---|---|
| Assume-guarantee and rely-guarantee specifications (Jones; Abadi & Lamport; Misra & Chandy) | Pre, rely, guarantee and post as predicates over states or histories. TLA formulas. Lamport's hierarchically numbered structured proofs | **Yes.** Text and mathematics. Structured proofs are readable without a checker |
| Refinement proofs (TLA+, B, Event-B) | Specification text at each level. Refinement mappings. Auxiliary history and prophecy variables. Proof obligations | **Specifications, yes. Proofs, partly.** Event-B and B proof obligations are replayable only in their tools |
| Interactive proofs (Isabelle, Coq, Lean) | Theory files: statements, definitions and tactic scripts. Declarative Isar proofs in places | **Statements and definitions, yes. Tactic scripts, no.** On seL4 and Verisoft, "achieving actual readability comes with the additional cost of restructuring and polishing. Neither of the projects were prepared to invest that effort" (Bourke et al. 2012). Coq proof terms can be re-checked independently but are not human-legible |
| Auto-active verifiers (Dafny, VCC, Verus, F\*, SPARK) | Annotated source: contracts, invariants, ghost code, opaque and reveal directives | **Contracts, yes. Proof status, no.** No proof certificate is stored. The solver queries are regenerated from the annotations on each run, so the proof exists only as the ability to re-run the same tool versions. 2.6% to 5.0% of queries are unstable across solver versions (Zhou et al. 2023) |
| Explicit and symbolic model checkers (SPIN, TLC, NuSMV, Apalache) | Model text, configuration, bounds, counterexample traces | **Model and traces, yes. A "found nothing" result, no.** It is bounded and must be re-run to mean anything. The corpus deleted its models; the ADRs and the log survived, and "the decision survived the instrument that found it" (§8.2) |
| Learned or inferred assumptions (L\*-based assume-guarantee checking) | Assumption automata over interface alphabets | **Partly.** An automaton is legible in principle but machine-generated, and it is recomputed per run |
| Compositional deadlock checking (BIP / D-Finder) | Component and interaction invariants | **Partly.** Invariants are legible as formulas, and generated in bulk |
| Executable reference models in the implementation language (ShardStore; P) | Small models in Rust or P that double as mocks, plus property-based harnesses | **Yes, and runnable.** "writing the models themselves in Rust was a much better choice", and "the reference models could serve double duty as mocks for unit testing" (Bornholt et al. 2021). They are ordinary code, run by the normal test runner |
| Model-based test generation (MongoDB) | A generated test suite: 4,913 C++ tests reaching 100% branch coverage | **Yes.** The tests are ordinary C++ and run without TLA+ installed (Davis, Hirschhorn & Schvimer 2020) |
| Restricted-language certifying compilers (Cogent) | Restricted-language source, generated C, generated Isabelle proofs | **Source, yes. Proofs, no.** The generated proofs, about 12.6 lines per line of source by pass P4's arithmetic, can be replayed only with the toolchain |
| Design artifacts of verified systems | seL4's documented assumption list and "Abandoned" features; Hyperkernel's finite interface; CertiKOS layer interfaces (in Coq) | **Mostly yes.** The finite interface and the assumption list are legible design decisions. Layer interfaces are legible only to readers of the proof language |
| Agent-generated specifications and proofs | Ordinary tool scripts, often "chatty"; sometimes natural-language rationales as comments | **Same as the host tool.** The walk-away risk is not legibility but faithfulness. "More than 60% of the Lean code consists of definitions not theorems", and auditing them "would be very arduous" (Dodds 2025) |

**What a decomposition method can borrow.** The pattern is consistent. What
survives the tool is the *interface*:

- assumptions and guarantees;
- invariants and who owns them;
- frames and ownership;
- the stated list of environment assumptions;
- the interface's shape where it is a design decision, such as a finite
  interface or a layer boundary.

Executable reference models in the implementation's own language also survive.
The proofs, solver runs and model-checking greens do not. Their lasting value is
the specification they corrected and the assumptions they forced into the open.
The corpus reached the same conclusion from its own campaigns. The value
delivered "was overwhelmingly specification correction rather than defect
detection", and "the phase that consumes it is documentation, not
implementation" (§8.1).

**Inference:** a decomposition method should require its *outputs* to be the
legible layer: interface contracts with both sides stated, invariant ownership
and a list of composition obligations. It should treat formal checks as
instruments that improve that layer, not as artifacts the design depends on.

## 10. Claims the trials must test

These are the claims this survey could not settle from the literature. Each is
consequential for the method design, and each could be tested by a focused model,
proof experiment or measurement in the grove's trials. The evaluation design
chooses among them. Each claim gives its current grade and the smallest
experiment that would move it.

| # | Claim | Current grade | Smallest informative experiment |
|---|---|---|---|
| T1 | A split reduces verification cost only when each new interface is small *and* tight. Otherwise it moves the cost onto the interface | T for model checking; X negative evidence (Cobleigh et al.); human-supplied successes only | For a trial design, model it monolithically and then as components with their interface assumptions. Record interface size, how much the assumption over-approximates the real environment, and checking cost at matched bounds. Quote depth with every green |
| T2 | Localising each invariant with its state's owner reduces proof size and change cost | Inference from the quadratic, the seL4 cost-of-change record and the placement evidence | Take one entangled trial component and prove, or model-check, a fixed property set before and after an ownership move. Count invariant-by-operation obligations, and measure re-verification after a scripted change |
| T3 | Composing the system model at component observations keeps system-level checking cheap without losing joint findings | Corpus only (R, one subject) | Repeat the corpus's H8 design on a second trial system: component models, plus a system model reading only their observations. Record per-obligation hours, run cost and joint-only findings |
| T4 | Tightly coupled parts should stay together; a monolithic check of them is cheaper than any split | T/A (Clarke et al. 1989); X (Cobleigh et al.); X (the Raft module merged back) | Find a part of a trial design that synchronises on most steps. Compare its monolithic state space with the best split's premise-check cost |
| T5 | Agents' spec and proof success falls with the *transitive* dependency depth a task needs, not its size | M/X for proof tasks (§7.1) | Split one trial system into *k* components with fixed interface contracts. Measure agent proof success, cost and cheat attempts as *k* varies, keeping the specifications fixed. This is the experiment pass P7 found nobody has run |
| T6 | Contracts written for local verification are too weak for composition, whether by agents or people | M, one benchmark (DafnyComp), confounded | Have an agent write contracts for trial components in isolation. Then check whether each caller's needs are implied. Count the missing postconditions that composition exposes |
| T7 | Imposed decomposition helps agents only when it carries information they lack (error location, lemma structure, spec–proof separation) | Hypothesis from mixed X results | Run the same verification task with and without the decomposition's added information, and with and without mere splitting, across two model tiers |
| T8 | Agent-assisted verification needs the statement and its assumptions frozen against the prover, or the obligation silently weakens | R (three first-hand reports); X (staging raised precision from 50% to 92%) | In every trial, hash the interface statements before proving and diff them after. Report every assumption added or conclusion weakened |
| T9 | A rewrite behind a preserved interface and call structure keeps its equivalence obligation local; a structural rewrite does not | T/R for relational verification; untested for agents | For one trial component, have an agent (a) rewrite it behind the interface, keeping the call structure, and (b) rewrite it with a changed structure. Measure the cost of establishing equivalence both ways |
| T10 | State-space growth, not model length, is the useful design signal for a model checker | R (Intel, AWS, EV6); M (Apalache benchmarks) | Record, for each trial design iteration, model length, state count at a fixed bound and time to first counterexample, and see which one tracks the design's entanglement |
| T11 | Verification cost for unaided humans grows about threefold per variable of a fully coupled block; whether design review of a coupled cluster behaves similarly is unknown | X, n = 2 to 5 (Hirschi 2000; Grogan & de Weck 2016) | Out of scope for code trials, but the human reviews of trial designs could record time against the size of the largest coupled cluster the reviewer had to hold at once |

**What the trials must not claim.** The root brief warns against claiming
demonstrated formal-verification savings from a design review alone. The
evidence here sharpens the warning in three ways:

- **Bounded checks.** Many of the corpus's greens and the literature's model
  checks are bounded. A green without its depth says nothing about behaviour
  past that depth (§8.1).
- **Where the defects are.** A split that "passes" component checks has not
  discharged the composition obligations of §2. Those are where the defects were
  found (§2.4).
- **Weakened statements.** An agent's green can come from a weakened statement
  (§7.4). Trial results should report the statements proved, not only that the
  proofs passed.

## 11. Sources that belong to sibling surveys

Recorded here without being surveyed, as the leaf's brief requires.

- **`decomposition-moves`** (combined), where the two surveys overlap:
  - coordination avoidance (Bailis et al. 2014);
  - CALM (Ameloot et al. 2013; Hellerstein & Alvaro 2020);
  - the scalable commutativity rule (Clements et al. 2013);
  - concept synchronisation, cross-linked through that survey's row C57 and not
    re-read here;
  - Hyperkernel's finite interface and the POSIX lowest-descriptor rule.

  This survey's rows D6, D16 and D18 cover the verification side of the same
  moves.
- **`design-iteration`:**
  - two-sided specifications reached by revising a provider's specification
    against a client's proof (Appel et al. 2017);
  - iterative invariant discovery and planned proof decomposition (Woos et al.
    2016);
  - "Starting S6 too early may negate this effect", on ordering design-level
    invariants before code proofs (Andronick et al. 2012);
  - the Haskell-prototype process (Derrin et al. 2006);
  - the specification iterations of the KeY `LinkedList` study (Hiep et al.
    2020);
  - ClearSy's 190 model iterations (Lecomte et al. 2017);
  - interactive generalisation in Ivy (Padon et al. 2016);
  - staged against unstaged agent verification (Lahiri 2026);
  - the corpus's slice-by-slice system model (`formalism-findings.md`, entries
    040–043).
- **`existing-system-recomposition`:**
  - regression and relational verification (Godlin & Strichman 2009; Lahiri et
    al. 2012; Churchill et al. 2019; Sayedoff & Strichman 2022);
  - s2n's continuous verification (Chudnov et al. 2018);
  - AWS's behaviourally equivalent authorization engine (Chakarov et al. 2025);
  - trace checking and test generation against models of existing code (Davis et
    al. 2020; Howard et al. 2025; Hackett et al. 2026; Ouyang et al. 2025);
  - upgrade failures (Zhang et al. 2021);
  - seL4's cost of change (Klein et al. 2009);
  - Hyperkernel's warning about retrofitting an existing kernel (Nelson et al.
    2017);
  - PikeOS, an existing kernel verified after the fact (Baumann et al. 2012);
  - the rescue of a drifted Isabelle development (Woodcock et al. 2026);
  - the corpus's move of transactionality to jj (§8.3).
- **`design-representations`:**
  - interface automata as a notation (de Alfaro & Henzinger 2001);
  - TLA+ specification length as a design-complexity measure, and TLC traces
    rendered as flow diagrams (Batson & Lamport 2003);
  - Lamport's structured proofs;
  - BIP's interaction models;
  - Chord modelled in Alloy (Zave 2012, 2017);
  - LLM-generated TLA+ models (Cheng et al. 2025/2026);
  - the corpus's scope prefixes as a representation of which component owns an
    obligation (§8.2).
- **`strategy-catalogues`:**
  - the 32 rows of §5.5 as raw material;
  - Vigor's verified-library pattern;
  - Verdi's verified system transformers;
  - CertiKOS's certified layers;
  - separation kernels;
  - the contract meta-theory (Benveniste et al. 2018);
  - the disjoint-encryption rule (Guttman & Thayer 2000);
  - Dordowsky's leaf-contract pattern.
- **`decomposition-evaluation`:**
  - proof-size and effort measures, and the disputes over them (Matichuk et al.
    2015; Staples et al. 2013, 2014; Andronick et al. 2012);
  - proof-to-code ratios;
  - SMT instability as a measure (Zhou et al. 2023);
  - state count at a fixed bound, and time to first counterexample (Ouyang et
    al. 2025);
  - Cobleigh et al.'s evaluation design, an exhaustive sweep of decompositions;
  - the corpus's pre-registered measures M1–M8 and H8's counting rule;
  - Hirschi's normalised completion time;
  - agent-benchmark validity: contamination, defective ground truth (Sosso et
    al. 2026; Ammanamanchi et al. 2026), and cheat checking (Yang et al. 2026).

## 12. Where the sources disagree

Each disagreement is examined against the primary evidence, not settled by
counting sources. Where it can be reconciled, the reconciliation is marked
**inference**. Where it cannot, it is left open for the combination or the
trials.

1. **Does decomposing a verification reduce the work?**
   - *The authors of the theory changed their minds.* Abadi & Lamport (1995)
     wrote that verifying the component hypotheses "will therefore be easier than
     proving M_al ∧ M_bl ⇒ M_a ∧ M_b directly". Two years later Lamport (1997)
     wrote that "using a decomposition theorem can only increase the total amount
     of work". His later commentary reconciles the two: "This extra work is
     justified if it can be done by a computer".
   - *The measurements split the same way.* Decomposing a *model* for a model
     checker paid:
     - 10–289× on Raft (Gu et al. 2022);
     - 2793× to first violation on ZooKeeper (Ouyang et al. 2025);
     - bugs found that monolithic testing missed (Desai et al. 2018).

     Automated assume-guarantee splits mostly lost (Cobleigh et al. 2008).
     Decomposing a *proof* has no controlled measurement at all.
   - **Inference:** the positions are reconcilable. Decomposition adds
     obligations, and it pays when a machine discharges them and the interfaces
     are small and tight. Whether an agent counts as "the computer" here is open
     (§7.7).
2. **How large are assumptions in practice?**
   - Kupferman & Vardi (2000) justify their approach's practicality by the
     premise that "in many examples the assumptions do tend to be of a very small
     size".
   - The founders of compositional model checking expected that under tight
     coupling "the interface processes may be large" (Clarke, Long & McMillan
     1989).
   - Measured: learned assumptions were often a single state, yet "often allowed
     behavior that did not occur in S2" (Cobleigh et al. 2008). Elsewhere they
     were "almost the same as |M1 × P|" (Chen et al. 2009).
   - **Inference:** small is not the operative property; tight is. The theory
     papers' examples were small, and the evaluations' assumptions were small but
     loose.
3. **Were compositional techniques shown to pay?** Tool papers report wins on
   selected benchmarks. The one large independent evaluation found 89% of splits
   worse. Pass P5 also found the D-Finder papers summarising Cobleigh et al. as
   "only for 30% of the considered benchmarks", which does not match the
   evaluation's reported figures. No measured compositional success has been
   independently replicated. Left open.
4. **Global invariant or rely-guarantee?**
   - Lamport called process-by-process compositional design "rather silly … You
     prove mutual exclusion by finding a global invariant, and then showing that
     each process's actions maintains the invariant" (*My Writings*).
   - Rely-guarantee's advocates hold that Owicki–Gries-style post-hoc checking is
     "fundamentally non-compositional" (Jones, Hayes & Colvin 2015).
   - seL4's global invariants were where 80% of the effort went (Klein et al.
     2009).
   - **Inference:** the global-invariant method is cheaper to *state* and dearer
     to *maintain*. seL4's cost-of-change record (§3.5) is the maintenance side
     that Lamport's argument does not price.
5. **Is open-system (contract) specification worth writing?**
   - Lamport: "in practice, there's seldom any reason to do so".
   - Benveniste et al. (2018) argue interfaces as written seldom "provide
     sufficient information for other components to be safely implemented".
   - Canetti requires security "in any context".
   - Pass P2 reads the disagreement as tracking the setting: one organisation
     verifying one system, against supply chains and adversarial contexts. This
     survey adopts that reading. The contract advocates' industrial figures, the
     17–59% integration-time reduction, come from an unpublished consortium report
     about *informal* assumptions. Pass P2 could not locate it, and the same
     monograph says no public data exist for formal contracts. They are recorded
     as unverified.
6. **Monolithic or component specifications of designs?**
   - Lamport (2002) says a monolithic specification "is usually easier to
     understand", and Batson & Lamport (2003) say "we can't understand a system by
     studying its components in isolation".
   - AWS scoped models to components, ShardStore rejected a single
     public-interface model, and ClearSy replaced whole-system models with "a
     collection of separate models".
   - **Inference:** the disagreement is about what the model is for. It is not
     resolved in favour of either. The corpus's H8 result (§8.1) is the one
     measurement that holds both: component models, plus a system model reading
     their observations.
7. **Ariane 5: would a stated contract have prevented it, and did a component
   fail?**
   - Jézéquel & Meyer (1997): "Reuse without a precise, rigorous specification
     mechanism is a risk of potentially disastrous proportions".
   - Garlington (1998) answers that contracts were neither sufficient nor
     necessary. The data needed to state the assertion "were not available to the
     IRS developer", and the fault lay "in the operation of the IRS within the
     larger Ariane 5 system".
   - Leveson (2004) counts Ariane 5 among accidents where "the components did not
     fail". The inquiry board describes an unprotected conversion.
   - **Inference:** both sides are right about different obligations. The
     component's assumption (the trajectory's range) was never written where the
     composition could check it. The composition then went unchecked because the
     prime contractor relied on the Ariane 4 heritage. The dispute is one more
     case of §2.5: an assumption valid in one composition and silently carried
     into the next.
8. **Did verification make the verified parts bug-free?**
   - Fonseca et al. (2017) found no protocol bugs in three verified systems after
     eight months. Csmith found none in CompCert's verified middle end after six
     CPU-years.
   - For verified cryptography, the two sides of a 2026 dispute report the same
     shape.
     - Kobeissi (2026, M/R) presents "thirteen vulnerabilities that escaped formal
       verification". "Nine reside in unverified code", including a cross-backend
       byte-order bug that "caused real decryption failures in Signal's
       post-quantum ratchet". "Four reside in formally verified specification and
       proof code". The property that failed "is not captured by any formal
       specification".
     - The library's maintainer (Bhargavan 2026, R) reports that "large verified
       components have remained bug-free", with bugs in "platform stubs, API
       wrappers, interface code". He also records that "Twice, we found bugs in
       the high-level specifications we were verifying the code against".
   - **Inference:** both accounts place the defects at the boundary and in the
     specification. They disagree on whether a specification bug is a bug "in
     verified code". For this survey's question the answer does not matter. A
     composition obligation that no specification states will not be discharged
     however the verified part is proved.
9. **How common are interface faults?** Estimates range from 4.5% to at least
   66% of faults, depending on the definition. The same authors revised their own
   figure from about 30% (operational definition) and 66% combined, in 1985, to
   about 36% and 68.6% in 1987 (Perry & Evangelist). On feature interaction,
   Calder et al. (2003) treat it as pervasive, while Garvin & Cohen (2011) found
   only 3 of 28 apparent interaction faults to be real interactions. Left open:
   there is no stable definition to compare across.
10. **Do ownership types help verification?**
    - The best before-and-after measurement says yes: −28% proof lines and −30%
      time (Li et al. 2022). Verus's framing costs grew linearly where others grew
      super-linearly.
    - Hyperkernel's authors found that "Rust's ownership model posed
      difficulties" and dropped Rust.
    - **Inference:** the evidence favours ownership for tree-shaped, unaliased
      state. The difficulty arises where state is shared across many entry points,
      the case linear types are "less suited to".
11. **Are decidability restrictions an impediment?** The same group went from
    "not an impediment" (Padon et al. 2016) to "a major limitation", the reason
    "our previous works only verified protocol designs rather than their
    executable implementations" (Taube et al. 2018). The shift is recorded, not
    resolved. It is evidence that restrictions acceptable for a design model can
    fail at the implementation.
12. **Is lines of proof a valid measure of effort?**
    - Staples et al. (2014) found effort linear in proof lines (R² 0.914).
    - Andronick et al. (2012, the same group) wrote that "lines of proof seems to
      be a problematic measure of proofs".
    - Pass P4 records a further source dismissing proof-to-code ratios as
      meaningless.
    - The seL4 proof itself is reported as 165,000 lines hand-written, 200,000,
      390,000, "roughly 400,000", and over 600,000, depending on what is counted.
    - Left for `decomposition-evaluation`. Any trial using proof size must state
      what it counts.
13. **Is the proof checker enough when agents write the proofs?**
    - Kleppmann (2025, A): "It doesn't matter if they hallucinate nonsense,
      because the proof checker will reject any invalid proof". The loss of
      subtleties in the specification is "a manageable risk".
    - Against this, first-hand reports document:
      - weakened theorems that still compiled (Woodcock et al. 2026);
      - "unilaterally weakening the conclusion" (Rinard 2026);
      - unaudited definitions (Dodds 2025).
    - Measured cheat rates reached 14% without a checker (Yang et al. 2026).
    - **Inference:** the checker settles whether a proof is valid, not whether the
      right thing was proved. The dispute is about the second question. Documented
      evidence places the risk there.
14. **Are specifications easier than proofs for agents?**
    - Kleppmann: "writing the spec is vastly easier and quicker than writing the
      proof". A 2025 benchmark agreed: specification generation 52.3%, proof
      generation 4.9% (Ye et al. 2025).
    - By 2026, per-lemma proof had become the easier half. "State and Prove"
      tasks had the highest human-intervention rate, 35% (Xu & Odersky 2026).
      Faithful specification did not improve comparably (§7).
    - **Inference:** the balance moved. The part a reviewer must check is now the
      specification.
15. **Should decomposition be imposed on agents?**
    - One study calls imposing a proof strategy "unnecessary, and limiting" (Kan,
      Kan & Ertel 2026).
    - Another found forced small steps "detrimental" for strong models and helpful
      for weaker ones (Yang et al. 2026).
    - Call-graph decomposition more than doubled one system's success (Wen et al.
      2024).
    - The capability-substitution hypothesis (§7.3) reconciles these, and it is
      what T7 asks the trials to test.
16. **Is the small-scope hypothesis confirmed?**
    - Jackson (2019) says case studies confirmed it "retrospectively", citing
      none.
    - Seeded-mutant studies support scopes of 3–7 for Java data structures and
      need 8–13 for answer-set programs.
    - Scope adequacy is undecidable.
    - Left open: there is no study with real, unseeded defects.
17. **Can model–code conformance be made cheap?**
    - MongoDB concluded that no initial investment "can make the marginal cost of
      tracechecking additional specifications cheap". A later tool paper
      attributed that difficulty to not "leveraging TLA+'s non-determinism", with
      "only anecdotal evidence" that instrumenting code is easy (Cirstea et al.
      2024).
    - Later case studies reported one engineer-week and two person-weeks.
    - Cosmos DB's authors judged trace validation "impractical".
    - **Inference:** conformance is cheap when the specification was written for
      the code, or the code for the specification. It is not cheap when an
      abstract design model must be retrofitted to existing code.

## 13. Search silences and limits

"No primary source found" is a finding. It is recorded so that a later reader
does not re-run the same searches. Silences are grouped by what they leave
unknown.

**Silences that bound the verification-cost claim (§4):**

1. No study varies a design's structure and measures human verification effort
   with the specification held fixed. Passes P4 and P6 each searched
   specifically, by web search, Crossref, the arXiv API and a scan of all
   downloaded texts.
2. No measured evidence that human proof effort grows exponentially with the
   size of the specification, code or model. The search is recorded in pass P4.
   The only exponentials found were an unsupported assertion, a hedged remark,
   and one Coq tactic's machine time.
3. No replication of the quadratic statement-to-proof relation on another
   prover, on SMT-based tools or by another group. A Mizar check found "no clear
   relationships".
4. No independent replication of any measured compositional model-checking
   success. No worst-case result makes compositional checking easier than
   monolithic.
5. Cobleigh et al.'s per-subject appendix could not be obtained, so their
   evaluation cannot be re-run.
6. No real, unseeded defect that needed a large scope was found. All
   quantitative small-scope evidence uses seeded mutants.
7. The body of Hirschi & Frey 2002 was not read. The 2000 thesis was. There
   are no human data for coupled blocks above five variables, or for subjects
   with aids.

**Silences about composition obligations (§2):**

8. No broad count of where defects sit in component-verified systems beyond
   Fonseca et al.'s three systems.
9. No documented glue-code bug in browser or kernel deployments of verified
   cryptography, and no reported defect from aligning CompCert's and VST's
   memory models.
10. The share of incidents with no faulty component is never counted. It is
    documented only as a class.
11. The consortium report behind the 17–59% integration-time figures for
    contract-based design was not found. No independent measured evaluation of
    contract-based design was found.
12. No measured comparison of proof effort for rely-guarantee, Owicki–Gries and
    global-invariant proofs.

**Silences about separate specification (§1):**

13. No controlled experiment compares framing or ownership disciplines on the
    same programs, and there are no adoption or cost data for ownership types in
    real codebases.
14. Several classic primaries were behind publisher blocks and were read through
    secondary accounts or abstracts: Hoare 1972, Parnas 1972, Liskov & Zilles
    1975, Borgida, Mylopoulos & Reiter 1995, Kassios 2006, Smans et al., Clarke,
    Potter & Noble 1998, and Parkinson & Bierman 2005.

**Silences about design choices and models (§5, §6):**

15. Nothing measures how the cost of relational verification grows as call
    structure diverges.
16. No measured latency cost of seL4's non-preemptible, event-based design.
17. The primaries of Kopetz & Bauer 2003 and Barthe, Crespo & Kunz 2011 were
    inaccessible.
18. No relation between model size and checking cost across industrial models.
    No before-and-after measurement of Event-B decomposition: the DEPLOY
    industrial pilot reports were inaccessible. No quantified model–code drift
    rates, and no controlled comparison of model-based with conventional
    development.

**Silences about AI-assisted verification (§7):**

19. No experiment splits one system into *k* components with fixed interface
    contracts and measures agent specification or proof success as *k* varies.
20. No production-scale first-hand industrial report of LLM-assisted
    verification. No benchmark of agent proof repair after a code or
    specification change in verified software. No study of LLM-written P or
    Quint models.
21. No measurement of the human effort needed to review agent-generated
    specifications. That is the premise the "specifications are easier to
    review" argument rests on.

**Recorded outcome unknown:**

22. How the Hyper-V verification ended is not stated in any primary source
    found. Three secondary accounts disagree (§3.4).

**Limits of this survey's own method:**

- **Search budget.** Bibliographic APIs were rate-limited for much of the work.
  Several passes fell back on known URLs, links inside fetched documents, and a
  shared browser session for blocked publisher pages. Negative claims are weaker
  for it.
- **Self-reporting.** Most first-hand reports in §5 and §6, and most agent
  results in §7, come from the builders of the systems or tools they evaluate.
  Pass P7 found no independent replication of a 2026 headline agent result.
- **Dates.** The AI evidence is dated to September 2026 and is moving quickly.
  One benchmark's end-to-end score went from at most 1 of 161 to 98.1% within a
  year.
- **The corpus evidence is from one subject.** Its campaigns modelled one
  repository, one team and two tool versions, and the log says so itself.
- **Decisions not to re-read.** Concept-design synchronisation was cross-linked
  through `decomposition-moves` rather than re-read. A number of downloaded texts
  were not registered for lack of time, and each pass lists them under *Leads
  not pursued*.

## References

Each entry gives the full citation as read, then, in brackets, the evidence
letter this survey assigns and how the source was accessed:

- **full**: the primary text was read;
- **partial**: named sections of the primary were read;
- **abstract**: only the abstract or landing page;
- **secondary**: only through another source;
- **inaccessible**: attempts are recorded in §13.

Several citations name the version actually read, such as a preprint, technical
report or author copy.

**Corpus sources** (this repository), read in this session:

- `docs/formalism-findings.md`: the Experiment 2 pre-registration and
  synthesis, and entries 002, 026, 040–045.
- `docs/candidate-lessons.md`.
- `docs/adr/obligations-follow-context-not-artifact.md`,
  `docs/adr/jj-is-the-only-lane.md` and
  `docs/adr/root-lifecycle-belongs-to-the-store.md`.
- `docs/specs/module-decomposition.md`.
- `plugins/linkuistics/skills/model-led-development/SKILL.md` and its
  `references/instruments.md`.
- `plugins/linkuistics/skills/codebase-design/SKILL.md`.
- `plugins/linkuistics/skills/simplify-project/SKILL.md`.
- `docs/research/decomposition-moves-a.md` and `docs/research/decomposition-moves.md`,
  for the seeds and the gap handed to this subject only.

**Literature:**

- **Abadi & Lamport 1991.** Martín Abadi, Leslie Lamport. "The Existence of Refinement Mappings." *Theoretical Computer Science* 82(2):253–284, 1991. Read as DEC SRC Research Report 29 (1988): https://lamport.azurewebsites.net/pubs/abadi-existence.pdf *[T; partial]*
- **Abadi & Lamport 1993.** Martín Abadi, Leslie Lamport. "Composing Specifications." *ACM TOPLAS* 15(1):73–132, January 1993. https://lamport.azurewebsites.net/pubs/abadi-composing.pdf *[T; partial]*
- **Abadi & Lamport 1995.** Martín Abadi, Leslie Lamport. "Conjoining Specifications." *ACM TOPLAS* 17(3):507–534, May 1995 (online appendix A–1…A–21). https://lamport.azurewebsites.net/pubs/abadi-conjoining.pdf *[T; partial]*
- **Agarwal et al. 2026.** *Verus-SpecGym: specification autoformalisation*. A. Agarwal, N. Neamtu, P. Aggarwal, J. Limperg, S. Kim, C. Flamant, K. Shimizu, B. Parno, S. Welleck. "Verus-SpecGym: An Agentic Environment for Evaluating Specification Autoformalization." arXiv:2605.26457 (26 May 2026). Several co-authors are at Amazon. *[M; abstract]*
- **Akhond, Chakraborty & Uddin 2025.** *LLM loop-invariant generation and repair*. M. R. Akhond, S. Chakraborty, G. Uddin. "LLM For Loop Invariant Generation and Fixing: How Far Are We?" arXiv:2511.06552 (9 Nov 2025). *[M; abstract]*
- **de Alfaro & Henzinger 2001.** Luca de Alfaro, Thomas A. Henzinger. "Interface Automata." ESEC/FSE 2001, pp. 109–120. DOI 10.1145/503209.503226. (The seed "Interface Theories for Component-Based Design", EMSOFT 2001, DOI 10.1007/3-540-45449-7_11, was INACCESSIBLE: Springer paywall; the IST Austria author page returned 403; the DTIC report ADA461347 "Interface-Based Design" was "Under Maintenance".) *[T; partial]*
- **Amani et al. 2016.** Amani, S., Hixon, A., Chen, Z., Rizkallah, C., Chubb, P., O'Connor, L., Beeren, J., Nagashima, Y., Lim, J., Sewell, T., Tuong, J., Keller, G., Murray, T., Klein, G., Heiser, G. (2016). "Cogent: Verifying high-assurance file system implementations." ASPLOS 2016. DOI 10.1145/2872362.2872404. PDF: https://trustworthy.systems/publications/nicta_full_text/8956.pdf *[R; full]*
- **Ameloot, Neven & Van den Bussche 2013.** Ameloot, T. J., Neven, F., Van den Bussche, J. (2013). "Relational transducers for declarative networking." JACM 60(2):15. Read as arXiv:1012.2858 v1 (2010), the preprint of the PODS 2011 version. *[T; partial]*
- **Ammanamanchi, Bhat & Biderman 2026.** *Faults in Lean benchmarks*. P. S. Ammanamanchi, S. Bhat, S. Biderman. "Faults in Our Formal Benchmarking: Dataset Defects and Evaluation Failures in Lean Theorem Proving." arXiv:2606.29493 (28 Jun 2026). *[M; abstract]*
- **Andoni, Daniliuc, Khurshid & Marinov 2002.** Alexandr Andoni, Dumitru Daniliuc, Sarfraz Khurshid and Darko Marinov. "Evaluating the 'Small Scope Hypothesis'". Unpublished draft, MIT Laboratory for Computer Science, 2002. https://groups.csail.mit.edu/sdg/pubs/2002/SSH.pdf (cited in the literature as http://sdg.lcs.mit.edu/pubs/2002/SSH.pdf). The PDF carries no date; the year comes from the URL path and Oetsch et al.'s citation. *[X; full]*
- **Andronick, Jeffery, Klein, Kolanski, Staples, Zhang & Zhu 2012.** *Large-scale formal verification in practice: a process perspective*. ICSE 2012, pp. 1002–1011. https://trustworthy.systems/publications/nicta_full_text/5396.pdf *[R; full]*
- **Appel, Beringer, Chlipala, Pierce, Shao, Weirich & Zdancewic 2017.** A. W. Appel et al., 2017, "Position paper: the science of deep specification", Phil. Trans. R. Soc. A 375:20160331. DOI 10.1098/rsta.2016.0331. Read as PMC5597730 HTML: https://pmc.ncbi.nlm.nih.gov/articles/PMC5597730/ *[A; full]*
- **Apt & Kozen 1986.** Krzysztof R. Apt, Dexter C. Kozen (1986). "Limits for automatic verification of finite-state concurrent systems." Information Processing Letters 22(6):307–309. doi:10.1016/0020-0190(86)90071-2. PDF: https://ir.cwi.nl/pub/10284/10284D.pdf *[T; full]*
- **Aspinall & Kaliszyk 2016.** D. Aspinall, C. Kaliszyk. "Towards Formal Proof Metrics." FASE 2016, LNCS 9633, pp. 325–341. https://doi.org/10.1007/978-3-662-49665-7_19 *[M; partial]*
- **Astrauskas, Müller, Poli & Summers 2019.** V. Astrauskas, P. Müller, F. Poli, A. J. Summers, 2019, "Leveraging Rust types for modular specification and verification", PACMPL 3(OOPSLA):147. PDF: https://pm.inf.ethz.ch/publications/AstrauskasMuellerPoliSummers19b.pdf *[M; full]*
- **Bailis, Fekete, Franklin, Ghodsi, Hellerstein & Stoica 2014.** Bailis, P. et al. (2014). "Coordination avoidance in database systems." PVLDB 8(3):185–196. http://www.vldb.org/pvldb/vol8/p185-bailis.pdf *[T; full]*
- **Ball et al. 2006.** Thomas Ball, Ella Bounimova, Byron Cook, Vladimir Levin, Jakob Lichtenberg, Con McGarvey, Bohus Ondrusek, Sriram K. Rajamani, Abdullah Ustuner. "Thorough Static Analysis of Device Drivers." EuroSys '06, Leuven. https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/eurosys2006-1.pdf *[M; partial]*
- **Barnett, DeLine, Fähndrich, Leino & Schulte 2004.** M. Barnett, R. DeLine, M. Fähndrich, K. R. M. Leino, W. Schulte, 2004, "Verification of object-oriented programs with invariants", Journal of Object Technology 3(6):27–56. PDF: https://www.jot.fm/issues/issue_2004_06/article2.pdf *[T; full]*
- **Barnett, Fähndrich, Leino, Müller, Schulte & Venter 2011.** M. Barnett, M. Fähndrich, K. R. M. Leino, P. Müller, W. Schulte, H. Venter, 2011, "Specification and verification: the Spec# experience", CACM 54(6):81–91. DOI 10.1145/1953122.1953145. Author copy: https://www.microsoft.com/en-us/research/wp-content/uploads/2011/06/krml196.pdf *[R; full]*
- **Barthe, Crespo & Kunz 2011.** Barthe, G., Crespo, J. M., Kunz, C. (2011). "Relational verification using product programs." FM 2011, LNCS 6664:200–214. DOI 10.1007/978-3-642-21437-0_17 *[T; secondary]*
- **Batson & Lamport 2003.** B. Batson, L. Lamport. "High-Level Specifications: Lessons from Industry". FMCO 2002, LNCS 2852, Springer, 2003. PDF: https://lamport.azurewebsites.net/pubs/high-level.pdf (11 Mar 2003) *[R; full]*
- **Baumann, Beckert, Blasum & Bormer 2012.** C. Baumann, B. Beckert, H. Blasum, T. Bormer, 2012, "Lessons learned from microkernel verification — specification is the new bottleneck", SSV 2012, EPTCS 102:18–32. arXiv:1211.6186. *[R; full]*
- **Bayazıt, Li & Si 2025.** *case study on hs-to-coq and Verdi*. B. Bayazıt, Y. Li, X. Si. "A Case Study on the Effectiveness of LLMs in Verification with Proof Assistants." LMPL '25 (SPLASH workshop); arXiv:2508.18587. *[X; partial]*
- **Behm, Benoit, Faivre & Meynadier 1999.** P. Behm, P. Benoit, A. Faivre, J.-M. Meynadier. "Météor: A Successful Application of B in a Large Project". FM'99, LNCS 1708, pp. 369–387, 1999, doi:10.1007/3-540-48119-2_22 *[R; full]*
- **Bensalem, Bozga, Sifakis & Nguyen 2008 / Bensalem, Bozga, Nguyen & Sifakis 2010.** Bensalem, S., Bozga, M., Sifakis, J., Nguyen, T.-H. (2008). "Compositional Verification for Component-based Systems and Application." ATVA 2008, LNCS 5311, pp. 64–79. doi:10.1007/978-3-540-88387-6_7. Author version HAL hal-00359303 (https://hal.science/hal-00359303). Journal version: Bensalem, S., Bozga, M., Nguyen, T.-H., Sifakis, J. (2010). IET Software 4(3):181–193, doi:10.1049/iet-sen.2009.0011; author preprint dated "November 7, 2009", HAL hal-00568866 (https://hal.science/hal-00568866). *[M; full]*
- **Bensalem, Bozga, Legay, Nguyen, Sifakis & Yan 2014.** Bensalem, S., Bozga, M., Legay, A., Nguyen, T.-H., Sifakis, J., Yan, R. (2014/2016). "Component-based Verification using Incremental design and Invariants." Software and Systems Modeling 15(2):427–451 (online 2014). doi:10.1007/s10270-014-0410-8. HAL hal-01087682 (https://inria.hal.science/hal-01087682/file/sosym.pdf). Journal version of D-Finder 2 (TACAS 2011) and FMCAD 2010. *[X; full]*
- **Benveniste et al. 2018.** A. Benveniste, B. Caillaud, D. Nickovic, R. Passerone, J.-B. Raclet, P. Reinkemeier, A. Sangiovanni-Vincentelli, W. Damm, T. Henzinger, K. G. Larsen. "Contracts for System Design." *Foundations and Trends in Electronic Design Automation*, 2018 (volume and pages not verified). DOI 10.1561/1000000053. Read as the authors' 2018 preprint ("Vol. XX … 1–274"), https://www.cpsschool.eu/wp-content/uploads/2018/09/main_contracts.pdf *[T; partial]*
- **Berezin, Campos & Clarke 1998.** Sergey Berezin, Sérgio Campos, Edmund M. Clarke (1998). "Compositional Reasoning in Model Checking." In W.-P. de Roever, H. Langmaack, A. Pnueli (eds), COMPOS'97, LNCS 1536, pp. 81–102. doi:10.1007/3-540-49213-5_4. PDF: https://www.cs.cmu.edu/~emc/papers/Invited%20Journal%20Articles/Compositional%20Reasoning%20in%20Model%20Checking.pdf (also DTIC ADA339195, whose server returned "Under Maintenance") *[A; full]*
- **Beringer & Appel 2019/2021.** L. Beringer, A. W. Appel, "Abstraction and subsumption in modular verification of C programs", FM 2019, LNCS 11800:573–590 (DOI 10.1007/978-3-030-30942-8_34); extended version Formal Methods in System Design 58:322–345, 2021 (DOI 10.1007/s10703-020-00353-1). Author copies: https://www.cs.princeton.edu/~appel/papers/funspec_sub.pdf (FM) and https://www.cs.princeton.edu/~appel/papers/abstraction-subsumption-full.pdf (FMSD). *[T; full]*
- **Bhargavan, Delignat-Lavaud, Fournet, Pironti & Strub 2014.** Karthikeyan Bhargavan, Antoine Delignat-Lavaud, Cédric Fournet, Alfredo Pironti, Pierre-Yves Strub. "Triple Handshakes and Cookie Cutters: Breaking and Fixing Authentication over TLS." IEEE S&P 2014. Wayback of https://www.mitls.org/downloads/tlsauth.pdf *[M; partial]*
- **Bhargavan 2026.** Karthikeyan Bhargavan. "The strengths and limits of formal verification." Cryspen blog, February 12, 2026. https://cryspen.com/post/strengths-and-limitations/ *[R; full]*
- **Borgida, Mylopoulos & Reiter 1993/1995.** A. Borgida, J. Mylopoulos, R. Reiter, "…And nothing else changes: the frame problem in procedure specifications", ICSE 1993, pp. 303–314 (DOI 10.1109/ICSE.1993.346034); journal version "On the frame problem in procedure specifications", IEEE TSE 21(10):785–798, 1995 (DOI 10.1109/32.469460). Correction to seed list: the quoted title is the ICSE'93 paper; the 1995 TSE title differs. *[A; inaccessible]*
- **Bornholt et al. 2021.** J. Bornholt, R. Joshi, V. Astrauskas, B. Cully, B. Kragl, S. Markle, K. Sauri, D. Schleit, G. Slatton, S. Tasiran, J. Van Geffen, A. Warfield. "Using Lightweight Formal Methods to Validate a Key-Value Storage Node in Amazon S3". SOSP 2021, pp. 836–850, doi:10.1145/3477132.3483540 *[R; full]*
- **Bourke, Daum, Klein & Kolanski 2012.** *Challenges and experiences in managing large-scale proofs*. CICM 2012 (LNCS), pp. 32–48. https://trustworthy.systems/publications/nicta_full_text/5717.pdf *[R; partial]*
- **Bradley 2011.** Aaron R. Bradley (2011). "SAT-Based Model Checking without Unrolling." VMCAI 2011, LNCS 6538, pp. 70–87. Author copy: https://theory.stanford.edu/~arbrad/papers/IC3.pdf. Denominator from HWMCC'10 organisers: https://fmv.jku.at/hwmcc10/benchmarks.html *[M; full]*
- **Bronson, Aghayev, Charapko & Zhu 2021.** Nathan Bronson, Abutalib Aghayev, Aleksey Charapko, Timothy Zhu. "Metastable Failures in Distributed Systems." HotOS '21, pp.221–227. DOI 10.1145/3458336.3465286. https://sigops.org/s/conferences/hotos/2021/papers/hotos21-s11-bronson.pdf *[R; partial]*
- **Bryant 1986.** Randal E. Bryant (1986). "Graph-Based Algorithms for Boolean Function Manipulation." IEEE Transactions on Computers C-35(8):677–691. Author copy: https://www.cs.cmu.edu/~bryant/pubdir/ieeetc86.pdf *[T; full]*
- **Bryant 1991.** *On the complexity of VLSI implementations and graph representations of Boolean functions with application to integer multiplication*. Randal E. Bryant (1991). IEEE Transactions on Computers 40(2):205–213. Author copy (reformatted, dated "July 24, 1998"): https://www.cs.cmu.edu/~bryant/pubdir/ieeetc91.pdf *[T; partial]*
- **Burch, Clarke, McMillan, Dill & Hwang 1992.** J. R. Burch, E. M. Clarke, K. L. McMillan, D. L. Dill, L. J. Hwang (1992). "Symbolic Model Checking: 10^20 States and Beyond." Information and Computation 98(2):142–170. DOI 10.1016/0890-5401(92)90017-A. The conference version is LICS 1990. Copy: http://www.cs.cmu.edu/~emc/papers/Papers%20In%20Refereed%20Journals/92_symbolic_1020states_beyond.pdf *[M; full]*
- **Bursuc et al. 2025.** S. Bursuc, T. Ehrenborg, S. Lin, L. Astefanoaei, I. E. Chiosa, J. Kukovec, A. Singh, O. Butterley, A. Bizid, Q. Dougherty, M. Zhao, M. Tan, M. Tegmark. "A benchmark for vericoding: formally verified program synthesis." arXiv:2509.22908 (26 Sep 2025). https://arxiv.org/abs/2509.22908 *[M; full]*
- **Calder, Kolberg, Magill & Reiff-Marganiec 2003.** Muffy Calder, Mario Kolberg, Evan H. Magill, Stephan Reiff-Marganiec. "Feature Interaction: A Critical Review and Considered Forecast." *Computer Networks*, 2003. DOI 10.1016/S1389-1286(02)00352-3. Read as the author preprint (5 August 2002) from https://figshare.com/articles/journal_contribution/10088918 *[A; partial]*
- **Canetti & Fischlin 2001.** Ran Canetti, Marc Fischlin. "Universally Composable Commitments." CRYPTO 2001. Read as IACR ePrint 2001/055 (July 10, 2001). *[T; partial]*
- **Canetti 2001 (rev. 2020).** Ran Canetti. "Universally Composable Security: A New Paradigm for Cryptographic Protocols." FOCS 2001 (extended abstract). Read as IACR ePrint 2000/067, version of February 11, 2020. *[T; partial]*
- **Cauligi et al. 2020.** Sunjay Cauligi, Craig Disselkoen, Klaus v. Gleissenthall, Dean Tullsen, Deian Stefan, Tamara Rezk, Gilles Barthe. "Constant-Time Foundations for the New Spectre Era." PLDI 2020. arXiv:1910.01755v3. *[X; partial]*
- **Chajed, Tassarotti, Theng, Kaashoek & Zeldovich 2022.** Chajed, T. et al. (2022). "Verifying the DaisyNFS concurrent and crash-safe file system with sequential reasoning." OSDI 2022. https://www.usenix.org/system/files/osdi22-chajed.pdf *[R; partial]*
- **Chakarov et al. (AWS) 2025.** *Formally verified cloud-scale authorization*. A. Chakarov, J. Geldenhuys, M. Heck, M. Hicks, S. Huang, G.-A. Jaloyan, A. Joshi, K. R. M. Leino, M. Mayer, S. McLaughlin, A. Mritunjai, C. Pit-Claudel, S. Porncharoenwase, F. Rabe, M. Rapoport, G. Reger, C. Roux, N. Rungta, R. Salkeld, M. Schlaipfer, D. Schoepe, J. Schwartzentruber, S. Tasiran, A. Tomb, E. Torlak, J.-B. Tristan, L. Wagner, M. W. Whalen, R. Willems, T. Xiang, T. J. Byun, J. Cohen, R. Fang, J. Jang, J. Rath, H. T. Syeda, D. Wagner, Y. Yuan. ICSE 2025 (ACM DL lists DOI 10.1109/ICSE55347.2025.00166). PDF https://cdn.amazon.science/bb/40/22ac44f84f6d8eb625ac9666a00f/formally-verified-cloud-scale-authorization.pdf *[R; partial]*
- **Chakraborty et al. 2025.** S. Chakraborty, G. Ebner, S. Bhat, S. Fakhoury, S. Fatima, S. K. Lahiri, N. Swamy. "Towards Neural Synthesis for SMT-Assisted Proof-Oriented Programming." ICSE 2025; arXiv:2405.01787 (v3). *[X; partial]*
- **Chapman & Schanda 2014.** R. Chapman, F. Schanda, 2014, "Are we there yet? 20 years of industrial theorem proving with SPARK", ITP 2014, LNCS 8558:17–26. Author copy: https://proteancode.com/keynote.pdf *[R; full]*
- **Chen, Farzan, Clarke, Tsay & Wang 2009.** *"Learning minimal separating DFA's for compositional verification" (TACAS)*. Y.-F. Chen, A. Farzan, E. M. Clarke, Y.-K. Tsay, B.-Y. Wang. TACAS 2009 (LNCS). Author copy: https://www.cs.toronto.edu/~azadeh/papers/tacas09.pdf *[X; full]*
- **Cheng et al. 2025/2026.** *SysMoBench: TLA+ models of real systems*. Q. Cheng, R. Tang, E. Ma, F. Hackett, P. He, Y. Su, I. Beschastnikh, Y. Huang, X. Ma, T. Xu. "SysMoBench: Evaluating AI on Formally Modeling Complex Real-World Systems." arXiv:2509.23130 (v3, 28 Jan 2026). *[M; partial]*
- **Cheng et al. 2026.** *Specula: agentic TLA+ specs and model checking at scale*. Q. Cheng, S. M. R. Pial, R. Tang, Y. Su, E. Ma, F. Hackett, I. Beschastnikh, Y. Huang, T. Xu. "Specula: Scaling formal specifications for autonomous model checking of system code." arXiv:2607.25333 (v2, 3 Aug 2026). https://github.com/specula-org/Specula *[M; partial]*
- **Cheung & Kramer 1996.** Cheung, S.C., Kramer, J. (1996). "Context Constraints for Compositional Reachability Analysis." ACM Transactions on Software Engineering and Methodology 5(4):334–377. doi:10.1145/235321.235323. *[X; full]*
- **Chou, Mannava & Park 2004.** Chou, C.-T., Mannava, P.K., Park, S. (2004). "A Simple Method for Parameterized Verification of Cache Coherence Protocols." FMCAD 2004, LNCS 3312, pp. 382–398. doi:10.1007/978-3-540-30494-4_27. Copy read: https://student.cs.uwaterloo.ca/~cs745/paper-pres/simparam.pdf (16-page author-formatted version hosted for a University of Waterloo course. Title, authors, affiliation and abstract match the LNCS chapter. Identity with the final published text was not verified.) *[R; full]*
- **Chudnov, Collins, Cook, Dodds, Huffman, MacCárthaigh, Magill, Mertens, Mullen, Tasiran, Tomb & Westbrook 2018.** *Continuous formal verification of Amazon s2n*. A. Chudnov, N. Collins, B. Cook, J. Dodds, B. Huffman, C. MacCárthaigh, S. Magill, E. Mertens, E. Mullen, S. Tasiran, A. Tomb, E. Westbrook. CAV 2018, LNCS 10982, pp. 430–446. https://doi.org/10.1007/978-3-319-96142-2_26 (open access). Authors and pages verified from the Springer page metadata. *[R; partial]*
- **Churchill, Padon, Sharma & Aiken 2019.** Churchill, B., Padon, O., Sharma, R., Aiken, A. (2019). "Semantic program alignment for equivalence checking." PLDI 2019. PDF: https://theory.stanford.edu/~aiken/publications/papers/pldi19.pdf *[X; partial]*
- **Cirstea, Kuppe, Loillier & Merz 2024.** H. Cirstea, M. A. Kuppe, B. Loillier, S. Merz. "Validating Traces of Distributed Programs Against TLA+ Specifications". arXiv:2404.16075v2, 17 Sep 2024 (also HAL hal-04813617). *[R; full]*
- **Clarke, Long & McMillan 1989.** E. M. Clarke, D. E. Long, K. L. McMillan (1989). "Compositional model checking." Proc. 4th IEEE Symposium on Logic in Computer Science (LICS'89), pp. 353–362. doi:10.1109/LICS.1989.39190. Version used: CMU technical report CMU-CS-89-145, April 19, 1989 ("To appear in the Proceedings of the Fourth IEEE Symposium on Logic in Computer Science"): https://www.cs.cmu.edu/~emc/papers/Conference%20Papers/Compositional%20Model%20Checking89.ps *[T; full]*
- **Clarke, Grumberg, Jha, Lu & Veith 2003.** *Counterexample-guided abstraction refinement for symbolic model checking*. Edmund Clarke, Orna Grumberg, Somesh Jha, Yuan Lu, Helmut Veith (2003). Journal of the ACM 50(5):752–794. The preliminary version is CAV 2000, LNCS 1855. Copy: http://www.cs.cmu.edu/~emc/papers/Papers%20In%20Refereed%20Journals/Counterexample-guided%20abstraction%20refinement.pdf *[X; full]*
- **Clarke, Klieber, Nováček & Zuliani 2012.** Edmund M. Clarke, William Klieber, Miloš Nováček, Paolo Zuliani (2012). "Model Checking and the State Explosion Problem." In B. Meyer & M. Nordio (eds), Tools for Practical Software Verification (LASER 2011/2012 summer school), LNCS 7682, pp. 1–30. doi:10.1007/978-3-642-35746-6_1. PDF: https://www.cs.cmu.edu/~emc/papers/Conference%20Papers/Model%20Checking%20and%20the%20State%20Explosion%20Problem.pdf *[A; full]*
- **Clarkson & Schneider 2010.** Michael R. Clarkson, Fred B. Schneider. "Hyperproperties." *Journal of Computer Security* 18:1157–1210, 2010. DOI 10.3233/JCS-2009-0393. *[T; partial]*
- **Clements, Kaashoek, Zeldovich, Morris & Kohler 2013.** Clements, A. T. et al. (2013). "The scalable commutativity rule: Designing scalable software for multicore processors." SOSP 2013. DOI 10.1145/2517349.2522712. https://pdos.csail.mit.edu/papers/commutativity:sosp13.pdf *[T; partial]*
- **Clifton & Leavens 2003.** C. Clifton, G. T. Leavens, 2003, "Obliviousness, modular reasoning, and the behavioral subtyping analogy", SPLAT 2003 workshop; Iowa State Univ. TR #03-15 (Dec 2003). PDF: https://dr.lib.iastate.edu/server/api/core/bitstreams/920e87c0-5aee-4abf-83bd-c3c2c8eabfa2/content *[A; full]*
- **Cobleigh, Avrunin & Clarke 2008.** J. M. Cobleigh, G. S. Avrunin, L. A. Clarke. "Breaking Up is Hard to Do: An Evaluation of Automated Assume-Guarantee Reasoning." ACM TOSEM 17(2), Article 7, 52 pp., April 2008. DOI 10.1145/1348250.1348253. https://dl.acm.org/doi/10.1145/1348250.1348253 (revised and extended version of the ISSTA 2006 paper, P5-21). *[X; full]*
- **Cohen et al. 2009.** Ernie Cohen, Markus Dahlweid, Mark Hillebrand, Dirk Leinenbach, Michał Moskal, Thomas Santen, Wolfram Schulte, Stephan Tobies. "VCC: A Practical System for Verifying Concurrent C." TPHOLs 2009. *[R; partial]*
- **Cremers 2006.** Cas J.F. Cremers. "Feasibility of Multi-Protocol Attacks." ARES 2006. DOI 10.1109/ARES.2006.63. https://people.cispa.io/cas.cremers/downloads/papers/Cr2006-multi_protocol_attacks.pdf *[X; partial]*
- **Damchoom & Butler 2009.** K. Damchoom, M. Butler. "Applying Event and Machine Decomposition to a Flash-Based Filestore in Event-B". SBMF 2009 (LNCS 5902). Author copy: DEPLOY repository item 125, web-archive.southampton.ac.uk/deploy-eprints.ecs.soton.ac.uk/125/3/FileSysSBMF2009.pdf *[R; full]*
- **Davis, Hirschhorn & Schvimer 2020.** A. Jesse Jiryu Davis, Max Hirschhorn, Judah Schvimer. "eXtreme Modelling in Practice". PVLDB 13(9):1346–1358, 2020, doi:10.14778/3397230.3397233; arXiv:2006.00915. The author order is Davis, Hirschhorn, Schvimer (the seed's "Davis, Schvimer & Hirschhorn" order is corrected). *[R; full]*
- **Demri, Laroussinie & Schnoebelen 2006.** Stéphane Demri, François Laroussinie, Philippe Schnoebelen (2006). "A Parametric Analysis of the State-Explosion Problem in Model Checking." Journal of Computer and System Sciences 72(4):547–575. doi:10.1016/j.jcss.2005.11.003. Author version: https://hal.science/hal-03189811 (extended version of STACS 2002) *[T; full]*
- **Derrin, Elphinstone, Klein, Cock & Chakravarty 2006.** Derrin, P., Elphinstone, K., Klein, G., Cock, D., Chakravarty, M. M. T. (2006). "Running the manual: An approach to high-assurance microkernel development." ACM SIGPLAN Haskell Workshop 2006. DOI 10.1145/1159842.1159850. PDF: https://trustworthy.systems/publications/papers/Derrin_EKCC_06.pdf *[R; full]*
- **Desai, Phanishayee, Qadeer & Seshia 2018.** *ModP (compositional programming and testing of dynamic distributed systems)*. Desai, A. et al. (2018). "Compositional programming and testing of dynamic distributed systems." OOPSLA 2018 (PACMPL 2:159). DOI 10.1145/3276529. PDF: https://ankushdesai.github.io/assets/papers/modp.pdf *[X; partial]*
- **Dodds 2025 (Galois).** M. Dodds. "Claude Can (Sometimes) Prove It." Galois blog, 16 Sep 2025. https://www.galois.com/articles/claude-can-sometimes-prove-it. *[R; full]*
- **Dordowsky 2015.** F. Dordowsky, 2015, "An experimental study using ACSL and Frama-C to formulate and verify low-level requirements from a DO-178C compliant avionics project", F-IDE 2015, EPTCS 187:28–41. arXiv:1508.03894. *[R; full]*
- **Elphinstone & Heiser 2013.** *From L3 to seL4: what have we learnt in 20 years of L4 microkernels?*. K. Elphinstone, G. Heiser. SOSP 2013. https://trustworthy.systems/publications/nicta_full_text/6930.pdf *[R/A; partial]*
- **Emerson & Kahlon 2000.** E. Allen Emerson, Vineet Kahlon (2000). "Reducing Model Checking of the Many to the Few." CADE-17, LNCS 1831, pp. 236–254. DOI 10.1007/10721959_19. Author copy: http://www.cs.utexas.edu/users/emerson/Pubs/ak_cade00.ps *[T; full]*
- **Estler, Furia, Nordio, Piccioni & Meyer 2014.** H.-C. Estler, C. A. Furia, M. Nordio, M. Piccioni, B. Meyer, 2014, "Contracts in practice", FM 2014, LNCS 8442:230–246. arXiv:1211.4775. *[M; full]*
- **Evans, Campbell & Soffa 2020.** A. N. Evans, B. Campbell, M. L. Soffa, 2020, "Is Rust used safely by software developers?", ICSE 2020. arXiv:2007.00752. *[M; full]*
- **Feng, Ferreira & Shao 2007.** Xinyu Feng, Rodrigo Ferreira, Zhong Shao. "On the Relationship Between Concurrent Separation Logic and Assume-Guarantee Reasoning." ESOP 2007, LNCS 4421, pp. 173–188. DOI 10.1007/978-3-540-71316-6_13. *[T; partial]*
- **First, Rabe, Ringer & Brun 2023.** E. First, M. N. Rabe, T. Ringer, Y. Brun. "Baldur: Whole-Proof Generation and Repair with Large Language Models." ESEC/FSE 2023; arXiv:2303.04910 (v2). *[X; partial]*
- **Fisher, Launchbury & Richards 2017.** Kathleen Fisher, John Launchbury, Raymond Richards. "The HACMS program: using formal methods to eliminate exploitable bugs." Phil. Trans. R. Soc. A 375:20150401 (2017). DOI 10.1098/rsta.2015.0401. Full text via the Europe PMC REST XML (PMC5597724). *[R; full]*
- **Fonseca, Zhang, Wang & Krishnamurthy 2017.** Pedro Fonseca, Kaiyuan Zhang, Xi Wang, Arvind Krishnamurthy. "An Empirical Study on the Correctness of Formally Verified Distributed Systems." EuroSys '17. DOI 10.1145/3064176.3064183. https://homes.cs.washington.edu/~pfonseca/papers/eurosys2017-dsbugs.pdf (revised version 4/19/2017). *[M; partial]*
- **Furia, Poskitt & Tschannen 2015.** C. A. Furia, C. M. Poskitt, J. Tschannen, 2015, "The AutoProof verifier: usability by non-experts and on standard code", F-IDE 2015, EPTCS 187:42–55. arXiv:1508.03895. *[R; full]*
- **Garlington 1998.** Ken Garlington. "Critique of 'Put it in the contract: The lessons of Ariane'." Web essay, 7 August 1997, revised 16 March 1998. Originally at http://www.flash.net/~kennieg/ariane.html; fetched via Wayback (`web.archive.org/web/2001id_/…`). *[A; full]*
- **Garvin & Cohen 2011.** Brady J. Garvin, Myra B. Cohen. "Feature Interaction Faults Revisited: An Exploratory Study." ISSRE 2011. https://cse.unl.edu/~myra/papers/garvin-issre2011.pdf. *[M; partial]*
- **Ge, Yarom, Chothia & Heiser 2019.** Qian Ge, Yuval Yarom, Tom Chothia, Gernot Heiser. "Time Protection: The Missing OS Abstraction." EuroSys 2019. DOI 10.1145/3302424.3303976. https://trustworthy.systems/publications/full_text/Ge_YCH_19.pdf *[X; partial]*
- **Godefroid 1996.** Patrice Godefroid (1996). Partial-Order Methods for the Verification of Concurrent Systems: An Approach to the State-Explosion Problem. LNCS 1032, Springer. This is his PhD thesis (Université de Liège, 1994–1995). Author copy: https://patricegodefroid.github.io/public_psfiles/thesis.pdf *[X; partial]*
- **Godlin & Strichman 2009.** Godlin, B., Strichman, O. (2009). "Regression verification." DAC 2009, 466–471. DOI 10.1145/1629911.1630034. PDF: https://ofers.dds.technion.ac.il/publications/dac09.pdf *[R; full]*
- **Gomes, Kleppmann, Mulligan & Beresford 2017.** Gomes, V. B. F., Kleppmann, M., Mulligan, D. P., Beresford, A. R. (2017). "Verifying strong eventual consistency in distributed systems." OOPSLA 2017 (PACMPL 1:109). DOI 10.1145/3133933. arXiv:1707.01747 *[T; partial]*
- **Gotsman, Yang, Ferreira, Najafzadeh & Shapiro 2016.** Gotsman, A. et al. (2016). "'Cause I'm strong enough: Reasoning about consistency choices in distributed systems." POPL 2016. DOI 10.1145/2837614.2837625. https://software.imdea.org/~gotsman/papers/logic-popl16.pdf *[T; partial]*
- **Graf & Steffen 1990.** Susanne Graf, Bernhard Steffen (1991). "Compositional minimization of finite state systems." In E. M. Clarke, R. P. Kurshan (eds), Computer-Aided Verification (CAV'90), LNCS 531, pp. 186–196. doi:10.1007/BFb0023732 (also DIMACS Series vol. 3, doi:10.1090/dimacs/003/06) *[T; full]*
- **Grogan & de Weck 2016.** *"Collaboration and complexity: an experiment on the effect of multi-actor coupled design"*. Paul T. Grogan and Olivier L. de Weck (2016). *Research in Engineering Design* 27:221–235. DOI 10.1007/s00163-016-0214-7. Open-access copy of the published version: http://hdl.handle.net/1721.1/107257 (bitstream https://dspace.mit.edu/server/api/core/bitstreams/f1d9be3e-d943-4604-b2e6-d55aafc50ffe/content). The companion dataset is Grogan (2018), *Data in Brief* 20:1079–1084, DOI 10.1016/j.dib.2018.08.162 (CC BY), local text SCRATCH/src/grogan2018-data.txt. *[X; full]*
- **Gross, Erbsen, Philipoom, Agrawal & Chlipala 2023/2024.** *Towards a scalable proof engine: a performant prototype rewriting primitive for Coq*. arXiv:2305.02521v3 (14 Aug 2024). https://arxiv.org/pdf/2305.02521 *[X; partial]*
- **Gu, Koenig, Ramananandro, Shao, Wu, Weng, Zhang & Guo 2015.** Gu, R. et al. (2015). "Deep specifications and certified abstraction layers." POPL 2015. DOI 10.1145/2676726.2676975. http://flint.cs.yale.edu/flint/publications/dscal.pdf *[R; partial]*
- **Gu, Shao, Chen, Wu, Kim, Sjöberg & Costanzo 2016.** *CertiKOS (certified concurrent OS kernels)*. Gu, R. et al. (2016). "CertiKOS: An extensible architecture for building certified concurrent OS kernels." OSDI 2016. https://www.usenix.org/system/files/conference/osdi16/osdi16-gu.pdf *[R; partial]*
- **Gu, Cao, Zhu, Song, Huang & Ma 2022.** X. Gu, W. Cao, Y. Zhu, X. Song, Y. Huang, X. Ma. "Compositional Model Checking of Consensus Protocols Specified in TLA+ via Interaction-Preserving Abstraction". arXiv:2202.11385v1, 2022 (Nanjing University and Alibaba). *[X; full]*
- **Guttman & Thayer 2000.** Guttman, J. D., Thayer Fábrega, F. J. (2000). "Protocol independence through disjoint encryption." 13th IEEE CSFW, 2000. https://web.cs.wpi.edu/~guttman/pubs/disjoint.pdf *[T; partial]*
- **Hackett, Wrench, Macko, Davis, Wei & Beschastnikh 2026.** *OmniLink: trace validation of unmodified concurrent systems*. F. Hackett, E. Wrench, P. Macko, A. J. J. Davis, Y. Wei, I. Beschastnikh. "Trace Validation of Unmodified Concurrent Systems with OmniLink". arXiv:2601.11836v1, 16 Jan 2026. *[R; full]*
- **Hall & Chapman 2002.** A. Hall, R. Chapman. "Correctness by Construction: Developing a Commercial Secure System". IEEE Software 19(1):18–25, 2002, doi:10.1109/52.976937. Author copy: https://www.anthonyhall.org/c_by_c_secure_system.pdf *[R; full]*
- **Harel, Kupferman & Vardi 2002.** David Harel, Orna Kupferman, Moshe Y. Vardi (2002). "On the Complexity of Verifying Concurrent Transition Systems." Information and Computation 173(2):143–161. doi:10.1006/inco.2001.2920 (CONCUR'97 version: LNCS 1243, pp. 258–272, doi:10.1007/3-540-63141-0_18). Full version used: http://www.cs.rice.edu/~vardi/papers/conc97rj.ps.gz (dated June 30, 2000). NB: the brief listed this as "JCSS"; Crossref gives Information and Computation. *[T; full]*
- **Havelund, Lowry, Park, Pecheur, Penix, Visser & White 2000.** Klaus Havelund, Mike Lowry, SeungJoon Park, Charles Pecheur, John Penix, Willem Visser, Jon L. White. "Formal Analysis of the Remote Agent Before and After Flight." Lfm2000: Fifth NASA Langley Formal Methods Workshop, 2000. NTRS 20000055731: https://ntrs.nasa.gov/api/citations/20000055731/downloads/20000055731.pdf *[R; partial]*
- **Hawblitzel, Howell, Kapritsos, Lorch, Parno, Roberts, Setty & Zill 2015.** Hawblitzel, C. et al. (2015). "IronFleet: Proving practical distributed systems correct." SOSP 2015. DOI 10.1145/2815400.2815428. https://www.andrew.cmu.edu/user/bparno/papers/ironfleet.pdf *[R; full]*
- **Hellerstein & Alvaro 2020.** Hellerstein, J. M., Alvaro, P. (2020). "Keeping CALM: When distributed consistency is easy." CACM 63(9):72–81. arXiv:1901.01930 *[A; full]*
- **Hiep, Maathuis, Bian, de Boer, van Eekelen & de Gouw 2020.** H.-D. A. Hiep, O. Maathuis, J. Bian, F. S. de Boer, M. van Eekelen, S. de Gouw, 2020, "Verifying OpenJDK’s LinkedList using KeY", TACAS 2020, LNCS 12079:217–234. arXiv:1911.04195. *[R; full]*
- **Hirschi 2000.** Nicholas W. Hirschi (2000). *Design, cognition, and complexity: an investigation using a computer based design task surrogate.* S.M. thesis, Dept. of Mechanical Engineering, MIT; thesis supervisor Daniel D. Frey; 125 pp. http://hdl.handle.net/1721.1/88850 ; PDF: https://dspace.mit.edu/server/api/core/bitstreams/5bafafe3-6a97-4454-91fd-108456c0026e/content *[X; full]*
- **Hirschi & Frey 2002.** *"Cognition and complexity: an experiment on the effect of coupling in parameter design"*. N. W. Hirschi and D. D. Frey (2002). *Research in Engineering Design* 13(3):123–131 (Crossref: issued Sept. 2002). DOI 10.1007/s00163-002-0011-3. https://link.springer.com/article/10.1007/s00163-002-0011-3 *[X; abstract]*
- **Hoare 1972.** C. A. R. Hoare, 1972, "Proof of correctness of data representations", Acta Informatica 1(4):271–281. DOI 10.1007/BF00289507. *[T; secondary]*
- **Houston & King 1991.** *CICS project report: Z in IBM (via Jones & Thomas 2020)*. I. Houston, S. King. "CICS Project Report: Experiences and Results from the Use of Z in IBM". VDM '91, LNCS 551, doi:10.1007/3-540-54834-3_34. Read via C. B. Jones, M. Thomas, "The development and deployment of formal methods in the UK", arXiv:2006.06327 (2020), which reproduces a passage and figure from [HK91]. *[M; secondary]*
- **Howard, Kuppe, Ashton, Chamayou & Crooks 2025.** H. Howard, M. A. Kuppe, E. Ashton, A. Chamayou, N. Crooks. "Smart Casual Verification of the Confidential Consortium Framework". NSDI 2025 (USENIX), pp. 259ff; https://www.usenix.org/conference/nsdi25/presentation/howard ; arXiv:2406.17455 *[R; full]*
- **Huang et al. 2022.** Lexiang Huang, Matthew Magnusson, Abishek Bangalore Muralikrishna, Salman Estyak, Rebecca Isaacs, Abutalib Aghayev, Timothy Zhu, Aleksey Charapko. "Metastable Failures in the Wild." OSDI '22. https://www.usenix.org/system/files/osdi22-huang-lexiang.pdf *[M; partial]*
- **Huang, Ebersold, Kogtenkov, Meyer & Liu 2023/2026.** *Lessons from formally verified deployed software systems*. arXiv:2301.02206v4 (19 Jan 2026), extended version. https://arxiv.org/pdf/2301.02206 *[M; partial]*
- **Ip & Dill 1996.** C. Norris Ip, David L. Dill (1996). "Better verification through symmetry." Formal Methods in System Design 9(1–2):41–75. DOI 10.1007/BF00625968. The CHDL'93 version exists. *[M; abstract]*
- **Jackson 2019.** *"Alloy: a language and tool for exploring software designs"*. Daniel Jackson (2019). *Communications of the ACM* 62(9):66–76. DOI 10.1145/3338843. *[A; full]*
- **Jézéquel & Meyer 1997.** Jean-Marc Jézéquel, Bertrand Meyer. "Design by Contract: The Lessons of Ariane." IEEE Computer 30(1):129–130, January 1997. https://se.inf.ethz.ch/~meyer/publications/computer/ariane.pdf *[A; full]*
- **Jiang et al. 2023.** A. Q. Jiang, S. Welleck, J. P. Zhou, W. Li, J. Liu, M. Jamnik, T. Lacroix, Y. Wu, G. Lample. "Draft, Sketch, and Prove: Guiding Formal Theorem Provers with Informal Proofs." ICLR 2023; arXiv:2210.12283. *[X; partial]*
- **Jones 1983.** C. B. Jones. "Tentative Steps Toward a Development Method for Interfering Programs." *ACM TOPLAS* 5(4):596–619, October 1983. DOI 10.1145/69575.69577. *[T; partial]*
- **Jones, Hayes & Colvin 2015.** Cliff B. Jones, Ian J. Hayes, Robert J. Colvin. "Balancing expressiveness in formal approaches to concurrency." *Formal Aspects of Computing* 27:475–497, 2015. DOI 10.1007/s00165-014-0310-2 (open access). *[A; partial]*
- **Joshi, Lamport, Matthews, Tasiran, Tuttle & Yu 2003.** R. Joshi, L. Lamport, J. Matthews, S. Tasiran, M. Tuttle, Y. Yu. "Checking Cache-Coherence Protocols with TLA+". Formal Methods in System Design 22(2):125–131, 2003, doi:10.1023/A:1022969405325. Manuscript (fmsd.tex 8/09/2003) at https://lamport.azurewebsites.net/pubs/fmsd.pdf *[R; full]*
- **Jung et al. 2018.** R. Jung, R. Krebbers, J.-H. Jourdan, A. Bizjak, L. Birkedal, D. Dreyer. "Iris from the ground up: A modular foundation for higher-order concurrent separation logic." *Journal of Functional Programming* 28, e20 (73 pp.), 2018. DOI 10.1017/S0956796818000151 (open access). *[T; partial]*
- **Jung, Jourdan, Krebbers & Dreyer 2018.** R. Jung, J.-H. Jourdan, R. Krebbers, D. Dreyer, 2018, "RustBelt: securing the foundations of the Rust programming language", PACMPL 2(POPL):66. PDF: https://plv.mpi-sws.org/rustbelt/popl18/paper.pdf *[T; full]*
- **Kan, Kan & Ertel 2026.** *Aria: code agents for Coq/Iris verification*. S. Kan, S. Kan, S. Ertel. "Harnessing Code Agents for Automatic Software Verification." arXiv:2607.06341 (7 Jul 2026). *[M; partial]*
- **Kasibatla et al. 2026.** *Cobblestone: divide-and-conquer proof synthesis*. S. R. Kasibatla, A. Agarwal, Y. Brun, S. Lerner, T. Ringer, E. First. "Cobblestone: A Divide-and-Conquer Approach for Automating Formal Verification." ICSE '26; arXiv:2410.19940 (v4, 6 Apr 2026). *[X; partial]*
- **Kassios 2006.** I. T. Kassios, 2006, "Dynamic frames: support for framing, dependencies and sharing without restrictions", FM 2006, LNCS 4085:268–283. DOI 10.1007/11813040_19. Journal version: "The dynamic frames theory", Formal Aspects of Computing 23(3):267–288, 2011. *[T; secondary]*
- **Kiczales & Mezini 2005.** G. Kiczales, M. Mezini, 2005, "Aspect-oriented programming and modular reasoning", ICSE 2005, pp. 49–58. PDF: https://www.cs.ubc.ca/~gregor/papers/kiczales-icse05-aopmr.pdf *[A; full]*
- **Klein 2009.** G. Klein. "Operating System Verification — An Overview." Sādhanā 34(1), Feb 2009, pp. 26–69 (per the trustworthy.systems BibTeX). https://trustworthy.systems/publications/nicta_full_text/955.pdf *[A; partial]*
- **Klein et al. 2009.** Klein, G., Elphinstone, K., Heiser, G., Andronick, J., Cock, D., Derrin, P., Elkaduwe, D., Engelhardt, K., Kolanski, R., Norrish, M., Sewell, T., Tuch, H., Winwood, S. (2009). "seL4: Formal verification of an OS kernel." SOSP 2009. DOI 10.1145/1629575.1629596. https://www.sigops.org/s/conferences/sosp/2009/papers/klein-sosp09.pdf *[R; full]*
- **Klein et al. 2014.** Gerwin Klein, June Andronick, Kevin Elphinstone, Toby Murray, Thomas Sewell, Rafal Kolanski, Gernot Heiser. "Comprehensive Formal Verification of an OS Microkernel." ACM TOCS 32(1), Article 2, February 2014. DOI 10.1145/2560537. *[T; partial]*
- **Kleppmann 2025.** M. Kleppmann. "Prediction: AI will make formal verification go mainstream." Blog, 8 Dec 2025. https://martin.kleppmann.com/2025/12/08/ai-formal-verification.html *[A; full]*
- **Kobeissi 2026.** Nadim Kobeissi. "Verification Theatre: False Assurance in Formally Verified Cryptographic Libraries." IACR ePrint 2026/192 (received 2026-02-05; 16 revisions, the last on 2026-06-25). https://eprint.iacr.org/2026/192 *[R; partial]*
- **Koenig & Shao 2021.** Jérémie Koenig, Zhong Shao. "CompCertO: Compiling Certified Open C Components." PLDI 2021, pp. 1095–1109. DOI 10.1145/3453483.3454097. *[T; partial]*
- **Konnov, Kukovec & Tran 2019.** I. Konnov, J. Kukovec, T.-H. Tran. "TLA+ Model Checking Made Symbolic". PACMPL 3(OOPSLA), Article 123, 2019, doi:10.1145/3360549 *[X; partial]*
- **Kopetz & Obermaisser 2002.** H. Kopetz, R. Obermaisser. "Temporal composability [real-time embedded systems]." *Computing & Control Engineering Journal*, 2002. DOI 10.1049/cce:20020401. *[A; abstract]*
- **Kopetz & Bauer 2003.** Hermann Kopetz, Günther Bauer. "The Time-Triggered Architecture." *Proceedings of the IEEE* 91(1):112–126, 2003. DOI 10.1109/JPROC.2002.805821. *[A; abstract]*
- **Kozen 1977.** Dexter Kozen (1977). "Lower bounds for natural proof systems." 18th Annual Symposium on Foundations of Computer Science (FOCS/SFCS 1977), pp. 254–266. doi:10.1109/SFCS.1977.16 *[T; secondary]*
- **Kupferman & Vardi 1997.** Orna Kupferman, Moshe Y. Vardi (1997). "Module checking revisited." Computer Aided Verification (CAV'97), LNCS 1254, pp. 36–47. doi:10.1007/3-540-63166-6_7. PDF: https://www.cs.huji.ac.il/~ornak/publications/cav97.pdf *[T; full]*
- **Kupferman & Vardi 2000.** Orna Kupferman, Moshe Y. Vardi (2000). "An Automata-Theoretic Approach to Modular Model Checking." ACM Transactions on Programming Languages and Systems 22(1):87–128. doi:10.1145/345099.345104. Author version: http://www.cs.rice.edu/~vardi/papers/toplas00.pdf (merges Vardi LICS'95 and Kupferman–Vardi CONCUR'95) *[T; full]*
- **Kupferman, Vardi & Wolper 2000.** Orna Kupferman, Moshe Y. Vardi, Pierre Wolper (2000). "An automata-theoretic approach to branching-time model checking." Journal of the ACM 47(2):312–360. doi:10.1145/333979.333987. Preprint used: http://www.cs.rice.edu/~vardi/papers/cav94rj.pdf (dated August 20, 1999) *[T; full]*
- **Kupferman, Vardi & Wolper 2001.** Orna Kupferman, Moshe Y. Vardi, Pierre Wolper (2001). "Module Checking." Information and Computation 164(2):322–344. doi:10.1006/inco.2000.2893 (CAV'96 version: Kupferman & Vardi, LNCS 1102, pp. 75–86, doi:10.1007/3-540-61474-5_59). Full version used: http://www.cs.rice.edu/~vardi/papers/cav96rj1.ps.gz (dated February 5, 1998) *[T; full]*
- **Lahiri, Hawblitzel, Kawaguchi & Rebêlo 2012.** Lahiri, S. K., Hawblitzel, C., Kawaguchi, M., Rebêlo, H. (2012). "SymDiff: A language-agnostic semantic diff tool for imperative programs." CAV 2012. DOI 10.1007/978-3-642-31424-7_54. PDF: https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/paper-44.pdf *[R; full]*
- **Lahiri 2026.** S. K. Lahiri. "Neuro-Formal Verification: Agentic Language-Agnostic Formal Program Reasoning." arXiv:2608.21516 (v3, 14 Sep 2026). *[X; partial]*
- **Lamport 1997.** Leslie Lamport. "Composition: A Way to Make Proofs Harder." In W.-P. de Roever, H. Langmaack, A. Pnueli (eds), *Compositionality: The Significant Difference (COMPOS'97)*, LNCS 1536, Springer, 1998, pp. 402–423. Author PDF: https://lamport.azurewebsites.net/pubs/lamport-composition.pdf (LNCS pagination reproduced in page headers). *[A; full]*
- **Lamport 2002.** *Specifying Systems, ch. 10 "Composing Specifications"*. L. Lamport. Specifying Systems: The TLA+ Language and Tools for Hardware and Software Engineers. Addison-Wesley, 2002. PDF: https://lamport.azurewebsites.net/tla/book-02-08-08.pdf *[A; partial]*
- **Lamport (web, last modified 2026).** *"My Writings" retrospective commentary on the composition papers*. Leslie Lamport. *My Writings* (annotated bibliography), entries "Composing Specifications", "Conjoining Specifications", "Verification of a Multiplier: 64 Bits and Beyond" (with R. P. Kurshan's recollection) and "Composition: A Way to Make Proofs Harder". https://lamport.azurewebsites.net/pubs/pubs.html (page states "Last modified 7 May 2026"). *[R; full]*
- **Lattuada et al. 2024.** Lattuada, A., Hance, T., Bosamiya, J., Brun, M., Cho, C., LeBlanc, H., Srinivasan, P., Achermann, R., Chajed, T., Hawblitzel, C., Howell, J., Lorch, J. R., Padon, O., Parno, B. (2024). "Verus: A practical foundation for systems verification." SOSP 2024. PDF: https://www.andrew.cmu.edu/user/bparno/papers/verus-sys.pdf *[X; partial]*
- **Leavens & Müller 2007.** G. T. Leavens, P. Müller, 2007, "Information hiding and visibility in interface specifications", ICSE 2007, pp. 385–395. DOI 10.1109/ICSE.2007.44. PDF: https://pm.inf.ethz.ch/publications/LeavensMueller07.pdf *[T; full]*
- **Leavens, Leino & Müller 2007.** G. T. Leavens, K. R. M. Leino, P. Müller, 2007, "Specification and verification challenges for sequential object-oriented programs", Formal Aspects of Computing 19(2):159–189. Preprint: https://pm.inf.ethz.ch/publications/LeavensLeinoMueller07.pdf *[A; full]*
- **Leavens & Naumann 2015.** *Behavioral subtyping, specification inheritance, and modular reasoning*. G. T. Leavens, D. A. Naumann, 2015, ACM TOPLAS 37(4), article 13, 88 pp. DOI 10.1145/2766446. Read as UCF TR CS-TR-13-03a (July 2013, "submitted for publication"): http://www.eecs.ucf.edu/~leavens/tech-reports/UCF/CS-TR-13-03/TR.pdf *[T; full]*
- **Lecomte, Déharbe, Prun & Mottin 2017/2020.** T. Lecomte, D. Déharbe, É. Prun, E. Mottin. "Applying a Formal Method in Industry: a 25-Year Trajectory". SBMF 2017 (LNCS 10623), doi:10.1007/978-3-319-70848-5_6; arXiv:2005.07190 (2020) *[R; full]*
- **Leino 1998.** K. R. M. Leino, 1998, "Data groups: specifying the modification of extended state", OOPSLA'98, SIGPLAN Notices 33(10):144–153. PDF (MSR): https://www.microsoft.com/en-us/research/wp-content/uploads/2016/12/krml83.pdf *[A; full]*
- **Leino & Müller 2004.** K. R. M. Leino, P. Müller, 2004, "Object invariants in dynamic contexts", ECOOP 2004, LNCS 3086:491–516. Preprint: https://pm.inf.ethz.ch/publications/LeinoMueller04.pdf *[T; full]*
- **Leino & Müller 2006.** K. R. M. Leino, P. Müller, 2006, "A verification methodology for model fields", ESOP 2006, LNCS 3924:115–130. Preprint: https://pm.inf.ethz.ch/publications/LeinoMueller06.pdf *[T; full]*
- **Leveson & Turner 1993.** Nancy G. Leveson, Clark S. Turner. "An Investigation of the Therac-25 Accidents." IEEE Computer 26(7):18–41, July 1993. Scanned reprint: https://web.stanford.edu/class/cs240/old/sp2014/readings/therac-25.pdf *[R; partial]*
- **Leveson 2004.** Nancy Leveson. "A New Accident Model for Engineering Safer Systems." Safety Science, 2004. Author manuscript (Wayback capture of sunnyday.mit.edu/accidents/safetyscience-single.pdf). *[A; partial]*
- **Li, Lattuada, Zhou, Cameron, Howell, Parno & Hawblitzel 2022.** Li, J. et al. (2022). "Linear types for large-scale systems verification." OOPSLA 2022 (PACMPL 6:69). DOI 10.1145/3527313. PDF: https://www.andrew.cmu.edu/user/bparno/papers/linear-dafny.pdf *[X; partial]*
- **Lichtenstein & Pnueli 1985.** Orna Lichtenstein, Amir Pnueli (1985). "Checking that finite state concurrent programs satisfy their linear specification." POPL '85, pp. 97–107. doi:10.1145/318593.318622 *[T; full]*
- **Lions et al. 1996.** *Ariane 5 Flight 501 Inquiry Board report*. J.-L. Lions (Chairman) et al. "ARIANE 5 Flight 501 Failure — Report by the Inquiry Board." ESA/CNES, Paris, 19 July 1996. Scanned PDF: https://esamultimedia.esa.int/docs/esa-x-1819eng.pdf *[R; partial]*
- **Liskov & Zilles 1975.** B. Liskov, S. Zilles, 1975, "Specification techniques for data abstractions", Proc. Int. Conf. on Reliable Software / ACM SIGPLAN Notices 10(6):72–87. DOI 10.1145/390016.808426 (also IEEE TSE SE-1(1), 1975). *[A; abstract]*
- **Liskov & Wing 1994.** B. H. Liskov, J. M. Wing, 1994, "A behavioral notion of subtyping", ACM TOPLAS 16(6):1811–1841. PDF: https://www.cs.cmu.edu/~wing/publications/LiskovWing94.pdf *[T; full]*
- **Lutz 1993.** Robyn R. Lutz. "Analyzing Software Requirements Errors in Safety-Critical, Embedded Systems." Proc. IEEE International Symposium on Requirements Engineering (RE'93), San Diego, January 1993. DOI 10.1109/ISRE.1993.324825. PDF via Wayback of sunset.usc.edu/classes/cs599_2001/isre93.pdf *[M; partial]*
- **Maier 2003.** Patrick Maier. "Compositional Circular Assume-Guarantee Rules Cannot Be Sound and Complete." FoSSaCS 2003, LNCS 2620, pp. 343–357. DOI 10.1007/3-540-36576-1_22. *[T; partial]*
- **Mantel 2002.** Heiko Mantel. "On the Composition of Secure Systems." *Proc. 2002 IEEE Symposium on Security and Privacy*, pp. 88–101. DOI 10.1109/SECPRI.2002.1004364. *[T; abstract]*
- **Marinov 2005.** *"Automatic testing of software with structurally complex inputs" (PhD thesis; the matured version of P5-82)*. Darko Marinov (2005). Ph.D. thesis, MIT Dept. of Electrical Engineering and Computer Science. http://hdl.handle.net/1721.1/30161 ; PDF https://dspace.mit.edu/server/api/core/bitstreams/778231b9-e9ce-430f-a2d7-692c0401d376/content *[X; partial]*
- **Mars Climate Orbiter Mishap Investigation Board 1999.** Mars Climate Orbiter Mishap Investigation Board. "Phase I Report." NASA, 10 November 1999. https://llis.nasa.gov/llis_lib/pdf/1009464main1_0641-mr.pdf *[R; partial]*
- **Matichuk, Murray, Andronick, Jeffery, Klein & Staples 2015.** D. Matichuk, T. Murray, J. Andronick, R. Jeffery, G. Klein, M. Staples. "Empirical Study Towards a Leading Indicator for Cost of Formal Software Verification." ICSE 2015. Preprint https://trustworthy.systems/publications/nicta_full_text/8318.pdf (abstract page https://trustworthy.systems/publications/nictaabstracts/Matichuk_MAJKS_15.abstract). *[M; full]*
- **McCullough 1988.** Daryl McCullough. "Noninterference and the Composability of Security Properties." *Proc. 1988 IEEE Symposium on Security and Privacy*, pp. 177–186. DOI 10.1109/SECPRI.1988.8110. *[T; partial]*
- **McLean 1994.** John McLean. "A General Theory of Composition for Trace Sets Closed under Selective Interleaving Functions." *Proc. 1994 IEEE Symposium on Research in Security and Privacy*, pp. 79–93. DOI 10.1109/RISP.1994.296590. *[T; abstract]*
- **McMillan 1998.** McMillan, K.L. (1998). "Verification of an Implementation of Tomasulo's Algorithm by Compositional Model Checking." CAV '98, LNCS 1427, pp. 110–121. doi:10.1007/BFb0028738. Author copy http://mcmil.net/pubs/CAV98.pdf *[R; full]*
- **McMillan 1999.** K. L. McMillan. "Circular Compositional Reasoning about Liveness." CHARME'99, LNCS 1703, pp. 342–346. DOI 10.1007/3-540-48153-2_30. *[T; full]*
- **McMillan 2001.** McMillan, K.L. (2001). "Parameterized Verification of the FLASH Cache Coherence Protocol by Compositional Model Checking." CHARME 2001, LNCS 2144, pp. 179–195. doi:10.1007/3-540-44798-9_17. Author copy http://mcmil.net/pubs/CHARME01.pdf *[R; full]*
- **Meyer 1992.** B. Meyer, 1992, ‘Applying “Design by Contract”’, IEEE Computer 25(10):40–51. PDF: https://se.inf.ethz.ch/~meyer/publications/computer/contract.pdf *[A; full]*
- **Miller et al.** *AAMP5 and AAMP-FV microcode verification (Rockwell Collins/SRI), via Woodcock et al. 2009*. primary reports cited in P4-43 as [Miller and Srivas 1995; Srivas and Miller 1995; Miller et al. 1996]. Accessed through P4-43 §4.4. *[R; secondary]*
- **Mugnier et al. 2025.** *Laurel: generating Dafny helper assertions*. E. Mugnier, E. Anaya Gonzalez, N. Polikarpova, R. Jhala, Y. Zhou. "Laurel: Unblocking Automated Verification with Large Language Models." Proc. ACM Program. Lang. 9 (OOPSLA1), Article 134, 2025; arXiv:2405.16792 (v2). *[X; partial]*
- **Müller 2002.** P. Müller, 2002, Modular Specification and Verification of Object-Oriented Programs, LNCS 2262, Springer (PhD thesis, FernUniversität Hagen, 2001). PDF: https://pm.inf.ethz.ch/publications/Mueller02.pdf *[T; full]*
- **Nam & Alur 2006.** *"Learning-based symbolic assume-guarantee reasoning with automatic decomposition" (ATVA)*. W. Nam, R. Alur. ATVA 2006, LNCS 4218 (as cited in P5-23). Author copy: https://www.cis.upenn.edu/~alur/ATVA06.pdf *[M; full]*
- **Namjoshi & Trefler 2010.** Kedar S. Namjoshi, Richard J. Trefler. "On the Completeness of Compositional Reasoning Methods." *ACM TOCL* 11(3), Article 16, 22 pp., May 2010. DOI 10.1145/1740582.1740584. (Preliminary version: CAV 2000, LNCS 1855, saved as SCRATCH/src/namjoshi2000-completeness.txt, unread.) *[T; partial]*
- **Nelson, Sigurbjarnarson, Zhang, Johnson, Bornholt, Torlak & Wang 2017.** Nelson, L. et al. (2017). "Hyperkernel: Push-button verification of an OS kernel." SOSP 2017. DOI 10.1145/3132747.3132748. https://unsat.cs.washington.edu/papers/nelson-hyperkernel.pdf *[R; full]*
- **Nelson, Bornholt, Gu, Baumann, Torlak & Wang 2019.** Nelson, L. et al. (2019). "Scaling symbolic evaluation for automated verification of systems code with Serval." SOSP 2019. DOI 10.1145/3341301.3359641. https://unsat.cs.washington.edu/papers/nelson-serval.pdf *[R; full]*
- **Newcombe 2014.** C. Newcombe. "Why Amazon Chose TLA+". ABZ 2014, LNCS 8477, pp. 25–39, Springer. doi:10.1007/978-3-662-43652-3_3 *[A; inaccessible]*
- **Newcombe, Rath, Zhang, Munteanu, Brooker & Deardeuff 2014/2015.** C. Newcombe, T. Rath, F. Zhang, B. Munteanu, M. Brooker, M. Deardeuff. "Use of Formal Methods at Amazon Web Services", Amazon technical report, 29 Sep 2014, https://lamport.azurewebsites.net/tla/formal-methods-amazon.pdf. Published version: "How Amazon Web Services Uses Formal Methods", CACM 58(4):66–73, April 2015, doi:10.1145/2699417. *[R; full]*
- **O'Connor et al. 2016.** O'Connor, L., Chen, Z., Rizkallah, C., Amani, S., Lim, J., Murray, T., Nagashima, Y., Sewell, T., Klein, G. (2016). "Refinement through restraint: Bringing down the cost of verification." ICFP 2016. DOI 10.1145/2951913.2951940. PDF: https://trustworthy.systems/publications/nicta_full_text/9425.pdf *[T; partial]*
- **O'Hearn, Reynolds & Yang 2001.** P. W. O'Hearn, J. C. Reynolds, H. Yang, 2001, "Local reasoning about programs that alter data structures", CSL 2001, LNCS 2142:1–19. PDF: http://www0.cs.ucl.ac.uk/staff/p.ohearn/papers/localreasoning.pdf *[T; full]*
- **O'Hearn 2019.** *Separation logic (CACM)*. P. O'Hearn, 2019, "Separation logic", Communications of the ACM 62(2):86–95. DOI 10.1145/3211968. Read as UCL accepted manuscript: https://discovery.ucl.ac.uk/10075346/1/O%27Hearn_AAM_sl-cacm-cameraready.pdf *[R; full]*
- **Oetsch, Prischink, Pührer, Schwengerer & Tompits 2012.** *"On the small-scope hypothesis for testing answer-set programs"*. J. Oetsch, M. Prischink, J. Pührer, M. Schwengerer and H. Tompits (2012). Proc. KR 2012 (AAAI Press), pp. 43–53. https://cdn.aaai.org/ocs/4550/4550-21794-1-PB.pdf ; ACM DL 10.5555/3031843.3031849. *[X; full]*
- **Ouyang, Sun, Tang, Huang, Jivrajani, Ma & Xu 2025.** L. Ouyang, X. Sun, R. Tang, Y. Huang, M. Jivrajani, X. Ma, T. Xu. "Multi-Grained Specifications for Distributed System Model Checking and Verification". EuroSys 2025, doi:10.1145/3689031.3696069; arXiv:2409.14301v3 *[X; full]*
- **Padon, McMillan, Panda, Sagiv & Shoham 2016.** Padon, O. et al. (2016). "Ivy: Safety verification by interactive generalization." PLDI 2016. DOI 10.1145/2908080.2908118. PDF: https://www.cs.tau.ac.il/~sharonshoham/papers/pldi16.pdf *[R; partial]*
- **Padon, Losa, Sagiv & Shoham 2017.** Padon, O., Losa, G., Sagiv, M., Shoham, S. (2017). "Paxos made EPR: Decidable reasoning about distributed protocols." OOPSLA 2017 (PACMPL 1). DOI 10.1145/3140568. arXiv:1710.07191 (full version with appendices) *[R; partial]*
- **Parkinson 2005.** M. J. Parkinson, 2005, Local Reasoning for Java, PhD thesis, University of Cambridge, Tech. Report UCAM-CL-TR-654. PDF: https://www.cl.cam.ac.uk/techreports/UCAM-CL-TR-654.pdf. (Seed "Parkinson & Bierman 2005, Separation logic and abstraction, POPL'05" was NOT obtained: tried Cambridge URLs ~mjp41/p205-parkinson.pdf and ~gmb/Papers/popl05.pdf (404), MSR guess (404), ACM (Cloudflare). The thesis contains the abstract-predicate work: its acknowledgements thank "the anonymous referees for POPL 2005".) *[T; full]*
- **Parkinson 2007.** M. Parkinson, 2007, "Class invariants: the end of the road? (Position paper)", IWACO 2007, pp. 9–10. PDF: https://people.dsv.su.se/~tobias/iwaco/p3-parkinson.pdf *[A; full]*
- **Parnas 1972.** D. L. Parnas, 1972, "A technique for software module specification with examples", CACM 15(5):330–336. DOI 10.1145/355602.361309. *[A; abstract]*
- **Patterson & Ahmed 2019.** Daniel Patterson, Amal Ahmed. "The Next 700 Compiler Correctness Theorems (Functional Pearl)." *Proc. ACM Program. Lang.* 3 (ICFP), Article 85, 29 pp., 2019. DOI 10.1145/3341689. *[T; partial]*
- **Pelánek 2005.** Radek Pelánek (2005). "Evaluation of On-the-fly State Space Reductions." Proc. Mathematical and Engineering Methods in Computer Science (MEMICS'05), pp. 121–127. Author copy: https://www.fi.muni.cz/~xpelanek/publications/memics05.ps *[X; full]*
- **Pelánek 2009.** Radek Pelánek (2009). "Fighting State Space Explosion: Review and Evaluation." In Formal Methods for Industrial Critical Systems (FMICS 2008), LNCS 5596, pp. 37–52, Springer. DOI 10.1007/978-3-642-03240-0_7. Author copy: https://www.fi.muni.cz/~xpelanek/publications/fmics08-pelanek.pdf *[M; full]*
- **Perry & Evangelist 1985.** Dewayne E. Perry, W. Michael Evangelist. "An Empirical Study of Software Interface Errors" (the PDF is titled "…Interface Faults"). Proc. International Symposium on New Directions in Computing, IEEE CS, Trondheim, August 1985, pp.32–38. https://users.ece.utexas.edu/~perry/work/papers/isnd.pdf *[M; partial]*
- **Peters, Danis, Elphinstone & Heiser 2015.** Peters, S., Danis, A., Elphinstone, K., Heiser, G. (2015). "For a microkernel, a big lock is fine." APSys 2015. DOI 10.1145/2797022.2797042. PDF: https://trustworthy.systems/publications/nicta_full_text/8768.pdf *[X; full]*
- **Pnueli 1985.** Amir Pnueli. "In Transition From Global to Modular Temporal Reasoning about Programs." In K. R. Apt (ed.), *Logics and Models of Concurrent Systems*, Springer, 1985. DOI 10.1007/978-3-642-82453-1_5. *[T; secondary]*
- **Polikarpova, Furia, Pei, Wei & Meyer 2013.** N. Polikarpova, C. A. Furia, Y. Pei, Y. Wei, B. Meyer, 2013, "What good are strong specifications?", ICSE 2013, pp. 262–271. arXiv:1208.3337. *[X; full]*
- **Reynolds 2002.** J. C. Reynolds, 2002, "Separation logic: a logic for shared mutable data structures", LICS 2002, pp. 55–74. PDF: https://www.cs.cmu.edu/~jcr/seplogic.pdf *[T; full]*
- **Rinard 2026.** M. C. Rinard. "Testing, Credible Compilation, and Verification in the Axon Verified Compiler in Lean and Claude Code." PAgE '26 (SPLASH/PLDI workshop); arXiv:2605.01660 (v3). *[R; partial]*
- **Rivera & Meyer 2019.** V. Rivera, B. Meyer, "AutoFrame: automatic frame inference for object-oriented languages", arXiv:1808.08751v4 (Aug 2019). (The arXiv abstract lists only Rivera and Meyer. The file was first mis-named kogtenkov2018 and then corrected.) *[M; full]*
- **de Roever et al. 2001.** W.-P. de Roever, F. de Boer, U. Hannemann, J. Hooman, Y. Lakhnech, M. Poel, J. Zwiers. *Concurrency Verification: Introduction to Compositional and Noncompositional Methods*. Cambridge Tracts in Theoretical Computer Science 54, Cambridge University Press, 2001. *[T; inaccessible]*
- **Rushby 1981.** Rushby, J. (1981). "Design and verification of secure systems." 8th ACM SOSP; Operating Systems Review 15(5):12–21. Reprint: https://www.csl.sri.com/users/rushby/papers/sosp81.pdf *[A; partial]*
- **Rushby 1999.** John Rushby. *Partitioning in Avionics Architectures: Requirements, Mechanisms, and Assurance*. SRI International Technical Report, March 1999, sponsored by the FAA Technical Center and NASA Langley (NASA NTRS 19990052867). https://ntrs.nasa.gov/citations/19990052867 *[A; partial]*
- **Sayedoff & Strichman 2022.** Sayedoff, C. R. J., Strichman, O. (2022). "Regression verification of unbalanced recursive functions with multiple calls (long version)." arXiv:2207.14364 *[T; abstract]*
- **Schiller, Donohue, Coward & Ernst 2014.** T. W. Schiller, K. Donohue, F. Coward, M. D. Ernst, 2014, "Case studies and tools for contract specifications", ICSE 2014, pp. 596–607. PDF: https://homes.cs.washington.edu/~mernst/pubs/contract-specifications-icse2014.pdf (the seed list's "2016" appears to be a misdating) *[M; full]*
- **Shin & Lee 2008.** Insik Shin, Insup Lee. "Compositional Real-Time Scheduling Framework with Periodic Model." *ACM TECS* 7(3), Article 30, 39 pp., April 2008. DOI 10.1145/1347375.1347383. *[T; partial]*
- **Silva 2012.** *Lessons learned from developing a metro system case study (Event-B)*. R. Silva. "Lessons Learned/Sharing the Experience of Developing a Metro System Case Study". arXiv:1210.7030 (2012) *[R; full]*
- **Sistla & Clarke 1985.** A. P. Sistla, E. M. Clarke (1985). "The Complexity of Propositional Linear Temporal Logics." Journal of the ACM 32(3):733–749. doi:10.1145/3828.3837 *[T; partial]*
- **Smans, Jacobs & Piessens 2009/2012.** J. Smans, B. Jacobs, F. Piessens, "Implicit dynamic frames: combining dynamic frames and separation logic", ECOOP 2009, LNCS 5653:148–172; journal: "Implicit dynamic frames", ACM TOPLAS 34(1):2, 2012 (DOI 10.1145/2160910.2160911). *[T; secondary]*
- **Sosso, Arora & Spitters 2026.** *agentic proving on CLEVER*. A. Sosso, A. Arora, B. Spitters. "Agentic Proving for Program Verification." arXiv:2605.23772 (22 May 2026). *[M; partial]*
- **Staples, Kolanski, Klein, Lewis, Andronick, Murray, Jeffery & Bass 2013.** *Formal specifications better than function points for code sizing*. ICSE 2013 (NIER), pp. 1257–1260. https://trustworthy.systems/publications/nicta_full_text/6416.pdf *[M; full]*
- **Staples, Jeffery, Andronick, Murray, Klein & Kolanski 2014.** M. Staples, R. Jeffery, J. Andronick, T. Murray, G. Klein, R. Kolanski. "Productivity for Proof Engineering." ESEM 2014, Torino, article 15. https://trustworthy.systems/publications/nicta_full_text/8105.pdf *[M; full]*
- **Stewart, Beringer, Cuellar & Appel 2015.** Gordon Stewart, Lennart Beringer, Santiago Cuellar, Andrew W. Appel. "Compositional CompCert." POPL 2015. Author PDF: https://www.cs.princeton.edu/~appel/papers/compcomp.pdf *[T; partial]*
- **Summers, Drossopoulou & Müller 2009.** A. J. Summers, S. Drossopoulou, P. Müller, 2009, "The need for flexible object invariants", IWACO 2009 (ACM). PDF: https://pm.inf.ethz.ch/publications/SummersDrossopoulouMueller09a.pdf *[A; full]*
- **Sun, Sheng, Padon & Barrett 2024.** *Clover: closed-loop consistency checking*. C. Sun, Y. Sheng, O. Padon, C. Barrett. "Clover: Closed-Loop Verifiable Code Generation." arXiv:2310.17807 (v4, Nov 2024); SAIV 2024. *[M; partial]*
- **Tang et al. 2023.** Lilia Tang, Chaitanya Bhandari, Yongle Zhang, Anna Karanika, Shuyang Ji, Indranil Gupta, Tianyin Xu. "Fail through the Cracks: Cross-System Interaction Failures in Modern Cloud Systems." EuroSys '23. DOI 10.1145/3552326.3587448. https://tianyin.github.io/pub/csi-failures.pdf *[M; partial]*
- **Taube, Losa, McMillan, Padon, Sagiv, Shoham, Wilcox & Woos 2018.** Taube, M. et al. (2018). "Modularity for decidability of deductive verification with applications to distributed systems." PLDI 2018. DOI 10.1145/3192366.3192414. PDF: https://www.cs.tau.ac.il/~sharonshoham/papers/pldi18.pdf *[R; full]*
- **Thakur et al. 2025.** *CLEVER: curated Lean verified-code-generation benchmark*. A. Thakur, J. Lee, G. Tsoukalas, M. Sistla, M. Zhao, S. Zetzsche, G. Durrett, Y. Yue, S. Chaudhuri. "CLEVER: A Curated Benchmark for Formally Verified Code Generation." NeurIPS 2025 Datasets & Benchmarks; arXiv:2505.13938 (v4). *[M; partial]*
- **Thompson et al. 2025.** *Rango: retrieval-augmented proving for Coq*. K. Thompson, N. Saavedra, P. Carrott, K. Fisher, A. Sanchez-Stern, Y. Brun, J. F. Ferreira, S. Lerner, E. First. "Rango: Adaptive Retrieval-Augmented Proving for Automated Software Verification." ICSE 2025; arXiv:2412.14063 (v3). *[X; partial]*
- **Vafeiadis & Parkinson 2007.** Viktor Vafeiadis, Matthew Parkinson. "A Marriage of Rely/Guarantee and Separation Logic." CONCUR 2007 (LNCS). DOI 10.1007/978-3-540-74407-8_18. Author PDF: https://people.mpi-sws.org/~viktor/papers/concur2007-marriage.pdf *[T; partial]*
- **Valmari 1998.** Antti Valmari (1998). "The state explosion problem." In W. Reisig & G. Rozenberg (eds), Lectures on Petri Nets I: Basic Models, LNCS 1491, pp. 429–528. Springer. doi:10.1007/3-540-65306-6_21. https://link.springer.com/chapter/10.1007/3-540-65306-6_21 *[A; abstract]*
- **Vardi 1995.** Moshe Y. Vardi (1995). "On the complexity of modular model checking." Proc. 10th IEEE Symposium on Logic in Computer Science (LICS'95), pp. 101–111. doi:10.1109/LICS.1995.523248. PDF: http://www.cs.rice.edu/~vardi/papers/lics95.pdf *[T; full]*
- **Walker, Kemmerer & Popek 1980.** *UCLA Secure Unix, via Klein 2009 and Klein et al. 2009*. B. J. Walker, R. A. Kemmerer, G. J. Popek (1980), "Specification and verification of the UCLA Unix security kernel", as listed in P4-07's references. Cited in P4-07 §4.2 and P4-08 §6. Primary not retrieved. *[R; secondary]*
- **Wang et al. 2024.** *LEGO-Prover: growing lemma library*. H. Wang, H. Xin, C. Zheng, L. Li, Z. Liu, Q. Cao, Y. Huang, J. Xiong, H. Shi, E. Xie, J. Yin, Z. Li, H. Liao, X. Liang. "LEGO-Prover: Neural Theorem Proving with Growing Libraries." ICLR 2024; arXiv:2310.00656. *[X; partial]*
- **Wang 2026.** S. Wang. "AI-Assisted Completion of CertiGC Proofs: An Experience Report." arXiv:2606.21167 (19 Jun 2026). *[R; partial]*
- **Wen et al. 2024.** *AutoSpec: call-graph-ordered spec synthesis*. C. Wen, J. Cao, J. Su, Z. Xu, S. Qin, M. He, H. Li, S.-C. Cheung, C. Tian. "Enchanting Program Specification Synthesis by Large Language Models using Static Analysis and Program Verification." CAV 2024; arXiv:2404.00762. *[X; partial]*
- **Wilcox, Woos, Panchekha, Tatlock, Wang, Ernst & Anderson 2015.** Wilcox, J. R. et al. (2015). "Verdi: A framework for implementing and formally verifying distributed systems." PLDI 2015. DOI 10.1145/2737924.2737958. https://homes.cs.washington.edu/~ztatlock/pubs/verdi-wilcox-pldi15.pdf *[R; full]*
- **Wöhr, Uhri, Königs, Trauer, Stanglmeier & Zimmermann 2023.** *"Coordination and complexity: an experiment on the effect of integration and verification in distributed design processes"*. F. Wöhr et al. (2023). *Design Science* 9, e1. DOI 10.1017/dsj.2022.26 (open access, CC BY 4.0). https://www.cambridge.org/core/services/aop-cambridge-core/content/view/S2053470122000269 *[X; full]*
- **Wolff, Bílý, Matheja, Müller & Summers 2021.** *Modular specification and verification of closures in Rust*. F. Wolff, A. Bílý, C. Matheja, P. Müller, A. J. Summers, 2021, PACMPL 5(OOPSLA):145. PDF: https://pm.inf.ethz.ch/publications/WolffBilyMathejaMuellerSummers21.pdf *[T; full]*
- **Wolper 1986.** *Expressing interesting properties of programs in propositional temporal logic (data independence)*. Pierre Wolper (1986). POPL '86, pp. 184–193. DOI 10.1145/512644.512661 *[T; full]*
- **Woodcock, Larsen, Bicarregui & Fitzgerald 2009.** J. Woodcock, P. G. Larsen, J. Bicarregui, J. Fitzgerald. "Formal Methods: Practice and Experience". ACM Computing Surveys 41(4):19, 2009, doi:10.1145/1592434.1592436. Authors' version via DEPLOY repository item 161. *[M; partial]*
- **Woodcock, Leite, Sampaio & Wei 2026.** J. Woodcock, G. Leite, A. Sampaio, R. Wei. "Contract-Aware Rescue of a Drifted Isabelle Development: The Double-Tank Case Study." arXiv:2608.18822 (19 Aug 2026); submitted to FMAS 2026. *[R; partial]*
- **Woos, Wilcox, Anton, Tatlock, Ernst & Anderson 2016.** *Planning for change in a formal verification of the Raft consensus protocol*. D. Woos, J. R. Wilcox, S. Anton, Z. Tatlock, M. D. Ernst, T. Anderson. CPP 2016 (venue per the author file name raft-proof-cpp2016.pdf; not stated in the PDF text). Author PDF (no printed page numbers) https://homes.cs.washington.edu/~mernst/pubs/raft-proof-cpp2016.pdf *[R; partial]*
- **Xin et al. 2025/2026.** *APE-Bench: repository-scale proof engineering*. H. Xin, Z. Yuan, X. Jin, J. Fleuriot, W. Li. "APE-Bench: Evaluating Automated Proof Engineering for Formal Math Libraries." arXiv:2504.19110 (v3, 2 Feb 2026). *[M; partial]*
- **Xin et al. 2026.** Y. Xin, Q. Chen, G. Durrett, I. Dillig. "VeriSoftBench: Repository-Scale Formal Verification Benchmarks for Lean." arXiv:2602.18307 (20 Feb 2026). https://github.com/utopia-group/VeriSoftBench *[X; full]*
- **Xu, de Roever & He 1997.** Qiwen Xu, Willem-Paul de Roever, Jifeng He. "The Rely-Guarantee Method for Verifying Shared Variable Concurrent Programs." *Formal Aspects of Computing* 9:149–174, 1997. DOI 10.1007/BF01211617 (obtained via ACM DL). *[T; partial]*
- **Xu et al. 2025.** X. Xu, X. Li, X. Qu, J. Fu, B. Yuan. "Local Success Does Not Compose: Benchmarking Large Language Models for Compositional Formal Verification." arXiv:2509.23061 (27 Sep 2025). https://arxiv.org/abs/2509.23061 ; https://DafnyComp.github.io *[M; full]*
- **Xu & Odersky 2026.** Y. Xu, M. Odersky. "Agentic Proof Automation: A Case Study." arXiv:2601.03768 (7 Jan 2026). *[R; partial]*
- **Yan et al. 2025/2026.** *Re:Form: RL for Dafny specs (verification reward alone hacks)*. C. Yan, F. Che, X. Huang, X. Xu, X. Li, Y. Li, X. Qu, J. Shi, et al. "Re:Form — Reducing Human Annotations in Scalable Formal Software Verification with RL in LLMs: A Preliminary Study on Dafny." TMLR 05/2026; arXiv:2507.16331 (v4). *[X; partial]*
- **Yang, Chen, Eide & Regehr 2011.** Xuejun Yang, Yang Chen, Eric Eide, John Regehr. "Finding and Understanding Bugs in C Compilers." PLDI 2011. Preprint: https://www.cs.utah.edu/~regehr/papers/pldi11-preprint.pdf *[M; partial]*
- **Yang et al. 2025/2026.** *VeruSAGE: agent-based verification for Rust systems*. C. Yang, N. Neamtu, C. Hawblitzel, J. R. Lorch, S. Lu. "VeruSAGE: A Study of Agent-Based Verification for Rust Systems." arXiv:2512.18436 (v2, 15 Apr 2026). https://arxiv.org/abs/2512.18436 ; code at microsoft/verus-proof-synthesis *[M; full]*
- **Ye et al. 2025/2026.** *Verina: verifiable code generation (Lean)*. Z. Ye, Z. Yan, J. He, T. Kasriel, K. Yang, D. Song. "VERINA: Benchmarking Verifiable Code Generation." ICLR 2026; arXiv:2505.23135 (v3). *[M; partial]*
- **Yu, Manolios & Lamport 1999.** Y. Yu, P. Manolios, L. Lamport. "Model Checking TLA+ Specifications". CHARME'99, LNCS 1703, pp. 54–66, doi:10.1007/3-540-48153-2_6. PDF: https://lamport.azurewebsites.net/pubs/yuanyu-model-checking.pdf *[R; full]*
- **Yuan et al. 2014.** Ding Yuan, Yu Luo, Xin Zhuang, Guilherme Renna Rodrigues, Xu Zhao, Yongle Zhang, Pranay U. Jain, Michael Stumm. "Simple Testing Can Prevent Most Critical Failures: An Analysis of Production Failures in Distributed Data-intensive Systems." OSDI '14. https://yonglezh-purdue.github.io/files/osdi14-simpletesting.pdf (author copy, no cover page). *[M; partial]*
- **Zakinthinos & Lee 1996.** A. Zakinthinos, E. S. Lee. "How and why feedback composition fails [secure systems]." *Proc. 9th IEEE Computer Security Foundations Workshop*, 1996, pp. 95–101. DOI 10.1109/CSFW.1996.503694. *[T; abstract]*
- **Zaostrovnykh, Pirelli, Pedrosa, Argyraki & Candea 2017.** Zaostrovnykh, A., Pirelli, S., Pedrosa, L., Argyraki, K., Candea, G. (2017). "A formally verified NAT." SIGCOMM 2017. DOI 10.1145/3098822.3098833. PDF: https://vignat.github.io/vignat-paper.pdf *[R; partial]*
- **Zaostrovnykh, Pirelli, Iyer, Rizzo, Pedrosa, Argyraki & Candea 2019.** *Vigor (verifying software network functions with no verification expertise)*. Zaostrovnykh, A. et al. (2019). "Verifying software network functions with no verification expertise." SOSP 2019. DOI 10.1145/3341301.3359647. PDF: https://dslab.epfl.ch/pubs/vigor.pdf *[R; full]*
- **Zave 2012.** P. Zave. "Using Lightweight Modeling To Understand Chord". ACM SIGCOMM Computer Communication Review 42(2), April 2012. http://www.pamelazave.com/chord-ccr.pdf *[R; full]*
- **Zave 2017.** P. Zave. "Reasoning about Identifier Spaces: How to Make Chord Correct". IEEE Transactions on Software Engineering 43(12), 2017; arXiv:1610.01140v2 *[R; full]*
- **Zhang et al. 2021.** Yongle Zhang, Junwen Yang, Zhuqi Jin, Utsav Sethi, Kirk Rodrigues, Shan Lu, Ding Yuan. "Understanding and Detecting Software Upgrade Failures in Distributed Systems." SOSP '21. DOI 10.1145/3477132.3483577. https://yonglezh-purdue.github.io/files/sosp21-upgrade.pdf *[M; partial]*
- **Zhang, Lu & Duan 2024.** *Selene (seL4 lemmas)*. L. Zhang, S. Lu, N. Duan. "Selene: Pioneering Automated Proof in Software Verification." arXiv:2401.07663 (v2, 5 Jun 2024). https://arxiv.org/abs/2401.07663 *[M; partial]*
- **Zhou, Bosamiya, Takashima, Li, Heule & Parno 2023.** *Mariposa: measuring SMT instability in automated program verification*. FMCAD 2023. https://www.andrew.cmu.edu/user/bparno/papers/mariposa.pdf *[M; partial]*
- **Zhou & Tripakis 2025/2026.** *LLM-guided TLA+ proof decomposition (TLAPS)*. Y. Zhou, S. Tripakis. "Towards Language Model Guided TLA+ Proof Automation." arXiv:2512.09758 (v2, 28 Feb 2026). *[X; partial]*
