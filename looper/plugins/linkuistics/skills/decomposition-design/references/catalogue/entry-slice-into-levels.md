---
id: slice-into-levels
substantive-revision: 4
title: Slice one unit into levels so uses stay loop-free (sandwiching)
kind: enabling
entanglements: [dependency-tangle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [sandwiching, levelize the uses relation]
conditional: [transition, requirement, checkability]
---

# Slice one unit into levels so uses stay loop-free

Adapted from rows C14 and C15 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The cases
below are invented; they are neither executions nor results. Selection comes
first: read the route, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules this entry answers to.

## Selection

**Entanglement.** Two units would each be simpler if they could use the other:
a scheduler needs memory allocation, and the allocator needs to wait on the
scheduler. Letting both use each other makes a loop in which neither can be
checked, delivered or understood without the other, and no subset of the
system is usable on its own. Nothing is misplaced, so moving a responsibility
does not help: each genuinely needs a service the other provides.

### Route: dependency-tangle

**Choose when:** The obstructing dependency lies on a cycle, present or
intended, in which each of two units needs part of the other's service; one of
them can be sliced into a lower part that does not need the other and an upper
part that does; and each resulting "uses" edge meets Parnas's conditions for
allowing a use. Check [the preconditions](#conditions), especially that the
lower slice is a usable subset.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the slicing move and the four conditions come from the source, and
treating an intended cycle in a new design like a present one is synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the predicate requires that the obstructing dependency
lie on a cycle, present in the code or intended by the design's wish for
mutual use, which is the `dependency-tangle` question's fact for the scoped
design. A one-way dependency needs no slicing.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the sliced unit's lower part from its upper
part; they were one unit under one owner. A responsibility currently under one
owner is separated, so the current-unit regroup alternative is owed: keep the
two mutually using units as one unit whose internal loop is accepted, and
compare. For a new design with no current units, record that structural fact.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `dependency-tangle`: two units each call the other, and no build, test or
  delivery of either is possible without the other.
- `dependency-tangle`: a design sketch shows two services that each want the
  other's help, with no layer at which a subset works alone.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| One unit has a lower part that works without the other unit | Well-formedness | Name the lower part's operations and show they need nothing from the other unit. If every part of both needs the other, slicing cannot remove the loop; regroup |
| Each allowed use meets Parnas's conditions: the user is essentially simpler for it; the used part is not substantially more complex for being denied the reverse use; there is a useful subset with the used part and without the user; and there is no useful subset with the user and without the used part | Quality | Argue each condition for each edge in the new levels. An edge that fails one is a candidate for a different slice or a merge; the conditions are design judgement, not a mechanical test |
| Slicing preserves both units' behaviour, including state the sliced unit held | Preservation | Name state shared by the two slices. State both slices write is a `split-invariant` concern; give it to one slice or keep the unit whole. A behaviour that the unit's published contract states and the slicing changes is a drop through the requirement record, not a preservation |
| The levels have owners, and the change is authorised | Authority | Name who owns each slice and who owns the sliced unit's published interface. The facade keeps that interface offered. A published operation, response, state access or guarantee that the levels stop offering, or the facade's retirement, is dropped on its owner's recorded decision through the requirement record, whether or not a known consumer remains; the consumers' having moved is no authority |

**Contraindications and alternatives.** If the loop exists because a
responsibility sits with the wrong owner, [move the
responsibility](entry-move-responsibility-to-break-a-cycle.md) instead. If one
edge only points the wrong way, [invert it](entry-invert-a-dependency.md);
callbacks, one form of inversion, are called a "last resort" for levelization
in the survey's secondary notes (DM C15). If the units always change and ship
together, compare accepting the loop inside one unit (the regroup in
Relations): the survey reports that Windows tolerated benign dependency cycles
within a layer (DM C15). Accepting it is merging's move only where merging's
whole predicate holds for the units: at least one of its two-sided tests met by
a recorded observation or a stated scenario, the reason the units were
separated no longer holding, with no isolation, trust, scaling or
independent-ownership need keeping them apart, no other consumer depending on
them staying apart, and a merged unit that joins no larger coupled cluster.
Changing and shipping together are among those tests, not the reason, and
neither shows that nothing keeps the units apart. The survey's
source that first equated each level with one module found cycles in the uses
relation (DM-A §2.4); slicing a module is the move that followed.

**Near miss.** An order-entry service and a stock service call each other. A
designer slices stock into "stock queries" and "stock reservations", placing
order entry between them. But reservations still call order entry to validate
the order, and queries call reservations to report held stock, so the loop
reappears one level down. The distinguishing fact is whether the lower slice
works without the other unit: here it does not. Find a slice with that
property, or compare merging the two services, which that entry's whole
predicate decides: the lower slice needing the other unit is none of its tests.

**Forces.** The uses relation becomes loop-free, and each level is a usable,
checkable subset of the system. There are more levels to maintain, the
four conditions require judgement at each edge, and a slice that does not
produce a self-sufficient lower part merely moves the loop. (DM C14, C15)

## Application

1. The designer draws the loop and states what each unit needs from the other.
2. The designer picks the unit to slice: the one whose needed service does not
   itself need the other unit.
3. The designer names the lower slice (the needed service, self-sufficient) and
   the upper slice (the rest), and places the other unit between them.
4. Argue Parnas's four conditions for each edge in the new levels, and record
   the argument.
5. Split the sliced unit's code accordingly, one operation at a time, and
   compare behaviour. Confirm with a dependency check that each level uses
   only levels below it.
6. Where the sliced unit's interface is published, the facade keeps offering
   it. The owner retires the facade, or stops offering any published
   operation, response, state access or guarantee of it (including a
   lower-level operation the facade exposed and the levels now hide, or the
   order of mutual calls that consumers could observe), only after the
   requirement record drops that element with its owner's decision, even when
   every known consumer's owner has moved or none is known. Keeping the facade
   for some elements exempts only those. A retained facade whose one guarantee
   is revised drops that guarantee and no more. Where the interface was never
   published, the record states that finding instead.

**Transition (conditional field).** For an existing system, the sliced unit's
existing interface stays as a facade over both slices while its consumers move
to the slice they need. Internal callers move first, which breaks the loop for
the system's own code. State stays with whichever slice owned it; state both
slices would write is not sliced. The supported stopping state is either the
facade beside the slices, as the only place that spans two levels, or the
slices alone. The end condition says when the owner may retire the facade:
each consumer's owner has confirmed the move, and the requirement record that
drops the published interface is complete with its owner's decision. Retiring
a published facade drops it whoever has moved, so the confirmation never
decides whether a record is owed. A facade over an interface that was never
published ends without one.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the branch stops
the sliced unit's owner offering any published element of its interface: the
facade that the slicing leaves in its place, once retired; an operation or
response; a read or write of the unit's state; a promised ordering, such as
the order of mutual calls that consumers can observe; or a lower-level
operation that the facade exposed and the new levels hide. Keeping the facade
for some elements exempts only those; each element it stops offering is
dropped, and a retained facade whose one guarantee is revised drops that
guarantee and no more. It is mandatory even when every known consumer's owner
has moved or none is known, since the promise was published whoever currently
uses it. Where none of these elements was published, record that finding
instead and leave the rest empty. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that dropping an
element does not pass for a simplification.

- **Current promise:** the sliced unit's published interface, with each
  operation, response, state access and ordering it exposes and what it
  guarantees, including the order of mutual calls where consumers can observe
  it.
- **Proposed revision:** the facade or slices as the interface, with each
  published element that the levels stop offering, each guarantee a retained
  facade revises, and the facade's retirement named as dropped, and the point
  at which the facade ends.
- **Classification:** whether each dropped element is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Calling a published element incidental does not
  bypass its contract owner: any still-published element needs that owner's
  decision. Only an evidenced never-published incidental choice, or an
  authorised revision, lets this branch proceed.
- **Affected consumers:** each known consumer that calls a dropped operation,
  reads or writes dropped state, or relies on a dropped ordering, and whether
  it can use a slice directly instead; or the finding that none is known,
  which does not retract the promise.
- **Authorising owner:** the party who owns the sliced unit's published
  interface, and the recorded decision. The branch stays a proposal until that
  decision exists.
- **Alternatives that keep the promise:** keep the facade beside the slices
  with each published element and guarantee still delivered, including the
  order of mutual calls where consumers can observe it, which is the first
  stopping state of the transition where the slices end none of them, since a
  facade does not by itself keep a guarantee that is revised; or leave the unit
  whole with its loop accepted. Register these as alternatives before the
  revision is chosen.

## Result

**Contracts.** Each slice has its own interface. The lower slice uses nothing
above it. The unit placed between the slices uses only the lower slice and
levels below. The upper slice uses the middle unit. Each level plus the levels
below it is a usable, checkable subset. Where the sliced unit's interface was published, the facade
offers it as before until the requirement record drops it.

**Preserved obligations.** Preserve both units' observable behaviour, including
the order of their mutual calls where consumers can observe it, and every
published element of the sliced unit's interface while the facade offers it. A
published element that the levels stop offering, or a facade retired, is not
preserved; it is dropped, as the last row says.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Provide the needed service without the other unit | Moved to the lower slice | Build and check the lower slice alone |
| Provide the rest of the sliced unit's service | Moved to the upper slice | Behaviour comparison on the same inputs |
| Keep the uses relation loop-free | Introduced for the owners of the levels, where a level rule is recorded | A dependency check against the recorded levels on each change |
| Justify each allowed use | Introduced for the designer, as the recorded four-condition argument | Review of the argument when an edge changes |
| Offer the sliced unit's published interface to consumers outside the change | Where the facade stays and offers each element, unchanged. Where the facade is retired, or an operation, response, state access or guarantee stops being offered, dropped on its owner's recorded authorisation with no preservation credit, whether or not a known consumer remains; a retained facade whose one guarantee is revised drops only that guarantee. Where the interface was never published, nothing is dropped and the record says so | The published interface; the consumer inventory; the requirement record where an element was dropped |

**Costs and failure modes.** More levels and interfaces to maintain. The
conditions are judgement, so two designers may slice differently. A slice
whose lower part still needs the other unit reproduces the loop. State split
between slices creates a cross-owner invariant. Retiring a published facade
drops it, even where every consumer's owner has moved or none is known.

## Check and recovery

Check **preservation** by running both units' external operations on the same
inputs before and after, including interleavings of their mutual calls that
consumers can observe. These are proposed checks, not results.

Check **improvement** by building and checking each level with only the levels
below it, and with one change scenario that used to cross the loop. Falsifiers
include a lower slice that cannot be built alone, a loop that reappears
through another edge, a change that still touches every level, and a
published facade retired, or a published element no longer offered, with no
requirement record because every consumer's owner had confirmed the move or
none was known.

**Verification benefit (conditional field).** The local property is each
level's behaviour, checked with only the levels below it present; the lower
slice is checked with neither the middle unit nor the upper slice. The
contracts of lower levels remain composition assumptions for the levels above.
No joint-extent counts or savings have been measured for this invented case.

**Inverse/recovery.** Recombine the slices behind the facade; consumers still
on the facade see no change. Recovery restores the loop; a published facade
or element that was dropped returns only by a new decision of its owner. If
the slice failed because no self-sufficient lower part exists, the regroup
alternative is the next candidate.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Move a responsibility to its owner](entry-move-responsibility-to-break-a-cycle.md) | The loop runs through a misplaced responsibility, not through genuine mutual need |
| `alternative-to` | [Invert a dependency](entry-invert-a-dependency.md) | One edge only points the wrong way |
| `alternative-to` | Baseline: leave as is | The loop is benign within one unit that always changes and ships together |
| `alternative-to` regroup | [Keep the two mutually using units as one current unit](entry-merge-units-that-change-together.md) | No slice yields a self-sufficient lower part, or the units always change together |
| `inverse-of` | Recombine the slices (named unlinked alternative) | The slicing did not yield usable levels; structural only |

## Evidence

**Origin.** Adapted from the combined research's C14 and C15 transformations.
The routing predicate, preconditions, near miss, cases and field structure are
our synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced;
the four conditions are paraphrased from the survey's quotation.

| Claim | Support and limits |
|---|---|
| Slice one program in two so that the programs can use each other without a loop; each level is then a testable, usable subset | DM C14 reports Parnas 1979 (R/A): design argument with the operating-system levels example, in which modules equated with levels had loops in the uses relation. One survey only. |
| The four conditions for allowing one unit to use another | DM-A §1.2's quotation of Parnas 1979; argument, not a measured test |
| A loop of uses leaves a system in which nothing runs unless everything does | Parnas: "some duplication of effort seems preferable to a system in which nothing runs unless everything" runs; the quotation ends where the register's does (ICSE 1978 edition, III.D and IV.D; full access, damaged OCR; the record locates the sentence no more closely). Via the catalogue-forces register, CF-50 (A: a worked example). Supports the Entanglement's claim that a loop leaves no subset usable alone. It is the paper the two rows above cite through the survey, not a second source. CF-50's record lists the loops, the four conditions and sandwiching for the same sections without quoting them, so it adds no support for those. The sentence's preference for some duplication is not used here; the register's CF-09 record carries it for [duplicating a small piece to cut a dependency](entry-duplicate-a-small-piece-to-cut-a-dependency.md) |
| Levelization means acyclic physical dependencies, with lower levels testable without higher ones | DM C15 reports Lakos 1996, read only as a table of contents, with descriptions from secondary notes (A, weak) |
| Windows numbered its layers and tolerated benign cycles within a layer | DM C15 reports Kim et al. 2014 (M) |
| Slicing sub-behaviour down into lower levels is catalogued at the component scale | Lakos's Factoring, "Moving independently testable sub-behavior out of the implementation of a complex component involved in excessive physical coupling." (CppCon 2016 slides 398–422 and summary slide 535; vol. I §3.5.9 heading; summary access): private methods of the component become public methods of lower-level implementation components. Via the catalogue-moves register, CM-54 (A). Our reading: the lower components are this entry's lower slice, and in the example the client-facing component keeps its interface (the register's reading), which supports the Transition field's facade. Lakos drives it by excessive coupling and testability, not a loop of mutual use, so it gives no alias, and the register's secondary `joint-verification` kind is not added as a route |
| **Recorded, not adopted:** a cycle that a pattern or the language makes, as a near miss, and a cycle between services that a flow needs, as a contraindication. With where the studies of cycles are recorded | The catalogue-smells register's CS-50 files the smell catalogues' dependency cycle as a duplicate of the signals of [moving a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md), of this entry and of [giving peers a higher-level owner](entry-give-peers-a-higher-level-owner.md). Its definitions state that units depend on each other and no more. That fits the first signal of each of the three, so the definitions are cited for no signal. What studies report of cycles that a detector counts is in the first of those entries, beside its first signal, and bears on this entry's first signal in the same way. The register proposes one of those studies, for this entry as for that one, as evidence that the cost of a cycle shows in the units that depend on it; it is graded there, and no field here speaks of a unit outside the loop. Two sources' statements on cycles inside one unit are recorded in the evidence register and cited for no field here. **The near misses.** A visitor with what it visits, and a nested class with its enclosing class, are proposed for this entry as for that one, and are not adopted. No clause of the route denies either, since neither is shown to lack a lower part that works without the other unit, and the fact that the sources give, why the cycle exists, is one that no clause reads. **A cycle that a flow needs.** Tighilt et al. say that a cycle between services can be needed where one service's result starts work in another, and give orders that raise orders for sub-products as the example. By our reading that is nearest the Entanglement, in which nothing is misplaced and each unit needs a service that the other provides. This entry slices such a loop where a lower part works without the other unit, and its first precondition sends a loop in which every part of both needs the other to the regroup; the source leaves the cycle between the services. It gives an example and no system, so no contraindication is added, and it is recorded as its authors' own. This entry already leaves a loop in place in the third contraindication, the baseline relation and the contrast, for units that always change and ship together or for a slice that yields no useful subset. None of them names a flow. Via the catalogue-smells register, CS-50 (A; M for Tighilt et al., by the record's grading). The evidence register's disposition for CS-50 has the quotations and the tests |
| Treating an intended loop in a new design like a present one; the self-sufficient-lower-slice condition; the near miss and the `yes` routing answer | New synthesis |
| Retiring the facade, or ceasing to offer any published element of the sliced unit's interface, drops it whoever has moved, and the end condition says only when the owner may retire it | New synthesis: the guide's Conditional fields rule and the spec's `dropped` disposition applied to this entry's transition; no source quoted, no efficacy claim |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The survey knew Lakos's other named techniques only as names. The
catalogue-moves register read his CppCon 2016 slides, and its candidates are
disposed in the evidence register's catalogue-moves block: factoring is
evidence here (CM-54); opaque pointers and dumb data are evidence in
[hold an identity](entry-hold-an-identity-and-resolve-it-explicitly.md)
(CM-51); escalation and demotion are techniques of
[moving a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md)
(CM-50); redundancy is CM-55 and manager class CM-23, disposed by their own
slices.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.2, rows C14 and C15; the
underlying survey `docs/research/decomposition-moves-a.md` rows 14 and 15,
§1.2's quotation of Parnas 1979 and Martin 1997, its dependencies paragraph,
and §2.4's table of failed first decompositions. Access here is
survey-mediated, not a fresh primary-source read. No primary text is quoted
beyond the survey's term "last resort", and no permission to reproduce
primary prose, code or figures is inferred from survey access.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-54 and
§1 (access and licences). Its access was summary, from Lakos's CppCon 2016
slides, which permit adaptation with attribution, and a vol. I heading; the
quotation is the register's, which it checked against its saved source texts,
and nothing is adapted. The register leaves the trade-offs, the inverse and
the transition empty.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-50
and §1 (access and licences). Its access to Parnas's 1979 paper was the ICSE
1978 edition, in full with damaged OCR; the paper is summarise-only, and the
one quotation is the register's. Parnas's 1972 paper on the independence of
hierarchy and clean decomposition is listed in CF-50's record without a
quotation and supports no field here. Lakos's and Martin's strands of CF-50
are evidence in
[moving a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md).

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-50,
with its §1. Nothing is quoted here and no field is supported: two proposed
near misses and one exception are recorded as not adopted, and the studies of
cycles that the record reports are in [moving a responsibility to break a
cycle](entry-move-responsibility-to-break-a-cycle.md). The record's names for
a cycle name a situation and give no alias. Its Kinds line gives
`dependency-tangle`, this entry's route, and no route is added.

**What each source preserves.** Parnas's argument states which uses are
allowed, not a refactoring invariant. The register's reading of Lakos's
factoring example is that the client-facing component keeps its interface;
it quotes no invariant from Lakos. This entry's preservation preconditions
are its own (catalogue-moves register §8.1).
The catalogue-smells register's record for CS-50 describes a smell, reports
studies of it and names remedies, and states no preserved property.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The source-reported operating-system case remains source evidence
only.

**Admission record.** Author: the commissioned seed session
`seed-dependency-tangle-k143`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `yes` answer follows because the predicate
requires a present or intended loop; the stock-service near miss tests whether
the lower slice works without the other unit, distinct from the contrast's
condition that the units always change together. The evidence register holds
the record. Author and admitter of revision 4: the maintenance session `merge-imperative-b-k579`, a child of `merge-inverse-whole-predicate-k242`, acting under the repository owner's commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf, self-admitted in the same way.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup alternative in Relations; no claim changed. An editorial change by
`dependency-shape-merges-k212` merged the catalogue-moves register's CM-54 as
evidence, with no alias and no added route, pointed the Lakos paragraph at the
catalogue-moves dispositions, and stated what each source preserves. No claim
changed. An editorial change by `forces-dependency-shape-k267` merged Parnas's
strand of the catalogue-forces register's CF-50 as evidence: one sentence
supports the Entanglement. No alias, relation or route was added. No claim
changed.
An editorial change by `smells-cycles-and-direction-k330` recorded what the
catalogue-smells register's CS-50 proposes for this entry: a cycle that a
pattern or the language makes, as a near miss, and a cycle between services
that a flow needs. Neither is adopted, and the row points to the entry that
holds what studies report of cycles. No alias, signal, near miss,
contraindication, route or relation was added. No claim changed.
Substantive revision 2 is material: the entry declares `requirement`, scoped
to the branch that retires the facade or stops offering a published element of
the sliced unit's interface, keyed on publication and not on the consumer
inventory. The authority precondition, a new Application step 6, the
transition's end condition, the contracts, the obligation row, costs,
falsifiers, recovery and positive case agree. Route, question revision,
aliases and relations are unchanged, and no source support changes.
Substantive revision 3 is material: it qualifies the alternative of keeping the
facade by the published elements and guarantees it must still deliver, so
keeping the facade no longer earns credit for a guarantee that is revised
(review `publication-scoping-facade-retirement-b-review-k557` F2). Substantive revision 4, by `merge-imperative-b-k579` under `merge-inverse-whole-predicate-k242` (classification record `docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material: the contraindication said that if the units always change and ship together the loop is to be accepted inside one unit, on two tests with no hand-over, and the near miss said to find a slice with the lower part's property, or merge the two services, on a fact that is none of merging's tests. The contraindication now compares accepting the loop inside one unit, lists that entry's whole predicate and says that changing and shipping together are among its tests, not the reason; the near miss compares merging the two services and hands the choice to that predicate. The typed regroup row, the precondition cell and the Inverse/recovery paragraph, which nominate the regroup, were read and left. The routes, preconditions, near miss and other relations were read and left, and no quotation was added. Revision 3 had no recorded application, so no exposure is carried.

**Agent premise.** The human-era premise is that levels let teams build and
test incrementally, a subset at a time. An agent may hold both units in one
context; whether usable subsets still repay the extra levels, for example by
narrowing what each check must build, is a hypothesis for the trials. Cheap
editing does not make the four-condition judgement mechanical.

## Examples

**Invented positive case.** A document-storage service needs the indexing
service to find documents by term, and indexing needs storage to read document
text. Slice storage into a lower "blob store" (put and get by identifier,
needing nothing else) and an upper "document catalogue" (search by term,
built on indexing). Indexing uses the blob store; the catalogue uses indexing.
Each level can be built and checked with only those below it. The storage
service's published put and get operations stay offered by a facade over the
slices. Retiring that facade, even after each consumer has moved or when none
is known, drops the published interface, so the owner's recorded decision
comes first.

**Invented contrast.** A board game's rules engine and its move generator
call each other. The generator could be sliced so that a lower "board
geometry" part (adjacent squares, lines of sight) needs nothing from the rules,
and the slice would build alone. But no program in the product ever uses board
geometry without the rules, so Parnas's third condition, a useful subset
containing the used part and not its user, has no witness. Unlike the near
miss's self-sufficiency failure, the slice is well formed and buys nothing.
Keep the engine and generator as one unit.
