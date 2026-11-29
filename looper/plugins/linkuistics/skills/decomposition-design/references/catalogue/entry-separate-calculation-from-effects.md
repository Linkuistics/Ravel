---
id: separate-calculation-from-effects
substantive-revision: 3
title: Separate calculation from effects (functional core, imperative shell)
kind: re-conception
entanglements: [logic-effects, caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [functional core imperative shell, decisions as values, extract service from smart UI]
conditional: [transition, checkability]
---

# Separate calculation from effects

Adapted from row C50 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The cases
below are invented; they are neither executions nor results. Selection comes
first: read the route for your tag, its preconditions and the near miss before
the application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules this entry answers to.

## Selection

**Entanglement.** Checking a report's calculation requires database, clock and
delivery setup because one procedure reads rows, decides eligibility, formats
results and publishes them. Callers reconstruct failure and retry duties.
`logic-effects` names the computation/effect dependency; `caller-obligation`
applies only where callers duplicate that execution protocol.

### Route: logic-effects

**Choose when:** A calculation or decision can be specified over explicit input
values, and its result can be executed under a separately stated freshness and
failure contract. Read the preconditions and atomicity counterexample before
selecting it.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing
claim; the adapted mechanism does not establish this selection condition.

**Routing answer:** yes, to the guide's `logic-effects` question.
**Question revision:** 1.
**Routing rationale:** applicability requires a value result with a separate
execution contract, exactly the fact that question asks. This is necessary,
not sufficient: atomicity and resource preconditions still need checking.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: caller-obligation

**Choose when:** Callers duplicate an execution or recovery protocol that a
shell can own under the existing public contract, and a meaningful calculation
can move to explicit input/result values with a separate freshness and failure
contract. Check [the preconditions](#conditions), including whether the caller's
choice is required and whether deciding and acting must be atomic.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing
claim; this tag has a narrower predicate than the computation/effect route.

**Routing answer:** yes, to the guide's `caller-obligation` question.
**Question revision:** 1.
**Routing rationale:** duplicated execution or recovery duties are a necessary
condition of this tag's predicate. A clean calculation alone does not imply it.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the interleaved procedure's calculation and
execution responsibilities into core and shell owners. A current-unit regroup
alternative is therefore owed. In a baseline with an orchestration unit and a
publication adapter, inspect grouping those current units; recombining the
future core and shell is only an inverse. If the scoped comparison design
contains just one unit, record that structural fact rather than invent a pair.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes unless a tag is named explicitly.

**Signals:**

- `logic-effects`: testing a calculation needs a live database, network, real
  clock or extensive effect mocks; inspect whether the dependence is essential.
- `logic-effects`: changing the input acquisition mechanism forces changes to
  calculation rules, or a rule change requires restaging the environment.
- `caller-obligation`: callers repeat delivery sequencing and failure recovery;
  inspect who should own that protocol before drawing a new boundary.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Required inputs and result meaning are expressible as values | Well-formedness | List fields, units and errors; first make hidden inputs explicit |
| Snapshot age and read consistency meet the promised observation | Preservation | Name reference time/version and allowed staleness; retain an atomic owner operation if no snapshot can meet the promise |
| The shell can execute the result while preserving order, failures and externally visible outcomes | Preservation | Trace normal, partial-failure and retry paths; establish an execution protocol before extraction |
| The core owns meaningful decision policy and the shell's extra protocol repays its cost | Quality | Compare a rule change and an effect failure against baseline; an unsupported prediction makes this a probe candidate |
| Required behaviour and authorised change scope are known | Authority | Retain the existing promise; a changed consistency/failure promise goes to its contract owner |
| `caller-obligation` only: moving execution/recovery ownership into the shell preserves every required caller choice | Preservation | Compare caller traces with the public contract and identify who owns each choice. If a required choice would disappear, this route fails; retain an explicit input/operation for it or obtain an authorised promise revision. Missing ownership evidence leaves this condition unknown, not satisfied |

**Contraindications and alternatives.** If deciding and acting must be atomic
against changing shared state, keep them in one invariant-owning operation, or
use a purposeful port whose contract supplies the atomic operation. If the
calculation is trivial and all policy stays in the shell, leave the design as
is or regroup the forwarding layers. If materialising the snapshot violates
resource bounds, consider a bounded stream or an explicit incremental protocol;
do not silently drop the bound to make the core pure.

**Near miss.** Reserving the last seat reads availability and then writes a
reservation. It resembles a calculation followed by an effect, but returning
“reserve” from a stale snapshot does not preserve exclusive allocation. The
distinguishing fact is that the required invariant spans decision and execution.
Retain atomic ownership; merely separating the two introduces a race.

**Forces.** Explicit inputs make rules inspectable and directly checkable;
snapshot acquisition, interpretation and execution become explicit obligations.
This can reduce what a calculation caller knows while increasing what the
composition must guarantee. Prefer it only when the resulting boundary hides a
real decision and the effect protocol remains manageable. (DM C50)

## Application

1. The designer names the observation surface: snapshot semantics, report bytes,
   ordering and failure behaviour. Trace one normal and one failing execution.
2. The designer assigns values and calculation errors to the core; acquisition,
   time selection and publication outcomes to the shell. Include time as an
   explicit input where it changes the calculation.
3. Revise the design so the core maps those values to a report or a proposed
   action. The shell interprets that result; it does not silently re-decide policy.
4. When implementation is authorised, extract behind the existing external
   interface. Compare the old and candidate calculations on the same snapshots
   before switching the shell to the new result.
5. Check the actual acquisition/publication path as well as the core, then take
   the process's preservation and improvement verdicts on the same frame.

**Transition (conditional field).** For an existing report
service, keep the previous external operation available while the new calculation
is compared privately. Only one path publishes; shadow comparison must not
duplicate effects. The migration owner records a supported stopping state with
one selected calculation and the unchanged external contract. The maintainer
removes comparison scaffolding only after evidence and consumer conditions are
met. If results have already been published, recovery must account for those
observations; choosing the former calculation does not undo publication.

## Result

**Contracts.** The core receives a validated, explicitly scoped snapshot and
formatting policy; it returns deterministic report bytes or a stated calculation
error, without ambient I/O or time. The shell obtains the promised snapshot,
supplies policy, publishes according to the existing delivery contract, and
reports acquisition/publication failures. Callers use the external report
operation; they do not assemble the internal protocol. Resource and encoding
limits remain part of that external operation.

**Preserved obligations.** For the same authorised snapshot and policy, preserve
report content/order and calculation errors. Preserve the operation's promised
read consistency, publication semantics, external error mapping and resource
bounds. Characterisation of a working reference supports only the observed
scope; it does not establish that every historical behaviour is required.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Calculation policy produces the required report | Moved from interleaved procedure to core | Fixed cases and comparison on protected snapshots |
| Snapshot consistency and freshness | Moved from interleaved procedure to shell/acquisition owner | Version/age and concurrent-change scenarios at the real acquisition boundary |
| Publication failure, retries and externally visible ordering | Moved from interleaved procedure to shell | Failure injection and observation of effects; no invented exactly-once guarantee |
| Callers coordinate internal stages | Moved to shell where the original contract permits it | Drive the public operation without stage assembly |
| Complete, correctly encoded result/error values | Introduced; core produces only the declared variants with the specified meaning | Core contract cases cover each variant and encoding constraint |
| Total interpretation of result/error values | Introduced; shell adapter handles every declared variant and preserves its meaning at the external operation | Exhaustive variant handling and external result/error mapping checks |

No required promise is dropped. A proposal to relax freshness or delivery is a
separate requirement move with owner acceptance.

**Costs and failure modes.** The core may require materialisation and extra
value translation. The shell still needs real adapter checks. Stale snapshots,
partial execution, incompatible encodings and unhandled result variants can
break the composition while pure tests pass. If the shell contains all decision
policy, the split buys test syntax rather than independence. (DM C50)

## Check and recovery

Check **preservation** through identical-snapshot comparisons and the external
operation's successful and failing paths, including stale input, acquisition
failure and publication failure. These are proposed checks, not results.
Uncovered concurrency, load or consumer assumptions stay explicit.

Check **improvement** with the same rule-change scenario before and after:
which parties must know the formula, which dependencies a core check needs,
and what the shell must now guarantee. A smaller core alone does not pass.
Compare setup burden: core checks should use explicit values without a live
database or clock; system acquisition checks remain necessary. This is a
predicted burden change, not a removed behavioural obligation.
Falsifiers include a rule change still touching every effect adapter, hidden
time reads in the core, or extra caller sequencing that outweighs the gain.
No verification-cost saving is claimed without measurements of local and joint
obligations; these design-time comparisons are proxies.

**Verification benefit (conditional field).** The local property is report
content/order and calculation errors for fixed snapshot and policy values, at
the core value boundary. Compare the parties, ambient dependencies and state
needed for that check with the interleaved procedure. For the external report
operation, record the joint extent of acquisition, freshness, encoding and
publication obligations across core and shell. Snapshot validity, total result
interpretation, failure ordering and resource bounds remain composition
assumptions to discharge at their real boundaries. No joint-extent counts or
verification savings have been measured for this invented case.

**Inverse/recovery.** Before external exposure, recombine core and shell behind
the same public operation if the new boundary does not repay its cost. After
publication, structural recombination may still be possible, but already observed
reports require the service's authorised correction policy. There is no general
safe undo of an external effect. Failure returns to the process's recovery
decision; it does not trigger automatic reversal.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No substantive policy can move into the core, or added protocol costs dominate |
| `alternative-to` | Purposeful ports (DM C51; unlinked) | Mechanism independence is needed but the operation must retain an atomic effect contract |
| `alternative-to` regroup | Regroup current orchestration and publication ownership (unlinked) | Where those units exist in the baseline and callers coordinate their protocol, assign one owner the public operation; compare reduced caller duties with the retained calculation/effect coupling and any isolation constraint |
| `inverse-of` | Regroup core and shell (named unlinked alternative) | Under the preserved public contract, the boundary costs more reasoning than it hides; this reverses structure, not published effects |
| `enables` | Isolate a calculation behind a value contract (named unlinked alternative) | Once inputs are explicit, the core can change without effect adapters changing |

Bounded replacement is a possible delivery of this mechanism behind the same
public operation, contingent on oracle reach, state and consumer evidence. It
changes how the result is reached, not the mechanism, so it is a separately
registered variant rather than a second decomposition alternative; this entry
prescribes no replacement recipe. The relation typed `regroup` above is the
owed current-unit counter-move under the [guide's counter-move rules](guide.md#counter-moves);
it nominates the orchestration/publication grouping, not every partition, and
a known isolation violation defeats that nomination. The calling process owns
comparison accounting, judgement and campaign bounds.

## Evidence

**Origin.** Adapted from the combined research's C50 transformation. The positive
routing predicate, report case, contrast, checks and field structure here are
our synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Values in / decisions out isolates calculation from effects | DM C50 reports sans-I/O documentation and Seemann as report/advice, and Bernhardt as advice at synopsis depth. The two surveys share Bernhardt; they are not independent corroboration. |
| Snapshots and execution retain obligations | DM C50 records staleness, partial execution and shell-policy counterexamples. The specific contracts here are design synthesis, not measured effects. |
| Per-kind predicates and necessary routing answers identify this move | New synthesis from the stated mechanism and tag meanings; no measured retrieval result. The caller route adds the duplicated-protocol condition explicitly; both routes still require the full precondition read. |
| The move is catalogued where the effect context is a user interface, with a choice rule matching the value-input precondition | Schwentner's Extract Service from Smart UI and Extract Entity from Smart UI (full access). The before-condition: "Smart UI is a pattern (in DDD considered an “anti-pattern,” see [Evans2004, p. 76]) that mixes up UI code and business logic." Extract the logic into a method; if it uses the class's fields, move logic and data into a new entity, and "if it works only on its parameters, Extract Service from Smart UI might fit better." Via the catalogue-moves register, CM-30 (A; every example section is empty). Our reading: the service branch is this entry's mechanism with the UI as shell, and its choice rule is the first precondition; the entity branch moves state with its logic and is not this move |
| The state-moving form keeps an observer-synchronised copy in the presentation | Fowler's Duplicate Observed Data, for "domain data available only in a GUI control" that domain methods need (1st-ed. summary), and his big refactoring Separate Domain from Presentation (name only). Via the catalogue-moves register, CM-30 (A). **Recorded, not adopted:** both relocate state rather than separate a calculation, so they give no alias and support no claim here |
| Separating logic from what acts is a stated decomposition criterion, and the parts that act depend on the logic, not the reverse | Moseley & Marks: "The first thing that we're doing is to advocate separating out all complexity of any kind from the pure logic of the system". Their reference rule: the essential state "can make no reference to either of the other parts", and the logic "will make no reference to any part of the accidental" specification (*Out of the Tar Pit*, §6, §7 and Figure 1; full). Riel's 3.5: "the model should never be dependent on the interface. The interface should be dependent on the model." (1996 list; summary). Kapferer's decomposition criterion DC-5 separates processing or business logic from input and output code, a criterion Service Cutter does not cover (2019, Table 2.1; full). Via the catalogue-forces register, CF-30 (A). Supports the mechanism claim and the Contracts' direction: the core returns values without ambient I/O or time, and uses nothing of the shell, which interprets its result. Our reading, for which cases: Moseley & Marks's logic derives values from state, so their separation is this entry's where the result is a value the shell executes; logic that must decide and act atomically against changing shared state is the seat near miss's case, and they give no case of it. Their accidental parts are performance state and control, not the acquisition and publication the shell owns, so the rule's direction, not its three-part division, is what carries over. **Recorded, not adopted:** their removability test, that the system "should still function completely correctly" with the accidental but useful parts removed (the same sections), as a check. The shell's acquisition and publication are required behaviour, so removing them does not leave the operation correct; the test separates accidental state and control, which this move does not move |
| Separation lets each part be restricted to a less powerful language, and less power makes a part easier to understand | Moseley & Marks: "The vital importance of separation comes simply from the fact that it is separation that allows us to" restrict each component's power independently; "the more powerful a language (i.e. the more that is possible within the language), the harder it is to understand systems constructed in it."; and "there is no sense in having control specification primitives in a language for specifying state." (§4.4, §7.3.2; full). Via the catalogue-forces register, CF-75 (A). Supports the Forces' claim that explicit inputs make rules inspectable, and the Verification benefit's local property at the core value boundary, with no ambient dependency. The source claims no verification saving, and this entry claims none. **Recorded, not adopted:** a core restricted to "different subsets of the same language, provided it is possible to forcibly restrict each component to the relevant subset" as a check. It would enforce the Contracts' exclusion of ambient I/O and time, which the hidden-time falsifier already names, and the source gives no case, so a new check would be a material change resting on an argument. The language delivery of `keep-state-and-iteration-in-a-verified-library` (named, not linked, as this entry's other targets are) is a different move: its route needs a property checked together with state that outlives an invocation, which this argument does not state |
| A calculation can receive its required data as input and return a value without consulting provider application state | MAP's [Computation Function](https://api-patterns.org/patterns/responsibility/operationResponsibilities/ComputationFunction), public Context/Problem/Solution (fresh primary read; A, pattern argument), via catalogue-evolution CE-05 / MAP-14. General-form support for the existing value calculation boundary only; absence of provider application-state access does not establish the core's stronger exclusion of ambient I/O/time, determinism or a safe separate execution contract. [Retrieval Operation](https://api-patterns.org/patterns/responsibility/operationResponsibilities/RetrievalOperation) (MAP-15) still consults state; [State Creation Operation](https://api-patterns.org/patterns/responsibility/operationResponsibilities/StateCreationOperation) (MAP-16) and [State Transition Operation](https://api-patterns.org/patterns/responsibility/operationResponsibilities/StateTransitionOperation) (MAP-17) change it. These roles are recorded, not adopted as new contracts or checks. Creation's Solution explicitly permits internal reads such as duplicate checks despite its sketch caption's no-read wording. No alias, selection condition, source-reported use of this entry or efficacy claim follows |
| Recipient computation and message dispatch can be described as separate responsibilities | Hohpe/Woolf's [Recipient List](https://www.enterpriseintegrationpatterns.com/patterns/messaging/RecipientList.html), public two-part explanation (fresh read; A), via catalogue-solutions CS-13. General-form consistency evidence for the existing calculation/execution distinction only: one part computes recipients and another traverses them to send copies, although implementations often combine them. The source supplies neither pure explicit inputs nor freshness, atomicity, partial-send or recovery guarantees; no selection clause, alias or execution protocol is adopted |
| An application operation can own interaction work otherwise duplicated by its clients | Randy Stafford's [Service Layer](https://martinfowler.com/eaaCatalog/serviceLayer.html), public intent/motivation (fresh read; A), via catalogue-solutions CS-16. General-form consistency with the existing callers-coordinate-internal-stages obligation row only: transactions and response coordination sit behind the application's operations. The summary also places business logic there; it specifies neither a pure core nor explicit input/result values, freshness, failure/retry semantics or preservation of required caller choices. No service-layer alias, pure-calculation evidence, new protocol, selection clause or efficacy claim is adopted |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |
| Smaller pure components improve agent reasoning more than human reasoning | Hypothesis for this case; no comparative evidence in the entry |

DM §6.3 records correlated absence of failure reports for the general pattern;
absence is not evidence of safety. Sources are reached through the survey's
primary-source register; admission relied on its reported access extent.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.7, row C50, plus its §6.3 limitations.
Access here is survey-mediated, not a fresh primary-source read. This entry
paraphrases that row's mechanism and counterexamples; its routing conditions,
checks and invented cases are synthesis. No primary text is quoted from that
survey, and no
permission to reproduce primary prose, code or figures is inferred from survey
access. Admission must retain those reuse limits and the survey's primary
locators/access record; any stronger primary-source claim requires its own
locator and access evidence.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-30 and
§1 (access and licences). Its access was full for Schwentner's two Smart UI
entries and summary or name only for Fowler's first edition. The quotations
are the register's, which it checked against its saved source texts, and
their locators are the register's. Schwentner's catalogue carries no licence
and Fowler's book is summarise-only, so nothing here adapts their wording.
Neither states what the move preserves; this entry's preservation claims are
its own. The entity branch and Duplicate Observed Data are cited for CM-02, the
placement of a responsibility with its data.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-30,
CF-75 and §1. Access was full for Moseley & Marks's paper and Kapferer's
thesis, and summary for Riel's heuristics list. The quotations are the
register's, which it checked against its saved source texts. The sources are
summarise-only, and nothing here adapts their wording. The criterion names
gave no alias. Criteria judge a cut and preserve nothing, so this entry's
preservation claims stay its own. The records' other sources, and the
proposals not adopted, are listed in the register's dispositions for CF-30
and CF-75.

The catalogue-evolution merge used CE-05 and its MAP-14–17 strands in
`docs/research/catalogue-evolution-a.md`, §3.3, §5.1 and §1. Public
Context/Problem/Solution sections were read directly; Computation Function's
Related Patterns supplied the state-access contrast, and State Transition's
Related Patterns supplied an optional service split, recorded without adoption.
Full book forces/consequences and linked experience reports remain unread.
These pages share authorship and are not independent corroboration. Their
roles do not supply the entangled calculation, snapshot/failure/atomicity
contract, preserved state outcomes, exception/idempotence policy, result
check or transition. Existing preservation and check claims keep their prior
provenance. All pages are summarise-only; no new quotation, code or figure is
reproduced. The repository's
`docs/catalogue-evidence/evolution-operation-effects-k505.md` maps the
locators, distinctions and unsupported fields.

The catalogue-solutions CS-13 merge used
`docs/research/catalogue-solutions-a.md`, §1–2, CS-13 and its §4.2 source row.
Recipient List's public problem/solution and two-part explanation were read
directly through the book-continuation notice. EIP's identified core elements
are CC BY 4.0; surrounding prose is copyrighted. Fresh summary only: no new
quotation, code or figure. The full book remains unread. Unsupported snapshot,
execution, authority, phase and transition fields and the locator mapping are
in `docs/catalogue-evidence/solutions-application-and-effects-k532.md` in the
repository. Existing sources retain their access and correlation limits.

The catalogue-solutions CS-16 contribution uses
`docs/research/catalogue-solutions-a.md`, §1–2, CS-16 and its §4.3 bundled
PoEAA referral. Stafford's public intent and complete motivation were read
through the chapter-continuation link; the diagram, chapter and full book
remain unmined. No adaptation grant established; fresh summary only, with no
added quotation, code or figure. Evans's Services referral is a different
domain-placement rule, recorded without adoption. The repository's
`docs/catalogue-evidence/solutions-construction-and-operations-k533.md`
owns that comparison, unsupported fields and locator mapping. Existing sources
retain their access and correlation limits.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. The illustration does
not change either value. Known uses of this exact entry: none. Source-reported
uses of related approaches remain source evidence only.

**Admission record.** Author: Grove's commissioned catalogue-design and
integration sessions. Admitter: the commissioned seed session
`catalogue-structure-k125`, acting under the repository owner's scope grant for
the seed catalogue (`strategy-catalogue-k29`). Independence: **self-admitted**
— the admitter is in the same agent lineage as the authors, so admission
supplies no independent support. Rationale: the full entry was read against the
entry form; each tag's predicate implies its `yes` answer (duplicated protocol
for `caller-obligation`, a value result under a separate execution contract for
`logic-effects`); the seat-reservation near miss tests atomicity, distinct from
the contrast's quality condition. The admission locator is the commit that
records this admission; the evidence register holds the record.

**Revision record.** Substantive revision 3 makes the caller-choice
preservation qualification explicit and typed, and binds both answers to
question revision 1. Revision 2 gave each tag its own predicate and necessary
routing answer, and separated current-unit regrouping from the inverse.
Earlier revisions remain in VCS; none has an application record. Promotion
from the design specimen into this catalogue was editorial: it removed a
process-policy restatement from Relations, repointed links and recorded
admission, and changed no mechanism, predicate, necessary answer,
preservation or check claim. The evidence register maps the specimen's locator
to this one. Integration of the structure review (`catalogue-structure-k134`)
was also editorial: it declared the two conditional fields already present,
typed the existing regroup relation's role and changed no claim. An
editorial change by `moves-invariants-and-effects-k198` merged the
catalogue-moves register's CM-30: one alias for an established name and the
catalogue's evidence, recording the state-moving forms without adopting them.
No claim changed. An editorial change by
`forces-effects-and-verification-k265` merged the catalogue-forces register's
CF-30 and CF-75 as evidence for the mechanism, the Contracts' direction, the
Forces and the Verification benefit, with no alias; the removability test and
a restricted subset are recorded as checks not adopted. No claim changed.
An editorial change by `evolution-operation-effects-k505` merged CE-05's
MAP-14 as general-form evidence for the value calculation boundary, recording
MAP-15/16/17's roles and optional service split without adopting them. No
mechanism, predicate, necessary answer, preservation or check claim changed;
substantive revision 3, its admission and untested exposure remain.
Consumers identify this text by its enclosing VCS commit or export digest.

Editorial evidence by `solutions-application-and-effects-k532` merges CS-13
as consistency evidence for the existing mechanism only. Substantive revision
3, admission and untested exposure remain: no mechanism, predicate, necessary
answer, preservation, check, alias, relation or application result changes.
The external delivery record maps the earlier and current source locators.

Editorial evidence by `solutions-construction-and-operations-k533` merges
CS-16 as interaction-ownership consistency only. Substantive revision 3,
admission and untested exposure remain: no mechanism, predicate, necessary
answer, preservation, check, alias, relation or application result changes.
The external delivery record maps the earlier and current source locators.

**Agent premise.** Human advice assumes effect setup and understanding a protocol
are significant work. An agent may make extraction and test generation cheaper,
but can also reproduce the snapshot race or build a shell that owns every rule.
Better separate reasoning is a hypothesis. Cheap coding/testing alone does not
remove preservation obligations; if equivalence evidence is stipulated near-free,
retain the actual effect, consumer and state-transition obligations separately.

## Examples

**Invented positive case.** A monthly usage report promises output for a closed,
versioned input batch. Its calculation combines rounding and eligibility policy
with retrieval and publication. Supply the batch, policy and report period as
values; compute bytes in the core; acquire and publish in the shell. A rounding
rule change should be inspectable without live delivery infrastructure. Test
that prediction and all external guarantees before accepting it.

**Invented contrast.** A report wrapper copies an already computed value while
its shell still decides eligibility, rounding and all error policy. Extracting
the copy into a pure core changes test syntax but leaves every real rule change
coupled to the shell. Retain the baseline, or move meaningful policy before
claiming an independent calculation boundary. Unlike the seat near miss's
atomicity failure, this tests the quality precondition: a boundary must hide a
real decision to repay its protocol and translation costs. It uses DM C50's
shell-policy counterexample, not a reserved trial system.
