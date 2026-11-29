---
id: move-a-decision-into-its-scope-of-control
substantive-revision: 2
title: Move a decision into its scope of control (stop returning flags for callers to act on)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [scope of control, remove control flags]
conditional: [transition]
---

# Move a decision into its scope of control

Adapted from row C3 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK1.3. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

A decision is made in one place and acted on in others: a unit returns a flag
or a status code, and each caller interprets it and does the same thing. Or
the same decision is made separately in several units. The move places the
decision in the unit whose control contains every effect that depends on it:
the decision moves up to a unit that invokes the affected units, or the
affected units are placed under the unit that decides (Stevens, Myers &
Constantine 1974, via DM C3).

## Selection

**Entanglement.** A decision and its consequences live in different units.
A lookup returns "not found, try the archive" and every caller then searches
the archive; an eligibility check is computed in the order screen and again in
the billing run. Changing the decision, or what follows from it, means
changing the decider and every interpreter. A caller that forgets to act on
the flag, or acts on it differently, is a defect nobody owns.

### Route: shared-decision

**Choose when:** A named decision is either computed in several units, or
computed in one and interpreted by callers that act on the result in the same
way; one unit can be placed so that every unit affected by the decision is
invoked by it, or under it; and that unit can make the decision with the
information it has. Check [the preconditions](#conditions), especially the
same-action condition and the reachable-effects condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The signals (returned flags; one decision made in several places) and
the two ways to move are Stevens, Myers & Constantine's via DM C3. The
same-action condition is synthesis.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. This move makes one unit the runtime decider
for every effect that depends on the decision, so each affected party is
reached through that unit's control at run time. Where evidence shows the
parties cannot be reached that way, the move is unavailable, and the `no`
stream's distributed alternatives apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent on the direction. Moving a decision
out of several callers into one unit brings responsibilities under one owner
and separates nothing. Placing the affected units under the deciding unit
changes the call hierarchy but divides no responsibility. When the decision
is extracted from a unit that also holds other responsibilities, into a new
deciding unit, a responsibility currently under one owner is separated, and
the current-unit regroup alternative is owed: merge the decider with the unit
that acts on its result. An unknown direction owes it conservatively.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: a unit returns a flag, status code or mode value, and
  every caller branches on it to do the same follow-up work.
- `shared-decision`: the same decision, with the same inputs and meaning, is
  computed in two or more units.
- `shared-decision`: changing what follows a decision requires changing
  units the decider does not invoke.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The decision is one decision: same inputs, same meaning and one reason to change | Well-formedness | Trace each site to the rule it implements. Sites that coincide in value but serve different rules are not one decision; do not merge by spelling |
| Callers that interpret the result act on it in the same way | Quality | List each caller's follow-up. A caller that uses the result for its own, different purpose is making its own choice, which is not excess burden; leave it with the caller |
| Every affected unit can be invoked by, or placed under, the deciding unit | Well-formedness | Draw the call hierarchy after the move. An affected unit in another process or party that cannot be reached within its bounds routes the concern to the `no` stream |
| The deciding unit has the information the decision needs | Well-formedness | If the inputs live with the callers, they must be passed in explicitly; see [make inputs explicit](entry-make-inputs-explicit.md) |
| The callers' and the affected units' observable behaviour is preserved | Preservation | Compare outputs on the same inputs, including the branch each flag value selected |
| The owners of the deciding unit and of the callers accept the new hierarchy | Authority | A published operation that returns the flag keeps returning it until its consumers move; see the transition below |

**Contraindications and alternatives.** If the decision is a changeable
representation or formula that many units consult rather than a choice that
selects follow-up work, [hide it behind one owner](entry-hide-a-changeable-decision.md)
instead. If callers need the result to make their own different choices, the
result is a necessary interface value and the move does not apply. If the
follow-up is a protocol every caller repeats, such as check, act and clean up,
[assign the obligation to its authority](entry-assign-obligation-to-its-authority.md)
may be the better description of the fix.

**Near miss.** An address validator returns "valid", "fixable" or "invalid".
The checkout screen asks the customer to correct a fixable address; the bulk
import job logs it and continues; the fraud check scores it. A designer moves
"what to do with a fixable address" into the validator, which now needs to
know about screens, logs and scores. The three callers were not acting on the
result in the same way; each was making its own choice. The distinguishing
fact is the same-action condition. The validator's result stays in its
interface.

**Forces.** Callers stop interpreting flags, and the decision and its
consequences change in one place. The cost the source records is a reshaped
call hierarchy (DM C3). The deciding unit must be able to reach every
affected unit, which ties them together at run time, and a decider that
reaches too many units becomes a hub that knows each of them. The survey
states no failure case for this move (DM C3); that is an absence of evidence,
not a finding that it never fails.

## Application

1. The designer names the decision and lists every site that computes it and
   every caller that interprets its result, with the follow-up each performs.
2. The designer removes from the list callers whose follow-up differs; they
   keep the result.
3. Choose the direction: move the decision up to a unit that already invokes
   every affected unit, or move the affected units under the deciding unit.
4. Move the follow-up into the deciding unit one caller at a time, keeping
   each caller's behaviour identical, and delete the duplicate decision sites.
5. Record the decision's owner and the units it now controls.

**Transition (conditional field).** When the operation that returns the flag
is published, it keeps returning the flag for consumers outside the change,
while internal callers move to the new operation that acts on the decision
itself. The supported stopping state keeps the published flag; retiring it is
a separate contract change, not part of this move, and would drop a published
outcome.

## Result

**Contracts.** One unit makes the decision and performs, or directs, every
effect that depends on it. Internal callers no longer receive or interpret a
flag for it. Duplicate decision sites are gone.

**Preserved obligations.** Preserve every caller's and affected unit's
observable behaviour.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Make the decision | Moved from its several sites to the deciding unit | One site computes it |
| Perform the follow-up the decision selects | Moved from the interpreting callers to the deciding unit | Behaviour comparison on each flag value's scenario |
| Supply the decision's inputs | Retained with their current holders, now passed to the decider | The decider reads no caller state implicitly |
| Serve published consumers of the flag | Retained by the published operation | Consumers outside the change see the same flag |

**Costs and failure modes.** A reshaped call hierarchy (DM C3). A decider
that reaches many units accumulates knowledge of each. Moving a decision
whose callers act differently turns their legitimate choices into the
decider's burden, as in the near miss.

## Check and recovery

Check **preservation** by running each caller's scenarios, one per flag value,
before and after the move. These are proposed checks, not results.

Check **improvement** with one recorded change to the decision or to its
follow-up: does it now touch only the deciding unit? Falsifiers include a
change that still lands on a former interpreter, a new caller that
re-interprets a flag, and a decider that must change whenever an affected unit
does.

**Inverse/recovery.** Return the flag to the callers and move the follow-up
back; internal callers resume interpreting it. The published flag, kept
during the transition, means consumers outside the change see nothing.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | The shared thing is a representation or formula that units consult, not a choice that selects follow-up work |
| `alternative-to` | [Assign each condition to its authority](entry-assign-obligation-to-its-authority.md) | The follow-up is a check or protocol every caller repeats before or after a call |
| `requires` | [Make each part's inputs explicit](entry-make-inputs-explicit.md) | The decision's inputs live with the callers |
| `alternative-to` | Baseline: leave as is | Callers act on the result differently, or the decision is not expected to change |
| `alternative-to` regroup | [Merge the decider with the unit that acts on its result](entry-merge-units-that-change-together.md) | One caller, or a few under one owner, act on the decision, which nominate the merge for comparison; where that entry's whole predicate holds for the decider and those callers, putting them in one unit removes the flag without a new hierarchy, and these facts do not settle its test, reason, consumer or cluster conditions |
| `inverse-of` | Return the flag to the callers (unlinked) | The decider reaches too many units, or callers' follow-ups diverge |

## Evidence

**Origin.** Adapted from the combined research's C3 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Move a decision into its scope of control, rather than returning flags for callers to act on; or place the affected modules under the deciding one | DM C3 and DM-A row 3 and its move list report Stevens, Myers & Constantine 1974 (A: design argument); one survey's corpus, one source |
| Callers stop interpreting flags; the cost is a reshaped call hierarchy | DM C3's contract and cost columns; no failure case stated by the source |
| The same-action condition, the validator near miss, the hub cost and the `yes` routing answer | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The mechanism rests on one advocacy-level source read through one survey. The
entry is admitted because its signals and mechanism are stated there; its
contraindications and near miss are synthesis, and a trial or a fresh read of
the source may revise them.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.1 row C3; and the underlying survey
`docs/research/decomposition-moves-a.md` row 3 of its move table and the move
list that cites Stevens, Myers & Constantine 1974. Access is survey-mediated,
not a fresh primary-source read. No primary text is quoted.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-hidden-decisions-k145`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `yes` answer follows because the move makes one
unit the runtime decider for every affected party; the validator near miss
tests the same-action condition, distinct from the contrast's one-decision
condition. The evidence register holds the record. Author and admitter of revision 2: the maintenance session `merge-imperative-b-k579`, a child of `merge-inverse-whole-predicate-k242`, acting under the repository owner's commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf, self-admitted in the same way.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup alternative in Relations; no claim changed. Substantive revision 2, by `merge-imperative-b-k579` under `merge-inverse-whole-predicate-k242` (classification record `docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material: the typed regroup row said that where one caller, or a few under one owner, act on the decision, putting them in one unit removes the flag without a new hierarchy, which states the result of merging on facts that are none of merging's tests. The row now names those facts as signals that nominate the merge for comparison, hands the choice to that entry's whole predicate and says that they do not settle its test, reason, consumer or cluster conditions. The Boundary effect's owed regroup, which nominates it, and the contraindications, which name no merge, were read and left. The routes, preconditions, near miss and other relations were read and left, and no quotation was added. Revision 1 had no recorded application, so no exposure is carried.

**Agent premise.** The source's argument concerns human readers following a
call hierarchy. An agent caller that re-derives a flag's meaning from
surrounding code may interpret it inconsistently across sites, which would
favour the move; that is a hypothesis for the trials, not documented evidence.

## Examples

**Invented positive case.** A library catalogue's lookup returns "held
elsewhere" when a title is at another branch, and the loan desk, the online
reservation form and the holds queue each respond by requesting a transfer.
Move the transfer request into a "request title" operation that the three
callers use, which looks the title up and requests the transfer itself. Compare
each caller's outcome for a title held locally, elsewhere and nowhere.

**Invented contrast.** A courier's pricing module surcharges parcels over 20
kg, and the depot's staffing module assigns two handlers to parcels over 20
kg. A designer sees one decision made in two places. The thresholds coincide
but serve different rules: a carrier tariff and a lifting regulation, which
change for different reasons. Unlike the near miss, no caller interprets a
flag; the one-decision condition fails. Leave both rules where they are.
