# Decomposition design: views that carry obligations

<!-- tc: pending because issue 9 converts the method's material when it revises the method -->

> **Closing revision reviewed by k106 and integrated by k111.**
> The [closing contract](decomposition-process.md#receipt-judgement) permits a
> prepriced conservative no-selection record for admitted changes, admission gaps
> and unknown coverage. A separate [substantive check](decomposition-process.md#closing-discharge)
> can discharge named receipt-only debt against a fixed proposed disposition.
> Failed closing checks spend attempts while preserving roles; earlier rejection
> preserves the attempt. Diligent triage can overflow an independently smaller
> marker. Owner cancellation may use only an unchanged prepriced recording arm.
> Qualification, actual origins and required-work priority remain unchanged.
> Worked cases are invented checks, not trials or general reachability evidence.

## Purpose and standing

A view helps answer a design question only if it shows the relationships that
question depends on. A call arrow alone does not show what a caller must know;
a small component picture can hide a shared invariant or an impossible protocol.
This design fills the process's [design-view interface][interface]. It supplies
evidence to that process, whose comparison frame, verdicts and bounds remain
authoritative.

This is a **candidate method, with design-review repairs; awaiting trials**.
**Sourced recommendation** denotes adoption of the linked survey or synthesis
with its limits; **new synthesis** denotes the procedure assembled here;
**hypothesis** denotes an expected benefit still to test. The survey's H1–H10
are hypotheses, not ten established rules. Human-era findings and
agent-specific adaptations retain separate standing. [S §7][S7]; [DR §12][DR12]

The [visual companion](decomposition-process/README.md) shares the process's
topic outline. Dark **Start here** nodes mark graph entries; numbered edges
show order. Its view-selection and checking diagrams are declared summaries
of this candidate method, not executable models or evidence of effectiveness.

<a id="view-contract"></a>
## One question, one scoped record

**New synthesis** from [S §7.1–7.4][S7]. Call the view procedure when selecting
an entanglement, comparing alternatives, explaining composition, or checking
changed relationships before judgement. The designer supplies the question,
abstraction level, fixed scenarios and frame revision, candidate identities,
contracts and available evidence. The result is a view with checked claims,
explicit gaps and the next unresolved question, not a promotion decision.

An exploratory sketch carries only its question and explicit proposal status.
Before relying on any of its claims for comparison, judgement, conformance or a
consequential explanation, supply the full record and applicable checks below.
A sketch alone supplies no evidence for those uses. This threshold reduces
exploration cost without weakening evidence; its practical benefit is untested.

Use the existing design record and links to its evidence. A full view record
carries:

| Part | Contract |
|---|---|
| Identity and question | Stable view identity, descriptive title, intended reader and decision/question; candidate and frame revision |
| Scope and meaning | System boundary, abstraction level, included scenarios, element types, relation meaning/direction, legend and omissions |
| Authority and freshness | Derived or declared; authoritative input revisions, rule or decision owner, check and checked revision |
| Obligations | Stable obligation and contract links, owners/dischargers, relevant guarantees, assumptions and unknowns |
| Result | What was checked, by whom or what, evidence and limits; discrepancies and checks still owed |

These are information requirements, not mandatory files or a parser schema.
One table may serve several questions if its meanings remain explicit. Existing
contracts can serve as cards by reference; do not copy their prose into each
picture. Keep the explanation usable as repository text without a viewer.

<a id="boundary-table"></a>
## Start with the obligations, then expose their relationships

**New synthesis**, adopting H1 as the primary textual analysis view;
**hypothesis** that its findings justify its upkeep. Reuse the process's
[obligation accounting][judgement], rather than maintaining a parallel ledger.
The boundary table projects known scoped obligations and enters newly discovered
ones into that accounting with stable identities, including before alternatives
exist. Its completeness reference is the process's **required-behaviour coverage
map**: declared outcomes and failure cases linked to their discharging obligations.
The process's non-author judge challenges that reference through scenario replay
and composition assumptions; record who challenged which scope and the limits.
A narrow projection links back to that map and cannot certify omitted behaviour.
The map is not proof that every internal assumption has been discovered.
[DR §2.1–2.3][DR2]; [S §7.1][S7]

Each boundary row is keyed by an obligation identity and statement, with zero
or more relations (each with identity, kind, parties and direction or declared
symmetry); relevant scenario/property; provider guarantee and
consumer/environment assumption; owner or discharger; enforcement/check and
evidence; and disposition across candidates. An obligation can span several
relations, and a relation can carry several obligations. Preserve that mapping;
do not force a global invariant into unrelated pairs. A global or internalised
invariant can have no relation: retain its scope, owner, enforcer and check. An
absent owner is an explicit missing decision, not an invented component.
Distinguish a responsible owner, an operational enforcer and an independent
checker when they differ. Mark a relation as observed, inferred or proposed. A
co-change or other locator may suggest an obligation without establishing one;
retain that uncertainty in the overlay rather than inventing a guarantee to
populate the boundary table.

Use the relation kinds below as prompts for the selected scope. Record a scoped
reason for inapplicability or unavailable evidence, not empty columns implying
absence. The vocabulary is extensible; none of these relations is a defect by
itself. **Sourced recommendation** to consider several relations; **new synthesis**
for the following accounting. [DR §2][DR2]

| Relation | What to record | What it cannot establish alone |
|---|---|---|
| Call / correctness dependence | Caller → provider; operation and required guarantee; distinguish invocation from dependence on correct behaviour | Runtime binding, shared state, or an obligation merely from a signature |
| Shared state / data | Reader, writer and authority; identity/representation; invariant and consistency scope, including replicas | Atomicity or safe concurrent updates merely from a data flow |
| Event / order | Producer → consumer; event, delivery and ordering assumptions; decision knowledge, retries and failures where relevant | Independence because no direct call exists; queues must not hide producers and consumers |
| Configuration | Configurer/source → consumer; value or binding, validity and refresh/lifetime responsibility | Runtime dependencies absent from the inspected configuration |
| Co-change | The participating parts, history window and selection rule; a symmetric association unless direction is independently supported | Causation, required coordination or a future change stream |
| Team / authority | Responsible parties and decision/control rights for a contract or coordination step | Software containment or a requirement to mirror organisation structure |

Start from the selected concern and fixed scenarios, inspect relevant parties
and evidence, then reverse the mapping from the required-behaviour coverage map
and known scoped obligation accounting to the view. Which known obligations
lack an owner or a represented discharge? A relation need not exist for an
internalised invariant. Reach external providers, operators and environments.
Reverse coverage cannot discover an obligation absent from every record. The
relation-kind sweep and scenario replay actively seek unrecorded assumptions;
add each discovered obligation to the accounting and reconcile the coverage
map. Unresolved consequential discovery gaps keep the relevant claim
undetermined.

Apply the [process's disposition rules][judgement]; refining an obligation
retains its original scope link. Inside a merger retain the invariant and its
enforcer. Neither fewer crossings nor fewer rows establishes lower burden.

<a id="view-selection"></a>
## Add a view only for a question the record cannot yet answer clearly

The following are **new synthesis** selections based on [DR §1–2][DR1] and
[S §7.1][S7]. Their usefulness in this method is a **hypothesis**. Generic
notation choice belongs to `grove-design`; these are semantic views, not a
required set of renderers. Reuse a suitable existing view before creating one.

| View and condition | Question and contents | Derived or declared | Check and limitation |
|---|---|---|---|
| **Problem/control**, when starting from a brief or questioning forced coupling | Which outcomes involve which external domains, shared phenomena, control rights, data creation/use and constraints? | Declared from cited brief statements and domain evidence; mark requirement, assumption and proposed design separately | Trace phenomena and authority to the brief and replay a normal/failing scenario. Challenge ambiguous control. It supplies no code or history evidence |
| **Composition overview with contract cards**, when explaining or changing boundaries | What responsibility/hidden decision does each component own, what state does it control, and through which contracts does it compose? | Declared proposal/decision, or derived current structure with explicit logical-to-source mapping | Map every shown relation to obligations and every scoped required outcome to a discharger. Distinguish logical component, source package, runtime participant and external actor; state cardinalities where relevant. It does not cover all executions |
| **Relation overlay / matrix**, when investigating an entanglement or oversplit design | Which call, state, event, configuration, history or authority relations join the same parties? | Derived from scoped code/config/history/traces, or a declared candidate's obligations | Preserve each relation type and evidence scope; inspect extra and missing mappings. Never sum unlike relations into an unexplained coupling score |
| **Ownership/invariant**, when state or a decision spans boundaries | Who creates, reads and changes each state item, and who establishes the invariant under interference? | Declared ownership decision; observations can be derived from implementation/trace evidence | Reconcile all relevant writers and replicas with the contract and failure scenario. A create/use matrix alone says nothing about scheduling |
| **Coordination**, when order, knowledge, concurrency or partial failure matters | What can each participant observe/do, what decisions require coordination, and how do normal and failing paths compose? | Declared protocol, or derived observed trace labelled as one execution | Apply the local-obligation check below; distinguish required, allowed, forbidden and merely illustrated behaviour. A sequence is not the set of possible executions |
| **Comparison**, at candidate comparison and judgement | What changed for the same scenario, obligation and party across candidates? | Derived projection of the current acceptance frame and linked candidate evidence | Reconcile identities, row coverage and evidence scope; retain adverse/unknown cells. It carries no independent scoring or verdict procedure |
| **Target/transition**, when current state or consumers constrain the route | What target and intermediate compositions, writer/consumer versions, temporary owners and forced orderings exist? | Declared route; current exposure is derived from scoped operational evidence | Link each represented state to the existing-system path's stopping-state record. Show operational base and fixed migration comparison baseline separately. Target support does not establish route safety |

**From a brief**, construct problem-side views before treating a candidate as
architecture evidence. Then draw declared alternatives and their contracts;
H3 does not prohibit solution-side hypotheses. History and runtime fields are
unavailable, not zero. If the brief leaves a consequential control or failure
decision open, name it and its authority. Do not fill it with an imagined trace.
[DR §2.5][DR25]; [process: starting from a brief][brief]

For explanation, default to a small overview, linked contracts and enough
normal/failing walkthroughs for the question. A contract summary identifies
responsibility, hidden decision, owned state, assumptions, guarantees and
relevant protocol/failure obligations; it links fuller semantics rather than
replacing them. Add an overlay only where those views conceal an unanswered
relationship. This narrows H7's fixed card-per-component prescription to the
scope being explained. [S §7.5][S7]

Remove a view when its question is resolved elsewhere or no longer material.
Before removal, account for each necessary obligation and correspondence in the
remaining record; record the replacement link or why the question no longer
applies. VCS retains obsolete proposals. **Reject H10 as a monotonic progress
rule:** a better design may need more explicit composition reasoning. Local
views may shrink while a joint view remains necessary. View count and
explanation length are costs to report, not sufficient evidence of improvement.
Retain H10's qualified variant as a trial hypothesis: a reduced need for views
may signal progress when paired with a check that joint obligations remain
stated and supported on the same scope. That check is necessary, not
sufficient; test the association against the process's separate burden and
behaviour evidence. [S §3.4][S34]

<a id="comparison-frame"></a>
## Compare in the process's acceptance frame

**Sourced recommendation:** use a common frame before comparing designs.
**New synthesis:** H2 uses the process's existing comparison frame, without
its proposed score or a separate ranking. Its joint-presentation benefit is a
**hypothesis**, based partly on non-software evidence. [DR §3.1][DR31];
[S §7.2][S7]

The frame fixes required normal/failing behaviour, change scenarios and their
provenance, mandatory constraints, selected concern, observation/evidence
standard and scope, and the burdens relevant to the decision. Candidates are
columns; scenarios and obligation identities are rows. Identify the retained
selection, any currently supported incumbent, and the fixed campaign reference,
marking unvalidated evidence. A failed challenger leaves the retained selection;
a historical incumbent is not its automatic fallback. For every kept migration state, improvement
rows also carry the fixed migration comparison baseline; recovery and exposure
rows identify the operational base and actual exposure, recording lost support
without redrawing an earlier historical state as the running base. These are distinct
roles even when one state fills several. The preceding kept state cannot
replace the migration baseline for recurring improvement. Keep cumulative
one-off investment, hard ceilings, spend snapshot and remaining-work estimates
beside those rows; the process owns that check and its freshness. Show historical
opportunity and present delivery feasibility separately when resolving an old
gap. Record required-comparison completeness and carried gaps with their original
concern, units and frame; frame-relative retirement also shows the old outcome
and changed frame, even if the goal text is unchanged. Show those results
separately from candidate verdicts. At termination show evidence for the declared
goal fact separately from aggregate campaign exit and its preventing conditions.
Before acceptance, show whether completion is fundable, not fundable or
undetermined, with remaining bounds and unallocated headroom separate from
reserved work. Preserve this evidence if acceptance is pending or declined.
Name behaviour and local/fixed-reference improvement verdicts separately, with
their references, freshness and spend snapshots. Show the process's
[candidate preference](decomposition-process.md#candidate-preference) with row
witnesses: dominance, evidenced equality/incomparability or material unknowns.
Keep owner preference and opportunity-loss acceptance distinct from evidence.
Mark the current selection disadvantage and its clearance separately from the
historical result. Show each witness's stable decision identity, selected subject,
originating comparison obligation, assessment/reconstruction timing and protected rows, and their
conjunctive union across decisions, with any unattainable-ideal consequence.
Keep whole rival ranges and joint dependencies visible, rather than replacing
them with chosen endpoints. Each row distinguishes evidenced recovery, known
non-recovery (ordered loss or intrinsic unorderedness), and an uncertain/missing
comparison. An orthogonal gain cannot clear it. Show deferred-lead assessment
timing and known omissions, including at closure, with their reasons, missing
evidence, possible lost protection and avoided future comparison burden. Assessment
adds funded comparisons while the rival is material; the incentive never to assess
an optional lead is accepted. The [witness event](decomposition-process.md#witness-event)
is the recorded selection/retention decision, not assessment against a reference.
Show actual boundaries separately from assessments: assess-G/select-U differs
from assess-G/retain-S then select-U; merging records preserves existing witnesses.
Do not label the outcome order- or grouping-invariant. Show the due boundary's
verdict/disposition even when it selects nothing, with no invented decision
identity or subject. Distinguish refusal/declined acceptance from a separately
authorised fallback retention. For membership, show received evidence and its
boundary, supported row/standard, affected concern and missing cells; a qualifying
partial row is owed, while a name or unsupported lead alone is optional. Do not
imply an audit of catalogue or prior-campaign stores. Show the stronger incentive
to avoid partial investigation and concrete draft reasoning beside the omission
record. The [generation rule](decomposition-process.md#generated-evidence) admits
supported internal drafts and supplied evidence alike. Show registered identities
separately from unregistered owed records, with receipt timing, supported rows and
remaining R/F/N/work/attempt capacity. Label planned generation versus unexpected
extra output: the former needs registration before evidentiary development; the
latter supplies debt, not extra choices. Use the candidate
[receipt-admission contract](decomposition-process.md#receipt-policy-open): identify
the attached decision subjects and possible dominance or existing protected
claim, rather than only completeness. Nomination attaches S/U before qualification;
P attaches when retention is proposed. Show choice roles and attachment episodes
separately from assessment-only registrations and material comparators. Withdrawal
ends the removed role; debt needs paid scoped disposition and retains its original
order. Distinguish explicit exclusion from dominance alone. Show P/S/U completion
in the current episode; re-entry is unfinished until recheck and completion.
Show superseded/defective actual origins and protected claims separately from
active subjects and physical live state. Live-state counterevidence is still a
challenge. Iteration lifecycle incorporates k109/k110; the closing revision incorporates
k106/k111. Show conservative recording separately from substantive judgement:
known debt/admission gaps and unknown extent can share a priced no-selection
arm, with affected support suspended and checked versus undetermined completion fundability
distinct. For a closing-time discharge show the fixed projected active set,
named debt and paid check separately from the published disposition. Failed
selection applies neither its proposed role removals nor its conditional discharge.
The conservative fallback has its own roles and preserves debt. Display the
complete composite marker extent and actual/remaining work; no-selection changes
no physical state or continuation authority.
Show triage extent against marker extent: independently bounded allocations can
penalise diligent processing. Show the retry option after failed discharge and
the order trade-off: early rejection preserves the attempt, closing-time rejection
preserves roles on failure. Include owner cancellation of a fixed proposal among
conservative-entry causes; its unresolved continuation remains stopped under the frozen core.
Carry finite/regroup/challenge work as assessment only; preserve any independent
pending role. At an iteration or baseline/frame change, old choice completion
expires: pending challengers need new iteration N, unchanged retained baselines
do not, and both need paid recheck/current qualification. Only the current local
baseline has that exemption; a former reference/baseline proposed again follows
challenger N rules even with reusable evidence. Reused facts retain
only their supported scope. Missing purpose cannot qualify a choice or erase a
known role; repair it with paid evidence. Assessment funds its
[named claim dependencies](decomposition-process.md#assessment-family), including
relevant uncertainty and closing/refresh; independent current debt still limits
choice and completeness. Record actual origins separately from current assessment.
Record owner allocation among competing required families, reasons and unfunded
protection; the contract accepts selective witness discovery and no fairness
guarantee. No-selection can preserve any retained baseline without renewed
qualification or a new witness; no continuation authority follows under the frozen core.
Price attachment/disposition rechecks and carried unknown-scope gates. Show
receipt/discovery, episode and completion order separately. Unresolved admission and unknown relevant batch
extent gate unfinished choice qualification; neither invents rival identities or N/F
estimates. During current closing judgement, admitted changes and admission gaps
require another substantive attempt. They and unknown coverage can use the same
prepriced conservative no-selection arm with affected claims suspended. Priced
optional/duplicate annotations may preserve unchanged substantive judgement.
No conservative marker certifies unseen contents, discharges debt or gives a choice.
Show the four-draft case's three owed routes, G alone blocking all qualification,
and paid no-selection closing. The separate omission case preserves a defective
actual d1 and withdraws its authority; supported origin witnesses need funded
correction. No-selection closing creates no origin subject. Show bounded batch
capture with its processed extent/unknown remainder and dimensional cost;
protect closing allocations. If even capture or a current closing cannot fit,
show an unclosed boundary, not a free pointer, verdict or handoff. A funded
incomplete close still judges and records; no diagram grants overrun authority.
A sketch with
no supported row remains only a lead unless another route owes it. No N refund,
draft exemption or guarantee of affordable completion exists. Dominated-state
no-selection continuation remains unresolved. Show accidental and
deliberate omission corrections alike, including later-discovered receipt and
its effect on incumbency. A no-selection diagram supplies no continuation
authority or exit, including when acceptance was never sought. Show the apparent
acceptance/stop inversion as unresolved, not an accepted permission.
Show the same enumerated material-rival set used in reservation and
judgement, including previously incomparable rivals, and each retirement's
evidence/authority. Current recovery does not remove the comparator. Each cell
shows evidence kind, assumptions, uncertainty and validity under the shared
standard; stale support is unresolved now, not cleared or a current fact.
Display independent known disadvantages alongside missing or contradictory pair
evidence; neither erases the other. One-off
costs supply eligibility and authority, not a weighted ranking. These are candidate
design rules, not effectiveness findings. Display [adequacy discharge](decomposition-process.md#adequacy-uncertainty)
with both results: full comparison incomplete and adequacy comparison complete
with accepted bounded comparison uncertainty. Link its gap identities, supported envelope,
joint acceptance, paid dependency check, claim revision, funding and invalidators.
Keep known losses separate; label no recovery or incumbent/improvement credit.
Show funding before paid work, then fixed-input/closing fit; an unfunded
discharge may still admit an ordinary funded incomplete close. Distinguish
that close from conservative recording and an unclosed boundary. Expose the
T-only dependency cost and carried-gap priority on every resumption. Show the
property-based boundary without requiring d1. For origin evidence, show each
item's proposition, source/time, dependency/invalidator and mapping to the actual
origin; distinguish historical publication from current reclassification under
the [origin lifecycle](decomposition-origin-evidence.md). Surviving items need
checked independence from the failed premise. Current non-origin rival evidence
needs current support, not historical mapping. Unsupported stale rows cannot qualify.
“Bounded” means a complete supported envelope, not finite numeric endpoints;
label supported unlimited loss explicitly and preserve independent support and
finite investment limits. Show symmetric refinement and paid acceptance
classification: covered, not covered, unable to support adequacy or unclassified.
Covered later losses need no repeated assent for the same claim, but pay the
checks and preserve during-attempt invalidation; new selections need their own
acceptance. Show a historical defeater separately from a forward-use limit,
and conditional arithmetic separately from the common rule's supported joint set.
Label scoped support or permitted judged evidence and carry that kind through
all dependent verdicts. Show assumptions, scope, disagreement, assessor/source
dependence, required observations and named gaps. Statistical estimates retain
their uncertainty; the frozen core supplies no campaign error guarantee.
Expose collection/receipt times, contrary and inconclusive outputs, acquisition
costs and directional search. A certificate mismatch can undercut P without
proving its bound false; future expiry preserves historical support while opening
any separate current-use gap. Use the core's
[conservative limits](decomposition-process.md#evidence-policy-hypotheses):
unestablished acceptance coverage stays unclassified, and no-selection or missing
acceptance supplies no continuation. The no-d1 counterfactual and successor replay
establish no reachable path; the ledger prices only its stated actual-d1 branch.

Neither possible witness absence nor presence is a supported fact. Do not draw
unfunded later-boundary exits as achieved.
The successor replay is withdrawn pending authority/recovery repair. Do not render the
unsettled same-dimension overrun policy as established authority.
Under the existing-system
interface, candidate identity includes mechanism, cutover batch and forced
order, so route variants sharing a target remain separate columns. Each cell
links the candidate contract, discharger, predicted or observed change/check
footprint, supporting evidence, introduced costs and unresolved assumptions.
Show missing evidence as unknown, not a favourable blank. Rows introduced by a
candidate remain visible for all candidates; a scoped inapplicable cell says
why.

Present comparable views together using consistent names, abstraction and
relation meanings. Where a split/merge changes component identities, provide
an explicit correspondence to stable responsibilities and obligations rather
than forcing the same box count. Layout can change; it must not carry unstated
semantics. A decorative arrow diff is not an obligation delta. Preserve local
burden and composition burden separately, including burden moved outside the
system and accumulated transition costs.

Every verdict-relevant extraction/projection rule, scope, exclusion, history
window, source mapping, tool configuration and declared relation class belongs
to the frame revision. Apply the same configuration and evidence standard to
the baseline and every candidate; mappings may differ only by an explicit
correspondence under that common rule. Unavailable equivalent evidence is a
gap, not permission to change exclusions. Configuration changes require
non-producer adjudication and a frame revision with affected candidates
rejudged, as below.

The frame revision identifies the required coverage being compared. Discovering
another obligation returns to the process's versioning and rejudgement rule;
do not silently erase a failed row or change a scenario to fit the winner.
The process alone applies its two verdicts, accepted-trade-off rule and bounds.
No aggregate score, model-state count or human preference overrides them.

<a id="contract-model-links"></a>
## Link contracts, and challenge global coordination locally

**Sourced recommendation** to make contract correspondence explicit;
**new synthesis** for the checks below. [DR §4.1–4.3][DR4]

Each view element/relationship links to a stable contract or obligation claim
and its revision. State the direction of authority: declared contract rendered
as a view, implementation observation extracted as a view, or a contract
generated from a model. Extraction establishes only the extracted fact. It does
not turn current behaviour into intended behaviour. If two views disagree,
retain the discrepancy and return the consequential uncertainty to the loop;
do not pick whichever representation supports the preferred candidate.

For any scoped obligation with ordering, delivery, participant-knowledge,
concurrent-writer or partial-failure assumptions, perform H4's **hypothesised
realisability check**, scoped to that obligation and the fixed scenarios. The
obligation table triggers this check whether or not a coordination diagram is
drawn; a textual projection is sufficient. When no such assumptions apply,
record a scoped reason. Selecting no extra view never waives the check:

1. Project events/actions onto each participant: local inputs and state,
   observations, decision guards, outputs and effects. Name how each participant
   learns facts needed for a choice, including who communicates branch choices.
2. Match every send/receive and assumption/guarantee against the actual peer or
   environment. Identify order, delivery, failure, retry, progress and resource
   assumptions material to the claim; do not infer them from vertical placement.
3. Compose those local obligations. Try admissible interleavings and the declared
   failures; seek behaviour the global story omitted, and required behaviour
   the local parties cannot produce. A party needing unobservable remote state
   indicates missing communication/coordination or an unrealised design.
4. Record the result and remaining cases. Use `choosing-design-checks-and-implementing-from-checked-models` if an
   unresolved structural or temporal property warrants a discriminating probe.
   If none is available, preserve uncertainty; a plausible story is not a proof.

Manual projection is a design challenge, not a general decision procedure for
realisability. Claims of formal projection guarantees need the applicable
formalism and its checked premises. The survey's implied-scenario basis was
read at abstract level; this method's manual adaptation remains untested.
[S §7.3][S7]

When a focused model is used, link view/contract claims to its entities,
actions and predicates, and map counterexamples back to the design. Record
abstraction/idealisation, assumed atomicity and environment, bounds, reached
witnesses, result and unchecked obligations. For candidate comparison, keep
properties, observation scope and bounds comparable or state the mismatch;
state-space size alone does not measure proof cost. Model-to-code correspondence
needs its own scoped evidence, such as trace or contract checks, and its gaps.
A green model establishes neither implementation conformance nor the method's
empirical usefulness. Instrument choice and execution stay with the owning skill.

<a id="freshness-and-conformance"></a>
## Keep authority and observation distinct

**New synthesis** adopting H5/H9 with explicit limits, from [DR §4.4 and agent
lens][DR44] and [S §7.4, §7.6][S7]. Better drift detection by this package is a
**hypothesis**. Classify each semantic view as derived or declared; a mixed
display identifies its layers separately rather than treating proposals as facts.

| Class | Authoritative inputs and update rule | Check before relying on it |
|---|---|---|
| Derived | Named source revisions and extraction/projection rule, scope, options and relevant tool version; regenerate rather than hand-edit the output | Check input identity/freshness mechanically where possible and report extraction gaps. Changed inputs invalidate the earlier check. A fresh export from stale metadata is still limited to that metadata |
| Declared | A proposal or decision with an owner, stable contract/obligation identities and revision; edit the owned decision, then reconcile affected views | Before implementation, replay the fixed scenarios and cross-view correspondence. Once code exists, check conformance at named source/runtime/configuration seams against the declaration revision that was compared and judged; name unchecked scope |

Rendering editable diagram text into SVG is only a rendering derivation. It
does not make a hand-authored architectural claim derived from code. A declared
view may be proposed, agreed or contradicted by observations; it must not be
labelled the current implementation merely because someone reviewed its picture.
Do not keep an unowned hand-maintained snapshot as current-system evidence.
If a mechanical conformance check is unavailable, record the scoped manual
check, revision and gaps; do not claim drift prevention or automatic freshness.

Conformance checks distinguish four cases: an observed relation allowed by the
declaration; an unexpected observed relation; a declared **required** relation
without supporting evidence; and a declared **permitted** relation not observed.
The last case is not automatically a defect. Missing evidence or instrumentation
coverage is not evidence of absence. Check claim-to-evidence and
evidence-to-claim mappings within the stated scope, including dependencies the
first drawing left out. Check that an extraction/conformance instrument rejects
a relevant deliberate discrepancy before relying on its clean result.

For every verdict-relevant view, contract or model, protect its evidence
configuration, authoritative declaration (including required/permitted classes),
mapping rules, exclusions and checks from the transformation being judged.
Preserve the compared revisions; use read-only
producer access or separately controlled review/acceptance of oracle changes.
A process promise is not technical write protection: record which exists and
who can change each side. Proposed evidence-configuration or oracle changes
remain separate until
non-producer adjudication checks intention, scope and a relevant discrepancy
control. Rejudge affected candidates under any authorised changed frame. If
separation or an independent substitute cannot be established, affected
comparison or conformance claims remain undetermined. A declaration used to
check implementation is the revision previously compared and judged. Writing or
reclassifying it after observing the implementation creates a candidate revision,
not retrospective conformance evidence; adjudicate and rejudge before use.
Reuse the existing-system path's
[oracle protection][oracle] when that interface applies; do not weaken it here.

<a id="reader-checks"></a>
## Check the explanation against evidence and the reader's task

**New synthesis** adopting H6–H8; benefits remain **hypotheses**. The documented
failures motivating them do not demonstrate that these remedies work on design
campaigns. [S §7.5–7.6][S7]; [DR §5][DR5]

Give agents explicit textual relation data, alongside any rendered image:
stable element identities, types, direction, obligation and evidence links. An
incident list or typed table is sufficient; a drawing language is sufficient
only if it expresses that meaning. Names, proximity and colour alone are not
relations. Human presentation uses short labels, linked detail and explicit
proposal status. In Grove, its generic guide supplies the visual presentation;
outside Grove, the guide's entry described below supplies it, and these
textual requirements stand on their own where that entry is not installed.

Before presenting an agent-made view as checked, inspect each agent-authored
element and relation against its cited declaration or extracted evidence. For
tool-extracted facts, validate the extraction's scope, mapping, freshness and
known-bad discrepancy control; do not require a second manual census of every
extracted edge. Agent interpretations and additions still need individual
checks. Check type, direction, scope and obligation, not just that the named
endpoints exist. For new designs the evidence is a declared decision and
scenario, not fictitious code conformance. Then perform reverse coverage
against the required-behaviour coverage map and known scoped obligation
accounting to find omitted owners/discharges. Edge-by-edge accuracy alone
cannot find an edge the agent never drew. Recheck affected correspondences
after edits.

For a consequential explanation, have the available non-author reader replay a
fixed change or failure scenario and reconstruct the responsible components,
needed knowledge and joint obligations. Compare the answer with the contracts
and required-behaviour coverage map; preserve disagreement and unknowns. Author
self-replay may find an error but is not independent evidence of understanding.
If the reader or an authoritative answer is unavailable, label explanation
usefulness unassessed. Do not infer it from fluent prose, shorter text or a
favourable self-rating. The later evaluation design owns diagnostic prompts,
scoring and controls.

Fidelity has two checks: are the displayed claims supported, and does the
explanation omit something the scoped composition needs? The latter requires
the required-behaviour coverage map and known scoped obligation accounting,
challenged by the process's non-author judge. Neither establishes completeness
for unknown obligations; retain discovery limits from the relation sweep and
replay. A reader check supports only the questions actually exercised and does
not establish general comprehension or verification savings.

<a id="ownership"></a>
## Ownership and alternatives

**New synthesis**, following [the process ownership contract][ownership].
The view reference of `decomposition-design` owns this interface: obligation
overlays, comparison presentation, correspondence, freshness and scoped replay.
It loads when selecting, comparing or explaining relationships, or when scoped
coordination assumptions trigger local projection, even without an extra diagram.
It returns evidence to the loop. It introduces no separate skill, scheduler, campaign or promotion rule.

`grove-design` retains generic question/abstraction/notation selection, meaning
checks, browser presentation, stable links and source/export practices. Its
guide should reference `decomposition-design` for entanglement and alternative
comparison rather than copy this procedure. Generic guide ownership stays with
`grove-design`. Outside Grove, the entry to that guide is the design pack's
`discussing-designs-with-diagrams` skill, which is not a kind. It reads the guide in
place, loading neither the design kind's skill nor its bootstrap, and other
skills route to it by name ([guide entry][guide-entry]). Where that skill is
not installed, use outside Grove follows this reference's textual contract.
`choosing-design-checks-and-implementing-from-checked-models` selects and runs probes; this interface supplies the
question, correspondence and evidence limits. `designing-code-structure-and-interfaces` retains local
interface reasoning. The existing-system reference owns migration and
preservation; its views project those records. Skill authoring and corpus
integration remain subsequent work.

Rejected alternatives and reopening evidence:

- **A fixed architecture-diagram pack for every iteration.** It imposes upkeep
  without a question and can hide missing obligations behind completed boxes.
  Reopen a particular default only when trials show a recurring unmet question.
- **Structure diagrams as the primary entanglement record.** Their arrows do not
  carry obligation discharge or missing decisions. Reopen if a derived notation
  supplies that information with less demonstrated burden than the table.
- **Obligation tables alone.** They obscure mechanism and interleaving in some
  questions. Keep conditional coordination and overview views; revisit their
  cost and usefulness through trials, not a universal notation preference.
- **Formalise every view.** Syntax checking does not establish source fidelity,
  requirement authority or understanding. Use a model for a named property whose
  result can change a decision, under the owning skill.
- **Fewer pictures as evidence of success.** It rewards lost composition
  reasoning. Reopen only a scoped predictive claim with equivalent obligation
  coverage and comparative evidence.

These reversible method decisions need no separate ADR.

<a id="validation"></a>
## Contract checks and trial handoff

These are adversarial authoring/review cases, not a trial rubric or measured
outcomes. Existing agreed seams are sourced research, worked examples and expert
review, comparative new/existing-system trials, and human review.

| Case | Required disposition |
|---|---|
| Call arrows vanish after replacement with events | Retain producer/consumer protocol obligations and trace their dischargers |
| A merger internalises the shared invariant | Keep the invariant and its enforcer; assess knowledge and interference, not crossing count |
| A recorded required invariant has no drawn edge or owner | Find it through reverse coverage; return the missing decision, not an empty clean view |
| Brief-only design has a co-change overlay | Mark it unavailable; declared expected coupling is a different claim |
| Global branch requires a participant to know an unsent decision | Record unrealised coordination; revise the protocol or obtain a discriminating check |
| A sequence covers success but hides duplicate delivery | Return the relevant uncovered failure; a single trace cannot discharge it |
| A rendered export matches its source but the code changed | Invalidate implementation correspondence until the relevant seam is rechecked |
| Producer weakens a permitted-dependency rule to pass | Preserve the original frame; require independent oracle-change adjudication and a discrepancy control |
| A permitted relation is absent from sampled traces | Record non-observation and coverage; do not call it a required-relation violation |
| The explanation is accurate on every shown arrow but omits recorded recovery obligations | Fail reverse coverage against the coverage map and accounting; fluent reader approval cannot repair it |
| A target view is reused for a mixed-version state | Require that state's stopping record and writer/consumer authority; target support does not transfer |
| Candidates use different model bounds or one silently drops a row | Expose incomparability or revise/rejudge the common frame through the process |
| An internal consumer assumption is absent from every record | Reverse coverage cannot detect it; relation sweep and failure replay seek it, then add its identity and discharge; retain unknown discovery scope |
| A candidate overlay excludes dependencies its baseline includes | Keep the compared configuration; independently adjudicate a frame revision and rejudge all affected candidates before credit |
| A declaration changes required to permitted after observing missing behaviour | Treat it as a new candidate revision, not conformance with the judged declaration |
| Migration step 2 removes step 1 scaffolding | Compare recurring improvement to the fixed migration baseline and cumulative investment to its ceilings; retain the operational base on recovery/exposure rows |
| Concurrent writers exist but no coordination diagram is drawn | Trigger local projection from the obligation table; no diagram is not an exemption |
| A rough sketch has no claim used as evidence | Mark question and proposal status; complete the record before relying on a claim |

The trials must exercise the following choices on their applicable seams. They
may find a trigger absent; record that limitation rather than manufacture an
irrelevant view. The evaluation design chooses cases, baseline conditions,
instruments and acceptance criteria separately, before scoring.

| Hypothesis disposition | Trial seam and identifiable artifact |
|---|---|
| H1 adopted, benefit untested | Entangled-design and existing-system work: obligation table with multiple relation types, missing-owner check and disposition accounting |
| H2 adopted without scoring | Baseline comparison: one versioned acceptance frame with jointly presented candidates and stable obligation correspondence |
| H3 qualified | Brief work: problem/control view plus declared candidate composition; unavailable observational evidence explicit |
| H4 adopted as a scoped challenge | Coordination case within model/explanation burden: local-obligation projection, implied/missing behaviour and probe or remaining uncertainty |
| H5 adopted with evidence limits | Existing-system work: source/revision record and a view refreshed or reconciled after a relevant change |
| H6 adopted as text availability | Agent-reader part of model/explanation burden: typed textual relations retained with the visual artifact; comparative encoding efficacy unproven |
| H7 narrowed to the question | Human explanation review: overview, linked contracts and scenario reconstruction, with the reader's answer and fidelity limits |
| H8 strengthened with omission coverage | Across trial views: individually checked agent claims, controlled tool extraction and reverse coverage of known obligations, with discovery limits, errors and correction cost |
| H9 adopted with actual authority recorded | Verdict-relevant comparison and conformance: protected configurations/declarations, discrepancy-control result and independently adjudicated frame changes |
| H10 rejected as a monotonic rule; paired variant retained as a hypothesis | Across iterations: view need/count and upkeep/removal rationale, joint-obligation coverage on matched scope, and separate burden evidence to test whether reduced view need signals progress |

No formal model of this prose can establish its empirical benefit. The table's
cost, conditional view selection, manual projection, agent text encoding and
reader checks as a combined method remain untested. Worked examples use research
cases or explicitly invented systems; they must not consume future trial systems.

[interface]: decomposition-process.md#design-view-interface
[judgement]: decomposition-process.md#judgement
[brief]: decomposition-process.md#starting-from-a-brief
[ownership]: decomposition-process.md#skill-ownership-and-alternatives
[guide-entry]: ../adr/outside-grove-the-visual-guide-is-read-in-place.md
[oracle]: decomposition-existing-system.md#protect-the-oracle-from-the-transformation
[S7]: ../research/decomposition-synthesis-a.md#7-the-design-views
[S34]: ../research/decomposition-synthesis-a.md#34-does-modularity-reduce-the-need-for-views
[DR1]: ../research/design-representations-a.md#1-the-candidate-views
[DR2]: ../research/design-representations-a.md#2-exposing-entanglement
[DR25]: ../research/design-representations-a.md#25-entanglement-in-the-problem-not-the-design
[DR31]: ../research/design-representations-a.md#31-every-credible-comparison-fixes-a-common-frame-first
[DR4]: ../research/design-representations-a.md#4-contracts-detailed-models-omissions-and-drift
[DR44]: ../research/design-representations-a.md#44-drift-between-views-and-the-running-system
[DR5]: ../research/design-representations-a.md#5-explanation-what-readers-actually-understand
[DR12]: ../research/design-representations-a.md#12-candidate-representation-choices-stated-as-hypotheses
