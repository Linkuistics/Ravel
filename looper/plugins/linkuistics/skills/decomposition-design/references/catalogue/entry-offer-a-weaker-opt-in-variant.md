---
id: offer-a-weaker-opt-in-variant
substantive-revision: 3
title: Offer a weaker variant as an opt-in beside the stronger promise
kind: requirement
entanglements: [requirement-coupling, step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [offer a weaker interface as an opt-in, opt-in weaker variant]
conditional: [requirement, transition]
---

# Offer a weaker variant as an opt-in beside the stronger promise

Adapted from row C60 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The cases
below are invented. They are not executions or results. Selection comes first:
read the route for your tag, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules that this entry answers to.

This is a **requirement** move. It adds a published promise beside an
unchanged one, and the owner of the interface must authorise that addition.
It drops nothing from existing callers, so it earns no simplification credit
for them: their coordination stays. Its
[requirement change](#requirement-change) field states what must be decided
before it is applied.

## Selection

**Entanglement.** An operation promises a property, such as the lowest free
identity or a single global order, that forces its implementation to
coordinate. Some consumers need that property, or its owner will not retire
it, so the promise cannot simply be weakened. Other consumers do not need it,
yet every call pays for the coordination because there is only one variant.
The coupling comes from the promise, so changing the implementation alone
cannot remove it for the consumers that do not need the property.

### Route: requirement-coupling

**Choose when:** A promised property forces coupling that some consumers need
and others do not; the stronger variant is to stay, because some consumers
use the property or its owner will not retire it; under a weaker promise the
weaker variant's calls commute with one another, so they need not agree among
themselves; and the interface's owner can authorise adding the variant. Check
[the preconditions](#conditions), especially the weak-commutation condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the lowest-descriptor case with its opt-in flag is the source example.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `requirement-coupling` question asks whether the
coupling arises from a promised atomic result across independently failing
parties. The source case falls on the `no` side: a lowest-descriptor promise
couples threads within one failure domain. The move's mechanism does not
depend on the failure boundary, because what the weaker variant escapes is
the promise, not a particular failure mode. The `yes` branch is this entry's
extension by the same reasoning, not a source case.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: step-coordination

**Choose when:** Operations must agree or run in order only to deliver a
property the interface promises; the stronger variant is to stay, because
some consumers need that property or its owner will not retire it; the others
would accept a weaker promise under which their calls need no
agreement with one another; and the interface's owner can authorise the added
variant. Check [the preconditions](#conditions).

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; as for the other route.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. As in the source
case, the agreeing parties may be concurrent callers of one provider rather
than separately owned units; the fact is that the promise, not an
implementation choice, demands the agreement. This move applies only when it
is: the stronger variant keeps it, and the weaker variant is a
new promise without it. If the promise does not require the ordering, the
coordination is an implementation choice, and moves that keep the single
promise apply instead.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The move adds a variant to an interface. It does
not move a responsibility from its current owner: the provider owns both
variants, and each caller owns its choice of variant. Any split that the
weaker variant then allows, such as partitioning an allocator for weak-variant
calls, is a separate move with its own boundary effect. The current-unit
regroup counter-move is not owed by this entry.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

**Signals:**

- `requirement-coupling`: a scaling or partitioning proposal fails because
  some consumers need the promised property, while others can name no use for
  it.
- `requirement-coupling`: a proposal to weaken the promise is blocked by
  consumers that cannot migrate, or by an owner who will not retire it.
- `step-coordination`: calls that do not use the promised order or value
  contend on the same counter, lock or sequence as calls that do.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The promise is classified, and the stronger variant stays: its class is a required outcome or an external compatibility constraint, or its owner has decided to retain an incidental promise | Preservation | The calling process's classification of the promise (DM C58); for an existing system, the existing-system path's behaviour record. Classification and the decision to retain are separate: an incidental promise stays only by the owner's recorded retention decision, which the classification alone never supplies. If it is incidental, every consumer can move and the owner authorises retirement, [weaken the promise](entry-weaken-an-over-specified-promise.md) instead. An unresolved classification leaves the move inapplicable |
| Each consumer that stays on the stronger variant needs only a property of its own calls' results | Preservation | State each staying consumer's needed outcome. Strong calls still observe weak calls' results, so a need about a strong call's own result survives. A need about shared state that weak calls also change, such as a dense collection or gap-free numbering overall, does not: weak calls break it though the staying consumer's calls are unchanged. Revise that need as its own requirement change, with its own record, or do not apply |
| Each consumer expected to opt in is known not to use the property, by observed use | Preservation | Inventory consumers by observed use, not documentation alone (Hyrum's law, DM-A §1.6). A consumer whose use is unknown stays on the stronger variant |
| Under the weaker promise, the weaker variant's calls commute with one another | Well-formedness | State the weaker promise and check that two weak calls in either order satisfy it without agreeing. If the weaker promise still demands agreement among its callers, such as gap-free numbering, the variant removes no coupling. Stronger-variant calls may still have to observe the weak calls' results; that coordination stays |
| Enough calls can move to the weaker variant for the removed contention to matter | Quality | Estimate the share of calls whose consumers do not need the property. For commuting operations a scalable, conflict-free implementation exists (Clements et al. 2013, via DM-A §1.3); commutativity is sufficient, not necessary, and an unsupported prediction makes this a probe candidate |
| The interface's owner authorises the added variant | Authority | Adding a published promise is a contract change, and keeping the stronger variant is the owner's decision too. A design session alone decides neither |

**Contraindications and alternatives.** If no consumer needs the property and
its owner can retire it, [weaken the
promise](entry-weaken-an-over-specified-promise.md); it uses this entry's
publication only as its transition. If the calls that do not need the property
need only part of a compound operation, [decompose the
operation](entry-decompose-a-compound-operation.md) into what they need. If the
property is required but only by a later observer, [accumulate, then
coordinate once](entry-accumulate-then-coordinate-once.md). If every caller
needs the property, keep the promise and coordinate only where it requires
([keep the coordination](entry-keep-the-coordination.md)). If nothing contends
on the coordination, leave the design as it is.

**Near miss.** An invented ticket service promises that `issue` returns
consecutive numbers with no gaps, in order, for an auditor who needs both. A
weak `issue_any` is proposed for internal jobs that need neither the order nor
the position, promising "some unused number, with no gaps overall". It looks
like the source case: some consumers need the order and some do not. But the
no-gaps clause is kept in the weaker promise, so two weak calls must still
agree on which numbers are taken, and the weak calls contend with each other
as before. The distinguishing fact is whether weak calls commute. Drop the
no-gaps clause for the weak variant, if its callers do not need it, or do not
apply.

**Forces.** Consumers that do not need the property stop paying for it. Those
that need it keep it unchanged. The provider maintains two variants, with the
stronger one's coordination still in place, and callers must choose between
them. The weaker variant can become a permanent second contract. (DM C60)

<a id="requirement-change"></a>
**Requirement change (conditional field).** Complete this record before
applying the move, and keep it with the campaign's requirement record, apart
from the decomposition work. The addition is a contract change even though no
existing consumer loses anything. The recovery needs a record of its own: once
the weaker variant is published, withdrawing it stops offering a published
operation, so it is a requirement change whoever has moved and whether or not
a known consumer still uses it. Keeping the stronger variant offered retains
the stronger operation only.

- **Current promise:** the exact property as stated, and the observed
  behaviour consumers rely on.
- **Proposed revision:** the added weaker variant, stated as positively as the
  old promise (for example, "returns some unused number"), with the anomalies
  its callers may observe named, and the stronger promise recorded as
  unchanged.
- **Classification:** the promise's class, required user outcome, external
  compatibility constraint, incidental choice or proposed revision (DM C58),
  with the evidence and its owner. Record separately, per consumer, whether its
  observed use needs the property. Only consumers whose use does not need it
  may move to the weaker variant.
- **Retention:** why the stronger variant stays, either its class or, for an
  incidental promise, the owner's recorded decision not to retire it. The
  classification alone never supplies that decision.
- **Affected consumers:** each consumer, whether it stays on the stronger
  variant or opts in, and why; for a staying consumer, its needed outcome.
  List the promises derived from the property, each marked as about a strong
  call's own result, which stays true for the stronger variant, or about
  shared state that weak calls also change, which no variant keeps. Restate
  the first kind for the weaker variant.
- **Authorising owner:** the party who owns the interface, and the recorded
  decision to add the variant, with the retention decision where the promise
  is incidental. The move stays a proposal until those decisions exist. For a
  withdrawal on recovery, the owner of the published weaker variant and the
  recorded decision to withdraw it, with the withdrawal's own Current promise,
  Proposed revision (the variant named as dropped), Classification and
  Affected consumers: every consumer that opted in, and the finding that none
  is known, which does not retract the promise.
- **Alternatives that keep a single promise:** keep the coordination, decompose
  the operation, or coordinate once at a late point. Leaving the design as it
  is also remains available. Register these as alternatives before the variant
  is chosen.

## Application

1. The designer names the promised property and the coordination it forces.
2. The designer takes the promise's classification and the reason the
   stronger variant stays, inventories which consumers use the property and
   what each staying consumer needs, and completes the requirement change
   record.
3. The designer states the weaker promise, checks it against each opting-in
   consumer's need, and checks that weak calls commute with one another under
   it.
4. The interface's owner decides. Without that decision the move stays a
   proposal, and the unchanged interface remains the baseline.
5. The provider publishes the weaker variant as a new operation or flag beside
   the unchanged stronger one. A separate move then changes the implementation
   on the paths that only the weaker variant uses.

**Transition (conditional field).** Existing consumers are outside the change
and keep the stronger variant; nothing moves them. Consumers that the
classification allows move to the weaker variant one at a time, and each state
is a supported stopping state. Keep the coordination for the stronger variant
throughout. Retiring the stronger variant is not part of this move: it is a
new requirement change that drops a promise, and the
[weaken](entry-weaken-an-over-specified-promise.md) entry owns it, with this
publication as its transition.

## Result

**Contracts.** The provider guarantees the stronger promise, unchanged, and
the weaker promise for the new variant. Callers of the weaker variant rely only
on the weaker promise. The requirement record names the added variant, who
authorised it and which anomalies its callers may observe.

**Preserved obligations.** Every existing consumer's promise and outcome is
preserved, as are the operation's other results and errors.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Deliver the promised property to stronger-variant callers | Unchanged in the provider | Existing checks of the stronger variant |
| Coordinate operations to maintain the property | Unchanged for stronger-variant calls, which still observe every result, including the weaker variant's. Removed between weak-variant calls, where no party owes it | Inspection that the weaker promise demands no agreement between two weak calls |
| Keep results valid across both variants, such as unique identities | Unchanged in the provider; both variants share whatever the rest of the contract requires | Existing checks of the operation, run with calls of both variants |
| Deliver the weaker promise | Introduced in the provider | Tests of the weaker variant against implementations returning different acceptable choices |
| Choose a variant, and do not rely on the property when using the weaker one | Introduced for callers | Consumer inventory and caller review |
| Maintain two variants | Introduced in the provider | The variant list in the interface documentation |
| Keep promises derived from the property true | Unchanged for the stronger variant where they concern a strong call's own result; restated or excluded for the weaker one in the requirement record. A derived promise about shared state that weak calls also change is not kept by either variant, so the move does not apply until its own requirement change settles it | The derived-promise list, each marked own-result or shared-state |

**Costs and failure modes.** Two variants must be maintained, possibly
indefinitely. Callers must choose, and a caller that picks the weaker variant
but relied on the property breaks. A weaker promise that still demands
agreement among its callers leaves the weak calls coordinated. A staying
consumer whose need concerns shared state breaks though its own calls never
changed. If few calls can opt in, the move adds upkeep without relieving
contention.

## Check and recovery

Check **preservation** by confirming that stronger-variant behaviour and its
checks are unchanged, including when weak calls run alongside, that each
staying consumer's needed outcome, not only its calls' return values, still
holds then, and that each opting-in consumer's needed outcome holds under the
weaker promise. Test those
consumers against implementations that return different acceptable choices;
a consumer that fails when the choice varies falsifies preservation. These are
proposed checks, not results.

Check **improvement** by showing that the weaker promise lets two weak-variant
calls proceed without agreeing: under it they commute. The implementation that
exploits this is a separate move (application step 5), with its own check. The
permitted boundary is agreement between strong calls and all others, which
stays. Falsifiers are a pair of weak calls whose results must agree under the
weaker promise, a share of opting-in calls too small to reduce the
contention named in step 1, and a published weaker variant withdrawn on
recovery with no requirement record because no known consumer still uses it.

**Inverse/recovery.** Move opted-in consumers back to the stronger variant and
withdraw the weaker one; the stronger variant never changed, so nothing else
needs repair. Withdrawing a published weaker variant is itself a requirement
change on the owner's decision, whoever has moved back and even where no known
consumer still uses it, since the variant was published whoever used it; moving
every known caller back does not undo the publication.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | Nothing contends on the coordination, or the owner does not authorise the variant |
| `requires` | Classification of the promise by the calling process (DM C58; a process step, not an entry) | Every application; the classification, with the owner's retention decision for an incidental promise, decides whether the stronger variant stays, and the per-consumer use record decides who may opt in |
| `alternative-to` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | No consumer needs the property and its owner authorises retirement; that entry uses this publication as its transition |
| `alternative-to` | [Decompose a compound operation](entry-decompose-a-compound-operation.md) | The calls that do not need the property need only part of a compound operation |
| `alternative-to` | [Accumulate, then coordinate once](entry-accumulate-then-coordinate-once.md) | The property is required, but only by a later observer |
| `alternative-to` | [Keep the coordination](entry-keep-the-coordination.md) | Every caller needs the property |
| `inverse-of` | Withdraw the weaker variant (unlinked) | Opted-in consumers need the property after all |

## Evidence

**Origin.** Adapted from DM's C60 transformation. The routing predicates, the
weak-commutation and share preconditions, the requirement change record layout, the near
miss, the cases and the field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A strong guarantee that blocks a scalable implementation can be kept while an opt-in weaker variant is offered, leaving existing callers unchanged | DM C60 and DM-A row 53 and §3.2: Clements et al. 2013 (T+M), the lowest-descriptor promise and the `O_ANYFD` flag, with descriptor allocation partitioned per core. One survey's corpus (A only); one case |
| Whenever interface operations commute, they can be implemented to scale; commutativity suffices but may not be necessary | Clements et al. 2013, quoted in DM-A §1.3 |
| Two variants must then be maintained | DM C60's cost column; the survey states no failure case |
| DM-A reads the opt-in as C42's protection for existing callers | DM C42's notes and DM-A row 37; keeping it as a separate entry, for the case where the stronger variant stays, is new synthesis |
| Where existing callers depend on a stronger interface, offer the weaker one as an opt-in | DM-A §3.2, the third of five practices, which the survey infers from its cases |
| Classify the obligation before changing it | DM C58; owned by the calling process, not by this entry |
| Classification and permission to change are separate decisions | The existing-system path's design (`docs/specs/decomposition-existing-system.md` in the Grove repository, "Discover current behaviour, then decide its authority", citing ES §1.3 and §2.3). Applying it to keeping an incidental promise is our synthesis |
| The routing answers, the weak-commutation, staying-consumer and share preconditions, the retention record, the own-result/shared-state split of derived promises, the per-consumer use record, the boundary with weakening, the near miss and the requirement change record | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.6 row C42, §8.8 rows C58 and C60
and §4.4. Also used: `docs/research/decomposition-moves-b.md` M16 and its
obligation-kind table, and the underlying
`docs/research/decomposition-moves-a.md` rows 37 and 53 (§7),
§1.3's quotations of the scalable commutativity rule, §2.4's failed-first-design
table and §3.2's requirement-change cases and practices. Access here is
survey-mediated, not a fresh primary-source read. Short quotations are the
survey's quotations of its source, and no permission to reproduce primary
prose, code or figures is inferred from survey access.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported case remains source evidence only.

**Admission record.** Author of revision 1: the commissioned seed session
`seed-promise-revision-k156`. Author and admitter of revision 2: the
integration session `seed-promise-revision-k162`, acting under the
repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Author and admitter of revision 3: the integration session
`publication-scoping-incidental-label-c-k574`, integrating review
`publication-scoping-incidental-label-c-k573`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — the review
`seed-promise-revision-k161` read revision 1, and revision 2 was authored and
admitted by one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form.
`requirement-coupling` answers `either` because the mechanism does not depend
on the failure boundary; the source case is the `no` side and the `yes` branch
is labelled synthesis. `step-coordination` answers `yes`, because the stronger
variant keeps an ordering its promise requires. The triggered `requirement`
field and the declared `transition` field are present. The ticket near miss
tests the weak-commutation (well-formedness) condition; the contrast tests the
retention (preservation) condition. The leaf's one in-session reviewer
found the first draft's scope condition excluded the source case; the text
was revised before admission, and the focused review read it. The evidence
register holds the record.

**Revision record.** Substantive revision 3. The review
`seed-promise-revision-k161` found that revision 1's positive case broke a
staying consumer's need (a dense collection) and that its classification
precondition excluded the route's owner-retained branch. Revision 2 adds the
staying-consumer precondition and the own-result/shared-state split of
derived promises, carries the owner's retention decision apart from the
classification (stated in both routes' predicates), and replaces the positive
case; the routing answers and the weak-commutation condition are unchanged. Revision 1 had no recorded
application, so no exposure is carried. Consumers identify this text by its
enclosing VCS commit or export digest.

Revision 3, by `publication-scoping-incidental-label-c-k574` integrating
review `publication-scoping-incidental-label-c-k573` (the scoped follow-up on
this entry), repairs the recovery. The requirement field accounted for adding
the weaker variant and retaining the stronger one only, and the recovery
called withdrawing the published weaker variant a requirement change only
where consumers still use it, a condition that moving every known caller back
makes false without undoing the publication. The field now says the recovery
needs a record of its own whoever has moved and that the stronger variant's
staying offered retains that operation only, the Authorising owner line names
the weaker variant's owner and the withdrawal's own record, and the recovery
paragraph and a falsifier agree. The route, the preconditions, the Transition
and the obligations were read and left, and no quotation was added. Revision 2
had no recorded application, so no exposure is carried.

**Agent premise.** The human-era premise is that each extra variant is a
maintenance burden people must carry, which argues for one promise. If an
agent maintains both variants cheaply, that cost falls, but the callers' need
to choose correctly does not; agent callers that depend on observed behaviour
(DM-A's hypothesis on Hyrum's law) may pick the weaker variant and rely on the
property anyway. Both are hypotheses for the trials.

## Examples

**Invented positive case.** A document store promises that `create` returns
the lowest unused document slot in a collection. A fixture loader relies on
it: run against a fresh collection that nothing else writes to during its
run, its documents land in slots 0, 1, 2 and so on, as its recorded
expectations say. That need concerns only its own calls' results. Bulk
importers on several threads contend on the slot map for every insert, and
none of them uses the slot's position. The classification finds the promise
required, because the loader uses it, and the importers' use incidental. The
owner approves an opt-in `create_any`, returning "some unused slot" from a
per-thread range. The loader keeps `create` and its expectations are
unchanged; the importers move to `create_any` one at a time. Test importers
against an implementation that returns slots in varying order, and run the
strong-variant checks with weak calls alongside. Had a staying consumer needed
the whole collection dense, importers' scattered slots would break that need
though its own calls never changed: a shared-state derived promise, which
this move does not keep.

**Invented contrast.** A reporting service promises rows in insertion order.
Its only two consumers are a dashboard and an export job. Tracing their
observed use shows that neither uses the order, and the service's owner
classifies it as an incidental choice and approves retiring it. Adding an
unordered variant would keep a stronger variant nobody needs. This tests the
retention (preservation) condition, not the near miss's commutation: the
promise is not required and its owner authorises retirement, so weaken it
instead. Had the owner refused retirement, the move would apply on the
owner's recorded retention decision.
