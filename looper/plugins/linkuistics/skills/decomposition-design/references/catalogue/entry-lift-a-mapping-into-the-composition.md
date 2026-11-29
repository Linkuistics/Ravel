---
id: lift-a-mapping-into-the-composition
substantive-revision: 3
title: Lift a per-instance mapping out of a part into the composition's configuration (lifting)
kind: redraw
entanglements: [implicit-composition]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
conditional: [transition, requirement]
---

# Lift a per-instance mapping out of a part into the composition's configuration

Adapted from candidate CM-61 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Jackson's draft post "Concept Configuration" (2024) in full. No licence was
found for that material, so this entry summarises it in its own words and
quotes only the register's quotations. The cases below are invented. They are
not executions or results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

A part's state holds a mapping between instances: which of its own instances
goes with which instance of another part, keyed or named by that other part's
identities. The part's actions take those identities only to find the
instance they concern. The mapping is not the part's own business. It records
how the two parts are paired in this system; the register classifies the
case as an association that belongs to how two concepts are configured
together, held inside one of them (CM-61, Kinds). Jackson's move takes it out: "Whenever a
concept state includes relational mappings, we can consider moving a mapping
outside the concept into application configuration state." (draft post, via
the register). The composition then holds the mapping as its own state. Its
rules write an entry when two instances are paired, and read it to hand the
part the instance an action concerns. The part keeps its own state and
actions, and names no identity of the other part.

The source's gain is simplicity: "The importance of lifting is that it
simplifies a concept by reducing its scope." (via the register). Its limit is
stated as bluntly: "Invariants prevent lifting." (via the register). Where a
rule relates the mapping's entries for different instances, lifting would
mean "maintaining this invariant in the synchronizations, violating the
concept design principle that all significant functionality is held inside
concepts." (via the register). The source's remedy is to carve the
invariant out first: "separate out the link assignment functionality in a
separate concept, and then lift the meeting concept." (via the register).
This entry reads that remedy by where the rule's state lies: as [one
consistency unit per invariant](entry-one-consistency-unit-per-invariant.md)
where lifting would split that state and that entry's whole predicate holds,
and as an unlinked carve-out where the
rule reads only the mapping's entries. Both are conditional `requires`
relations.

## Selection

**Entanglement.** An invented course platform has a Forum part whose state
maps each course to its forum, and each forum to its threads and posts. Every
Forum action takes a course identifier: post to the forum of this course, list
the threads of this course. The platform now wants forums for study groups,
which are not courses, and for each section of a large course. Neither fits:
Forum's state and actions are keyed by course, so a study-group forum needs a
made-up course, and a second forum for one course breaks Forum's own
one-per-course lookup. Nothing in Forum's purpose, holding discussions, needs
to know what a course is.

### Route: implicit-composition

**Choose when:** A named part's state holds a mapping between its own
instances and instances of another part, keyed or named by the other part's
identities; the part's purpose, its remaining state and its actions can be
stated without the mapping, because it uses the mapping only to find which of
its instances an action concerns or to record which instance of the other
part one of its instances goes with, and no result of its own actions is
computed from the mapping; no invariant relates the mapping's entries for
different instances, or ties the mapping to state that stays in the part,
beyond each entry's own multiplicity; the composition can own the mapping as
state of its own, with an owner that runs its rules and stated semantics for
reading and writing it, and with a stated outcome wherever a rule's write to
the mapping and a part's action can fail apart; and a named scenario needs the
part without the other part, with another pairing, or with a changed pairing.
Check [the preconditions](#conditions), especially the purpose, the
no-spanning-invariant and the failure conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its before-condition (relational mappings in a concept's
state), its gain (a concept of smaller scope), the invariant limit and the
remedy are Jackson's Lifting, via the register (CM-61). The purpose, failure,
composition-owner and named-scenario conditions are our synthesis, as is the
reading of the invariant limit as a condition on the mapping's entries for
different instances.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `implicit-composition` question asks whether the
required composition needs a shared mutable state owner. The mapping is
mutable state that the composition needs: it is written when two instances are
paired, and read whenever an action must reach the paired instance. It relates
two parts' instances, so it is shared between them. The move makes the
composition its owner, so the move needs `yes`. Where the pairing needs no
stored state, because it is fixed or can be computed from the parts' own
states, there is no mapping to lift. The answer is `yes` before and after the
move, so it does not tell this move from its inverse, holding the mapping in
one part again. The purpose and no-spanning-invariant conditions do: a
mapping that a part's own results are computed from, or that an invariant
across entries constrains, fails them. The state here is not an engine's
execution state, the `yes` branch of [connecting concepts by
synchronisations](entry-connect-concepts-by-synchronisations.md), nor pending
work, subscribers, exchange state or a flow's progress, which that entry sends
to an intermediary or a coordinator. It is a pairing between instances.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Before, the part held its own state together
with the pairing of its instances to the other part's. Afterwards, the part
holds only its own state, and the composition holds the pairing. A
responsibility under one owner is separated, so the current-unit regroup
alternative is owed: where the two parts are always used and changed
together, merge them, and the pairing becomes one unit's internal state (see
[Relations](#relations)). Keeping the mapping in the part is the baseline, not
the regroup.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `implicit-composition`: a part's actions take another part's identifiers
  only to find which of the part's own instances they concern.
- `implicit-composition`: the part cannot be used, tested or reused without
  inventing identifiers of a part it does nothing else with.
- `implicit-composition`: changing which instances go together, such as two
  of one part's instances for one of the other's, needs a change inside the
  part rather than in the composition.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The mapping, the part that holds it, the other part whose identities key or name it, and every operation that reads or writes it are named | Well-formedness | List the mapping's declaration, each of the part's actions that takes the other part's identities, and each outside reader of the pairing. A mapping that is not yet identified is not a candidate |
| The part's purpose, remaining state and actions can be stated without the mapping: it only finds the instance an action concerns, or records a pairing, and no result of the part's own actions is computed from it | Well-formedness | State the part's purpose in one sentence that names no other part. A mapping that is the part's purpose, such as a part whose business is associating tags with items, fails; see the contrast. A part action that computes a result from the mapping, such as a count of forums per course, is a result the composition cannot supply by resolving first |
| No invariant relates the mapping's entries for different instances, or ties the mapping to state that stays in the part, beyond each entry's own multiplicity | Well-formedness | List every rule over the mapping. An entry's own multiplicity, how many of the part's instances one identity of the other part may map to, such as at most one forum per course, moves with the mapping and is kept at each write. A rule across entries fails, whether it compares entries for different instances, such as no forum paired with two courses, or ties entries to the part's remaining state, such as no room held by two events whose times, kept in the part, overlap: "Invariants prevent lifting." (via the register). The enabling work depends on where the rule's state lies. Where the rule reads state that stays in the part, lifting would place that state in two units, a proposed split, so [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) is the enabling work where its whole predicate holds: carve that state and every operation that can break the rule into one unit first, then apply this entry to what remains. Where the rule reads only the mapping's entries, lifting the whole mapping splits no state, so that entry's first clause fails; the enabling work is the source's remedy, separating the functionality that keeps the rule into a part of its own (via the register), which no admitted entry states. Where neither is available, leave the mapping in the part; see the near miss |
| The composition can own the mapping: what runs its rules is named, and the semantics of reading and writing the mapping are stated | Well-formedness | Name the executor that holds the composition's state and state its semantics. A composition stated only as rules that hold no state gains its first state here; where an engine interprets the rules, the mapping becomes part of the trusted dependency [connecting concepts by synchronisations](entry-connect-concepts-by-synchronisations.md) records |
| Wherever a rule writes the mapping next to a part's action, the outcome of a failure between them is stated and is a state the requirements allow | Preservation | Before, one action of the part created an instance and recorded its pairing together. After, a rule does one and then the other. For each such rule, inject a failure between them and state what parties see: an unpaired instance, or a pairing to an instance that was not created. Where a requirement forbids that state, keep the two together, as [keep the coordination](entry-keep-the-coordination.md) or the baseline does |
| Every party that reads the pairing can read it in the composition within its bounds | Quality | List each reader: the rules, the part's own callers, and parties outside the change that ask the part which instance goes with which. Each now asks the composition. An unsupported estimate makes this a probe candidate |
| The application's observable behaviour is preserved, and each published operation of the part that takes the other part's identities is kept, through an adapter in the composition, or its withdrawal is recorded | Preservation | Replay each action sequence before and after, including rejected ones and a second write for one entry. For each published keyed operation, keep an adapter outside the part that resolves the pairing and calls the part, or complete the [requirement change](#requirement-change) record |
| A named scenario needs the part without the other part, with another pairing, or with a changed pairing | Quality | Name it: a second consumer of the part, a pairing of two instances to one, a pairing changed without a change to the part. The source's gain, a concept of smaller scope (via the register), is a simplicity claim; the entry does not claim it pays without a scenario. Where none is named, leave the design as it is |
| The owners of the part and of the composition accept the move, and withdrawing a published keyed operation is authorised | Authority | Name who owns each. Where an adapter keeps every published keyed operation, nothing is withdrawn and no decision beyond acceptance is needed; otherwise the owner of the part's published interface decides, and the requirement record comes first |

**Contraindications and alternatives.**

- **A rule relates the mapping's entries, or ties them to the part's
  remaining state.** Lifting would leave the rule to the composition's rules,
  which the source rejects. Where the rule reads state that stays in the
  part, carve the rule's state and operations into one unit where [one
  consistency unit per invariant](entry-one-consistency-unit-per-invariant.md)
  holds whole: lifting is a proposed split that would place the rule's state
  in two units, one unit can hold all of that state and perform every
  operation that can break the rule within the write rate and size the
  workload requires, and the state has one permanent owner. Where the rule
  reads only the mapping's entries, lifting the whole mapping splits no
  state and that entry's first clause fails; separate the functionality that
  keeps the rule into a part of its own, the source's remedy (unlinked in
  [Relations](#relations)). Either way, apply this entry again to what
  remains. Where neither is available, leave the mapping in the part.
- **The part's own behaviour uses the mapping in its own terms.** Where a
  result of the part is computed from the pairing, the mapping is the part's
  business, not the composition's. Where it belongs with the other part's
  behaviour instead, [place it with the data it
  uses](entry-place-a-responsibility-with-the-data-it-uses.md) under that
  entry's datum form, read whole: the holder is the datum's authoritative
  source, the other part's behaviour reads and writes it mostly, it shares no
  invariant with data that stays in the holder, no behaviour left in the
  holder reads or writes it where the owner depends on the holder for
  anything else, the recorded changes vary the datum together with that
  behaviour, and every reader and writer reaches the owner within its bounds.
  The receiving part then names the other part's identities, the dependency
  this move avoids. Where the composition is an existing unit whose rules read
  and write the mapping mostly, that entry's datum form can hold beside this
  one with the composition as owner; the two then describe one relocation,
  and this entry adds the result that no part names the other's identities and
  the conditions on a failure between a write and an action.
- **The mapping is a choice the part consults during its own operation.**
  Where the part must look the pairing up at a point inside its own action,
  and [separating policy from mechanism](entry-separate-policy-from-mechanism.md)
  holds whole (the choice must vary independently because several choices
  are needed or it changes on its own schedule, the part can state what can
  be done as operations, and the facts a choice needs, without exposing its
  internals, and it can consult the choice's owner each time a choice is due
  within its latency and availability bounds), separate it as a policy the part consults. Choose
  this entry where the composition can resolve the pairing before it invokes
  the part, so the part consults nothing.
- **The pairing is the set of parties to notify, or the parts interact
  through pending work or exchange state.** Where [inserting an
  intermediary](entry-insert-an-intermediary.md) holds whole (the interaction
  needs shared mutable state that neither part should own: work pending
  between parts that run at different rates, the set of parties to notify, or
  the state of an exchange among several colleagues; the parts' dependency on each other's identity or timing blocks the
  boundary; and message forms, ordering, delivery and failure handling can be
  written as the intermediary's contract), insert it: it holds the state and
  carries the interaction. Choose this entry where the composition needs only
  to know which instance goes with which, and the parts need no delivery,
  ordering or pending state between them.
- **The two parts create, hold or release each other's instances in a
  cycle.** Where [giving peers a higher-level
  owner](entry-give-peers-a-higher-level-owner.md) holds whole, an owner
  above both holds every instance and link. This entry moves only the
  pairing, and leaves each part's instances with it.
- **The two parts are always used and changed together.** Where [merging
  units that change together](entry-merge-units-that-change-together.md)
  holds for them, and no scenario needs either alone, merge them; the
  pairing is then one unit's internal state (the regroup in Relations).
- **No scenario needs the part apart, or a write and an action must not fail
  apart.** Leave the mapping in the part.

**Near miss.** An invented events application has an Event part holding each
event's title, time and attendees, and a map from each event to the room it
uses, with the rule that no room holds two events whose times overlap. A
designer proposes lifting the event-to-room map into the composition, so that
Event can serve online events with no room. Event's purpose, scheduling an
event and its attendees, can be stated without rooms. The composition can
own the map: the platform's rule executor holds it, a booking rule writes
each entry when Event's create and reschedule actions complete, and reads
see the last committed entry. The booking rule states the outcome of a
failure between its write and the event action: an event with no room,
which the platform allows. The platform names online events as the scenario, and the
owners accept. The proposal also states the remaining facts. The map's
readers, the booking rule and a room-schedule page, read it in the
composition within their stated bounds. Every event action sequence replays
with the same outcomes, including a rejected double booking and a second
booking for one event, with the overlap check run by the rule. No keyed
operation is published outside the change. But the no-overlap rule relates
the map's entries for different events, and it reads each event's time,
which stays in Event. Lifted, it would be kept by the composition's rules.
The distinguishing fact is the no-spanning-invariant condition, the only
clause the proposal fails. Because the rule reads state that stays in Event,
lifting would split that state: where one consistency unit per invariant
holds whole, carve room booking into one unit first, holding each room's
bookings, the time of each booked event, which Event then reads there, and
the rule. Then apply this entry again to whatever map remains in Event.
Otherwise leave the map in Event.

**Forces.** The part's scope shrinks to its own instances, as the source
claims, and it can be used unpaired, paired twice or paired differently
without a change to it. How the parts are paired is stated once, in the
composition. By our reading, the costs are a composition that now holds state
and needs an owner for it; a failure between a pairing write and a part's
action, which one action of the part used to prevent; readers who must find
the pairing in the composition rather than in the part; and, where the
composition is many small rules, one more piece of state to trace when
following a series of actions. The entry claims no narrower or independent
check; whether a part of smaller scope is cheaper to check is a trial
hypothesis. The source is a draft (register, CM-61).

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory at any change that stops
offering a published operation of the part that takes the other part's
identities, or a published question about the pairing, whether or not any
consumer is known and whether or not any is known outside the change. Also
mandatory at each recovery change that withdraws something the forward move
published: the composition's operations over the pairing, or the part's
operations over its own instances. Where an adapter in the composition keeps
every published keyed operation and nothing is withdrawn, record that finding
instead and leave the rest empty. Each branch's record describes that branch's
own change. Keep the record with the campaign's requirement record, apart
from the decomposition work, so that dropping an operation does not pass for
a simplification.

- **Current promise:** forward, each published keyed operation of the part,
  such as post to the forum of a given course, and each published question
  about the pairing. In a recovery, what is withdrawn: the composition's
  published operations over the pairing, or the part's published operations
  over its own instances.
- **Proposed revision:** forward, the keyed operations are offered by the
  composition, or named as dropped for each consumer that must now resolve
  the pairing itself. In a recovery that holds the mapping in the part again,
  the composition's pairing operations are named as dropped, and so is each
  use of the part unpaired or with another pairing that the forward move
  allowed.
- **Classification:** whether each dropped operation or use is a required
  outcome, an external compatibility constraint, an incidental choice or a
  proposed revision, and the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets the
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each party that calls the withdrawn operations or
  relies on the withdrawn use, and what for. The finding that none does not
  retract it.
- **Authorising owner:** the owner of the part's published interface, or of
  the composition's, and the recorded decision. The branch stays a proposal
  until that decision exists.
- **Alternatives that keep the promise:** forward, the adapter in the
  composition for every published keyed operation, or leaving the design as
  it is. In a recovery, keeping the composition's pairing operations as an
  adapter over the part, or keeping the lifted form. Register these as
  alternatives before the revision is chosen.

## Application

1. The designer names the mapping, the part that holds it, the other part,
   and every operation and party that reads or writes it.
2. The designer states the part's purpose without the mapping, lists every
   rule over the mapping, and classifies each as an entry's own multiplicity,
   which moves with the mapping, or a rule across entries or tied to the
   part's remaining state. A rule of the second kind stops the move here and
   returns the enabling work for its case: one consistency unit per
   invariant, where the rule reads state that stays in the part and that
   entry's predicate holds whole, or separating the functionality that keeps
   the rule into a part of its own, where the rule reads only the mapping's
   entries; then this entry again. Where neither is available, the baseline
   stands.
3. The designer declares the mapping as the composition's state, with its
   multiplicity, and names what holds it and the semantics of reading and
   writing it.
4. Each rule or caller that relied on the part to find an instance is
   rewritten to read the pairing in the composition and pass the part its own
   instance. Each place that paired two instances becomes a write by a rule,
   with the outcome of a failure between it and the part's action stated.
5. The part's actions are changed to take its own instances, and the mapping
   is removed from its state. For each published keyed operation, an adapter
   in the composition resolves the pairing and calls the part, or the
   requirement record is completed.
6. Each action sequence, a second write for one entry and a failure injected
   between each pairing write and its action are replayed, together with the
   named scenario: the part used unpaired, paired twice or paired
   differently.

**Transition (conditional field).** Stored pairings move from the part's
store to the composition's. One store is authoritative at a time: the part's
until the switch, then the composition's, and the part writes none
afterwards, so no pairing has two writers. One authority is not enough: the
switch has a stated cutover condition that accounts for every pairing write
the part admitted. One such condition is a fence: the part's store stops
admitting pairing writes, holding each new one for the composition or
rejecting it where the requirements allow a failed write; every write
admitted before the fence completes or fails and is answered; the entries are
then copied, authority switches, and held writes are applied to the
composition in arrival order before it admits any other pairing write.
Another is replay: admission to the part's store stops at the switch; every
write admitted before it commits or fails and is answered; and every write
the part's store committed after the copy's starting point is applied to the
composition, in commit order, before the composition serves any pairing
read or write. Either costs
pairing writes a wait or a failure while the store switches, which the
owner accepts. Consumers outside the change that call the part's keyed operations keep them
through the adapter; every known consumer having moved does not retire it.
Two stopping states are supported. In
the first, the adapter stays for as long as its owner keeps it; nothing is
dropped, and consumers that stay on it keep the keyed operations. In the
second, the adapter is withdrawn once its owner decides; the requirement
record is due before the change that withdraws it, and the transition is
complete when that change is released. The temporary owner of the
transition is the owner of the part's published interface.

## Result

**Contracts.** The part owns its state and actions over its own instances and
names no identity of the other part. The composition owns the pairing, with
its multiplicity: its rules write an entry when two instances are paired and
read it to pass the part the instance an action concerns, with the stated
outcome of a failure between a write and an action. Any rule across
entries is kept by the unit or part carved for it before the move. Parties that asked
the part for the pairing ask the composition, or the adapter.

**Preserved obligations.** Preserve the application's observable behaviour in
every action sequence, including rejected ones; each entry's multiplicity;
and each published keyed operation, through the adapter, until a recorded
decision withdraws it.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Record which instance of the other part goes with which of the part's | Moved from the part to the composition's state, written by its rules | No state of the part names the other part's identities; each pairing is written by a rule |
| Find the instance an action concerns | Moved from the part's actions to the composition's rules, which resolve the pairing and pass the part's instance | Each rule replayed; no part action takes the other part's identity |
| Keep each entry's multiplicity | Moved to the composition, kept at each write | A second write for one entry replayed |
| Keep an invariant across entries | Not moved by this entry: the precondition excludes it, and the enabling work gives it a unit or part of its own | That unit's or part's operations replayed, including the one that breaks the invariant |
| Leave an allowed state when a pairing write and a part's action fail apart | Introduced for the composition; before, one action of the part did both | A failure injected between each write and its action |
| Hold the composition's state with stated semantics | Introduced for the executor that runs the composition's rules; where an engine interprets them, a trusted dependency | The semantics are stated; each rule replayed |
| Carry every pairing write the part admitted across the store switch | Introduced for the transition; discharged by its temporary owner through the stated cutover condition | A pairing write acknowledged after the copy began and before the switch, and one admitted before the switch that commits after it, replayed; each is found in the composition, in order |
| Answer which instance goes with which, for parties outside the change | Moved to the composition; retained by the adapter for each published keyed operation, counted and not credited as removed | Each such party's use replayed against the composition or the adapter |
| The part's own actions and state | Unchanged, apart from taking its own instances | The part's scenarios replayed before and after |

**Costs and failure modes.** A composition that holds state, and its owner;
failures between a pairing write and an action, which the part's single
action used to prevent; readers who must look for the pairing in a second
place; an adapter to keep for published keyed operations; pairing writes
that wait or fail while the store switches. The move fails where the mapping
was the part's purpose, where an invariant across entries was missed and is
now kept, if at all, by the composition's rules, where a pairing write
crossing the store switch is lost, and where no scenario needs the part
apart, so the part is smaller and nothing else changed.

## Check and recovery

Check **preservation** by replaying each action sequence before and after,
including rejected ones and a second write for one entry; by injecting a
failure between each pairing write and its action; by replaying pairing
writes that cross the store switch under its cutover condition; and by
replaying each outside party's use of the pairing against the composition or
the adapter.
These are proposed checks, not results.

Check **improvement** with the named scenario: use the part unpaired, pair two
of its instances with one of the other part's, or change which instances are
paired. The permitted boundary is the composition's declaration of the
pairing and the rules that read or write it; the part does not change.
Falsifiers include an edit to the part for the new pairing; a rule of the
composition that checks a condition across the pairing's entries, which is an
invariant the precondition missed; a part action that still takes the other
part's identity; and an adapter needed for a consumer inside the change. The
first stopping state, with consumers still on the adapter, is supported, not a
falsifier.

<a id="inverse-recovery"></a>
**Inverse/recovery.** Holding the mapping in the part again restores the
baseline only while nothing depends on the lifted form: no rule or party reads
the composition's pairing for another purpose, and the part is not yet used
unpaired, paired twice or paired differently. Once it is, the recovery drops
those uses, and where they, or the composition's pairing operations, were
published, it needs that branch's requirement record, due before the change
that makes it. Moving stored pairings back to the part's store needs the
same cutover condition, in reverse; entries that the part's own multiplicity
rejects, such as a pairing per section where the part allowed one forum per
course, are among the uses that recovery drops under its record, before the
copy. An invariant across entries found after
the move is not repaired by leaving it in the rules: give it the enabling
unit or part the invariant precondition names for its case, or hold the
mapping in the part again under that recovery's record.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No scenario needs the part apart, the mapping is the part's purpose, a pairing write and an action must not fail apart, or a rule across entries has no enabling unit or part to go to |
| `requires` | [One consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) | A rule over the mapping reads state that stays in the part, so lifting is a proposed split that would place the rule's state in two units, and that entry's predicate holds whole: one unit can hold all of that state and perform every operation that can break the rule, within the write rate and size the workload requires, and the state has one permanent owner. Carve it first, then apply this entry to what remains (our reading of Jackson's remedy, via the register) |
| `requires` | Separate the functionality that keeps a rule across the mapping's entries into a part of its own (unlinked; Jackson's remedy, via the register) | The rule reads only the mapping's entries, so lifting the whole mapping splits no state and one consistency unit per invariant's first clause fails. The new part keeps the rule; then apply this entry to what remains. No admitted entry states this separation |
| `alternative-to` regroup | [Merge the two parts](entry-merge-units-that-change-together.md) | That entry's predicate holds for the holding part and the other part, and no scenario needs either alone; the pairing becomes one unit's internal state |
| `alternative-to` | [Place the mapping with the data it uses](entry-place-a-responsibility-with-the-data-it-uses.md) | That entry's datum-form predicate holds whole with the other part as owner: the other part's behaviour reads and writes the mapping mostly, and it shares no invariant with data left behind. The receiving part then names the holding part's identities |
| `alternative-to` | [Separate policy from mechanism](entry-separate-policy-from-mechanism.md) | The part must consult the pairing inside its own action, the choice must vary independently, and that entry's predicate holds whole |
| `alternative-to` | [Insert an intermediary](entry-insert-an-intermediary.md) | The pairing is the set of parties to notify, or the parts need pending work or exchange state between them, and that entry's predicate holds whole; the intermediary carries the interaction as well as the state |
| `alternative-to` | [Give peers a higher-level owner](entry-give-peers-a-higher-level-owner.md) | The parts create, hold or release each other's instances in a cycle, and that entry's predicate holds whole; the owner holds the instances as well as the links |
| `composes-with` | [Connect concepts by synchronisations](entry-connect-concepts-by-synchronisations.md) | The parts are concepts whose composition is, or becomes, synchronisations. The lifted mapping is state of the composition that the rules read and write, so the composition is no longer that entry's stateless notation: what runs the rules holds the mapping, under that entry's trusted-semantics condition |
| `inverse-of` | Hold the mapping in one part again (unlinked) | An invariant across entries appears that has no unit of its own, or no scenario still needs the part apart; restores the baseline only while nothing depends on the lifted form, and otherwise needs its own requirement record (see the recovery). The source names the unlifted form but no move back (register, CM-61) |

## Evidence

**Origin.** Adapted from Jackson's Lifting, via the catalogue-moves register's
CM-61. The routing predicate, preconditions, near miss, cases, application
steps, transition, obligations and field structure are our synthesis. They
are not quotations or claims that the cited author endorsed this entry. No
source code, diagram or long passage is reproduced, and the source's wording
is not adapted.

| Claim | Support and limits |
|---|---|
| A relational mapping in a concept's state can be moved out of the concept into the application's configuration state | "Whenever a concept state includes relational mappings, we can consider moving a mapping outside the concept into application configuration state." (draft post). Via the catalogue-moves register, CM-61 (A; the source is a draft). Supports the mechanism and the route's first clause |
| The gain is a concept of smaller scope | "The importance of lifting is that it simplifies a concept by reducing its scope." Via the register, CM-61 (A). Supports the Forces and the Result; the named-scenario condition is ours, since a simplicity claim alone does not show the move pays |
| Invariants prevent lifting, because the composition would keep them | "Invariants prevent lifting."; lifting would mean "maintaining this invariant in the synchronizations, violating the concept design principle that all significant functionality is held inside concepts." Via the register, CM-61 (A). Supports the no-spanning-invariant condition and the falsifier for a rule that checks across entries. Reading the limit as a rule across the mapping's entries, with an entry's own multiplicity exempt, is our synthesis |
| Where an invariant blocks lifting, separate the functionality that keeps it into its own concept, then lift | "separate out the link assignment functionality in a separate concept, and then lift the meeting concept." Via the register, CM-61 (A). Supports the two `requires` rows. Mapping that separation to [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) is our reading, only where the rule reads state that stays in the part, so that lifting would split it, and that entry's whole predicate holds. Where the rule reads only the mapping's entries, that entry's first clause fails, and the separation is recorded unlinked, as the source states it |
| The mapping belongs to how two concepts are configured together, not to either | The register's classification of CM-61 (its Kinds line), a summary, not a quotation of the source. Supports the entanglement and the purpose condition |
| The routing answer, the purpose, composition-owner, failure, readers and named-scenario conditions, the adapter, the cutover condition and the two stopping states, the near miss, the cases and the obligations | New synthesis. The requirement branch applies the pattern settled by `seed-contract-weakening-k142`, triggered on publication, as in `tighten-a-synchronisation` |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The mechanism source is advocacy-level (A), and a draft: the author's worked
example and reasoning. No source read measures whether lifting pays, how
often an invariant across entries is missed, or what a failure between a
pairing write and an action costs.

**Distinctions.** [Connect concepts by
synchronisations](entry-connect-concepts-by-synchronisations.md) states
interactions buried in parts that call each other's implementation. Its
predicate fails here as written: the parts need not call each other at all,
and where they are already concepts with synchronisations, that entry's work
is done. Its `no` branch holds no state in the rules and its `yes` branch's
state is an engine's execution state; the pairing is neither, so this entry
starts where that one ends and the two compose. [Hold an identity and resolve
it explicitly](entry-hold-an-identity-and-resolve-it-explicitly.md) starts
from a unit that changes or loads another unit's state by navigating a
reference; the part here holds identities only to find its own instances and
touches none of the other part's state, so that entry's first clause fails.
Its result, a coordinator that resolves identities, resembles this entry's
composition, which is why the two can be confused. [Shrink a unit to its
true invariants](entry-shrink-a-unit-to-its-true-invariants.md) needs a unit
that serialises work the workload needs to run independently beyond its
bounds, under a rule that may lag, with true invariants owned by each part
after the split and a stated policy for the demoted rule. This entry neither
needs nor excludes those facts, so both predicates can hold for one part: a
part that holds a pairing and also serialises unrelated work beyond its
bounds. Lifting the pairing does not remove that serialisation; where
shrinking's whole predicate holds, it is a separate change, before or after
this one. Its true-invariant test is the kind of classification Application
step 2 makes.
[Give peers a higher-level
owner](entry-give-peers-a-higher-level-owner.md) needs a cycle of instance
ownership, and moves instances; this entry needs no cycle and moves only the
pairing. [Place a responsibility with the data it
uses](entry-place-a-responsibility-with-the-data-it-uses.md),
[separate policy from mechanism](entry-separate-policy-from-mechanism.md) and
[insert an intermediary](entry-insert-an-intermediary.md) can each hold beside
this entry in the cases the contraindications name, read whole, and the
contraindications state what chooses.

**Kinds considered.** The register proposed `implicit-composition` as the
primary kind, and the route adopts it: how the two parts are paired is stated
nowhere but inside one of them. Its question does not tell the move from its
inverse, so, as for `hide-a-delegate-behind-its-server`, the route stands on
the vocabulary and the purpose and no-spanning-invariant conditions carry the
discriminator. The register notes that the precondition involves
`split-invariant`; that is the route of the first `requires` row's target,
not a route here, since the move applies only where no invariant spans the
mapping.
`dependency-tangle` was considered, since a part holding the mapping may be
unusable without the other part. It holds only where the part names the other
part's type, not where it is generic over its key, and its question, whether
the dependency is on a cycle, does not bear on the move. A reader who
classifies the case there keeps that rationale and reaches this entry by key.

**What the source preserves.** Jackson's moves change a concept design and,
by our reading, state what the changed design permits rather than what a
refactoring preserves; register §8.1 asks each admission to state the
invariant for its own scale. The draft states no preserved property. This
entry's preservation conditions (every action sequence, each entry's
multiplicity, the outcome of a failure between a write and an action, each
published keyed operation) are its own.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-61, §1 (access and licences), §4
(no inverse recorded) and §8.1. The register's access to the draft post was
full. The quotations are the register's, which it checked against its saved
source text. No licence was found for this material (register §1), so
nothing here adapts its wording. The authoring session re-read the draft post
on 2026-10-01, without any identifier, to confirm the before and after forms
of its worked example; nothing from that read is quoted, and no claim rests
on it alone.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. Jackson's worked example remains source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned
admission session `composition-lift-mapping-k252`. Author and admitter of
revision 2: `composition-lift-mapping-k256`, integrating review
`composition-lift-mapping-k255`. Both act under the repository owner's
commission for the catalogue's admission leaves (`catalogue-breadth-k20`).
Author and admitter of revision 3: the maintenance session
`publication-scoping-incidental-label-b-k553`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form.
`implicit-composition` answers `yes`, because the pairing is mutable state the
composition needs and the move makes the composition its owner; the answer
does not tell the move from its inverse, so the purpose and
no-spanning-invariant conditions carry the discriminator. The predicates of
`connect-concepts-by-synchronisations`, `hold-an-identity-and-resolve-it-explicitly`
and `give-peers-a-higher-level-owner` were each read as written and fail
here; those of `place-a-responsibility-with-the-data-it-uses` (datum form),
`separate-policy-from-mechanism` and `insert-an-intermediary`, read whole, can
hold beside this one, and the contraindications state what chooses.
`shrink-a-unit-to-its-true-invariants`, read whole, can also hold for the
same part, since this entry neither needs nor excludes its serialisation
facts; lifting does not discharge it, and the Distinctions state it as a
separate change. The linked `requires` row to
`one-consistency-unit-per-invariant` holds only where a rule reads state that
stays in the part, so that lifting is a proposed split meeting that entry's
first clause, and its remaining clauses hold; it forms no cycle, since that
entry has no `requires` row. A rule that reads only the mapping's entries
splits no state when lifted, and its enabling work, the source's separation
into a part of its own, is an unlinked `requires` row. The Boundary effect
separates, so the regroup row merges the two parts under merging's predicate.
The `transition` field is triggered by stored pairings and by consumers
outside the change, and states a cutover condition that accounts for every
pairing write the part admitted; the `requirement` field is triggered on
publication, at any branch that stops offering a keyed operation or a pairing
question, and describes the forward branch and the recovery branch on their
own terms. `checkability` is not declared: the entry claims no narrower or
independent check. The event-room near miss states its readers, bounds and
replayed outcomes as facts of the proposal and tests the
no-spanning-invariant (well-formedness) condition, the only clause it fails;
the tagging contrast tests the purpose (well-formedness) condition. The
evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text.
Substantive revision 2 separates the invariant limit's enabling work by where
the rule's state lies: one consistency unit per invariant, under its whole
predicate including its first clause, only where the rule reads state that
stays in the part, and an unlinked `requires` row for the source's
separation where the rule reads only the mapping's entries, in the
precondition, the contraindication, Application step 2, the Result, the
obligations, the recovery, the Relations and the Evidence (review k255 F1);
restates shrinking as a predicate that can hold beside this one rather than
one that fails (F2); gives the Transition a cutover condition for pairing
writes that cross the store switch, with an obligation row, a check and a
cost (F3); and states the near miss's readers, bounds and replayed outcomes,
so that the no-spanning-invariant condition is the only clause it fails
(F4). Substantive revision 3, by `publication-scoping-incidental-label-b-k553`,
repairs the requirement branch's Classification bullet under the guide's
Conditional fields rule: a still-published promise labelled incidental needs
its contract owner's decision, only an evidenced never-published incidental
choice or an authorised revision lets the branch proceed, and an owed
never-published outcome still needs its accounting and approval for a drop.
Changed with it as a material claim: the Transition says that every known
consumer having moved does not retire the adapter (it kept the keyed
operations "until each moves"). The requirement field, which already keys on
publication, the forward and recovery records, the obligation rows, the
routes, preconditions, near miss and relations were read and left, and no
quotation was added. Revision 2 had no recorded application, so no exposure is
carried. Consumers identify this text by its enclosing VCS commit or export
digest.

**Agent premise.** The human-era premise is that a designer can tell a
mapping that belongs to a part from one that belongs to the pairing, and that
a part of smaller scope is easier to understand and reuse. Where agents
generate or check each part in its own context, as the case study behind
[connecting concepts by
synchronisations](entry-connect-concepts-by-synchronisations.md) did, a part
that names no other part's identities needs nothing about the other part in
that context; that is a hypothesis for the trials, as is whether an agent
misses an invariant across entries more or less often than a human. The
failure between a pairing write and an action exists whoever writes the
rules.

## Examples

**Invented positive case.** In the course platform above, Forum's purpose,
holding threads and posts, is stated without courses. Its only rule over the
course map is at most one forum per course, an entry's own multiplicity. The
map moves to the platform's composition as a pairing from course to forum,
held by the glue code that runs the platform's rules. When a course opens, a
rule creates a forum and writes the pairing; if the write fails after the
forum is created, the forum is left unpaired and a repair job pairs or
removes it, a state the platform allows. Forum's actions now take a forum;
the rules resolve the course's forum and pass it. A study group gets its own
pairing to a forum, and a large course a pairing per section, with no change
to Forum. The published operation that posts to a course's forum is kept by
an adapter in the composition until its consumers move. Replay posting,
listing, a second pairing for one course and an injected failure after the
forum is created.

**Invented contrast.** An invented bookmarking tool has a Tagging part whose
state maps each saved item to its tags. A designer proposes lifting the
item-to-tag map into the composition, so that Tagging holds only tag names.
But associating tags with items is what Tagging is for: its search by tag and
its tag counts are computed from the map. The distinguishing fact is the
purpose condition. Lifted, Tagging would be empty and the composition would
hold the part's business. Leave the map where it is.
