---
id: deprecate-with-enforcement
substantive-revision: 3
title: Deprecate with enforcement, then turn down
kind: enabling
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [deprecation and turndown with enforcement, compulsory deprecation, finish the migration yourself]
conditional: [transition, requirement]
---

# Deprecate with enforcement, then turn down

Adapted from row S24 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.4 in the Grove
repository), which the synthesis carries as row EK11.23. The cases below are
invented; they are neither executions nor results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to. The skill's existing-system path owns the retirement record
(what goes, its owner, the removal evidence and the ratchet against new uses)
and the recovery rules this entry relies on.

The move is how an old form's removal gets done when its consumers will not
all move on their own. The old form may be an interface form, a code path, an
API, a service or a whole system, and a destination already serves its
consumers' uses. An owner is staffed to finish. New uses are blocked, and the
owner finds the remaining dependants. The owner then moves the long tail of
consumers itself instead of waiting for them, and turns the old form down
once the removal evidence holds. Advisory deprecation, which announces the
end and waits, "will never organically finish" (Wright 2020 ch. 15, via ES
§3.4).

## Selection

**Entanglement.** A transition has built its target, but the old form is
still in use. Its consumers are many, owned by others and busy with other
work, and some are not known at all. The target cannot be reached while they
depend on the old form, and waiting for each of them to move has not
finished and will not.

### Route: transition-obstacle

**Choose when:** Reaching the target removes an old form that consumers
outside the change still use; a destination serves each known use;
consumers have not moved, or will not all move, on their own; a named owner
is staffed to find the dependants, block new uses and move the remaining
consumers; and each consumer the owner cannot change either moves itself in
the window or loses the use under a recorded authorisation. Check
[the preconditions](#conditions), especially the destination and the gaps in
the inventory.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
and failure mode; the predicate adapts S24's preconditions (an owning team;
discovery tooling), and the destination qualification is synthesis from its
preserved obligation ("Users migrated") and ES §4.5.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `transition-obstacle` question asks whether
externally held state or consumers must move to reach the target. The move
applies only where they must: its obstacle is dependants outside the change,
such as other teams' code and running services, clients released on their own
schedules or users of a published interface, that have not moved off the old
form. Google's deprecations inside one repository are this case, because the
callers belong to other teams. Where every caller is inside one change, the
`no` answer holds and the contract step of expand, migrate, contract serves.
That answer concerns whether consumers must move. It does not decide whether
the old form was published; a published old form's removal needs the
requirement record below on either route, whoever currently uses it.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The old form's owner serves it until turndown, and
each consumer changes only which form it uses. The deprecation owner, often
the same party, owns the migration and the turndown step, not the old form's
service. Moving the long tail shifts that migration work from the consumers'
owners to the deprecation owner, which concentrates an obligation rather than
separating one. No current grouping is separated, so no regroup is owed.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it,
except the planned outages, which apply only to runtime dependants, and the
requirement record, which applies wherever the old form is published, even
when every known consumer is inside the change or none is known.

**Signals:**

- `transition-obstacle`: an old form was announced as deprecated long ago,
  and its use has levelled off rather than fallen to zero.
- `transition-obstacle`: a replacement is in service, but the old form
  cannot be switched off because nobody knows everything that still calls it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| A destination serves each known use of the old form, or that use's loss is authorised and recorded (for a published form, under the requirement change below) | Preservation | Map each inventoried use to the destination and check it there. A use with no destination fails at turndown; build it in the destination first, or record its authorised loss |
| Dependants are inventoried through code indexes and runtime logs, and the gaps in what those can see are named | Preservation | Record the sources searched and what they cannot see. A dependant outside the inventory surfaces only at turndown, as a failure |
| For runtime dependants, the operators and the old form's owner authorise planned outages, announced in advance and of increasing duration, before turndown | Authority | Record the authorisation and each outage's window and stop rule. An outage of a published form refuses service its interface offers, so unless its published availability promise already allows that window, the requirement record names the outage as dropped and the owner's decision precedes the first one. Google finds dependants it did not know about this way (Wright 2020 ch. 15, via ES §4.5) |
| A named owner is staffed to finish: to block new uses, move the consumers that do not move, and turn the old form down | Authority | Name them and the staffing before compulsory deprecation starts. Without them the move reverts to advisory deprecation |
| New uses of the old form can be blocked where they are added | Preservation | The existing-system path's ratchet against new uses. A use added after the inventory surfaces only at turndown, as a failure |
| Each remaining consumer can be changed by the deprecation owner, with its owner's review, or moves itself within the window | Authority | Name, for each consumer, who changes it. A released client or device no one can change loses the use at turndown, which needs the authorisation below |
| Where the old form is published, its owner authorises ending each published element the deprecation ends: its offer to new users, a support window it stated, and its turndown | Authority | The requirement change record below, with the owner's recorded decision. It is needed even when every known consumer has moved or none is known, and calling the form incidental does not bypass it. Without the decision, keep the old form behind a compatibility boundary |

**Contraindications and alternatives.** If consumers move at their own pace
and the inventory is complete, the contract step of
[expand, migrate, contract](entry-expand-migrate-contract.md), with its owner
and removal condition, is enough; a published old form needs the same
requirement record there. If some consumers will never move and the
owner accepts carrying the old form,
[contain compatibility at a boundary](entry-contain-compatibility-at-a-boundary.md).
If no one can be staffed to finish, leave the design as is and say so:
Larson warns that a migration left partly finished makes people "exceedingly
suspicious of participating in the next" (Larson 2018a, via ES §3.4).

**Near miss.** A company deprecates its old reporting interface in favour of
a new one. An owner is named, a date is set and planned outages are
scheduled. It looks like every consumer can be moved. But the new interface
has no counterpart to the old one's bulk export, which the finance team's
month-end job uses. The distinguishing fact is a use with no destination,
which fails the destination (Preservation) precondition: enforcement would
break that job. Add the export to the new interface first, or record its
loss.

**Forces.** The transition finishes, and the old form's upkeep ends. The
cost is a staffed team (ES S24) and the review load its changes put on
consumers' owners (Wright 2020 ch. 22, via ES §3.4). A planned outage can
break a dependant that matters; that risk is our inference, not a reported
result. Google's chapter concludes that evolving a system in place is
"usually cheaper" than replacing it once turndown costs are counted; ES §13
notes that its context is turndown inside a monorepo, and records a
practitioner survey that disagrees.

## Application

1. The designer names the old form, its destination and the use map, and
   the owner names the deprecation's owner and staffing. The existing-system
   path's retirement record lists what goes and its removal evidence.
2. **Compulsory deprecation.** The owner announces the end date and blocks
   new uses with the path's ratchet against new uses. Where the old form is
   published, blocking new uses and an end date earlier than its stated
   support window end published offers, so the requirement record drops them
   with the owner's decision first; announcing the deprecation alone does not.
3. **Find the dependants.** Search code indexes and runtime logs. For runtime
   dependants the logs may miss, run the authorised planned outages, each
   longer than the last. A published form's outage ends its availability
   for the window unless its published promise allows it, so the requirement
   record and the owner's decision come before the first outage. Each dependant an outage surfaces joins the
   inventory, and the outage ends by its stop rule.
4. **Finish it yourself.** The owner moves each remaining consumer it can
   change to the destination, by automated change where possible, with the
   consumer owner's review. Each move is checked by that consumer's tests.
   A consumer no one can change either moves itself in the window or loses
   the use at turndown under the recorded authorisation.
5. **Turn down.** When the retirement record's removal evidence holds, and for
   a published form the requirement record is complete with its owner's
   decision, even when every consumer has moved or none is known, the owner
   removes the old form, the transformation code between it and the
   destination, and the ratchet. Turning down a published form drops it, so
   the moves never decide whether a record is owed.

**Transition (conditional field).** Stopping states: before the change;
advisory deprecation, which is operable but not a state that finishes; and
compulsory deprecation with new uses blocked, which is operable while the
tail is moved. For a published old form the compulsory state is entered only
once the requirement record has dropped the offers it ends. A planned-outage
window is temporary. It is not a stopping
state, because its stop rule ends it; for a published old form each outage
is run only after the requirement record covers it. After turndown the state is operable.
The compulsory state may be held, but only as a decision recorded against the
target. Once the tail stops shrinking it is a stalled transition, and the
owner either finishes or records the old form as a permanent boundary. The
deprecation owner owns the tail's migration and the turndown, including the
transformation code between the old form and the destination (ES S24) and
the ratchet, which go with it. The removal condition says when the owner may turn down: the retirement
record's removal evidence, including a final planned outage, for runtime
dependants, that surfaced no unknown dependant, and for a published old form
the complete requirement record. It never says whether a record is owed:
turndown drops a published form whoever has moved. Before turndown, the old form
can be returned to service under the existing-system path's recovery rules.
After turndown, restoring it is a new deployment, and state written only in
the destination stays there.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory where the old form is
published: when blocking its new uses, ending a support window it stated, a
planned outage beyond what its published availability allows, or turning it
down stops its owner offering a published element. It is mandatory
even when every known consumer is inside the change or has moved, or none is
known, since the promise was published whoever currently uses it; removing a
published form is a drop even after every consumer moved. Where the old form
was never published, record that finding instead and leave the rest empty;
an unpublished use's authorised loss is recorded in the retirement record.
Keep the record with the campaign's requirement record, apart from the
decomposition work, so that turning down a published form does not pass for a
simplification.

- **Current promise:** the old form's published contract and any support
  window stated for it.
- **Proposed revision:** the destination's contract, with the old form named
  as dropped at turndown, and any new-use offer or support window it stated
  named as dropped where the deprecation ends it earlier, and each planned
  outage's window named as dropped availability unless the published promise
  allows it.
- **Classification:** whether the old form is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), and the evidence. Calling a published form incidental
  does not bypass its contract owner: any still-published promise needs that
  owner's decision. Only an evidenced never-published incidental choice, or an
  authorised revision, lets this branch proceed. An owed never-published
  outcome still needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each inventoried consumer, and the named gaps in
  what the inventory can see; or the finding that none is known, which does
  not retract the promise.
- **Authorising owner:** the party who owns the old form's published contract,
  and the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** keep the old form behind a
  compatibility boundary, or leave the design as is. Register these as
  alternatives before the revision is chosen.

## Result

**Contracts.** Until turndown the old form serves its contract, and each
moved consumer relies on the destination, except an offer to new users, a
support window or an availability interval that the requirement record has
dropped: during an authorised outage the form exists but does not serve. After
turndown only the destination serves. Where the old form was published, the
requirement record names it as dropped, with any offer or window ended earlier
and each outage's interval, and who authorised each, whether or not a known
consumer remained.

**Preserved obligations.** Every consumer's behaviour through the form it
uses, while that form exists and outside any dropped outage interval; after
its move, through the destination.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Serve the old form's contract | Unchanged, by its owner, until turndown, except an offer to new users, a support window or an availability interval that the requirement record has dropped; each is dropped on the owner's recorded authorisation with no preservation credit, even if the form is restored before turndown. A planned outage that the published availability promise allows drops nothing. Then removed where the old form was never published; dropped where published, even when every caller has moved or none is known, on the owner's recorded authorisation, with no preservation credit | The old form's tests while it exists, outside each authorised outage's interval; the retirement and requirement records before each ratchet or outage and at turndown |
| Find the dependants | Introduced for the deprecation owner | The inventory against logs and each outage's result |
| Block new uses | Introduced for the deprecation owner | The ratchet's check |
| Move the long tail of consumers | Moved from each consumer's owner to the deprecation owner, with the consumer owner's review | That consumer's tests on the destination |
| Turn the old form down | Introduced for the deprecation owner | The old form is absent and receives no traffic |

**Costs and failure modes.** A staffed team and enforcement (ES S24). Review
of many small changes lands on consumers' owners (Wright 2020 ch. 22, via ES
§3.4). An outage can break a dependant that matters (our inference). Turning
down a published form drops it, even where every consumer has moved or none is
known, so the owner's decision is a cost of the move. Advisory deprecation
that never finishes leaves orphaned systems (ES S24), and interim systems in
large programmes became permanent (NAO 2011, via ES §4.5).

## Check and recovery

Check **preservation**: each moved consumer's tests pass on the destination,
and each planned outage's stop rule held and, for a published form, ran only
within the interval the requirement record dropped. These are proposed checks,
not results.

Check **improvement**: the old form is gone, its serving code and upkeep are
gone, and no consumer calls it. Falsifiers include use that levels off above
zero after compulsory deprecation, a new use after the ratchet, a
dependant first found by turndown's failure, and a published old form turned
down, or its new-use offer, stated window or availability ended by a ratchet
or outage, with no requirement record
because every consumer had moved or none was known.

**Inverse/recovery.** Before turndown, return the old form to service under
the existing-system path's recovery rules, or end the compulsory status;
consumers already moved stay moved. After turndown,
restoring the old form is a new deployment, and state written only in the
destination stays there; a published form that was dropped returns only by a
new decision of its owner.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No destination serves the uses, or no one can be staffed to finish |
| `alternative-to` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | Consumers move at their own pace and the inventory is complete, or every caller is inside one change (a published old form needs the requirement record on either route) |
| `alternative-to` | Compatibility contained at a boundary: keep the old form permanently: [contain compatibility at a boundary](entry-contain-compatibility-at-a-boundary.md) (EK11.18) | Some consumers will never move, and the owner accepts carrying the old form |
| `requires` | The existing-system path's ratchet against new uses (retirement row; not a catalogue entry) | Every application; new uses otherwise grow the tail |
| `inverse-of` | Return the old form to service (unlinked) | Before turndown; after it, restoring the old form is a new deployment |

## Evidence

**Origin.** Adapted from ES's S24 transition strategy. The routing predicate
adapts S24's preconditions; its qualifications, the typed preconditions, the
near miss, cases and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A published retirement window is distinct from finding and moving dependants | MAP [Aggressive Obsolescence](https://api-patterns.org/patterns/evolution/AggressiveObsolescence), Problem/Solution/Example, via catalogue-evolution CE-20 (saved URL-matching primary summary; A). Consistent with the existing notice/window only. Deadline-only removal and the author's preference for an early date are not adopted; no destination inventory, staffed migration, new-use prevention, preservation check or authority follows. No numeric duration is imported |
| Advisory deprecation does not finish; removal needs an owner and enforcement | ES §3.4, §4.5 and S24: Wright 2020 ch. 15 (A), "Advisory deprecation … will never organically finish". Experience writing from one organisation |
| A reengineering pattern catalogue names the same gap in advisory deprecation | OORP, Deprecate Obsolete Interfaces (A): "Clients are free to ignore deprecation." (L928) and "It can be hard to decide when to really retire a deprecated component." (L936). Via the catalogue-moves register, CM-80, whose move is `expand-migrate-contract`'s; this row is evidence for the gap, not an alias. An independent strand from Wright 2020, of the same kind (A) |
| Unknown dependants can be found by planned outages of increasing duration before turndown | ES §4.5: Wright 2020 ch. 15 (A). One organisation's practice, described without data |
| An owning team finishes the long tail itself | ES §3.4: Larson 2018a (A), "finish it yourself"; Wright 2020 ch. 22 (R) on large-scale changes |
| Cheap generation of changes moves the bottleneck to review | ES §3.4: Wright 2020 ch. 22 (R); Nikolov et al. 2025 (R) |
| Transitions commonly fail to decommission the old form | ES §3.4: Cartwright et al. 2021 (R), organisations "unable to decommission any of their legacy stack"; Calçado 2015 (R); ES §4.5: NAO 2011 (R) |
| Evolving in place is usually cheaper once turndown costs are counted | ES §4.5 and §13: Wright 2020 ch. 15 (A), in the context of turndown inside a monorepo; disputed by Fritzsch et al. 2019 (M). Cited as a cost to weigh, not a verdict |
| The destination and changeable-consumer qualifications, the `yes` answer and the published-form branch | New synthesis from those sources and the requirement-field pattern of `expand-migrate-contract`; no measured retrieval or application result |
| Blocking a published form's new uses, ending its stated window, an outage beyond its published availability, or turning it down drops those published elements whoever has moved, restoring the form after an outage restores no credit for the interval, and the removal condition says only when the owner may turn down | New synthesis: the guide's Conditional fields rule and the spec's `dropped` disposition applied to this entry's transition; no source quoted, no efficacy claim |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/existing-system-recomposition-a.md`, §3.4, §4.5, §5.4 row S24
and §13, and the synthesis `docs/research/decomposition-synthesis-a.md`
§8.2 row EK11.23. The classification categories are DM C58's, as the admitted
requirement entries state them. Access here is survey-mediated, not a fresh
primary-source read. No primary text is quoted beyond the survey's short
quotations, and no permission to reproduce primary prose, code or figures is
inferred from survey access.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-80,
from OORP's full text. The quotations are the register's, which it checked
against its saved source text. OORP is CC BY-SA; its wording is quoted, not
adapted.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported uses remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-completion-gates-k177`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `yes` answer follows because the move's obstacle
is dependants outside the change, and callers all inside one change are
expand, migrate, contract's contract step; the `requirement` field is scoped
to a published old form. The bulk-export near miss tests the destination
(Preservation), distinct from the contrast's retirement authority. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `seed-edge-interception-k183` linked the now-admitted
contain-compatibility-at-a-boundary entry (EK11.18) in the permanent-boundary
`alternative-to` row and its contraindication, keeping the condition; no claim
changed. An editorial change by `moves-transition-k197` added OORP's statement
of the advisory-deprecation gap, from the catalogue-moves register's CM-80, as
evidence for the first claim. No claim changed.

Editorial evidence by `evolution-production-versions-k512` adds CE-20's
notice/window consistency support only. Substantive revision 1, its admission
and untested standing remain. Source-access limits, policy disposition and
old/new locator mapping: `docs/catalogue-evidence/evolution-production-versions-k512.md`
in the Grove repository. No alias, route or enforcement duty changes.

Substantive revision 2 is material: the requirement field is keyed on
publication, not on consumers outside the change, and holds even when every
known consumer has moved or none is known; the Classification states that a
still-published promise needs its contract owner's decision whatever its
label. The route rationale, the authority precondition, Application steps 2
and 5, the Transition, the Contracts, the obligation row, costs, falsifiers,
recovery and positive case agree, and blocking new uses, ending a stated
window or a planned outage of a published form is dropped before turndown. Route, question
revision, aliases and relations are unchanged, and no source support changes.

Substantive revision 3 is material (review
`publication-scoping-compat-forms-review-k560`, F2): the Result no longer
credits preservation across a dropped outage. Contracts, Preserved
obligations, the serving obligation row and its check, the preservation check
and the evidence claim now treat an availability interval as dropped, with no
credit even if the form is restored before turndown, beside a new-use offer and
a support window. Route, question revision, aliases and relations are
unchanged, and no source support changes.

**Agent premise.** The human-era premise is that advisory deprecation leaves
the moving to each consumer's owner, and so "will never organically finish"
(Wright 2020 ch. 15, via ES §3.4). Documented evidence: at
Google the long tail became machine work through large-scale change tooling,
and with LLM-assisted migrations review became the bottleneck (Wright 2020
ch. 22; Nikolov et al. 2025; ES §3.4, S24). Hypothesis: agents make moving
the tail cheap, and discovering dependants remains the constraint (ES S24).

## Examples

**Invented positive case.** A payments company replaced its old
card-tokenising service two years ago, and use of the old one levelled off
at a few percent of calls. An owner is staffed, and the service's published
interface is the one that carried a new-client offer and a stated availability.
The owner's recorded decision names the end of that offer and the outage
windows, and only then are new client registrations to the old service
refused. Logs name most remaining callers, and the owner
changes those callers' code with each team's review. Announced outages of
one, four and twenty-four hours follow; the first two surface two batch jobs
nobody had listed, which are moved, and the last, spanning month-end,
surfaces none. The service's published interface is dropped by turndown even
though every caller has moved, so its owner's recorded decision covers that
too. The owner records the retirement, and it is turned down. Check that the outage windows included every scheduled job's run
before trusting the last one's silence.

**Invented contrast.** A mapping company's old public tile format still
serves thousands of offline devices that no one can update. The new format
serves every use, and a team is staffed. But those devices cannot move, so
turndown would drop their use, and the format's owner will not authorise
that. Unlike the near miss, a destination exists; what fails is the
retirement authority. Keep the old format behind a compatibility boundary
instead.
