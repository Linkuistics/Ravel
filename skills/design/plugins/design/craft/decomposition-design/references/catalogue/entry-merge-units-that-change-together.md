---
id: merge-units-that-change-together
substantive-revision: 5
title: Merge units that change together (inline a class, collapse a hierarchy, remove a middle man)
kind: inverse
entanglements: [over-split]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [inline class, collapse hierarchy, remove middle man, shotgun surgery remedy, merge co-changing units, one pile, one pile as an interim step, merge bounded contexts, merge endpoints, merge components, merge component responsibilities]
conditional: [transition, requirement]
---

# Merge units that change together

Adapted from rows C66 and C68 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as rows EK9.2 and EK9.4, with the merge criteria and two-sided tests of
the design-iteration survey (DI: `docs/research/design-iteration.md` §9.4 and
§13.2). The cases below are invented; they are neither executions nor results.
Selection comes first: read the route, its preconditions and the near miss
before the application. The [guide](guide.md) owns the vocabulary, questions
and counter-move rules this entry answers to.

Two or more units are separate, yet a change that concerns one keeps
requiring a change to the others, or understanding one requires reading the
others. The boundary between them hides less than it costs: the callers and
the maintainers must hold both sides in mind anyway. The move puts the units
under one owner, by folding one into the other or by merging both into a new
unit, so that one change is made in one place. Beck & Fowler's remedy for
shotgun surgery is this merge: "Often you can use Inline Class (154) to bring
a whole bunch of behavior together. You get a small dose of divergent change,
but you can easily deal with that" (Beck & Fowler 1999, via DM-A). The same
row carries two neighbours, collapsing a hierarchy whose levels add nothing
and removing a middle man that forwards its work, with a different
justification: there the units share no decision at all, and the boundary
hides nothing. The interim form, merging everything into one pile until the
right seam shows (row C68), is the same merge when that seam is not yet known.

Where none of the merged units, nor any operation, option, type, callback,
ordering or stored form that crosses their boundary, was ever published, and
every unit that uses them is inside the change, the move keeps every promise.
Where none was published but a user outside the change uses one, no record is
owed, and the transition keeps that form until the user has moved.
Where one was published, a merge that ends it, by retiring the old interface,
deleting a middle man's operations, or changing a guarantee that the combined
unit now owns, stops the owner delivering a published outcome, whether or not a
known consumer still uses it: publication and the current consumer inventory
are different facts. That branch earns no preservation credit for what it ends
and proceeds only once its [requirement change](#requirement-change) record is
complete. A retained forwarder exempts only the elements it still delivers
unchanged.

The evidence is advocacy-level for the mechanism: one survey's corpus, and the
move catalogues that name the merge as the inverse of their splits. The
one measurement that bears on it does not measure it: Palomba et al. 2018
found the middle-man smell in 30% of 395 releases and report expecting, but
not measuring, higher change-proneness from removing one (DM row C66).

## Selection

**Entanglement.** An invented tournament tool has a bracket unit, which holds
the match structure, and a seeding unit, which decides where each entrant is
placed. Every rule change, for example byes when the entrant count is odd,
touches both. To follow how a bracket advances, a reader must open the seeding
unit's placement code, and each unit's tests need the other's fixtures. The
interface between them is nearly as long as the work either does.

### Route: over-split

**Choose when:** Two or more named current units are joined by a boundary that
imposes more knowledge or coordination than it hides, shown by at least one of
the tests in [the preconditions](#conditions): a common change touches them
together, one cannot be understood without reading the other, they always
release, scale and are owned together, or every operation of one unit only
forwards to the other's, so that the unit has no operation of its own. One owner can hold the combined responsibilities, and no
isolation, trust, scaling or independent-ownership need justifies keeping the
boundary. Check the preconditions, especially the justification and
independence-of-consumers conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The remedy for shotgun surgery, lazy or speculative units and
delegation is Beck & Fowler's, via DM C66. The two-sided tests are DI §9.4's
(Ousterhout's conjoined units, interface complexity, and co-change,
co-release, co-scaling, shared security domain or one owning team) and the
merge criteria are DI §13.2's. Using them as this entry's route conditions is
synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `over-split` question asks whether the current
units share one changeable decision or invariant. The merge applies in both
cases. When they do share one, as in shotgun surgery, the merge puts that
decision or invariant under one owner: the `yes` branch. When they share none,
as when one unit only forwards to another, the boundary hides nothing and the
merge removes the forwarding: the `no` branch, the question audit's "forwarding
layers hide no shared decision" (`docs/specs/decomposition-catalogue-routes.md`).
No supported implication ties the move to one answer, and a reader who cannot
settle the question needs both branches.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The units are already separate, and the move
combines their responsibilities under one owner; it separates nothing from its
current owner, so the current-unit regroup counter-move is not owed. It is
itself the regroup that entries whose Boundary effect separates name as their
counter-move.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `over-split`: one common change, such as a new rule or field, edits several
  units, and the edits rarely occur apart (shotgun surgery).
- `over-split`: understanding how one unit works internally requires reading
  the other's code (Ousterhout, via DI §9.4).
- `over-split`: a unit's operations mostly forward to another unit's, or a
  layer or class exists only for a level of a hierarchy that nothing uses.
- `over-split`: the units always release together, are run by one team and
  are never scaled apart, and the interface between them is nearly as
  complicated as the work it separates.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| At least one two-sided test is met for the named units, by a recorded observation and not by their spelling or size | Well-formedness | Cite the changes or scenarios in which the units changed together, or the reading trace that needed both, or the release, scaling and ownership record, or the list of one unit's operations with what each calls, showing that every one only forwards to the other's (DI §9.4, §13.2). A unit with an operation of its own does not meet the forwarding test, whatever share of its operations forward; removing the forwarders of such a unit while it stays is not this move. Where the unit is a server that is mostly forwarders to one delegate, [hiding a delegate behind its server](entry-hide-a-delegate-behind-its-server.md#inverse-recovery) names that removal as its structural recovery. Co-change is a process observation, and a new design has no history: use stated change scenarios or return the question |
| The reason the boundary exists is named, and it no longer holds or never applied | Quality | Ask why the units were split: a team line, a scaling profile, a trust boundary, an inherited assumption. The first cut often imported an assumption from another context (DI §13.2). A live isolation, trust or independent-scaling need is a reason to keep the boundary |
| Other consumers of each unit do not depend on it staying apart | Quality | List the units that use each side. If a third party uses only one side and changes for its own reasons, merging drags it into the combined unit, and the shared decision should be [hidden behind its own owner](entry-hide-a-changeable-decision.md) instead |
| One owner can hold the combined unit's responsibilities, and a published element the merge ends may be dropped | Authority | Name the owner, and record that the owners of both units accept the merge. Where the units belong to different teams, the change is an ownership change, not a code change. Name, from each unit's own published interface and not from the consumer search, whether the unit, its operations and options, its subtype relation, the callbacks, events or order of steps that cross the boundary, and any stored form it writes are published. Where the merge retires a published form or ends a published guarantee, that element's contract owner decides and the [requirement change record](#requirement-change) is completed first, even when every known consumer's owner has moved or none is known |
| The units' combined observable behaviour is preserved | Preservation | Run the units' external operations on the same inputs before and after each fold, and compare. A published element that the merge drops is not compared for preservation; the requirement record states it as dropped |
| The merged unit does not join a larger coupled cluster | Quality | Count what the combined unit now depends on and what depends on it. The cost driver is the largest coupled cluster, which over-splitting and under-splitting can each produce (DM §5.3); a merge that swallows a third unit's entanglement has moved the problem |

**Contraindications and alternatives.** If only one decision is shared and
the units have other, independent reasons to exist, give that decision one
owner and keep the units:
[hide the changeable decision](entry-hide-a-changeable-decision.md). If the
units change together and are also needed apart, for isolation, independent
scaling or a trust boundary, keep the logical boundary and consolidate only
the deployment: [consolidate the deployment and keep the logical
boundary](entry-consolidate-deployment-keep-the-logical-boundary.md). If the units were split by the kind of code and each real
change touches every part, merging is right, but check that the parts do not
merely need a stated interface: a merge that leaves the combined unit
serving unrelated reasons for change is the opposite fault, and
[splitting by reason for change](entry-split-by-reason-for-change.md) then
applies. If the only reason to collapse a hierarchy of variants is the speed
of its dispatch, the evidence is one micro-benchmark (Muratori 2023, X, via
DM-A §2.2 and DM C29) and none of the two-sided tests is met: measure the
actual path first, and treat the collapse as a performance change, not as this
entry's route. If the boundary is unproven either way, leave it, because the
survey's counter-position is that over-splits "can always be inlined" (Martin,
via DI §9.4).

**Near miss.** An invented shop has a price-display unit and a currency
conversion unit. Every new currency touches both, and a designer proposes
folding the converter into the display unit. It looks like the entanglement:
two units change together. But settlement, tax and reporting also use the
converter, and they change for their own reasons and never with the display.
Folding it in would make each of them depend on a display unit. The
distinguishing fact is the independence-of-consumers condition: the boundary
still hides the conversion decision from consumers other than display, so the
merge fails and the decision needs one owner instead.

**Forces.** One change is made in one place and a reader holds one unit in
mind. The price is what the sources name: the merged unit can again change for
several reasons, "a small dose of divergent change" (Beck & Fowler, via
DM-A), and the survey records that a merge loses the isolation the boundary
gave when a deployment or trust need was real (DI §13.2). The move is easy to
undo when the units have not been mixed beyond recognition, which is Martin's
argument for erring towards decomposition, and its weight is disputed: the two
positions agree on the principle and differ on how to weigh entanglement
against decomposition (DI §9.4).

## Application

1. The designer records the two-sided test evidence for the named units and
   the reason the boundary was drawn, and confirms that no other consumer
   depends on the units staying apart.
2. Choose the merge shape. Fold the smaller unit into the one that holds the
   decision's other half; or, where the units are the levels of a hierarchy,
   fold the subclass into its parent; or, for a middle man, whose every
   operation forwards, redirect its callers to the delegate and delete the
   forwarders, and with them the unit, once step 6's record covers any that
   were published. Merge into a new unit
   only when neither unit is a natural home. Where the pieces were split in a
   way that hinders understanding and the right seam is not yet visible, merge
   every piece the reader must hold together into one pile as an interim, and
   wait for the seam to show ("Better to wait for that inspiration than jam
   an abstraction in there", Beck 2025, via DM-A). The source states no cost
   or failure case for the interim, so treat it as a bounded probe and record
   the observation that would show a seam.
3. Move the behaviour one operation at a time, keeping the units' external
   behaviour identical after each step. Keep each duplicated name and option
   that is published until step 6 allows it to go, and each that only a consumer
   uses until that consumer has moved.
4. Where the two units held copies of the same fact or decision, remove the
   copies, so the combined unit holds it once.
5. Record which reasons for change the combined unit now answers to, so that a
   second, unrelated reason is noticed and the split-by-reason question is
   asked again (DM C2).
6. Where a unit, an operation or option, a subtype relation, a callback or
   event, an order of steps or a stored form of the merged units is published,
   the owner keeps it, through the forwarder or unchanged in the combined unit.
   It retires a published form, or changes a published guarantee such as the
   order or visibility of the steps that crossed the boundary, only after the
   requirement record drops that form or guarantee with its contract owner's
   decision, even when every known consumer's owner has moved or none is known.
   Retiring a middle man's published operations is the same retirement. Where
   nothing of the kind was published, the record states that finding instead.

**Transition (conditional field).** Where a merged unit is published, such as
a class other code or another system imports, keep the old interface as a thin
forwarder over the combined unit until each consumer has moved, or indefinitely
if consumers need it. The forwarder is the middle man this entry removes. The
supported stopping states are the forwarder beside the combined unit, or the
combined unit alone. The end condition says when the owner may retire the
forwarder: each consumer's owner has confirmed the move, and the requirement
record that drops the published interface is complete with its contract owner's
decision. Retiring a published form drops it whoever has moved, so the
confirmation never decides whether a record is owed. Where state is stored per
unit, the merged unit owns a migration of both stores, and the units' tests move
with their behaviour. A stored form that other parties read is retired on the
same end condition.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move retires a
published form of the merged units, or ends a published guarantee that the
boundary gave: the old interface or type of a merged unit, an operation or
option it offered, its subtype relation or extension interface, a callback,
event or order of steps that crossed the boundary, a stored form it wrote, or a
middle man's published operations. It is mandatory even when every known
consumer of that element is inside the change or none is known, since the
promise was published whoever currently uses it. It covers each such element
separately: a retained forwarder exempts only the elements it still delivers
unchanged, and keeping the combined unit or one operation does not exempt a
published option, guarantee or form that the move ends. Retiring a published
form drops it; revising one guarantee of a form that stays offered, such as
the order, visibility or error mapping of what was a call across the boundary,
drops only that guarantee, and the record names which. Where the move ends no
published element, because none was published or each is delivered unchanged,
record that finding instead and leave the rest empty. Keep the record with the
campaign's requirement record, apart from the decomposition work, so that
dropping an element does not pass for a simplification.

- **Current promise:** each merged unit's published interface, with its
  operations, options, subtype relation, the callbacks, events and order of
  steps that crossed the boundary, any stored form, and what each guarantees,
  including a published isolation, scaling or trust promise the boundary gave.
- **Proposed revision:** the combined unit's interface, with each published
  form the merge retires named as dropped, each published guarantee it changes
  named with the guarantee dropped, and the point at which any forwarder ends.
- **Classification:** whether each dropped form or guarantee is a required user
  outcome, an external compatibility constraint, an incidental choice or a
  proposed revision, and the evidence. Calling a published form or guarantee
  incidental does not bypass its contract owner: any still-published one needs
  that owner's decision. Only an evidenced never-published incidental choice,
  or an authorised revision, lets this branch proceed. A published isolation,
  scaling or trust promise whose need still holds fails the justification
  precondition; one whose need no longer holds is dropped here, on its owner's
  decision.
- **Affected consumers:** each known consumer that imports the merged unit,
  calls a dropped operation or option, relies on a dropped callback, event or
  order, reads a dropped stored form, or calls a middle man, and whether it can
  use the combined unit or the delegate instead; or the finding that none is
  known, which does not retract the promise.
- **Authorising owner:** the party who owns the published interface's contract,
  and the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** keep the forwarder beside the
  combined unit with each published form and guarantee of the boundary still
  delivered, which is the first stopping state of the transition where the merge
  ends none of them, since a forwarder does not by itself keep a guarantee the
  boundary gave, such as an order, a visibility or a separation; keep the
  published guarantee in the combined unit; or leave the units separate.
  Register these as alternatives before the revision is chosen.

## Result

**Contracts.** One owner holds the responsibilities of the merged units and
exposes one interface where two stood. Consumers of the removed boundary use
the combined interface or the retained forwarder; where a middle man is
removed, its callers call its delegate. What crossed the boundary as
a call is now an internal step that the owner may reorder, except where a
published order, visibility or error mapping fixes it, which the owner keeps
or drops through the requirement record.

**Preserved obligations.** Preserve every consumer's observable behaviour and
every published element while it exists. A published form the merge retires, or
a published guarantee it changes, is not preserved; it is dropped, as the
obligation rows say.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the units' shared decision or invariant consistent | Moved to the combined unit's owner, discharged inside one unit | The decision or invariant has one site; no other unit edits it |
| Provide each unit's operations to its consumers | Retained, now provided by the combined unit or its forwarder, while the forwarder or the combined unit's own operation stands | The units' external operations on the same inputs |
| Keep the interface between the units stable | Removed: the interface no longer exists. Where it was never published, nothing is dropped. Where a callback, event or order of steps across it was published, kept or dropped through the requirement record | No consumer or test names the removed interface, apart from a retained forwarder; the published interface; the requirement record where a guarantee was dropped |
| Offer each merged unit's published interface, and a middle man's published operations, to consumers outside the change | Where the forwarder or the combined unit keeps the old form, with each guarantee it still gives. Where it is retired, dropped on its contract owner's recorded authorisation with no preservation credit, whether or not a known consumer remains. Where nothing was published, nothing is dropped and the record says so | The published interface; the consumer inventory; the requirement record where a form was dropped |
| Isolation, scaling or trust separation the boundary gave | Where the need still holds, the merge is rejected. Where the need no longer holds but the separation was published, dropped for the units merged on its owner's recorded authorisation through the requirement record | Reject the merge if the record names a live need; the published interface; the requirement record |
| Keep the combined unit understandable as it grows | Introduced for the owner | The recorded reasons for change stay few; a new unrelated reason is flagged |
| Know the delegate of a removed middle man, and how to obtain and reach it | Introduced for each redirected caller, which discharges it; the middle man no longer owes it on their behalf | A change to which delegate serves the callers, or to how it is reached: each redirected caller changes, and is counted as the merge's cost, not as a falsifier |

**Costs and failure modes.** The units can again change for different
reasons, in "a small dose of divergent change" (Beck & Fowler, via DM-A). A
merge across an isolation or trust need removes that protection. Folding a
hierarchy or forwarder that other consumers still use breaks them silently if
the forwarder is deleted first. Retiring a published forwarder drops its form,
even where every consumer's owner has moved or none is known. The combined unit can become the large coupled
cluster that the split was meant to avoid, when it absorbs a third unit's
coupling. The direct evidence for the mechanism is advocacy and reported
practice; the measurement Palomba et al. report concerns how common the
middle-man smell is, not what removing it does.

## Check and recovery

Check **preservation** by running each unit's external operations on the same
inputs before and after each fold, including their error paths. These are
proposed checks, not results.

Check **improvement** with the next real or stated change scenarios that led
to the merge: does each now touch one unit? Falsifiers include a scenario that
still edits two places, a change unrelated to the first that lands in the
combined unit and forces a reader through its whole body, and a consumer that
must now depend on more than it uses, and a published forwarder or interface
retired, or a published option, subtype relation, stored form, error mapping,
order or visibility ended or changed, with no requirement record
because every consumer's owner had confirmed the move or none was known. A unit
that once needed two reviewers and still does has not gained.

**Inverse/recovery.** Split the combined unit again along the reasons it
answers to: [split by reason for
change](entry-split-by-reason-for-change.md), replaying the changes that
motivated the merge to find where the boundary belongs this time. The forwarder
kept for consumers makes recovery invisible to them. Recovery is safe while no
consumer has been migrated off a retained interface; after that, forward
repair replaces reversal. A published form that was retired returns only by a
new decision of its contract owner.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `inverse-of` | [Split by reason for change](entry-split-by-reason-for-change.md) | The merge undoes a split whose parts still change together, and the split's own recovery names this entry |
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | Other consumers depend on one side of the boundary, or only one decision is shared |
| `alternative-to` | [Consolidate deployment, keep the logical boundary](entry-consolidate-deployment-keep-the-logical-boundary.md) | The units change and release together but a scaling, trust or isolation need supports the logical boundary |
| `alternative-to` | Baseline: leave as is | The two-sided test evidence is forecast rather than observed, or the units' shared change is rare |

## Evidence

**Origin.** Adapted from the combined research's C66 transformation. The
routing predicate, the two-sided-test conditions, preconditions, near miss,
cases and field structure are our synthesis. They are not quotations or claims
that the cited authors endorsed this entry. No source code, diagram or long
passage is reproduced.

| Claim | Support and limits |
|---|---|
| Shotgun surgery is the inverse of divergent change and its remedy is a merge, accepting a small dose of divergent change | DM C66 and DM-A §1.4, §2.3 and row 58 report Beck & Fowler 1999 (A: a catalogue of refactorings from practice, no measurement) |
| Delegation and speculative generality are triggers: "half the methods are delegating to this other class. After a while it is time to use Remove Middle Man" | DM-A §2.3 reports Beck & Fowler 1999 (A). A trigger here is what the third signal observes. Half the methods delegating does not meet the route's forwarding test, which since revision 2 asks that every operation of the unit forward (the row below on the third signal's first half) |
| A split that hinders understanding can be undone by inlining everything into one pile, then finding the real seam; concerns are mixed for a while | DM C68 and DM-A §2.3 and row 60 report Beck 2025, "One Pile" (A/R: one practitioner's newsletter). DM's second source, Beck 2022, defines coupling and does not state the move; no cost or failure case is stated |
| Bring the information of a leaking split together in one place; combine entangled methods so that all the code is in one place | DM-A §1.4 reports Ousterhout's CS190 notes and Ousterhout & Martin 2024–25 (A) |
| A unit is entangled if understanding it requires reading the other's code, and interface complexity approaching what is hidden signals a split gone too far | DI §9.4 reports Ousterhout & Martin 2024–25 and Ousterhout 2021 (A; Moderate, contested) |
| Fine splits are merged again because the parts release together, scale alike, share a security domain, co-change or are run by one team | DI §13.2 reports Vogels 2023 (A), Istio (Box 2020, R), Monzo (Heath & Patel 2020, R), and Segment, InVision and Uber. Publication bias applies: the reasons transfer better than the frequency (DI §13.2) |
| The first cut often imported an assumption from another context | DI §13.2 (Istio operators, InVision's organisation chart, Twitter's core nouns): reported cases, the reasons of one organisation each |
| Erring towards decomposition is cheap because over-splits can be inlined; the two positions differ in weighting, not principle | DM-A §1.4 and DI §9.4 report Ousterhout & Martin 2024–25 (A). The survey adopts the narrower claim that cost follows the largest coupled cluster, which is neutral between the two directions (DM §5.3) |
| The middle-man smell is common (30% of 395 releases), and removing one is expected, not measured, to raise change-proneness | DM-A §1.5 and DM C66 report Palomba et al. 2018 (M). The paper does not measure the removal, and it finds no direct cause-effect between smells and fault-proneness |
| Smells added nothing to effort after controlling for size and changes | DM-A §1.5 reports Sjøberg et al. 2013 (X/M, abstract only, six developers); adjacent evidence, not evidence for this move |
| The merge is catalogued at the concept, bounded-context, component, API-endpoint and code scales, each time as the stated or paired inverse of that catalogue's split | The catalogue-moves register (CM-70 and §4) read Jackson's concept Merge, the dual of Split (NFM 2022 §3.1); Context Mapper's AR-7 Merge Bounded Contexts, the inverse of AR-2 to AR-5, where AR-2 and AR-3 "may need multiple merges to completely revert"; Stocker & Zimmermann's Merge Endpoints, the inverse of Extract Operation; the Kent HaRe catalogue's Merging, "defined in splitting"; and the SEI report's merge, "simply reverse the prior example" (§5.1). It saw only the names of Zimmermann's Merge Components and Merge Component Responsibilities (2015 table) and only the cards of Fowler's Inline Class and Collapse Hierarchy. All A. A catalogue's listing is not evidence that the move pays |
| The sources' before-conditions are the entry's two-sided tests in other words | Context Mapper AR-7: "sometimes a decomposition may be too fine-granular", applicable "if two bounded context are tightly coupled and the aggregates somehow belong together"; Stocker & Zimmermann: "This creates an undesired, rather tight coupling between the endpoints", with "Extreme decomposition" among its smells; Beck: code "split in a way that hinders you from understanding it" (One Pile preview). Via the catalogue-moves register, CM-70 (A). Supports the signals, not the route's `either` answer |
| The interim pile, read at its primary: inline "until it's all in one big pile. Tidy from there", an "interim design" in which concerns are intermixed for a while | Beck, "One Pile" (free essay and paid preview; summary access), and Fowler, *Refactoring* 2nd ed. ch. 3, Shotgun Surgery: "we aren’t afraid of creating something large as an intermediate step to reorganization" (open excerpt). Via the catalogue-moves register, CM-70 (A). Neither states a cost or failure case for the interim, so step 2's bounded-probe treatment stands |
| A merge gives up flexibility, and a boundary with a separate security requirement needs a deliberate decision | Jackson's Zoom proposal is "arguably a simpler solution, but it eliminates the ability to use muting in a more ad hoc way" (blog); Stocker & Zimmermann: "Do not take this refactoring to the extreme", and differing security requirements need "a conscious architectural decision whether to merge or not" (Merge Endpoints). Via the catalogue-moves register, CM-70 (A). Supports the independence-of-consumers and justification preconditions |
| A required separation is a live reason to keep the boundary, and meeting the requirement without one is a separate decision | Service Cutter's CC-16 Security Constraint names groups that "must not reside in the same service in order to satisfy information security requirements", a restriction that "can be established by an external party such as a certification authority or an internal design team" (thesis §4.2; full). Richardson would "segregate the regulated subdomains into separate service(s)" (Segregate by characteristics; full). *The Hard Parts* splits a service so that credit "card information can be made more secure because the set of credit card operations is going into only a single-purpose service", and states the alternative: "security can be controlled through design (use of a custom library with special encryption) rather than architecture (breaking up functionality into separate deployment units)." (ch. 7; full). Via the catalogue-forces register, CF-65 (A). Supports the justification precondition and the row above on a deliberate decision. Our reading: whether a design meets the requirement inside one unit is the requirement owner's decision. It is recorded, not adopted as a near miss, because a split driven by a quality requirement alone has no vocabulary key (register CF-U1) |
| A line between owners is a reason a boundary exists | Service Cutter's CC-3 Shared Owner: "Service decomposition should try to keep entities with the same responsible owner together while not mixing entities with different responsible instances in one service." (the record gives the criterion as read in full, with no section). Via the catalogue-forces register, CF-U2 (A). Supports, in general form, the team line that the justification precondition asks about as a reason a boundary exists, as CC-16 does above for a security constraint. It states no case of units proposed for a merge. **A difference, recorded.** As quoted, the criterion keeps entities with different owners apart without condition. This entry does not: units that belong to different teams can merge where both owners accept, and the merge is then an ownership change (the authority precondition). The criterion's first half, keeping entities with one owner together, names one part of the third test, which also asks that the units release and scale together, so it does not show that test met. The criterion is unmapped in the register where team structure alone is the driver, so it is not cited for the route. **Recorded, supporting no field:** Richardson's "Team autonomy is the ability of a team to make decisions and take actions without the need for approval from other teams." (Team autonomy; full), which defines the driver; his count of coordination between teams, "The coordination effort is proportional to O(N^2)", which names no boundary; and his one case, "A standalone Coupon Service might improve team autonomy but it makes the createOrder() operation, which redeems coupons more complex." (register §4.1), which sets the driver against an operation's complexity and decides nothing. Where one unit is changed by two owners for their own reasons, the case is [splitting by reason for change](entry-split-by-reason-for-change.md)'s, which cites Context Mapper's AR-3 |
| The understanding and interface-complexity tests at their primary, and the combining remedy | Ousterhout: "Shallow class - Complex interface and/or not much functionality - Invoking a method isn't much easier than just typing in the code of the method."; two methods are conjoined "if, in order to understand how one of them works internally, you also need to read the code of the other.", seen when "If you've ever found yourself flipping back and forth between the implementations of two methods as you read code, that's a red flag that the methods might be entangled."; and "Entangled methods can usually be improved by combining them so that all the code is in one place." (CS 190 notes and open material; summary access). Rechtin: "In partitioning, choose the elements so that they are as independent as possible, that is, elements with low external complexity and high internal complexity." (1997 paper; full). Via the catalogue-forces register, CF-70 and CF-72 (A). Supports the understanding and interface-complexity signals, cited above through DI §9.4, and the reading trace the first precondition accepts |
| A unit that only forwards, or has no function of its own, hides nothing | Wirfs-Brock's dispersed control: "Little or no value added by those receiving a message and merely delegating to the next object in the chain" (2006 notes; summary). TRIZ Trimming's test: "Does the component to be trimmed perform any useful function in the system?" (Nakagawa 2005; summary). Via the catalogue-forces register, CF-70 (A). Supports the forwarding signal and the route's `no` branch. Neither is adopted as a check; the control style is the register's CF-22. **Recorded, not adopted:** Riel's heuristic 3.9, "Be suspicious of any class whose name is a verb or derived from a verb.", as a signal. A name is spelling, which the first precondition does not accept, and Riel's remedy, "Ask if that piece of meaningful behavior needs to be migrated to some existing or undiscovered class.", includes a new class, which this entry does not create (1996 list; summary) |
| A split can raise coupling-driven complexity, and whether to err towards splitting is disputed at the primary | Bhushan's software case under TRIZ: splitting into more modules raised the measured complexity, because "of the increased number of couplings among various modules", and a router between the modules brought it down again (2008; full; R, one case, the author's own measure). The debate: Martin, "if I must err, I'd rather err on the side of decomposition. ... They can always be inlined if we judge them to have gone too far."; Ousterhout, "decomposition can be taken too far." (debate README; summary). Via the catalogue-forces register, CF-70 (A; R for Bhushan). Supports the Forces and the unproven-boundary contraindication, cited above through DI §9.4, and the third-cluster precondition's premise that over-splitting can produce the costly cluster. **Recorded, not adopted:** the router as an alternative. [Insert an intermediary](entry-insert-an-intermediary.md) routes on shared mutable state that neither party should own, and the case reports a count of couplings, not such state, so it does not tell a reader which entry applies |
| Too large and too small are both costs, and the sources that weigh them do not settle the balance | Beck: "If elements are too large, each change will be more expensive than it needs to be. If elements are too small, changes will ripple across elements." (2009 essay and "Chunk Size"; full). *The Hard Parts*: "The secret of arriving at the appropriate level of granularity for a service is achieving an equilibrium between these two opposing forces.", and "One common mistake many development teams make is focusing too much on granularity disintegrators while ignoring granularity integrators." (ch. 7; full). Martin, of his package principles: "These three principles are mutually exclusive. They cannot simultaneously be satis-fied." (2000 paper; full). Via the catalogue-forces register, CF-73 (A). Supports the Forces' two-sided weighing; no source measures the balance point. **Recorded, not adopted:** Martin's phase rule, one principle early and the others later, and Lakos's default, "Colocate logical constructs only with good reason", as conditions (the reasons are open only as names, register §7); and the size figures, which the register sends to the evaluation (§5.1) |
| Parts that share strong knowledge belong close together | The connascence catalogue: "Stronger connascences are more acceptible within a module. Weaker connascences should be used between entities that are far apart (in separate modules or even codebases)." (connascence.io, the source's spelling; full access). Khononov: "High integration strength is balanced by low distance"; he calls strong integration across a distance tight coupling, and unrelated components kept close together low cohesion (the record cites coupling.dev; summary access, the book not read). Via the catalogue-forces register, CF-05 (A). Supports, in general form, the opening claim and the Forces, that parts which must change together cost less under one owner. By our reading, his low-cohesion state is what a merge of unrelated units produces, the cost the Forces name as divergent change; the source describes a state and no merge. **Recorded, not adopted:** strong knowledge shared across a distant boundary, as a signal, which the register proposes. The rule has two halves, bringing the parts together or weakening what crosses, so the observation fires for [hiding the shared decision](entry-hide-a-changeable-decision.md) as it does for this merge, and the sources give no fact that tells the two apart. A strength is also a classification of what the units share, where the first precondition asks for a recorded observation of change, reading, release or forwarding. Also not adopted: the low-cohesion state as a near miss, which the register proposes. The sentence describes components that are already close together, not separate units for which a reader could take this route to hold, and the source gives no case. The contraindication against a merge that leaves the combined unit serving unrelated reasons already covers the state. Khononov's exception, shared knowledge that is not expected to change, is noted in the hiding entry |
| The common-change test in the sources' words, and coupling as a fact about a change | Martin's Common Closure Principle: "Classes that change together, belong together." (2000 paper; the record also cites the Granularity posting for the principle; full). Beck: "Two elements are coupled with respect to a particular change if changing one element necessitates changing the other element." (newsletter; summary). Richardson: "The degree of design-time coupling between a pair of software elements is the likelihood that they need to change together for the same reason.", with the observation "Services that repeatedly change in lockstep due to design time coupling" (the record cites the force page for the source as a whole; full. Register §8.2 gives the sentence as one of his Assemblage smells and hands it, as a smell, to `catalogue-smells`). The SAiP checklist allocates responsibilities "that will be changed (or impacted by the change) together in the same module" (ch. 7 slides; summary). The SEI report: "We define the strength of the coupling of two responsibilities as the probability that a modification to one responsibility will propagate to the other." (TR-002; full). Via the catalogue-forces register, CF-02 (A). Supports, in general form, the opening claim and the common-change test; Richardson's lockstep observation is the first signal at the service scale. A likelihood or a probability is a forecast, and the first precondition asks for a recorded observation, which of these only the lockstep observation is. Beck's limit: "These static properties are only potential cost. If nothing ever triggers the coupling, the cost is never realized." (newsletter; summary; the record does not give the sentence's antecedent). For the common-change test it is consistent with the first precondition, which asks for the changes or scenarios in which the units changed together and not their spelling or size, and with the baseline row for evidence that is forecast and not observed. It does not bear the same way on the forwarding test, which that precondition also accepts and which no change need have triggered: read literally, the sentence counts forwarding as potential cost only. The entry keeps that test, since a unit that only forwards hides nothing, and records the difference |
| **Recorded, not adopted:** a static dependency alone as a contraindication, a search for notes as a signal, and co-access as a test | Register §8.1 proposes Beck's limit above as a contraindication against merging on static dependency alone. None is added. One unit's use of another meets none of the route's tests by itself, and for the common-change test the first precondition already asks for a recorded change or scenario, with the baseline row as the alternative. Stated generally, a contraindication against static evidence would also cut against the forwarding test, which the route admits, so adding it would be a material change. Beck's "you can find coupling by grepping for “make sure” in your code base" (newsletter; summary) is not adopted as a signal. By our reading a note that two places must agree shows one decision held in two places, which is [hiding a changeable decision](entry-hide-a-changeable-decision.md)'s entanglement as much as this one, and the source gives no fact that tells the two apart. By his own limit the note is potential cost until a change triggers it. Richardson's remedy, "Package tightly coupled subdomains together" (force page; full), is not cited for the move. As quoted it packages subdomains together and does not say that they become one unit. The register's CF-72 disposition read his grouping remedy, on another force page, as leaving the subdomains modules inside one service, which is the shape of [consolidating the deployment](entry-consolidate-deployment-keep-the-logical-boundary.md). No row is added there, a visible trade-off: lockstep change is consistent with that route's release clause, and the sentence says nothing of its isolation record. Service Cutter's co-access score, "SCORE_WRITE_ACCESS: 10 SCORE_READ_ACCESS: 3" (the record cites thesis §4.2 for the criterion; full), is not adopted as a fifth test. It is a score entered per use case, not an observed change, reading, release or forwarding, and register §4.2 records co-access and co-use among the tests on which the sources disagree. Via the register, CF-02 (A) |
| **Recorded, not adopted:** shared code as a reason to join services | *The Hard Parts*' shared-code integrator joins services "if the percentage of shared domain code is relatively high", with "Frequent shared code changes" and "Defects that cannot be versioned" as its other tests; its remedy is to "consolidate these five services into a single service to avoid multiple deployments". Its limit: "infrastructure-related cross-cutting functionality such as logging, auditing, authentication, authorization, and monitoring that all services use is not a good driver for putting services back together" (ch. 7; full). Via the catalogue-forces register, CF-09 (A). No field is credited with it. It bears on the release test at the service scale: by the remedy's stated motive, a change to the shared code costs a deployment of every service that carries it. But the route asks that the units always release together, and the source shows that only for those changes. The remedy is not cited for the move, the reading given to Richardson's above: as quoted it does not say whether the five services' code is merged or only deployed together, and its stated motive is deployment, which is the concern of [consolidating the deployment](entry-consolidate-deployment-keep-the-logical-boundary.md). The limit is recorded as the source's. By our reading it is consistent with the first contraindication, which keeps units that share only one decision and have other reasons to exist, and no more: the sentence states neither clause and names a kind of code. Its example figure, shared domain code that "makes up over 40%" of the codebase, is not adopted as a threshold, which by the register's account the authors do not defend; and domain or infrastructure is not adopted as a condition, since a label is a classification |
| A published interface is kept as a forwarder, and per-unit stores are migrated over a window | Stocker & Zimmermann keep a redirect stub for the merged endpoint; Ambler & Sadalage's Merge Tables keeps the old tables synchronised by triggers until a stated drop date (intent and diagram only). Via the catalogue-moves register, CM-70 (A). Supports the Transition field. Our reading: the trigger window is the database form of [expand, migrate and contract](entry-expand-migrate-contract.md) |
| One common change edits several units, and the edits rarely occur apart (the first signal): the smell that it names, in its catalogue's words, and what studies of the smell found | Fowler, of Shotgun Surgery: "You whiff this when, every time you make a change, you have to make a lot of little edits to a lot of different classes." (*Refactoring* 2nd ed. ch. 3; full access to the publisher's excerpt). Via the catalogue-smells register, CS-01 (A). It describes the smell that the signal names, and is consistent with the signal, and no more: it does not say that the edits rarely occur apart, and it is not a recorded observation of named units, which the first precondition asks for. **Detection.** Palomba et al. 2013, whose detector reads the change history, say that "it is quite difficult to identify characteristics of such a smell solely based on code analysis". For the common-change test that is consistent with the first precondition, which asks for the changes or scenarios in which the units changed together and not for their spelling or size, and no more. It says nothing of the reading, release and forwarding tests. **What studies of the smell found**, by the kind under which the record files each. They limit what the signal can be taken to show. *Agreement:* in that study the history detector and a structural rule shared none of the correct instances, and the structural rule found none of those identified by hand. *Rarity:* its oracle, built by two Master's students, held four instances. Both are the register's report, not quotations. *Measured effect:* Sjøberg et al. 2013, the study in the row on effort above, which the register read in the first author's manuscript (six hired developers, 298 files in four systems): "the significant effect for God Classes and the small effect for Shotgun Surgery disappeared when we adjusted for file size." It measured effort per file, and its authors note that "other types of smells may hinder maintenance outside of a particular file’s scope." The record does not say how that study detected the smell. This is a further reading of one study and not a second one. *Judged:* nothing for this smell. The register's one case of an owner who judges co-change instances is an architect's, for another pattern (its §6; [hiding a changeable decision](entry-hide-a-changeable-decision.md) cites it). No detector's precision is cited: the history detector's was measured against the students' oracle, which judged presence (register §4.5). **Acting on the smell.** No source tests a remedy that a smell prompted, and the nearest statements are negative (register §6). Sjøberg et al. conclude: "Our analyses indicate that refactoring classes with the 12 investigated code smells is unlikely to reduce effort." That is an inference from effort on files in which smells were detected, and not a measurement of a merge; the row above already calls the study adjacent evidence. Dinu et al. 2026, a preprint on agents that repair detected smells in one library, report an agent whose repairs added more smells than they removed, "driven by module consolidations that create new dependency violations." (register §8.3). That is consistent with the cluster precondition and with the Costs' coupled cluster, and no more: it does not say what the consolidated modules shared. The record's Empty field says that no source measures the effect of removing the structure. The signals, the first precondition and the route are unchanged |
| Shotgun surgery's remedy is this merge (the opening, and the first row of this table), read at the catalogue's second edition | Fowler gives the smell's remedies in turn (ch. 3; full access to the excerpt). "In this case, you want to use Move Function (198) and Move Field (207) to put all the changes into a single module." "Split Phase (154) is often useful here if the common functions can combine their output for a consuming phase of logic." "A useful tactic for shotgun surgery is to use inlining refactorings, such as Inline Function (115) or Inline Class (186), to pull together poorly separated logic." Via the catalogue-smells register, CS-01 (A), which quotes the first sentence without what precedes it. This is the catalogue whose first edition the opening quotes through DM-A, so it is a further reading and not a second source. Each sentence was read against a whole route, and none shows a clause of one. The third names Inline Class, which is an alias of this entry, as a tactic for the smell. It is consistent with the opening's claim, and no more: it names no recorded common change of named units, no owner and no absent need for the boundary. Inline Function is an alias of [inlining a function into its only caller](entry-inline-a-function-into-its-only-caller.md), whose route asks for exactly one call site, which the sentence does not state. The first sentence is consistent with this entry's aim, one change made in one place, and with the alternative that the first contraindication names, one owner for what is shared, and no more: it does not say whether units are folded or kept. Move Function and Move Field are aliases of [placing a responsibility with the data it uses](entry-place-a-responsibility-with-the-data-it-uses.md), and the sentence names no use of another unit's data, which that route asks. The register maps this sentence to that entry and to [hiding a changeable decision](entry-hide-a-changeable-decision.md), and the second to [splitting into phases](entry-split-into-phases.md); the mappings are its inference. The second sentence states a condition, an output that a consuming phase can take. That is consistent with the intermediate-representation clause of the phases route, and no more: the route starts from one computation that interleaves two concerns, which the sentence does not state. **A limit on the claim.** As quoted, the second edition gives the merge as a tactic among several remedies and names moving functions and fields first, and the first edition's sentence in the opening begins with Often. The opening, the first row of this table and the alias shotgun surgery remedy say that the smell's remedy is this merge, as the survey does. They are left as written, and the evidence register records the difference for the maintainer. The route and the mechanism do not rest on the attribution. No contraindication, alternative or relation is added |
| If only one decision is shared and the units have other, independent reasons to exist, the decision gets one owner and the units are kept (the first contraindication) | Garcia, Popescu, Edwards & Medvidovic's Scattered Parasitic Functionality "describes a system where multiple components are responsible for realizing the same high-level concern and, additionally, some of those components are responsible for orthogonal concerns." Of one of their figures: "The three components in Figure 4 cannot be combined without creating a component that deals with more than one clearly-defined concern." For status reporting spread over the Linux kernel, "more maintainable solutions exist, such as implementing a monitoring connector to exchange status reporting data or creating an aspect" (QoSA 2009 §5.2; full). Via the catalogue-smells register, CS-01 (R, by the register's grading of the catalogue: two industrial systems and published cases). Our reading: these are consistent with the first contraindication, and no more. One thing is shared, some of the units have other concerns, combining them would mix concerns, and the remedy gives what is shared a unit of its own and keeps the components. The record does not define a concern. The contraindication speaks of a decision, and its alternative routes a named decision that changes; these sentences name no change. It asks that the units have other, independent reasons to exist, where Garcia et al. say that some of the components have orthogonal concerns. The sentence on combining is at least as consistent with the third contraindication's opposite fault and with the Costs' divergent change. The definition and the remedy are as consistent with the Entanglement and the move of [hiding a changeable decision](entry-hide-a-changeable-decision.md), which this contraindication names. They are cited once, here, because the sentence on combining is about a merge; a visible trade-off. No contraindication or alternative is added |
| **Recorded, not adopted:** a scattered concern as a second near miss, components that cannot be modified as a contraindication, and a metric's or a detector's report as a signal | The catalogue-smells register's CS-01 proposes the first two, and its record holds findings on the third. **The near miss.** The register proposes Garcia et al.'s sentence on combining, which it calls a merge test, as a near miss: units that change together and cannot be merged without mixing concerns. Of the three tests for a proposed near miss, the first is not shown. The sentences say which components realise a concern and name no common change, reading, release or forwarding, so on their words a reader has none of the route's four tests to take as met. That the components change together is the register's addition. The near miss is unchanged. **The contraindication.** Garcia et al.: "One situation where scattered functionality is acceptable is when the SharedConcern needs to be provided by multiple off-the-shelf (OTS) components whose internals are not available for modification." The register proposes it with leaving the structure as its alternative, which is the register's inference. It is one sentence with no case, so it adds no field. This entry already keeps units apart, or counts a cost of joining them, on grounds of its own. No test is met by a recorded observation, the evidence is forecast, the shared change is rare, or the boundary is unproven (the first precondition, the fifth contraindication and the baseline relation). A named reason for the boundary still holds, such as isolation, trust, scaling or independent ownership (the route's last clause, the justification precondition, the second contraindication with its relation row, the obligations row on isolation, the Forces, the Costs and the contrast). Another consumer depends on the units staying apart, or only one decision is shared (the independence-of-consumers precondition, the first contraindication with its relation row, the near miss and the Costs). No owner can hold the combined unit, or the units' owners do not accept (the route's one-owner clause and the authority precondition). The merged unit would join a larger coupled cluster or serve unrelated reasons for change (the cluster precondition, the third contraindication, the Forces and the Costs). And dispatch speed is the only reason (the fourth contraindication). The nearest is the authority precondition, with which the exception is consistent and no more: this entry does not speak of a unit that cannot be changed. **The signal.** No signal of this entry states a metric or a model of concerns. Of the metric form of shotgun surgery, a method with many callers, Arcelli Fontana et al. 2016 say that "getters and setters can be safely excluded from being Shotgun Surgery, especially when they are in the simplest canonical form." (a meta-synthesis with no rates). Detectors report scattered functionality from structure or from a model of concerns, and Azadi, Arcelli Fontana & Taibi say of them: "The detection of this smell depends on the definition of concern on which the tool relies." (A). By the register's account the tools also drop Garcia et al.'s second condition, a component with an orthogonal concern (its §4.10). Three findings on such reports follow, from three judges who use three definitions (register §4.1). Of 20 detections on one library, 13 were judged intended designs, 5 partly valid and 2 genuine (Dinu et al. 2026, a preprint; the register's report, which gives the judge as one expert in the record and as one author and then two more annotators in its §4.3, on a tier chosen to be hard). Three developers of one industrial system judged 2 of 3 instances harmless, in a sample that the authors picked (Arcelli Fontana et al. 2020); the authors say that such smells point out defects in an organisation by feature, an "organization which is desirable in some cases, but not when the actual design is layered." And Mo, Garcia, Cai & Medvidovic 2013 call their one instance "an example where the decay instance is not necessarily a problem with the system’s design." Via CS-01 and register §4.3. None observes a change, so none bears on the first signal, and they are recorded with the refusal. For the third contraindication, which says that merging is right for units split by kind of code where each real change touches every part, they show nothing either way: the record does not say that a change touched every layer. The signals, the near miss and the contraindications are unchanged |
| A boundary that imposes more knowledge or coordination than it hides (the route's opening clause), and an interface nearly as complicated as the work it separates (the fourth signal's second clause): the over-fine unit as two smell catalogues state it, for a service and for a method, variable or class, with the remedies that the smell catalogues name | The service-based anti-pattern repository's Nanoservices is a service so fine-grained that its communication and maintenance efforts outweigh its utility, and Jerzyk & Madeyski's Lazy Element is a method, variable or class that does not do enough to pay for the complexity it adds to the project (the repository's entry file, which is open, and the catalogue's entry, read in full). Via the catalogue-smells register, CS-40 (A). Each is consistent with the opening clause and with the fourth signal's second clause, and no more. Neither names one of the route's four tests, an owner or an absent need for the boundary. Each weighs a unit against its utility or its cost, where the clause weighs a boundary against what it hides and the signal weighs an interface against the work it separates. **Remedies.** Jerzyk & Madeyski would combine such an element into another, the repository's Sand Pile regroups related elementary services into one component with a common interface, and Brown et al. regroup Poltergeists into cohesive larger classes (the authors' web table and slides; summary access). Each is consistent with the move and with the Contracts, one interface where two stood, and no more: each is one line, and shows no test of the route. **Cited in this entry, a visible trade-off.** The register also names [consolidating the deployment](entry-consolidate-deployment-keep-the-logical-boundary.md) and [inlining a function into its only caller](entry-inline-a-function-into-its-only-caller.md) for this candidate. The repository's sentence is as consistent with the consolidation route's deployment boundary that costs more than it gives, and Jerzyk & Madeyski's, for a method, with the inline route's function that only names a block of its caller's steps. Nothing in the record tells the three entries' cases apart, so each of these sentences is cited once, in the entry that the register names first. **Recorded, a secondary restatement:** Sharma's taxonomy restates Lippert & Roock on packages or subsystems of one or two classes, which it says are often not worth introducing, because their structuring does not offset the complexity that they create. The primary was not read, and the register asks that the taxonomy's restatements be checked against it before they are adopted (its §7 and §8.1), so the restatement supports no field. The sentences are in the evidence register's disposition for CS-40 |
| A test is met by a recorded observation, and not by the units' spelling or size (the first precondition). **Recorded, not adopted:** what the smell catalogues recognise an over-fine unit by, as signals or tests; with what the record has on the smells so recognised | The smell catalogues recognise an over-fine unit mostly by a size or a count. Taibi, Lenarduzzi & Pahl's Microservice Greedy has services of very limited functionality; the service-based repository's nanoservice offers one or very few operations; the design-smell detector's rule, as the register reports it, is a type with no methods and fewer than five fields; and Richardson calls one service for each developer probably too fine-grained. Tighilt et al.'s Nano Microservice shows as a large number of services, as services that exchange a lot of information, or as cyclic dependencies. Richardson also names time spent writing collaboration logic, in a fragment whose sentence the record does not give. Via the catalogue-smells register, CS-40 (A for the catalogues; M for the two microservice studies and for the studies below, by the register's grading). None is added as a signal or as a test. A size is what the first precondition refuses, and a count of units or a ratio of services to developers is no recorded change, reading, release or forwarding of named units. The exchange of information and the cycles are nearer the before-states of other entries than this one's, and the fragment is consistent with the coordination that the opening clause names, and no more; the evidence register's disposition for CS-40 reads each. A list or a threshold that no signal states would widen the signals, which is a material change, and none of these has a case. No source gives a size below which a unit is too small that a second source repeats (the record's Empty field, and register §6). **What the record has on the smells so recognised**, under the heads of its False positives line. *Perception:* Palomba et al. 2014 list Lazy Class among five smells that developers generally do not perceive as design problems (34 subjects, 10 of them original developers). *Effect:* Palomba et al. 2018 found no effect on change-proneness within a class for Lazy Class (395 releases of 30 projects; the register's report). The record files two more items under this head, which are none of the register's three kinds of evidence: 4 of Taibi et al.'s 27 interviewees reported Microservice Greedy, at a median perceived harm of 3 of 10, and Tighilt et al. rate the nano service low for developers and for users (the register's reports). *Detector:* the design-smell detector's report of Unnecessary Abstraction was checked against volunteers' findings of presence on one project, and Walker, Das & Cerny's detector found no greedy service on two benchmarks, as its authors' count by hand did. No oracle here judged harm, so no figure is cited (register §4.5). *The other side:* Richardson ranks an excessively fine-grained architecture as one of two smells that hinder development. What is under the first three heads is consistent with the first precondition's refusal of size, and no more: none observes a common change, a reading, a release or a forwarding, and no study measures a merge (the record's Empty field). Richardson's ranking points the other way. It is his assertion, with no case, and it narrows nothing: this entry does not deny that an over-fine division hinders, and asks for a test of the named units. The signals and the first precondition are unchanged |
| Too large and too small are both costs (the Forces, and the row above from the catalogue-forces register's CF-73): the balance at the scale of services, a merge that goes too far, and the benefits of smaller units, recorded as not adopted as a contraindication | Richardson, on defining more services: complexity moves from within the services to between them, the risk rises that a change needs several services to change in lockstep, each service is smaller and easier to understand and change, and easier and faster to test, and the returns diminish as the number grows (his posts; full access). These state the balance of the row above at the scale of services, by the author whose lockstep observation the row on the common-change test cites. They are consistent with the Forces' two-sided weighing, and no more, and no source measures the balance point. **A merge that goes too far.** Tighilt et al. say that refactoring nano microservices can also lead to two others of their anti-patterns, Wrong Cuts and Mega Microservices (author's copy; full access). Authors of *The Hard Parts* describe teams that start putting things back together and end with things bundled in an ad hoc way (two fragments, for which the record gives no locator; its Sources line has a podcast and chapter 7). Each is consistent with the fields in which this entry counts a cost of a merge that goes too far, and no more: the third contraindication's opposite fault, the cluster precondition, the divergent change of the Forces and the Costs, the coupled cluster of the Costs, the introduced obligation to keep the combined unit understandable, and the falsifier for an unrelated change that lands in the combined unit. Neither gives a case, and this record does not say what Tighilt et al.'s two outcomes are; they are the subjects of the register's CS-13 and CS-04. The row above on the first signal already has an agent whose consolidations of modules created new dependency violations. No failure mode is added. The register remarks that Brown et al.'s catalogue holds both directions with no line between them; the remark is the register's, and supports no field. **The benefits of smaller units, as a contraindication.** Tighilt et al. add that nano microservices increase the opportunities for reuse, and the register expects their trade-offs to give a contraindication with its alternative (its §8.1). None is added. The record names no alternative, and each benefit is one sentence with no case. The row above on a scattered concern lists the grounds on which this entry already keeps units apart or counts a cost of joining them. That list leaves out fields that this reading needs: the opening's small dose of divergent change; the preservation precondition; Application step 1, step 2's interim with no stated cost, and step 5's record of reasons; the Transition's retained forwarder, its migration of both stores and its tests that move with their behaviour; the introduced obligation; the improvement check's falsifiers; the recovery, with the `inverse-of` relation; and the Agent premise's reports of failed merges that span files. The nearest to the benefits are the introduced obligation, for understanding, the Transition's sentence on tests, which states no cost, and the independence-of-consumers precondition, for reuse. That precondition asks for the units that use each side, and an opportunity for reuse is a forecast of one. **A floor of one service for each team.** Richardson would start with one service for each team, as the bare minimum that lets the teams be loosely coupled, and define more only where that clearly solves a problem, for example with maintainability or testability. The register proposes the floor as an observation for the ownership test. It is a rule and not a recorded observation, which the first precondition asks for, and it names no release or scaling record, so it does not show the third test; it is not adopted. In general form it is consistent with the justification precondition, which asks for the reason a boundary exists and counts a team line as one, and no more. **Two differences, recorded.** His examples of a problem that justifies a further service are not among the needs that the route names for keeping a boundary, which are isolation, trust, scaling and independent ownership. And units that belong to different teams can merge here where both owners accept (the authority precondition), which by our reading goes below his floor, as it departs from Service Cutter's criterion in the row above on a line between owners. Team structure alone has no vocabulary key, so the floor is not cited for the route. Via the catalogue-smells register, CS-40 (A; M for Tighilt et al., by the register's grading). The record also quotes the exchange between Ousterhout and Martin; Martin's sentence is in the row above from the catalogue-forces register's CF-70, with another of Ousterhout's from the same exchange, and nothing is cited again |
| A layer or class exists only for a level of a hierarchy that nothing uses (the third signal's second half), and speculative generality as a trigger (the row above on delegation and speculative generality): what the smell catalogues say of an unused hierarchy and of the remedy, and what the record has on the smell | The design-smell authors have types in a hierarchy provided speculatively, on imagined needs and not on real requirements (their book, from a summary; the record lists its 6.5 and 3.6 and does not say which holds the sentence). Their article's test is a supertype with at most one concrete subtype (the record lists two of the article's entries and does not say which holds the test), and Riel would be very suspicious of a derived class of which there is only one instance (heuristic 5.15, from his list). Via the catalogue-smells register, CS-42 (A for the catalogues; M for the studies below, by the register's grading). Each is consistent with the signal's second half, and no more. A count of subtypes or of instances is not a record that nothing uses the level, and none is a recorded observation of named units, which the first precondition asks for. **The remedy.** By the register's report, Fowler's second edition names Collapse Hierarchy, Inline Function and Inline Class for Speculative Generality; it quotes no sentence of his for them. That is the catalogue whose first edition the row above reports through DM-A, so it is a further reading and not a second source. It is consistent with that row's claim that the smell is a trigger, and no more. Collapse hierarchy and inline class are aliases of this entry, and Application step 2 folds a subclass into its parent. The route takes a hierarchy only where one of its four tests is met, and none of the four names a level that nothing uses; a note in the evidence register gives the point to the maintainer. Inline function is an alias of [inlining a function into its only caller](entry-inline-a-function-into-its-only-caller.md), whose route asks for exactly one call site, which the record does not state. **Recorded, not adopted:** Fowler's test for the smell, that the only users of a function or class are test cases, as a signal. A class that only tests use is not a level of a hierarchy, and a new signal is a material change with no case. His description of the smell is general, and is recorded in the evidence register's disposition for CS-42 and cited in no entry. **What the record has on the smell**, under the heads of its False positives line. *Detector:* the design-smell detector's authors say that it reports an unutilized abstraction wrongly, for the most part, where the project that uses the abstraction is not included in the analysis, such as a test project. By the register's report it is the design smell that the detector reports most (21.6% of instances in 1,988 repositories). This finding is about what the signal's second half observes: that nothing uses a unit holds only for the code that was searched. It is consistent with the independence-of-consumers precondition, which lists the units that use each side, and with the Costs' fold that breaks consumers who still use a hierarchy, and no more: the authors report a detector's error and no fold. No detector's precision is cited. *Effect:* Hall et al. 2014 found Speculative Generality associated with fewer faults in one of three systems, and with no effect in the other two, and by Palomba et al. 2014 its perception by developers depends on the case (the register's report). These are studies of the smell that this entry names as a trigger, and not of the signal. The record does not say how either identified the smell, and neither is shown to have observed a level of a hierarchy that nothing uses. *Judged:* nothing in the record. Register §4.6 files under this family 25 redundant abstractions that Dinu et al.'s study judged false positives, from the preprint that the row above on the first signal cites; the register does not give that detector's rule, so they are not shown to be this smell. No study measures the cost of unused generality (the record's Empty field). **A difference between two of these sources, by our reading.** Fowler takes a class that only test cases use as a sign of the smell, where the detector's authors count as a false positive the flagging of an abstraction that a test project uses. The record does not set them against each other, and this entry's precondition asks who uses each side without saying whether a test counts. **Recorded, not adopted:** a framework's deep hierarchy, built for its users to extend, as an exception. It is from course notes on the design-smell authors' book, and a secondary field is not adopted (the evidence register's row for CS-35). The nearest field is the independence-of-consumers precondition, and a primary read would have to say who extends the hierarchy and whether they are among the units that the precondition lists. The register proposes Fowler's test and the article's, and the detector's error of scope as a near miss, for the entries that state a condition on variation; [inverting a dependency](entry-invert-a-dependency.md) records both proposals as not adopted. The signals, the preconditions and the route are unchanged |
| A merge of the named units (the move, in general form): two catalogues' remedy for services that share a database, or that reach each other's private data. **Recorded, not adopted:** data that two services both reach, as a signal | Neri et al. say that services which access one database may be a sign that the application has been split too much, and that merging them is then an option to be evaluated. Taibi, Lenarduzzi & Pahl advise considering a merge of a service with those whose private data it keeps reaching (A; the catalogue-smells register grades the second catalogue M). Each is consistent with this move in general form, and no more. Neither shows a test of the route: services that reach the same data are not shown to change together, to be understood only together, to release, scale and be owned together, or to forward. They are cited once, here, in the entry for which the register makes its proposal and to which the regroup relations of [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) and of [making ownership exclusive](entry-make-ownership-exclusive.md) lead. The register proposes shared entities as a signal for this entry. It is not added: no test of the route reads data that two units both reach, so the signal would be new; the first source hedges it, the second gives it one line, and neither has an instance. The register remarks that services merged because they keep reaching into each other are the mega service of the same catalogues. The remark is the register's. The sixth precondition and the Forces already count that cost, and the row above for the balance at the scale of services has Tighilt et al.'s warning of it. The signals, the route and the preconditions are unchanged. The evidence register's disposition for CS-20 has the quotations. Via the catalogue-smells register, CS-20 |
| A merge of the named units (the move, in general form), and units too small as a cost (the row above on the two costs): an object-scale remedy for information that several objects must know | Wirfs-Brock's tutorial notes, as the catalogue-coordination register's CC-04 record quotes them: where "more than one object must know the same information to perform an action", one of three remedies is to "collapse various objects that require the same information into a single object." (p. 24; full; A). It is consistent with this move in general form, and no more: objects that require the same information are not shown to change together, to be understood only together, to release, scale and be owned together, or to forward. The same notes: "Sometimes we go overboard, factoring out responsibilities into roles that are too small." That is consistent with the small half of the row above on the two costs, and no more: it says sometimes, and gives no case and no test. *The Hard Parts*' service consolidation, "Combine possible owners in a bigger service.", is a gloss that the register holds as secondary, and is credited to no field. The register proposes these merge branches, with Neri et al.'s in the row above, as evidence for this entry's regroup side, which they are in general form only. The two other remedies in the notes, a new owner and an existing one, are read in [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) |
| A caution on merging the services of a cycle (the third contraindication and the Costs). **Recorded, not adopted:** a cycle between two small units as a signal, with that caution as its failure mode | The catalogue-smells register's CS-50 proposes, on Tighilt et al.'s remedy for a cycle between services, that a cycle between two small units be a signal of this entry, and their caution its failure mode. Neither is adopted. The route asks for one of four tests, and a cycle is none of them: members of a cycle that are released together meet one of the three things that the third test asks for. The proposal comes with no case. The regroup relation of [moving a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md) already sends a reader here, under this entry's own predicate, and the remedy is cited there. The caution, that the merged services each keep to one capability and do not grow into the opposite smell, adds no failure mode. It is consistent with the opposite fault in the third contraindication, a combined unit that serves unrelated reasons for change, and with the first and fourth sentences of the Costs, units that change again for different reasons and a combined unit that becomes a large coupled cluster, and no more. This entry's row from CS-40 already has the same authors' list of symptoms, cyclic dependencies among them. No signal, test, failure mode, route or relation is added. Via the catalogue-smells register, CS-50 (M, by the record's grading of the source; the remedy and the caution are asserted). The evidence register's disposition for CS-50 has the quotations |
| A unit's operations mostly forward to another unit's (the third signal's first half): the smell as its catalogue states it, the remedy that this entry carries as an alias, and what the record has on the smell | Fowler recognises a middle man where half the methods of a class's interface delegate to another class, and his remedy is Remove Middle Man: the callers go to the object that does the work (*Refactoring* ch. 3; the register read the smell in both editions; full access to the excerpt). Via the catalogue-smells register, CS-41 (A). The row above on delegation as a trigger reports the first edition's sentence through DM-A, so this is a further reading and not a second source. **The proportion.** Half is a proportion that this entry states in no field as its own: the signal has mostly, and the route's test has every operation of one unit only forwarding. The sentence is consistent with the signal where more than half of the methods delegate, and no more. It is not adopted as a threshold, and the record has none beyond it. It does not show the route's forwarding test met: since revision 2 that test asks that every operation of the unit forward, and a class half of whose methods delegate has others (the next row). **The remedy.** Remove middle man is an alias of this entry, and Application step 2 has its mechanics. Read against the whole route, the sentence shows a forwarding at Fowler's proportion; it shows neither one owner nor the absence of a need for the boundary. **Recorded, a secondary restatement:** Sharma's taxonomy restates Lippert & Roock on a delegation in which a method does nothing of its own beyond calling another. The primary was not read, and the register asks that the taxonomy's restatements of that book be checked against it before they are adopted (its §7 and §8.1), so the restatement supports no field. It is of a method, which is nearer the function that only names a block of its caller's steps in [inlining a function into its only caller](entry-inline-a-function-into-its-only-caller.md); that route asks for exactly one call site, which the sentence does not state. **What the record has on the smell**, under the heads of its False positives line. *Effect:* Palomba et al. 2018 found no effect on change-proneness within a class while it is a middle man (395 releases of 30 projects, with instances validated by hand; the register's report), and expect that removing one will raise the change-proneness of classes, because the class would then hold, itself, work that developers go on changing. The register read the paper, where the row above on how common the smell is reports it through a survey, and its quotation bears out that row's wording: expected, and not measured. The register has no figure for how common the smell is. By our reading the reason given is of a class that takes the responsibilities on, which is this entry's fold and not a redirection of callers. It is consistent with the divergent change of the Forces and the Costs and with the introduced obligation, and no more: it is an expectation, and a count of changes to classes is no cost of a change across units. Hall et al. 2014 found the smell associated with fewer faults in one of three systems, and conclude that refactoring chosen arbitrarily is unlikely to lower fault-proneness by much and can raise it. That is an inference from faults in classes in which smells were detected, and not a measurement of a merge. *Perception:* Palomba et al. 2014 list Middle Man among five smells that developers generally do not perceive as design problems, and report no sign that developers minded classes that delegate a great deal (34 subjects, 10 of them original developers, by register §4.3). These are studies of the smell whose remedy this entry carries as an alias, and not of the signal, which does not carry the smell's name. The record does not say how any of them identified the smell, so no limit on the signal is drawn from them. *Judged:* nothing for this smell. No study measures the removal of a forwarding unit, and the record says that no source gives a test that tells a forwarder that hides something from one that does not. The signals, the first precondition and the route are unchanged. The evidence register's disposition for CS-41 has the quotations (M for the studies, by the register's grading) |
| What a boundary hides, weighed against what it imposes (the route's opening clause), and the move in general form: what the smell catalogues say of delegation and encapsulation. **Recorded, not adopted:** a contraindication for a forwarder that hides something. **A difference, settled at revision 2:** what this entry asks of a unit that forwards | **The sources.** Fowler says, of the middle man, that encapsulation often brings delegation with it, and Jerzyk & Madeyski that encapsulation is a usual pattern and that the trouble comes when it is taken too far. Each is consistent with the route's opening clause, which weighs what a boundary hides against what it imposes, and no more: each is general, and neither says what a forwarder hides or how to tell. Riel would remove many of the agent classes found at design time, as irrelevant (heuristic 3.10, from his list; many is his word). It is consistent with the move in general form, and no more: it gives no test of which. The smell catalogues also say that curing a message chain can make a middle man, and the reverse; those sentences are in the entry for [hiding a delegate behind its server](entry-hide-a-delegate-behind-its-server.md), which states that cost. Via the catalogue-smells register, CS-41 (A). **The contraindication.** The register names this candidate with its CS-09 as a pair of contraindications (its §8.1), and says that such pairs belong where a contraindication names an alternative (its Findings). None is added here. A contraindication is a new field, which is a material change, and the sources assert the trade-off with no case: none gives an observation that tells a forwarder that hides something from one that does not. The record says so of its sources, and the register found no statement on whether a proxy, an adapter or a facade is excused (its §6). This entry already asks, of any unit, what a boundary that hides something would need: the route's opening and last clauses; the justification precondition, which asks why the boundary exists; the independence-of-consumers precondition and the near miss, where the boundary still hides a decision from other consumers; the first contraindication; the Transition's forwarder that is kept while consumers need it; and the contrast, whose adapter is kept on a trust line. The row above on a scattered concern lists the grounds on which this entry keeps units apart or counts a cost of joining them, and the row on the balance at the scale of services names what that list leaves out. Hiding a delegate could not be the alternative named where every caller of the unit goes through its forwarding operations: that route starts from a client that navigates from a server to its delegate, and no such caller does. Where a client still navigates beside the forwarders, that entry applies in its own right, and its regroup relation leads here. **The difference, and how revision 2 settles it.** Revision 1 spoke of forwarding in several fields, and they did not state one quantity. The route's test had one unit's operations that only forward, the routing rationale a case in which one unit only forwards to another, the positive case a class whose every method forwards, and the admission record a pure-forwarding branch. The third signal had operations that mostly forward, the first precondition's cell asked for the forwarding operations and named no proportion, Application step 2 deleted the forwarders and did not say that the unit goes, and the row above on delegation quotes half the methods as a trigger. The entry for hiding a delegate sent here a server that is already mostly forwarders to one delegate, so a server with nine of ten operations forwarding got an answer from this entry that turned on the reading. Revision 2 states the test as every operation of one unit, so that the unit has none of its own: the route, the first precondition's cell and Application step 2 say so, and the cell says that removing the forwarders of a unit that keeps an operation of its own is not this move, and points a server that is mostly forwarders to one delegate to the structural recovery of hiding a delegate, which that entry now names for such a server. The third signal keeps mostly: a signal opens an inquiry and not a diagnosis (the catalogue specification's Navigation), and a unit that mostly forwards can still meet another of the four tests. No source read states the test. Fowler's trigger is half, and what his mechanics make of a class that keeps methods of its own was not read (catalogue-moves register §7; the evidence register's disposition for CS-41). The test is our synthesis, from the fields that already had every operation and from the move's claim that a boundary that only forwards hides nothing. The evidence register's admission record for revision 2 works the cases. The CS-41 merge added no contraindication, alternative, cost or relation |
| The independence-of-consumers, third-coupled-cluster and ownership conditions, the price-display near miss and the `either` routing answer | New synthesis from the sources' failure statements |
| The requirement trigger on publication of a merged unit's form or guarantee rather than on the consumer inventory, kept per published element; the transition's end condition, which says when the owner may retire the forwarder and never whether a record is owed; the authority precondition's drop clause; Application step 6, the obligation rows, the falsifier, the recovery and the positive case that carry them | New synthesis in revision 4. The branch applies the pattern settled by `replace-inheritance-with-delegation` revision 2 and the retirement repairs of `hide-a-changeable-decision` and its sibling entries. No source that this entry cites states it |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

All mechanism sources are advocacy-level (A), with one reported practice (R)
set: one survey's corpus, and the move catalogues read by the catalogue-moves
register. No source measures whether merging units that change together pays
off.

**What each source preserves.** The catalogues disagree on what a merge keeps,
and say so. Fowler's refactorings keep observable behaviour. Stocker &
Zimmermann's Merge Endpoints compares test results "to ensure that clients are
served in the same way as before (both from a functional and from a
non-functional point of view)". Context Mapper guarantees only that "the result
is always a correct CML model which compiles without errors", which is model
validity. Jackson's Merge states what the merged concept permits, not what it
preserves. This entry's preservation precondition is its own. It rests on the
code-scale and endpoint sources. A tool that applies AR-7 does not discharge it
(catalogue-moves register §8.1; our reading). The catalogue-forces sources
cited here (CF-02, CF-05, CF-09, CF-65, CF-70, CF-72, CF-73 and CF-U2) are criteria:
they judge where a boundary should fall and preserve nothing.
The catalogue-smells register's record for CS-01 describes a smell, its
detection and its remedies by name, and states no preserved property.
The register's records for CS-40 and CS-42 describe smells, their recognition
and their remedies by name, and state no preserved property.
The catalogue-smells register's record for CS-20 describes a smell and three
remedies for it, one of them a merge, and states no preserved property.
The catalogue-smells register's record for CS-50 describes a smell and
remedies for it, one of them a merge, and states no preserved property.
The catalogue-smells register's record for CS-41 describes a smell, its
recognition and its remedy by name, and states no preserved property.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.9 rows C66 and C68, §5.3 and §11; the
underlying survey `docs/research/decomposition-moves-a.md` §1.4 (regrouping
and the Ousterhout–Martin exchange), §1.5 (Palomba et al., Sjøberg et al.),
§2.3 (regrouping triggers, including the interim pile) and rows 58 and 60 of its
move table; and
`docs/research/design-iteration.md` §9.4 and §13.2. Access is
survey-mediated, not a fresh primary-source read. No primary text is quoted
beyond short phrases the surveys quote.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-70, §1
(access and licences), §4 (inverse pairs) and §8.1. Its access was full for
Jackson, Context Mapper, Stocker & Zimmermann, HaRe and the SEI report. It was
summary for Cervantes & Kazman, Ambler & Sadalage, Fowler and Beck, and names
only for Zimmermann's table and Baldwin & Clark's combining operator. The
quotations are the register's, which it checked against its saved source
texts. Stocker & Zimmermann's catalogue is CC BY-ND and the books are
summarise-only, so nothing here adapts their wording. Fowler's Combine
Functions into Class, HaRe's Merging multiple definitions and Cervantes &
Kazman's Redistribute Responsibilities are cited in the register only. They
gave no alias here, because each groups code around data or relocates a
fragment rather than merging two units.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-65
and §1 (access and licences). Its access was full for Service Cutter's
thesis, Richardson's force page and *The Hard Parts* chapter 7. The
quotations are the register's, which it checked against its saved source
texts. Service Cutter's criteria data is Apache 2.0, but nothing here adapts
its wording, and the other two are summarise-only. The criteria names gave no
alias, because each names a reason to keep a boundary, not this move.
Service Cutter's CC-12 Predefined Service, a service that exists and is hard
to change, is left to the register's CF-80.

A second catalogue-forces merge used CF-70, CF-72 and CF-73, with the
register's §1, §4.3, §7 and §8.3. Its access was full for Rechtin's 1997
paper, Bhushan's case, Beck's essay, *The Hard Parts* chapter 7 and Martin's
2000 paper, and summary for Ousterhout's open material and debate,
Wirfs-Brock's notes, Riel's list, Nakagawa's account of Trimming and Lakos's
slides. The quotations are the register's. Lakos's CppCon 2016 slides permit
derivative use, but nothing here adapts any source's wording. The criteria
names (shallow class, conjoined methods, dispersed control, Trimming) gave no
alias. The records' name-only sources and the proposals not adopted are listed
in the register's dispositions for CF-70, CF-72 and CF-73.

A third catalogue-forces merge used the co-location half of CF-05, with the
register's §1 and §5.1. Its access was full for connascence.io and summary
for Khononov, whose book was not read. The quotations are the register's.
Connascence.io is CC BY-SA 3.0 and is briefly quoted; Khononov's material is
summarise-only, and nothing here adapts either wording. Connascence and
integration strength name kinds of coupling and gave no alias. The balance
rule, its quadrants as a classification and the strength orders are the
register's §5.1 rows and are not disposed here.

A fourth catalogue-forces merge used the merge side of CF-02, with the
register's §1, §4.2, §8.1 and §8.2, and records *The Hard Parts*' strand of
CF-09, which supports no field. Its access
was full for Martin's 2000 paper, Richardson's force page, the SEI report,
Service Cutter's thesis and *The Hard Parts* chapter 7, and summary for
Beck's newsletter and the SAiP slides. The quotations are the register's.
Service Cutter's criteria data and the SAiP slides permit adaptation under
their terms and the rest are summarise-only; nothing here adapts any source's
wording. The Common Closure Principle, design-time coupling and the
shared-code integrator name criteria and gave no alias. Register §8.1's
contraindication from Beck's limit is recorded as not added. The sources that
the records list without a quotation, and the proposals not adopted, are in
the register's dispositions for CF-02 and CF-09.

A fifth catalogue-forces merge used CF-U2, with the register's §1, §3.13 and
§4.1. Its access was full for Service Cutter's thesis and Richardson's force
pages. The quotations are the register's. Service Cutter's criteria data is Apache
2.0, but nothing here adapts its wording. The candidate is unmapped, since
team autonomy has no vocabulary key, so it gave no alias, route or relation.
The sources that its record lists without a quotation are in the register's
disposition for CF-U2.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-01,
with the register's §1, §4.1 to §4.5, §4.10, §6, §8.3 and §9. Its access was
full for the chapter 3 excerpt of *Refactoring*'s second edition, Garcia et
al.'s QoSA paper and Azadi et al.'s paper, and for Arcelli Fontana et al.'s
2016 paper, whose companion catalogue was not readable. Register §9 marks
the studies quoted as open, Dinu et al.'s as a preprint. The quotations are
the register's, which it checked against its saved source texts. The
comparison of the two detectors, the size of its oracle and Dinu et al.'s
counts of judged detections are the register's report, not quotations.
Every source quoted is summarise-only, and each is briefly quoted and none
adapted. The wording that register §1 lists as adaptable for this candidate,
Taibi, Lenarduzzi & Pahl's author version, Jerzyk & Madeyski's entry text
and the taxonomy steward's own, is not used. Shotgun Surgery, Scattered
Parasitic Functionality and the record's other names name a situation, not
this entry's mechanism, so none gives an alias. The evidence register's
catalogue-smells block says where this record's findings about a signal
that the entry states were put. The record's other sources, among them
three general sentences that are cited in no entry, and what was not
adopted are listed in its disposition for CS-01.

A second catalogue-smells merge used the register's CS-40 and CS-42, with its
§1, §4.3 to §4.6, §6, §7, §8.1, §8.3 and §9. Its access was open for the
service-based repository's entry files, and full for Jerzyk & Madeyski's
entries, Taibi et al.'s author version, Tighilt et al.'s author copy,
Richardson's posts, the chapter 3 excerpt of *Refactoring*'s second edition
and the design-smell authors' article; summary for their book, for Brown et
al.'s catalogue and for Riel's list; and open for the studies. A podcast with
authors of *The Hard Parts* is known here by two fragments that the register
quotes. Sharma's taxonomy is thin for these entries and restates a book that
the register did not read. Nothing is quoted here: each source is paraphrased,
and the quotations are in the evidence register's dispositions for CS-40 and
CS-42, where the mining register checked them against its saved source texts.
A figure given without a source's sentence is the register's report. The
repository's wording, Jerzyk & Madeyski's entry text and Taibi et al.'s author
version permit adaptation under their terms (MIT, MIT and CC BY-SA 4.0), and
the rest is summarise-only; nothing adapts any source's wording. The records'
names, among them Nanoservices, Microservice Greedy, Lazy Element,
Poltergeists, Speculative Generality and Unutilized Abstraction, name a
situation and not this entry's mechanism, so none gives an alias. Both
records' Kinds lines give `over-split`, this entry's route, and no route is
added. The records' other sources, and what was not adopted, are listed in
those dispositions.

The catalogue-smells merge for CS-20 used that register's record, with its §1,
§4.9 and §8.1. Its access was open for the preprint of Neri et al.'s review
and for the author version of Taibi, Lenarduzzi & Pahl's taxonomy. Both are
paraphrased here and neither is quoted or adapted; the quotations are in the
evidence register's disposition for CS-20. The record gives `over-split`,
this entry's route, as a secondary kind, and no route is added. Its other
sentences are recorded in the three entries that its heading names.

The catalogue-smells merge for CS-50 used that register's record, with its §1
and §4.9. Nothing is quoted here: a caution on a merge is consistent with
fields that the entry already has, a cycle as a signal and the caution as a
failure mode are recorded as not adopted, and the quotations are in the
evidence register's disposition for CS-50. The record gives
`dependency-tangle`, which is not this entry's route, and no route is added.

The catalogue-smells merge for CS-41 used that register's record, with the
Exceptions line of CS-09 and the register's Findings, §1, §4.3, §4.4, §4.6,
§4.9, §6, §7, §8.1 and §9. Its access was full for Fowler's Middle Man, in both editions,
and for Jerzyk & Madeyski's entry; summary for Riel's list; and open for the
studies. Sharma's taxonomy is thin for this entry and restates a book that
the register did not read. Nothing is quoted here: each source is
paraphrased, and the quotations are in the evidence register's disposition
for CS-41, where the mining register checked them against its saved source
texts. A figure given without a source's sentence is the register's report.
Jerzyk & Madeyski's entry text and the taxonomy steward's own wording permit
adaptation under their terms (MIT), and the rest is summarise-only; nothing
adapts any source's wording. Middle Man
and the record's other names name a situation and not this entry's
mechanism, so none gives an alias; remove middle man is an alias that the
entry already carries. The record gives `over-split`, this entry's route,
and no route is added. The record's sentences on how a middle man comes
about are cited in the entry for hiding a delegate. Its other sources, and
what was not adopted, are listed in that disposition.

The catalogue-coordination merge for CC-04 used that register's record, with
its §1 and §5.3. That register read Wirfs-Brock's tutorial notes in full, and
holds *The Hard Parts*' glosses as secondary. Both are summarise-only, and
nothing here adapts their wording; the quotations are the register's checked
quotations. The record gives `over-split`, this entry's route, as the merge
branch's kind, and no route is added. Collapse names a remedy and gives no
alias. The record's other sentences, and what was not adopted, are in the
evidence register's disposition for CC-04.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-merge-moves-k166`; revision 2 by
`forwarding-test-between-delegate-and-merge-k352`; revision 3 by
`forwarding-test-between-delegate-and-merge-k356`. Admitter: each authoring
session, acting under the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`) for revision 1, and under the commission for the
catalogue's admission leaves (`catalogue-breadth-k20`) for revisions 2 and 3.
Independence: **self-admitted**: author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows because both the shared
decision branch and the pure-forwarding branch are merges of the same boundary;
the pure-forwarding branch takes a unit every operation of which only
forwards, so a unit with an operation of its own fails it whatever share of
its operations forward, and removing the forwarders of a server that is
mostly forwarders to one delegate and keeps operations of its own is the
structural recovery of hiding a delegate; the price-display near miss tests the independence-of-consumers
(quality) condition, distinct from the contrast's justification condition. The
evidence register holds the record.

Author and admitter of revision 4:
`publication-scoping-facade-retirement-b-k546`, acting under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`), as the repair of
`requirement-branch-publication-scoping-k223`. Independence is again
**self-admitted**: the author and the admitter are one session. The whole entry
was read against the entry form. The route, its `either` answer, the near miss
and the contrast are unchanged. `requirement` is triggered by the branch that
retires a published form of the merged units or ends a published guarantee the
boundary gave, by publication and not by the consumer inventory, and is read per
published element so that a retained forwarder exempts only what it still
delivers unchanged.

**Revision record.** Substantive revision 5 repairs one finding of review
`publication-scoping-facade-retirement-b-review-k557` (F2): the alternative of
keeping the forwarder beside the combined unit is qualified by the published
forms and guarantees the forwarder must still deliver, so presence of the
forwarder no longer earns credit for a promise the merge changes. The change is
material. Substantive revision 4 repairs the publication scoping
(`requirement-branch-publication-scoping-k223`, its classification record
`docs/catalogue-evidence/requirement-branch-publication-scoping-k223.md`). The
entry declared no `requirement` field, though its Transition retired the
forwarder of a published merged unit on the last consumer's move and once every
consumer's owner had confirmed, which drops a published form on an inventory
basis. It now declares the field, scoped to the branch that retires a published
form of the merged units or a middle man's published operations, or ends a
published guarantee the boundary gave, and separates retiring a form from
revising one guarantee of a form that stays offered. The introduction, the
authority precondition, the preservation precondition, a new Application step,
the transition's end condition, the contracts, the obligation rows, the costs,
the falsifiers, the recovery and the positive case state the same test:
publication triggers the record, whoever has moved, and the confirmation of each
consumer's owner says only when the owner may retire the form. A unit and
boundary that were never published need only the finding. The route, the
routing answer, the signals, the other preconditions, the contraindications, the
near miss and the relations are unchanged. Revision 3 had no recorded
application, so no exposure is carried. Earlier history, to revision 3: Revision 1 was the first admitted
text. Revision 3, by `forwarding-test-between-delegate-and-merge-k356`,
integrating review `forwarding-test-between-delegate-and-merge-k355` (F3) on
the repository owner's decision to repair and review once more: the
middle-man branch's redirected callers come to know the delegate and how to
reach it, which the Contracts and an introduced obligation row now state,
with a change that reaches them counted as the merge's cost. Everything else
is unchanged. Revision 2 had no recorded application, so no exposure is
carried. Revision 2, by `forwarding-test-between-delegate-and-merge-k352`: the
route's forwarding test asks that every operation of one unit only forward to
the other's, so that the unit has none of its own; the first precondition's
cell says so, and points a server that keeps an operation of its own and is
mostly forwarders to one delegate to the structural recovery of [hiding a
delegate behind its server](entry-hide-a-delegate-behind-its-server.md), which
names that case at its revision 2; Application step 2 deletes the forwarding unit with its
forwarders; and three evidence rows say that Fowler's half does not meet the
test, and how the difference between the fields is settled. The third signal
keeps mostly, as an inquiry. Revision 1 had no recorded application, so no
exposure is carried. Consumers identify this text by its enclosing VCS commit
or export digest. An editorial
change by `seed-boundary-consolidation-k167` linked the now-admitted
consolidate-deployment-keep-the-logical-boundary (DM C69) alternative in the
contraindications and in Relations; no claim changed. An editorial change by `worked-examples-k30` named the worked example in Examples; no claim changed. An editorial change by `moves-over-split-k196` merged the catalogue-moves register's CM-70: four aliases for established names, the catalogues' own evidence and what each source preserves. No claim changed. An editorial change by `forces-invariants-and-requirements-k262` merged the catalogue-forces register's CF-65 as evidence for the justification precondition, with no alias. No claim changed. An editorial change by `forces-over-split-k263` merged the catalogue-forces register's CF-70, Rechtin & Maier's strand of CF-72 and CF-73 as evidence for the signals, the Forces and the unproven-boundary contraindication, with no alias, and stated that the criteria sources preserve nothing. No claim changed. An editorial change by `forces-hiding-and-variation-k268` merged the co-location half of the catalogue-forces register's CF-05 as evidence, in general form, for the opening claim and the Forces, with no alias. The tight-coupling quadrant as a signal and the low-cohesion quadrant as a near miss are recorded as not adopted. No claim changed. An editorial change by `forces-placement-and-cohesion-k269` merged the merge side of the catalogue-forces register's CF-02 as evidence, with no alias: in general form for the opening claim and the common-change test, and Richardson's lockstep observation for the first signal. Beck's limit is recorded as consistent with the first precondition and the baseline row for the common-change test, and as differing from the forwarding test, which the entry keeps. *The Hard Parts*' strand of CF-09 is recorded and supports no field. A contraindication against merging on static dependency alone, a search for notes as a signal, co-access as a test, shared code as a reason to join services, its figure as a threshold and a domain-or-infrastructure label as a condition are recorded as not adopted. No claim changed. An editorial change by `forces-unmapped-and-screened-k274` merged Service Cutter's CC-3 from the catalogue-forces register's unmapped CF-U2 as evidence, in general form, for the team line that the justification precondition asks about, and recorded its difference from the authority precondition, with no alias, route or relation. No claim changed. An editorial change by `smells-change-scatter-k320` merged the catalogue-smells register's CS-01 as evidence, with no alias, route or relation. Fowler's description of shotgun surgery is consistent with the first signal, and no more, and Palomba et al.'s account of detection with the first precondition, for the common-change test. What studies of the smell found is recorded by kind, as limits on what that signal shows, with the two statements that the register has on acting on a smell. Fowler's second-edition remedies are read against the opening's claim, each consistent with a field and no more, and the row says where that edition differs from the claim. Garcia et al.'s sentences are consistent with the first contraindication, and no more. A second near miss, a contraindication for components that cannot be modified and a metric's or a detector's report as a signal are recorded as not adopted. No claim changed. An editorial change by `smells-over-split-k325` merged the catalogue-smells register's CS-40 and CS-42 as evidence, with no alias, signal, test, near miss, contraindication, cost, route or relation. Two catalogues' statements of an over-fine unit are consistent with the route's opening clause and with the second clause of the fourth signal, and no more, and three one-line remedies with the Contracts. What the smell catalogues recognise such a unit by is recorded as not adopted, beside the first precondition's refusal of size, with what the record has on the smells so recognised. Richardson's balance at the scale of services, a merge that goes too far and the benefits of smaller units are read against the Forces and the fields that count a cost; no contraindication or failure mode is added, and his floor of one service for each team is recorded as not adopted as an observation. What the smell catalogues say of an unused hierarchy is consistent with the second half of the third signal, and no more, and the remedies that Fowler's second edition names for speculative generality with the row that gives the smell as a trigger; his test for the smell is recorded as not adopted as a signal, with what the record has on the smell. One passage in the Agent premise records the register's hypothesis for the trials. No claim changed.
An editorial change by `smells-invariants-k329` recorded, from the
catalogue-smells register's CS-20, two catalogues' advice to merge services
that share a database or reach each other's private data as consistent with
the move in general form and no more, and data that two services both reach
as not adopted as a signal. No alias, signal, test, route or relation was
added. No claim changed.
An editorial change by `smells-cycles-and-direction-k330` recorded the
proposal that the catalogue-smells register's CS-50 makes for this entry, a
cycle between two small units as a signal with a caution as its failure mode.
It is not adopted; the caution is consistent with the third contraindication
and the Costs, and no more. No signal, test, failure mode, route or relation
was added. No claim changed.
An editorial change by `smells-delegates-and-forwarders-k331` merged the
catalogue-smells register's CS-41 as evidence, with no alias, signal,
threshold, test, contraindication, cost, route or relation. Fowler's
proportion for a middle man is consistent with the first half of the third
signal where more than half of a class's methods delegate, and no more, and
is not adopted as a threshold; his remedy names an alias and shows no clause
of the route. The register's reading of Palomba et al. 2018 bears out the
row that reports that study through a survey. What two catalogues say of
delegation and encapsulation is consistent with the route's opening clause,
and no more. A contraindication for a forwarder that hides something is
recorded as not adopted: the sources assert the trade-off with no case. The
row records that this entry's fields do not state one quantity for a unit
that forwards, gives a reading as a reading, and settles nothing. No claim
changed.
An editorial change by `coordination-ownership-and-writers-k364` merged, from
the catalogue-coordination register's CC-04, Wirfs-Brock's collapse of objects
that require the same information as consistent with the move in general form,
and the caution on roles that are too small as consistent with the small half
of the two costs, and no more. No alias, signal, test, route or relation was
added. No claim changed.

**Agent premise.** The human-era premise behind erring towards decomposition is
that an over-split can always be inlined at low cost by someone who knows the
code. Scattering code across units probably costs an agent's reading too, and
possibly more (DM-A §5.8 and DM §5.3: hypothesis, consistent with the
human-comprehension studies), which favours merging when the two-sided tests
fire. An agent that can inline cheaply weakens the reversibility argument in
the other direction as well: what an agent can merge cheaply it can also split
cheaply, so the deciding cost is every later reader's context, which does not
obviously change. Merges that span files are where the survey's two
abstract-only agent-refactoring results (Gautam et al. 2025; Liu et al. 2024)
report failures, so the hypothesis is to stage them, one verified operation at
a time (DM-A §2, agent lens). The catalogue-forces register reads Ousterhout's
conjoined units the same way: both must be loaded to understand either,
whoever reads them (register §8.3, inference). Both directions are hypotheses
for the trials.
The catalogue-smells register sets against this entry's kind the claim that
agent-driven development favours small modules (its §8.3). On the human-era
evidence that it read, the opposition to small units is weak at the class
scale, where owners do not see lazy classes as a problem and no effect is
measured, and strong but asserted at the service scale. Its hypothesis for the
trials is that the two stated costs of a split, an operation that spans many
units and a change that spans many units, are what to record, and not unit
size.

## Examples

**Invented positive case.** In the tournament tool above, the last five rule
changes each touched both the bracket and the seeding units, and the reader
needed both to follow an advance. The two are used only by the tool's own
schedule builder, which one person owns, and neither is deployed or tested
apart. Neither is published outside the tool, so the requirement record states that
finding. Fold the seeding unit into the bracket unit, remove the duplicate
table of entrant slots that each kept, and keep the seeding unit's old entry
points as forwarders until the schedule builder has moved. The next bye rule
touches one unit. The middle-man branch is the same move on a different fact: a
registry class whose every method forwards to a store, and which no caller
uses for anything else and which was never published, is removed and its
callers use the store. Had the registry been a published library class, deleting
it would drop it, and need the record, even with no known caller.

**Invented contrast.** A plugin host and the data adapter it hands to plugins
change together for every new capability. A designer proposes folding them.
Unlike the near miss, no other consumer depends on the adapter. The
justification condition fails instead: the host runs untrusted plugins in a
restricted process and the adapter is the only code allowed across that line,
so the boundary supplies a trust separation the merge would drop. Keep the
logical boundary and consolidate only what does not cross the trust line.

**Worked example.** The skill's `references/example-existing-system.md` replays Istio's consolidation of always co-released units as a contrasting case. It is a replay, not an application record, and leaves this entry untested.
