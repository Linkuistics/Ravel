---
id: duplicate-a-small-piece-to-cut-a-dependency
substantive-revision: 3
title: Duplicate a small piece to cut a dependency (redundancy)
kind: enabling
entanglements: [dependency-tangle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [redundancy]
conditional: [transition, checkability]
---

# Duplicate a small piece to cut a dependency

Adapted from candidate CM-55 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Lakos's Redundancy through his CppCon 2016 slides and the contents of
*Large-Scale C++* vol. I. The slides permit adaptation with attribution, but
this entry adapts none of their wording; the book is summarise-only. The
source supplies the mechanism, one example and a trade-off, and leaves the
transition, the invariant and the copy's change coupling empty; this entry
fills them as labelled synthesis. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its
preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules that
this entry answers to.

A unit needs a small piece of another unit, such as a leap-year test held in
a large date library, and nothing else of it. Reusing the piece by depending
on its holder gives the unit everything that dependency brings: the holder's
build, its release, its level and whatever the holder depends on in turn. The
move copies only the piece the unit needs into the unit and cuts the
dependency. Lakos: "Redundancy – Deliberately avoiding reuse by repeating a
small amount of code or data to avoid coupling." and "Only the tiny subset
needed for local use is replicated." (via the register, CM-55).

The copy is a second holder of the piece. It costs nothing while no change to
the piece must reach both holders, and it is a defect waiting to happen once
one must. The move therefore turns on the same fact that decides the opposite
move, [unifying variants into a general
unit](entry-unify-variants-into-a-general-unit.md), from the other side (see
the contraindications).

## Selection

**Entanglement.** An invented configuration validator for a sensor device is a
small tool, built and released on its own, that checks the date fields of
configuration files before they are loaded. Its one date rule is the
leap-year test, which lives in the device's date-and-time library. Depending
on that library would bring its time-zone database and its release schedule
into the validator's build, and the validator could no longer be built,
tested or released without the library.

### Route: dependency-tangle

**Choose when:** A named unit (the user) needs a small piece, such as a
function, a constant or a table, that another unit (the provider) holds; a
dependency on the provider, present or proposed, obstructs a named candidate
boundary, because the user must be built, checked, released or placed at its
level without the provider; the piece the user needs can be stated in the
user in a few lines that use nothing the user must not depend on; once it is,
the user uses nothing else of the provider, directly or through a chain; no
recorded or stated change to the piece must reach the user's copy and the
provider's original the same way; and the user's published interface names
no element of the provider. Check [the preconditions](#conditions),
especially the small-piece, nothing-else and no-shared-change conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. Repeating a small amount of code or data to avoid coupling, and
replicating only the tiny subset needed for local use, are Lakos's
Redundancy, via the catalogue-moves register (CM-55). The obstruction,
nothing-else, no-shared-change and published-interface conditions are our
synthesis; the no-shared-change condition negates, for this side, the SEI
report's condition for sharing (via the register, CM-04 and §4).

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `dependency-tangle` question asks whether the
obstructing dependency participates in a cycle. The move cuts the user's
dependency on the provider whether or not it does. Where the provider depends
on the user, directly or through a chain, the edge lies on a cycle, and
cutting it breaks every cycle that runs through it: the combined survey lists
redundancy among Lakos's techniques for cyclic physical dependencies (DM
C15). Where the provider is only larger, or sits where the user must not
reach, the edge lies on no cycle, and the move removes a dependency the
boundary forbids: Lakos's definition names coupling, not a cycle, and the
register's example provider is "larger or higher". The answer does not tell
the move from its neighbours on either branch; the contraindications state
what chooses.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Before, the piece is held once, under the
provider's owner, and serves the user through the provider's interface.
Afterwards, the user's copy serves the user under the user's owner, and the
original serves the provider's other users under the provider's owner. The
piece's responsibility, under one owner before, is divided between two
holders, so the current-unit regroup alternative is owed: merge the user and
the provider into one unit and compare (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `dependency-tangle`: a small unit depends on a large one for one function,
  constant or table, and building, testing or releasing the small unit brings
  in the large one.
- `dependency-tangle`: a dependency analysis shows a unit reaching up a level,
  or into a cycle, for one small piece that its own level could hold.
- `dependency-tangle`: a proposed design adds a dependency to a unit that
  must stay independent, for reuse of a few lines.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The piece is small, and its copy uses nothing the user must not depend on | Well-formedness | Sketch the copy in the user's terms and list what it calls, reads and names. Lakos replicates "Only the tiny subset needed for local use" (via the register, CM-55). A copy that needs the provider's types, other operations or dependencies drags them in or grows into a second provider: give the piece one holder the user may depend on instead (the contraindications) |
| Once the piece is copied, the user uses nothing else of the provider, directly or through a chain | Well-formedness | List every use of the provider by the user, including hidden inputs such as configuration, runtime lookup and transitive inclusion. Where another use remains, the dependency remains, and the copy gains nothing: move or cut those uses first with their own moves, or leave the dependency |
| The dependency obstructs a named boundary | Quality | Name what the user must do without the provider: be built, checked, released or deployed alone, or stay at its level. A dependency that obstructs nothing is an ordinary one, discharged by the piece's contract (the vocabulary's "Distinguish from" for `dependency-tangle`): leave it |
| No recorded or stated change to the piece must reach the copy and the original the same way | Quality | Cite the piece's change history and the change scenarios in view. The SEI report's gain from one shared holder holds only "if the modification under consideration affects the common service." (via the register, CM-04); this condition is its negation. A piece that follows a definition outside both units that no scenario changes, such as a calendar rule or a unit conversion fixed by a standard, can meet it; a rule the provider owns and the user must follow, such as a rounding or pricing rule, does not |
| The copy's contract can be stated, and where the user's results meet the provider's, their agreement can be checked | Quality | State the definition the copy follows and the inputs it serves. Where values the user computed with the copy are later read, compared or stored with values the provider computed with the original, record a check that the two agree on the same inputs, including the piece's edge cases. Where the results never meet, record that finding |
| The user's observable behaviour is preserved | Preservation | Run the user's operations on the same inputs before and after its calls move to the copy, including the piece's edge cases and error paths |
| The user's published interface names no element of the provider | Well-formedness | Check the user's interface for a re-export of the provider, or a signature, type or error that the provider defines. Where one is published, cutting the dependency drops it, which is a promise change and not this move: decide it first under its own requirement record, or leave the dependency |
| The user's owner accepts owning the copy and its reunification trigger, and removing the dependency is authorised | Authority | Record the user's owner's acceptance, and the trigger that would send the copy back to one holder. Where the dependency is declared in a build or architecture rule owned by someone else, that owner authorises its removal |

**Contraindications and alternatives.** The register pairs this move with
unifying a shared fragment as duals, each source stating its deciding
condition on its own side (via the register, §4). **The shared deciding
condition**, which [unify variants into a general
unit](entry-unify-variants-into-a-general-unit.md) states in the same terms,
is our synthesis of the two: where a recorded or stated change to the piece
must reach two or more of its holders the same way (the SEI report's
condition), those holders keep one holder of it; where no change must reach
any two of them the same way, the piece is tiny, and holding it once would
give a unit a dependency it must not have (Lakos's condition), copy it. The
condition is read over the actual holders, pair by pair: a subgroup that
shares a change keeps one holder for itself even where no change reaches the
whole set, and a set that fails to share one change is not thereby a set of
independent copies. Where a change must reach two holders and one of them
must not have the dependency, neither source's condition holds for its move:
give the piece a holder of its own that the user may depend on, and where the
user may depend on none, the agreement itself forces the coupling, which a
copy only moves into each change; leave the dependency and record which
constraint yields. By that condition:

- If a change to the piece must reach both, and the edge lies on a cycle,
  demote the piece into a unit both depend on, or move it to its owner:
  [move a responsibility to break a
  cycle](entry-move-responsibility-to-break-a-cycle.md), where its own
  predicate holds (below). This entry does not apply, since its
  no-shared-change precondition fails.
- If no change must reach both, and the edge lies on a cycle, demotion may
  apply as well as the copy, but only where that entry's predicate as
  written also holds: the piece is a responsibility whose owner can be named,
  a unit holding it alone has a coherent role, the graph after the move is
  acyclic within the scope that matters, and both components' owners
  authorise the new placement. This entry's route establishes none of those
  facts; it needs only the user's owner and the owner of the declared
  dependency, and leaves the provider unchanged. Where both predicates hold,
  the two overlap, and whether the user may depend on a unit that holds the
  piece alone chooses: where it may, demotion keeps one holder at the cost of
  a unit and an edge; where it may not, only the copy cuts the dependency.
  Where demotion's conditions fail, for example because the provider's owner
  will not move its original, the copy is the move and demotion is not an
  alternative.
- If a change to the piece must reach both, and no cycle is involved, keep
  one holder: leave the dependency, or, where it is the provider the user
  must not depend on, extract the piece into a small unit of its own that
  both depend on (a named unlinked alternative: no admitted entry extracts a
  piece off a cycle). [Hiding a changeable
  decision](entry-hide-a-changeable-decision.md) is not the alternative
  here, since its predicate needs a decision already encoded in two or more
  units; it is the recovery once a copy exists.
- If the units that would hold copies are variants of one concept, each
  performing a common part that a change must reach in all of them, [unify
  them into a general unit](entry-unify-variants-into-a-general-unit.md).
  Its shared-change precondition and this entry's no-shared-change
  precondition deny each other, so on that fact the two exclude each other.
- If the user needs a part of the provider's service that is not small, and
  the provider can be sliced so that part sits below the rest, [slice it into
  levels](entry-slice-into-levels.md).
- If a variation or a check needs the piece replaced, a copy cannot serve it,
  since a copy fixes one behaviour. [Inverting the
  dependency](entry-invert-a-dependency.md) serves it where that entry's
  predicate as written also holds: the user holds a policy and the provider
  a detail, the need can be stated as an abstraction in the user's terms and
  owned beside it, the provider can implement it without the user importing
  anything the provider alone defines, and the owners authorise the change
  of interface ownership. The scenario is only inversion's quality
  condition; it does not establish the rest. Where inversion's predicate
  holds, the two overlap, and the scenario chooses inversion. Where the
  scenario exists but inversion's other conditions fail, the copy still cuts
  the dependency but leaves the scenario unserved: record it, and do not
  count the copy as serving it.
- If the dependency obstructs no named boundary, or the user uses more of the
  provider than the piece, leave it.

**Near miss.** An invented invoicing component needs the tax-rounding
function held by a large accounting library, and nothing else from it. The
invoicing team wants to release on its own, and the function is ten lines.
It looks like the entanglement. But the rounding rule changes with each
revision from the tax authority, the change history shows every revision
reaching both invoices and the ledger, and the two must agree to the cent.
The distinguishing fact is the no-shared-change condition: a change to the
piece must reach both holders. Give the rounding rule a holder of its own that
both may depend on, and leave the accounting library out of the invoicing
build.

**Forces.** The user can be built, checked and released without the
provider, and a change to the rest of the provider no longer reaches it.
Lakos's trade-off, "A little redundancy may be best!" (via the register,
CM-55), is advice, not a verdict: the slides weigh the copy against the
dependency and state no condition beyond the tiny subset. By our reading, the
costs are a second holder that no one updates when the original changes, an
agreement between the two that holds only while someone checks it, and
copies that multiply once copying is the accepted way to reuse.

## Application

1. The designer lists every use of the provider by the user, including
   hidden inputs, and confirms that the piece is the only one.
2. The designer names the boundary the dependency obstructs, and what the
   user must do without the provider.
3. The designer reads the piece's change history and the change scenarios in
   view, and confirms that none must reach both holders.
4. The designer writes the copy in the user: only the subset the user needs,
   in the user's terms, with its contract (the definition it follows and the
   inputs it serves) and its origin (the provider, the piece and its version).
5. The user's calls move to the copy, one at a time, with the user's results
   compared on the same inputs after each. Where the user's results meet the
   provider's, the agreement check is recorded.
6. The user's declared dependency on the provider is removed once no consumer
   reaches the provider through it (the transition below). The designer
   builds and checks the user without the provider and re-runs the dependency
   analysis.
7. The designer records the reunification trigger: a change to the original
   that must reach the copy, or a failed agreement check. When it fires, the
   copy goes back to one holder (the recovery below).

**Transition (conditional field).** Consumers outside the change may reach
the provider through the user's dependency without declaring their own, as a
transitive inclusion or a transitive package dependency. Removing the user's
declaration breaks them. The supported stopping states are the baseline; the
copy in use, with the user's own code using nothing of the provider and the
declaration kept only for such consumers; and the declaration removed. The
second breaks no cycle and isolates nothing yet: the boundary gains only at
the third. Each such consumer declares its own dependency on the provider
before the third state. The temporary owner of the intermediate state is the
user's owner; the declaration is due for removal once every call in the user
has moved, and removed once a consumer inventory, or a build of each known
consumer without the user's declaration, shows none relying on it. A
consumer's transitive reach is not an element of the user's published
interface; where the user publishes the provider's elements as its own, the
published-interface precondition fails instead.

## Result

**Contracts.** The user holds a copy of only the piece it needs, with a
stated contract and a recorded origin, and has no dependency on the provider.
The provider is unchanged and holds the original for its other users. Where
the user's results meet the provider's, a recorded check compares the copy
with the original on the same inputs. The reunification trigger names when
the copy goes back to one holder.

**Preserved obligations.** Preserve the user's observable behaviour and the
provider's, including the piece's edge cases.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Compute the piece for the user | Moved from the provider's original to the user's copy, discharged by the user's owner | The user's operations on the same inputs before and after, including the piece's edge cases |
| Compute the piece for the provider's other users | Unchanged, held by the provider | Their checks, unaffected |
| Depend on the provider | Removed from the user once the declaration goes; each consumer that reached the provider through the user now declares its own, so its dependency is retained, not removed | A build and check of the user without the provider; the dependency analysis before and after; each such consumer's own declaration |
| Keep the copy and the original in agreement where the user's results meet the provider's | Introduced for the user's owner, discharged by the recorded agreement check; where the results never meet, not owed, and the finding is recorded | The agreement check on the piece's edge cases |
| Carry a change to the piece to every holder | Introduced for the user's owner, through the reunification trigger. The no-shared-change precondition says no such change is in view; if one arrives, the trigger returns the copy to one holder rather than making the change twice | The trigger fires on a test change made to the original |
| State the copy's contract and origin | Introduced for the user | A review that the copy names what it follows and where it came from |

**Verification benefit (conditional field).** The local property is the
user's behaviour, checked with no provider present; the copy's contract,
rather than the provider's, is an assumption of that check, and it is checked
inside the user. Where the user's results meet the provider's, their
agreement is a joint obligation over the copy and the original: the move does
not make it local to either, and the agreement check is where it is
discharged. No joint-extent counts or savings have been measured for this
invented case.

**Costs and failure modes.** A change to the original that no one carries to
the copy; an agreement that fails silently where no check was recorded; a
copy that grows past the small piece until it is a second provider; a copy
made from the copy; a copy whose origin no one recorded, so that the
reunification trigger cannot fire; and the user's consumers broken by the lost
transitive reach where no inventory was taken.

## Check and recovery

Check **preservation** by running the user's operations, and the agreement
check where the results meet, on the same inputs before and after the calls
move, including the piece's edge cases. These are proposed checks, not
results.

Check **improvement** by building and checking the user without the provider,
by a dependency analysis of the scope, and with one change scenario to the
rest of the provider: does it no longer reach the user? Falsifiers include a
use of the provider by the user's own code once its calls have moved; a
path that still leads from the user to the provider, directly or through a
chain, so that a cycle through the removed edge survives through another
edge; a change to the piece made in both
holders; a failed agreement check; and a copy that has grown other members
of the provider. A declaration still in place while a consumer relies on it
is unfinished migration, not a falsifier. A cycle through the user that
reaches no part of the provider is not evidence against the copy: the move
promises only that the user no longer depends on the provider. It fails the
move only where the named boundary itself requires the user to lie on no
cycle, and then as that boundary's unmet requirement, which the Application
names in step 2.

**Inverse/recovery.** Before the declaration is removed, moving the calls
back to the original restores the baseline. Afterwards, deleting the copy and
restoring the dependency is reuse by dependency, the competitor Lakos names
(via the register, CM-55), and it restores the obstruction; it is safe while
the copy still agrees with the original. When the reunification trigger
fires because a change must reach both holders, the recovery is not to make
the change twice but to give the piece one holder the user may depend on:
[hide a changeable decision](entry-hide-a-changeable-decision.md), or, on a
cycle, demotion by [moving a responsibility to break a
cycle](entry-move-responsibility-to-break-a-cycle.md).

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The dependency obstructs no named boundary, the user uses more of the provider than the piece, or a change to the piece must reach both holders and the user may depend on no other holder |
| `alternative-to` regroup | [Merge the user and the provider into one unit](entry-merge-units-that-change-together.md) | The two change and release together, which nominate the merge for comparison; that entry's whole predicate decides whether the boundary the dependency obstructs can go, and changing and releasing together do not show that the reason for the boundary no longer holds, with no isolation, trust, scaling or independent-ownership need keeping the two apart |
| `alternative-to` | [Move a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md) | The edge lies on a cycle, that entry's own predicate holds (a named owner, a coherent role for a unit holding the piece alone, an acyclic result, and both owners' authorisation), and the user may depend on a unit that holds the piece alone: demote it, keeping one holder |
| `alternative-to` | Extract the piece into a small unit of its own that both depend on (named unlinked alternative) | No cycle is involved, a recorded or stated change to the piece must reach both holders, and the user may depend on a unit that holds the piece alone |
| `alternative-to` | [Unify variants into a general unit](entry-unify-variants-into-a-general-unit.md) | The units that would hold copies, or a subgroup of them, are variants of one concept whose common part a change must reach in all of them (the shared deciding condition) |
| `alternative-to` | [Slice one unit into levels](entry-slice-into-levels.md) | On a cycle, the user needs a part of the provider's service that is not small, and the provider can be sliced so that part sits below the rest |
| `alternative-to` | [Invert a dependency](entry-invert-a-dependency.md) | A variation or a check needs the piece replaced, which a copy cannot serve, and that entry's own predicate holds (the user holds a policy, the need can be stated as an abstraction owned beside it that the provider can implement, and the change of interface ownership is authorised) |
| `inverse-of` | Delete the copy and restore the dependency (named unlinked alternative; reuse by dependency) | The boundary no longer needs the user apart from the provider, and the copy still agrees with the original; restores the obstruction, structural only |
| `inverse-of` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | The copy exists and a change must now reach both holders: the piece is then a decision encoded in two units and varied by that change, so it gets one owner the user may depend on |

## Evidence

**Origin.** Adapted from Lakos's Redundancy, via the catalogue-moves
register's CM-55. The routing predicate, preconditions, near miss, cases,
application steps, transition, obligations, costs and field structure are our
synthesis. They are not quotations or claims that the cited author endorsed
this entry. No source code, diagram or long passage is reproduced, and the
slides' wording is not adapted.

| Claim | Support and limits |
|---|---|
| Repeating a small amount of code or data avoids a coupling, and only the tiny subset needed locally is repeated | Lakos: "Redundancy – Deliberately avoiding reuse by repeating a small amount of code or data to avoid coupling." (slide 219) and "Only the tiny subset needed for local use is replicated." (slide 264) (CppCon 2016 slides 219–272; vol. I §3.5.6 heading; summary access). Via the catalogue-moves register, CM-55 (A: the author's assertion, with an example). Supports the mechanism, the small-piece condition and the alias |
| The typical case is a small unit needing a tiny piece that lives in a larger or higher unit | The register's summary of Lakos's example, a leap-year test (CM-55, Before; A). A summary, not a quotation. Supports the entanglement and the example's shape |
| The copy competes with reuse by dependency, and a little of it may be best | Lakos: "A little redundancy may be best!" (slide 270); the competitor is reuse by dependency (slide 256, the register's reading). Via the register, CM-55 (A). Supports the forces and the unlinked `inverse-of` row. The register infers that an entry must bound the piece and say what happens when it changes, which the slides do not |
| Using any part of a unit of release may bring all of it, and everything it depends on | Lakos: "we must assume that any use of a UOR could well result in incorporating all of it — and everything it depends on — into our final executable program.", and "Every physical aggregate should be treated atomically for design purposes." (vol. I §2.2.4, which the register read in full; CppCon 2016 slide 541; a UOR is a unit of release). Via the catalogue-forces register, CF-53 (A). Supports the opening claim that depending on the holder gives the unit everything that dependency brings, and the first signal. The same author as the mechanism's source, so not independent corroboration |
| **Recorded, not adopted:** a part that needs a remote test environment, as a signal | Richardson's fast-deployment-pipeline force: "Ideally, it should build, test and deploy a service within 15 minutes.", and "If a subdomain requires a remote test environment then ideally it should be packaged as a separate component." (force page; full access). Via the catalogue-forces register, CF-53 (A), which proposes the case as a signal here. The remedy packages a part separately and copies nothing, and its case has no small piece, so the route does not hold for it and it supports no field. A split made for pipeline time alone has no vocabulary key (the register's CF-U3) |
| Some duplication can be preferable to a loop of uses | Parnas: "some duplication of effort seems preferable to a system in which nothing runs unless everything" runs; the quotation ends where the register's does (ICSE 1978 edition, III.D and Discussion 5; full access, damaged OCR). Via the catalogue-forces register, CF-09 (A: a worked example). Supports, in general form, the Forces and the `yes` branch: by the register's account the sentence weighs duplication against a loop in the uses relation. It names no small piece and no condition, so the route's conditions stay this entry's own. It is a second author for the trade-off Lakos states, and like his an assertion. The sentence's other half, what a loop costs, is cited in [slicing into levels](entry-slice-into-levels.md) through the register's CF-50, whose disposition left this half here. One sentence is thus cited in two entries, a visible trade-off against citing a general sentence once |
| **Recorded, not adopted:** shared domain or infrastructure code as the fact that chooses | *The Hard Parts*' shared-code integrator (ch. 7; full), which the catalogue-forces register's CF-09 proposes as the discriminator between this entry and unifying. As the record quotes it, the source names no small piece, no boundary that a dependency obstructs and no copy, so none of the route's clauses is shown and it supports no field here. [Unify variants into a general unit](entry-unify-variants-into-a-general-unit.md) records why the label does not replace the shared deciding condition. The same book's chapter 8 reuse patterns, code replication among them, are the register's hand-off to `catalogue-evolution` (§8.2) |
| The copy weighed against the dependency (the Forces): what the smell catalogues say of duplication between separately released services. **Recorded:** no clause of the route is shown, a rule never to share disagrees in part with the shared deciding condition, and studies of code clones are adjacent evidence credited to no field | **Copies between services.** Taibi, Lenarduzzi & Pahl's first remedy for a library shared between microservices is to accept the redundancy. Tighilt et al. hold that runtime assets should not be shared, even at the cost of repetition. The service-based anti-pattern repository says that microservices consciously allow duplication up to a certain degree, because it reduces coupling and dependencies (the register does not say which of two of the repository's entries holds the sentence). Via the catalogue-smells register, CS-08 and CS-07 (M for the first two, by the register's grading; A for the repository). Each is consistent with the Forces, in which the user can be built, checked and released without the provider, in general form, and no more. None names a small piece, a boundary that the dependency obstructs, or whether a change must reach both holders, so none shows a clause of the route, and none is cited for the move. **Cited here, a visible trade-off.** [Inlining a wrong abstraction into its callers](entry-inline-a-wrong-abstraction-into-its-callers.md) also ends with copies, and the three sentences show no clause of its route either. They are cited once, in the entry in which the catalogue-forces register's CF-09 disposition placed Parnas's sentence on duplication. **A disagreement in part, recorded.** Tighilt et al.'s rule has no condition. Read as a rule never to share, it disagrees in part with the shared deciding condition, which keeps one holder where a recorded or stated change must reach two of them. The condition is kept: the rule has no case. [Unify variants into a general unit](entry-unify-variants-into-a-general-unit.md) records the anti-pattern beside its `no` branch. **Studies of code clones, as adjacent evidence.** The register proposes two for this entry: Kapser & Godfrey 2008, in which one author judged as many as 71% of sampled clones in two C systems good for maintainability, and Rahman, Bird & Devanbu 2012, in which the great majority of bugs were not significantly associated with clones (four open-source projects; the abstract and the conclusion read). Via the catalogue-smells register, CS-07 (M). The register says that neither study measures this move, and that is so. They are of copies that exist, sorted by none of the facts that the route asks, and they say nothing of a copy that is made to cut a dependency. They are credited to no field. A third study, Wagner et al. 2016, found faults in 17% of clones that had already changed inconsistently, with no control for size. The nearest field is the first of the Costs and failure modes, a change to the original that no one carries to the copy. The record does not say what the faults were, so the finding is recorded beside that cost and graded against no field. The route, the preconditions, the Forces and the costs are unchanged. The sources' sentences are in the evidence register's dispositions for CS-07 and CS-08 |
| Redundancy is one of Lakos's techniques for cyclic physical dependencies | The combined decomposition-moves survey's row C15 lists it among the levelization techniques, from the book's table of contents with descriptions from secondary notes (DM §8.2 C15, via DM-A row 15; A). Supports the `yes` branch only |
| One shared holder pays only when a change reaches the shared part | The SEI report: the benefit holds only "if the modification under consideration affects the common service." (§6.2.2; full access). Via the register, CM-04 (A). Supports the no-shared-change precondition by negation |
| The two moves turn on a condition each source states only on its own side | The register's inference (§4, "Duals across catalogues"). The shared deciding condition in the contraindications, its middle case and its wording in both entries are our synthesis |
| The obstruction, nothing-else, no-shared-change, agreement, published-interface and authority conditions; the transition, stopping states and obligations; the costs | New synthesis. The reunification trigger follows `inline-a-wrong-abstraction-into-its-callers`, which tolerates copies under a recorded trigger; the lost transitive reach applies the caller-dependency count of review `dependency-shape-merges-k215` |
| The routing answer, boundary effect, near miss, the overlaps with demotion and inversion, and the recovery through hiding | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Distinctions.** [Inline a wrong abstraction into its
callers](entry-inline-a-wrong-abstraction-into-its-callers.md) agrees that a
copy can cost less than coupling, and also records a reunification trigger.
Its predicate as written needs a shared abstraction whose options piled up as
its named callers' needs diverged, and it inlines into every caller and
deletes the abstraction; this move copies one small piece into one user,
leaves the provider as it is, and is driven by a dependency that obstructs a
boundary. Lakos's leap-year case has no options and no divergence, so it
fails that predicate. Where a flagged abstraction is the piece a user needs,
both can apply, inlining for its callers' options and this move for the
user's dependency. [Move a responsibility to break a
cycle](entry-move-responsibility-to-break-a-cycle.md) leaves each moved
responsibility with one owner in one location, and requires a cycle; a copy
leaves two holders and needs no cycle, which is why it is not a fourth
technique there. [Unify variants into a general
unit](entry-unify-variants-into-a-general-unit.md) is the dual in outcome:
it gives a shared fragment one holder for the variants a change must reach
together, and this move gives the user its own copy where no change must
reach that copy and the provider's original together.

**What each source preserves.** The register records no invariant for
Lakos's techniques (CM-55's invariant is empty). The SEI report states where a
change lands, not what is preserved. This entry's preservation conditions,
the user's observable behaviour and, where results meet, the agreement
between copy and original, are its own (catalogue-moves register §8.1).
Parnas's sentence, cited through the catalogue-forces register's CF-09,
states a preference and preserves nothing. The catalogue-smells register's
records for CS-07 and CS-08 describe smells and their remedies, with studies
of code clones, and state no preserved property.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-55, CM-04 (the SEI report's
condition, and Redundancy as the dual in outcome), §1 (access and licences),
§4 (inverse pairs and the duals across catalogues), §8.1 and §9; and the
repository survey `docs/research/decomposition-moves.md` §8.2 row C15. Access
was summary for Lakos's CppCon 2016 slides and vol. I contents, through the
register, and full for the SEI report. The quotations are the register's,
which it checked against its saved source texts. The slides permit
adaptation with attribution; the book and the SEI report are summarise-only;
nothing here adapts their wording. The register leaves the transition, the
invariant and the copy's change coupling empty.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-53
and §1 (access and licences). Its access was full for Lakos's vol. I §2.2.4
and for Richardson's force page. The quotations are the register's, which it
checked against its saved source texts. Both are summarise-only, and nothing
here adapts their wording. The register files CF-53 under `dependency-tangle`,
this entry's route, with `joint-verification` as a secondary kind, which is
not added. Martin's Common Reuse Principle and *The Hard Parts*' shared code
and versioning are listed in CF-53's record without a quotation and support
no field here. The register quotes the first in its CF-41 record and the
second in its CF-09 record, which also carries Parnas's sentence on
duplication for this entry; those records are disposed by their own slices.
CF-41's slice cited Martin's sentence once, as general-form support with no
stated case, in
[giving each client group its own interface](entry-give-each-client-group-its-own-interface.md);
it is not cited here, and the opening claim rests on Lakos.
Criteria judge a dependency and preserve nothing.

A second catalogue-forces merge used CF-09 and §1 and §8.2, as that record's
slice. Access was full for Parnas's 1979 paper in its ICSE 1978 edition,
whose text is damaged OCR, and for *The Hard Parts* chapter 7. The quotation
is the register's. Both sources are summarise-only, and nothing here adapts
their wording. Parnas's sentence gave no alias. *The Hard Parts*' shared code
is recorded as supporting no field here; its versioning is the register's
paraphrase and is not quoted. CF-41's record was still its own slice's to
dispose when this merge was made; the paragraph above says how it was.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-07
and CS-08, with its §1 and §4.4. That register's §1 and §9 give each source's
access; it read Rahman, Bird & Devanbu 2012 by its abstract and conclusion.
The new row adapts no wording and quotes nothing; the sources' sentences are
in the evidence register's dispositions for CS-07 and CS-08. No alias. The
register files both candidates under `shared-decision`, which is not this
entry's route, and no route is added.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The source's example remains source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned
admission session `variation-duplicate-to-cut-a-dependency-k231`; of
revision 2: the integration session
`variation-duplicate-to-cut-a-dependency-k237`; each acting under the
repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Independence: **self-admitted** — each
revision's author and admitter are one session, so admission supplies no
independent support; revision 2 applies the findings of an independent
review. Rationale: the full entry was read against the entry form.
`dependency-tangle` answers `either`, because the move cuts the user's
dependency whether or not it lies on a cycle. The overlaps with demotion on
the `yes` branch and with inversion hold only where the other entry's own
predicate also holds, which this entry's route does not establish, and are
stated with their choosing facts; hiding, whose predicate needs two
encoding units, is the recovery once a copy exists. The shared deciding
condition is read over the actual holders pair by pair. The cycle falsifier
is confined to a path from the user to the provider. The Boundary effect divides the piece between two holders,
and the typed regroup alternative is present. The `transition` field is
triggered by consumers that reach the provider through the user;
`checkability` by the claim that the user can be checked without the
provider, which names the agreement as joint. The invoicing near miss tests
the no-shared-change (quality) condition. That is a different fact from the
contrast, which tests the nothing-else (well-formedness) condition. The
evidence register holds the record. Revision 3's author and admitter is the
maintenance session `merge-hides-nothing-k577`, a child of
`merge-inverse-whole-predicate-k242`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf;
it remains self-admitted.

**Revision record.** Substantive revision 3, by `merge-hides-nothing-k577`
under `merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material:
the typed regroup row to merging said that where the user and the provider
change and release together the boundary the dependency obstructs is not
needed. It now names changing and releasing together as the facts that nominate
the merge for comparison, hands the choice to that entry's whole predicate, and
says that those facts do not show that the reason for the boundary no longer
holds. The Boundary effect's owed regroup, the contraindications, routes,
preconditions, near miss and other relations were read and left, and no
quotation was added. Revision 2 had no recorded application, so no exposure is
carried. Substantive revision 2. Revision 1 was the first
admitted text. Revision 2, by `variation-duplicate-to-cut-a-dependency-k237`
integrating review `variation-duplicate-to-cut-a-dependency-k236`: revision
1 claimed that demotion's predicate is met wherever this entry's `yes`
branch holds, and that inversion's is met wherever a replacement scenario
exists; each overlap now holds only where the other entry's owner,
structure and authority conditions also hold, and the contraindications,
Relations rows and admission record agree. The shared deciding condition,
which spoke of a change reaching every holder, is now read over the actual
holders pair by pair, so that a subgroup sharing a change keeps one holder.
The falsifier on a cycle through the user, which rejected a successful
application beside an unrelated retained cycle, is confined to a path from
the user to the provider. The mechanism, route, routing answer,
preconditions, near miss, contrast, aliases and Relations targets are
unchanged. An editorial change by `forces-dependency-shape-k267` merged the
catalogue-forces register's CF-53 as evidence for the opening claim and the
first signal, and recorded Richardson's remote-test-environment case as not
adopted as a signal. No alias, relation or route was added. No claim changed.
An editorial change by `forces-placement-and-cohesion-k269` merged Parnas's
strand of the catalogue-forces register's CF-09 as evidence, in general form,
for the Forces and the `yes` branch, and recorded *The Hard Parts*' shared
code as supporting no field and its domain-or-infrastructure label as not
adopted. No alias, relation or route was added. No claim changed. An
editorial change by `forces-client-interfaces-k271` records where Martin's
Common Reuse sentence, from the catalogue-forces register's CF-41, is cited:
in the entry admitted for that candidate, and not here. No evidence row,
alias, relation or route was added. No claim changed. An editorial change by
`smells-duplication-and-shared-code-k328` recorded, from the catalogue-smells
register's CS-08 and CS-07, three sentences on copies between separately
released services as consistent with the Forces in general form, a rule
never to share as a disagreement in part with the shared deciding condition,
and studies of code clones as adjacent evidence credited to no field. No
clause of the route is shown by any of them. No alias, relation or route was
added. No claim changed.
Consumers identify this text by its enclosing VCS commit or export digest.

**Agent premise.** Lakos's premise is that a physical dependency costs build
time, the ability to test a unit alone and a reader's grasp of everything the
unit drags in; those are properties of the code and do not change with who
writes it. The duplication's cost rests on a human premise too: that someone
changing the original will not know the copy exists. An agent writes a copy
cheaply, and the survey records the hypothesis that agents copy the patterns
they find (DM-A §5.6 and §5.8, via
[inline a wrong abstraction](entry-inline-a-wrong-abstraction-into-its-callers.md)),
so an accepted copy may become the template for more. The recorded origin,
agreement check and trigger make the copy visible to an agent that did not
make it. Whether cheap copying or copied patterns dominate is a hypothesis
for the trials. Whether a change must reach both holders is a fact of the
design, and does not change with who edits it.

## Examples

**Invented positive case.** In the configuration validator above, the
leap-year test is four lines of the Gregorian rule. The validator uses
nothing else of the date-and-time library, and no change scenario touches the
rule. But the device reads the dates the validator accepted with the library,
so the two results meet. The designer writes the test in the validator,
stating that it follows the proleptic Gregorian rule for the years the
configuration format allows, and records its origin in the library. The
validator's date checks move to it, with every configuration in the test
suite giving the same verdict before and after. An agreement check runs the
copy and the library's test over those years, the century years included,
and becomes the trigger. The validator's declaration of the library goes, its
build no longer fetches the time-zone database, and it is released on its own.

**Invented contrast.** A report formatter needs a leap-year test that lives
in the same date-and-time library. But it also formats dates throughout with
the library's calendar types and its locale tables. Unlike the near miss, no
change to the rule is in view; the fact that fails is the nothing-else
condition. Copying the test leaves every other use in place, so the
dependency, and the boundary it obstructs, stay as they were. Leave the
dependency, or treat the formatter's wider use of the library as its own
concern.
