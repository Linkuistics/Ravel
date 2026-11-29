---
id: replace-type-dispatch-with-variant-units
substantive-revision: 5
title: Replace type dispatch with one unit per variant (replace conditional with polymorphism, replace type code with subclasses)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [replace conditional with polymorphism, replace type code with subclasses, replace type code with state/strategy, transform self type checks, transform client type checks, factor out state, refactoring to specialize]
conditional: [transition, requirement]
---

# Replace type dispatch with one unit per variant

Adapted from candidate CM-06 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository). The register
read Demeyer, Ducasse & Nierstrasz's *Object-Oriented Reengineering Patterns*
(OORP) and Opdyke's thesis in full, and Fowler's, Kerievsky's and Beck's
catalogues through summaries or names. OORP is CC BY-SA and the others are
summarise-only, so this entry quotes only the register's quotations and adapts
no wording. The cases below are invented. They are not executions or results.
Selection comes first: read the route, its preconditions and the near miss
before the application. The [guide](guide.md) owns the vocabulary, questions
and counter-move rules that this entry answers to.

Several places test which variant they are dealing with and do something
different for each: the operations of one unit test its own type code, or its
clients test which kind of provider they hold. Each of those places spells
out the same set of variants. OORP: "Adding a new behavior always results in
changes to the same set of methods and always results in adding a new case to
the conditional code." (via the register, CM-06). The move gives each variant
a unit of its own that supplies that variant's case of every tested
operation, under one contract per operation. The places that tested the
variant call the operation instead, and one selection point, where each
value's variant is chosen, is the only place left that names the whole set. A
variant unit can be a subclass, an object the value holds, a module or a
record of functions; the entry does not depend on the language's mechanism.

The move makes adding a variant a local change and adding an operation over
all the variants a change to every variant unit. That trade is our synthesis,
not a source's statement; the sources' trace of it is the condition under
which they keep the conditional.

## Selection

**Entanglement.** An invented parcel carrier's parcel unit holds a service
level (standard, express or overnight). Its price, promised-delivery-date,
label-banner and cancellation-fee operations each switch on the level. When a
same-day level was added, all four switches had to change; the cancellation
fee's was missed, and same-day cancellations were charged nothing until a
customer's complaint found it.

### Route: shared-decision

**Choose when:** Two or more named dispatching sites, operations of one unit
or clients of it, each test the same named set of variants (a type code, a
kind field, or which kind of value they hold) and choose per variant what to
do; a recorded or stated change adds a variant or alters one variant's cases,
and reaches or must reach every site, rather than the changes adding
operations over a set of variants that stays the same; each site's cases can
be stated as one operation with one contract that every variant supplies, and
each case changes with its variant rather than for the site's own reasons;
each value's variant is chosen at one selection point and carried by the
value to every site, and is either fixed for the value's lifetime or changed
only through named operations of its holder, each of which can be made to
replace the variant unit the holder will hold with its published behaviour
kept; and a named owner can hold the variant units. Check [the
preconditions](#conditions), especially the change-axis, contract and
selection conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The repeated conditionals over one set are OORP's, Fowler's and
Opdyke's; the per-variant units and the calls that replace the conditionals
are the mechanism all three name; the selection point is Opdyke's fourth step
(specialise the instance-creating expressions); and the lifetime condition is
Opdyke's per-subclass invariant with his component alternative, all via the
catalogue-moves register (CM-06). The change-axis condition, as a trade of
axes, is our synthesis from the register's inference and OORP's fixed-set
condition; the contract and belonging clauses are our synthesis.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The affected parties are the dispatching
sites. After the move each site consults the variant unit of the value it
holds, and the decision's runtime owner is that unit's code. Where every site
runs one version of the variant units, built or deployed together with them,
within its bounds, the answer is `yes`. Where the sites are built or deployed
apart and each carries its own copy of the variant units, which can be at
different versions, so that a site can meet a variant its copy does not
know, or where a call to one shared copy would break a site's bound, the
answer is `no`. The move applies on both branches; they differ in the
obligation left behind, which the Result names. Whether a site reaches the
variant unit by inheritance, by a held object or by a lookup does not decide
the answer: that is a relation in the code, not a fact about which version
runs. The answer does not tell this move from [hiding a changeable
decision](entry-hide-a-changeable-decision.md) or [unifying variants into a
general unit](entry-unify-variants-into-a-general-unit.md), which also
answer `either`; the contraindications state the facts that choose.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent on the parties before and after,
not on the form. Before, each site's owner holds every variant's case of that
site's behaviour: one unit in the self form, each client in the client form.
After, each variant's cases of every operation are under its variant unit,
the sites hold only calls, and the selection point holds the choice. In the
self form, the unit's responsibility for every variant's behaviour is
separated across the variant units, so the current-unit regroup alternative
is owed; the sites are already one current unit's operations, so there is no
second current unit to combine them with, and keeping that unit whole is the
baseline (OORP's fixed-set condition). In the client form, each client's
cases leave it for the variant units, which separates the client's
responsibility for them, and the regroup is owed: merge the provider and the
clients that switch on its variants, where they change together and nothing
needs them apart (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: adding a variant means adding a case to several
  conditionals, and a missed one is later found as a defect.
- `shared-decision`: several operations of one unit, or several of its
  clients, switch on the same type code, kind field or type test.
- `shared-decision`: clients test which kind of provider they hold before
  deciding what to do with it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The variant set is named, with every site that tests it, and two or more sites test it | Well-formedness | List the conditionals, pattern matches, type tests and lookups keyed by the variant, including those in clients. Opdyke's trigger is conditional statements "that each test for the same set of conditions" (via the register, CM-06). One site spells the set once; see the contraindications |
| A recorded or stated change adds a variant or alters one variant's cases, and reaches or must reach every site; the changes do not mainly add operations over a set of variants that stays the same | Quality | Classify the recorded changes, or the stated change scenarios, by axis: a new or altered variant, or a new operation over every variant. OORP keeps the conditional where "the set over which the method selection is fixed and will not evolve in the future" and where "the type check is only made in a few places." (via the register, CM-06). Where the operations are what change, each new one would land on every variant unit; see the near miss |
| Each site's cases can be stated as one operation that every variant supplies under one contract, and each case changes with its variant, not for the site's own reasons | Well-formedness | Write each operation's contract, and check each variant's case against it. A case that needs the site's private state passes it as a parameter, or, in the component placement, the holder offers it as an operation. A client's case that changes for the client's own reasons (its presentation, its protocol) stays with the client, and that site is not this move's |
| Each value's variant is chosen at one selection point from facts available there, and is carried by the value to every site | Well-formedness | Name the selection point: the constructor, factory or loader that decides the variant. Where each call passes the variant as an argument its caller chooses at that call, and no value carries it, the case is an operation's flag; see the contraindications |
| Each value's variant is fixed for its lifetime, or changes only through named operations of its holder, each of which can be made to replace the variant unit the holder will hold with its published behaviour kept | Preservation | Opdyke's subclasses carry an invariant that must hold "throughout the lifetime of each instance of a class", and "There are cases where the state of an instance may change in a way that violates the invariants defined on the subclasses." (via the register, CM-06). Where the variant can change, use the component placement and list every path that changes it before the move; a path outside the holder's operations, such as a published writable field, is first routed through one, and a field no longer offered is a [requirement change](#requirement-change). The held unit does not exist yet: that the holder changes the variant only by replacing it is the Result's obligation after the move, not a fact before it |
| Each site's behaviour for every variant is preserved, including cases several variants share and the outcome where no case matches | Preservation | Replay each site for each variant, and for a value whose code matches no case, before and after each site moves. A shared case becomes a default the variant units inherit or call; a no-match outcome moves to the selection point |
| The variant units' owner is named; in the client form, the provider's owner accepts the new operations and each client's owner accepts the change; where the variant code, a constructor that takes it, an operation that changes it, or the unit's extension interface is published, see the [requirement change](#requirement-change) | Authority | Name the owner and record the acceptances. Consumers outside the change keep what the Transition field below keeps for them |

**Contraindications and alternatives.**

- **A fixed set.** If the set of variants is fixed and will not grow, or the
  test is made in only a few places, keep the conditional: the move buys a
  local change that never comes. OORP states both conditions, and Fowler:
  "Even in our more wild-eyed youth, we were never unconditionally opposed to
  the conditional." (both via the register, CM-06).
- **Operations that change over a fixed set.** If the recorded changes add
  operations over a set of variants that stays the same, the move would put
  each new operation into every variant unit. Keep the switches, or keep the
  operations apart from the variants (Visitor; a named unlinked alternative),
  the exception that [placing a responsibility with its
  data](entry-place-a-responsibility-with-the-data-it-uses.md) names on the
  same change axis. By our reading, where the language checks that every
  switch over a closed set handles every variant, a missed site is already
  found when a variant is declared, and what remains of the entanglement is
  the number of edits.
- **One site.** If only one site tests the set, the set is spelled once and
  no party shares it: leave it. Where the choice made there must vary
  independently of its unit, because several policies are needed or it
  changes on its own schedule, [separate the policy from the
  mechanism](entry-separate-policy-from-mechanism.md) where that entry's
  predicate holds, including its consultation-bound and arbitration
  conditions.
- **Hiding overlaps.** [Hiding a changeable
  decision](entry-hide-a-changeable-decision.md) has a predicate that, as
  written, is met wherever this entry's is and the dispatching sites count
  as its units: the variant set is a decision two or more sites encode, the
  changes vary it, the operations can be stated without naming it, and one
  unit can hold it with its invariants. No condition here denies hiding's,
  so the two overlap; they differ in what they leave. Hiding leaves one owner
  of the decision and says nothing about how the owner holds it, so an owner
  whose operations each switch on the set meets hiding's result and still
  needs a new case in each. The choosing fact is how many operations would
  still test the set once the clients' copies are gathered: where the
  clients' needs gather into one operation or one table in the owner, hiding
  alone spells the set once; where two or more operations over the set
  remain, this entry applies to them.
- **The client form's first step.** Where the sites are clients that read the
  provider's variant, moving each client's switch into the provider as one
  operation is [placing the responsibility with the data it
  uses](entry-place-a-responsibility-with-the-data-it-uses.md), where that
  entry's predicate holds for the switch (it computes mostly from the
  provider's data, can be stated in the provider's terms and changes with the
  variants), or hiding, where hiding's holds. Either leaves the provider with
  a switch per moved operation, which this entry then distributes. OORP's
  Transform Client Type Checks does both in one pattern: afterwards "The
  provider hierarchy offers a new, polymorphic service available to other
  clients as well." (via the register, CM-06).
- **Variants that are already units.** Where the variants are already units
  and each performs a common part itself, [unify them into a general
  unit](entry-unify-variants-into-a-general-unit.md) where that entry's
  predicate holds; that entry needs current variant units, which the self
  form's before-state lacks, and this entry needs sites that test the
  variant, which that entry's before-state need not have. Both can apply to
  one design, and after this move the cases the variants share can sit in a
  general unit with named points. Opdyke states the two as dual in outcome:
  "the end results of applying these two refactorings are very similar"
  (via the register, §4).
- **A flag chosen at each call.** If each call passes the variant as an
  argument its caller chooses there, and no value carries it, each caller
  already knows which behaviour it wants: [split the operation on its
  flag](entry-split-an-operation-on-its-dispatch-flag.md), where that entry's
  predicate holds, including a caller that fixes the value at its call. If
  the flags are options a shared abstraction grew as its callers' needs
  diverged, with no decision common to their changes, [inline it into its
  callers](entry-inline-a-wrong-abstraction-into-its-callers.md).
- **One special case.** If the only variant the sites test is one special
  case, such as an absent value, that several callers recover from the same
  way, [define the error out of
  existence](entry-define-errors-out-of-existence.md) where that entry's
  predicate holds: a normal result meets every caller's need, no caller or
  downstream record needs to distinguish the case, the case is not a failure
  a party must learn of, and a published error's owner authorises dropping
  it. Its alias is introduce null object, but a shared recovery and that name
  do not establish its predicate. Where it fails, the error or its
  distinction stays, as that entry's contraindications direct, and this
  entry's own conditions decide whether the special case becomes a variant
  unit.
- **A variant that changes during a value's life.** The subclass placement
  would break its variant's invariant; use the component placement, in which
  the holder keeps its type and replaces the variant unit it holds. OORP
  advises against its State form where "there are too many possible states,
  or the number of states is not fixed" (via the register, CM-06); the
  register gives no reason, and the entry records the caution (see the
  Evidence), not a condition.

**Near miss.** An invented insurance quoting library holds a policy's cover
type (home, contents or landlord), and its premium, excess, document-wording
and renewal operations each switch on it. It looks like the entanglement:
four switches over one set. But the cover types have not changed in six
years, while every release has added an operation over all three: a claims
limit, a cancellation refund, a broker's commission. After the move each of
those releases would add an operation to all three cover units, and the one
change the move localises, a new cover type, has never come. The
distinguishing fact is the change-axis condition, which the history fails:
the operations vary and the variants do not. Keep the switches.

**Forces.** A new variant is one new unit and one entry at the selection
point, and each variant's behaviour can be read in one place. OORP: "New
behaviors can now be added in a incremental manner, without having to change
a set of methods of a single class containing all the behavior." (via the
register, CM-06; "a incremental" is the source's). The costs by the sources'
account are the lost overview, OORP: "All the behaviors are now dispersed
into multiple but related abstractions, so getting an overview of the
behavior may be more difficult." (via the register, CM-06), and, for a
changing variant, the component and its transitions. By our reading they
also include every variant bound to each operation's contract, a new
operation that lands on every variant unit, and one more place, the
selection point, that a new variant must reach.

## Application

1. The designer names the variant set and every site that tests it, from the
   code and the recorded changes, and names at least one change that added
   or altered a variant and reached, or had to reach, every site, or stops.
2. The designer names the selection point and decides the placement: the
   subclass placement, where each value's variant is fixed for its lifetime,
   or the component placement, where the holder keeps its type, holds a
   variant unit, and replaces it in each operation that changes the
   variant, each of which is listed.
3. For each site, the designer states the operation every variant supplies,
   with its contract. Cases several variants share become a default the
   variant units inherit or call. The outcome where no case matches moves
   to the selection point, which rejects or maps an unknown code.
4. In the client form, each client's switch first moves into the provider
   as one operation (see the contraindications), so that the remaining sites
   are the provider's.
5. The designer creates one unit per variant and moves the cases one site at
   a time, replacing a site's switch with a call once all its cases have
   moved and replaying each variant's behaviour after each site, as OORP does
   one case at a time with its tests (via the register, CM-06). In the
   component placement, the step that switches the holder to calling the
   unit it holds is the last: "The critical step is the last one, in which
   behavior is delegated to the new state objects." (OORP, via the register,
   CM-06).
6. The selection point, Opdyke's specialised instance-creating expressions,
   is the one place that names every variant. Where adding a variant must
   not edit it, each variant unit can register itself with a registry that
   the selection point queries; by the register's account of OORP's
   Transform Conditionals into Registration, clients then query a manager
   instead of switching. The registry then defines the outcome for an
   unregistered code, every variant must register before the first
   selection, and the registry and its entries are more units to keep.
7. The designer checks that no site but the selection point tests the
   variant, and that, where the code is kept, it is a query each variant
   answers and no site switches on it.

**Transition (conditional field).** Consumers outside the change may
construct the unit with a code, read the code, set it, switch on it
themselves, extend the unit, or store values whose form holds the code. The
sites move one at a time, and a partly migrated design, in which some sites
call the variant units and others still switch, is a supported stopping
state, provided each remaining switch still has a case for every variant: a
variant added during the migration is added to the units and to every
remaining switch. The finished design is the other stopping state. The code
is kept as a query each variant answers, so consumers that read it keep
working; a consumer's own switch on it is a site outside the change, which
moves when its owner accepts, or stays listed as a site each new variant
must reach. In the component placement, the holder keeps its type, its
constructor and any operation that sets the variant, which now replaces the
unit it holds: "The public interface of the original class does not have to
change." (OORP, on State and Strategy, via the register, CM-06). In the
subclass placement, construction goes through the selection point: a
published constructor that takes the code, where the language cannot make it
yield a variant, and a published operation that changes a value's variant,
are dropped at the switch, when values stop being built or changed that way,
and the requirement record below is due before it. A factory that takes the
code serves construction by code only, as a transition aid. Where the stored
form keeps the code, the selection point rebuilds the variant on load and no
state moves; where the stored form would change, that is a state move with
its own transition, done before any switched value is loaded. On the `no`
branch, each party carries the variant units at a stated version, the owner
states how two versions in use at once are reconciled, and each party's
selection point defines what it does with a variant its copy does not know.
The temporary owner of the migration is the variant units' owner.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops
the unit delivering an element of its published interface: in the subclass
placement, a constructor that takes the variant code where it can no longer
yield a variant, and an operation that changes a value's variant; in either
placement, the code's accessor if it is not kept, and any operation, field or
extension point of the unit that it no longer offers, or offers with another
meaning, once its cases have moved. It is mandatory even when every known
consumer of that element is inside the change or none is known, since the
promise was published whoever currently uses it. It is also mandatory at each
recovery change that stops offering something the forward move published: a
variant unit, an operation the variant units supply, or the selection point's
registry, where it was published, whoever currently uses it and even when
every known caller can return to the switch. Where no such element was
published, record that finding instead and leave the rest empty. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that dropping an element does not pass for a simplification.

- **Current promise:** the unit's published interface: its constructors, the
  variant code and what may be done with it, and each operation, field and
  extension point.
- **Proposed revision:** the variant units and their selection point, with
  each element no longer offered named as dropped.
- **Classification:** whether each dropped element is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Any still-published element needs its contract
  owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each known consumer that constructs the unit by
  code, changes a value's variant, reads the code, or extends or uses a
  dropped element, and whether a factory serves its construction; or the
  finding that none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the unit's published interface,
  and the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** the component placement, which
  keeps the holder's type, constructors and variant-changing operations; the
  code kept as a query; or the design left as it is. A factory, kept however
  long, keeps construction by code only, and is not an alternative that
  keeps a constructor or a variant-changing operation. Register these as
  alternatives before the revision is chosen.

## Result

**Contracts.** Each variant unit supplies every dispatched operation, and
each operation has one contract that every variant meets. The sites call the
operation and test no variant. The selection point, or the registry it
queries, is the only place that names the variant set, and it defines the
outcome for an unknown variant. In the subclass placement, each value's
variant is fixed when it is built; in the component placement, the holder
changes it only by replacing the unit it holds. Where the code is kept, it is
a query each variant answers. A new variant is one new unit and one entry at
the selection point; a new operation is one operation in every variant unit.

**Preserved obligations.** Preserve each site's behaviour for every variant,
the outcome where no variant matches, and every published element the unit
still offers. An element it stops offering is not preserved; it is dropped,
at the change that stops offering it, as below.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Supply each variant's case of each operation | Moved from each site to the variant's unit | Each variant's operations on the same inputs before and after, site by site |
| Know the variant set | Removed from every site; retained at the selection point, or at the registry and its entries | A search for tests of the code or type outside the selection point, once migration is finished |
| Choose each value's variant | Moved to the selection point, where construction was spread | Every construction and load path listed through it |
| Define the outcome where no variant matches | Moved from each site's default case to the selection point; a behaviour several sites shared is retained as a default in the variant units | A value with an unknown code replayed before and after |
| Apply the cases several variants share | Retained, as a default the variant units inherit or call | Those variants replayed at each site that shared the case |
| Meet each operation's contract | Introduced for every variant unit, current and later | Each variant unit checked against each contract |
| Add each new operation to every variant | Introduced for the variant units' owner; the trade of axes is our synthesis | The variant units listed against each operation added later |
| Change a value's variant only by replacing the unit its holder holds (component placement) | Introduced for the holder | Each listed transition replayed, with the operations before and after it |
| Keep the parties' copies consistent enough (`no` branch: sites built or deployed apart, each with its own copy) | Introduced for the variant units' owner, as a versioning and skew rule, and for each party's selection point, as the outcome for a variant it does not know | Two parties at different versions on one scenario, including a variant one of them lacks |
| Offer each element of the unit's published interface: constructors, the code, and each operation, field and extension point | Assessed per element. An element the unit still offers is retained. An element it stops offering is dropped at the change that stops offering it, on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains; a factory serves construction by code only. Where an element was never published and every user is inside the change, it is removed with those uses | The consumer inventory; the published interface, element by element; the requirement record for each dropped element, dated no later than the change that drops it |

**Costs and failure modes.** The lost overview (OORP); a new operation that
lands on every variant unit, which the change-axis condition exists to
avoid; a variant whose case does not fit an operation's contract and gets an
empty or refusing operation; a subclass placement for a variant that must
change, which breaks its invariant; a selection point, or a registry, missed
when a variant is added; and version skew on the `no` branch.

## Check and recovery

Check **preservation** by replaying each site's operation for every variant,
for a value whose code matches no case, and, in the component placement, for
each transition, on the same inputs before and after each site moves. These
are proposed checks, not results.

Check **improvement** with one recorded change that adds or alters a variant:
does it now land in one variant unit and, for a new variant, one entry at the
selection point? Falsifiers include, once migration is finished, a site
outside the selection point that still tests the variant; a variant unit that
tests which other variant it is dealing with; a variant that cannot meet an
operation's contract and supplies an empty or refusing case; a new variant
that still needs an edit at a site; a value whose variant must change but
whose placement fixes it; and a recorded history after the move in which the
changes mostly add operations, each landing on every variant unit, which
shows the change-axis condition was misjudged; and a published element
dropped, forward or in recovery, with no requirement record because no known
consumer remained. A site still switching in a
partly migrated design is unfinished migration, not a falsifier, while its
switch has a case for every variant.

**Inverse/recovery.** Before a site moves, nothing has changed. Once moved, a
site's cases can be moved back into a switch there. Merging the variant units
back into one unit with a code is Fowler's Remove Subclass, alias Replace
Subclass with Fields, the stated "inverse of Replace Type Code with
Subclasses" (via the register, CM-06), which is [merging units that change
together](entry-merge-units-that-change-together.md) where that entry's
whole predicate holds for the variant units, as the inverse row states. The
variant units changing together is one of its tests, not the reason they were
separated, and one owner holding them settles none of its conditions. Variants
that have come to differ only in values may or may not meet that predicate;
where it is not shown to hold, collapsing them into values reverses this
move's structure without being merging's move, and is a named unlinked
inverse. Where the operations grow over a set that stays the same, keeping the
operations apart from the variants is the next candidate, not the old switch.
Merging or collapsing the variant units stops offering each variant unit and
operation that was published, whether or not a known consumer uses it and
even where every known caller has returned to the switch, and needs the requirement record for that branch before the
change that makes it.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The variant set is fixed and will not grow, or the test is made in only a few places (OORP's conditions) |
| `alternative-to` regroup | [Merge the provider and the clients that switch on its variants](entry-merge-units-that-change-together.md) | Client form only: each new variant touches the provider and those clients together, which nominates merging them for comparison, and that entry's whole predicate decides: a common change is one of its tests, not the reason the provider and the clients are separate. In the self form the sites are one current unit's operations, and keeping that unit whole is the baseline |
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | Once the clients' copies are gathered, the owner's need of the variant set is one operation or one table, so the set is spelled once and no two operations test it |
| `alternative-to` | Keep the operations apart from the variants (Visitor; named unlinked alternative) | The recorded changes add operations over a set of variants that stays the same, so each new operation would land on every variant unit |
| `alternative-to` | [Split the operation on its dispatch flag](entry-split-an-operation-on-its-dispatch-flag.md) | Each call passes the variant as an argument its caller chooses at the call, and no value carries it; that entry's predicate holds, including at least one caller that fixes the value at its call as a literal or a constant |
| `alternative-to` | [Define errors out of existence](entry-define-errors-out-of-existence.md) | The only variant the sites test is one special case, such as an absent value, that several callers recover from the same way, and that entry's predicate holds: a normal result meets every caller's need, no caller needs the distinction, the case is not a failure a party must learn of, and a published error's owner authorises dropping it (introduce null object; the name alone does not establish the predicate) |
| `composes-with` | [Place a responsibility with the data it uses](entry-place-a-responsibility-with-the-data-it-uses.md) | Client form: that entry's predicate holds for a client's switch, which moves into the provider as one operation before this entry distributes it (OORP's Transform Client Type Checks) |
| `composes-with` | [Separate policy from mechanism](entry-separate-policy-from-mechanism.md) | Component placement, where the unit the holder holds is a choice another party supplies and the holder consults each time it is due; that entry's consultation-bound and arbitration conditions then bind it |
| `composes-with` | [Unify variants into a general unit](entry-unify-variants-into-a-general-unit.md) | The variant units, existing or created here, each perform a common part, and that entry's predicate holds for them; it gathers the part into a general unit with named points. Opdyke states the two refactorings as dual in outcome |
| `inverse-of` | [Merge the variant units back into one unit with a code](entry-merge-units-that-change-together.md) | That entry's whole predicate holds for the variant units: at least one of its two-sided tests is met by a recorded observation or a stated scenario (a common change, such as each added operation, touches every variant unit together; one cannot be understood without reading another; they always release, scale and are owned together; or they only forward to one another), the reason the variants were separated no longer holds, no other consumer depends on them staying apart, no isolation, trust, scaling or independent-ownership need keeps them apart, and the merged unit joins no larger coupled cluster (Fowler's Remove Subclass, alias Replace Subclass with Fields). One owner holding the variant units does not by itself meet any of these |
| `inverse-of` | Collapse the variant units into values of one unit (named unlinked alternative; Fowler's Remove Subclass) | The variants have come to differ only in values, and merging's whole predicate is not shown to hold for them; the collapse reverses this move's structure, structural only, and where merging's predicate holds, the row above states the move |

## Evidence

**Origin.** Adapted from the catalogue-moves register's CM-06: OORP's
Transform Self Type Checks, Transform Client Type Checks, Factor out State
and Factor out Strategy; Opdyke's Refactoring to Specialize; and Fowler's
Replace Conditional with Polymorphism and Replace Type Code with Subclasses.
The routing predicate, preconditions, near miss, cases, application steps,
transition, obligations and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Conditionals that test the same set in several places are the problem: each new variant is a new case in each | OORP: "Adding a new behavior always results in changes to the same set of methods and always results in adding a new case to the conditional code." (L107; full access). Fowler, Repeated Switches: "The problem with such duplicate switches is that, whenever you add a clause, you have to find all the switches and update them." (*Refactoring* 2nd ed., ch. 3; the publisher's excerpt). Opdyke: "when the functions defined in a class have conditional statements that each test for the same set of conditions, this may suggest that subclasses should be defined corresponding to those conditions." (§3.3; full access). Via the catalogue-moves register, CM-06 (A). Supports the entanglement, the signals and the two-sites precondition |
| A unit per variant, with each case moved into it, replaces the conditionals | Opdyke's four steps, which the register summarises: choose a conditional whose conditions suggest subclasses, create a subclass per condition with a matching class invariant, copy and simplify the conditional in each subclass, and specialise the instance-creating expressions (§7.1). OORP moves the cases into hook methods one at a time, running the tests after each (L164–176, the register's summary). Fowler's Replace Conditional with Polymorphism and Replace Type Code with Subclasses name the move (cards; summary). Via the register, CM-06 (T-style preconditions for Opdyke; A for the rest). Supports Application steps 3, 5 and 6 and the aliases |
| Afterwards variants are added incrementally, and in the client form the provider offers the service to every client | OORP: "New behaviors can now be added in a incremental manner, without having to change a set of methods of a single class containing all the behavior." (L184; "a incremental" is the source's) and "The provider hierarchy offers a new, polymorphic service available to other clients as well." (L377). Via the register, CM-06 (A). Supports the result, the forces and the client form's first step |
| Keep the conditional where the set is fixed or the test is rare | OORP: "the set over which the method selection is fixed and will not evolve in the future" and "the type check is only made in a few places." (L200–201). Fowler: "Even in our more wild-eyed youth, we were never unconditionally opposed to the conditional." (ch. 3 Repeated Switches). Via the register, CM-06 (A). Supports the change-axis precondition, the baseline and the near miss |
| The behaviour is dispersed and harder to overview | OORP: "All the behaviors are now dispersed into multiple but related abstractions, so getting an overview of the behavior may be more difficult." (L194). Via the register, CM-06 (A). Supports the forces |
| A subclass's invariant holds for the instance's lifetime; a variant that changes breaks it, and a component is the alternative | Opdyke: a class invariant per subclass that must hold "throughout the lifetime of each instance of a class" (§3.3), and "There are cases where the state of an instance may change in a way that violates the invariants defined on the subclasses.", for which his stated alternative moves the varying behaviour into a component class (§7.10.1, the register's summary). By our reading the component is held by the class whose conditionals it replaces. Via the register, CM-06 (T). Supports the lifetime precondition and the two placements |
| A variant that changes during a value's life is not given the subclass placement | Riel's heuristic 5.14: "Do not model the dynamic semantics of a class through the use of the inheritance relationship." (the author's 1996 list; summary: the chapter text was not read). Via the catalogue-forces register (A): its §5.2 quotes the sentence, and its §8.1 reads it as variation that is state, not type, and proposes it as a contraindication for this entry. On that reading it is consistent with the refusal of the subclass placement in the contraindication for a variant that changes during a value's life, and no more. The entry states that contraindication from Opdyke, in the row above. What the register read does not define dynamic semantics, so the reading is the register's inference. Riel states no case and no alternative; the component placement is Opdyke's. No condition is added. Riel's 5.12 and 5.13, which register §5.3 maps to this entry as duplicates, and 5.18, which §5.3 sends to §8.1 and §8.1 does not name, are numbers with no sentence in the register and support no field |
| In the component placement, the holder's interface need not change, and delegating to the component is the critical step | OORP, on State and Strategy: "The public interface of the original class does not have to change." (L639); on State: "The critical step is the last one, in which behavior is delegated to the new state objects." (L632). Via the register, CM-06 (A). Supports the Transition field, the requirement branch's component alternative and Application step 5 |
| The subclass placement's stated inverse | Fowler's Remove Subclass, alias "Replace Subclass with Fields", "inverse of Replace Type Code with Subclasses" (cards; register §4 lists the pair as stated). Via the register, CM-06 (A). Supports the two `inverse-of` rows and the recovery. By our reading it recombines the units the move creates, which is merging's move where that entry's whole predicate holds; a difference only in values does not show it, and the collapse is then the unlinked structural inverse where the predicate is not shown to hold. The stated inverse is evidence of structural reversal, not of merging's applicability; the names give that entry no alias here |
| Generalising and specialising end in similar designs | Opdyke: "the end results of applying these two refactorings are very similar" (§3.3), stated of Refactoring to Generalize and Refactoring to Specialize. Via the register, §4 (T). Supports the `composes-with` row to unifying |
| The selection point can be a registry the variants join | OORP's Transform Conditionals into Registration (L883–1169; full access): by the register's account, tools register with a plug-in manager and clients query it instead of switching (L915), and "You have to define two new classes, one for the object representing tool representation (plugin) and one for the object managing the registered tools (plugin manager)." (L1112, quoted in the register's CM-53). Via the register, CM-06 and CM-53 (A). Supports Application step 6's option and its cost. The registry's unknown-code outcome and registration order are our synthesis. **No alias:** its case can be one selecting conditional, which this entry's two-sites condition does not admit, and by our reading its result, a selecting site that depends on a registry interface the variants implement, is also [inverting a dependency](entry-invert-a-dependency.md)'s, which carries the pattern as evidence |
| Opdyke's refactorings rest on real framework changes, and their practical utility is unmeasured | Opdyke's examples are "real" framework changes (§3.1), and "The practical utility of this approach is not known." (via the register, CM-06 and §1). Supports the grading of the Opdyke rows |
| Sites that test one set of variants (the second and third signals), and a missed case found as a defect (the first): what the smell catalogues say of the structure, and what one study measured | Fowler, of the smell that his second edition narrowed: "So we now focus on the repeated switch, where the same conditional switching logic (either in a switch/case statement or in a cascade of if/else statements) pops up in different places." (*Refactoring* 2nd ed., ch. 3 Repeated Switches; the publisher's excerpt, full access; A). It is the passage whose cost the first row quotes. Our reading: it is consistent with the second signal, and no more. It asks for the same logic in more than one place, as the two-sites precondition does, and does not say that the logic tests a type code or a kind. Suryanarayana, Samarthyam & Sharma describe client code that checks an object's type explicitly where a hierarchy already holds the variation (their Unexploited Encapsulation, by our reading of the two smells that the register lists for the book; summaries, no chapter read; A). That is consistent with the third signal, and no more: it asks for no second site and names no change, and its variants are already types in a hierarchy, a before-state that the client form admits. OORP's recognition text: "Look for long methods with complex decision structures on some immutable attribute of the object that models type information." It is consistent with the second signal's type code and, in its immutable attribute, with the fixed branch of the lifetime precondition, and no more: it finds one method, where the route asks for two sites. OORP, on detection: "Since the requisite subclasses do not yet exist, it can be hard to tell when conditionals are being used to simulate multiple types.", which is consistent with the first precondition's listing of the sites as work to be done, and no more. Via the catalogue-smells register, CS-06. That register grades OORP R, for industrial reengineering projects; the catalogue-moves register, through which the rows above cite the same book, grades it A, as grounded in those projects and asserted. **What was measured**, by kind, as a limit on what the first signal can be taken to show. *Measured effect:* Hall, Zhang, Bowes & Sun 2014: "Switch Statements had no effect on faults in any of the three systems", in a study of faults against five smells in three systems. The record does not say how the study detected the smell, or whether it counted a single switch, so the finding bears on the first signal's missed case only as far as its detector found repeated ones. *Judged:* the record says that no study judges detected instances. *Acting on a smell:* the same authors conclude that "arbitrary refactoring is unlikely to significantly reduce fault-proneness and in some cases may increase fault-proneness." (register §4.4). That is an inference from faults in code where smells were detected, and no measurement of this move; it is adjacent evidence. No detector's precision is cited. The signals are left as written |
| When the sources keep the conditional, read against the fields that already keep it | OORP: "Explicit type checks are not always a problem and we can sometimes tolerate them." The register files it with the two conditions that the row on keeping the conditional quotes, and gives it no locator. It is consistent with the fixed-set contraindication, and no more: it states no condition. OORP: "Case statements group all the variants into a single place instead of spreading the different cases across different classes. However, they lead to design that is less flexible if the case statement appears in more than one place." It is consistent with the one-site contraindication and the two-sites precondition, which draw the same line between one place and several, and with the lost overview in the Forces, and no more: it says what one statement gives and where the cost begins, and does not say to leave one. OORP's "If the provider hierarchy is frozen" is a fragment; that the behaviour then cannot move to the provider is the register's paraphrase. It is consistent with the authority precondition, under which the provider's owner accepts the new operations in the client form, and no more. Fowler's first edition gives another remedy for a small case: where a few cases affect a single method and are not expected to change, he calls polymorphism overkill and names Replace Parameter with Explicit Methods (the publisher's sample pages; partial access; A). A single method and cases that do not change are the conditions of the one-site and fixed-set contraindications, with which the sentence is consistent, and no more; that the cases are few is his condition and no field's. His alternative is not theirs. They keep the conditional, and he names a refactoring that is an alias of [splitting an operation on its dispatch flag](entry-split-an-operation-on-its-dispatch-flag.md). The sentence names no parameter itself. On the refactoring's name, which speaks of one, it is consistent with the first clause of that entry's route, a parameter whose value selects among behaviours, and no more: it does not say where the tested value comes from, which the at-the-call clause asks, and its own condition is that no change to the cases is expected, where the cost clause asks for a recorded or stated change that altered or added a behaviour. So it names the alternative that the contraindication here for a flag chosen at each call names, and does not state that contraindication's condition. It is cited once, here; a visible trade-off. Two sentences of the record are already evidence in the rows above, through the catalogue-moves register: Fowler's on the conditional and OORP's on the dispersed behaviours. Via the catalogue-smells register, CS-06 (R for OORP by that register's grading). No contraindication, alternative or cost is added |
| **Recorded, not adopted:** a single switch, a method's length or a count of tested types as a signal; OORP's cautions on well-understood conditionals over state and on the number of classes; a parser and a factory as near misses | The record's recognition text would add a long method to the signals, and the design-smell authors' detector a count of the types tested in one method (the register's report; no figure). Neither is added: each finds one site where the route asks for two, and no source gives a threshold. Mäntylä's page says that a switch "might be considered acceptable or even good design in procedural programming". No field states a condition on the paradigm, and the fragment is recorded as its author's. OORP, of conditionals over state: "In certain domains, such as parsers, table-driven behavior, encoded as conditionals over state, are well-understood, and factoring out the state objects may just make the code harder to understand, and hence to maintain." And of the number of classes: "If you have 20 different algorithms you may not want to have 20 new classes each with only one method." Neither is added as a contraindication or a cost; each is one sentence with no case. The entry already keeps a conditional, or counts a cost of removing one, in these fields: a clause of the route that fails (two sites, the change axis, one contract, one selection point, the lifetime, an owner); a client's case that changes for the client's own reasons, which stays with the client; a provider's owner or a client's owner who does not accept the change; the contraindications for a fixed set or few places, for operations that change over a fixed set, for one site, and for hiding where one operation or one table remains; the near miss and the contrast; the baseline relation; the selection point, which stays the one place that names the set; a partly migrated design, and a site outside the change that its owner does not move; the requirement record's alternatives that keep a promise; the recovery, which moves a site's cases back into a switch, and the two inverse relations; and the lost overview in the Forces and the Costs. The nearest to the first caution is the lost overview, which is from the same book. The caution's own condition is that the conditional form is well understood in its domain, which is a judgement of its readers and no fact that a precondition here tests. The paragraph below on what is recorded and not adopted holds OORP's other caution on its State form in the same way. The nearest to the second caution is the one-site contraindication: by our reading, variant units with one method each have one dispatched operation, and so one site. OORP does not say how many sites test the set, and the number of units is a cost that no field states. **Near misses.** The catalogue-smells register proposes the parser and the factory, and neither is added. For a parser the predicate does not deny the case: where a recorded change adds a state and reaches every site, the route holds for a parser as for any unit. The factory was not tested further, since its source is secondary. Course notes on the design-smell book, which the register paraphrases, let a type test stay where outside input is turned into objects or inside a factory; the book was not read, and the register asks that such a field be checked against it first (its §8.1). As paraphrased it is consistent with the selection point, which the Contracts keep as the one place that names the variant set, and no more. The near miss and the contrast are unchanged. Martin's sentence on the limit of the Open Closed Principle is general form and is cited in `hide-a-changeable-decision` through the catalogue-forces register; it is not cited again. The evidence register's disposition for CS-06 lists what supports no field. Via CS-06 |
| The two placements chosen by the variant's lifetime; the selection point as the one site left that names the set; the contract and belonging conditions; the overlaps with hiding and with placement, and their choosing facts; the one-site and flag contraindications; the Boundary effect by parties; the routing answer; the requirement trigger on publication rather than on the consumer inventory; and the obligations | New synthesis. The requirement branch applies the pattern settled by `seed-contract-weakening-k142`, as in `unify-variants-into-a-general-unit` |
| The move trades the operations axis for the variants axis | The register's inference, which it labels as such: the sources name the lost overview but not the operations axis, and "the Visitor exception (OORP L229) is its trace" (CM-06). **Synthesis**, not a source claim. Supports the change-axis precondition, the near miss and the Visitor alternative |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Distinctions.** [Hide a changeable
decision](entry-hide-a-changeable-decision.md) gives one owner to a decision
that several parties encode; its predicate is met here, and the two differ in
what the owner holds, which the contraindications turn into a choosing fact.
[Unify variants into a general unit](entry-unify-variants-into-a-general-unit.md)
starts from variant units that each perform a common part and gathers it;
this move starts from sites that test the variant and creates the units, and
Opdyke states the two as dual in outcome. [Place a responsibility with the
data it uses](entry-place-a-responsibility-with-the-data-it-uses.md) moves one
responsibility to one owner; in the client form it can move a client's switch
into the provider, which this move then distributes, and its own near miss
keeps a family of operations over a stable structure apart, the same change
axis this entry's near miss tests. [Separate policy from
mechanism](entry-separate-policy-from-mechanism.md) splits one choice made at
a named point from the mechanism that acts on it; its first precondition says
that a choice made everywhere in the mechanism is not yet one policy, which
is this entry's before-state, and a component this move creates can then be
such a policy. [Replace inheritance with
delegation](entry-replace-inheritance-with-delegation.md) removes a
subclass's knowledge of its superclass's implementation; Opdyke's component
for varying behaviour (§7.10.1), which the register's CM-06 reads as that
entry's candidate, is this entry's component placement, starting from
conditionals. That entry's unlinked alternative, moving the variation of an
existing hierarchy into a delegate the superclass holds (by our reading of
its name, Fowler's Replace Subclass with Delegate), starts from subclasses
whose variation is already dispatched, with no site testing a variant set, so
this entry's predicate does not cover it and the row stays unlinked. By our
reading it is a change between this entry's two placements. [Define errors
out of existence](entry-define-errors-out-of-existence.md) carries
introduce null object, the single special case (the register's CM-45),
where its own predicate holds; a caller that must keep the distinction, or a
failure a party must learn of, defeats it however alike the callers'
recoveries are.

**Kinds considered.** The register proposed `shared-decision` with a
`caller-obligation` secondary for the client form, where clients test the
provider's type. This entry routes only `shared-decision`: in both forms,
several sites must know one changeable set, the key's definition. The
`caller-obligation` question asks whether callers duplicate an execution or
recovery protocol; a client's switch is a choice of what to do per variant,
not a protocol of calls, so the answer describes neither the concern nor a
condition of the move. A reader who classifies the client form as
`caller-obligation` keeps that rationale and reaches this entry by key.

**Recorded, not adopted.** OORP's caution that its State form should not be
applied where "there are too many possible states, or the number of states
is not fixed" (L650, via the register, CM-06) disagrees with this entry's
premise that variants are added; the register gives no reason, so the entry
states it as a caution on the component placement and adopts no condition
from it. Factor out Strategy (OORP) and Replace Conditional Logic with
Strategy (Kerievsky) give no alias: a strategy also names one choice
consulted at one point, which [separating policy from
mechanism](entry-separate-policy-from-mechanism.md) holds, so a key lookup
would lead a reader with one site to a predicate they do not meet (as the
CM-10 disposition held for a name that covers two forms). Kerievsky's
Replace State-Altering Conditionals with State and Replace Conditional
Dispatcher with Command are names in the register, with summary access and
no quoted field, so they give no alias; by our reading of its name, the
second is a selection point, one dispatcher, not a repeated switch. Fowler's
Extract Subclass, a former name on his card, gives no alias: by our reading
of its name it extracts a subclass for features some instances use, which is
specialisation (the register's CM-05, an open gap). Fowler's Extract
Hierarchy, the old web list's Replace Conditional with Visitor, and Beck's
"Flag field <-> subclasses" and "Flag field <-> delegate" are names only;
by our reading of their names, Beck's two are the subclass and component
placements from a flag field, and Replace Conditional with Visitor is the
unlinked Visitor alternative. None gives an alias.

**What each source preserves.** Opdyke's refactorings preserve behaviour at
every step, under preconditions he states formally, including the
per-subclass invariant. Fowler's preserve observable behaviour (register
§8.1). OORP's patterns keep behaviour by running the tests after each case
moves (the register's summary), and its State and Strategy forms keep the
original class's public interface. Kerievsky's and Beck's appear by name
only. This entry's preservation conditions, each site's behaviour for every
variant, the no-match outcome and the lifetime condition, are stated for the
move as a whole, and no source is credited with them. Riel's heuristic
5.14, from the catalogue-forces register, is a rule and preserves nothing.
The catalogue-smells register's record for CS-06 describes a smell, its
exceptions and one study of faults, and states no preserved property.
Fowler's first-edition remedy for a small case is cited with his condition
and by its name; his refactorings preserve observable behaviour, as above.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-06, CM-53 (OORP's registration cost),
CM-58 and CM-11 (for the relations), §1 (access and licences), §4 (inverse
pairs and Opdyke's dual in outcome), §5.1 and §8.1. Access was full for OORP's
LaTeX sources and Opdyke's thesis; summary for Fowler's cards and chapter 3
excerpt and Kerievsky's online summaries; names only for Fowler's first-edition
big refactorings and old web list and for Beck's draft list. The quotations
are the register's, which it checked against its saved source texts. OORP is
CC BY-SA 3.0 and briefly quoted; the others are summarise-only; nothing
adapts their wording. A catalogue-forces merge used
`docs/research/catalogue-forces-a.md` §5.2, §5.3 and §8.1 for Riel's heuristic
5.14, with §1: the author's own 1996 posting of his list, read as a summary,
the chapter text not read, and summarise-only. The quotation is that
register's. The catalogue-smells merge used
`docs/research/catalogue-smells-a.md` CS-06, with the register's §1, §4.4,
§4.7, §5.3, §8.1 and §9. Its access was full for OORP, held from the
catalogue-moves leaf, and for the publisher's excerpt of Fowler's chapter 3, which the
catalogue-moves merge above gives as a summary, each label being its
register's; partial for the first edition's sample pages; summaries for the design-smell
book, of which no chapter was read; and open for Hall et al.'s study and
Mäntylä's page. The quotations are the register's, which it checked against
its saved source texts. OORP is CC BY-SA 3.0 and briefly quoted; the others
are summarise-only, and each is briefly quoted or paraphrased; nothing
adapts their wording. Jerzyk & Madeyski's entry text, which register §1
lists as adaptable, is not used. Repeated Switches, Switch Statements,
Conditional Complexity, Missing Hierarchy, Unexploited Hierarchy and
Unexploited Encapsulation name a situation, not this entry's mechanism, so
none gives an alias. The course notes' exception is secondary and is
paraphrased. What was not adopted, and the record's other sources, are
listed in the evidence register's disposition for CS-06.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. Opdyke's framework examples and OORP's worked
examples remain source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned
admission session `variation-type-dispatch-k232`; of revision 2: the
integration session `variation-type-dispatch-k239`; each acting under the
repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Author and admitter of revision 3: the maintenance
session `publication-scoping-incidental-label-b-k553`, under the commission
for the catalogue's maintenance leaves (`catalogue-breadth-k20`).
Author and admitter of revision 4: the integration session `publication-scoping-incidental-label-b-integrate-k572`, integrating review `publication-scoping-incidental-label-b-review-k571`, acting under the same commission. Author and admitter of revision 5: the maintenance session `merge-inverse-rows-k576`, a child of `merge-inverse-whole-predicate-k242`, under the commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf; it remains self-admitted. Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support; revision 2 applies the
findings of an independent review. Rationale: the full entry was read against the entry form. The
lifetime condition is a starting-design fact, named holder operations that
can each become a replacement of the held unit, and the replacement itself
is the Result's obligation. `shared-decision`
answers `either`, because the variant units can be run in one version by
every site or carried by each party as a versioned copy, with a different
obligation on each branch; the branches turn on the version each site runs,
not on inheritance; the answer does not tell the move from hiding or
unifying, and the contraindications state the choosing facts. The Boundary
effect separates the dispatching unit's or the clients' cases into variant
units; the typed regroup row is present for the client form, with a scoped
reason for the self form. The `transition` field is triggered by consumers of
the code, its constructors and its variant-changing operations and by stored
values; `requirement` by the subclass placement's dropped constructor and
variant-changing operation and any element no longer offered, triggered by
publication, not by the consumer inventory, and due at the change that stops
offering it. The insurance near miss tests the change-axis (quality)
condition; the notification contrast tests the two-sites (well-formedness)
condition, a different fact. The evidence register holds the record.

**Revision record.** Substantive revision 5. Revision 1 was the first
admitted text. Revision 2, by `variation-type-dispatch-k239` integrating
review `variation-type-dispatch-k238`: revision 1's lifetime condition
required a changing variant already to change by replacing a held unit that
only the move creates, and now names the holder operations that can become
that replacement, leaving the replacement to the Result; the alternative to
defining errors out of existence now requires that entry's whole predicate,
not a shared recovery alone; and the linked inverse to merging requires one
of merging's two-sided tests, with variants that differ only in values given
their own unlinked structural inverse. Revision 3, by
`publication-scoping-incidental-label-b-k553`, repairs the requirement
branch's Classification bullet under the guide's Conditional fields rule: a
still-published element labelled incidental needs its contract owner's
decision, only an evidenced never-published incidental choice or an authorised
revision lets the branch proceed, and an owed never-published outcome still
needs its accounting and approval for a drop. Changed with it as a material
claim: the requirement field also covers a recovery change that stops
offering a variant unit, an operation or a registry the forward move
published, and the recovery says so (it merged or collapsed the units on the
tests alone); a falsifier agrees. The publication-keyed forward field, the
Transition, obligation rows, routes, preconditions, near miss, contrast and
remaining relations were read and left, and no quotation was added. Revision 2
had no recorded application, so no exposure is carried. Consumers identify
this text by its enclosing VCS commit or export digest. An editorial change by
`variation-operation-flags-k233` linked the now-admitted
split-an-operation-on-its-dispatch-flag entry (the register's CM-11) in the
flag contraindication and its `alternative-to` row, whose condition now
names that entry's at-the-call condition, which linking the row already
imports; no claim changed. An editorial change by
`forces-unmapped-and-screened-k274` added one evidence row for Riel's
heuristic 5.14, which the catalogue-forces register's §8.1 proposes as a
contraindication. It is recorded as consistent, on the register's reading,
with the existing contraindication for a variant that changes during a
value's life, and no more; no claim changed. An editorial change by
`smells-dispatch-and-inheritance-k321` merged the catalogue-smells
register's CS-06 as evidence, with no alias, signal, contraindication, near
miss, cost, route or relation. The catalogues' descriptions of the smell are
consistent with the second and third signals, and no more, and one study's
finding on faults is recorded as a limit on what the first signal shows.
OORP's and Fowler's conditions for keeping the conditional are consistent
with fields that already keep it. OORP's cautions on well-understood
conditionals over state and on the number of classes, and a parser and a
factory as near misses, are recorded as not adopted. No claim changed.

Revision 4, by `publication-scoping-incidental-label-b-integrate-k572`
integrating review `publication-scoping-incidental-label-b-review-k571` (F5),
replaces the qualifier "outside the change" in the requirement field's recovery
clause and in the Inverse/recovery paragraph with publication: a published
variant unit, operation or registry needs its record whoever currently uses it
and even when every known caller can return to the switch. The routes, routing
answers, signals, near miss, contrast and relations are unchanged, and no
quotation was added. No earlier revision had a recorded application, so no
exposure is carried.

Revision 5, by `merge-inverse-rows-k576` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`),
repairs the sites that stated part of merging's predicate. The inverse row
required one of merging's two-sided tests and no isolation, trust, scaling or
ownership need; it now requires that entry's whole predicate, adding the
reason the variants were separated no longer holding, no other consumer
depending on the units staying apart and a merged unit that joins no larger
coupled cluster. The Inverse/recovery paragraph, the client-form regroup row
and the evidence row that supports the inverse rows hand over to that
predicate, and the unlinked structural inverse is conditioned on merging's
predicate not being shown to hold, not on none of its tests holding. The
routes, routing answers, signals, near miss, contrast, requirement field and
other relations are unchanged, and no quotation was added. Revision 4 had no
recorded application, so no exposure is carried.

**Agent premise.** Fowler's cost, finding every switch when a clause is
added, rests on a human-era premise: the search is laborious and a missed
switch is found late. An agent can search and edit every switch cheaply, but
a limited context can miss one, and where the language checks that every
switch over a closed set handles every variant, the missed switch is found
anyway. Whether cheap edits, exhaustiveness checks or per-variant units best
prevent the missed case the sources describe is a hypothesis for the trials.
The lost overview costs a reader who must open every variant unit to see one
operation's behaviour; for an agent, that is context loaded for each such
change, and whether it outweighs the local variant change is also a
hypothesis. Which axis the recorded changes vary is a fact of the design's
history, and does not change with who edits it.

## Examples

**Invented positive case.** In the parcel carrier above, a parcel's service
level is chosen when it is booked and never changes afterwards, so the
subclass placement fits. The parcel record's published form includes the
level, which clients read and one reporting client switches on; nothing
outside the carrier constructs a parcel or sets its level. Each level gets a
unit supplying price, promised date, label banner and cancellation fee, and
the booking step and the record loader select the unit from the stored level,
rejecting an unknown one. The four switches move one at a time, with recorded
bookings replayed for every level after each. The level stays in the record
as a query each unit answers, so the reporting client's switch keeps working
and is listed as a site outside the change. The next level added is one new
unit and one entry at the selection point, and the reporting client's switch.

**Invented contrast.** An invented notification service sends messages by
email, text message or push, and adds a channel most years, so the
change-axis condition holds. But only its send operation tests the channel;
formatting, retry and auditing are the same for every channel. The set is
spelled once, and no second site shares it. Unlike the near miss, the fact
that fails is the two-sites condition. Leave the one switch, or, where the
channel must be chosen by another party on its own schedule, separate that
choice as a policy the service consults.
