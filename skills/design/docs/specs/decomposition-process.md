# Decomposition design: a bounded redesign process

<!-- tc: pending because issue 9 converts the method's material when it revises the method -->

## Purpose and standing

Make a requested system easier to change and check by changing the decisions
that prevent its parts from being understood separately. A boundary drawing
alone is insufficient: responsibility, representation, algorithm, state,
interface, dependency and coordination are all design variables. Required
behaviour remains the reference throughout.

This is the candidate method for authoring and trials, **not demonstrated
effective**. The [frozen judgement core](#joint-evidence) permits scoped support
and explicitly labelled design judgement, with named gaps blocking the relevant
verdict. It applies equally to favourable and unfavourable evidence, current
comparisons and historical refinement. Acceptance supplies no evidence or work
authority. The [trial hypotheses](#evidence-policy-hypotheses) are not authoring
prerequisites or selectable alternative policies.

Candidate verdicts remain separate from comparison completeness and cumulative
investment. Keep actual selections, publications, independently supported witnesses
and the actually live state distinct. Missing support is never clearance. Required
work has priority, checks cost work, registrations are not refunded, and purpose-
bound reserves cannot authorise unrelated work. Receipt capture can exhaust its
bounds and leave a boundary unclosed; no free reporting or safe recovery follows.
The [origin lifecycle](decomposition-origin-evidence.md) adds historical mapping
and paid acceptance checking to the common core. Unsupported containment or
continuation remains unclassified or stopped, as specified below. The successor
replay remains withdrawn; its arithmetic supplies no reachable exit claim.

The complete loop is new synthesis; no source tested it. Local recommendations
retain their evidence limits. A smaller file, more components or a shorter
explanation proves no improvement. [S §2.2, §2.8, §5][S5]

**Evidence labels.** **Sourced recommendation** means an adoption of a finding
reported in the linked synthesis or survey, with that source's limits. **New
synthesis** means a method decision joining or modifying those findings.
**Hypothesis** means an expected benefit that trials must establish. These
labels do not turn a survey's commissioned agreement into independent support.

The editable [visual companion](decomposition-process/README.md) presents the
iteration, verdicts and ownership. In every graph, the dark node labelled
“Start here” is the reading entry; numbered edges carry order. The figures
summarise this contract and do not establish correctness.

## Authority, scope and vocabulary

**New synthesis**, from [S §5.1–5.2][S5]. The contract owner establishes required
outcomes and compatibility constraints. A designer may challenge an assumption
and propose a changed requirement; only its authorised owner accepts the change.
The method grants no extra authority to change behaviour, deploy, or replace a
system. An approved requirement revision creates a new comparison baseline;
it is not a simplification credit against the old promise. It retains the same
campaign's spent work and remaining bounds; approval of behaviour is not approval
to restart or extend the campaign.

Use the [shared decomposition vocabulary][terms]. A component can be any
responsibility with a contract; it need not be a service, package, class or file.
Keep logical ownership distinct from deployment. “Small” always names its
quantity: implementation volume, knowledge needed for a change, invariant state,
operational responsibility, context load, or transition extent.

The **campaign** is the bounded application of this method to a stated goal.
An **iteration** is one coherent candidate increment ending at a declared
judgement boundary, including any bounded correction and rejudgement within it.
Several edits may implement one increment. A useful
observation or eliminated option is information progress; it is not automatically
design improvement.

The proposer supplies alternatives; the judge challenges their evidence; the
contract owner settles requirement authority. These are responsibilities, not a
required team size. The proposer cannot supply the only evidence for promotion.
The [judgement contract](#judgement) specifies what independence can and cannot
mean when there is no executable system.

## Declare the campaign before generating alternatives

**New synthesis**, from [S §5.2, steps 0 and 7][S5] and [DI §10.3, §12][DI10].
Record the following in the owning brief or design artifact, in ordinary prose
or tables; this is a suggested record, not a new machine schema.

| Declaration | What makes it usable |
|---|---|
| Goal and scope | Requested outcome; affected responsibility and composition; what is outside this campaign |
| Required behaviour | Outcomes, failure cases, invariants, compatibility and resource constraints, with owners and evidence |
| Design freedom | Incidental choices that may change; unknowns; proposed requirement revisions kept separate from approved ones |
| Comparison scenarios | Normal and failing use plus independent change scenarios; their source, author and limits |
| Mode and selection rule | Why the available judge supports risk-led, set-based or bounded candidate search; fixed recurring-burden rows, each row's better/equal/worse meaning and evidence standard, and the decision owner for crossing trade-offs |
| Judgement | Who or what judges each verdict, observation surface, evidence scope, disagreement handling and tripwires |
| Joint evidence | Scope and permitted evidence kind for each row and consuming claim under the [frozen core](#joint-evidence); scoped derivation, labelled judgement or a named gap. Record premises, disagreement, dependencies and acquisition limits without inventing a confidence guarantee |
| Investment | Before generation, hard dimensional ceilings for one-off discovery/design, production, equivalence, transition and review/coordination; calendar/disruption limits separately; recurring burden and upkeep horizon. State affordability, owners, stopping/recovery allocations and the current spend snapshot |
| Comparison scope | Initial campaign reference, current baseline units/shared obligations, finite grouping nomination rule and extent, searched/unsearched scope, and the judge who challenges relevance; carry accepted gaps from earlier iterations |
| Iteration boundary | Allowed move extent, coherent result to judge, evidence required there and a per-iteration spend limit; declare R routing reads, F full-contract reads and N total registered challenger variants under the catalogue contract, including independent proposals, rereads, counter-moves and delivery supplements |
| Exit and bound | An externally inspectable fact about the design's use; a numeric iteration cap and total judgement-attempt limit, including baseline checks, corrections and investment refreshes. Investment owns cost/disruption limits; any tighter limit is recorded there. Stop new work at the first exhausted bound; the last funded judgement may establish the exit |

When an implementation constrains the design, call the existing-system interface
for behaviour classification and preservation scope before fixing this frame.
Declare the decision owner for trade-offs and the person or session that records
verdicts separately from the independent evidence used to support them.

Fix the required scenarios and judging frame before generating alternatives.
For a design from a brief, use an independently supplied scenario set where
available. Otherwise record author-supplied scenarios as such and require a
non-author to challenge them; do not rename them “independent.” A discovered
requirement or scenario is legitimate new evidence: version the comparison
frame and rejudge the retained selection, reference and surviving candidates
against it. Never silently replace the scenario on which a candidate failed. Verdict-relevant
view extraction, exclusions, mappings and declaration classes are part of this
frame; the [view contract](decomposition-views.md#comparison-frame) owns their
change adjudication and comparability requirements.

Before each iteration begins, identify its baseline (the retained selection,
or an explicitly unvalidated reference when none exists), selected concern,
permitted moves and verdict point within the campaign's declared limits. New information
may justify a later boundary; it cannot extend the current one until its results
look favourable. Reframing consumes the same campaign budget. No universal
iteration count is prescribed: the chosen number is judgement, not a research
result. [S §5.1, §5.2; DI §12][S5]

Retain the **campaign reference** before the first change: the pre-existing
design, or the first explicit comparison design drawn from a brief. An iteration
may compare with a later retained selection, but a terminal improvement claim
also needs judgement against this fixed reference. The migration comparison baseline fills
that role for existing systems. Frame revisions rejudge the reference and
survivors; they do not erase spend, accepted gaps or changed promises.

For a pre-existing design, before starting the first iteration the declared judge
checks the baseline against required behaviour and the exit. If both are supported
on the declared scope, stop with **no change needed**: record adequacy and retained
costs, and claim no improvement. This initial adequacy exception establishes a
supported retained baseline without requiring it to improve on itself. Otherwise
the baseline remains a reference until supported. If evidence is missing, spend a declared judgement
attempt on the named check, or stop undetermined with a precise handoff. Enter
redesign only once evidence identifies an unmet goal or a missing design decision;
missing evidence alone is not that decision. A first candidate drawn from a brief
cannot take this exit: it must undergo the alternatives and comparison steps.
This is **new synthesis** from the leave-as-is option and sufficient-
design exit in [DI §10.3 and §12][DI10].

This initial adequacy exit cannot be reused after a comparison-limited selection
to forget its accepted gaps. Resuming a campaign reads those gaps first.

### Choose a mode by the decision and the available judge

**New synthesis; mode effectiveness is a hypothesis**, from [S §5.3][S5].

| Mode | Choose when | One iteration delivers | Safeguard |
|---|---|---|---|
| Risk-led | One uncertainty blocks the goal or would reverse a consequential choice | A discriminating observation and, if supported, a revised candidate | Declare the uncertainty and consequences first; easy observations alone cannot choose the target |
| Set-based | Commitment is costly and credible alternatives can remain open | A smaller supported set or a justified choice in one comparison frame | Bound the set and comparison effort; eliminate on recorded constraints or evidence, not stylistic preference |
| Bounded candidate search | Executable or modelled checks can discriminate the relevant candidate changes | Checked candidates within the declared search domain | Checks must cover the changed obligations; unmodelled behaviour and improvement still need judgement |

Default to risk-led when a blocking uncertainty is known. Use set-based when the
main problem is premature commitment. An executable check on one property does
not make the whole design suitable for automated search. A mode change states
why the judge or question changed and retains the campaign's cap and history.
Incremental modification, component replacement and whole-system replacement
are transformation choices within a mode, not additional modes.

<a id="iteration"></a>
## One iteration

The steps below are **new synthesis** from [S §5.2][S5] and [DI §10.3][DI10].
Each step names its owner and observable result. Their order separates finding
evidence from deciding what it supports; it does not prescribe a session count.

### Select a consequential entanglement or missing decision

The proposer starts from the goal's blockers. Structure, co-change, runtime,
data ownership and coordination views propose candidates; no locator decides
that an intentional dependency is a defect. Search also for an absent owner,
failure rule, contract or composition decision. Record a missing decision with
the scenario that cannot yet be explained, rather than inventing an existing
coupling. [S §5.2, step 1][S5]

For each serious candidate, state: “changing or checking X requires knowing or
coordinating Y because of Z,” with the shared element, parties and trace. Name
the consequence for required behaviour or the next change/check. Choose first
by blocking consequence, then recurrence and breadth, then uncertainty that
could change the decision; state the actual tie-breaker. Existing-system forced
orderings constrain eligibility before this ranking. Intentional coupling can
be retained with its reason. A detector count cannot outrank the goal.

When choosing a transformation for the selected concern, invoke the
[catalogue selection interface](#catalogue-interface). Classification is a
retrieval aid: an unclassified concern remains valid and can produce an explicit
research or design question. The catalogue's procedure owns shortlisting and
reading entries; the loop owns the decision to use it.

### Generate alternatives that change the reasoning

The proposer retains the baseline and produces at least one materially
different challenger. Prefer another challenger with a different mechanism
where it could alter the decision and required comparisons leave capacity.
Before generation the decision owner opens the single
[comparison record](decomposition-catalogue.md#selection) and declares R/F/N.
It persists across proposer work, synthesis, catalogue calls, kinds and delivery
variants. N bounds all challenger variants ever registered in this iteration,
not just the current shortlist; rejected/deferred columns do not refund it.
The catalogue owns this accounting procedure even when no lookup occurs.
There is no independent proposer allowance or nested delivery contest. Identify a
changed owner, representation, algorithm or protocol and the resulting
obligation difference. Renamed boxes and extra forwarding layers do not count.
Different move labels without different obligations do not count either.
[S §5.1–5.2; DI §8.5][S5]

Apply the [generation and receipt rule](#generated-evidence) before developing
each challenger. Register before deliberately establishing its recurring-row
evidence or writing its full local contract, with unknowns recorded at entry.
Cheap names, sketches and unsupported hypotheses may precede registration within
the general work bound; supported obligation counts cannot. The duty to reason
about alternatives spends the declared capacity, not a private draft allowance.
If required alternatives cannot fit, report the gap and stop that work instead
of manufacturing enough unregistered designs to meet a quota.

At the sketch stage the proposed mechanism and obligation difference are an
**unsupported hypothesis**, used only to nominate what to register. Registered
assessment must establish the difference before the challenger satisfies the
material-alternative requirement. Failure, including a mere rename, still spends
N; it does not supply the required challenger or refund a slot. This explicitly
accepts wasting scarce registrations on unproductive hypotheses. An obligation
statement already supported under the common row standard is evidence, even
without a count; deliberately establishing it needs prior registration. Screening
three such supported claims under N=1 is not an unmetered preliminary step.

The difference must change what a party must know or establish for the selected
concern or a fixed scenario. Merely relabelling an owner or adding pure forwarding
does not meet it. This **new synthesis** uses a mechanism-and-obligation test in
place of the synthesis's two-move-kind quota: two labels can conceal one design,
and two genuinely different mechanisms can occur within one catalogue class.

Explicitly consider **merge/regroup of current units**, **leave as is**, and
**replacement delivery behind a preserved contract**. Regrouping current units
is distinct from undoing a proposed split that does not yet exist. Replacement
can deliver a changed or unchanged mechanism; it is not by itself a different
decomposition. Record scoped evidence for inapplicability or retain the unknown;
do not manufacture decorative designs. The baseline satisfies “leave as is.”
The catalogue's [counter-move contract](decomposition-catalogue.md#countermoves)
owns full-read, lifetime N and required-reservation accounting for every route.
At least one alternative
must change the mechanism or group current units differently, or give evidence
that those options are infeasible. If no materially
different feasible candidate exists, record that result and reframe or stop
unmet; a quota is not evidence of choice.

For each registered option, record the hidden decisions, state owners and interface
obligations; normal and failing composition; likely change footprint; costs
introduced; prerequisites; and the cheapest observation likely to change the
preference. Include ownership outside the proposed system when a real party can
discharge the contract. Moving work to a platform or service records its
guarantees, failures and operating cost—it does not erase them. Replacing code
without redesigning those choices is reproduction, not decomposition.
Mark unknown fields explicitly. A scoped rejection or deferral records its
evidence and remaining gaps; it does not justify omitting the registered option
from the record or inventing missing design detail.

For an existing system, request candidate-specific replacement-unit, oracle,
consumer, state and cost evidence from the existing-system interface here; feed
it to the loop's one comparison frame. The synthesis supports cheap production
of bounded replacements under strong oracles (with vendor-correlated evidence),
not safe replacement without contract coverage or cheaper stateful whole-system
cutover. Cheaper scaffolding favouring phased transition remains a **hypothesis**.
Keep discovery, production, equivalence, transition, review/coordination and upkeep
separate, including the stipulated case of near-free equivalence. [S §4.2][S4]

### Compare before applying

The judge and proposer use one frame with candidates as columns, scenarios and
obligations as rows. Keep mandatory constraints separate from preferences.
Show trade-offs and unresolved alternatives; do not collapse dimensions into a
weighted total. If uncertainty could reverse a preference, run the cheapest
discriminating observation within the boundary, or preserve the uncertainty.
[S §5.2, step 3][S5]

Account for **local** knowledge, state and reasoning alongside **composition**:
assumptions, caller protocols, shared invariants, interference, progress,
resources, failures and transition. An interface needs both a provider that
can establish its guarantee under the assumption and a composition that can
establish the assumption. “An adapter will handle it” names work still owed.

Record each rejected option's reason and evidence that would reopen it. A
hybrid is a new candidate: give it the same obligation accounting and checks.
Register it under N before qualification. The selectable set contains only
in-scope registered variants with current full-contract and fit evidence;
deferred options must formally re-enter under the uniform scope rule, and unread
hits cannot be chosen. A full capacity return preserves the candidates already
read and the owed/unread scope; it does not authorise another batch of finalists.

Return **required-comparison completeness** for the whole iteration record,
separately from each candidate's two verdicts. An unread owed regroup or I/C/W
route leaves it incomplete whichever candidate is selected. Thus choosing a
non-separating P does not erase S's owed G, and choosing G-C does not erase S-W.
This result describes the declared finite comparison, never the whole catalogue
or every possible grouping. The catalogue's [scope closure](decomposition-catalogue.md#counter-scope)
defines what is owed and how later evidence enters.

Before applying a changed selection from an incomplete record, resolve the gaps
within remaining allowances or record **acceptance of comparative uncertainty**.
The decision owner names the selected variant and each gap's stable identity,
original frame/baseline and units, unread route or missing evidence, stopping
reason, possible consequence, owner, reopen condition and exit implication.
Choosing no change needs no such acceptance, but records the incomplete result.
Application still needs behaviour, authority and safe-state support. Acceptance
supplies none of those, changes no verdict, and creates the persistent obligations
under [campaign gaps](#campaign-gaps). A budget note is not acceptance.

### Apply within the declared boundary

The designer revises the candidate design; when implementation is separately
authorised, the implementer carries out the move. Use `designing-code-structure-and-interfaces` for
per-interface reasoning. Choose an enabling move before extraction where the
present ownership or representation prevents a separable boundary.
[S §5.2, step 4][S5]

Keep behaviour preservation and approved behaviour change distinguishable.
An inseparable move may be assessed against an explicitly revised contract,
but it cannot be reported as preserving the former one. For existing code, the
existing-system path must establish a useful, safe stopping state and recovery
route before application. Call it again when transition evidence or the selected
mechanism, cutover batch or material ordering changes; return changed candidates
to comparison and rejudgement within the same bounds before application. A failed
judgement does not automatically authorise destructive rollback of state or
user-visible effects.

<a id="judgement"></a>
## Two candidate verdicts and comparison completeness

**New synthesis**, adopting the **sourced recommendation** to examine behaviour
and composition separately [S §5.2, step 5; DI §9][S5]. Each verdict is
**supported**, **failed**, or **undetermined**, with evidence, scope and judge.
“Supported” means supported on that scope; it is never an unqualified proof.

| Verdict | Required question | Evidence and limitation |
|---|---|---|
| Behaviour | Does this composition meet the declared behaviour without an unapproved difference? | Required and failing scenarios, changed obligations, relevant contract/model/execution evidence; uncovered states and observations stated |
| Design improvement | Against the named baseline, does at least one declared change/check become easier, with no worsening of recurring design burdens or displaced obligations, and cumulative one-off investment within its declared ceilings? | Before/after footprints across fixed scenarios and parties, ownership, joint extent, caller duties, verification/explanation and upkeep; separate investment evidence below. This is not a claim to beat every rival |

For behaviour support, map **every declared required behaviour**, including
failure cases, to discharging obligations and evidence in each candidate.
Review this coverage map as well as the obligation accounting. The non-author
judge challenges the map's declared outcomes, failure cases and composition
assumptions; record the challenged scope and discovery limits, not a
completeness certificate. A missing mapping or uncovered required case makes
behaviour undetermined; listing the gap does not waive it. Candidates and the
retained selection use the same declared scope and evidence standard. A narrower
standard requires the contract owner's explicit revision and rejudgement of all
surviving candidates; it earns no preservation credit. Support remains limited
to the evidence's stated inputs, states and assumptions, not a proof over every
possible execution.

Compare recurring improvement rows one by one, without treating unlike burdens
as commensurable. No supported gain when all effects are known, a demonstrated
worsening, or an exceeded investment ceiling makes improvement **failed**;
otherwise missing, unknown or incomparable evidence makes it **undetermined**.
Support requires a gain, no recurring worsening and supported investment limits.
A candidate with supported behaviour may still be selected as an **accepted trade-off** by the named decision
owner, who records the absent gain or worsened/incomparable rows, affected
parties, rationale and limits. That choice is not supported improvement. Acceptance cannot waive
required behaviour or unresolved behaviour evidence. If the declared exit requires
supported improvement, an accepted trade-off leaves that exit unmet.

<a id="investment"></a>
### One-off investment and recurring burden

**New synthesis**, refining the dimensions in [S §5.2][S5] and the
[existing-system cost contract](decomposition-existing-system.md#replacement).
Positive one-off cost is not itself a worsening of a recurring design row.
Before alternatives exist, fix affordable **hard authorisation ceilings** by
cost dimension and unit: D/P/E/X/RC effort, relevant elapsed time and disruption.
D includes contract discovery, design, catalogue navigation and comparison
preparation, including writing local alternative contracts. RC includes judging,
review, approvals and coordination. Code/tool construction is P and establishing
behavioural equivalence is E; split mixed work once by purpose. Brief-only work
therefore normally incurs D and RC even without P/E/X. Keep U and retained
operational machinery in recurring rows over a common stated horizon. State
zero or scoped inapplicability explicitly; missing limits are unknown, not infinity.
The verdict means **design improvement within the declared investment**, not
zero-cost improvement or a computed economic return. Treating every positive
one-off cost as recurring worsening would make the unchanged baseline defeat
every migration. If zero investment is actually required, declare a zero
ceiling; do not build that preference into every campaign.

For each candidate compare cumulative campaign spend **plus remaining work to
reach and safely keep that candidate**, including the funded comparison and
judgement work leading to this decision and recovery/retirement obligations,
with each ceiling. Include failed attempts and abandoned routes once; identify
shared sunk work so it is not booked again in every step. A kept intermediate
state includes its ongoing machinery and upkeep if work stops there. Savings in
one dimension never cancel excess in another, and hypothetical future removal
does not cancel today's recurring burden. No weighted sum or unstated payback
horizon decides the verdict. Evidence ranges must support staying within each
limit; a straddling range is undetermined, a known excess failed.

A bounded incomplete decision includes the funded work through its closing
judgement and safe retention, not a fictional estimate that every deferred gap
will be solved. Separately record the remaining debt's estimated or unknown cost
and lack of funding. Before requesting acceptance classify completion as fundable, not fundable
or undetermined against remaining dimensional ceilings, attempts, iterations
and the R/F/N allocations a permitted iteration can supply. Include the final
selection refresh. Fundable means a supported fitting plan exists, not that it
has been allocated; unknown cost or capacity makes fundability undetermined.
Carry this classification even when acceptance is pending or declined. Record
unallocated headroom separately from reserved work: remaining dimensional limits,
iterations, attempts and permitted R/F/N capacity. This evidence supplies the
continuation decision; it does not authorise work when acceptance is declined.
If not fundable, state that the campaign cannot continue without prospective
owner revision; do not offer an impossible unchanged-frame reopen condition.
Supported investment for keeping S is therefore not a claim
that completing its campaign is affordable. On resumption that debt must be
budgeted first; no discretionary work can evade it.

These ceilings are authorisation limits as well as verdict thresholds. Before
starting work, the supported upper bound of committed plus proposed work must fit
every remaining allocation, including its safe stopping response. Known excess
blocks that work; a straddling range or unknown also withholds authority until a
bounded observation resolves it. That observation must itself fit. An estimate
is evidence with limits, not a guarantee against an unforeseen overrun.
Trade-off or comparative-uncertainty acceptance cannot authorise any of these
excesses or unknowns. It can accept recurring worsening or an uncertain gain
when investment is supported within limits.

If later evidence shows excess, stop new discretionary work and invoke only the
already authorised, funded safe response, including bounded closing accounting
that incurs no further excess and grants no new application authority. Do not
undo live effects or discard a retained design automatically. Record the actual overrun or uncertainty; missing
safe-response authority needs an owner decision, not invented permission.
**Unsettled authority case:** the rule does not yet determine whether a reserved
response or closing record may spend in a dimension already over its ceiling.
Do not treat this candidate specification as authorisation for such an exposure
or response. Further live-exposure and funding policy is a trial hypothesis;
authoring states this limit. A reservation alone proves neither safety nor an
exception to the ceiling.
Only the campaign/resource owner's explicit prospective revision permits further
spending; record old/new limits, reason and retained spend, and rejudge affected
survivors. It never retrospectively authorises overspend. It cannot enlarge this
iteration's R/F/N, refund registrations or restart attempt/pass history; additional
iterations or attempts require an explicit revision of those bounds too.
Cheap-code/equivalence counterfactuals are separately labelled
scenarios, never credits against actual spending. For design-only work, predicted
costs and scoped design support remain predictions.

**A judgement is current only for its inputs.** Record candidate and baseline
revisions, frame, evidence dependencies, cumulative spend snapshot and remaining
work estimates. Before each boundary/exit decision reconcile all work performed
since that snapshot, including failed attempts and investigation of rivals.
Move completed work from remaining to spent; never add it in both. Evidence for
unchanged behaviour/recurring rows may be reused, but later comparison spending
or changed cost estimates requires an investment refresh before relying on
improvement again. An unread
rival alone changes no verdict; work spent on it can change every candidate's
investment support.

Reserve the refresh's RC effort and one attempt in advance; release them
unspent when the boundary closes on a judgement made after all its comparison
work. One candidate submission may cover local and fixed-reference comparisons
together if both are explicit; judging two candidates consumes two attempts.
A judgement includes a bounded closing reconciliation of its own actual cost and
any still-owed reporting/safe-retention work. Its provisional check is not a
published verdict.
Reconcile within that same attempt before recording the result: this is not a
fresh judgement of new evidence. Completing only its bounded reporting or
safe-retention work within the judged cost envelope permits a mechanical
spent/remaining reconciliation, with no new comparison or expanded claim.
Later comparison work, changed totals/ranges or changed judgement evidence needs
another attempt. The [receipt-class contract](#receipt-classes) defines the
bounded optional/duplicate annotations and conservative no-selection recording
permitted within a predeclared attempt. That recording can preserve changed
facts/debt and unknown extent while abandoning affected conclusions; it is no
investment refresh. A [planned closing discharge](#closing-discharge) is instead
priced substantive work inside the original judgement. If another substantive
attempt cannot fit, the historical
verdict stays in the record but current improvement/exit evidence is missing.
At final exit an exceeded ceiling makes the aggregate exit unmet; a straddling
or unknown total makes it undetermined unless another known unmet condition
already decides it. Merely using the last funded attempt is not an overrun.

<a id="completeness"></a>
### What the comparison result means

**Complete on declared scope** means every owed route in the closed comparison
set is assessed on current full-contract evidence, or discharged with scoped
evidence, and no material challenge to that scope remains unresolved. A quality
unknown capable of reversing the choice is still a gap after a full read.
**Incomplete** names each missing contract, capacity gap, unresolved condition or
material challenge. This is a result over the record, not a third candidate
verdict. An assessed but rejected route can close its obligation; deferral cannot.
An incomparable but fully evidenced trade-off can be assessed without a universal
ranking, provided the decision owner states the preference and consequences
under [candidate preference](#candidate-preference).

An unread rival alone changes neither candidate verdict. Its investigation cost
can stale investment support as above. Evidence discovered
while investigating it can independently fail or unsettle behaviour, improvement
or scope; record that evidence under the affected claim. Completeness supplies
no missing behaviour evidence and proves no global optimum. Conversely, two
supported candidate verdicts do not complete the comparison. Choice records
distinguish an accepted design trade-off from accepted comparative uncertainty;
both records are needed when both conditions hold.
The narrow [adequacy discharge](#adequacy-uncertainty) adds a claim-relative
completion result; it never changes this full-comparison result to complete.

<a id="candidate-preference"></a>
### Candidate preference without a weighted score

**New synthesis**, extending the common-frame and nondominated-set recommendation
in [S §5.2, step 3][S5]. The judge records a row relation, not a model's preferred
name. The relation ranges over the declared finite comparison and material
carried rivals, never every possible design. It is separate from each candidate's
baseline-relative verdicts. Keep assessed eligible rivals under the observable
[materiality rule](#rival-materiality). Their pair result
against an old selection does not settle their relation to a new one.

An **eligible rival** has supported behaviour on the same required scope and a
supported route within every investment ceiling at the named decision point.
Historical eligibility uses reconstructed origin estimates, excluding subsequent
sunk work. Current application always needs current route authority. A known
infeasible alternative cannot dominate; uncertain eligibility remains a gap
when it could alter the choice. This does not relax the catalogue's rule that
known-infeasible nominees cannot fill required comparison places.

Compare every fixed recurring-burden row, including local reasoning, caller and
composition obligations, upkeep and retained machinery over the same horizon.
State per-row better/equal/worse evidence or a justified scoped equivalence;
counts alone are not evidence of less reasoning. A and B are compared on the
same promises, row definitions, evidence standard and scope. Any new obligation
is added for both; changed meanings require frame revision and rejudgement.
Unknowns and overlapping ranges are not equal. A fully evidenced but intrinsically
unordered row is distinct from missing evidence and requires an explicit owner
preference with its consequence; neither side can be credited no worse on it.

**A strictly dominates B** exactly when A is eligible, evidence establishes A
no worse on every recurring row and strictly better on at least one. **Equal**
means every row is evidenced equivalent. **Incomparable** means the complete
evidence establishes a gain each way, or an intrinsically unordered trade-off.
Other unresolved comparisons are **undetermined**; if a missing row could change
selection or its incumbent/exit status, full comparison remains incomplete; only
the scoped adequacy rule below may lift its veto for that claim. One decisive
contrary row may disprove a direction of dominance, but cannot hide
other choice-relevant missing evidence. Record witnesses and limitations rather
than counting votes, averaging rows or inventing weights.

One-off D/P/E/X/RC, elapsed time and disruption remain dimensional feasibility
constraints, not additional minimisation rows. Both affordable alternatives may
have different costs. Show those differences and the owner's reason for spending
or saving them, but cheaper preparation alone neither dominates a design nor
compensates for a recurring burden. This preserves the investment contract's
meaning; it deliberately forgoes an economic optimum. If recurring benefits are
equal, cost can be an explicit owner tie-breaker without becoming improvement.

Prefer the eligible nondominated set, subject also to unrecovered carried
advantages below. For equal or fully evidenced incomparable members without
such a blocker, record the chosen variant, the distinguishing rows/costs, affected
parties and owner rationale when committing. That **owner preference** changes no
row evidence or baseline verdict. Incomparability with a rival does not itself
defeat baseline-relative improvement; incomparability with the baseline does.

Check the pair results for consistency before relying on that set. A dominance
cycle, including one produced by pair-local scoped equivalences, is contradictory
evidence: retain the conflicting rows and correct their common-frame comparison
before using those relations to select or clear a witness. Do not call the empty
set an owner preference or break the cycle with a score. Affected comparisons
remain unresolved; retain any independently supported disadvantage as well.

<a id="witness-policy-open"></a>
**Frozen policy boundary.** The [common core](#joint-evidence) and
[origin lifecycle](decomposition-origin-evidence.md) govern supported comparisons.
The [claim-relative adequacy rule](#adequacy-uncertainty) supplies no missing
evidence or continuation authority. Non-refuting narrowing must meet the same
admission test for recovery and new witnesses. Keep full-product arithmetic,
funding bounds and independently supported witnesses.

Unsettled acceptance containment stays unclassified. A dominated live state with
pending, declined or never-sought acceptance supplies no continuation path through
exploration, observation, rejection or refusal. Stop discretionary campaign work
when its required support or authority is absent; preserve the actual live state
and existing obligations. This grants no rollback, deployment, response spending
or continued operation authority. Those require independently established authority
and fitting funds. The [trial hypotheses](#evidence-policy-hypotheses) preserve
these questions without blocking authoring or pretending to resolve them.

At the [witness event](#witness-event), selecting or retaining B while an eligible A strictly dominates it leaves a
**selection disadvantage**, witnessed by A's identity, frame, eligibility and
row evidence. Preserve the set of **protected rows** on which A was strictly
better at that witnessed decision, with A's evidenced values/contracts as the
recovery obligations, including their uncertainty and dependencies. A successor
still has a selection disadvantage when a protected obligation is known unmet,
even if a gain elsewhere makes the full vectors incomparable. This includes a
supported remaining loss and a fully evidenced intrinsically unordered protected
row; an uncertain ordered relation instead leaves a recovery gap. This extends the blocker beyond current
strict dominance; it does not redefine dominance. The owner may accept the known opportunity loss, with the reason,
current obstacle and reopen condition, only under B's surviving behaviour and
investment authority. This acceptance is distinct from accepting missing
comparison evidence or failed baseline improvement; combine records when needed.
Without it no new dominated choice is authorised; an already kept artifact/live
state remains recorded while the campaign stops for the owner decision. No
automatic rollback follows. A known disadvantage prevents incumbent status and
a supported-improvement exit even if both candidate verdicts remain supported.
An adequacy-only exit can still be met under the exit contract with acceptance.
These consequences apply to any established witness, whether supported at the
decision or reconstructed later. This is a consequence rule, not an
assessment-order invariance claim.
An unknown relation creates a gap, not a fictional disadvantage.

<a id="witness-event"></a>
#### A witness belongs to a selection decision

**New synthesis; iteration lifecycle reviewed and integrated; no-selection continuation unresolved.** A **selection decision** is the
recorded boundary disposition choosing a design B or retaining B as the next
baseline, including an explicit no-change or adequacy-exit retention. The
decision owner must choose within authority; the boundary recorder identifies
that choice and the judge's evidence. A completed choice later found to have
violated those conditions is a defective event under the
[correction contract](#receipt-correction), not a validated choice. Merely naming an initial reference, assessing
a rival, submitting a candidate, spending an attempt, pausing, or leaving a live
state physically unchanged is not a selection decision. A proposed choice that
is refused is not a choice of its subject. A rejected challenger followed by an
explicit boundary disposition retaining the fallback is a retention decision.
Current dominance must still be considered before authorising any choice; an
absence of a new witness grants no authority or exit.

<a id="boundary-dispositions"></a>
**Every declared verdict point owes closure; not every closure selects a design.**
Closure is performed only within funded authority. Exhaustion can leave an
[unclosed boundary](#receipt-capture); it is not an implicit successful close.
Record the due verdicts, evidence limits, debt/fundability, actual disposition
and remaining authority at that point. A **no-selection disposition** records
no new selected subject. It preserves the last authorised selection, if any,
or the unvalidated starting reference, and every existing gap and witness. It
does not revalidate that design or confer incumbent/exit status. A boundary
identifier can exist without a selection-decision identity.

| Boundary disposition | Selection event and subject | Next actual decision |
|---|---|---|
| Authorised changed choice of B, including an accepted trade-off or comparison-limited choice | Yes: B, with all applicable behaviour, investment, judgement and acceptance conditions | A later actual choice/retention has a new identity |
| Explicit authorised no-change retention of B, including an adequacy exit | Yes: B; the same conditions apply, including opportunity-loss acceptance when required | A later choice/retention, even of B, is distinct |
| Actual completed choice later shown to have lacked authority | Defective event with its actual subject; withdraw validation, preserve supported origin witnesses | Fund correction and rejudgement; no rollback or new authority |
| Rejection of a challenger | No, unless the owner separately and validly retains a named fallback | That explicit fallback retention, or a later authorised choice at a funded boundary |
| Exploratory continuation or named discriminating check | No; the exploratory candidate is not selected and the old selection is not implicitly reselected | A subsequent authorised choice/retention after the check, within its declared funded boundary |
| Observation eliminates an option | No; retaining information and the old record is not a new selection | The next explicit authorised choice/retention |
| Refused proposed choice, including missing authority or required acceptance | No selection of the proposal or fallback | A separately authorised fallback retention or later authorised choice |
| Acceptance pending or declined, for either a proposed change or fresh retention | No decision from that proposal; no new witness. Existing decisions and witnesses survive | Only a separate authorised choice/retention; whether work may continue meanwhile belongs to the continuation policy |

An optional fallback retention is checked in its own right. Refusing G never
authorises selecting S. If S's required acceptance is declined, both proposals
remain unselected; S's physical presence or older selection is recorded without
inventing a fresh retention. Conversely, a valid S retention actually made
cannot later be relabelled as exploration to erase its witnesses. A later
withdrawal of acceptance changes current authority, not that history.

Exploration after the due verdict is a later declared, funded increment, not
unfinished work hidden inside the old decision. Completing an already declared
check before that verdict may supply its evidence; a candidate still exploratory
at the verdict point cannot defer closure until it passes. No-selection closure
uses the attempts/spend actually incurred and refunds none. It promises neither
continuation nor a completed exit; dominated-state no-selection continuation,
including acceptance never sought as well as pending/declined, and terminal
status remain [separate policy](#witness-policy-open). This classifies the event
even on paths for which that permission is not yet settled.

For a decision d selecting B, a **dominance witness** is established exactly when
the judge supports all of the following:

- d is an actual selection/retention boundary, with B as its selected subject;
- A belongs to d's comparison obligation under the campaign-scoped membership
  rule below, through carried material status, owed finite-scope work, or
  qualifying received evidence.
  Evidence-backed retirement follows the materiality rule; the event adds no
  retired or out-of-scope comparator;
- A has the supported eligibility basis required for that comparison and
  strictly dominates B on its common frame. A carried rival uses its established
  origin eligibility as specified by the clearance rule; permission to apply
  its present route is a separate question.

The witness identifies d, A and B, the origin frame, eligibility basis and row
evidence, and the rows on which A was better. Missing eligibility or row evidence
leaves the relevant comparison unresolved. Contradictory evidence cannot supply
a witness; independently supported witnesses survive. A's being better than an
unchosen reference or rejected challenger does not satisfy the selected-subject
condition. Assessment adds a material comparator under the materiality rule,
even when it creates no witness.

<a id="comparison-membership"></a>
**Comparison membership is scoped to this campaign's received evidence.**
**New synthesis; iteration lifecycle integrated; closing revision reviewed by k106 and integrated by k111.** Supported internal
and supplied evidence use the same test. Registration limits authorised
production and assessment, not the existence of received evidence. No search
of stored evidence, draft exemption or refund follows.

A lead joins a boundary's obligation through any of three independent routes:

1. Finite nomination/scope-challenge rules already owe its comparison, regardless
   of how much evidence is available.
2. It is a carried material rival under the existing retirement rules, including
   unresolved former eligibility or mapping.
3. Evidence actually received in this campaign supports a recurring row for an
   identifiable rival under the common standard, maps it to the concern, and
   leaves a **substantive consequence possible independently of admission**:
   completing the open cells consistently with known facts could establish
   eligible strict dominance of a named **decision subject** (defined below),
   or change the truth of a named existing protected-row/recovery claim.
   Identify that subject/claim and one consistent completion, not merely
   “comparison would be incomplete.” Missing eligibility is possible eligibility
   unless supported facts exclude it. Concrete counterevidence to scope,
   behaviour or eligibility also uses the existing material-challenge route.

For route 3, a possible crossing that could change only optional owner preference
is insufficient. A rival dominated by one decision subject may still dominate
another; name the affected one. Protected-row
claims are existing obligations, not hypothetical witnesses invented to admit a
receipt. These tests require bounded supported reasoning, not a full private
comparison or enumeration of all completions. If the relevant consequence cannot
be resolved within funded triage, keep an admission gap; do not claim exclusion.

<a id="receipt-iteration-open"></a>
**Iteration lifecycle — candidate contract after k109/k110 integration.** Carry an obligation,
a choice role and evidence separately. Carrying finite/regroup, delivery,
material-challenge or receipt work schedules **assessment only** in the next
iteration; it does not create or renew a nomination. Its original scope, finite
place, origin and required-work priority survive. A still-pending nomination or
retained role survives independently: assessment-only scheduling cannot erase it.
To remove that role, record its explicit disposition. A newly owed finite choice
nomination still attaches immediately under the ordinary rule; a challenge to
facts alone owes investigation, not a new choice. Thus non-recursion applies to
carrying assessment work, not to choosing to keep or add a live nominee.

Record purpose before work. If missing, the registration has **no demonstrated
selection purpose** and cannot qualify a choice. Preserve every independently
documented role and incurred obligation; a blank field does not withdraw a known
nomination or delete an actual origin. Pay bounded reconciliation of declarations,
receipt order and work scope before completing assessment or choice qualification.
If that evidence establishes prior purpose/order, correct the record with that
evidence. Otherwise use assessment-only work prospectively; a later choice
declaration attaches a nomination then, with paid recheck and qualification, never
backdated from a favourable assessment. Unresolved role/origin/order uncertainty
is a gate for conclusions it could affect, not proof of inactivity. Capture and
repair consume work; missing metadata yields no free registration, read or attempt.

The [closing contract](#receipt-judgement) separately permits conservative
recording after changed inputs and a [priced discharge](#closing-discharge)
against a fixed closing disposition. Neither renews qualification or changes
this assessment-family contract.

<a id="receipt-subjects"></a>
**Attach choice roles before testing consequences.** A decision subject is an
option currently nominated for possible selection, an explicitly proposed
retention, or the current authorised retained selection. An ordinary challenger
registration attaches its nomination before qualification. A newly owed finite-scope or
material-challenge choice nomination attaches when it becomes owed, even before a
registration fits. Proposed retention attaches at declaration; an actual
authorised selection carries that role forward. A reference alone is not a
retention proposal. Affordability, missing acceptance, a qualification gate and
receipt admission do not detach anything. Thus S/U remain subjects when G blocks
their qualification; admission cannot undo its own premise.

Keep **assessment purpose** separate from nomination. Unregistered receipt debt,
registration solely to assess any carried obligation, and assessed material rivals
are comparison obligations, not automatically choices. Record the purpose
before work starts. Their original subjects, rows and any protected claims
remain in scope; an unrelated rival of the comparator does not become owed
merely because it could dominate that comparator. New finite nominations still
attach; carrying assessment alone does not renominate them. Independent challenges
still bind. Deliberately considering an
assessed rival for selection promotes it to a nomination at that declaration,
with a paid attachment recheck. An assessment-only registration cannot supply
a selectable column or be relabelled retrospectively after seeing its result.
Assessment can establish material-rival membership and origin witnesses without
this promotion. Attachment itself creates neither a selection nor a witness.

An **attachment episode** starts when the first active choice role attaches and
ends when the last ends. Record each role and its removal; a second role added
to an already active identity does not reset its order. Withdrawal or rejection
explicitly removes the named nomination/proposal. An unchanged preference,
budget failure, iteration boundary or deleted row does not. A current retained
role ends on explicit relinquishment, supersession or discovery that its actual
choice was defective. If another nomination remains, the subject stays active.
At a funded boundary, record the disposition of each open nomination/proposal:
selected/retained, still pending, or explicitly rejected/withdrawn. Price that
bounded extent in closing. Unchosen does not mean silently detached; a pending
option remains a subject and a rejected option does not. A no-selection boundary
need not end an earlier retained role. If the dispositions cannot be recorded,
claim no completed lifecycle reconciliation.
Supported dominance can justify an explicit exclusion, but does not itself
detach P: the owner could still propose retaining dominated P with the required
acceptance. Withdrawing a finite nominee does not fulfil its owed assessment
or replace its grouping place. Detachment grants no continuation or live-state
response authority.

Superseded and defective selections retain their actual decision identities,
origin obligations and supported witnesses. Their history alone attracts no
new current-work dominance receipts. An earlier omitted receipt is corrected
at its original active episode/decision; a first receipt now uses today's
active subjects and existing protected claims. Counterevidence to live-state
safety, behaviour or authority remains a material challenge even when that
state is not a subject. Ending defective S's role does not silently reactivate
an older authorised P; proposing P again needs its own episode and checks.

Record receipt, episode attachment/detachment, qualification and discovery order
separately. At every first attachment or re-entry, recheck campaign receipts,
including conditionally discharged debt and known unprocessed extent, within
paid capacity. Price this in registration/proposal planning and the whole-family
budget; it is not free bookkeeping. Unknown-scope remainders can gate new
episodes across concerns and iterations until paid evidence excludes relevance
or resolves coverage. Rechecks add no audit of stored material. Within an active
episode, the obligation begins at the later of receipt and attachment, using
the evidence then available. Late discovery preserves that order for correction.
Receipts during inactivity can become owed on re-entry, never retroactively at
an inactive point. Preserve older incurred obligations and their original order
alongside any new applicability; unknown order grants no grandfathering.

<a id="receipt-qualification"></a>
**Qualification completes for an episode and iteration, not at attachment.** The
same event governs P and S/U: the judge records that the current paid receipt recheck
and required source/fit checks have finished, all relevant admission/coverage
gates are resolved, and the reconciled whole required family including closing
fits remaining bounds. Reserve the whole family before beginning any unfinished
choice qualification; recheck that reservation at completion. Known debt cannot be deferred to
qualify one favourite. The ordered completion identifies evidence, episode, iteration, baseline/frame,
receipt coverage, family allocation and actual cost. It is not the final verdict
or an owner's choice. An incomplete read/check consumes work without completing.

Assessment-only work uses the [assessment-family contract](#assessment-family),
without choice qualification. Later promotion may reuse current evidence; it
still attaches and completes choice qualification after the paid recheck and
whole current-choice family reservation.

Unchanged, current full-contract and behaviour evidence can be reused without
fictional F reads; charge actual checking work. Only the unchanged **current local
baseline** is exempt from challenger N: initially P, then the retained selection.
Returning to a former reference or baseline is a challenger and follows ordinary
N registration, even with reusable evidence. A changed contract or a newly assessed challenger follows ordinary N/F
rules. P's checks and completion still occur after attachment and reconciliation;
old support and an early proposal are insufficient. S/U's separately completed
episodes keep their earlier evidence when P is newly attached. A later receipt within the same iteration
may permit an already qualified, continuously active subject to be chosen with
the required current limited-choice conditions. It cannot qualify an unfinished
P. Detachment ends qualification for future choice, while retaining the evidence
and historical completion. Re-entry is unfinished even for unchanged P or S:
pay the recheck, fund the family and record a new completion. Reuse exact current
evidence where allowed; refund no N/F, work or attempts. A challenger re-entering
a later iteration spends that iteration's N under the existing rule.

<a id="iteration-qualification"></a>
**An iteration boundary preserves roles and expires choice completion.** At the
next declaration, record continuing roles and the new baseline/frame before any
work. All current-choice completions become unfinished in the new iteration,
including continuously pending S and retained U; old completions remain historical
evidence. Also expire current-choice completion if its baseline or comparison
frame changes within the iteration. An unchanged retained baseline consumes no
challenger N merely to keep its role or undergo recheck. A pending challenger
needs one N registration in the new iteration before work to qualify it; keeping
its role costs no automatic slot, but grants no choice use when N does not fit.
Carry that N shortfall explicitly. Same-iteration reuse of an already registered
unchanged identity costs no second N; no earlier charge is refunded. Material
changes remain new variants. This applies even when the old challenger was
neither withdrawn nor re-proposed.

Pay a fresh campaign-receipt and applicability check for each attempted current
qualification, validate exact-source evidence against the new baseline/frame,
fund the whole current-choice family and record a new completion. Reuse a full
contract without F only when no new read occurs and its support is still current;
new comparison/fit work and all judgement attempts are paid. A changed baseline
invalidates baseline-relative verdicts, not automatically every contract or origin
fact. A receipt before this completion is pre-completion debt, even if it follows
last iteration's completion. Continuous attachment preserves the original
obligation order; the new check can add changed-frame consequences without moving
earlier debt. Unknown coverage remains a gate wherever relevant.

Retained U remains the recorded selection and local baseline while unfinished;
this is neither fresh retention nor a current incumbent/exit claim. Its role
still attracts receipts. A funded observation may update its support without
qualifying or selecting it. Choosing/explicitly retaining U again needs current
completion, judgement and authority, just as choosing S does. Loss of
qualification alone changes no live state or historical authority.

<a id="assessment-family"></a>
**Assessment completes a named claim, not the campaign's choice family.** Before
an assessment-only route begins, declare its subject, purpose, originating or
current frame, exact conclusion and supporting dependencies. The judge owns the
smallest supported family sufficient to establish that conclusion: source/fit
work, eligibility/row evidence, relevant finite or challenge obligations, receipt
coverage and corrections that could change those inputs. Include shared sources
and uncertainty about the subject's roles, origin or protected claims **where it
could affect that conclusion**. Unknown nomination purpose alone does not prevent
an independently supported assessment after paid purpose repair. An unknown
remainder belongs until paid evidence excludes relevance to that conclusion.
The decision owner funds that entire family across R/F/N, D/P/E/X/RC and attempts,
including its bounded record and all affected current-support suspension/refresh
or due no-selection closing. Check the allocation again at completion.

An unrelated current debt is not a dependency merely because it shares the
concern, active subject or origin decision. In particular, another possible
dominator does not change whether G dominated S at d1. To leave debt outside
this family, record supported non-dependence on the named conclusion; do not
assume it from the label "historical". If it may correct G's origin rows,
eligibility or the occurrence of d1, include it and pause unfinished assessment
until relevant gates/funds resolve. A claim to complete all comparisons at d1
instead depends on all its owed work. This prevents renaming a partial result
as complete. A current assessment uses the same dependency test and can also be
partial; a current selection always uses the whole required choice family.

Record the ordered **assessment completion** with its family, exclusions,
coverage, supported conclusion and actual costs. It can establish a supported
origin witness and material comparator while other debt remains unresolved. It
never qualifies a choice, discharges unrelated work, clears campaign completeness
or authorises an exit. Independent required assessments may finish while other
required work is blocked, using their existing allocations; this permission funds no discretionary
generation, optional promotion or fresh choice around a qualification gate.
Existing same-iteration post-completion limited-choice conditions remain separate. Preserve required
work priority and closing reserves. When an affected current claim cannot be
rejudged, record its suspension/unknown status within funded closing, rather than
spending its refresh allocation elsewhere or asserting it remains current.

When independent required families compete for insufficient capacity, the decision
owner chooses their allocations prospectively and records the reason, unfunded
claims and their possible missing protection. No origin-first or fairness order
is imposed. Preserve original obligation order as provenance; it is not an
execution priority among these families. Do not redirect existing purpose-bound
or closing allocations, invent headroom, or promote discretionary work. Required
debt remains owed even if repeatedly unfunded. The judge still determines each
claim's dependencies independently of this allocation choice.

A receipt during an assessment-only attempt pauses judgement for separately
funded capture/triage before judgement resumes. If that triage establishes
independence, the same assessment attempt may complete. If it changes the claim's
inputs/dependencies or leaves relevance unresolved, the attempt is invalidated;
later resolution requires a fresh funded judgement attempt. Arrival alone is
not automatic invalidation, and triage supplies no extra assessment capacity.
A receipt proved independent may wait for the current
closing record; it cannot be silently annotated into an unchanged-cost envelope.
It still invalidates the substantive arm of an in-progress current closing
judgement whose debt changes; only its separately priced conservative arm may
survive under the closing contract.
Incomplete or paused reads consume actual F and work; never refund them. An
eventual completion may reuse the paid exact-source prefix with supported
freshness, but must fund remaining checks and attempts. This is claim-scoped
assessment, not a same-attempt conservative-closing exception.

**Why this split; new synthesis and costs.** Three alternatives fail different
obligations. Keeping cross-iteration completion lets a forever-pending S avoid N
and treat Y as post-completion evidence against a changed baseline. Ending all
roles at the boundary instead hides received consequences and silently rejects
the owner's pending options. Continuing roles with expiring completion pays new
checking and challenger registration, even for unchanged evidence, to avoid both.
It adds an incentive to withdraw options or delay the next declared iteration;
the predeclared iteration bound cannot be moved after seeing results.
It also makes no-selection cheaper than explicitly retaining any baseline again:
the former can preserve the live baseline and recorded selection without fresh
qualification or a new retention witness, while giving up a current incumbent/exit
claim. This incentive applies after every iteration, not only to dominated S.
It establishes no permission for indefinite live operation or further work;
that comparison remains a trial hypothesis under the frozen core.

Nominating all carried work makes mandatory R assessment owe K solely as R's
possible replacement. Assessment-only carry avoids that forced chain while a
deliberately pending R continues to attract K. This accepts fewer new opportunity
receipts when the owner explicitly withdraws R before the next receipt. It is
not arrival-order independence, and original finite/challenge duties still bind.
Later evidence can reduce a pending R's receipt-only K obligation to a paid
no-remaining-consequence check. Thus keeping R need not cost a full K assessment;
the paid discharge and any later R recheck/choice family still need funding.
Missing purpose cannot become a cheap way to remove R's documented role.

Gating every assessment on the entire current concern lets independent K delay
supported origin protection. Gating on every sibling at the old decision has the
same defect when K cannot change G's particular dominance result. Claim-scoped
funding permits that partial result, at the cost of paid dependency reasoning,
partial origin records and potentially order-dependent discovery of protected
rows. Owner discretion among competing required families also permits repeatedly
funding H instead of G whose origin witness would constrain a preferred successor.
This accepts selective witness discovery and possible starvation, not merely
arrival-order dependence; missing protection and the unfunded debt stay visible.
Even an actually irrelevant flood can postpone origin results and consume attempts
when paid triage cannot establish independence. Neither relevant nor untriaged
floods have a progress guarantee, and assessment is not promised cheap.
Reopen this choice if a supposedly independent excluded debt can change the
recorded conclusion without changing any declared dependency; that is a family
construction failure, not permission to retain a false witness. Unknown dependence
blocks completion. These trade-offs have not been validated by trials or model
checking. The worked R/K, S/U/Y and G/K schedules test stated arithmetic and
policy distinctions only; k109 supplied independent review, integrated by k110.

<a id="receipt-debt-disposition"></a>
**Detachment preserves debt; paid disposition determines its remaining work.**
Keep every incurred receipt obligation with its admission basis, affected
episode/claim, original order, missing evidence and any actual selection origin.
Withdrawal alone neither discharges it nor removes it from required-work
priority. Before further qualification or a current complete verdict, the judge
may give an **unassessed receipt-only** obligation a conditional
**no remaining consequence** disposition, only with supported checks that:

- no independent finite, carried-material or challenge route owes the work;
- no actual selection, including a defective one, has this obligation still
  unresolved, and no existing protected/recovery claim needs it; and
- the recorded receipt cannot meet route 3 for any remaining active subject.
  Unknown scope, coverage or history relevant to this obligation cannot establish
  this exclusion. A separately bounded remainder with supported irrelevance to
  this receipt, its subjects and origin/protected claims does not block its
  discharge. A remainder that might contain a correction to those facts is
  relevant; unknown campaign scope cannot be presumed unrelated.

This is a paid discharge of that scoped work, not evidence that the rival is
ineligible, fully assessed or erased. Keep its original debt and disposition
visible; re-entry, new support or a changed claim reopens the applicability check.
An actual limited choice made while carrying this debt can bind an origin;
later detachment cannot use this disposition to avoid that historical comparison.
The still-owed historical comparison retains required-work priority before
unfinished qualification. Assessing a rival already added to
the material-rival set instead uses that set's stricter retirement tests; neither
detachment nor this narrow discharge evicts it. Other carried gaps retain their
existing dispositions. One receipt may have several obligations: discharge only
the ones passing this test. Unknown remainder cannot be discharged with a check
of its known prefix. Paid disposition/re-entry changes judgement inputs and
requires a fresh substantive attempt if it changes an in-progress judgement's
inputs. A check included from the start in the [closing-discharge
plan](#closing-discharge) is part of that judgement, not a mid-attempt revision.
The conservative recording arm itself discharges nothing.

Thus G=(1,?) can dominate S=(3,2) with eligible upkeep=2, independently of any
completeness label. H=(4,?) cannot dominate S=(3,2) or U=(3,1). With no existing
protected claim affected and no other membership route, H is an optional lead,
even if upkeep=0 could make it a preferred crossing. If P=(5,3) is proposed for
retention, H might dominate P: that is a different, named consequence. Finite
scope/carried H remains owed regardless of this route-3 exclusion. Deliberately
assessing optional H requires ordinary registration/funding and adds its material
comparisons; route 3 is not permission to discard its already assessed evidence.

“Received” means supplied to, read by or produced by a campaign participant in
this campaign, including accidental and deliberate omissions. It excludes merely
stored material and unrelated knowledge never brought into the campaign. A name,
link or unsupported prediction alone is a lead. An identifiable unregistered or
never-recorded draft can supply evidence. An unread unsolicited batch has unknown
contents: its arrival is not an assertion that every member passed the support
and admission tests. Its unprocessed remainder is receipt-coverage uncertainty,
not certified optionality or a list of qualified rivals. Do not audit stores or
hidden thoughts; correct an identified omission when discovered.

Membership retains its concern and each affected choice, including a fallback;
leaving the exposing proposal unchosen is not a discharge. Only the narrow paid
receipt-only disposition above can close work with no remaining consequence;
independent finite/carried/challenge obligations retain their own rules. No-selection
boundaries carry debt but create no selected origin. Missing rows/eligibility at
an actual selection leave an origin gap, not a witness. Later evidence must
support that origin, not substitute today's values. Registration/full reads,
evidence and closing/fallback judgement still need ordinary capacity. No admission
can enlarge R/F/N, attempts, iterations or dimensional spending authority.

<a id="generated-evidence"></a>
**Generation has a budget; receipt has no draft exemption.** Register an identity
under lifetime N before intentionally developing supported recurring rows or a
full local contract, including obligation enumeration, derivation, measurement
or simulation intended to establish a row. Name mechanism, unit and intended
contract with unknowns; a material contract change spends new N. Unsupported
sketch differences nominate assessment, not an evidenced materiality verdict.
A registered idea that proves non-material still consumes N. General work bounds
sketching; it supplies neither a free tournament nor a verdict on owed work.

The common evidence standard, not a draft label or intention, decides support.
Requested/delegated generation shares the same registrations. A planned request
for four supported variants under N=2 is invalid even if two later prove optional.
Unexpected extra evidence does not retroactively authorise that plan. Deliberate
violations preserve actual spend and received facts. N bounds registered work,
not receipts or debt; full reads still spend F, routing R, and all work its
specified dimensions. An unregistered owed rival remains outside assessed columns
until ordinary registration and assessment fit. Only a nominated subject with
current-episode/iteration qualification can enter the selectable set; assessment-only
columns cannot.

<a id="receipt-policy-open"></a>
**Receipt admission, qualification order and bounded capture.** The replacement
contract separates choice episodes, preserved debt, qualification and in-progress
judgement. Iteration qualification and claim-scoped assessment incorporate
k109/k110. K105's closing revision incorporates k106/k111: conservative recording
handles known debt/gaps as well as unseen extent; separately funded substantive
closing may discharge named receipt-only work. The earlier permissive
qualification interpretations remain withdrawn. Source-neutral support,
no refunds, required-work priority and protected closing capacity remain binding.

The boundary recorder owns a metered receipt record. The judge owns support,
admission and verdicts; the decision owner owns disposition and authority. Keep
those judgements separate from the fact that evidence arrived. This separates
an evidence value, the history of its receipt and the permission to act on it;
callers need the resulting obligation and limits, not another private ledger.

<a id="receipt-order"></a>
**Order is evidence, not a timestamp guess.** For each processed receipt bind
source/locator and bounded extent, supported rows/standard, missing cells,
affected subject or existing claim, admission basis, receipt order, subject
attachment/effective-obligation order and discovery order. Record purpose, claim dependencies and the family plan; record each route's
assessment or episode/iteration qualification start/completion,
judgement attempts and actual boundary disposition in that same order. A stable
sequence within the campaign suffices. Tied/unknown order stays a gap; it cannot
justify grandfathered qualification. An actual choice with unknown order has an
authority gap; unknown order alone does not prove the blocking omission needed
to classify it as defective. A receipt cutoff describes what a recorded
verdict knew, not permission to ignore later supplied evidence.

| Receipt point | Qualification and boundary result |
|---|---|
| Before any qualification in the family | Resolve relevant admission/coverage gates and fund the whole owed family first. A known shortfall or unresolved gate blocks every qualification. A funded close can record no selection; it cannot choose an unread nominee |
| During qualification, or after some routes complete | Pause and reconcile. Completed valid qualification retains its evidence, subject to freshness; an in-progress read is paid but is not completed qualification. No unfinished/new route qualifies while a gate is unresolved or the reconciled family is unaffordable |
| After valid qualification, before closing judgement | Only subjects qualified in their still-active episode and current iteration/frame remain possible choices, including P after its explicit completion. First attachment or re-entry is unfinished. A funded current judgement may make a comparison-limited choice with all behaviour, investment and uncertainty-acceptance conditions. Record debt fundability before acceptance; acceptance grants no continuation beyond those bounds |
| During judgement, before its disposition is published | Apply the receipt-class table below. New admitted evidence or unresolved admission invalidates substantive judgement. A predeclared conservative no-selection arm can still record the changed facts within its unchanged envelope; optional/duplicate annotations have a separate unchanged-input path. No path refunds spend or preserves an affected claim |
| First received after the published disposition | It belongs to subsequent work, not retrospectively to that decision. Suspend affected current support and fund any refresh. An earlier receipt discovered now corrects its original boundary instead |

The two tables govern choice qualification and current closing judgements.
Assessment-only completions and attempts instead use the named dependency family
in the [assessment contract](#assessment-family); neither table turns unrelated
current debt into an origin-assessment prerequisite.

An unexpected receipt does not turn an unread registered route into a qualified
one. Known debt cannot be postponed to qualify a favourite first. Completed
qualification means its required source/fit checks finished under a fitting
family plan; a final candidate verdict is still separate. A partial actual read
consumes F without qualifying the route. Publication means the owner's completed
choice or the recorder's completed no-selection disposition, not a provisional
judge calculation. If a final choice is actually made despite missing conditions,
classify that event as defective below, not as a permitted publication.

<a id="receipt-classes"></a>
**Classify the effect, not merely the arrival.** Relevant scope means outstanding
family obligations, an active subject, an actual origin obligation or an existing
claim. A historical identity alone is insufficient. Unknown scope is relevant until
bounded supported triage excludes it. A gate can be resolved only by paid evidence,
not by deciding to stop looking. Apply all independent finite/carried/challenge
obligations first; an optional classification cannot override one.

| Receipt class | Before further qualification | During an unpublished judgement |
|---|---|---|
| Newly admitted evidence, or a correction changing a supported row, eligibility, debt or protected claim | Add named work to the whole family and reserve all R/F/N, dimensional work and candidate/fallback/closing attempts before any unfinished route qualifies | Invalidate substantive judgement even if the numeric verdict might be unchanged. Only the prepriced conservative no-selection arm may finish this attempt; a replacement judgement needs another fitting attempt |
| Identified receipt with unresolved admission after bounded triage | Admission gate. Fund bounded resolution first, then reserve any admitted work; no assumed optionality and no invented full-read/N cost | Same conservative arm may record the admission gap; another fitting attempt must substantively judge that gap or its resolution |
| Unprocessed batch/remainder with relevant or unknown scope | Coverage gate, with the same prohibition on unfinished qualification. Fund bounded triage/sizing; unknown extent is not a finite fundable rival list | Same conservative arm may record the unknown extent; no positive selection or complete-exit assertion survives unseen scope |
| Processed optional lead, with supported exclusion from every applicable route | No family expansion or gate. Pay capture and bounded annotation; preserve its reason, missing evidence and possible lost protection | Same attempt only if classification/annotation fit its declared envelope and change no candidate, claim, debt, authority, acceptance or total cost estimate; otherwise invalidate |
| Supported identical duplicate already accounted for | No new obligation; identity and unchanged-input checking are paid work | Same narrow envelope rule as an optional lead; a merely asserted or unread duplicate is not checked |

Subject attachment or a paid recheck during judgement follows this same table:
a new obligation or admission gap invalidates substantive judgement even without
a new arrival. Moving a proposal later supplies no selection exception. The
conservative arm remains possible only if its already priced extent covers the
actual role/order changes too.

The gate and reservation are different obligations. No qualification is authorised
by reserving an arbitrary number of slots for an unknown batch. When uncertainty
is resolved, reserve the actual whole family, including remaining attempts and
closing/fallback work, before proceeding. A funding shortfall or exhausted triage
leaves the gate/debt in place. Preserve earlier valid qualification, not unfinished
work, and suspend any support the receipt itself undermines. Known admitted facts
cannot be hidden inside an unknown remainder or downgraded to optionality.

<a id="receipt-judgement"></a>
**Price two different outcomes before the attempt starts.** Substantive judgement
establishes current verdicts, discharge or a choice; conservative recording
preserves facts and declines to establish affected conclusions. Declare each
arm, its role dispositions, bounded triage/record extent, actual cost dimensions
and total remaining-to-spent estimate. RC and one attempt pay for the attempt
whichever arm finishes. There is no second free attempt inside it.

The **conservative no-selection arm** may handle newly admitted evidence,
corrections, identified admission gaps and unknown coverage alike. Paid triage
still uses its allocated capacity first. Its output preserves processed facts,
their admission status and original obligations; unknown extent stays unknown.
Suspend all affected current verdicts, authority and incumbent/exit claims;
preserve independently supported facts and historical cutoffs. A supported
failure or known defect remains a failure/defect, not merely an unknown.
Record which conclusions were abandoned and why, without replacing them with
new positive verdicts. It creates no selection, new selection-origin witness,
qualification, discharge, complete exit or later-work authority. Existing origins,
witnesses and debt survive. A changed actual choice already made is a correction
case, not a proposal that can now be relabelled no-selection.

This arm does not compute a new completion estimate for free. Preserve checked
fundability and its assumptions where unchanged. If new debt invalidates that
estimate, label **completion fundability undetermined**, with known
lower bounds and capacity shortfalls, separately from checked unfundability or
a checked fitting plan. This is a completion-estimate label, not the aggregate
exit's separate undetermined status. Unknown extent is not a cost estimate. Whether the
limited record itself fits is checked against its predeclared envelope; this
does not judge the remaining substantive work affordable. Even an independently
known final-iteration shortfall supplies no new continuation permission.

The recorder must preserve the processed prefix without downgrading G to an
unread locator, and name source/extent, order, gaps/debt, support suspensions,
actual spend, unused allocations and every open-role disposition. A composite
marker may cover several records only within its declared priced extent. A
bounded aggregate marker can refer to an unknown remainder without counting,
copying or classifying its members. It cannot omit known processed facts that
its output purports to cover. If those facts, role changes or discharge records
exceed the extent, the arm fails unless a prepriced bounded reference to an
already paid record faithfully carries them. No infinite marker or free audit.

The triage allocation and marker extent are independently bounded; the latter
is not guaranteed to cover every output the former can produce. To claim the
same limited close for more and less informative triage, establish that the
whole triage output fits the record, directly or by a prepriced bounded reference.
Otherwise diligent required triage can overflow a smaller marker and lose the
close. This accepted sizing trade-off favours cheaper small markers under hard
ceilings and creates an incentive to process less. It grants no permission to
skip allocated triage, omit processed facts or enlarge a marker during the attempt.

An optional/duplicate annotation may preserve the substantive arm only when paid
identity/admission checks establish unchanged candidate, claim, debt, authority,
acceptance and total-cost inputs. A new admitted fact instead cancels that arm;
the conservative arm records its consequence and suspends affected conclusions.
A later substantive result, comparison-limited retention or acceptance decision
needs a fresh funded attempt. The conservative arm never converts a changed
selection into a mere annotation.

For example, D=1 can preprice D=0.75 preparation and D=0.25 for one specified
composite marker. Include separate triage, any discharge check, safe response
and closing costs in the applicable investment estimates before starting. Paying
a reserved amount moves remaining to spent without increasing that estimate.
Unused purpose-bound funds remain reserved or unused, not a new allocation.
Reserves can themselves make a choice exceed a hard ceiling. Adding them during
the attempt, exceeding their extent or raising/losing support for the arm's
cost estimate requires a fresh fitting attempt; a reservation grants no overrun
authority. A changed substantive plan may fall back only to an **unchanged,
already priced** conservative arm whose own authority and full remaining cost
still fit. It cannot use a lower asserted price to conceal an actual overrun.
Entry requires invalidated substantive judgement: a changed receipt/dependency
or admission/coverage gap (including attachment/recheck), a failed discharge or
choice check, or a changed fixed proposal or cost/authority estimate. A changed
proposal includes an owner cancelling it mid-attempt with no new evidence. This
abandons unpublished conclusions; it does not enact projected role removals.
Only the conservative arm's already priced dispositions may be recorded. K76
must judge continuation after this owner-initiated no-selection record as well
as after evidence-triggered fallback; neither grants it here.
If no arm fits and no fresh attempt remains, the boundary is unclosed. Even
notification is paid. More informative triage preserves the limited close only
within the same complete record/cost envelope; this is not a flood guarantee.

<a id="closing-discharge"></a>
**Judge the proposed disposition and its discharge together.** A substantive
closing attempt may include a paid no-remaining-consequence check of **named,
already incurred, unassessed receipt-only debt**. Before starting, fix the
proposed choice (or substantive no-selection disposition), every role removal
and continuing role, the debts/check dependencies and the bounded output. Price
the check separately from preparation and the marker, reserve its work and
include it in investment and RC/attempt planning. A discharge check cannot
consume funds reserved for re-entry, assessment, safe response or reporting.

The judge evaluates the active set **as it would stand after that disposition**,
including the proposed selected subject and all pending/retained roles. Check
the ordinary receipt-only discharge conditions against that set: no independent
finite/material/challenge duty, unresolved actual origin or protected claim,
and supported exclusion of a route-3 consequence for every remaining subject.
The check is substantive evidence work; recording its result is a different,
priced act. Missing relevant scope/history defeats it. Dominance, rejection or
an owner's preference alone never supplies that evidence.

Use the conditional result when judging this fixed closing proposal, then publish
the choice/role dispositions and discharge as **one completed record**. Until
publication they are provisional: no role has ended and no debt is discharged
by that calculation. The receipt and its incurred obligation remain historical;
at the selected origin the record explains the checked absence of any remaining
comparison consequence. It cannot erase a previously actual origin. A discharge
that would affect the proposed selected subject or a protected claim fails its
own test, even if the owner wants the choice.

This permits already qualified, continuously active U to be selected while P/S
are rejected and H/X debt with consequences only for P/S is discharged. It does
not let a gated or unfinished U qualify retroactively, detach a still-pending P,
retire an assessed material rival, or defer required work in order to qualify a
favourite. A separate pre-qualification discharge remains necessary in those
cases. No new N/F is charged for checking already available evidence; any new
read/assessment follows ordinary accounting and must have been funded.

Changing the proposal, receipt set, dependencies or cost estimate after starting
invalidates this substantive attempt. A failed check leaves its debt owed;
using a different or comparison-limited proposal then needs a new fitting attempt.
The prepriced conservative arm may instead close without selection or discharge,
using **its own** recorded role dispositions (pending unless explicitly priced
otherwise). A discharge proved only for the failed selection's projected set
cannot survive that fallback. With no record published, no conditional removal
or discharge takes effect; preserve the paid prefix and earlier facts without inferring response authority.
If another attempt cannot fit in the final iteration, that bounded conservative
record is the only available close; if it cannot fit either, leave the boundary
unclosed. Neither outcome claims a complete exit.

<a id="receipt-capture"></a>
**Capture is work and may fail.** Before an operation, budget a bounded receipt
capture/triage envelope as D and preserve a separate bounded closing/reporting
and safe-response allocation in its actual dimensions. Judgement still spends RC
and attempts. A receipt is not itself a candidate submission; capture grants no
free assessment. The envelope's extent is explicit (for example two short
receipts or one supplied batch locator), not “all incoming evidence.” An output
bound known to exceed it must be reduced or funded before requesting it.

Within available capture capacity preserve processed identities/rows and the
order above. When a larger batch cannot be processed, the **minimum bounded
capture** is one source/batch locator or bounded excerpt, arrival/discovery order
relative to the active work, the processed extent (possibly none), the unknown
remainder and affected or unknown scope, actual capture cost and remaining
closing capacity. Counting members, hashing or copying an arbitrarily large
payload is not required or free. A locator may become unavailable: record that
limit, not a promise of recoverability. Preserve facts already supported; do not
call a known admitted row merely “unread” to evade its debt.

This envelope is a pending receipt-coverage gap, not one row per member and not
proof every member was processed. If its scope cannot be narrowed, current
comparison/exit completeness is unattested. A funded closing judgement may report
that limit or choose an already qualified route with the ordinary uncertainty
conditions; it cannot certify unseen members harmless. Processing the remainder
is required before unfinished qualification and discretionary comparison work,
within a separately fitting plan, not a recursive duty to search other stores.
The receipt-class table governs arrivals during judgement: its conservative
same-attempt close cannot choose even an already qualified route, whether the
new information is admitted, admission-unresolved or unprocessed.

Priority is: protect the existing authorised closing/safe-response allocation;
use the separately bounded capture allocation (or genuinely unallocated headroom
that fits all remaining bounds); then perform the fitting close. Stop further
capture when that allowance is spent. Required evidence/correction takes priority
over discretionary work, but never commandeers the closing reserve. An existing
closing envelope may include an explicitly priced overflow marker; it may not
silently grow to process new evidence. If new inputs require another attempt and
none fits, the old closing reservation buys no current judgement.

If even the minimum capture or closing response cannot fit, **stop with an
unclosed boundary and unrecorded or partly recorded receipt extent**. A warning,
pointer, request for funds or exit record also costs work: issue one only if its
own allocation fits. No silent stop is claimed to be a completed or successful
exit. The last recorded verdict remains a historical assertion at its cutoff,
not evidence for the later unclosed boundary. A known defect makes its authority
unattested even if correction cannot yet be written; where a record fits, do not
label that choice the last authorised selection. A later funded reconciliation must expose the
recording gap and any recoverable omissions before claims resume; unavailable
facts remain gaps. Do not manufacture a no-selection closing verdict that was
never funded/performed. No finite reserve guarantees capture, notification or
closure for arbitrary unsolicited batches. At zero D/RC/attempt capacity there
may be no newly written record at all. The exhausted boundary's allocation
authorises no further work. Whether predeclared later allocations or prospective
owner revisions can authorise reconciliation while campaign headroom remains is
open response-authority design work; neither automatic reopening nor permanent
campaign termination follows here.

The response-authority design receives: last attested boundary/cutoff, actual
live state and last authorised selection, defective choices if any, known facts
and unknown receipt extent, actual spend, unused reservations by purpose and
dimension, remaining bounds, affected support and the specific unaffordable
response. Also distinguish conservative recording from substantive completion,
the published role set from abandoned conditional dispositions, debt still owed
from checked discharge with reopen conditions, and a discharge check's remaining
cost from full assessment. Give each arm's used/unused extent and failure reason;
an unknown estimate is not checked unfundability. This interface may itself
remain undelivered until funded. It grants
no same-dimension overrun, rollback, guaranteed safe response or extra attempt.

<a id="receipt-correction"></a>
**Correct the authority claim; preserve the event.** When an omitted receipt
would have blocked qualification or final choice, mark an actual completed
choice/retention **defective** at that origin. Preserve its identity, actual
selected subject, known order, evidence, spend and effects. Withdraw its claimed
authorisation, dependent validated-baseline and incumbent/exit claims; retain the
last independently authorised selection separately. That earlier design is not
automatically restored physically or made current. Later decisions depending on
the defect require their own rejudgement; no unsupported chain stays validated.

For witness purposes, a defective actual selection is still a selection event.
An eligible rival owed at that origin can establish protected rows once its
origin comparison is supported. This extends the event rule explicitly: authority
is an attribute to correct, not a way to delete a choice actually made. No
missing row, eligibility, qualification or corrective judgement is supplied for
free. A mere proposal/refusal/pending acceptance remains no event. If the record
falsely asserted a choice that never happened, correct that factual error: do
not invent a defective event or preserve its nonexistent witness. Uncertain
occurrence leaves a gap.

Honest pre-qualification admission may close with no selection and no witness;
concealment followed by an actual S choice can instead leave a defective event
and supported S-origin protection. Those histories are different acts, not an
order-invariance claim. Concealment never restores N or legitimises qualification;
if it prevents evidence being discovered, this prose cannot enforce honesty.
Correcting an authorised late-receipt choice preserves its authority only where
its actual timing, funding and acceptances support it. Fund every correction and
affected current refresh; if they do not fit, retain the gap and stop that work.

**Alternatives and costs.** A complete-dominance-only threshold loses G when one
cell is missing. Admitting every possible preference crossing gives H a cheap
veto through the completeness label alone. The chosen substantive-consequence
threshold excludes H only while no active subject or protected claim makes it
consequential. Explicit detachment plus paid receipt-only disposition can remove
the veto through an unavailable P when the substantive discharge is paid, either
before judgement or as part of the fixed closing proposal. Requiring a separate
attempt after closing rejects P would make identical final choices differ merely
by when their rejection was recorded. The chosen closing-time check avoids that
extra attempt only when its fixed proposal and check succeed. It relocates, rather
than removes, the ordering cost: fix the choice before this attempt. Earlier paid
rejection preserves the attempt if discharge fails and can leave room for a
comparison-limited choice; closing-time rejection spends the attempt but preserves
the roles when its proposal fails. For a settled preference, early rejection can
therefore weakly dominate on selection opportunity. A preference reached only
during closing needs another funded attempt. The projected active set, conditional
publication and bounded record add reasoning and preparation cost. Free implicit pruning was rejected: it could erase a
pending role, an actual origin or independent duty. Withdrawal alone clears no debt.
Any undisposed debt or relevant unknown scope still blocks unfinished choice
qualification. Assessment-only work uses its named dependency family.
Potentially preferred
crossings can remain optional; nomination and carried obligations still bind. Always
invalidating earlier qualification would discard paid valid evidence, while
letting a funded start qualify unread routes would buy an unfunded favourite.
Per-route ordering preserves evidence and accepts timing sensitivity; unknown
order cannot confer the benefit. Voiding defective choices would erase actual
sacrifices, while treating them as authorised would reward omission. Preserving
the factual event with withdrawn authority rejects both. This applies to
accidental omissions too: an innocent error followed by an actual selection can
leave protected loss that honest admission and no selection would not create.
A later U can consequently lose incumbency. That penalty on error is accepted
by the event-preservation rule, not evidence of intentional concealment.

Bounded capture rejects both free infinite recording and consuming the closing
reserve for an arbitrary batch. It accepts unrecorded extent and unsuccessful,
sometimes unnotified stops. An unsolicited flood can therefore exhaust triage
and stop work at this boundary even if later examination would find every member
harmless; the frozen core supplies no subsequent response authority.
This is an accepted workload/coverage limitation, distinct from certifying a
processed crossing-only H as consequential. Source-neutral support and earlier registration
still encourage shallow sketching, avoiding incoming evidence or concealment;
known omitted investigations carry their reasons, possible lost protection and
avoided cost whenever reporting fits. No audit of thoughts/stores or guaranteed
honesty follows. These are explicit new-synthesis costs, not demonstrated
benefits.

Attaching nominations before qualification rejects proposal-only admission,
which launders early receipts. Blocking never detaches them. Permanent subjects
were rejected because withdrawn P kept H owed even with no affected choice.
Automatic dominance pruning was rejected because domination does not make
retention unavailable, nor exclude incomplete crossings. Explicit choice episodes
plus paid scoped discharge separate those decisions from comparator retirement.
This introduces lifecycle evidence and an incentive to withdraw weak options
before investigating more receipts. It accepts losing optional preference
opportunities; no universal veto-avoidance or equal-search claim follows. A
withdrawn finite nominee's original assessment/grouping place remains owed.
Re-entry checks all campaign receipts and qualifies again, so early speculative
proposal followed by withdrawal buys no timing exemption. Keeping that proposal
continuously active can earn earlier qualification within the same iteration,
but exposes it to earlier receipts and pays checks before knowing its use. The
next iteration expires that completion and charges challenger N anew.

Promoting every assessment registration to a choice was also rejected: mandatory
G assessment would owe K merely for dominating G. Assessment-only registration
removes that forced chain without excluding K that affects S, an existing claim,
or independent scope. Optional G promotion still incurs a paid recheck and can
owe K. Fully assessed G remains a material comparator; treating it as a subject
for its own hypothetical replacement would conflate comparison and selection.
Keeping inactive actual selections forever would admit current opportunities
at past choices; forgetting them would erase owed origin work. The chosen split
preserves origins/protection without that new search duty. The reversal condition
is a case where the scoped-discharge test loses an actual origin obligation or
permits choosing a comparator without promotion. K104 found neither reversal,
and its [iteration and assessment-family findings](#receipt-iteration-open)
now have a candidate replacement reviewed by k109 and integrated by k110.
Gates for both
admission and coverage reject leaving evidence unread
as a way to qualify first. They accept that an irrelevant flood can block useful
work until scoped out. Complete funded reservations require known work; unknown
extent cannot be made affordable by pretending it is one candidate.

Invalidating every new annotation would let harmless H consume the last attempt.
The unchanged-input path avoids that cost. Restricting conservative closure to
unknown batches was also rejected: reaching G in the same batch would lose a
record-only close available with less information. The symmetric conservative
arm preserves that close for every invalidating receipt class **within the same
prepriced extent**, but never preserves the planned selection. Missing marker
capacity or a changed closing estimate can still make more detailed processing
unaffordable. Marker sizing is not coupled to all possible allocated triage output:
using that allocation diligently can lose closure where stopping earlier would
fit. This residual sizing incentive is accepted, not removed by prepricing.
Required paid triage remains prior to discretionary work; there is
no licence to stop before known G, nor a guarantee that prose enforces effort.
Known debt and unknown extent remain distinct and may require different later
work. The class itself no longer forbids conservative closure, but its larger
record can still impose a processing penalty. Timing, flood, selection-veto and
avoidance incentives remain. Calling the conservative arm a new
substantive judgement was rejected because it would spend an unbudgeted attempt
and imply conclusions the remaining work cannot support.

Keeping the old unconditional fresh-attempt rule for a planned closing discharge
would preserve simpler sequencing at the cost of a further attempt even when
all inputs and the final active set were fixed beforehand. The chosen compound
judgement pays the check and commits only its supported disposition. Its cost is
more complex failure handling: no selected role or conditional discharge may leak
from an unpublished proposal. Conservative recording cannot earn that discharge;
a paid substantive no-selection judgement can. In either case,
reserved re-entry work cannot pay for it. Reopen this choice if a worked case
requires new inputs to be silently absorbed, a provisional rejection changes
later receipt admission before publication, or actual-origin debt disappears.
K106's review is integrated by k111; these remain untested synthesis choices.

Reopen the threshold if trials show valuable crossings routinely
missed, or the ordering/capture policy if ordinary generation produces unclosed
boundaries or discourages useful reasoning. No-selection continuation, recovery
gaps, origin refinement, successor reachability and overrun authority retain
their separate owners.

The **decision identity** is a stable campaign-local label assigned to the
actual selection at a declared boundary, completed with its selected subject, comparison
obligations, frame, authority/acceptances and closing evidence/spend snapshot.
It is not a timestamp, session, document, candidate registration or judgement
attempt. Attempts, submissions and bounded corrections before the disposition
are evidence for that decision, not implicit retentions. A later evidence
correction/refinement links to the same origin decision; a later actual choice,
including a fresh retention, has a new identity even if B is unchanged. An
initial reference has no selection identity merely because it supplies the first
baseline. The initial no-change exit, if taken, does record a retention decision.

Evidence can establish the witness at the boundary or later. An owed historical
comparison retains its original d and selected subject, not the current baseline;
origin eligibility excludes later sunk work. Evidence received by that boundary
and meeting the membership test, but omitted from the record, is a correction to
that decision, not a genuinely deferred lead. This applies to accidental as well
as deliberate omissions, including receipt discovered only later. Reconstruct
only what the common standard supports. A supported reconstructed loss can
revoke current incumbency through rejudgement without changing the retained
selection or authorising rollback; an unresolved origin instead leaves a gap.
If either membership or origin evidence
is unresolved, preserve the scoped gap. Genuinely optional evidence first
assessed after d joins the current comparison; it does not retroactively join
every prior decision merely because its final rows would dominate an old
reference. This exception cannot relabel owed work or qualifying received evidence.

Administrative splitting or merging changes no decision and no existing witness.
Inserting an actual boundary retaining S between assessment and choosing U can
create a witness absent from a single decision choosing U. That is a different
decision history, not a record layout. Use the predeclared iteration boundary;
do not postpone its verdict until U appears, retrospectively bundle completed
decisions, or turn a pause into a funded new increment. Any prospective boundary
revision preserves history and the existing campaign and R/F/N limits. Evidence
work, each required submission and closing/fallback refresh still need funding;
one decision identity never buys several charged candidate submissions for one
attempt. These timing rules constrain verdicts, debt and funding; they do not
require retention or create a witness at a no-selection boundary. A submission
can still cover its permitted pair and reference checks.

The alternative **assessment event** would protect every assessed improvement
against an initial reference before any choice. With two crossing improvements,
it imposes their possibly unattainable union even when choosing one directly.
The alternative **retrospective audit of every optional lead** would expand owed
historical work beyond the finite declared scope. The chosen decision event
avoids those costs but accepts dependence on real boundary placement and the
optional-assessment incentives below. It is not grouping- or order-invariant;
reopen the choice if trials show that those costs defeat its usefulness.

**Boundary and membership alternatives.** Requiring every verdict point to
select its fallback would reduce the benefit of avoiding explicit retention,
but fabricates a choice when behaviour, investment authority or acceptance is
missing. Counting every failed proposal as selecting the live state also confuses
physical exposure with design authority. Explicit selection avoids both costs;
it accepts that a no-selection boundary can leave fewer witnesses than an actual
retention on the same evidence, even when the same design remains physically in
place. Bounds and visible dispositions constrain this incentive; they do not
eliminate it. Review identified a further, unresolved incentive: with dominated
S live, exploration without seeking acceptance appears to avoid both the pause
reached by requesting and declining retention and the protected loss incurred
by accepting it. The union protects sacrifices at actual selections, not every
period of dominated physical exposure. That continuation/acceptance inversion
is not an accepted permission. The continuation design must cover all three
paths on equal evidence, without changing their event facts by implication.

Waiting for complete evidence before admission would make missing one cell a
way to keep a concrete comparison optional. Requiring every named plausible lead
would instead expand finite scope without supported evidence. The chosen partial
row threshold additionally requires an independently substantive consequence;
a possible preference crossing alone is optional. It can still incur debt that
cannot be funded. It
also strengthens the incentive to avoid even partial investigation. Its reach
into concrete reasoning during generation is explicit in the
[generation rule](#generated-evidence): earlier registration bounds planned
development, and unexpected evidence can still make completion unaffordable.
Omission records disclose this cost, not cure it. These choices are new synthesis from
the bounded-comparison and stopping commitments [S §5.2][S5], not sourced claims
of effectiveness. Reopen them if trials show routine no-selection closures or
avoided partial evidence defeating useful comparison; change the policy explicitly,
never reinterpret a completed decision's history to obtain a better exit.

<a id="witness-policy"></a>
#### What a set of witnesses protects

**New synthesis; pending design review.** Protect the **union of witnessed row
advantages**, not the opportunity to choose any one attainable alternative.
For every still-applicable witness w and every protected row r of w, the current
selection must establish no-worse than w's rival on r. Check the full current
pair as well: new dominance still blocks. These are conjunctive obligations
within a witness, across witnesses at one decision, and across distinct
decisions. Keep decision identities and evidence provenance; merging records
changes no already-established obligation. An additional actual retention
decision can create new witnesses under the event rule. Corrections and
authorised frame changes follow the clearance rule below.

For lower-better S=(3,3), assess G=(1,2) and H=(2,1), then at decision d1
explicitly retain S with the required authority/acceptance. Both dominate the
selected S and protect both rows. Choosing G at d2 recovers G's witness but leaves H's upkeep advantage;
choosing H leaves G's caller advantage. Recovery requires caller≤1 and upkeep≤1,
plus the full comparisons. No assessed design supplies that combination. If the
feasible set is exactly {S,G,H}, an improvement exit is unreachable in this
unchanged frame. G or H can still improve on S, meet the declared goal and be
retained with the necessary authority/acceptance; those facts do not make it an
incumbent. A complete adequacy-only exit can still pass its separate conditions.
There is no requirement to invent or fund the ideal, and no assurance it exists.

With S only the initial reference and no intervening retention decision,
assess both rivals and choose G directly at d1 among {S,G,H}. This creates no
dominance witness: G and H cross, and unchosen S is not the witness subject.
Reversing G/H assessment order within that same decision changes nothing.
This path may reach incumbency if the separate verdicts
support it. Choosing S first therefore can permanently forfeit that status
within the frame, even after returning to G. Across distinct decisions the same
cost holds: assess G=(1,2), then retain S1=(3,2) at d1, protecting caller≤1;
assess H=(2,1), then choose S2=(2,3) at d2, protecting upkeep≤1. Stipulate
current behaviour support, investment authority and funded judgement, with
explicit trade-off and opportunity-loss acceptances for the changed selection.
Both survive
for a subsequent selection. G also dominates S2; its additional witness changes
neither the caller≤1 nor upkeep≤1 joint requirement.

This is deliberately stronger than preserving an attainable choice. It keeps
each demonstrated sacrifice visible rather than forgiving one because another
rival was recovered. The rejected per-decision alternative—recover any one
whole witness—would let G excuse H's upkeep loss. The union preserves all
existing witnesses when records are regrouped; it does not make inserting a
new retention decision harmless.
Full-vector-only recovery would also let an orthogonal
gain erase the single-witness caller loss. The chosen union can instead demand
an unattainable ideal and inhibit useful progress; its value is untested. Report
that limitation and an unmet improvement exit rather than rename it a gap,
silently retire a witness, or enlarge campaign bounds. Reopen this method choice
if trials show that this stronger claim costs more than it is worth.

<a id="assessment-timing"></a>
#### Assessment timing and retention boundaries

**New synthesis; pending design review.** Timing changes which decision owes a
comparison; the [selection event](#witness-event), not assessment alone, creates
its witness. The cases below vary these facts separately.

A genuinely deferred lead remains optional. It is not an assessed material rival
or an owed comparison. A lead becomes owed under the
[campaign membership rule](#comparison-membership), including qualifying partial
row evidence; it cannot be hidden by labelling
it deferred. Required gaps, including historical comparisons, still resolve
before discretionary work. This policy adds no plausible-lead search obligation.

The table applies the [boundary classifications](#boundary-dispositions) and
membership threshold; supported partial evidence is not optional merely because
the remaining cells have not been assessed.

For S=(3,2), G=(1,2), U=(3,1), use complete eligible evidence when assessed,
except where the row explicitly leaves evidence missing, and no prior witnesses.
All statuses remain conditional on current verdicts, authority and
funded closing work; these are semantic cases, not funded runs.

| Assessment and actual decisions | Witness consequence |
|---|---|
| S is only the starting reference; assess G; choose U at d1 | G/S dominance supplies comparison evidence but no S witness. G/U crosses at d1. U may qualify as incumbent and for improvement exit |
| Assess G; retain S at d1; choose U at d2 | d1 establishes G's caller≤1 protection. U's caller=3 does not recover it; no incumbent or improvement exit, although accepted complete adequacy remains possible |
| Retain S at d1 while G is genuinely optional and unassessed; assess G; choose U at d2 | G did not belong to d1's comparison obligation; d2 selects U and G/U crosses. No witness arises merely from assessment while S is the baseline |
| Choose U at d1; then assess optional G against U | The crossing creates no witness. Any later retention of U also creates none from G on these facts |
| Retain S at d1 with G owed but unresolved; establish G-origin later | Reconstruct d1, creating its caller witness. Resolve that carried work before discretionary U; if U is later selected, the loss remains |
| G's qualifying evidence was received by d1 retaining S but omitted | Correct d1's membership; qualifying complete origin evidence establishes its witness. Missing origin evidence remains owed, not invented |
| At the declared verdict point U is still exploratory; G is assessed; no fallback retention is authorised | Close with no selection. No new S witness; G remains material. A later authorised U choice crosses G and may qualify, if separately funded/current; this row grants no continuation permission |
| At that point the owner separately authorises retaining S | d1 selects S and establishes caller≤1. Later U cannot recover it. Refusing G alone cannot supply S's missing authority or acceptance |
| Acceptance for a proposed choice/retention is declined | No new decision/witness from that proposal. Earlier witnesses and gaps persist; a separate authorised fallback retention is an event in its own right |
| By d1 retaining S, received evidence supports G caller=1 but upkeep is missing | G is owed with a gap, not optional and not yet a witness. Later supported origin upkeep=2 and eligibility reconstruct caller≤1 at d1; U=(3,1) still loses it |

Thus assess-G/select-U in one decision differs from assess-G/retain-S then
select-U. Holding the assessment fixed and inserting a retention changes
protection. Holding d1's retention fixed but moving genuinely optional assessment
from before d1 to after it also changes protection. Merely moving assessment
from before to after U's choice, with no intervening retention of S, does not.
The method accepts an incentive to choose a boundary that avoids an intermediate
sacrifice, or leave optional assessment until after such a boundary. It does not
authorise evading a predeclared boundary, hiding known evidence or deferring owed
work. This fixes verdict/debt/funding timing, not witness avoidance: a timely
no-selection closure still creates no witness. Record the actual boundary
sequence as well as timing; deferral records
alone cannot expose the single-decision case because it defers nothing.

Optional assessment has a further accepted cost independent of the
event rule: an assessed eligible lead joins the material-rival set, adding funded
comparisons for later changed choices while it remains material, even if it
crosses the selection and creates no witness. Under finite bounds this creates
an incentive never to assess it, not merely to postpone assessment past a switch.
When leaving a known optional lead unassessed, including at a closing boundary,
record the lead, reason, missing evidence, possible lost protection and avoided
future comparison burden. On later assessment record the actual choice/frame
to which it applies and any originating comparison obligation.
The partial-row threshold strengthens the incentive: receiving even one
supported comparison row can incur current debt before full assessment. Record
known partial investigation deliberately not undertaken and the resulting
missing evidence under the same omission rule; never label evidence already
admitted as optional. This record requires no search for additional leads.
This visibility does not prevent strategic omission or require searching for
unknown leads. Mandating all plausibly dominating leads was
rejected because it expands bounded search through an unsettled plausibility
test. A required historical comparison retains its originating selected subject
and cannot use this exception. Evidence correcting an already recorded decision
also retains that subject. Do not infer equal search, order invariance or a
retroactive audit of every earlier selection from equal final row values.

The cost of this policy is a conservative improvement exit even when a missed
better design is no longer affordable to reach. Using only currently affordable
rivals would erase the missed opportunity through sunk spending; using every
cost as an optimisation row would make higher investigation cost veto dominance.
Neither is the claim this method chooses to make. The policy's usefulness remains
untested; the replay and review check its consistency, not its effectiveness.

<a id="rival-evidence"></a>
#### One evidence standard for recurring rows

Before alternatives, the judge declares for each row its obligation/scenario,
unit or contract ordering, horizon, observation surface and sufficient evidence
for better/equal/worse. State the admitted uncertainty and assumptions, validation
needed for a prediction, and the events that invalidate reuse. Bind each cell to
candidate/frame revisions, source, collection or reconstruction point, evidence
kind (predicted, reconstructed, observed), range/limitations and dependencies.
Cells may hold separately supported [evidence items](decomposition-origin-evidence.md#evidence-items),
each with its own proposition, origin mapping, dependencies and invalidators.
Reconstruction describes how evidence was recovered, not a higher confidence
class. Subjective burden remains labelled; counts need obligation-level meaning.

Apply this same standard to both sides and to origin eligibility. The standard
may support a scoped design claim from checked contracts or require observations
for an operational claim. A prediction must establish the same proposition at
the required strength: an observed S is not automatically comparable to a guessed
G, nor does deployment automatically invalidate a checked G contract. Do not
weaken the standard after seeing the result; changing it revises the frame and
rejudges both sides. Evidence kinds may differ when their coverage, assumptions
and uncertainty still support the declared relation. For ordered ranges, evidence
must establish the claimed ordering throughout the admitted uncertainty; overlap
alone establishes neither equality nor an intrinsically unordered trade-off.
The [joint evidence rule](#joint-evidence) governs these claims, including
baseline-relative and fixed-reference improvement. It supplies one standard for
scoped and explicitly judged verdicts; acceptance supplies no missing support.
Retain the full acquisition record and disclose directional proposition choice
in optional search, required refinement and defeater audits.

At every use, check the recorded invalidators against the current claim. A changed
workload, hidden failure duty, obsolete oracle, contract revision or validity
limit affects only claims whose premises it reaches. A historical defeater
invalidates archived support; a forward-use limit alone leaves that support
intact and may open a separate current gap. Check the dependency closure and
require positive support for an unaffected item's reuse. Age alone is no
historical defeater; record the premise and temporal scope of each invalidator. Observation that exposes a missing
obligation adds it for both sides and reopens affected comparisons. An observed
improvement in S never supplies the same improvement to G without evidence.

| Evidence at the named boundary | Result |
|---|---|
| Both sides meet the row standards and the claim has established joint support, including mixed evidence kinds | Judge the relation; complete supported dominance establishes a witness only for the selected subject and comparison obligation of a selection decision |
| Prediction, reconstruction, range or stale dependency fails the common standard | Named material gap for the affected relation; suspend dependent current witness claims, preserve their historical result and every independent supported blocker |
| New evidence refutes a recorded fact under its original frame | Correct that fact with provenance; rederive eligibility, dominance and protected rows, and any consequent gaps |
| New evidence narrows without refuting the same origin proposition | Apply the origin admission test and recompute eligibility, witnesses, rows and recovery in either direction from jointly supported sets/relations; retain scoped or explicitly judged strength and limitations. Separate statistical error limits alone do not establish a joint guarantee. |
| An origin item loses support but an independent item may survive | Apply that same admission test to the surviving/new evidence; reclassify current support without erasing the published result. Unknown mapping or dependencies leave a gap |
| A changed design/environment supplies a different fact | Judge that revision and its mapping; it does not retrospectively correct the origin or improve an unbuilt rival |
| Only authority or scope changes | Apply explicit frame retirement below; uncertainty alone is never retirement |

A formerly supported witness with stale dependencies is **unresolved now**, not
cleared and not asserted as a current fact. A still-supported protected-row loss
may coexist with missing evidence elsewhere. Refresh only within funded bounds;
without a refresh the full comparison remains incomplete. Only a paid check of
the [adequacy conditions](#adequacy-uncertainty) may discharge a bounded comparison
gap for that claim; stale behaviour, authority, eligibility or baseline verdicts
cannot use it. Staleness supplies neither clearance nor missing evidence.
Assessment timing follows the explicit trade-off above; observation and
prediction labels alone establish neither equivalence nor a timing guarantee.

<a id="joint-evidence"></a>
##### Frozen judgement core: scope, judgement and gaps

**Human-approved scope for authoring; new synthesis, effectiveness untested.**
This rule owns current and origin inference. The origin lifecycle adds historical
mapping and acceptance checks, never a stronger evidence label. Each consuming
claim checks the evidence's **scope and kind**, not just its numeric result.
Before alternatives, state the row/scenario/horizon, sufficient evidence,
required observations, permitted judgement and disagreement handling. A row
that requires operational observations cannot be satisfied by a cheaper contract
proof or a reviewer rating.

The judge returns the proposition or set/relation, subject and scope, evidence
kind, premises/dependencies, uncertainty, disagreement, invalidators and costs.
Use one of these dispositions:

- **Scoped support:** an auditable derivation from definitions, checked structural
  facts or exhaustive finite evidence. It establishes exactly that contract,
  model or observed finite population. Transport to another workload, event or
  horizon needs separate support. A conditional derivation does not establish
  its empirical premises; a completed audit is not an infallibility guarantee.
- **Judged evidence:** an explicitly labelled human/model assessment, prediction
  or subjective burden comparison allowed by both the row and consuming claim.
  Name the assessor, rationale, observations/contracts used, assumptions,
  uncertainty and disagreement. Record shared authorship, model/source dependence
  and the non-author challenge required by the judgement contract. Agreement
  among dependent reviewers is not independent corroboration. This can support
  a **judged design** comparison, witness, improvement, recovery or adequacy
  result, with that label carried through every derived claim. It cannot satisfy
  a requirement for measured performance, proof or a statistical guarantee.
- **Named gap:** missing scope, premise, mapping, observation, required challenge
  or unresolved material disagreement prevents the relevant conclusion. Identify
  the claim it blocks and the work needed to resolve it. Neither possible witness
  presence nor possible absence is an established fact. An adequacy-only discharge
  still requires the existing paid complete-envelope and explicit acceptance
  checks; it supplies no improvement, recovery or missing non-waivable support.

Measured evidence retains its method, observed scope and uncertainty. Statistical
estimates can inform a permitted judged claim; they are not relabelled as exact
facts. A claim requiring statistical assurance needs a separately justified
procedure and applicable assumptions. This method supplies no campaign-wide error
guarantee or automatic certificate-import rule. If that assurance is required
and unavailable, record a gap rather than lowering the requirement. Formal
statistical accounting remains a [trial hypothesis](#evidence-policy-hypotheses).

**Combine without upgrading.** Map evidence to the same subject, scope and row
meaning. A derivation using judgement remains judged. Keep established dependencies;
otherwise use the full product of supported ranges. Compare throughout the admitted
set: overlap alone is neither equality nor recovery. A complete supported
whole-vector comparison may establish dominance; an origin witness additionally
requires an actual selection and its originating comparison obligation. Current
claims need current support. Recovering one witness cannot clear another.

**Reconcile both directions.** Apply the same scope and evidence standard to
admission, favourable refinement and positive defeat. Preserve contrary and
inconclusive outputs, acquisition history and failed/abandoned work; no cherry-
picking a favourable interval or reviewer. An empty intersection, conflicting
premises or unresolved material disagreement leaves the affected verdict a gap,
not a vacuous proof. Assess contrary outputs for premise defects. Evidence that
does not meet the claim's standard may identify a concrete defect to check; it
neither establishes the opposite proposition nor automatically vetoes all claims.
Any statistical reconciliation beyond this unresolved disposition is unvalidated.

**Suspend only an affected claim for a named reason.** A fired recorded invalidator,
a concrete contradiction or a discovered missing required premise triggers a
paid dependency/support check. A bare question or dissatisfaction with the result
alone does not erase admitted support. Pending a material check, the affected
claim is unresolved, never cleared; preserve its published result and every
independently supported witness. That unresolved blocker still prevents recovery
or improvement credit. Required checks retain their funding priority and purpose-
bound allocations; inability to pay leaves the gap, not a positive exit. Positive
historical defeat withdraws the affected justification without necessarily
refuting its value. Future expiry alone leaves historical support intact.

**No retrospective upgrades.** A later frame, scope or permitted-kind revision
must be recorded as a changed claim and applied to both sides. It cannot convert
already-seen measurements or judgements into deterministic support for the original
consumer, erase earlier results or refund spent work. A finite observation may
support a new claim about that finite event; it does not establish the old
operational-horizon claim. Acceptance cannot make either inference true.

**One terminating example.** In an invented design row, the declared quantity is
"number of named caller obligations in these two complete, frozen interface
contracts", not production maintenance effort. Contract S enumerates authentication,
retry and deduplication; contract G enumerates authentication alone. Checking the
complete enumerations establishes S=3 and G=1 at that exact scope. With other
rows and eligibility separately checked, their comparison is scoped support.
Predicting that G will be easier to maintain is a different, judged claim, with
its assumptions and counterarguments recorded; predicting deployment behaviour
requires its own evidence. No statistical premise certifies the enumeration.

<a id="evidence-policy-hypotheses"></a>
##### Trial hypotheses and conservative limits

The human froze the judgement core so authoring and trials can proceed. These
questions are retained as **untested hypotheses**, not required pre-authoring
design/review chains or claims established by the numerical examples. Evaluation
design decides which can be investigated within its independent preregistration;
this list specifies neither a rubric nor trial outcomes.

| Question to investigate | Limit of the authored method meanwhile |
|---|---|
| Can campaign-wide statistical accounting improve decisions enough to justify premise closure, selection/stopping history, confirmation and audit costs? | No family error guarantee. Scoped support and labelled judgement remain available only where the consumer permits them; unmet assurance requirements remain gaps |
| What empirical assumptions can terminate operational inference, and how should dependent evidence, miscoverage and contradictory estimates be reconciled? | Disclose assumptions and scope. Unresolved contradictions block the affected claim; do not selectively remove an inconvenient witness or assert general operational coverage |
| Do directed acquisition and defeater audits bias outcomes despite symmetric admission? | Disclose direction, omissions and reviewer dependence; retain required debt and contrary evidence. No equal-search or fairness claim |
| When later evidence adds only no-loss outcomes, does earlier acceptance still cover the changed envelope? | Unless the existing same-claim coverage check establishes coverage, leave it unclassified and suspend reliance on that discharge. No automatic covered/not-covered result from width alone; an invalidator triggers the same paid check even without a receipt |
| Can a successor and its failed-attempt fallback be funded and supported end to end? | The successor replay stays withdrawn. Price and establish the actual path before claiming it; arithmetic alone supplies no authority, current acceptance or retained selection |
| How should pending/declined/never-sought acceptance and no-selection boundaries affect continued work? | They grant no continuation. Stop discretionary work lacking established support/authority; preserve live state and obligations. No positive exit or rollback is implied |
| What response is authorised after a bound or same-dimension ceiling is exhausted? | Reservations grant no exception. Use only independently authorised, fitting work; if none fits, report the limitation when reporting is funded. No guaranteed safe response, notification or closure |

Keep paid checks, R/F/N and spent-work no-refunds, required-work priority,
purpose-bound reserves, actual decisions/publications and independently supported
witnesses. The freeze authorises writing usable guidance with these limits; it
does not establish the deferred policies, effectiveness or successful recovery.

<a id="ranged-recovery"></a>
#### Recovery over uncertainty and scoped equivalence

Retain the rival's whole evidenced range/contract, not a chosen endpoint as a
threshold. For a lower-better row with successor T and rival G, recovery means
T≤G in **every jointly admitted case**. Absent justified dependencies, admit the
full product of their uncertainty sets. For closed independent intervals this
requires upper(T)≤lower(G); a supported remaining loss has lower(T)>upper(G).
Reverse the order for higher-better rows. Any other ordered comparison needs
refinement if it matters to clearance. Matching upper bounds is not recovery.

Thus G=[1,1.5] is strictly better than S=3, but independent T=[1,1.5] cannot
recover G: the admitted case T=1.5, G=1 refutes no-worse, while T=1, G=1.5
refutes a guaranteed remaining loss. This is a material recovery gap, not
equality, an intrinsic trade-off or a supported new numerical disadvantage.
Independence here means no relation is evidenced; no probability distribution
or confidence level is inferred from an interval.

A scoped equivalence can supply no-worse despite overlapping marginal ranges
only by evidence connecting the contracts on this row's entire declared scope.
For example, a checked common expression q(z) for both variants, over the same
admitted z and scenario, establishes T(z)=G(z). Separately predicted equal ranges
or matching labels do not establish that connection. Record the proof/check,
scope, representation mapping, shared assumptions and invalidators. Equivalence
does not extend to unproved rows or different scenario arguments. The ordinary
consistency check still rejects contradictory pair equivalences/dominance cycles.
If a shared dependency fails, stale every dependent cell and relation; preserve
unrelated supported blockers. A source that merely predicts equal averages does
not discharge a throughout-uncertainty claim.

Keep three outcomes separate: supported no-worse recovers the row; a supported
strict loss **or a fully evidenced intrinsically unordered row** is known
non-recovery; an uncertain ordered relation or missing/stale mapping is a gap.
The intrinsically unordered case has complete facts but cannot meet this
policy's no-worse obligation. It keeps the protection blocker without claiming
numerical dominance. Owner preference alone cannot clear it; opportunity-loss
acceptance can support an adequacy-only exit if every other condition holds.
An uncertain ordered gap blocks incumbency and an improvement exit. It can
permit only the claim-relative adequacy exit below, without becoming a known
loss or recovery.

Before refinement, fund evidence acquisition, affected rival/pair judgements and
the final or fallback investment refresh under the same R/F/N, dimensional,
iteration and attempt bounds. Refining G need not deploy it if contract evidence
suffices; observation-required standards may need a separately authorised route.
The [origin admission test](decomposition-origin-evidence.md#admission) decides
whether new evidence narrows that origin range; funding an observation route
does not establish admission or guarantee a successful refinement.
Reused exact evidence costs no fictional read; real reads, changed candidate
contracts and judgements use the ordinary accounting, without refunds. If the
required work cannot fit, leave the gap and stop, use a separately fitting
adequacy disposition below, or seek prospective owner revision. An inadequately
funded adequacy check supplies no alternative. Uncertainty is not permission to
use G's upper endpoint or lower the standard. Recompute protected rows after
admitted correction, refinement or reclassification, and rejudge
all dependencies after refinement. None of this authorises the withdrawn
successor replay or changes current delivery authority.

<a id="adequacy-uncertainty"></a>
#### Adequacy with accepted bounded comparison uncertainty

**New synthesis; k113 boundary with k114 findings integrated by k115.** K112's funding
and resumption repairs remain. The candidate [origin-evidence lifecycle](decomposition-origin-evidence.md)
owns later admission and acceptance classification, with the common joint rule
governed by the frozen core and its conservative limits.
Eligibility here is a property of the supported consequence envelope,
not a reward for a prior dominated retention.
A named bounded comparison gap may be **discharged
for this adequacy claim** when every jointly admitted resolution is explicitly
accepted and none can defeat that claim. This is a normative disposition of the
exit obligation, not evidence that the comparison was resolved. Record **full
comparison incomplete; adequacy comparison complete with accepted bounded comparison
uncertainty**. Never abbreviate that pair to “comparison complete”. Incumbency
and a supported-improvement exit still require evidential resolution of every
material gap and clearance of every supported disadvantage.

The judge must establish all of the following within a funded substantive
judgement; the decision owner supplies the acceptance, not that evidence:

- The declared exit is adequacy-only, and its goal fact, required behaviour,
  current authority/investment and safe-retention obligations have independent
  current support. A goal requiring improvement cannot silently become adequacy.
  Baseline-relative verdicts, including any failed/undetermined improvement and
  its design-trade-off acceptance, remain explicitly recorded.
- Every required route has been fully assessed or ordinarily evidence-discharged.
  Every material rival is enumerated and compared. The only remaining gaps are
  identified recurring-row dominance, origin-dominance/protection or recovery
  relations. A pure dominance gap needs no earlier protected row. Fully assessed
  means the prescribed assessment work is complete, not that its residual
  ordering uncertainty has disappeared. Every jointly admitted resolution must
  entail either no selection disadvantage or only an opportunity-loss consequence
  explicitly covered by the acceptance, while preserving all independent
  adequacy support. Include possible dominance/non-dominance, witness presence
  or absence, resulting protected rows and their recovery together. No unread
  route, unfinished required assessment or independently owed refinement, admission/coverage gap,
  unknown origin event/subject, disputed scope or contradiction is waived. Origin and
  rival eligibility must remain supported. Independent receipt-only, finite,
  delivery and challenge duties retain their own discharge tests.
- A paid dependency check establishes the complete, supported envelope of
  consequences on the declared scope. Enumerate every gap, affected witness and
  row, admitted joint uncertainty/dependencies, possibly resulting protection,
  and every other claim using those inputs. All resolutions must preserve the
  non-waivable support above. A missing dependency mapping is a further gap,
  not proof that the uncertainty has only covered comparison consequences.
  Unknown new duties cannot be accepted by a phrase such as “all risks”.
- The owner explicitly accepts unresolved evidence **and** every possible
  opportunity-loss consequence, including combinations across gaps and existing
  known losses. State the selected subject/revision, frame, affected parties,
  envelope, rationale, limits and reopen condition. Acceptance conditional on
  recovery, a favourable endpoint, or one gap alone cannot cover the remainder.
  Pending, declined, never-sought or revoked acceptance supplies no discharge.
  One record may carry comparative-uncertainty, opportunity-loss and design
  trade-off acceptances, but must state each applicable decision separately.
- Current choice qualification and the ordinary fixed-proposal, closing-cost,
  marker-extent and attempt requirements hold. The adequacy dependency check,
  acceptance record and affected judgement/refresh are funded before use; no
  free judgement is hidden inside conservative recording. Changed evidence,
  proposal or acceptance invalidates the substantive attempt under the existing
  closing rules. A prepriced conservative arm still cannot establish any exit.

**Completeness and records.** Keep the gap's stable identity, original obligation
and evidence status, the actual origin decisions and their supported witnesses.
Add the particular adequacy claim/selected revision, judge's dependency result,
owner's acceptance scope, full-comparison and adequacy-comparison results,
current candidate verdicts, separate goal/exit facts, and closing spend/authority
snapshot. Name the known losses separately from uncertain relations. Selecting
T under this rule is an actual event; a merely possible G→T dominance witness
is unresolved origin work, not a fabricated supported witness. A later witness
requires [admissible origin evidence](decomposition-origin-evidence.md#admission),
including non-refuting narrowing in either direction; the event rule alone
does not admit it.

This exception does not delete debt, mark the rival assessed beyond its actual
evidence, retire a comparator, clear a protected row or perform receipt-only
discharge. It lifts only that gap's completeness veto on the named adequacy
claim. Full-comparison incompleteness and the incumbent/improvement blockers
remain. A changed choice/frame/goal, invalidated non-waivable support or narrower
acceptance requires paid rejudgement. The [acceptance lifecycle](decomposition-origin-evidence.md#acceptance)
requires paid admission/containment and support checks. Covered in-envelope
losses and witnesses need no repeated assent for the same claim; unclassified
evidence suspends current reliance, while out-of-envelope or non-waivable changes
need their applicable repairs. A new selection is not the old accepted claim.
During-attempt input changes still follow the fixed-proposal closing rules. Preserve
the historical cutoff. A newly discovered omission corrects the old outcome
where it undermines that earlier dependency check; later change alone does not
rewrite the past. Every campaign resumption reads and budgets carried gaps
before discretionary generation, even when it resumes on another concern.
This discharge does not erase the carried resolution obligation or grant a
priority exception. A later adequacy disposition, if available, needs its own
funded treatment; it cannot silently turn the gap into optional work.
Thus T can owe further required work where known-loss T' carries no such gap.
Adequacy discharge grants
no continuation, response, deployment or budget authority.

**Stale evidence is classified by claim.** The [origin admission test](decomposition-origin-evidence.md#admission)
checks item provenance, separate dependencies/invalidators and actual-origin
mapping before a surviving or new envelope can replace stale support. Judging
current witness status against it is reclassification; the historical result
remains recorded. An example's numbers or a current-design range alone cannot
establish that mapping. K117's P/C case names a certificate/configuration mismatch
in P's archived calibration, defeating its derivation without refuting its value.
The guaranteed C bound survives only after a paid independent-dependency check.
Future calibration expiry alone keeps P about the same historical g intact.
These are stipulated admission premises, not collected evidence or a reachable
funded path; unestablished added-no-loss acceptance coverage stays unclassified.

| Remaining stale dependency | Classification at this claim |
|---|---|
| Origin dominance/protected interval or recovery mapping with independently admitted surviving/new origin evidence | Eligible for the paid joint test with known event/subject and supported eligibility. Reclassify possible witness absence and presence without asserting either; preserve independent witnesses |
| Origin interval with no independent supported envelope or scope mapping | Ineligible: the old interval cannot bound current consequences once support fails. Eligibility and blanket risk acceptance supply no evidence |
| Current non-origin rival row, with independent current evidence supporting its complete consequence envelope under the recurring-row standard | Eligible for the paid joint test. Bind evidence to the actual current rival/frame and check dependencies; no origin mapping or historical reclassification is involved. Merely calling a figure a surviving bound is insufficient |
| Current non-origin rival row without such independently supported current evidence | Ineligible: its comparison consequences are unknown, even when eligibility remains supported |
| Equality proof only, while each side's ranges remain valid | Drop the stale equality dependency; check the full product unless another supported dependency narrows it. A bounded dominance/recovery gap can qualify without replacing origin evidence |
| Behaviour oracle, authority, eligibility, baseline verdict or other non-waivable support | Ineligible even if recurring rows have narrow bounds; refresh under funds or retain the unsupported result |

Here **bounded** means a complete, supported envelope of comparison consequences,
not necessarily finite numeric endpoints. A supported current caller range
“at least 1” against T=[1,1.5] admits T−G≤0.5, with no finite lower bound;
it can satisfy the test. Even a supported unlimited possible opportunity loss
is not excluded by magnitude alone, but must be explicitly accepted as unlimited,
with every independent adequacy obligation still supported in every resolution.
Unknown extent or unknown duties are not supported unlimited loss. Neither kind
of acceptance relaxes finite investment ceilings or grants work authority.

Possible absence of an origin witness is an uncertain outcome in the admitted
origin case, not an unknown event or evidence of clearance. Preserve historical
results, unresolved current claims and independently supported losses. Fresh
comparison evidence can permit a known-loss adequacy exit where unsupported
stale evidence cannot, with or without an origin witness. That residual
fresh/stale asymmetry is accepted because claims need supported consequences;
stale evidence alone supplies none. A wider supported origin bound can restore
this eligibility without proving the earlier prediction false or clearing a witness.

**Funding and priority.** Price ordinary completion and adequacy disposition
separately before acceptance: each is fundable, not fundable or undetermined,
with its actual remaining work and bound consumption. An unfundable refinement
does not imply a fundable disposition. A fitting prospective choice-family plan
may name the adequacy check as its terminal treatment of residual comparison
queries; it still pays every required route's assessment and all admission/
coverage work. It cannot qualify a favourite around an unassessed family member
or erase refinement required for another claim or explicitly commissioned as
work. Merely resolving an eligible residual relation for an improvement claim
does not become mandatory evidence for adequacy under this exception.
Preserve existing purpose-bound
allocations: already funded required refinement runs in its declared order,
and unused refinement money is not automatically closing capacity. If new inputs
invalidate the disposition or its envelope, keep the gap and use only a fitting
fresh attempt or the existing conservative/unclosed outcome. R/F/N, attempts,
iteration limits, cumulative costs and no-refunds remain unchanged.

**Trade-off.** Requiring an earlier protected row lets a worse known-loss T'
close where uncertain T cannot, and rewards inventing or adding a dominated
retention solely to unlock adequacy. The property-based rule rejects that
history requirement: the same fully assessed G/T uncertainty can qualify with
or without d1, while actual histories still carry different protected duties.
Unrestricted acceptance would let an owner certify adequacy without behaviour,
eligibility or scope evidence; it is rejected too. Supported bounds plus joint
acceptance remove this eligibility inversion under sufficient funding, including
a stale-origin case only when the new admission test is supported.
They do not guarantee equal cost or later treatment. Removing the eligibility
penalty also removes a counterweight to avoiding retention: if a no-selection
path may continue, it reaches the same eligibility with fewer protected duties.
K76 must weigh that strengthened incentive when deciding continuation; this
rule grants none. The unsupported-stale/fresh asymmetry above remains, and
an owner content with adequacy may stop refining a bounded loss, even when later
evidence could support improvement. The paid dependency/envelope check adds
burden and can itself be unaffordable; partial acceptance can still distinguish
otherwise similar cases. Reopen the policy if its scoped use hides an independent
obligation or if trials show the checking burden defeats useful adequacy exits.
The D=5.75 T'-only close and T's extra carried work on another concern remain
countercases to a general incentive-removal claim. No effectiveness or equal-cost
guarantee follows. The
[worked cases](decomposition-catalogue-routes.md#adequacy-uncertainty-cases)
make those limits explicit. The [origin lifecycle](decomposition-origin-evidence.md#funding)
adds paid later-evidence costs; successor reachability remains an unvalidated trial hypothesis.

<a id="rival-materiality"></a>
#### One material-rival set for funding and judgement

Before qualification and at each selection/exit, enumerate the assessed rivals
with supported eligibility at a named decision point and map their original
obligations/scenarios to the current frame. Include any whose eligibility or
mapping has since become unresolved. A rival is material if at least one of its
original recurring obligations/scenarios remains in scope, or its removal cannot
yet be established. Keep previously incomparable, equal and dominated rivals,
and rivals whose protected rows the current choice has recovered: another choice
can restore the loss. The current selected identity need not be compared with
itself; its evidence remains available after a later change. Unassessed owed
routes stay in the required-gap set, so they cannot evade funding by failing this
assessed-rival definition.

Record each member's identity/revision, origin eligibility, obligation mapping,
row evidence and validity, any protected rows, current result and missing work.
The judge can retire a member only with one of these observable dispositions:

- Corrected evidence establishes ineligibility at every recorded eligibility
  basis. Preserve the correction and rederive dependent
  witnesses; uncertain eligibility leaves a gap, not retirement.
- Original contracts/scenarios establish that none of its obligations can affect
  this campaign's required comparison. This corrects a mistaken inclusion; it is
  not an argument that the current selection is already good enough.
- An authorised frame revision removes every relevant obligation/scenario.
  Preserve old results, changed promises and authority; rejudge the revised
  reference and survivors. Partial removal leaves the remaining comparator and
  protected rows in scope. Restoring a removed concern reopens its evidence check.

Identity duplicates may share one comparison only with a source mapping that
preserves every distinct row and witness; that is coalescing evidence, not erasing
it. A newer baseline, unaffordable present switch, a recovered current choice,
age, budget exhaustion or an unfunded comparison is not a retirement test.

Use **exactly this enumerated set** for the required reservation and successor
judgement, alongside ordinary owed routes. Reserve eligibility/freshness checks,
any evidence acquisition, all pair comparisons and the final/fallback refresh
across R/F/N, dimensional work and attempts before qualification. A changed set
or invalidator after a funded start follows the catalogue's unforeseen-shortfall
rule; a known shortfall blocks qualification. Neither case shrinks the evidence
set to fit. Reuse unchanged evidence by reference without fictional reads or
registrations; actual updates cost work and may require rejudgement.

Growth is bounded by the campaign's finite registered variants, iterations and
attempts, not by a fixed-size shortlist. A revision that extends those bounds
can grow the record. Even within the cap the set may outgrow affordable work;
stop with named debt or obtain a prospective revision. There is no guarantee of
indefinitely affordable comparison and no recursive nomination of hypothetical
improved rivals. This explicit cost is preferable to forgetting a witnessed loss.

### Keep the obligation accounting

For the **obligation accounting**, retain stable identities across candidates.
Start with known scoped obligations before generating alternatives; selection,
relation sweeps and scenario replay enter newly discovered obligations here,
including internal and global invariants with no crossing relation. The boundary
table is a projection and discovery surface for this single accounting, not a
second ledger. Link discharges to the required-behaviour coverage map; that map
and this accounting expose known omissions, not every unknown assumption.
For each obligation record its statement and class; current and, when changed, new
owner or discharger; evidence; and disposition: unchanged, introduced, removed,
moved, or dropped. “Removed” requires an explanation of why no party still
owes it, often by construction. “Moved” names the recipient and checks its
ability to discharge it. “Dropped” changes the promise and requires the
contract owner's approval; it is not a saving. Unknown ownership or a hidden
environment assumption makes the relevant verdict undetermined. Account also
for newly introduced obligations, which a before-only list would miss.
[S §2.1, §5.2][S5]

For existing systems the behaviour evidence names observation surface,
reference, equivalence relation and approved exceptions, as supplied by the
existing-system interface. For a design from a brief, there is no preservation
comparison against running behaviour: the verdict is **design support** for
realisability and contract fidelity. It must identify the executable or modelled
checks still owed. Neither scenario replay nor a second opinion proves the
system can be built. [S §3.2, §5.5][S32]

### The judge without an executable artifact

**New synthesis; the panel's effectiveness is a hypothesis**, adapted from
[S §3.2][S32]. Use a non-author's replay of the fixed scenarios, including a
failure and a challenge to the composition assumptions. Where coordination
could defeat the decision, use `choosing-design-checks-and-implementing-from-checked-models` to select a focused
probe; a model is optional and its correspondence remains an obligation.
The contract owner judges intention and approved trade-offs when those are in
question. Structural tripwires can defeat a claim, never certify it.

The judge receives the brief, candidates, contracts, comparison frame and
evidence, with the author's preferred ranking withheld on its first read. A
second model is a fallible critic, not ground truth; record its independence
limits. Preserve disagreement by claim and evidence rather than averaging it
away. If a disagreement can reverse either verdict and remains unresolved,
that verdict is undetermined. Human judgement is evidence about intention and
understanding, not a measurement of verification savings.

Use the available independent checks where their scope fits. If no non-author
judgement or suitable independent instrument is available for a consequential
claim, keep the design provisional and hand off that precise doubt. Do not
create an unlimited agent panel. Grove review scheduling and the leaf-wide
allowance remain owned by [Grove's review decision][review]; when review is
scheduled, the producer adds none beside it. Internal explorations can be
bundled into one coherent artifact for that review; none is labelled validated
merely because its author preferred it.

### Keep the evidence; distinguish improvement from an accepted trade-off

**New synthesis**, clarifying [S §5.2, steps 6–7][S5].

| Boundary result | Candidate disposition | What may continue |
|---|---|---|
| Both verdicts current and supported; campaign comparison complete; no selection disadvantage | Eligible as retained selection and incumbent after explicit choice among equal/incomparable rivals, with costs and scope attached | Next declared concern, or final-reference exit check |
| Behaviour supported; current dominance or known protected non-recovery | A changed choice or explicit fresh retention needs opportunity-loss acceptance; candidate verdicts remain baseline-relative | No incumbent or improvement exit while the disadvantage holds; adequacy exit or further funded work may remain possible; continuation from a dominated live state without selection remains open, including acceptance never sought or pending/declined |
| Behaviour supported; comparison incomplete | A changed selection or explicit fresh retention needs comparative-uncertainty acceptance in addition to any design trade-off acceptance | May apply within authority; carry gaps. No completed exit except the scoped bounded-comparison adequacy rule |
| Behaviour failed; or behaviour supported and improvement failed without an accepted trade-off | Reject the challenger; keep the retained selection subject to its current evidence. For live migration use the declared response relative to the operational base and actual exposure | A different candidate or reframing within the remaining bound |
| Behaviour supported; improvement failed or undetermined; decision owner accepts explicit trade-off | Record an authorised selection with no improvement credit; an incomplete comparison additionally needs uncertainty acceptance | Exit check against the actual declared goal only when comparison gaps are evidence-discharged or discharged for that adequacy claim; further work needs its own authority |
| Behaviour undetermined; or behaviour supported and improvement undetermined without an accepted trade-off | Keep as an exploratory alternative; do not change the retained selection | The named discriminating check or a precise handoff |
| Capture or current closing cannot fit | Boundary remains unclosed; no free disposition or current complete-exit claim | Only a separately authorised funded response or later reconciliation; no automatic handoff |
| Correction reveals a defective actual choice | Withdraw authority and dependent validation; preserve actual event and supported origin witnesses | Fund origin correction and affected current rejudgements; no automatic rollback |
| Observation eliminated an option but no better design exists | Keep the information and retained selection, refreshing affected evidence | Risk-led/set-based exploration within the bound |

Apply these rows together: behaviour support is mandatory, and no acceptance
substitutes for another. An incomplete record without uncertainty
acceptance permits no new selection or fresh retention even if both candidate verdicts support it.
Every changed selection and explicit fresh retention additionally needs supported
investment authority and its funded selection judgement; partial qualification
creates no exemption. Use the [event classification](#boundary-dispositions):
“keep” on rejected, exploratory or observation-only paths preserves the existing
record, not a fresh retention decision. A refused or declined proposal selects
neither itself nor its fallback. Record a separate authorised fallback choice
explicitly if one is made. The table's possible continuation always requires its
own authority and remaining funding. If a dominated design remains live,
no-selection continuation is unresolved even when no acceptance was requested;
the exploration/observation rows cannot supply that missing policy.

The **retained selection** is the last authorised design choice, including an
accepted trade-off or comparison-limited choice. It is the next iteration's
baseline and the fallback when a challenger fails. Its record carries current
support, limitations and acceptances; retention is not an assertion of support.
Initially the baseline is the starting design/reference, explicitly marked
unvalidated where necessary; naming it alone records no selection decision. No behaviour-supported fallback exists merely
because one is needed. Later contrary evidence can withhold further application
without erasing the artifact or authorising rollback.

The **incumbent** is the retained selection when both verdicts are current and
supported and the campaign's required comparison is complete, with no selection
disadvantage under the candidate-preference relation.
It is not a global optimum or a separate automatic fallback.
A former incumbent may remain historical evidence after a later limited choice;
it does not override that choice on rejection. Where rival trade-offs leave no
single best option, retain the eligible nondominated set and record the owner's
preference only when commitment is needed. Such a choice may be an incumbent
when both baseline-relative verdicts support it and no protected advantage remains
unrecovered; a baseline trade-off cannot.
Behaviour support alone does not establish improvement. If no candidate is
behaviour-supported, say so; the original design is merely the reference, not
a validated fallback.
Changed evidence or investment can invalidate incumbent status and require
rejudgement without silently changing the retained selection.

For a multi-step migration, the existing-system path distinguishes the
**operational base** (the latest actually kept live state, with current behaviour
support and authority recorded separately) from the design incumbent. Loss of
support does not restore an earlier base. The next step and recovery start from
that base plus actual in-flight exposure; unsupported state grants no authority
for a forward move or automatic rollback. Improvement is judged against the fixed **migration comparison
baseline**, the pre-migration incumbent or explicitly unvalidated reference,
using recurring rows and cumulative investment, not just the previous step.
Local deltas remain visible, but removal of the campaign's own scaffolding alone earns no improvement. Authorised frame changes
rejudge these references and surviving candidates; neither keeping a trade-off
nor promoting a new incumbent silently resets the migration baseline.

<a id="campaign-gaps"></a>
### Carry required gaps to the next boundary and exit

The campaign's existing artifact retains required gaps by stable identity,
including those recorded while choosing no change. An actual choice or fresh
retention needs its applicable acceptances; remembering owed work does not create
such a decision or need an acceptance;
the next iteration's declaration and every boundary recorder read them. Keep the
originating comparison frame, units/contracts and selection even when the current
baseline changes. A regroup over pre-S B/C remains that historical alternative,
not a newly invented inverse of S. Carry only the outstanding obligation and its
evidence links, not a fresh copy of the whole prior comparison.

A later iteration budgets resolving these gaps before discretionary generation.
For unassessed receipt-only debt, resolution may be the paid
[no-remaining-consequence disposition](#receipt-debt-disposition); an unperformed
check is still required work. Carried finite/regroup, delivery, challenge and receipt work schedules
assessment only; it does not attach or renew a choice role. Independently
pending nominations remain active until explicitly disposed of. A fully assessed carried
material rival remains a comparator under its own retirement rules; selecting it
needs promotion, paid recheck and current episode/iteration qualification.
Allocate fresh R/F/N within the campaign's remaining limits; re-entering a prior
challenger, including a continuously pending one, counts once in this iteration's
N before qualification, with no refund
to the old iteration. Current exact-source evidence may be reused without a new
F read; changed routes are new variants. Referencing an already assessed, unchanged
route as historical evidence does not re-register or reopen its completed family.
Qualifying it anew as a current choice does; then the catalogue’s required
delivery/family rules apply. Count actual rejudgements against the
same campaign attempt cap. The catalogue's capacity rule reserves R/F/N,
general work, judgement and the retained selection's final refresh together.
Resolve carried gaps before generating discretionary challengers. A discharged
gap's known dominating rival remains a required comparator for any proposed
successor, along with every other member of the
[material-rival set](#rival-materiality), including previously incomparable rivals. Reusing an
unchanged contract does not require repeated reads. Reserve all those pair
comparisons and closing judgements, including the retained fallback's refresh
after a failed successor, before generating the successor. If owed work cannot
fit or remains blocked, finish only independently funded required assessment
families and their due records; preserve the existing selection record with the named
limitation and stop this iteration; do not fund a new T instead. Continuing to
keep an
already authorised artifact is not a fresh selection or authority for new live
effects. No new acceptance erases the work priority or resets the campaign.

**Subject and premise.** A regroup gap concerns a possible alternative for the
original selected concern: its named shared obligation, units/contracts and
fixed scenario, under the originating frame. The separating proposal exposed
that obligation; its selection is not the premise. P chosen while S is unchosen
therefore retains S-triggered G until a listed disposition closes it. I/C/W gaps
likewise retain the original concern and target/delivery question. Required
work exposed by a rejected or deferred proposal remains owed. This is deliberate
search-history dependence: a campaign that never exposes S may have a smaller
declared comparison. Completeness is conditional on that bounded search, not an
equal-search guarantee. Always consider regroup, report unsearched scope and
challenge convenient omission; do not recursively search every possible rival.
This challenge is a qualitative review prompt, not a completeness test. The
method accepts the incentive to avoid exposing separations: an entirely
non-separating search can meet generation rules and owe no regroup. This limits
its ability to test the claimed benefit of decomposition for LLM development;
report the omission and unsearched scope rather than claiming equal search.

Only the following evidence-backed dispositions close a carried gap:

- For unassessed receipt-only debt, the narrow
  [no-remaining-consequence disposition](#receipt-debt-disposition), with its
  original obligation and conditional discharge retained. This exception does
  not close finite grouping/delivery work, challenges or assessed material rivals.
- Assess the owed route on a full contract in its originating frame, and explain
  what that comparison means for the current selection. A changed operational
  base may require a separately registered current delivery; show historical
  opportunity and present feasibility separately, without charging a sunk cost
  to the historical rival. The original comparison may be resolved without
  applying that rival. Historical estimates use the origin's decision point,
  excluding later sunk work and labelled as reconstructed evidence; they cannot
  authorise work now. Current investment always includes actual campaign spend.
- The judge establishes from the original contracts/scenarios that the shared
  obligation could not be affected by the nominated route, or establishes an
  identity duplicate. This corrects the original obligation with evidence;
  merely leaving S unchosen, renaming units, narrowing inquiry or exhausting
  budget is not irrelevance.
- An authorised goal/frame change removes that concern or its material scenario.
  Mark the obligation **retired under revised frame**, not assessed in the old
  one. Preserve the old frame's incomplete outcome, authority, reason and changed
  promise/scenario. Rejudge the revised reference and survivors. Only a revised-
  frame exit can be met; never report retrospective fulfilment, even if the goal's
  wording did not change. An inquiry filter alone is not such a frame revision.

**Historical assessment and clearance.** For work owed to selection decision d,
if G-origin strictly dominates d's originating selection S under [candidate preference](#candidate-preference),
assessment closes the missing comparison and records a selection disadvantage;
it does not turn a known result back into a gap. If P was actually selected while
S merely triggered G, compare G with P: dominance of unchosen S alone penalises
no retained selection. G-origin's eligibility and recurring evidence retain
their origin frame; G-now's delivery feasibility is a separate question. Qualify
and judge a separately registered present route before switching. An unaffordable
G-now cannot authorise a switch and cannot erase G-origin's disadvantage witness.
The same opportunity-loss acceptance and exit consequences apply as for a rival
assessed in the original iteration. An initially incomparable G/S pair with an
explicit preference creates no disadvantage; a later crossing must also recover
any protected rows already established. Uncertain material evidence remains a gap.

At every changed selection, the judge checks the proposed successor against
each member of the material-rival set, including carried dominance
witnesses, as well as the iteration's ordinary
required comparisons. Thus T must face G even if G's original gap is closed.
Use the original recurring rows/contracts and G-origin's evidenced eligibility;
T's behaviour and investment authority use its current full contract and actual
cumulative spend. T need not reconstruct a fictional path from the old base:
this checks whether T still sacrifices the known recurring opportunity, not
whether T could have been built then. Apply the common evidence standard and
check the witness's protected rows as well as the full current pair relation.
A mapping across representations must
preserve those rows; missing or stale evidence is a material comparison gap. Judge
T against its local baseline and the fixed reference where an exit is claimed.
Reusing G's exact, unchanged evidence creates no new variant, full read or G
judgement; T's funded submission includes the pair comparisons. New G evidence
or a proposed G-now application follows ordinary registration/read/attempt rules.

A witness stops blocking the **current** selection only when the judge records:

- Supported recovery: the selected successor is evidenced no worse than G on
  **every protected row** under the common standard, and G does not newly
  dominate it on the full recurring vector. Equality with G or successor
  dominance suffices with complete evidence. An affordable G-now with the same
  recurring contract can supply recovery. A crossing is sufficient only if all
  protected rows are recovered, the remaining rows are fully evidenced, and the
  owner records an explicit owner preference. A partial recovery or gain solely on
  an unprotected row is insufficient. Use the [ranged recovery rule](#ranged-recovery):
  overlap alone leaves a gap unless joint evidence establishes no-worse or a
  remaining loss. Fully evidenced intrinsic unorderedness is known non-recovery,
  not missing facts. Neither outcome is cleared by ordinary owner preference.
- Admitted original-frame correction, refinement or surviving-item
  reclassification under the [origin lifecycle](decomposition-origin-evidence.md#admission)
  defeats the origin witness's eligibility or dominance, or revises its
  advantaged rows/thresholds. Recompute the witness and
  the current pair; any surviving protected advantage or new dominance still
  blocks, and any missing material evidence remains a gap. A changed current
  design is not a correction to the origin facts.
- An authorised frame revision removes or changes the material promise/row.
  Retire only the affected old-frame claim, preserve its disadvantage and exit
  outcome, and rejudge the revised reference and survivors. Unchanged protected
  rows remain binding; report only a revised-frame result.

Clear each witness separately. A current full-vector crossing does not rescind an
established row-level loss. After a decision retaining lower-better
S=(caller 3, upkeep 2) with assessed eligible G=(1,2), a successor U=(3,1)
improves on S but leaves G's caller advantage unrecovered. Owner
preference for U cannot clear it; opportunity-loss acceptance still carries the
incumbent/improvement-exit blocker. By contrast a G/S crossing established from
the outset creates no dominance witness. This deliberate history dependence
protects the union of witnessed advantages, with the unattainable-ideal and
optional-assessment and boundary-placement costs in the [witness policy](#witness-policy).
Do not assume an unbuilt G inherits U's upkeep gain; combining their improvements
is a new candidate with its own evidence and accounting.

Acceptance alone, an attempted or rejected T, a supported gain over S, advancing
the baseline, or higher current switch cost clears nothing. A successful T can
clear the current blocker without rewriting the historical S decision. Keep
the witness evidence in the campaign record so a later selection cannot restore
the lost advantage unnoticed; current clearance is not rival retirement. Check
applicability under the materiality rule at each selection. These finite witnesses do
not recursively nominate new rivals or override R/F/N, attempts or required-work
priority. If T's owed comparison cannot fit, no new incumbent or improvement exit
is supported; an incomplete choice follows the usual acceptance and exit rules.

Acceptance alone, another supported local gain, or a new iteration never
evidence-discharges a gap. At each boundary report current-iteration completeness
**and** outstanding campaign gaps. Full campaign comparison is complete only
when both are clear. A changed campaign cannot report **exit met** with ordinary
accepted gaps or unresolved material challenges. The sole exception is
[claim-relative bounded-comparison adequacy](#adequacy-uncertainty): report full
comparison incomplete and adequacy comparison complete with accepted bounded
comparison uncertainty, together. Otherwise a comparison gap at the bound reports
**unmet — comparison incomplete**, alongside candidate verdicts and the retained
selection with its support limits.
Other unknown exit evidence remains undetermined; a known unmet condition wins.
Report the declared goal fact independently as supported, failed or undetermined,
with its evidence. A supported goal fact and an unmet campaign exit due to
comparison gaps are compatible; the aggregate exit must not overwrite that fact.
A new owner-approved goal/frame can retire a gap as above, but must report both
the changed goal **and any changed frame**, alongside the old outcome.

For an improvement exit, require no selection disadvantage and judge the final selection against the fixed campaign
reference as well as any useful local delta; this spends an attempt unless the
same current judgement already covers that reference and the closing investment
snapshot. Required discharge work can stale it even when no code changed.
No final attempt left
means the required exit evidence is missing. For an adequacy-only exit,
improvement may be failed or undetermined with a declared trade-off, but
behaviour and the adequacy comparison still need support: either full required
comparison is complete or every remaining gap passes the scoped adequacy rule.
A known selection disadvantage additionally needs explicit opportunity-loss acceptance, without
incumbent or improvement credit. The initial
no-change-needed exit remains the explicit exception before any changed selection.

**Interface to continuation and safe-response policy.** Pass the proposed and
retained identities separately, actual operational base/exposure, behaviour
verdict and local/fixed-reference improvement verdicts (each with its reference,
freshness and spend snapshot), goal fact, material-rival set, protected-row union
and witness decisions, known non-recovery (including intrinsic unorderedness),
uncertain comparison gaps, full completeness and any claim-relative adequacy
dispositions (including envelope, dependency check and invalidators),
deferred-lead assessment timing, and acceptance decisions (including partial,
pending, declined and never-sought). Keep ordinary completion fundability and
adequacy-disposition fundability distinct; missing acceptance grants no discharge.
Pass completion fundability and its evidence before acceptance, the remaining
dimensional/iteration/attempt/R/F/N bounds, and unallocated headroom separately
from funded remaining work (including fallback) to the boundary owner.
An unknown does not become a loss, and acceptance
does not become recovery. This evidence policy determines the comparison blockers;
it does not settle whether declining acceptance permits successor work or the
pending-owner exit/status. The frozen core permits no discretionary continuation
on that unsupported basis; further policy is a trial hypothesis. Likewise pass actual dimensional spend, remaining response cost
and authority to the safe-response policy; this design grants no exception to a
ceiling already exceeded in that dimension.

**Trade-off of this design.** Separate completeness preserves the meaning of
baseline-relative improvement but adds an explicit consumer at choice and exit.
Making gaps candidate verdict failures instead confuses unrelated claims; making
them mere notes loses them after promotion. A finite nominated regroup scope
costs global search coverage. Exhaustive partitions or recursively following
every contrast would exceed a declared work bound. The scope and deferred leads
stay visible so review and trials can challenge this choice.

## Progress, size and stopping

**Sourced recommendation** to measure the next change or check; **new
synthesis** for the following decision policy. [S §5.4; DI §11–12][DI11]

Record the scope of the units, interfaces, assumptions and state needed for the
same change/check before and after. Separate observed execution cost, predicted
footprint and subjective burden. Report size and component count beside
structural measurements so a denominator change cannot impersonate a gain.
An independent build or proof is useful only if its substituted environment
still satisfies the real composition's obligations. Verification claims retain
the same properties and bounds; explanation claims retain the same reasoning.

**Split** when a decision has a coherent owner and a useful independent axis of
change/check, the interface hides more reasoning than it exports, and the
composition can discharge its assumptions. **Stop splitting or regroup** when
callers inherit the invariant, interfaces approach the complexity they hide,
parts synchronise on nearly every action, or a normal change requires reading
and editing them together. Co-change, common release or common security scope
suggest regrouping; they do not prove it. Revisit representation, invariants or
coordination before accepting a merely finer partition. [S §5.4][S5]

**Agent premise audit.** Human-era advice assumes a designer can supply omitted
context and judge a useful unit. Smaller units helping agents is **not established**;
unguided finer decomposition has documented counterevidence, and more components
because generation is cheap is **unsupported**. Decomposition carrying information
agents lack is a **hypothesis**. Apply the split/regroup criteria to knowledge and
obligations in the fixed scenarios, not to a preferred unit size. [S §4.1, P2,
P5, P7, P10][S4]

Track the largest **observed** coupled cluster for the chosen scenarios and
the obligations forming its joint extent. Do not define a cluster as already
optimal or infer a universal cost law from its size. A call-graph cycle can
locate a candidate cluster; a graph alone cannot show that its contracts permit
separate reasoning. The predictive value of design-time joint extent remains a
**hypothesis**. [S §5.1, §5.4][S5]

Declare relevant tripwires up front: more units with more caller knowledge,
singleton forwarding chains, shifted shared state, new cycles, greater per-unit
overhead or repeated reversal. A tripwire triggers inspection and may defeat
the improvement claim; an explained intentional dependency may stand. Zero
tripwires is not success. [DI §11][DI11]

**Three-part stop:** test the declared exit on the supported design; enforce
the predeclared bound; report honestly if the bound arrives first. At a plateau
or a return to an earlier ownership/representation arrangement, change the
question, evidence or mechanism within the remaining bound, or escalate. Do not
call the plateau an optimum. Repeating an option requires new evidence and its
recorded reopen condition. Do not reset the cap by changing modes or creating
another label for the same campaign. [DI §12][DI11]

Every candidate submitted to boundary judgement consumes one judgement attempt,
including failed or abandoned submissions, correction rejudgements and retained-
selection rechecks after a frame revision. Exploratory observations stay within the declared
per-iteration spend; they cannot be used as uncounted promotion judgements.
At either numeric bound, record unmet work without growing continuation leaves
elsewhere. Only an explicit campaign-owner decision can authorise further work,
carrying forward spend and stating the changed bound and reason.

At termination record: the declared goal fact (supported, failed or undetermined)
and its evidence; campaign exit (met, unmet or undetermined) and each preventing
condition, including comparison gaps; retained selection and current incumbent
or its absence; spent iterations and failed/abandoned attempts; retained costs;
remaining obligations; and the next decision's specific doubt. The exit may
hold on the last permitted iteration. Passing tests, empty review, activity
counts and the author's satisfaction cannot substitute for it.

### Grove and standalone execution

**New synthesis**, applying [pass-series][passes] and
[iteration-reuses-the-existing-species][species]. In Grove, a campaign that
declares repetition uses a pass series; one iteration is one pass. The series
brief carries the step kinds, exit, numeric pass cap and stop-at-cap action.
An iteration may occupy a leaf or several step leaves. The method does not add
a kind, driver state, status file, or a second scheduler.

Use Grove's existing correction-run and review procedures by reference; do not
charge a correction run as a new declared pass or bypass its separate bound.
A correction repairs the same increment; each corrected candidate's rejudgement
spends the mandatory total judgement-attempt limit. A new concern is another
iteration/pass. Both also spend any cost/disruption budget. The pass's last step
makes the continuation decision.
At the cap, follow the pass-series escalation record and ordinary retirement;
retired work does not imply the campaign's design goal was met.

The series brief names the verdict recorder within its declared step sequence,
after any scheduled review whose evidence the verdict needs. For design-only
work, declare a closing `design` step to assemble the evidence and record the
verdicts; when findings require `integrate-review-design`, that integration can
serve as the closing recorder instead. Cut steps lazily under Grove's existing
rules. The closing step does not silently revise a candidate and reuse its old
review: substantive changes require the ordinary review route within the bounds.
The initial producer records the adequacy check, grounded in independent evidence;
if that needs a scheduled review it remains provisional until that review lands.
For a reviewed design, `review-design` still produces findings only. The final
`design` or `integrate-review-design` step records the two verdicts from those
findings and the declared instruments/non-author evidence, identifying each
judge and its scope. No-findings alone supports neither verdict. Integration may
reject a reversing finding with cited contrary evidence or a reproducible check;
an assertion of noise or an accepted preference cannot resolve a factual dispute.
Unresolved reversing evidence keeps the relevant verdict undetermined. A changed
candidate needs evidence covering the change; an earlier review is not a blank
cheque. Internal explorations are bundled until that boundary, not promoted as
separately validated iterations that bypass the leaf-wide review allowance.

Outside Grove, put the same declarations and evidence in the existing design
document and use ordinary version history. No `.grove` tree is required to apply
the method. Artifacts describe decisions and evidence; they do not duplicate
task lifecycle. The executable tool never decides whether the design improved.

## Starting from a brief

**New synthesis** adopting [S §5.5][S5]. Classify the brief's promises as
required outcome, external compatibility, incidental design choice or proposed
revision. Mark ambiguities and their authority. Freeze the initial comparison
scenarios and judging frame, then draw the smallest candidate that can explain
a complete normal and failing path: responsibilities, state owners, contracts
and composition. Record absent decisions explicitly. This is a hypothesis to
inspect, not a boundary settlement.

Before claiming the brief campaign's exit, compare this candidate with at least
one materially different challenger (or stop unmet with evidence that none is
feasible), and obtain the declared non-author scenario challenge and judgement.
Author-supplied scenarios remain labelled as such even after challenge. The
pre-existing-design adequacy exit does not bypass this floor.

Use problem-side views of control, shared phenomena, data creation/use and
coordination. Do not invent history, runtime traces or code dependencies.
Logical boundaries may be proposed while deployment remains open. Reach an
executable skeleton or focused model when it answers the next consequential
question; design support alone cannot close a claim about implemented behaviour.
If the brief forces coupling, demonstrate the requirement interaction and
propose a requirement move separately. Without approval, compare only designs
that preserve the promise.

<a id="interfaces"></a>
## Interfaces filled by the supporting designs

These are **new synthesis** from [S §5–8][S5]. They fix the loop's needs while
leaving each supporting design responsible for its detailed procedure. Each
returns explicit unknowns and evidence limits, not fabricated defaults.

### Existing-system interface

The [existing-system path](decomposition-existing-system.md) fills this interface
with discovery, preservation evidence and migration mechanics. It supplies the
loop's evidence and leaves comparison, verdicts and bounds here.

**Condition:** an existing implementation, persistent state or current consumers
constrain the candidate. **Input:** goal, selected concern, candidate contracts,
design freedom, observed implementation and available evidence. **Output:**

- Required/current-accidental/known-defective/unknown behaviour classifications
  with authority; the system contract, not only declared signatures.
- Observation surface, protected reference, equivalence relation, approved
  exceptions and uncovered region, linked to the preservation ledger.
- Target and migration designs kept distinct; inputs for the loop's comparison of
  incremental change, bounded component replacement and whole-system replacement,
  including each replacement unit's oracle reach, state, consumers and coupling,
  with mechanism, cutover batch and forced order in each candidate's identity.
- Useful intermediate states, transition obligations, safe recovery or forward
  repair, retirement owner and remaining temporary machinery.
- Separate costs for discovery, production, equivalence, transition,
  review/coordination and upkeep. Carry
  both cheaper-code and cheaper-equivalence assumptions explicitly when used.

Call this interface before declaration for behaviour and scope; during generation
for candidate-specific evidence; before application for transition safety; and at
judgement for observed preservation and remaining transition obligations. It
supplies evidence; the loop owns replacement-versus-modification comparison.
The loop judges the target design and each kept migration increment explicitly:
target support does not certify an intermediate state. A kept intermediate state
is a candidate at a declared iteration boundary and spends the campaign's bounds;
several internal edits can form one increment, but a separately judged stopping
state cannot disappear from the accounting. Every live-exposed composition also
needs the path's full stopping-state record and advance exposure/recovery
evidence. Stopping inside an increment requires both verdicts to keep that state,
or the declared safe response if it cannot be judged or supported. Bundling and
budget exhaustion do not waive these obligations.

An unavailable oracle or unresolved consumer prevents an unqualified
preservation claim; the path returns the next discovery question. It owns the
transition design and extends `simplifying-a-repository-while-preserving-its-contracts`'s preservation ledger with the
observation surface, protected reference, equivalence, approved exceptions and
uncovered region. Those extensions are this reference's responsibility, not
fields the existing ledger already supplies. When invoking `simplifying-a-repository-while-preserving-its-contracts`
for cleanup, keep its separate ledger/change for compatibility work. An approved
behaviour change can belong to the same campaign without being hidden in that
cleanup change. Detailed discovery and migration mechanics belong to that
supporting specification.
[S §6][S6]

### Design-view interface

The [design-view contract](decomposition-views.md) fills this interface with
conditional views, obligation correspondence, comparable frames and evidence
checks. It supplies the loop's evidence without adding a verdict procedure.

**Condition:** select, compare or explain relationships, or check scoped
ordering, delivery, knowledge, concurrent-writer or partial-failure assumptions,
even without an extra diagram. **Input:** question, abstraction level, scenarios, candidate identities,
contracts and available evidence. **Output:** comparable views in one frame;
labelled relations, ownership and obligations; source/derivation and freshness;
omissions and unresolved decisions; ties to contract/model claims; and a check
that the view states the intended composition, including failure.

The view procedure owns decomposition-specific comparable frames, obligation
overlays, drift and scenario replay. It references `grove-design` for the generic
question-to-notation choice and meaning checks. Outside Grove, the design
pack's non-kind `discussing-designs-with-diagrams` skill is the entry to that guide,
read in place without the design kind's skill or bootstrap ([guide entry][guide-entry]);
where it is not installed, the view reference's textual contract suffices
outside a Grove campaign.
`grove-design` also retains browser
presentation, stable discussion links and artifact rules. The view design adds
only checks specific to decomposition comparisons and cannot promote a candidate.
Fewer diagrams earn no improvement credit if they omit necessary reasoning.
[S §7][S7]

<a id="catalogue-interface"></a>
### Catalogue selection interface

The [catalogue contract](decomposition-catalogue.md) fills this interface with
the schema, vocabulary, selection procedure, admission and refinement rules.
The process decision owner owns its persistent comparison record. The catalogue
defines the common accounting for every proposal and access route; it returns
updates to that record, never a fresh per-call shortlist. Accounting uses
sequential lookups. Required-comparison completeness and carried campaign gaps
are separate from the candidate verdicts; no effectiveness claim follows from
these bounds. The receipt iteration lifecycle incorporates k109/k110; the
conservative-closing and priced-discharge revision incorporates k106/k111,
including its accepted ordering and marker-sizing costs.

**Condition:** a selected entanglement or omission needs possible moves.
**Input:** instance with trace, goal, constraint classes, candidate boundary,
available judge and evidence, prior attempts and the whole comparison record:
frame/scope revision, baseline, registered variants and statuses, N reservations
and owed work, per-tag fit/cache dependencies, ordered kinds and routing
answers/cursors, initial/spent/remaining R/F/N, general spending limits,
judgement attempts and requirement-change authority. Independently proposed
and hybrid options are already registered here before their qualification.
**Output:**

- A restatement in the catalogue's entanglement vocabulary, or an explicit
  unmapped case; no obligation to force one category.
- The same bounded comparison of all registered mechanism-plus-delivery variants,
  with their dispositions and unchanged identities; eligible choices have full
  entries and any local alternative/delivery contracts read: preconditions, mechanism,
  resulting contracts and obligation movement, costs, contraindications,
  contrasting case, evidence and trial status.
- Observed routing answers with evidence, card/row cursors, batches and full
  reads, both allowances spent/remaining, and unread or route-excluded scope;
  returning to lookup within an iteration does not reset R, F or lifetime N.
- Applicable moves, rejected moves with reasons/reopen conditions, enabling
  work where preconditions fail, the unchanged baseline, current-unit regroup
  and replacement dispositions, reserved/unfilled capacity and explicit
  capacity-incomplete or unresolved counter-moves. Rejected/deferred identities
  remain counted in N; a scope revision is uniform and refunds no allowance.
- A move-specific check and safe inverse/recovery considerations, with unknowns
  passed back to the loop rather than hidden by a pattern name.

Unresolved owed alternatives feed comparison completeness, the choice rule and
the campaign gap/exit rule above; they do not by themselves change candidate
verdicts and cannot vanish into an output note. A cached entry may serve several tags
without rereading, but each tag/case has its own fit verdict. The catalogue
owns the procedure and navigation; the loop owns framing, record state, choice,
application and acceptance. Catalogue priority is conditional fit and evidence,
not a universally preferred pattern. An unmatched case may use a documented
new synthesis without pretending it is an established entry. Application
evidence returns to catalogue refinement with case, outcome, counterevidence
and scope. Record entry identity, substantive revision, immutable source locator
and a portable feedback note in the
campaign artifact. A campaign in another repository hands that note to its owner
for authorised submission to the catalogue maintainer; absent that route, keep
it local and mark it not submitted. Application never grants publishing authority
or edits this corpus automatically. One success does not make an entry validated
generally. The schema design owns term classes, fields, admission and refinement
mechanics.
[S §8.1; DI §8.5][S8]

Schema and navigation must fit the corpus's one-level-deep references convention:
use a flat set of directly addressable entries and bounded navigation resources.
The fixed index does not load the separate complete resource listing. Other skills
invoke `decomposition-design` by name and supply the entry identity for lookup;
they do not maintain cross-skill file paths. Direct documentation navigation
within the catalogue remains available.

## Skill ownership and alternatives

**New synthesis**, from [DI §15][DI15] and the existing corpus's division of
responsibilities. Add one model-invoked **`decomposition-design`** skill to
Linkuistics. It applies when creating or iterating a decomposition, or when
entanglement prevents a requested change or separate check. Use `designing-code-structure-and-interfaces`
directly when the requested boundary/change is already selected and its local
workflow can settle the task without choosing a succession of entanglements or
coordinating a campaign's target and migration designs. Size alone is not the
trigger. If local work exposes that broader choice, hand it to this method.

| Owner | Responsibility |
|---|---|
| `decomposition-design` | Campaign declaration, target selection, material alternatives, comparison, two verdicts, comparison completeness, carried gaps and design-level stopping |
| Its existing-system reference | Discovery, preservation-evidence extensions and transition path; inputs to the loop's replacement comparison |
| Its view reference | Decomposition comparison frames, obligation overlays, drift and replay; references generic notation/meaning guidance |
| Its catalogue references | Selection procedure, entries, evidence, status and refinement |
| `designing-code-structure-and-interfaces` | Local six-step workflow, including alternatives, challenge and task stopping; interface depth, ownership, caller burden, real paths and seams |
| `choosing-design-checks-and-implementing-from-checked-models` | Whether and how a formal or other discriminating probe earns its cost |
| `simplifying-a-repository-while-preserving-its-contracts` | Preservation ledger and contract-preserving cleanup mechanics |
| `grove-design` | Generic question/notation selection and meaning checks; design-session artifacts and visual discussion |
| Grove pass series and review procedures | Session scheduling, repetition bounds, fresh review and lifecycle |
| `grove-planning` | Independently useful working increments and task decomposition from the design |

The main skill stays short and names conditions that load these references;
it does not copy their procedures. The catalogue can be navigated directly as
documentation without a separate invocation. Integration should route existing
skills to this owner when a redesign campaign is needed, retaining their local
scope. In particular, “smallest coherent change” includes a justified bounded
replacement; it is not an incremental-only policy.

No local workflow moves out of `designing-code-structure-and-interfaces`: within a campaign, its local
alternatives and checks feed the campaign frame, whose owner alone decides
continuation. No generic notation procedure moves out of `grove-design`.
`simplifying-a-repository-while-preserving-its-contracts` retains cleanup and its ledger; the new reference owns the
additional preservation evidence and broader transition design. Corpus integration
must add these routing conditions and references, rather than duplicate the
existing procedures or silently broaden cleanup to authorised behaviour change.

Rejected alternatives and reopen conditions:

- **Several new skills for loop, migration, views and catalogue.** Their present
  invocation requires the same scenario and obligation frame, so separate
  triggers invite conflicting loops. Reopen if trials show an independently
  useful invocation with its own inputs and output, routinely needed without
  a campaign, that references cannot serve.
- **Put the loop into `designing-code-structure-and-interfaces`.** That makes every local boundary check
  pay for campaign control and buries next-target selection in per-step advice.
  Reopen if real use cannot distinguish the two triggers or repeatedly loads
  both without needing their separation.
- **Make this a Grove-only procedure.** That ties design reasoning to a task
  scheduler and loses use outside Grove. Reopen only if the method turns out to
  depend on a Grove-specific capability that plain artifacts cannot supply.

These reversible decisions need no separate ADR. Authoring and corpus
integration are subsequent work, not accomplished by this spec.

## Records and the agent lens

**New synthesis**, from [S §5.2, §5.6][S5]. Write evidence as it settles. One
iteration's existing design/task record carries its baseline and boundary;
scenario; selected concern and selection reason; alternatives and changed
contracts; observations; both verdicts and their judges; obligation accounting;
candidate disposition; spend and failed attempts; and continue/reframe/stop
reason with the next doubt. Identify retained selection, current incumbent (if
any), fixed reference and operational base separately. Include the closing spend
snapshot, remaining-work allocation, hard-limit authority, material-rival set,
row evidence kinds/validity and joint dependencies, pairwise preference,
witness decision identities, selected subjects, originating comparison obligations,
assessment timing, protected rows and
selection-disadvantage witnesses/clearance/retirement. Include required-comparison completeness, the closed scope,
searched/unsearched groupings, deferred leads with assessment timing/reasons,
cumulative investment and carried
gap identities with their dispositions. For adequacy-only discharge also retain
the supported consequence envelope, joint acceptance and dependency check,
claim/subject revision, independent losses, both completeness results, remaining
evidence debt, invalidators and separate disposition/completion funding.
Link item-level provenance, origin mappings and dependency changes to each
reclassification. For later receipts record acceptance coverage, affected
current support versus the last attested cutoff, and classification/refresh
funding separately; changed evidence does not rewrite actual decision identities.
Include registration purpose, active choice
roles and their boundary dispositions, attachment/detachment episodes, assessment
versus episode/iteration choice completion, named assessment dependencies,
original receipt/debt order, conditional discharge and
reopen checks. Link stable evidence instead of copying it.
Include each applied catalogue entry's identity/revision (or unmatched synthesis),
preconditions, outcome, counterevidence, scope and feedback disposition. Record
judgement attempts as well as iterations, including corrections and frame changes.

At a funded boundary, the judge checks the record against these obligations.
The [capture contract](#receipt-capture) owns the explicit unclosed outcome when
recording or current judgement cannot fit; no completeness claim follows. A
mechanical presence/link check is useful if available; it cannot establish the
truth of an entry. This deliberately narrows the synthesis's suggestion of a
mandatory mechanical field check: freeform records remain valid and tool
absence does not certify them or block the method. No session log or parallel
status artifact is introduced. Durable decisions and limitations survive in
the design; VCS holds superseded alternatives and experiments.

| Step | Human-era premise | Agent adaptation and evidence standing |
|---|---|---|
| Declare | Tacit intent and scenario knowledge are available | Supply authority, input and scenario provenance explicitly; better agent outcomes are a hypothesis |
| Select | Experienced designers know which dependencies matter | Agents can triage locators but select cosmetic moves; goal-ranked selection is new synthesis from documented task evidence |
| Generate | Alternatives cost scarce designer time | Generation is cheap but duplicates remain; obligation-level difference is a hypothesis for countering observed sameness |
| Compare | Designers can judge unfamiliar trade-offs | Model ranking has self-preference/position bias; preserve alternatives and withhold preference from the first independent read; effectiveness here is a hypothesis |
| Apply | Coding cost favours incremental change | Named moves are performed better than unconstrained restructuring in the surveyed tasks; bounded replacement production has conditional support, while cheaper phased transition is a hypothesis and cheaper stateful cutover is unsupported |
| Judge | A critic and an experienced human supply reliable correction | Agent self-review and human anchoring have documented limits; complementary scoped checks are a hypothesis, not an oracle |
| Record | People remember earlier context imperfectly | Session resets lose context; contemporaneous plain-text evidence has corpus support, automated record-quality assurance does not |
| Stop | Fatigue and budget eventually stop exploration | Agents need explicit finite control; capped task evidence supports boundedness, not a particular cap for design |

The human's central claim is that LLM-assisted development benefits more from
small modules and a high degree of decomposition than traditional development.
That benefit claim remains graded in parts, not established as a whole; it is
not a claim about a model's preferences. Rewrite economics likewise depend on
the replacement unit, oracle, state and consumers. Trials must test whether the
method lowers reasoning and checking burden without transferring it to
composition. [S §4, §5.6][S4]

## Validation seams and limits

The charter already requires sourced guidance, worked examples and expert
review, comparative trials from briefs and existing systems, and human review.
This spec defines the method's internal checks; it does not define the trials'
rubric, weights, scenarios, cases or baseline protocol. Those belong to the
independent evaluation design.

Before authoring consumes this design, adversarial review can replay these
contract cases against the process and its records:

- Use the same G-first batch in the last of two attempts: a paid empty prefix
  and a paid admitted G prefix both close no selection within the predeclared
  complete marker. Neither selects or hides known debt. Admission-gap, optional
  H and checked-duplicate controls exercise different evidence outputs. An absent
  arm, insufficient processed-prefix extent, changed estimate or no record funds
  can still leave that boundary unclosed.
- Fix a closing U choice rejecting P/S after their continuous qualification.
  Pay the named H or X discharge against projected {U}; publish it with the
  disposition. Compare earlier rejection, S still pending, actual-origin debt,
  independent obligations and a failed/unpublished choice. The conservative
  fallback retains its own roles/debt. No retroactive U qualification or reuse
  of purpose-bound re-entry funds.
- Complete independently assessed pending R=(1,2) after K=(0,3) admission.
  The original D=7 campaign cannot pay discharge; a prospectively D=8 variant
  funds a substantive no-selection close with that check. Neither creates a new
  origin, qualifies R or grants continued-work authority.
- Withdraw P after H admission: keep debt until a separately paid check can
  discharge its sole consequence. Contrast an actual P or U origin carrying H,
  a finite H obligation, an assessed H comparator and unknown campaign extent;
  each prevents the narrow discharge. Late H after P detachment uses active
  subjects; dominance alone does not detach P.
- Attach P early, complete it or leave it unfinished, and then withdraw/re-enter:
  neither old attachment nor completion qualifies the new episode. Contrast
  continuously active completed P with genuinely post-completion H.
- Register carried G solely for required assessment, then receive K=(0,3) that
  might dominate incomplete G=(1,?) but cannot dominate active S=(3,2).
  Contrast K=(0,1) before/after G completion, explicit G promotion and a
  relevant unknown-scope remainder. Assess only the named origin claim when K
  is supported independent debt; never label the campaign complete.
- Carry a withdrawn finite regroup R and a separately pending R across the same
  boundary. R-only K is optional in the first and owed in the second. Missing
  purpose cannot erase the pending role or authorise a choice.
- Leave qualified S pending when U is retained; supply Y before iteration-2 work.
  Both completions expire; S needs new N, U as unchanged baseline does not.
  Neither can make a new choice before paid recheck and full-family funding.
  Keep G-origin caller protection and its later material-comparator role distinct.
- Supersede or discover a defective S selection: current receipt scope changes,
  while omitted earlier receipts, owed origin comparisons, protected claims and
  live-state counterevidence retain their separate obligations. No rollback,
  resumed-work authority or witness erasure follows.

- A pre-existing baseline already meets the declared exit and behaviour checks:
  stop without redesign, with adequacy supported and no improvement claimed.
- A renamed split with unchanged caller obligations fails material difference.
- A split that makes every caller maintain a cross-owner invariant cannot earn
  improvement merely by shrinking its modules.
- An experiment refutes a candidate but settles the blocking uncertainty:
  retain the evidence and retained selection without crediting a better design.
- A brief-stage candidate passes scenario replay but has an unresolved failure
  assumption: its relevant verdict remains undetermined.
- A new requirement makes an old candidate look simpler: compare under a revised
  frame and record approval, without claiming preservation of the old contract.
- Moving ownership to an external party records the new dependency and checks
  its contract; omission of that burden defeats promotion.
- A latest candidate fails at the cap: keep the retained selection with current support/limits,
  state the unmet exit and owed checks, and create no disguised extra iteration.
- A candidate omits a required failure case checked for the retained selection: behaviour
  is undetermined despite a locally green replay; it cannot be promoted.
- A split improves one fixed scenario and worsens two others: improvement fails;
  a named owner may choose the explicit trade-off, without improvement credit.
- A first brief-stage candidate appears adequate on author-supplied scenarios:
  it still needs a material challenger and non-author challenge/judgement.
- An existing baseline lacks evidence: a bounded check or undetermined handoff
  precedes redesign; the diagram's missing-evidence branch must agree.
- A correction rejudges a candidate in the same pass: the pass count stays put,
  but the total judgement-attempt spend increases; at its limit, stop.
- An approved requirement revision triggers retained-selection and candidate rechecks:
  each spends the existing attempt budget; approval does not reset either cap.
- Integration calls a reversing review finding noise without contrary evidence:
  the relevant verdict stays undetermined; an empty review also proves nothing.
- A target is supported but a kept migration state lacks recovery evidence:
  target support cannot authorise the transition or waive its judged boundary.
- A campaign applies an entry in another repo: its revision and result remain in
  the local artifact until authorised feedback reaches the catalogue maintainer.
- Lookup resumes after an independent proposal: the same R/F/N record and
  registered set apply; rejection or deferral cannot free another N place.
- Distinct I/C/W plus an owed regroup do not fit: return capacity-incomplete
  and preserve the required routes, rather than choosing a delivery off-frame.
- An unforeseen shortfall leaves an owed counter unread after a funded start:
  both candidate verdicts may be supported, but the record is incomplete.
  Selection needs comparative-uncertainty acceptance; the carried gap prevents
  a completed exit and must resolve before a discretionary follow-on is generated.
- Affordable nonzero transition with a recurring gain can support improvement;
  an exceeded investment ceiling or retained recurring worsening cannot.
- Choosing P with S’s G unread, or G-C with S-W unread, preserves incomplete
  comparison without corrupting P’s or G-C’s baseline-relative verdicts.
- Rejecting G whose contrast names H closes G alone; H is a deferred lead unless
  owed by the closed set or material evidence challenges that set.
- A known F, general-work or attempt shortfall blocks family qualification;
  a new shortfall after funded qualification may leave an accepted limited choice.
- Required G work stales S's investment verdict; no spare refresh attempt means
  no current improvement claim. A discovered overrun cannot be accepted away.
- G dominates S now or historically but a present switch exceeds the ceiling: close the gap,
  retain safe S only with explicit trade-off authority and report an unmet
  improvement exit. Neither the historical cost nor a former incumbent authorises rollback.
- Equal or fully evidenced incomparable rivals without an unrecovered protected
  advantage can be chosen with explicit owner preference; only the candidate's own baseline comparison decides its improvement
  verdict. A choice-relevant unknown remains an incomplete comparison.
- A later T improves on S but remains dominated by G: its supported local gain
  does not clear the disadvantage. Matching G can clear G's witness, but not
  necessarily another rival's; a crossing also needs
  recovery of every protected row. Orthogonal gains, rejected T, unaffordable
  G-now and acceptance alone cannot.
- Mixed evidence kinds meet the same row standard or leave a named gap. Stale
  dependent evidence suspends current support without erasing history or another
  independent witness; correction differs from a changed design or frame.
- Previously incomparable rivals remain funded comparators; a cleared current
  witness is checked again if the old design is restored. An unfunded set stops
  work, not evidence retention.
- Two witnesses can demand an unattainable union, at one decision or across
  decisions. Selecting an original rival need not clear the other witness.
- Assessing G against an initial reference S creates no witness before a choice.
  Assess-G/select-U differs from assess-G/retain-S then select-U. Administrative
  regrouping preserves witnesses; adding a real retention boundary can create
  them. G genuinely optional and first assessed after that boundary does not
  retrospectively join it. Owed historical work and corrections retain the
  original decision/selected subject and cannot exploit this exception.
- Optional assessment adds funded comparisons while material even without a
  witness. Record the independent incentive never to assess it and known omissions.
- A funded due boundary with U exploratory closes without selecting S unless
  the owner actually makes that retention. Permitted choices need authority;
  correction preserves a defective actual choice as a distinct event. Refused G and declined retention acceptance
  select neither subject; earlier selections/witnesses persist. A later U choice
  is distinct and still needs authority and funded judgement.
- Received G caller=1 can create debt because eligible upkeep=2 would dominate
  S=(3,2). The worked route establishes post-qualification receipt, paid capture
  and a funded comparison-limited S retention. Origin evidence then protects
  caller≤1; U=(3,1) fails it. No U-successor reachability is claimed.
- With N=2 spent on S/U, unexpected G=(1,?) is owed and H=(4,?) is optional
  against those choices alone. G alone creates the known pre-qualification
  shortfall: none qualifies; funded closing selects nothing. Finite-scope H or
  a proposed P=(5,3) retention changes H's membership independently.
- Correct an omitted pre-qualification receipt at an actual S choice as a
  defective event: withdraw authority/incumbency, preserve actual subject and
  funded supported origin witnesses. A refused proposal is still no event.
- New admitted evidence or an admission gap during judgement requires another
  funded attempt. Paid optional/duplicate annotations may fit the declared
  envelope; a new unknown batch may use only a predeclared no-selection close.
  Re-derive the separate marker costs and suspend affected current claims.
  Bounded batch capture marks unprocessed extent; zero capture/closing capacity
  leaves an unclosed boundary, not a free pointer or a current exit verdict.
- Independent equal ranges leave a recovery gap; every-resolution acceptance
  can discharge its adequacy veto only after the paid dependency/closing checks.
  T=[1,1.5] and worse T'=[1.6,2] both can meet separately declared adequacy,
  but neither gains incumbency or an improvement exit. Partial/pending/declined
  acceptance, stale eligibility/behaviour, unread required work and exhausted
  closing capacity fail that exception. Full comparison remains incomplete for T.
  Repeat with G assessed in an earlier no-selection iteration: d2 is conditional
  on a continuation rule this frozen method does not supply, and unpriced by the d1 ledger. Equal eligibility leaves
  fewer protected duties. Check origin item survival and mapping before
  substituting a wider bound; retain witness-presence/absence uncertainty.
  Distinguish current non-origin evidence
  with and without independent current support, supported numeric infinity from
  unknown extent, and equality-only staleness with valid per-side ranges.
  Test symmetric non-refuting admission, paid covered-loss classification,
  unsupported mapping, out-of-envelope changes and omission correction.
  The tighter D=5.75 plan and extra
  debt on resuming another concern remain limits of the policy, not repairs.
  Verified scoped equivalence
  can recover. Failed common assumptions stale every dependent claim. Fully
  evidenced intrinsic unorderedness is known non-recovery, not a missing cell.
- Removing a scenario under the same goal wording reports a revised-frame exit
  and preserves the old incomplete result.

These are process contract cases, not an evaluation scoring instrument or
demonstrated results. Worked examples should use declared invented systems or
research cases, keeping prospective trial systems out. Empirical questions
remain: mode choice, scenario usefulness, joint-extent proxies, judge validity,
recording cost, explanation fidelity and the skill boundaries' usability.

[terms]: ../../CONTEXT.md#shared-decomposition-vocabulary
[S5]: ../research/decomposition-synthesis-a.md#5-the-redesign-process
[S32]: ../research/decomposition-synthesis-a.md#32-does-an-external-judge-exist-for-a-design-drawn-from-a-brief
[S4]: ../research/decomposition-synthesis-a.md#4-the-humans-central-claim-and-the-rewrite-hypothesis-graded-once
[S6]: ../research/decomposition-synthesis-a.md#6-the-existing-system-path
[S7]: ../research/decomposition-synthesis-a.md#7-the-design-views
[S8]: ../research/decomposition-synthesis-a.md#8-the-catalogue-schema-and-content
[DI10]: ../research/design-iteration.md#103-the-combined-candidate-loop
[DI11]: ../research/design-iteration.md#11-progress-signals
[DI15]: ../research/design-iteration.md#15-the-existing-skill-corpus-as-prior-work
[passes]: ../../../../looper/docs/specs/pass-series.md
[species]: ../../../../looper/docs/adr/iteration-reuses-the-existing-species.md
[guide-entry]: ../adr/outside-grove-the-visual-guide-is-read-in-place.md
[review]: ../../../../looper/docs/adr/grove-owns-escalated-review.md
