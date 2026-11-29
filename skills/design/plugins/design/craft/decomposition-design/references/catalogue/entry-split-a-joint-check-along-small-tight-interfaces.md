---
id: split-a-joint-check-along-small-tight-interfaces
substantive-revision: 1
title: Split a joint check only along small, tight interfaces (compositional checking with designer-supplied assumptions)
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [compositional model checking, assume-guarantee model checking, small tight interfaces, exact interface, context constraints, learned assumptions]
conditional: [checkability, transition]
---

# Split a joint check only along small, tight interfaces

Adapted from row D9 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK10.14. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

A named property that needs the whole group of components is checked one
component at a time. Each component is checked against an assumption about the
others, stated over the events or variables the components share, and each
assumption is then checked against the neighbour it describes. The split pays
only when every assumption is **small**, so that it has few states, and
**tight**, so that it admits little behaviour the real neighbour lacks. No
worst-case result makes the split easier than the joint check, and the surveys'
largest independent evaluation found that most automated splits lost. Where the
cost did fall, a person had supplied the interface or the structure. The
obligation moves and grows a new part: the joint state moves onto the
assumptions and their discharge, and choosing the partition is a cost that no
survey prices.

## Selection

**Entanglement.** An invented room-booking service has a calendar, a room
allocator and a notifier. The property to be checked is that no room is
booked twice and that every confirmed booking is announced exactly once. The
checker explores every interleaving of the three components' steps, and its
budget is spent by the time a fourth room is added. The team proposes checking
the allocator alone under an assumption about the calendar: for each room, at
most one request is open at a time, and requests arrive in slot order. That
assumption is a few conditions over two event kinds, and every calendar the
service will ever have already behaves that way. The allocator's check then
no longer explores the calendar's internal states.

### Route: joint-verification

**Choose when:** A named property is checked over the joint behaviour of
several components, and the cost or feasibility of that check is set by how
the components' steps interleave; the components interact through a few events
or variables, small next to their internal state; each component's assumption
about the others can be stated as a safety property over those events or
variables and is tight, admitting little behaviour the real neighbour does not
have; and the joint check is dear enough, or out of reach, that paying for the
premise checks is a real alternative. Check
[the preconditions](#conditions), especially the tightness condition and the
discharge condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The small-and-tight condition, the worst-case limit, the measured losses
of loose splits and the successes with designer-supplied interfaces are
Kupferman & Vardi's, Cobleigh et al.'s, Graf & Steffen's and Cheung & Kramer's,
via CR D9 and CR-A §3.2. The unpriced partition is Chen et al.'s via CR §5.3.
The wish to keep the split from touching the components' owners, and the
requirement that the baseline be run at matched bounds, are synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. Before the move it does:
the check has to explore how the components' steps interleave, and the move
exists to replace that exploration with per-component checks under stated
assumptions. Where the property does not depend on such interference, each
component's check is already independent, there is no joint check to split, and
the entry is outside the `yes` stream. It is not offered under `no`, because
the sources' cases are of properties that did need the joint behaviour. The
survey states the cost of splitting and its conditions; placing the move under
the interference fact is the synthesis's EK10 placement, not a property the
sources state.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the joint check of one group into a check of each
component under an assumption. The components and their owners do not change.
What one party held, the argument that the property holds of the whole group, is
divided among per-component checks and the stated assumptions that join them, so
the current-unit regroup alternative, checking the group together, is owed (see
[Relations](#relations)). A designer who redraws a component boundary to make an
interface tighter is applying a different move with its own contract.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: a check of the coupled group exhausts its budget as parts
  or instances are added, and the parts interleave freely, so that most steps of
  one do not wait for another (a survey-side inference from CR-A §3.1, which
  places the explosion in independent interleavings, and from CR T1).
- `joint-verification`: each part talks to the others through a few events or
  variables compared with its internal state, and someone can state in a few
  conditions what the part may assume of them (CR §8.5, the first two of its four
  conditions, from CR-A §2.7).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The parts interleave independently and do not synchronise on nearly every step | Quality | For each candidate part, record the share of its steps that depend on another part and the size of the interface against the part's own. CR §6.4 lists synchronisation on most steps among the proxies both surveys supply without naming them as such, and CR T4 lists it as a trial still to run, so a prediction from a design is a hypothesis and makes the split a probe candidate. If the interface would be as large as the part, keep the group together (see the baseline row in [Relations](#relations)) |
| Each assumption is a safety property over events or variables visible at the interface | Well-formedness | State the assumption as a condition on what must not happen. A liveness assumption cannot be assumed circularly without further side conditions (CR-A §2.1), so argue progress separately. The form of the statement is [state what a component assumes of its environment](entry-state-environment-assumptions.md) |
| Each assumption is tight: it admits little behaviour the real neighbour lacks | Quality | Record the interface's size, and how far the assumption over-approximates the real environment, and the checking cost at matched bounds (CR T1's experiment). CR-A reports Cobleigh et al.'s learned assumptions as often tiny, yet "they often allowed behavior that did not occur in S2", and the premise check cost more than the monolithic one. To tighten one, add the context the neighbour actually provides, or give an exact interface; if neither is possible, the split fails this condition |
| The designer supplies the assumption, or an exact interface, and does not rely on a learner to find it | Quality | Write each assumption by hand from the neighbour's behaviour. CR-A: where the growth class changed, "people supplied the decomposition or the structure". An automated learner is a delivery to record with its cost, and whether an agent supplies tight assumptions is untested (CR T1) |
| Each assumption is discharged against the actual neighbour's guarantee, and that premise check's cost is counted | Preservation | Name who discharges each assumption, and cost the check. A split whose premise checks together cost more than the joint check has not saved anything, which is the reported result for most automated splits |
| The cost of finding the partition is counted, and the split is compared with the joint check as a whole | Quality | Record every partition tried and the total spent, not the best result. CR §5.3: "finding a good partition is an unpriced cost that neither the checker nor the published wins pay" |
| Auxiliary assertions or ghost state that the discharge needs are stated on the interface, not inside a component | Well-formedness | CR-A §2.1: auxiliary assertions "need be defined only on the interface of the component processes" (Namjoshi & Trefler 2010). A discharge that needs one component's internal state has moved the joint state into it |
| The interfaces stay stable enough to be reused across changes | Quality | Count how often the interface events change against how often the components change. An interface that changes with every component change repays its premise checks each time (CR §8.5, third condition) |
| The owner of each stated interface accepts it as the boundary of the component's checked claim | Authority | Name who decides what a component may assume, and who is told when it changes, since every component check now rests on it |

**Contraindications and alternatives.** If the parts synchronise on nearly every
step, the interface approaches the parts in size, and the joint check is the
cheaper instrument (CR-A §4.5); keep them together. If the only assumptions the
designer can write are loose, the cost moves onto the premise check: 89% of more
than 43,500 two-way automated splits were worse than monolithic checking. If the
interference is over shared state between threads and the property is proved
rather than model-checked, use
[rely and guarantee conditions](entry-give-each-thread-a-rely-and-a-guarantee.md).
If the interleavings come from concurrency the system can do without,
[take it out of the verified scope](entry-take-concurrency-out-of-the-verified-scope.md)
and the joint obligation goes with it. If the components are concurrent objects,
[choose linearizable objects](entry-choose-linearizable-objects.md), whose
locality theorem supports separate proofs with no assumption to write. If all
that is wanted is that the contract be stated, without a claim that checking gets
cheaper,
[state the environment's assumptions](entry-state-environment-assumptions.md).

**Near miss.** An invented report generator reads a snapshot file that an
exporter writes once, and the property is that every report row matches a row of
the snapshot. It looks like the entanglement, because it is two components with
a small interface between them, and a split with an assumption about the
exporter is easy to write. But the property is about the generator's reading of
a file that no longer changes. It does not depend on interleaving with the
exporter, so there is no joint check to split. The route's premise fails. Check
the generator alone against the file it reads.

**Forces.** The checks of the components are smaller than the joint check, and
where the interface is exact the cost can grow linearly where the joint check
grows with the product: with exact interfaces the largest intermediate state
space grew from 20 to 32 states in a synthetic family, where stepwise
minimisation without them built one larger than the whole (Graf & Steffen 1990,
T, one measured table). The price is that the exponent moves onto the assumption
(Kupferman & Vardi 2000: the approach "can be practical only for very small
assumptions"), that a person has to supply the interface, that the premise
checks are extra work, and that the partition has to be found. Its evidence is
theory, one designer-supplied experiment, one negative sweep and best-of-n
reports by the tools' authors. CR grades the row High, and that grade belongs to
CR §5.3's agreement about what decides the outcome and what is unpriced, not to
a measured benefit.

## Application

1. The designer names the property and the group of components whose joint
   behaviour it needs, and runs or estimates the joint check as the baseline,
   at a bound both routes can reach.
2. For each candidate split, the designer lists the events or variables the
   parts share, and records the interface's size against each part's.
3. The designer writes each component's assumption about the others as a safety
   property, by hand, and states the component's guarantee under it. Any
   liveness argument is set aside as its own obligation.
4. Each component is checked against its guarantee under its assumption alone.
5. Each assumption is discharged against the actual neighbour's guarantee, and
   the premise checks are costed. Auxiliary assertions are stated on the
   interface.
6. The record compares the total, the component checks, the premise checks and
   the partitions tried, with the joint check at the same bound, and names the
   observation that would end the arrangement: a premise check dearer than the
   joint check, or an interface as large as a part.

**Transition (conditional field).** The assumptions are added beside components
that already have consumers, as check-only text. Nothing that a consumer sees
changes, so the supported stopping states are the joint check alone, and the
split check for the components whose assumptions have been discharged, with the
joint check kept for the rest. A component whose real neighbour is found to
violate its assumption stops there for that assumption, and the assumption is
corrected or the group is kept together. Redrawing a boundary to make an
interface tighter changes what consumers of the components see, is a different
move, and needs its own transition.

**Verification benefit (conditional field).** The property is the one named for
the group, and the boundary is the interface between the components. The proxy
for joint extent is the state a check has to hold together: before, the product of
the components' states over the interleavings of the whole; after, each
component's own states plus the size of the assumption it checks against, plus
the cost of discharging each assumption. The claimed benefit is that the largest
piece of a check is smaller than the product, and it depends wholly on the
interface being small and tight. That rests on Graf & Steffen's and Cheung &
Kramer's designer-supplied cases against Cobleigh et al.'s sweep, and CR gives no
figure for a design that has not been tried. The composition obligations that
remain are the assumptions and their discharge, the liveness argument, the
auxiliary assertions on the interface, and the search for the partition. The
joint extent left after the split, not the number of interfaces, is the measure.

## Result

**Contracts.** Each component states an assumption over the shared events or
variables and a guarantee under it. Each assumption is a safety property, tight
enough that the record shows its size and its over-approximation. The record
names who discharges each assumption and what that costs, and it holds the joint
check as the reference at the bound both can reach.

**Preserved obligations.** Preserve the component's behaviour for every consumer,
and the property that was checked jointly.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| The named property holds of the whole group | Retained, and argued from the component checks and the discharges | The assembled argument, compared with the joint check at a shared bound |
| Each component meets its guarantee under its assumption | Moved to the per-component check | The component's own check |
| Each assumption holds of the real neighbour | Introduced, with a named discharger | The premise check against the neighbour's guarantee |
| Progress and liveness | Not carried by safety assumptions; retained as a separate argument | A named liveness argument or test |
| Auxiliary assertions the discharge needs | Introduced on the interface | The list, stated over interface variables |
| The cost of finding the partition | Introduced, and counted | The list of partitions tried and the total spent |
| Components' behaviour for consumers | Retained, because the assumptions are check-only | The components' existing tests, before and after |

**Costs and failure modes.** A loose assumption makes the premise check dearer
than the joint check, and that was the outcome for most of the 43,500-odd
automated splits reported. A learner can find assumptions that are small and
still loose. The evaluations that favour the technique were built by its
authors, were chosen because the monolithic checker struggled, or reported the
best of several splits, and CR-A found no independent replication of a measured
compositional success. An assumption that is too weak proves nothing about the
guarantee, and one that is too strong describes a neighbour that does not exist.
A discharge that needs a component's internal state has taken the joint state
back into the component. The premise checks and the search for the partition are
work the joint check did not need.

## Check and recovery

Check **preservation** by running the joint check and the split check on a
bound small enough for both, and confirming they agree on the property, and by
running the components' existing tests before and after. These are proposed
checks, not results.

Check **improvement** by comparing the joint check's cost with the total of the
component checks, the premise checks and the partitions tried, at matched
bounds, and by recording the interface's size and the assumption's
over-approximation. Falsifiers include a premise check dearer than the joint
check, an interface as large as a part, an assumption that admits behaviour the
real neighbour never shows, a discharge that needs a component's internal state,
and a partition found only after many tried splits that the record does not
count.

**Inverse/recovery.** Return to the joint check of the group, which is the
reference throughout and costs nothing to keep. Recovery is safe at any point
because the assumptions are check-only. Redrawing a component boundary to make
an interface tighter is a separate change and is recovered separately.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The joint check is affordable, or the parts synchronise on nearly every step and the interface would be as large as a part |
| `alternative-to` regroup | Check the coupled parts together as one unit, and where they are separate units, merge them (unlinked) | The joint check is the baseline the split is measured against; CR D10, whose register disposition is that it is the kind's unchanged baseline and not a move. If the scoped design has no separate units, record that structural fact rather than invent a pair |
| `composes-with` | [State what a component assumes of its environment](entry-state-environment-assumptions.md) | Each assumption is stated in the form that entry gives; this entry adds the size, tightness and cost conditions, and that entry's own contraindication is this entry's failure case |
| `alternative-to` | [Give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md) | The interference is over shared state between threads, and the property is proved by a per-thread argument and not model-checked component by component |
| `alternative-to` | [Take concurrency out of the verified scope](entry-take-concurrency-out-of-the-verified-scope.md) | The interleavings come from concurrency that the system can do without, so removing it removes the joint obligation |
| `alternative-to` | [Choose linearizable objects](entry-choose-linearizable-objects.md) | The components are concurrent objects, and the locality theorem gives separate proofs with no assumption to write |
| `inverse-of` | Merge the components' checks back into one joint check (unlinked) | The premise checks cost more than the joint check, or the interface proves as large as a part |

## Evidence

**Origin.** Adapted from CR's D9 design choice, carried as the synthesis's row
EK10.14 under joint verification scope. The routing predicate, the matched-bound
comparison, the counting conditions, preconditions, near miss, cases and field
structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| No worst-case result makes compositional or open-system checking easier than monolithic checking; the best is "not harder", and the increase is "solely due to the assumption", so the approach "can be practical only for very small assumptions" | CR-A §3.2, quoting Kupferman & Vardi 2000 (T, PSPACE- and EXPSPACE-completeness for assume-guarantee checking with a branching-time guarantee). One theory paper. CR-A adds the authors' own note that "in many examples the assumptions do tend to be of a very small size", which is an empirical premise resting on examples, not a result |
| "Overall, with both FLAVERS and LTSA, 89% of the decompositions are worse than monolithic verification"; assume-guarantee checking allowed larger systems on eight of 32 subjects for one verifier and none of 30 for the other | CR-A §3.2, Cobleigh, Avrunin & Clarke 2008 (X): more than 43,500 two-way decompositions, two verifiers, 1.54 CPU-years. CR-A read it in full. It is one evaluation, by the authors of a learning technique, of automated splits |
| The learned assumptions were often tiny, and "they often allowed behavior that did not occur in S2", so the premise check cost more than the monolithic check; the authors' own intuition for choosing decompositions "was not good" | The same source and section. CR-A's inference from it is that an assumption helps only if it is small and tight, and that this is a property of the design's interfaces, which the checker cannot supply |
| Where the growth class changed, people supplied the decomposition or the structure: with exact interfaces the largest intermediate grew "from 20 to 32 states", where stepwise minimisation without them built 2,916 states against a global 2,017 | CR-A §3.2, Graf & Steffen 1990 (T, with one measured table, a synthetic family). One source, and the example is synthetic |
| Context constraints did the same for compositional reachability analysis; without them the prototype "fails … with a system containing more than six clients, due to exhaustion of swap space" | CR-A §3.2, Cheung & Kramer 1996 (X). One source |
| The positive evaluations share three features: their authors built the technique, their benchmarks were chosen or padded or reported the best of several splits, and none shows automated assume-guarantee checking changing the growth class; no independent replication of any measured compositional success was found | CR-A §3.2, from its pass P5. It is CR-A's characterisation and its search result, not a count |
| Whether a compositional check wins is decided by the partition and the assumption, and "finding a good partition is an unpriced cost that neither the checker nor the published wins pay" | CR §5.3 at High: A (Cobleigh et al.) and B (Chen et al. 2010, reached through a paper A did not read) agree. CR's combiner read Chen et al. 2010 and reports a five-case study by the tool's authors that chooses the best of n trials. CR-B's row: "selected best-partition results do not price discovering a good partition". In the one arbiter case the averages are 5 minutes 20 seconds against 5 minutes 18 seconds, on CR's reading |
| A learned or inferred assumption lowers labour and does not remove the discharge | CR §10.2's D9 row, agent-premise column, quoting CR-B: "Search automation changes labour, not the need for discharge". Whether agents supply tight assumptions is untested (CR T1) |
| Small, tight interfaces are the condition, and tight coupling makes the interface approach the part | CR-A §2.7 and §4.5 and CR §8.5 (Moderate), stated as an inference from the sources above and from Clarke, Long & McMillan 1989 (T, hedged). This entry cites it as a contraindication and does not treat Clarke et al. as support for the move |
| The routing answer, the matched-bound and counting conditions, the report-generator near miss, the room-booking cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Not carried.** CR's D14 row (restrict each module's verification conditions to a
decidable fragment, EK10.10) is not part of this entry. Neither survey says that
D9's tight-interface condition is what makes D14's per-module conditions
decidable, and Taube et al. 2018 is cited by CR-A for the structure of proofs into
modules, not for interface size. No relation is claimed, and the register records
the outcome against EK10.10. Gu et al. 2022's decomposition of design models is
CR's D23, read in a later family, and is not used here.

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.2 row D9, §5.3, §6.4, §8.5 and
§15's T1 and T4; the underlying `docs/research/compositional-reasoning-a.md`, §2.1,
§2.7, §3.1, §3.2, §4.5 and the D9 row of its design-choice table; and
`docs/research/compositional-reasoning-b.md`'s row on learned assumptions. Access
here is survey-mediated, with no fresh read of Kupferman & Vardi, Cobleigh et al.,
Graf & Steffen or Cheung & Kramer. The reading of Chen et al. 2010 is CR's own
primary check, labelled the combiner's. No primary text is quoted beyond the
surveys' short quotations.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The reported studies remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-interface-specification-styles-k172`. Admitter: the same session, acting
under the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted**. The author and the
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form. The `joint-verification`
route answers `yes` because the property needs the joint interleavings that the
move replaces, and the report-generator near miss tests that premise. The contrast
in the examples tests the tightness and coupling condition (quality), a different
fact. The Boundary effect separates the joint check, so the typed regroup is
present and unlinked. No `requirement` field is declared: the assumptions are
check-only and drop no promise a consumer holds. The evidence register holds the
record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.

**Agent premise.** CR D9's agent-premise column reads "Search automation changes
labour, not the need for discharge", and "Whether agents supply tight assumptions
is untested (T1)". An agent may write and try assumptions and partitions
cheaply, and Graf & Steffen's remark that a wrong interface guess "will never lead
to wrong proofs" makes guessing safe in their method. Neither changes whether an
assumption is tight or whether the premise checks cost more than the joint check.
All are hypotheses for the trials.

## Examples

**Invented positive case.** In the room-booking service, the allocator and the
calendar share two event kinds, a request for a slot and a decision on it. The
team writes the allocator's assumption by hand: for each room, at most one
request is open at a time, and requests arrive in slot order. It is a safety
property over those two events and matches every calendar the service has. The
allocator is checked against it, and the assumption is discharged against the
calendar's guarantee. The record puts the joint check of the three components at
its budget at four rooms, the allocator's check and the premise check at a small
part of that at the same bound, and the partitions tried at two. It names the end
of the arrangement: an assumption whose premise check costs more than the joint
check, or a calendar that begins to send overlapping requests.

**Invented contrast.** In the same service, the allocator and the notifier
proceed in lock step: the notifier acknowledges each allocation before the
allocator takes the next. Unlike the near miss, the property does depend on their
interleaving. The tightness and coupling condition fails instead (quality): the
events they share are nearly the whole of the notifier's state, so an interface
tight enough to be sound is as large as the notifier itself, and a looser one
lets the allocator's check run against notifiers that acknowledge in any order.
The premise check would cost more than checking the two together. Keep the
allocator and the notifier as one group, check them jointly, and split only the
calendar from that group.
