---
id: unify-variants-into-a-general-unit
substantive-revision: 6
title: Unify variants into a general unit with named variation points (unify, extract superclass, form template method)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [unify, extract superclass, pull up method, pull up field, form template method, abstract common services, refactoring to generalize]
conditional: [transition, requirement]
---

# Unify variants into a general unit with named variation points

Adapted from candidate CM-04 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), with its dual,
CM-05, as the inverse. The register read Jackson's concept design moves, the
SEI modifiability-tactics report, Opdyke's thesis and Schwentner's and
Context Mapper's catalogues in full, and Fowler's, Kerievsky's and Bass,
Clements & Kazman's through summaries. Every one of those sources is
summarise-only except Context Mapper's, and this entry quotes only the
register's quotations and adapts no wording. The cases below are invented.
They are not executions or results. Selection comes first: read the route,
its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules that
this entry answers to.

Two or more units are variants of one concept: their clients call the same
operations on them, and each performs the same common part itself, with its
own difference woven through it. Opdyke describes examples "implemented in
concrete classes that intertwine the case-specific behavior with more general,
common abstractions." (via the register, CM-04). A change to the common part
has to be made in every variant. The move creates one general unit that holds
the common part and the order of its steps, and names the points at which the
variants differ. Each variant keeps only its difference, supplied at those
points: as a value the general unit takes, so that the variant becomes a
configuration of it (Jackson's Unify), or as an operation the general unit
calls, so that the variant becomes a specialisation of it (Fowler's Extract
Superclass and Form Template Method, Opdyke's abstract superclass). The SEI
report states the gain: similar services "could be implemented only once in a
slightly more general form. Any modification to that service would then only
need to occur once" (via the register, CM-04).

The gain holds only for changes to the common part, and only while each
variant's difference fits the named points. The inverse is to specialise the
general unit again, or, where its points have grown into flags, to inline it
into the variants.

## Selection

**Entanglement.** An invented booking service has a train-ticket unit and a
bus-ticket unit. Each validates the passenger, prices the trip, reserves a
seat, applies its refund rule and issues the ticket, in that order, and their
clients call the same book, price and cancel operations on either. The code
is nearly the same, but the surcharge rule, the seat map and the refund rule
differ. A new rule on accepted identity documents had to be made in both
units, and a fix to the issuing step was made in one and found missing from
the other a month later.

### Route: shared-decision

**Choose when:** Two or more named current units are variants of one
concept, meaning their clients call the same operations on them, and each
performs a common part itself; a recorded or stated change to that common
part must reach every variant the same way; the common part's steps run in
one order for every variant, and each variant's difference can be stated at
named variation points of one general unit, as a value it takes or an
operation it calls, so that no step of the general unit tests which variant
it serves; each variation point has a contract that every current variant's
difference meets; and one unit can hold the common part under a named owner.
Check [the preconditions](#conditions), especially the shared-change and
variation-point conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The variants sharing key actions are Jackson's, the similar services
and the change that must reach the common service are the SEI report's, the
duplicates affected by the same change are Bass, Clements & Kazman's, and the
general unit built one compatible member at a time is Opdyke's, all via the
catalogue-moves register (CM-04). The variation-point condition, the
no-variant-test clause and the contract condition are our synthesis.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The owner this entry creates is a
design-time unit: the one place the common part and its variation points are
written and changed. The affected parties are the variants. Whether a
variant uses the general unit by a call or through inheritance does not
decide the answer: inheritance is a relation in the code, not a fact about
which version runs. Where every variant runs one version of the general unit,
calling one shared instance or built and deployed together with it, within
its bounds, the answer is `yes`. Where the variants are built or deployed
apart, so that each carries its own copy of the general unit, whether it
inherits from that copy or calls it, and those copies can be at different
versions, or where a call to one shared unit would break a variant's latency
or availability bound, the answer is `no`, and each variant carries the
general unit as a versioned copy. The move applies on both branches; they
differ in the obligation left behind, which the Result names. The answer does
not tell this move from [hiding a changeable
decision](entry-hide-a-changeable-decision.md), which also answers `either`;
the contraindications state the fact that chooses between them.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent on the parties before and after,
not on the form. Before, each variant's whole behaviour is under the
variant's owner. After, the common part and the order of steps are under the
general unit's owner. Where any variant keeps its difference under an owner
of its own, as operations it supplies or as a configuration its owner keeps
and edits, that variant's behaviour is divided between the two owners across
the point contracts, so a responsibility under one owner is separated, and
the current-unit regroup alternative is owed: merge the variants into one
unit that holds the common part once and their differences as its own cases,
and compare (see [Relations](#relations)). Nothing is separated only where
every variant's difference is values and the general unit's owner holds
every configuration, so that no variant keeps an owner of its own difference;
that case is also [merging](entry-merge-units-that-change-together.md)'s (see
the contraindications). Until the owner of each configuration is known, the
regroup is reserved.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: a fix or a rule change made in one variant is later
  found missing from another.
- `shared-decision`: two or more units offer the same operations to their
  clients, and their code differs only in a few places inside otherwise
  matching steps.
- `shared-decision`: each new variant of a concept is made by copying an
  existing one and editing the copy.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Two or more current variants are named, their clients call the same operations on them, and each performs the common part itself | Well-formedness | List the variants, the operations their clients call, and the common part each performs. Jackson's unified concepts "share several key actions" (via the register, CM-04). A forecast variant does not count: Opdyke warns that confidence in a reusable abstraction "cannot be attained until it has been applied to more than one concrete example in the problem domain." (via the register, CM-04). With one current variant, leave it |
| A recorded or stated change to the common part must reach every variant the same way | Quality | Cite the change: a fix, a rule or a format that changed, or a stated scenario. The SEI report's gain holds only "if the modification under consideration affects the common service." (via the register, CM-04). Code that is alike but changes for each variant's own reasons is not a common part: the Z patterns catalogue asks that a newly named term be "a meaningful concept in its own right, not just derived from a textual coincidence." (via the register, §5.3). Where no such change exists, leave the copies |
| The common part's steps run in one order for every variant, and each difference sits at a named variation point, as a value or an operation, so that no step of the general unit tests which variant it serves | Well-formedness | Align the variants step by step and mark every difference. Where the order of steps differs, or a difference can be expressed only by testing which variant is being served, the general unit would carry a flag per variant, which is [the wrong abstraction](entry-inline-a-wrong-abstraction-into-its-callers.md)'s trigger. Hide a self-contained sub-part instead, or leave the variants |
| Each variation point has a contract that every current variant's difference meets, and the general unit relies on nothing about a variant beyond those contracts | Well-formedness | State each point's contract: the values it accepts, or the operation's pre- and postconditions. Opdyke's steps each carry such a condition, for example "(the signatures of the member function in both subclasses match)" (via the register, CM-04). Make signatures and bodies compatible first, in each variant, as that variant's change |
| Every rule the variants apply differently is found, and none is decided once by the general unit | Preservation | List the rules that differ, including who may act (edit rights, ownership), ordering and lifetime, not only computations. Each is kept as a variation point. Jackson's unification of mailing lists and groups made an externally owned list one that "nobody can edit" (via the register, CM-04). A rule decided once for all variants changes some variant's behaviour and is not this move |
| Each variant's observable behaviour, and each client's, is preserved | Preservation | Run each variant's operations on the same inputs before and after each member moves, including the paths where the variants differ |
| The general unit's owner is named, and the variants' owners accept that changes to the common part and to the points' contracts go through that owner | Authority | Name the owner and record each variant owner's acceptance. Where the variants belong to different teams, ownership of the general unit is a decision of its own: Schwentner's shared kernel is shared by several contexts, and Context Mapper's AR-8 turns such a kernel into a separately owned upstream context (via the register, CM-04). Where a variant's type or an element of its interface is published, see the [requirement change](#requirement-change) |

**Contraindications and alternatives.** If the common part is
self-contained, so that each variant calls it and uses its result and no step
of it needs a variant's difference, a separate owner for it is enough: [hide
a changeable decision](entry-hide-a-changeable-decision.md). Hiding's
predicate as written is met by variants that hold copies of one decision, so
the two overlap wherever this entry's predicate holds; the choosing fact is
whether the common part must take or call a variant's difference at points
inside it. Both can apply to one set of variants: a self-contained sub-part
can be hidden first, and the rest unified. If the copies change for each
variant's own reasons, leave them; if a general unit already exists and has
grown flags for its variants, [inline it into
them](entry-inline-a-wrong-abstraction-into-its-callers.md). If the
variants' differences can be expressed only by testing which variant is
served, do not create the general unit, since it would start with the flags
the inline entry removes. [Merging units that change
together](entry-merge-units-that-change-together.md) is the regroup in
Relations, and its predicate as written does not exclude a variation point:
where every variant's difference is values, one owner takes the general unit
and every configuration, and no variant keeps a published type, this entry's
value form and a merge into a new unit describe one result, one unit under
one owner with the differences as its inputs. The choosing fact is whether
any variant keeps an owner of its own difference or a published type that
must be kept. Where none does, merge, under its two-sided test,
justification, consumer and cluster conditions, and use this entry's step
alignment and point contracts as the way the merged unit takes its inputs;
where one does, this entry.
**The shared deciding condition** with [duplicating a small piece to cut a
dependency](entry-duplicate-a-small-piece-to-cut-a-dependency.md), this
move's dual in outcome (Lakos's Redundancy), is stated in the same terms in
both entries and is our synthesis of the sources' two sides (via the
register, §4): where a recorded or stated change to the piece must reach two
or more of its holders the same way (the SEI report's condition; this
entry's shared-change precondition is its case for the whole set of
variants), those holders keep one holder of it; where no change must reach
any two of them the same way, the piece is tiny, and holding it once would
give a unit a dependency it must not have (Lakos's condition), copy it. The
condition is read over the actual holders, pair by pair: a subgroup that
shares a change keeps one holder for itself even where no change reaches the
whole set, and a set that fails to share one change is not thereby a set of
independent copies. That entry's no-shared-change precondition, on a pair of
holders, and this entry's shared-change precondition, on any set of variants
containing that pair, deny each other, so wherever this entry's predicate
holds, keeping the copies to avoid a dependency is not supported, however
small the common part. Where the common part is tiny, a change must reach
two or more variants, and those variants must not depend on a general unit,
neither source's condition holds for its move: give the common
part a holder of its own that the variants may depend on (hiding, where it is
self-contained), and where they may depend on none, the agreement itself
forces the coupling, which the copies only move into each change; leave the
variants and record which constraint yields. If one
unit, not several copies, embeds a choice that must vary, [separate the
policy from the mechanism](entry-separate-policy-from-mechanism.md): this
entry's first precondition fails there.

**Near miss.** An invented finance application has an accounting export and
a partner feed. Each builds a header line, quotes its fields and writes one
row per record, in nearly identical code, and both are called with the same
export operation. It looks like the entanglement. But the accounting export
follows the finance team's spreadsheet, and the partner feed follows the
partner's published specification; in the change history each change to one
came from its own owner and never reached the other. The distinguishing fact
is the shared-change condition: the code is alike by spelling, and no change
to a common part has had to reach both. Unifying them would make the next
partner change a change to the accounting export. Leave the copies.

**Forces.** A change to the common part is made once, and a new variant
supplies only its difference. The SEI report and Jackson state the gain;
Jackson also states that "as with all unifications, the move is not free of
costs." (via the register, CM-04). The costs by the sources' account are a
rule unified that should have stayed apart, a level added to the structure
(Baldwin & Clark, through a secondary account), and abstractions that "may
not correspond to meaningful design abstractions" where reorganisation is
automatic (Opdyke). By our reading they also include every variant bound to
each point's contract, so that a change to a contract lands on all of them,
and a reader of one variant who must read the general unit to follow it.
Jackson observes a bias: designers "tend to favor unification over
specialization, often to reduce implementation effort." (via the register,
CM-04).

## Application

1. The designer names the variants, the operations their clients call, the
   common part, and every difference between them, including rules about who
   may act, ordering and lifetime, from the code and the recorded changes.
2. The designer names at least one recorded or stated change to the common
   part that reaches every variant the same way, or stops.
3. For each difference, the designer states a variation point: a value the
   general unit takes, or an operation it calls, each with its contract. The
   order of the common part's steps is fixed in the general unit, and no step
   tests which variant it serves.
4. The designer creates the general unit and moves the common part into it
   one member at a time. Before each move, the variants' versions of that
   member are made compatible, first in signature and then in body, as
   Opdyke's order has it; after each move, each variant's behaviour is the
   same as before.
5. Each variant is left holding only its difference: the operations it
   supplies at the points, or, where its difference is only values, a
   configuration of the general unit under the variant's name. The designer
   records who owns and edits each configuration, on which the Boundary
   effect turns.
6. The designer checks that no variant keeps its own copy of a member the
   general unit holds, and that the general unit names no variant.

**Transition (conditional field).** Consumers outside the change may use a
variant's type by name: construct it, test for it, accept it as a parameter,
extend it, or store instances whose form names it. Where a variant supplies
operations, it keeps its type and its published operations and gains the
general unit as a supertype or as a unit it uses, so its consumers need not
move. Each member moves in its own change, and after each the variants offer
their consumers what they offered before. A partly unified design, in which
some members have moved and the rest are still performed by each variant, is
a supported stopping state; the finished design is the other. Where a
variant's difference is only values and its type is published or used outside
the change, there are two branches. To keep the type, the variant stays a
subtype of the general unit that supplies its values, as the operation form
keeps its type, and no consumer moves. Otherwise the variant becomes a
configuration, and its type is dropped at the switch, when instances stop
being of that type, not when anything later is removed: from then a test for
it or an extension of it cannot be served, and the requirement record below
is due before the switch. A named configuration under the old name, a
constructor or factory that yields the general unit configured for it, then
serves construction by that name only, as a transition aid until its owner
retires construction by that name, on the requirement record and whoever has
moved; it keeps no part of the type's promise beyond construction. The temporary owner of the migration is the general
unit's owner. Stored instances whose form names a variant type
change form at the switch: that is a state move with its own transition, done
before any switched instance is loaded. On the `no` branch, each variant
carries the general unit at a stated version, and the owner states how two
versions in use at once are reconciled.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops a
variant delivering an element of its published interface: where a variant
becomes a configuration, its type (tests for it, its extension, and its
construction except where a named configuration serves it), dropped at the
switch; and in either form, any operation, field or extension
point of a variant's published interface that the variant no longer offers
once its common part has moved; and, when a named configuration is retired,
construction by the old name. Also mandatory at a recovery that stops offering
an element of the general unit that was published: its
supertype relation, its operations or its variation points. It is mandatory
even when every known consumer of that element is inside the change or none is
known, since the promise was published whoever currently uses it. Where no such element was
published, record that finding instead and leave the rest empty. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that dropping an element does not pass for a simplification.

- **Current promise:** each variant's published interface: its type and what
  may be done with it, and each operation, field and extension point it
  offers; on a recovery, what the general unit published.
- **Proposed revision:** the general unit and its configurations, or the
  variant with its common part moved, with each element no longer offered
  named as dropped; on a recovery, each element of the general unit no longer
  offered, named as dropped.
- **Classification:** whether each dropped element is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Any still-published element needs its contract
  owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each known consumer that constructs, tests for,
  extends or stores the variant's type, or uses a dropped element, and
  whether a named configuration serves its construction or the general unit
  serves its use; or the finding that none is known, which does not retract
  the promise.
- **Authorising owner:** the party who owns the variant's published
  interface, and the recorded decision; on a recovery, the party who owns
  the general unit's published elements being withdrawn, who is a different
  owner where the variants and the general unit are separately owned, and
  whose decision the variant owners' forward acceptance does not supply. The
  branch stays a proposal until each such decision exists.
- **Alternatives that keep the promise:** keep the variant's type as a
  subtype of the general unit that supplies its difference, as values or as
  operations, with every published operation, field and extension point it
  offered; or leave the design as it is. A named configuration, kept however
  long, keeps construction by the old name only, and is not an alternative
  that keeps a type or an element. On a recovery, keep the general unit
  offered with its published supertype relation, operations and variation
  points, or leave the design as it is; keeping the variant's type and its
  elements keeps nothing the general unit's owner published. Register these
  as alternatives before the revision is chosen.

## Result

**Contracts.** One general unit holds the common part, fixes the order of its
steps, and names its variation points, each with a contract. Each variant
holds only its difference, supplied at those points, and meets each point's
contract. The general unit names no variant and relies on nothing about one
beyond the contracts. Clients can use any variant through the general unit's
operations. A change to the common part is made in the general unit alone.

**Preserved obligations.** Preserve each variant's observable behaviour and
each client's, and every published element the variant still offers. An
element a variant stops offering is not preserved; it is removed or dropped,
at the change that stops offering it, as below.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Perform the common part | Moved from every variant to the general unit, one member at a time | A search of each variant for its own copy of a member the general unit holds |
| Supply each difference | Retained by each variant, now at a named variation point | Each variant's operations on the same inputs before and after, including the paths where the variants differ |
| Apply each rule that differed between the variants | Retained by each variant as a variation point; none decided once | Each differing rule's cases replayed for each variant |
| Meet each variation point's contract | Introduced for every variant, current and later | A check of each variant against each point's contract |
| Rely on nothing about a variant beyond the contracts | Introduced for the general unit | A review that the general unit names no variant and tests for none |
| Keep the points' contracts stable, or change every variant with them | Introduced for the general unit's owner; a change to a contract lands on every variant, which each variant's owner discharges | The variants listed against each contract change |
| Keep the versioned copies consistent enough (`no` branch: variants built or deployed apart, whether they inherit from their copies or call them) | Introduced for the general unit's owner, as a versioning and skew rule | Two variants at different versions on one scenario |
| Offer each element of each variant's published interface: its type, and each operation, field and extension point, and each element of the general unit once published | Assessed per element. An element the variant still offers, including its type where the variant stays a subtype of the general unit, is retained by the variant. An element it stops offering, in either form, is dropped at the change that stops offering it, on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains; where a variant becomes a configuration, that includes its type at the switch, and a named configuration serves construction by the old name only, earning no credit for the type. Where an element was never published and every user is inside the change, it is removed with those uses. A named configuration retired later drops construction by the old name, on its own record | The consumer inventory; the published interface, element by element; the requirement record for each dropped element, dated no later than the change that drops it |

**Costs and failure modes.** A rule decided once that some variant needed
otherwise, as in Jackson's mailing lists; an added level, which by Baldwin &
Clark's operator, in a secondary account, makes the structure "less flexible
because we add a new hierarchical level"; a change to a point's contract that
lands on every variant; a variant whose difference fits no point and adds a
flag, which starts the wrong abstraction; a general unit created for a
forecast variant that never arrives; and a reader of a variant who must read
the general unit to follow it.

## Check and recovery

Check **preservation** by running each variant's operations, and each
client's, on the same inputs before and after each member moves, including
the paths where the variants differ and the rules that differ between them.
These are proposed checks, not results.

Check **improvement** with one recorded change to the common part: does it
now land in the general unit only? And with one new variant, where one is
due: does it supply only values or operations at the named points?
Falsifiers include a change to the common part that still lands in a variant;
a variant that keeps its own copy of a member the general unit holds; a step
of the general unit that tests which variant it serves; a variant that needs
a new point or a flag on arrival; a variation point with one implementation
and no second variant in view; a variant whose users lose a rule it used
to apply; and a published element, a named configuration or a published element of the
general unit, withdrawn with no requirement record
because no known consumer remains. A member not yet moved in a partly unified design is unfinished
migration, not a falsifier.

**Inverse/recovery.** Before a member moves, nothing has changed. Once moved,
a member can be moved back into the variants that use it: Fowler's Push Down
Field and Push Down Method are his stated inverses of Pull Up, and Jackson's
Specialize is his stated dual of Unify (via the register, CM-04, CM-05 and
§4), named below as an unlinked inverse. Where the variants' differences have
outgrown the points and the general unit carries flags, [inline it into the
variants](entry-inline-a-wrong-abstraction-into-its-callers.md). A variant
reduced to a configuration regains its type by the inverse, and its stored
instances move back by a state move of their own. Where the general unit, its
supertype relation or its variation points were published, moving members back or inlining it stops offering them: that is a drop on the
requirement record, whoever has moved.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The variants' copies change for each variant's own reasons, or only one variant exists and the others are forecast |
| `alternative-to` regroup | [Merge the variants into one unit that holds their differences as its own cases](entry-merge-units-that-change-together.md) | Nothing needs the variants apart, they change together, and their cases stay few; where no variant keeps an owner of its own difference or a published type, the two describe one result, and the merge's conditions decide (see the contraindications) |
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | The common part is self-contained: each variant calls it and uses its result, and no step of it needs a variant's difference |
| `alternative-to` | [Duplicate a small piece to cut a dependency](entry-duplicate-a-small-piece-to-cut-a-dependency.md) | The common part is tiny, no recorded or stated change to it must reach any two of the variants the same way, and a general unit holding it would give a variant a dependency it must not have. Copies the variants already hold are then left as they are, which is the baseline; that entry's copy-and-cut applies where a variant would otherwise depend on another holder for the part. A subgroup of variants that a change must reach together is not this row's case: it keeps one holder, by this entry where its predicate holds for that subgroup. This entry's shared-change precondition fails for any set containing two variants that share no change (the shared deciding condition in the contraindications) |
| `composes-with` | [Separate policy from mechanism](entry-separate-policy-from-mechanism.md) | A variation point is a choice the general unit consults each time it is due; that entry's consultation-bound and arbitration conditions then bind the point |
| `inverse-of` | [Inline a wrong abstraction into its callers](entry-inline-a-wrong-abstraction-into-its-callers.md) | The variants' differences outgrew the points, the general unit grew flags, and no change to the common part reaches them all |
| `inverse-of` | Specialise the general unit into variants (named unlinked alternative; Jackson's Specialize, Fowler's Push Down Field and Push Down Method) | A member of the general unit serves only some variants, or a variant's meaning has diverged from the general concept |

## Evidence

**Origin.** Adapted from the catalogue-moves register's CM-04, with its dual
CM-05 as the inverse. The routing predicate, preconditions, near miss, cases,
application steps, transition, obligations and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Variants of one concept share their key actions, and unifying them simplifies the interface and its implementation | Jackson: concepts "which might have been separated, but which share several key actions (notably adding and removing members)" and "The unification simplifies the user interface and its implementation" (NFM 2022 §4.3; full access). Via the catalogue-moves register, CM-04 (A: worked examples and the author's observation of designers) |
| Similar services implemented once in a more general form need each change once, if the change affects the common service | The SEI report, Abstract Common Services: "A' and B' represent similar services."; "they could be implemented only once in a slightly more general form. Any modification to that service would then only need to occur once"; the benefit holds only "if the modification under consideration affects the common service." (§6.2.2; full access). Bass, Clements & Kazman's Refactor tactic is "undertaken when two modules are affected by the same change because they are (at least partial) duplicates of each other." (3rd-ed. slides; summary). Via the register, CM-04 (A). Supports the shared-change precondition |
| A general unit is built by moving the variants under it and migrating their common members up, once signatures and bodies are compatible | Opdyke, Refactoring to Generalize (ch. 6; full access): the register summarises the steps (a new class, the existing classes moved under it, signatures and then bodies made compatible, common code and variables migrated up; ch. 6 intro, p. 81) and quotes a step's condition, "(the signatures of the member function in both subclasses match)" (§6.3). Fowler's Extract Superclass, Pull Up Field, Pull Up Method and Pull Up Constructor Body (cards and chapter 3; summary), and Form Template Method (first-edition p. 345 and Kerievsky's online summary), name the move and its member steps. Via the register, CM-04 (T-style preconditions for Opdyke; A for the rest). Supports Application step 4 and the aliases |
| The variants' behaviour is intertwined with the common abstraction beforehand | Opdyke: "implemented in concrete classes that intertwine the case-specific behavior with more general, common abstractions." (§3.2). Via the register, CM-04. Supports the entanglement |
| Confidence in a general unit needs more than one concrete example, and automatic reorganisation may produce meaningless abstractions | Opdyke: "Confidence that a reusable abstraction has been found cannot be attained until it has been applied to more than one concrete example in the problem domain." and classes that "may not correspond to meaningful design abstractions" (§6.8.2); the choice of abstraction is "a design decision that cannot be entirely automated" (§6.2). Via the register, CM-04 (A for this claim). Supports the current-variants precondition and the forecast-variant falsifier |
| A newly named common term must be a concept, not a textual coincidence | The Z patterns catalogue's Extract Commonality: "Make sure the newly named term is a meaningful concept in its own right, not just derived from a textual coincidence." (§16.4; full access), whose stated inverse is Inline a Name: "This is essentially the Extract Commonality refactoring in reverse." Via the register, §5.3 and §4 (A with R). Supports the shared-change precondition and the near miss. No alias: by our reading the refactoring names a self-contained common term, with no variation point, which is hiding's case |
| Unification is not free: a policy unified for all variants can remove a variant's behaviour | Jackson: "But, as with all unifications, the move is not free of costs." and, in the Moira example, a list owned by an external group means "nobody can edit the list!" (§4.3). Via the register, CM-04 (A). Supports the differing-rules precondition |
| Designers favour unification to reduce implementation effort | Jackson: "software designers tend to favor unification over specialization, often to reduce implementation effort." (§4.4). Via the register, CM-04 and CM-05 (A). Supports the forces and the agent premise |
| An added level makes the structure less flexible | Baldwin & Clark's inverting operator, through a **secondary** account: the structure "becomes less flexible because we add a new hierarchical level" (Gamba & Fusari 2009 §4.6). Via the register, CM-04. The book was not read, so this is cited as secondary, not verified |
| Specialising reverses the move | Jackson's Specialize, the stated dual of Unify (§3.2): "specialize breaks a single concept into more specialized variants." (blog post "Design Moves for Software"); a general-purpose lens "can be used for close-ups, but not so effectively" (§3.2). Fowler's Push Down Field and Push Down Method, cards marked as the inverse of Pull Up; his Refused Bequest caution, "Nine times out of ten this smell is too faint to be worth cleaning." (ch. 3). Via the register, CM-05 and §4 (A). Supports the unlinked `inverse-of` row and the recovery |
| The variation-point, no-variant-test, contract and differing-rules conditions; the overlaps with hiding and with merging and their choosing facts; the
Boundary effect by parties; the policy composition; the requirement trigger on publication rather than on the consumer inventory; the partly unified stopping state; and the obligations | New synthesis. The differing-rules condition generalises Jackson's Moira cost; the rest has no source statement |
| Copying a tiny piece can cost less than sharing it, where sharing would add a dependency | Lakos's Redundancy: "Deliberately avoiding reuse by repeating a small amount of code or data to avoid coupling." (slide 219) and "Only the tiny subset needed for local use is replicated." (slide 264) (CppCon 2016 slides; summary access). Via the register, CM-55 (A). Supports the small-piece side of the shared deciding condition |
| The shared deciding condition with duplication, its middle case, and the mutual exclusion of the two preconditions | The register infers that the dual turns on a condition each source states only on its own side (§4). The condition's wording, its middle case and the exclusion are new synthesis, stated in the same terms in [duplicate a small piece to cut a dependency](entry-duplicate-a-small-piece-to-cut-a-dependency.md) |
| The SEI sentence at a second reading, and Riel's kinds of commonality | The SEI report: "Since A’ and B’ provide essentially the same service, they could be implemented only once in a slightly more general form." (TR-002 §6.2.2; full). Via the catalogue-forces register, CF-09 (A). It is the passage the second row above quotes through CM-04: a second reading of one source, not corroboration. Riel's heuristics 5.8 to 5.11 sort commonality by kind, in the register's paraphrase: data only, held in a contained class; data and behaviour, in a common base; and interface only, "only if they will be used polymorphically" (1996 list; summary). By our reading the first is consistent with the contraindication that gives a self-contained common part a separate owner, and the second with the operation form. No more is claimed, since the heuristics are open as a list with no case |
| **Recorded, not adopted:** polymorphic use as a precondition, a defect that cannot be versioned as a signal, and domain or infrastructure code as the fact that chooses between this entry and its dual | The register proposes all three (CF-09). Riel's 5.11: units alike only in their interface perform no common part, so the first precondition already fails for them, and a condition on polymorphic use would be a new precondition resting on one line at summary access. The label: *The Hard Parts* joins services that share domain code and not those that share "infrastructure-related cross-cutting functionality such as logging, auditing, authentication, authorization, and monitoring" (ch. 7; full), and the register reads that as the discriminator between this entry and [duplicating a small piece](entry-duplicate-a-small-piece-to-cut-a-dependency.md). The two entries already state one deciding condition in the same terms, whether a recorded or stated change must reach two or more holders the same way. A label is a classification and does not settle that fact for either kind of code. The source's case, as the record gives it, also meets neither route. By our reading of its versioning mitigation, its services already share one copy of the code, so none performs the common part itself. For duplicating, the record shows no small piece: the one size it gives is shared domain code that "makes up over 40%" of a codebase. For the same reason its test "Defects that cannot be versioned" is not adopted as a signal that the variants' shared part must change together: its case has one shared copy and no variants. [Merging units that change together](entry-merge-units-that-change-together.md) records the case, where it supports no field either. Bass, Clements & Kazman's Refactor is listed in CF-09's record as in CM-04's, and Ousterhout's rule to bring code together to eliminate duplication by name only; neither adds support. Via the register, CF-09 (A) |
| Code that is alike but changes for each variant's own reasons is not a common part (the shared-change precondition), and such copies are left (the near miss): the smell catalogues' rule for duplicated code, with which this entry disagrees in part, and what studies of code clones found. **Recorded, not adopted:** a likeness of code as a signal, and a detector's threshold | Fowler's second edition says of the same code structure in more than one place that the program is sure to be better if a way is found to unify it, and Kerievsky's sheet calls duplicated code the most pervasive of smells. Via the catalogue-smells register, CS-07 and §4.11 (A). **A disagreement in part, recorded.** This entry unifies only where a recorded or stated change to the common part must reach every variant the same way, and its near miss leaves code that is alike by spelling. The catalogues' rule is stronger: it would unify the near miss. The entry keeps its test. The rule comes with no case, and the register gives Fowler's own stance, that a smell does not always indicate a problem (its §4.1). **Not adopted as a signal.** A likeness of code names no operations that clients call, no places in which the code differs and no change, and one check, protocol or decision that several units each hold is the before-state of signals in other entries. So the catalogues' descriptions of duplicated code are cited for no signal. The design-smell authors define their Duplicate Abstraction by an identity of name or of implementation, and Jerzyk & Madeyski's Oddball Solution is a similar problem that is solved differently in different places. Neither is credited to a field. A detector's rule, exact clones of more than 20 lines, is a threshold that no signal states. None is added. **What studies of code clones found**, under the heads of the register's record. They are M by the register's grading, and each figure is as the register quotes or reports it. *Judged intended:* one author of Kapser & Godfrey 2008 judged sampled clone pairs in two C systems. From 33% to 71% were judged good for maintainability, by system and clone length; the share varied with the reason for the copy, platform variants and boiler-plate being mostly sound; and parameterized clones were judged harmful 76% of the time among the small ones. In Dinu et al. 2026, a preprint on one library and one detector, all 25 detections of a similarity-based rule for a redundant abstraction were judged intended. *Effect:* Rahman, Bird & Devanbu 2012 found that the great majority of bugs are not significantly associated with clones, and that clones may be less defect-prone than other code (four open-source projects; the register read the abstract and the conclusion). Wagner et al. 2016 found faults in 17% of clones that had already changed inconsistently, with no control for size. *Behaviour:* in Han et al. 2022, duplicated code was the majority of the smells that code reviewers suggested ignoring. This head is the record's, and is none of the register's three kinds of evidence. *Agreement:* two duplicate detectors agreed at between 0.00 and 0.50 by kappa (Arcelli Fontana, Braione & Zanoni 2012). None of these says whether clients call the same operations on the copies, or whether a change had to reach both. So none is a finding about a signal that this entry states, and none is given as a limit on one. The clones that were judged good or intended, the association with defects and the reviewers' advice are consistent with the shared-change precondition's refusal of likeness alone, and with the near miss, and no more: such a clone is not shown to be one that no change must reach twice. The parameterized clones and the faults point the other way, and narrow nothing: this entry does not deny that a copy can do harm, and asks for a change that must reach each variant. The faults are the nearest finding to the first signal, a fix or a rule change that is later found missing from another variant. The record does not say that any difference between the copies was a missing change, so the finding is recorded beside that signal, with no limit drawn and no grade. The detectors' agreement is a finding about a rule that no signal states, and is with the refusal above. No detector's precision is cited, and no study measures unifying (the record's Empty field). The signals, the preconditions and the near miss are unchanged. The sources' sentences are in the evidence register's disposition for CS-07 |
| **Recorded, not adopted:** clone kinds as a second near miss, a context map as an observation for a precondition, and copies in different applications, in separately released services, in generated code or where a language lacks a feature as contraindications; with the fields in which this entry already keeps the variants as they are or counts a cost of unifying them. **Recorded, credited to no field:** a remedy for units with different interfaces | The catalogue-smells register's CS-07 proposes the first two, and its record holds the exceptions. Via that register, CS-07 (A for the catalogues; R for OORP; M for the studies). **The near miss.** The register proposes Kapser & Godfrey's kinds of clone, copies that exist for platform variation or experiment, as a near miss. It is not adopted. The route does not deny such copies as a kind, and the fact that the study supplies, the reason for a copy, is one that no clause reads. The near miss already turns on the shared-change condition, and a second on that condition would test no further fact. **The observation.** The *Interface Refactoring Catalog* advises, before two endpoints are merged, that a context map help decide whether they belong to different bounded contexts. It is not adopted, and it is credited to no field. A context map classifies units, where the shared-change precondition asks for a recorded or stated change. Evidence that a precondition newly accepts would widen it, and the sentence has no case. The nearest fields are the route's first clause, variants of one concept, and the shared-change cell's refusal of a textual coincidence; the justification precondition of [merging units that change together](entry-merge-units-that-change-together.md), which carries merge endpoints as an alias, is as near. **The exceptions.** OORP counts the harm of duplicated code as minimal where the two pieces belong to different applications. The service-based anti-pattern repository says that microservices consciously allow some duplication; [duplicating a small piece to cut a dependency](entry-duplicate-a-small-piece-to-cut-a-dependency.md) records the sentence. Arcelli Fontana et al. 2016 hold that duplication in generated code is not the smell (a meta-synthesis with no rates). Course notes on the design-smell authors' book would tolerate duplication among sibling types where the language lacks the feature that would remove it; that field is secondary, and a secondary field is not adopted. Each of the four is one sentence or one class with no case, so none adds a field. Kapser & Godfrey would have the reason for a duplication understood before any action. That asks for a reason, which no clause reads, and it is credited to no field. **Fields that leave the variants as they are**, in this entry's order. The first precondition's cell, for one current variant. The shared-change cell, where no such change exists. The second alternative of the variation-point cell. Three of the contraindications: copies that change for each variant's own reasons, differences that could be expressed only by testing which variant is served, and a tiny common part whose variants may depend on no holder. The near miss. Application step 2, at which the designer stops. The requirement record's alternative of leaving the design as it is. The baseline relation, and the sentence of the duplication relation on copies already held. The contrast, for the two reports apart from their data loading. **Fields that count a cost of unifying.** The opening's limit on the gain. The `no` branch, with its versioned copy. The variation-point cell's flag for each variant, and the cells of the differing-rules and authority preconditions. The near miss's last sentence but one. The Forces. The Transition and the requirement record. The introduced obligations, and the row for published elements that a variant stops offering. The Costs and failure modes. The falsifiers of the improvement check. **Left off both lists.** The route, of which a failed clause gives no match and, for the first and the variation-point clauses, another move. The contraindications, cells and relations that send a reader to another move: hiding a self-contained part, inlining a general unit that has grown flags, the merge and the regroup that the Boundary effect owes, the duplication entry's copy, and the separation of a policy. The recovery and the inverse relations, which undo the move. The enabling work of the contract precondition, which prepares it. The Agent premise, which weighs motives. **The nearest field to each exception.** For different applications and for separately released services it is the `no` branch with its obligation row, and the authority precondition's cell for variants of different teams. Neither leaves the copies on that ground: the move applies there. For the reason behind a duplication it is the shared-change cell and Application step 2, which ask for a change and not for a reason. For the missing language feature it is the variation-point precondition. No field speaks of generated code. **The remedy.** For two units with the same role and different interfaces Fowler moves behaviour until their protocols match (a fragment, whose sentence the record does not give). By our reading such units fail the route's first clause. The nearest field is the enabling work of the contract precondition, with Application step 4, which is given for units that are variants already. The fragment names no common part and no change, and it is credited to no field. The near miss, the preconditions and the contraindications are unchanged. The sources' sentences, the three tests for a near miss and the classes that no clause of the route denies are in the evidence register's disposition for CS-07 and in its note to the maintainer |
| Where the variants are built or deployed apart, each carries the general unit as a versioned copy, and its owner owes a rule for versions and their skew (the `no` branch, with its obligation row and the Transition's last sentence): two catalogues' anti-pattern of a library shared between microservices, which by our reading is that branch's result at the scale of services. **Recorded:** a disagreement in part with their rule against sharing. **Not adopted:** a shared library as a signal | Taibi, Lenarduzzi & Pahl list the use of shared libraries between microservices as an anti-pattern: it couples the services, and their teams must coordinate when the library is modified. Tighilt et al. list the same anti-pattern. Via the catalogue-smells register, CS-08 (M for both, by the register's grading: 27 interviews for the first, and 27 papers and 67 open-source systems for the second). No field of this entry says library. That a library which each separately released service builds in is a versioned copy of a general unit is our reading. On it, the sentence on the teams is consistent with obligations that this entry already introduces, and no more: a change to a point's contract lands on every variant, and on the `no` branch the general unit's owner owes a rule for versions in use at once. It names teams that coordinate a modification, and no contract and no version. The authority precondition's cell, for variants of different teams, is as near. The sentence on coupling is in general form, and is credited to no field. **A disagreement in part, recorded.** No clause of the route denies separately released services. Where all of its clauses hold for them, among them that a change must reach each, this entry applies, and on the `no` branch its result is, on the same reading, the structure that these catalogues list as an anti-pattern. The entry keeps one holder there on the fact that a change must reach each variant, and counts the cost as obligations. Neither catalogue says whether a change to the library has to reach each service, and neither gives a case. By the register's report 8 of Taibi et al.'s 27 interviewees reported the anti-pattern, at a median perceived harm of 4 of 10; a count of interviewees is none of the register's three kinds of evidence. No contraindication is added and no branch is changed. **The remedies.** Taibi et al. offer two: accept the redundancy, or extract the library into a shared service that is deployed on its own. By our reading the second is the `yes` answer to this route's question, one owner that every party calls; the source states no latency or availability bound, and the solution is credited to no field. The first, and Tighilt et al.'s rule that runtime assets should not be shared, are recorded in [duplicating a small piece to cut a dependency](entry-duplicate-a-small-piece-to-cut-a-dependency.md), with the disagreement between that rule and the shared deciding condition. **Not adopted as a signal.** Taibi et al. flag any shared library, and a detector's authors narrow that to libraries written in-house. No signal of this entry states a shared library. Here the versioned copy is a result that is chosen with its cost counted. **Cited here, a visible trade-off.** A search of every entry for a versioned copy found the same `no` branch, with the same obligation, in two others: [hiding a changeable decision](entry-hide-a-changeable-decision.md), for the owner of a decision, and [replacing type dispatch with variant units](entry-replace-type-dispatch-with-variant-units.md), for the variant units. The anti-pattern names no variants of one concept, no decision and no dispatching sites, so nothing in the record tells the three entries' cases apart. It is cited once, in the entry that the catalogue-forces register's CF-09 disposition names first. **Recorded, supporting no field.** The service-based repository's Stovepipe Service has functionality such as logging or currency conversion duplicated over several services. By our reading that is nearer the Entanglement of the hiding entry than this one's: such services are not shown to offer the same operations to their clients. Taibi et al.'s remedy for a missing skeleton is a common code boilerplate, which the record does not define: by our reading a template that each service is made from is a copy, and code that each builds in is a shared library. *The Hard Parts*' limit on infrastructure code is in the row above on the catalogue-forces register's three proposals; domain or infrastructure code is not adopted as the fact that chooses, as that row decided. The signals, the route and both branches are unchanged. The sources' sentences are in the evidence register's disposition for CS-08 |
| The routing answer, boundary effect, near miss and requirement branch | New synthesis; the `either` answer follows hiding's reasoning, and the requirement branch applies the pattern settled by `seed-contract-weakening-k142`, as in `replace-inheritance-with-delegation` |
| Acceptance of common-part ownership is a separate authority condition | Evans's [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), Shared Kernel, printed p. 31 (A), requires agreement about the shared subset and consultation before changing it. Read for catalogue-solutions CS-03 at k529. This is general-form consistency evidence for the existing authority precondition only. Joint consultation establishes neither a general unit's owner nor the variants, shared change, step order or variation-point contracts. The complete Shared Kernel move and its integration discipline are not admitted here; CM-04's distinct Extract Shared Kernel dispositions above remain. |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Distinctions.** [Hide a changeable
decision](entry-hide-a-changeable-decision.md) gives one owner to a decision
that several parties encode, and leaves the parties as they are; its
predicate is also met where the parties are variants, so the two overlap
here, and the contraindications choose by whether the common part is
self-contained. Its own positive case, one rounding rule in pricing, invoicing
and reporting, fails this entry's first precondition, since those units do
not offer the same operations. [Merge units that change
together](entry-merge-units-that-change-together.md) puts units under one
owner, and nothing in its predicate forbids the combined unit taking the
variants' differences as inputs; it is this entry's regroup. The two overlap
where every variant's difference is values, one owner takes the general unit
and every configuration, and no variant keeps a published type; the
contraindications choose by whether any variant keeps an owner of its own
difference or a published type. [Separate policy from
mechanism](entry-separate-policy-from-mechanism.md) splits one unit's choice
from the mechanism that acts on it; here several copies of the mechanism are
gathered, and a variation point that is such a choice composes with that
entry. [Split by reason for change](entry-split-by-reason-for-change.md)
divides one unit that changes for several reasons; this move gathers several
units that change for one. [Replace inheritance with
delegation](entry-replace-inheritance-with-delegation.md) removes a subclass's
knowledge of its superclass's implementation; the operation form here may
create a superclass, and the general unit's contracts are what bound that
knowledge. Moving the variation between subclasses into a component the
superclass holds is the register's CM-06, not this entry.

**Recorded, not adopted.** Schwentner's Extract Shared Kernel, whose
before-condition is that "Parts of the model are so common that they should
not be duplicated." (full access; the example sections are empty), and
Context Mapper's AR-8 Extract Shared Kernel, which turns a shared kernel into
a separately owned upstream context and whose inverse is named but not
implemented (Kapferer 2020 thesis), give no alias. By our reading a shared
kernel is a self-contained common part with no variation point, which is
hiding's case, and the register's note keeps the two apart because the first
factors a decision out and the second changes who owns it. Both are cited
only for the authority precondition. Baldwin & Clark's inverting gives no
alias: its steps are secondary. Bass, Clements & Kazman's Refactor is a
general name and gives none.

**What each source preserves.** Opdyke's refactorings preserve behaviour at
every step, under stated preconditions, and he states that "The practical
utility of this approach is not known." (via the register, §1). Fowler's
preserve observable behaviour (register §8.1). The SEI report states where a
change lands, not what is preserved. Jackson's moves change a concept design,
including what users see: his Moira unification removed the editing of
externally owned lists, which this entry's preservation conditions exclude.
Context Mapper's refactorings keep only a valid model, and Schwentner's
examples are empty. The Z catalogue's refactorings keep a specification's
meaning. This entry's preservation conditions, each variant's and each
client's behaviour and every differing rule, are stated for the move as a
whole, and no source is credited with them. The catalogue-forces sources
cited here (CF-09) are a criterion and heuristics, and preserve nothing.
The catalogue-smells register's records for CS-07 and CS-08 describe smells,
their recognition and their remedies, with studies of code clones, and state
no preserved property.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-04, CM-05 and CM-55 (the dual's
definition and small-piece condition, summary access to Lakos's slides), §1
(access and licences), §4 (inverse pairs and the duals across
catalogues), §5.3 (the Z patterns catalogue), §8.1 and §9. Access was full
for Jackson's paper and blog, the SEI report, Opdyke's thesis, Schwentner's
catalogue, Context Mapper's pages and the Z catalogue; summary for Fowler's
cards and chapter 3, Kerievsky's online summaries and Bass, Clements &
Kazman's slides; secondary for Baldwin & Clark. The quotations are the
register's, which it checked against its saved source texts. The sources are
summarise-only except Context Mapper's (MIT), whose wording is not adapted
here either.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-09
and §1 (access and licences). Access was full for the SEI report and *The
Hard Parts* chapter 7, and summary for Riel's list. The quotations are the
register's, which it checked against its saved source texts. All three are
summarise-only, and nothing here adapts their wording. The SAiP Refactor
slide, which the register marks as adaptable, is listed without a quotation.
No alias: abstract common services already was one, and the shared-code
integrator and Riel's heuristics name criteria. The register's three
proposals are recorded as not adopted, in the evidence above and in its
CF-09 disposition.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-07
and CS-08, with its §1 (access and licences), §4.1, §4.3, §4.4, §4.11 and
§5.1. That register's §1 and §9 give each source's access. It read Fowler's
chapter 3 in the publisher's excerpt, Kerievsky's sheet, the author version
of Taibi, Lenarduzzi & Pahl's taxonomy and an author's copy of Tighilt et
al.; it read Rahman, Bird & Devanbu 2012 by its abstract and conclusion; and
it had the design-smell authors' book through summaries, and one exception
through course notes, which are secondary. The register lists Jerzyk &
Madeyski's entry text, OORP's text, the service-based repository's own
wording, the taxonomy steward's own wording and the author version of Taibi
et al. as adaptable under their licences, and everything else as
summarise-only. The three new rows adapt none of it and quote nothing: they
paraphrase, and the sources' sentences are in the evidence register's
dispositions for CS-07 and CS-08. No alias: the smell names denote a
situation. The register files both candidates under `shared-decision`, this
entry's route, and gives CS-08 `over-split` as a second kind, which is not
added.

The catalogue-solutions contribution uses CS-03 and §1–2/§4.1 of
`docs/research/catalogue-solutions-a.md`, with a primary read of Evans's
DDD Reference, printed p. 31, on 7 October 2026. The Reference is CC BY 4.0;
this addition is a fresh summary, with no quotation, code, diagram or adapted
passage. The ddd-crew restatement was compared but is not evidence credited
here: it quotes Evans and has its own CC BY-SA 4.0 terms. The durable record
`docs/catalogue-evidence/solutions-exchange-and-shared-models-k529.md` in the
Grove repository owns the bounded source reads, unsupported fields and
old/new locator mapping. Repeated kernel sources supply no independent
application or corroboration.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. Opdyke's framework examples and Jackson's worked
examples remain source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned
admission session `variation-unify-and-specialise-k230`; of revision 2: the
integration session `variation-unify-and-specialise-k235`; of revision 3:
the admission session `variation-duplicate-to-cut-a-dependency-k231`; of
revision 4: the integration session
`variation-duplicate-to-cut-a-dependency-k237`; each acting under
the repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Author and admitter of revision 5: the maintenance
session `publication-scoping-incidental-label-c-k554`, under the commission
for the catalogue's maintenance leaves (`catalogue-breadth-k20`).
Author and admitter of revision 6: the integration session
`publication-scoping-incidental-label-c-k574`, integrating review
`publication-scoping-incidental-label-c-k573`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision's
author and admitter are one session, so admission supplies no independent
support; revisions 2 and 4 apply the findings of independent reviews. Rationale: the full entry was
read against the entry form. `shared-decision` answers `either`, because the
general unit can be consulted at run time or built into each variant as a
versioned copy, with a different obligation on each branch; the answer does
not tell the move from hiding, and the contraindications state the choosing
fact. The branches turn on whether the variants run one version of the
general unit, not on whether they call or inherit. The Boundary effect
separates each variant's behaviour wherever a variant keeps an owner of its
own difference, in either form, and the typed regroup alternative is
present; where none does, the overlap with merging is stated and chosen. The
`transition` field is triggered by consumers of the variants' types and by
stored instances; `requirement` by the branch that stops a variant
delivering a published type or element, triggered by publication, not by the
consumer inventory, and due at the change that stops delivering it. The export near miss tests the shared-change (quality)
condition. That is a different fact from the contrast, which tests the
variation-point (well-formedness) condition. The shared deciding condition
with duplication makes the two entries exclude each other on the
shared-change fact, since each one's precondition denies the other's for
any set of variants containing the pair, reads the condition over the actual
holders pair by pair, and states the middle case, where neither source's
condition holds for its move. The evidence register holds the record.

**Revision record.** Substantive revision 6 follows revisions 1 to 5. Revision 1
was the first admitted text. Revision 2, by `variation-unify-and-specialise-k235`
integrating review `variation-unify-and-specialise-k234`: the `yes` and `no`
branches turn on whether the variants run one version of the general unit,
not on inheritance; the Boundary effect turns on the parties before and
after, not on the form; the overlap with merging is stated with its choosing
fact; and a variant that becomes a configuration drops its type at the
switch, a named configuration keeping construction only, with published
elements accounted one by one. The mechanism, route, answer, preconditions,
near miss and Relations targets are unchanged. Revision 3, by
`variation-duplicate-to-cut-a-dependency-k231`, which admitted the dual
(the register's CM-55): revision 2's contraindication sent a small common
part whose sharing would add an unwanted dependency to duplication even
where this entry's own predicate holds, that is, where a change must reach
every variant. The contraindication now states the shared deciding
condition in the same terms as the duplication entry, under which the two
preconditions exclude each other, with the middle case in which neither
source's condition holds; the Relations row is linked and its condition
restated. The mechanism, route, answer, preconditions, near miss and other
Relations rows are unchanged. Revision 4, by
`variation-duplicate-to-cut-a-dependency-k237` integrating review
`variation-duplicate-to-cut-a-dependency-k236` F3: revision 3's Relations
row to duplication kept the copies wherever no change reached every
variant, although a subgroup that shares a change still owes one holder,
and that entry's condition is on a pair of holders. The shared deciding
condition is now read over the actual holders pair by pair, in the same
terms in both entries; the row requires that no change reach any two
variants, sends a subgroup that shares one to one holder, and tells copies
already held (the baseline) from that entry's copy-and-cut. The mechanism,
route, answer, preconditions, near miss and Relations targets are
unchanged. An editorial change by `forces-placement-and-cohesion-k269`
merged the catalogue-forces register's CF-09: a second reading of the SEI
report's sentence, and Riel's kinds of commonality as consistent with the
hiding contraindication and the operation form, with no alias. Polymorphic
use as a precondition, a defect that cannot be versioned as a signal, and
domain or infrastructure code as the fact that chooses between this entry
and its dual, are recorded as not adopted; the shared deciding condition is
unchanged. No claim changed. An editorial change by
`smells-duplication-and-shared-code-k328` merged the catalogue-smells
register's CS-07 and CS-08 as evidence. The smell catalogues' rule that code
alike in two places is better unified, and two microservice catalogues' rule
against a library shared between services, are each recorded as a
disagreement in part, and the entry's test is kept. Studies of code clones
are recorded beside the shared-change precondition and the near miss. A
likeness of code and a shared library as signals, clone kinds as a second
near miss, a context map as an observation for a precondition, and four
exceptions as contraindications are recorded as not adopted. No signal,
alias, near miss, contraindication, route or relation was added. No claim
changed. Revision 5, by `publication-scoping-incidental-label-c-k554`, repairs
the requirement branch under the guide's Conditional fields rule. Its
Classification bullet now says any still-published element needs its contract
owner's decision, even if labelled incidental, that only an evidenced
never-published incidental choice or an authorised revision lets the branch
proceed, and that an owed never-published outcome still needs its accounting
and its owner's approval for a drop. The Transition kept a named configuration
until each consumer of construction had moved, which keyed its retirement on
the consumer inventory, and the recovery moved members back or inlined the
general unit with no record for what the forward move had published; the field, the Current promise and Proposed revision lines, the
obligation row, a falsifier and the recovery now treat both as drops on the
record, whoever has moved. The route, the preconditions, the Boundary effect
and the examples were read whole and left, and no quotation was added.
Revision 4 had no recorded application, so no exposure is carried. Consumers
identify this text by its enclosing VCS commit or export digest.

Revision 6, by `publication-scoping-incidental-label-c-k574` integrating
review `publication-scoping-incidental-label-c-k573` (F5, F6), carries the
owner distinction into the recovery branch. Its Authorising owner line named
only the party who owns the variant's published interface, though the entry
lets the variants and the general unit have different owners; on a recovery it
now names the owner of the general unit's published elements being withdrawn,
and says the variant owners' forward acceptance does not supply that decision.
The alternatives gain the recovery's own: keep the general unit offered with
its published elements, since keeping the variant's type keeps nothing the
general unit's owner published. The editorial note after the revision records,
which said revision 4 and k237's admission remain, now says when it was made
and that a later revision supersedes it. The route, the preconditions and the
examples were read and left, and no quotation was added. Revision 5 had no
recorded application, so no exposure is carried.

An editorial change by `solutions-exchange-and-shared-models-k529` adds
general-form consistency evidence for the existing authority precondition
from catalogue-solutions CS-03. No semantic field, predicate, routing answer,
alias, relation, obligation, check or example changes. When it was made,
substantive revision 4, k237's admission and untested exposure remained
current, and later revisions above supersede it; the external
record maps the earlier source locator to this editorial text.

**Agent premise.** Jackson's bias rests on a human-era premise: unifying
saves the effort of writing each variant. An agent writes a variant cheaply,
so that motive weakens; what remains is the shared-change condition, the
missed copy that a limited context cannot see. The inline entry records the
survey's hypothesis that agents copy the patterns they find (DM-A §5.6 and
§5.8, via [that entry](entry-inline-a-wrong-abstraction-into-its-callers.md)),
which would make each new copied variant a further copy to keep in step.
Whether cheap writing or copied patterns dominate is a hypothesis for the
trials. Whether a difference fits a variation point is a fact of the design,
and does not change with who edits it.

## Examples

**Invented positive case.** In the booking service above, the ticket units
are internal: the service publishes its book, price and cancel operations,
not the units' types. The common part is validation, reservation and
issuing, in one order. The surcharge rule differs as an operation and the
seat map as a value, and the refund rule differs too: train tickets are
refundable and bus tickets are not, so the refund rule is a variation point,
not a rule decided once. A general ticket unit holds the common steps and
calls each variant's surcharge and refund operations; each variant supplies
those and its seat map. The members move one at a time, with recorded
bookings compared for both variants after each. The next identity-document
rule then lands in the general unit only.

**Invented contrast.** Two invented report generators, a monthly sales report
and a stock report, share their data loading, and each change of data source
has had to reach both, so the shared-change condition holds. But the sales
report filters and then aggregates, the stock report aggregates and then
filters, and they differ at nearly every step, so a general unit would have
to test which report it serves at almost every point. Unlike the near miss,
the fact that fails is the variation-point condition. Give the data loading
one owner, which is hiding a self-contained part, and leave the two reports
apart.
