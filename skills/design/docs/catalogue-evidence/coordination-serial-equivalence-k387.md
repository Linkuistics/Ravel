# Deterministic parallel composition with a serial meaning

`coordination-serial-equivalence-k387` disposes of CC-50 from the
catalogue-coordination mining register §3.7. It admits
`keep-parallel-composition-equivalent-to-a-serial-order`, revision 1,
adapted/active/self-admitted/untested. One `joint-verification` route accepts
either interference answer. Existing entries, questions and guide rules are
unchanged; no application, runtime proof or efficacy is asserted.

## Source and proposal accounting

CC-50's Sources line names three keys. SPP covers McCool 2010 §§I–VII and
Pro TBB chapters 8/16; the 2012 Structured Parallel Programming book was not
read by the register. PPP covers the pre-book PLoP 2002 Divide and Conquer
paper, not the book. OPL is its Loop Parallelism page, explicitly secondary
for PPP. The register §1 permits summarising these sources; this entry uses
original paraphrase and one short checked quotation, not adapted book text.

This session retrieved McCool's
[official HotPar 2010 paper](https://www.usenix.org/events/hotpar10/tech/full_papers/McCool.pdf)
from USENIX with an ordinary CLI fetch, without a browser or impersonation.
The scoped re-read covers the introduction's deterministic-pattern argument,
VI.A–C/E/F (map, reduction, dependency graphs, nesting and recurrences) and
VII.E (scatter). It confirms that serial meaning constrains grain choice,
that pure map and associative reduction have different premises, and that
atomic scatter is nondeterministic. Merge-scatter's brief associative rule
does not by itself justify arbitrary collision order; the entry requires the
needed order/algebra argument. This correlated read upgrades no efficacy or
independent support. PPP, OPL and Pro TBB remain register-mediated; no book,
current library API, branch-and-bound protocol or benchmark was re-read/run.

| Candidate field | Disposition and limits |
|---|---|
| Before/Mechanics/After | Adopt actual computation/access changes to qualified deterministic patterns, retaining parallel implementation. A serial model of unchanged unrestricted threads is a verification instrument, not this intervention. The serial meaning is fixed for admitted inputs/observations, not chosen after seeing one run |
| Map/reduce/scatter/nesting | Qualified forms of one mechanism, not blanket admission of all pattern names. Deterministic inputs, isolation, readiness, actual-domain algebra, nesting and collision/publication rules are hard authored conditions. Associativity allows regrouping with order retained; arbitrary permutation additionally needs commutativity |
| Obligations | Application interactions excluded by the actual target can disappear; runtime equivalence/concurrency duties remain with named dischargers. Only covered functional properties use serial reasoning after transfer is established. Fault, progress, resource, timing and external-effect duties remain independent; no universal interleaving elimination is adopted |
| Costs and limits | Retain hidden-sharing and floating-point warnings; exact baseline equivalence is separate from per-machine repeatability. Price conversion, runtime qualification, all tried forms, storage, scheduling and maintenance. Pro TBB's X attaches to a reduction speedup comparison, not defect/check-cost/efficacy evidence |
| Alternatives/Contributes to | Compare serialisation and commuting updates under their whole predicates. No reciprocal row or field is added to those entries. Rely/guarantee and qualified phase publication are conditional neighbours. Explicit threads with synchronisation remain the baseline; their mechanism rows remain §5.1 instruments |
| Dropped determinism | Atomic scatter's unspecified survivor and the register's nondeterministic branch-and-bound forms are excluded. No universal verdict on all branch-and-bound algorithms. A revised tolerance, intermediate effect, error order, domain or other published outcome returns prior-authorised requirement work regardless of consumer inventory; no weakening variant is admitted |
| Kinds | `joint-verification` holds for the stated baseline joint burden; interference may be present or absent. Parallel speedup alone does not qualify. Proposed `step-coordination` is not inferred from target scheduling: this entry's source mechanism supplies no single necessary external-order answer or second complete route |
| Transition | OPL's incremental equivalence proposal remains secondary, not independently established migration evidence. §8.2 hands it to catalogue-evolution. The entry's custody, supported stopping, mixed-stage and temporary-retirement duties are authored preservation qualifications, not a proven source protocol |
| Evidence/Empty/agent lens | A is advocacy for these mechanisms; no reported defect-reduction measurement. Agent serial-reasoning/context savings remain §8.3's hypothesis, with fabricated purity/algebra and omitted runtime duties as risks. No exact-entry known use or effectiveness claim follows |

§4.1 places CC-50 among restrictions that can remove interleaving obligations;
the entry narrows that to excluded application interactions and retains actual
runtime duties. §4.2's hidden-sharing/nonassociative restrictions are
qualifications, not permission to exclude published inputs. §4.6's dropped
determinism is not a branch of this preservation move. §4.11's conflicting
scaling claims and tolerant versus deterministic reduction advice are not
settled by catalogue reputation; actual equivalence and bounds decide here.
§5.3's OPL/PPP/SPP rows map loop parallelism, divide-and-conquer, deterministic
patterns, scatter variants, nesting and reduce to CC-50 without admitting every
form interchangeably. §5.2's screened computation classes remain screens;
§3.10's performance-only strategy group remains the closing slice's work.
§6/§7 retain missing books and defect data. §8.1's naming/admission proposals
and §8.3's serial-trace agent claim supply no proof. The research register is
unchanged.

## Whole-predicate comparisons and admission

Maintainer discovery searched every route's Choose-when and every signal for
serial, parallel, deterministic, commute, interleaving and refinement terms.
The extraction/empty-term controls passed. This searches words, not whole
semantic coverage; it supports neither a universal absence claim nor an
application shortlist. Relevant full predicates and hard conditions were read:

| Entry | Whole-predicate distinction |
|---|---|
| `take-concurrency-out-of-the-verified-scope` | Requires entire entries running alone, only entry-point access, affordable latency and authorised concurrency loss. The new move permits simultaneous independent task execution; it does not supply that serial-execution contract |
| `make-updates-commute` | Requires shared updates ordered only for overwrite/fold reasons, no promised order, a commuting restatement and complete invariant preservation. Ordered associative noncommutative concatenation fails its any-order condition but can qualify here |
| `choose-linearizable-objects` | Its joint route requires correctness expressible per shared object as its sequential specification; its other route excludes cross-object outcomes. This computation composition can span task/result objects and requires a specified deterministic meaning, not merely some real-time-consistent linearisation |
| `publish-shared-updates-at-phase-boundaries` | Requires fine-grained generation coordination, isolated completed inputs/private results, complete exchange and no within-phase order promise. A single ordered composition needs neither that baseline nor repeating exchange; a qualified generation algorithm may independently fit both |
| `give-each-thread-a-rely-and-a-guarantee` | Requires mutable state with known multiple writers, enforceable interference relations and preserved assertions. Isolating access/removing arbitrary application communication is a different software intervention; a private-result grouping case need not have those writers |
| `prove-on-the-abstract-specification-and-refine-down` | Requires code-level cross-owner interference, refinement-preserved property and affordable whole-system refinement, and leaves software boundaries unchanged. This move changes actual computation/access; the private-result no-interference case also fails its necessary yes answer. An independently qualified abstract proof can coexist without supplying this runtime contract |
| `split-a-joint-check-along-small-tight-interfaces` | Requires costly interleavings, few visible events/variables, small tight safety assumptions and paid premise checks. It splits the check with fixed software parties; it does not supply deterministic software primitives/access restrictions. Merely having small task interfaces establishes neither route |
| `allocate-compatible-subcontracts` | Requires absent sufficient allocation, concrete contract-theory composition/refinement, consistency/compatibility and actual conformance. Patterns here need not introduce a new general subcontract allocation; allocation alone supplies no serial-equivalent algorithm |
| `use-a-convergent-replicated-data-type`; `coordinate-only-the-non-confluent-pairs` | The former's joint route needs replica convergence via commuting type operations and merge/delivery qualifications; the latter needs classification of invariant-confluent operation pairs and coordinated residue. Neither supplies deterministic ordered computation, and this entry does not imply their complete predicates |

The near miss tests absence of a remaining joint composition burden, while the
contrast tests numerical preservation; neither depends on merely naming the
pattern. Both factual answer memberships and unknown retrieval were checked
against the predicate. Complete input/result/effect/failure/progress accounting,
transition/checkability and all typed targets were read against the guide.
Current-unit regroup is explicitly owed for actual separation/unknown holders;
its local contract qualifies baseline owners, outcomes and stopping state.
The inverse concerns proposed tasks and separately owes current-state recovery.

First admission: author/admitter `coordination-serial-equivalence-k387`, owner's
commissioned maintenance scope, self-admitted/active/untested. No older exposure
or design contract changes. The entry's one quotation maps to CC-50's checked
After field and McCool VI.E, concerning grain adjustment. A changed-word control
must remain unmatched; finite text matching is not a source theorem. One
separate new-pattern review follows; no in-session reviewer was spent.

## Verification

`task catalogue:generate` generated 2113 views; `task catalogue:check` passed
at input digest `a81a8885a7f9eada`. Route/signal extraction covers 124 entries,
145 routes and 324 signals; extraction and empty-term controls passed. Discovery
is maintainer accounting, not bounded application retrieval or a novelty proof.

Unlinked enumeration gives 318 rows over 124 entries (124 baseline, 194 others).
The new entry's three rows are the deliberate baseline, local current-unit
regroup and inverse. Unlinking its phase-publication target in a copied entry
adds exactly that row (319), removing none. No admitted exact-mechanism target
was assumed for either local proposal.

CC-50 is named once among the register's 95 units; deleting/duplicating its row
gives zero/two while every other emitted unit/comparison row stays identical.
The full audit exits 1 for 49 later-leaf gaps; it does not claim node completion.
The unchanged nonunit rows are historical overlap/comparison accounting.
The quotation helper reports one source excerpt and two HTML anchor attributes;
only the excerpt is a quotation. It maps to CC-50's After field and McCool VI.E.
Its changed-word counterpart fails both register matching and the scoped primary
text check. Both scratch runners pass shellcheck.

`task check` ran `bash scripts/check.sh`: all 12 principal checks passed,
including locked workspace tests and all six final books, with zero failing
books. The repository path list and all 4646 declared static file subjects
(4639 jj-tracked paths plus seven scratch/script/source subjects) match
SHA-256 before/after item by item. The window ends before this reporting,
archive creation, brief promotion, review creation and retirement. Dynamic
mutation stimuli, outputs, VCS/build metadata and external tool/dependency
state are outside its frozen set; no full-environment snapshot is claimed.

The [validation archive](https://github.com/Linkuistics/grove/blob/a0e7825e50e7a72ddf380e215f5cacc7a0b2a6b1/docs/catalogue-evidence/coordination-serial-equivalence-k387-validation.tar.gz)
retains selected pre-reporting inputs, scripts, outputs, mutation recipes and
subject/hash maps. Primary PDF/extracted text remain local scratch, with URL,
read scope and PDF digest recorded rather than republished. This is scoped
measurement evidence, not a portable runner or complete source snapshot.
Catalogue navigation and repository checks establish no runtime correctness,
selection efficacy, proof-cost reduction or actual application preservation.
The separate new-pattern review and other live slices keep this node and its
ancestors open.
