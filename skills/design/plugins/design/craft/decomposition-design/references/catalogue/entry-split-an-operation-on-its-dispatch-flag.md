---
id: split-an-operation-on-its-dispatch-flag
substantive-revision: 4
title: Split an operation on its dispatch flag into one operation per behaviour (remove flag argument, split operation)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [remove flag argument, replace parameter with explicit methods, split operation]
conditional: [transition, requirement, checkability]
---

# Split an operation on its dispatch flag

Adapted from candidate CM-11 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository). The register
read Stocker & Zimmermann's *Interface Refactoring Catalog* (IRC) in full,
Fowler's *Refactoring* cards, chapter 3 excerpt and FlagArgument bliki entry,
Ambler & Sadalage's *Refactoring Databases* through its intents, and Beck's
draft list by name. IRC is CC BY-ND and the books are summarise-only, so this
entry quotes only the register's quotations and adapts no wording. The cases
below are invented. They are not executions or results. Selection comes
first: read the route, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules that this entry answers to.

An operation takes a parameter, a flag, a mode or an enumerated selector,
whose value chooses which of several behaviours a call performs, and the
operation branches on it. Each caller already knows which behaviour it wants
and writes it at its call as a literal or a constant. The choice is made
twice: once by the caller in the value it writes, and again by the operation
when it reads the value. Both must know what each value means. Fowler: "If a
parameter is used as a flag to dispatch different behavior, use Remove Flag
Argument (314)." (ch. 3, via the register, CM-11). The move gives each
behaviour an operation of its own, named for what it does, with a contract
that names no parameter. Each caller calls the operation it wants and passes
nothing to choose it. IRC states the result: "No provider-side dispatching or
branching logic is required anymore." (via the register, CM-11). The new
operations stay with the operation's owner, and a part the behaviours share
stays in one place inside it.

The inverse merges operations behind a parameter: IRC's Merge Operations,
where "An API endpoint contains two operations with similar, possibly
overlapping responsibilities.", and Fowler's Parameterize Function, where
"Several methods do similar things but with different values contained in the
method body." (both via the register, CM-11). The Relations say where each
applies. Neither is this entry's move.

## Selection

**Entanglement.** An invented document-conversion library offers
`export(document, as_pdf)`. Its body branches on `as_pdf`: true lays the
document out into pages and embeds its fonts, false writes flowing HTML.
Every caller passes a literal: the print service passes true and the web
preview passes false. A fix to page breaks was made in `export` and was
checked against the preview's HTML output as well, because both behaviours
run through the one operation. When an e-book format was requested, the
boolean had to become a three-valued mode, and every caller's call changed
with it.

### Route: shared-decision

**Choose when:** A named operation takes a parameter whose value selects
which of two or more behaviours a call performs, and the operation branches
on that value; at least one named caller fixes the value at its call, as a
literal or a constant, rather than computing it from its input or from state
it reads, and no value the operation acts on carries the choice; each
behaviour can be stated as an operation of its own, whose contract names no
parameter and meets what the operation promised for that value; and a named
cost follows from the one operation: a recorded or stated change that altered
or added one behaviour and either had to be made or checked in the operation
every caller uses, or reached every caller's call because the parameter's
values changed with it. Check [the preconditions](#conditions), especially the
at-the-call and selects-a-behaviour conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The parameter that dispatches behaviour and its removal by one
operation per behaviour are Fowler's (Remove Flag Argument, alias Replace
Parameter with Explicit Methods) and Ambler & Sadalage's (Replace Parameter
with Explicit Methods). The operation that acquired several responsibilities,
and its split so that no provider-side dispatch remains, are Stocker &
Zimmermann's Split Operation. All come via the catalogue-moves register
(CM-11). The at-the-call condition is our synthesis from IRC's stated
downside, that a client "has to decide which operation to call"; the contract
and named-cost clauses are our synthesis.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The affected parties are the callers, which
each encode their choice as a value, and the operation, which decodes it.
Before the move the operation is the runtime owner of the dispatch, and every
caller consults it on every call. After the move the choice is bound where
the caller names an operation, and nothing is consulted at run time to make
it. The new operations run where the one operation ran. Callers that reached
it within their bounds reach them the same way, one exchange per call, as
IRC notes: "The amount of request-response message exchanges usually stays
the same, though." (via the register, CM-11). Callers that carried their own
copy of it, built or deployed with them, carry copies of the new operations.
The move neither needs nor removes a runtime owner, so no supported
implication ties it to either answer. The answer does not tell this move
from [splitting by reason for change](entry-split-by-reason-for-change.md) or
[replacing type dispatch with variant
units](entry-replace-type-dispatch-with-variant-units.md), which also answer
`either`; the contraindications state the facts that choose.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none, stated by the parties before and after. Before,
the operation's owner holds every behaviour and the dispatch, and each
caller holds its choice, written as a value. After, the owner holds every
behaviour as an operation of its own, and any part they share, and each
caller holds its choice, written as the operation it calls. The dispatch and
the parameter's encoding are gone from every moved caller, and, where the
kept operation is not their implementation, from the owner's offered
operations. No responsibility leaves the party that held it, so the
current-unit regroup counter-move is not owed. Placing the new operations in
different units is a further move, with a boundary effect of its own
([split by reason for change](entry-split-by-reason-for-change.md), where
its predicate holds).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: calls pass a literal or a constant for a parameter that
  the operation's body only branches on.
- `shared-decision`: a change to one mode's behaviour is reviewed or tested
  against callers that use another mode, because both run through one
  operation.
- `shared-decision`: adding a mode changed the parameter's type or values,
  and every caller's call with it, as when a boolean becomes a three-valued
  mode.
- `shared-decision`: an operation has taken on responsibilities as
  capabilities were added, each selected by a request field. IRC's
  before-condition: "Some operations acquire multiple responsibilities
  because new capabilities are added to the API." (via the register, CM-11).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The parameter's values select among named behaviours, and the operation's body branches on it | Well-formedness | List each value with the behaviour it selects and the branches it reaches. A parameter that enters a computation, such as a rate, a count or a name, selects no behaviour; see the contraindications |
| At least one named caller fixes the value at its call, as a literal or a constant, and no value the operation acts on carries it | Well-formedness | Record where each caller's value comes from: fixed at the call, forwarded from its own parameter, or computed from its input or from state. A caller that computes it would have to choose the operation itself after the split. IRC: "As a downside, the client implementation might become more complex because it has to decide which operation to call." (via the register, CM-11). That caller keeps the parameterised form (see the Transition field). A caller that forwards its own parameter fixes nothing until its own callers do, so the split runs from the callers that fix the value inward |
| Each behaviour can be stated as an operation whose contract names no parameter and meets the operation's promise for that value, including its errors | Well-formedness | Write each operation's contract as the operation's contract with the value fixed. A behaviour that cannot be stated apart from another value's state or steps is not yet separable; keep the parameter for it |
| Each moved caller's behaviour is preserved, including the outcome for a value that selects no behaviour | Preservation | Replay each caller's calls before and after it moves. A value that selected no behaviour, giving an error or a default, is an outcome no moved caller can request any more; it stays with the parameterised form while that form is offered |
| A named cost follows from the one operation: a recorded or stated change that altered or added one behaviour and either had to be made or checked in the operation every caller uses, or reached every caller's call because the parameter's values changed with it | Quality | Cite the changes or the scenarios, and name the behaviour each altered or added. IRC's before-condition is responsibilities acquired as capabilities are added; the costs are our synthesis. A change that alters or adds no behaviour meets neither arm, even where it reaches every call, as when the values are only respelled; see the contraindications. Without a named cost, the extra operations are surface that buys nothing |
| The operation's owner accepts the new operations; where the operation, or any value of its parameter, is published and is to stop being offered, see the [requirement change](#requirement-change) | Authority | Name the owner and record the decision. Consumers outside the change keep what the Transition field keeps for them |

**Contraindications and alternatives.**

- **A value the caller computes.** If callers compute the value from their
  input or from state, the split moves the dispatch into each of them, the
  downside IRC states. Keep the parameter for them. Where the choice must
  change without editing its callers, because another party makes it on its
  own schedule, [separate the policy from the
  mechanism](entry-separate-policy-from-mechanism.md) where that entry's
  predicate holds, including its consultation-bound and arbitration
  conditions.
- **A variant carried by a value.** If a value the operation acts on carries
  the variant, chosen where the value is made and tested at two or more
  sites, [replace the type dispatch with variant
  units](entry-replace-type-dispatch-with-variant-units.md) where that
  entry's predicate holds. The two exclude each other: that entry requires a
  value that carries the variant to every site, and this one a caller that
  fixes the choice at its call with no value carrying it.
- **Changes that cut across the values.** Where replayed changes land on one
  concern in every value's behaviour, such as a layout rule every mode
  applies, the line to split along is the reason for change, not the
  parameter: [split by reason for change](entry-split-by-reason-for-change.md)
  where its predicate holds. Where changes land on one value's behaviour, and
  those behaviours are shown to change for distinct reasons and
  independently, that entry's predicate holds as well, with the operation as
  its unit, and the two overlap. They differ in what they leave: that
  entry's result is parts that each hold one reason's decisions, and says
  nothing about the callers' parameter; this entry's result is callers that
  name the behaviour by the operation they call and pass no parameter, and it
  applies without observed divergence where a change that altered or added
  one behaviour reached every caller. The choosing fact is where the replayed
  changes land: on one value's behaviour, this entry; on one reason's
  decisions across the values, that entry.
- **Diverged callers of a shared abstraction.** [Inline the wrong abstraction
  into its callers](entry-inline-a-wrong-abstraction-into-its-callers.md)
  where that entry's whole predicate holds: a small number of named callers,
  each using a different subset of options added as their needs diverged, no
  decision common to their changes, and copies small enough to tolerate.
  Where it holds, this entry's predicate can hold too, and the two differ in
  who holds each behaviour afterwards: here the operation's owner keeps every
  behaviour and the part they share; there each caller's owner holds a copy
  and the reunification trigger. Choose by the obligations the owners
  accept. Where the behaviours share a part that a change must reach in all
  of them, that entry's no-common-decision condition fails and only this
  entry applies, with the part kept in one place.
- **Callers that need varied response content.** If the parameter's values
  choose which elements a response holds, and callers need many and varied
  selections rather than a few fixed ones, one operation per selection
  multiplies operations. Letting each caller name the elements it wants is
  [letting the caller name the response
  content](entry-let-the-caller-name-the-response-content.md), where that
  entry's predicate holds, including a caller that follows up the response.
  Where callers' selections have settled into a few stable shapes, each fixed
  at the call, this entry splits them, as that entry's recovery names.
- **Values, not behaviours.** If the parameter is a value the body computes
  with, it selects no behaviour, and a split would copy the body once per
  value. That is where the inverse starts (Fowler's Parameterize Function),
  not this entry. Where changes only respell the values, holding the values
  behind names the owner keeps is [hiding a changeable
  decision](entry-hide-a-changeable-decision.md)'s case where that entry's
  predicate holds, and the operation stays whole.
- **A decision several units encode.** A change that alters an existing
  behaviour can vary a decision that behaviour implements, such as a page
  layout the paged branch writes and the print caller interprets. Where that
  decision is encoded in two or more units and the rest of [hiding a
  changeable decision](entry-hide-a-changeable-decision.md)'s predicate
  holds for it (the changes vary that decision, not the operations clients
  need, and those operations can be stated without naming it), hiding
  applies to that decision beside this entry. The two do not exclude each
  other: hiding gives the decision one owner, and this entry removes the
  parameter's encoding from the callers. The choosing fact is what the
  replayed change reached: edits in every unit that encodes the decision,
  hiding; a check of another value's callers through the one operation, this
  entry; both, both moves, each discharging its own cost.
- **An effect callers cannot avoid.** If every call performs an effect some
  callers do not need, whatever they pass, no parameter selects it:
  [decompose the compound operation](entry-decompose-a-compound-operation.md)
  where that entry's predicate holds. One operation can have both a flag and
  such an effect, and each entry applies to its own part.
- **Behaviours that share most of their body.** Fowler notes that a split
  can be messy "without significant duplication between the two." (bliki
  FlagArgument, via the register, CM-11). Keep the shared part in one place
  inside the owner: a helper the new operations call, or the flagged
  operation itself, kept as their implementation and no longer offered to
  callers, Fowler's "one option is to retain the method with the flag
  argument, but keep it hidden." (via the register, CM-11). The dispatch
  then stays inside the owner, where no caller knows it. IRC's result, no
  provider-side dispatch, holds only where the body splits cleanly; the
  Evidence records the difference.

**Near miss.** An invented report service offers `render(report, format)`,
with the formats PDF, CSV and HTML. It looks like the entanglement: one
operation branching on a mode, three behaviours, each statable as an
operation of its own, and a named cost: a fix to CSV quoting was checked
against the PDF and HTML output too, because all three run through `render`.
But every caller takes the format from its input: the web handler reads it
from the request, and the scheduled mailer reads it from each subscriber's
setting. No caller fixes the value at its call. After a split, each caller
would need the three-way branch itself, which is IRC's stated downside. The
distinguishing fact is the at-the-call condition, the only clause of the
route's predicate that fails. Keep the parameter.

**Forces.** Each new operation has a contract that names no parameter, and
each call says which behaviour it runs. By our reading, a change confined to
one behaviour's own part is made in its operation and checked against that
operation's callers only, while a change to the part the behaviours share is
still checked through every operation that uses it (the Verification benefit
field). A new behaviour is a new operation that changes no existing call. The costs the sources name are the client that must choose the
operation (IRC), the duplication a messy split of the body can bring (Fowler)
and, for a published operation, the backward-compatible route (IRC's router
and lifecycle guarantees). By our reading the costs also include more
operations to document and keep, a shared part to keep in one place, and two
forms to keep consistent while the flagged operation is still offered.

## Application

1. The designer lists the parameter's values, the behaviour each selects,
   and each caller with where its value comes from: fixed at the call,
   forwarded from its own parameter, or computed. The designer names the
   change or scenario that shows the cost, or stops.
2. For each value that a caller fixes, the designer writes the new
   operation's contract, the operation's contract with that value fixed,
   including its errors, and names the operation for what it does.
3. The part the behaviours share stays in one place inside the owner: a
   helper the new operations call, or the flagged operation kept as the
   implementation they call with their value fixed.
4. The designer adds the new operations beside the flagged one and replays
   each value's behaviour through its new operation against the flagged
   operation with that value.
5. Callers that fix the value move one at a time, each to the operation its
   value selected, with its calls replayed before and after the move. A
   caller that forwards its own parameter moves after its own callers have.
6. Callers that compute the value keep the flagged operation. It either
   dispatches to the new operations, which at the API scale is IRC's
   content-based router for old requests, or stays the implementation they
   call. Where the flagged operation is to stop being offered, the
   requirement record below is due before it goes.
7. The designer checks that no moved caller passes the parameter, and that
   the flagged operation, where it is kept, either only dispatches to the new
   operations or is the implementation they call, not a third holder of any
   behaviour.

**Transition (conditional field).** The flagged operation is published, or
has callers outside the change. The new operations are added beside it. Each
caller moves when its owner accepts, and the flagged operation keeps its
promise for the rest, by dispatching to the new operations or by staying the
implementation they call. The supported stopping states are two. In the
first, the flagged operation stays offered beside the new ones, for callers
that compute the value and callers that have not moved. In the second, the
flagged operation is withdrawn on its owner's recorded decision, whoever has
moved and whether or not a known consumer remains; IRC deprecates or removes
the flag according to the lifecycle guarantees given to clients (the
register's summary, CM-11), and withdrawal is the requirement branch below.
A new operation that is published stands as a published operation from then
on, and retiring or merging it is the same branch.
The kept operation keeps its promise for every value of its published
domain. A behaviour added during the migration gets its own operation. It
gets a branch in the kept operation only where that operation's published
domain already admits a new value, such as an open set of named modes, or
where the owner authorises widening the domain as a compatible extension that
leaves every existing value's behaviour and every existing call unchanged; a
boolean, whose two values exhaust it, admits neither without that decision.
Otherwise the new behaviour is offered through its new operation only, and a
caller of the kept operation reaches it by moving. At
the API scale, requests already issued with the parameter, such as queued
messages, reach the kept operation until they are drained. The temporary
owner of the migration is the operation's owner.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops
the provider offering a published element: the flagged operation, a value of
its parameter that it no longer accepts, or, on recovery, a new operation that
was published. It is mandatory even when every known consumer
of that element is inside the change or none is known, since the promise was
published whoever currently uses it. Where nothing published is withdrawn,
so that the flagged operation stays offered with every value and no
published new operation is retired or merged, or where the withdrawn element
was never published and every caller is inside the change, record that
finding instead and leave the rest empty. The flagged operation staying
offered retains that operation only; it does not retain a published new
operation, which the recovery below can withdraw while the flagged operation
is still offered. Keep the record with the campaign's requirement record, apart
from the decomposition work, so that withdrawing an element does not pass for
a simplification.

- **Current promise:** the flagged operation, its parameter's values and the
  behaviour each selects; on recovery, each published new operation and its
  contract.
- **Proposed revision:** the new operations, with the flagged operation, or
  each value no longer accepted, named as dropped; on recovery, each new
  operation withdrawn or merged, named as dropped.
- **Classification:** whether each dropped element is a required user
  outcome, an external compatibility constraint, an incidental choice or a
  proposed revision, and the evidence. Any still-published operation or value
  needs its contract owner's decision, even if labelled incidental. Only an
  evidenced never-published incidental choice, or an authorised revision,
  lets this branch proceed. An owed never-published outcome still needs its
  accounting and its owner's approval for a drop.
- **Affected consumers:** each known consumer of the flagged operation, of a
  dropped value or of a withdrawn new operation, including those that compute
  the value; or the finding that none is known, which does not retract the
  promise.
- **Authorising owner:** the party who owns the published operation, and the
  recorded decision. The branch stays a proposal until that decision exists.
- **Alternatives that keep the promise:** keep the flagged operation offered,
  dispatching to the new operations or implementing them; or leave the design
  as it is. Keeping it as a hidden implementation, Fowler's option, keeps
  nothing a consumer can call. Register these as alternatives before the
  revision is chosen.

## Result

**Contracts.** Each new operation performs one behaviour the parameter
selected, under a contract that names no parameter and meets the operation's
promise for that value. Moved callers call the operation they want and pass
no parameter to choose it. The owner holds the part the behaviours share in
one place. Where the flagged operation is kept, it keeps its promise for every
value of its published domain, by dispatching to the new operations or by
being the implementation they call. A new behaviour is a new operation, and
no existing call changes for it; the kept operation offers it only where the
Transition field's domain condition holds.

**Preserved obligations.** Preserve each moved caller's behaviour, the
flagged operation's promise while it is offered, and the outcome for a value
that selects no behaviour while any offered form accepts such a value. An
element the provider stops offering is not preserved; it is dropped, as
below.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Choose the behaviour of each call | Retained by each caller, now written as the operation it calls instead of a value | Each moved caller's calls replayed before and after its move |
| Know the parameter's values and what each selects | Removed from each moved caller; retained by the owner and by the callers of the flagged operation while it is offered | No moved caller passes or reads the parameter |
| Dispatch on the value | Removed from the offered new operations; retained inside the owner where the flagged operation is their implementation, or in the kept operation's dispatch to them | The new operations' bodies and the kept operation's, read against each other |
| Perform each value's behaviour | Moved into its own operation, or kept in the implementation that operation calls | Each new operation's results and errors against the flagged operation's with its value, on the same inputs |
| Hold the part the behaviours share in one place | Retained by the owner, as a helper or as the kept implementation | One site for the shared part; a fix to it replayed through every new operation |
| Keep each new operation consistent with the flagged operation's promise for its value | Introduced for the owner while both are offered | Both forms compared on the same inputs |
| Offer the flagged operation, each value of its parameter and each published new operation | Assessed per element. While offered, retained by the owner. An element the owner stops offering is dropped at the change that stops offering it, on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains. Where the element was never published and every caller is inside the change, it is removed with those calls | The consumer inventory; the requirement record for each dropped element, dated no later than the change that drops it |

**Costs and failure modes.** More operations to document and keep; a caller
that computes the value and must now choose the operation itself (IRC); a
body that does not split without duplication (Fowler); a split along the
values where changes land across them; a new operation whose result differs
from the flagged operation's on some input; two forms to keep consistent
while both are offered; and, on withdrawal, consumers that relied on the
parameter.

**Verification benefit (conditional field).** The claimed narrowing is
qualitative and holds for one kind of change. The local property is one new
operation's contract, the flagged operation's promise with that value fixed,
checked against that operation and its callers. A change confined to that
behaviour's own part, code no other new operation reaches, needs no check of
another behaviour's callers, because no other operation runs it. The part the
behaviours share is outside that boundary: a helper, the hidden flagged
implementation or a kept dispatcher that several new operations run is
checked through every operation that runs it, as it was before the move. The
composition assumptions are that the behaviours' own parts share no state or
code beyond the named shared part, which the Application's shared-part step
names, and that the kept operation's dispatch sends each value to its own
operation. The joint extent is the shared part, and its size relative to the
behaviours' own parts is the proxy for how much the move narrows; no counts
or savings have been measured for this invented case.

## Check and recovery

Check **preservation** by comparing each new operation's results and errors
with the flagged operation's, called with its value, on the same inputs, and
by replaying each moved caller's calls before and after its move. These are
proposed checks, not results.

Check **improvement** with one recorded change that alters or adds a
behaviour: does it now touch one operation and leave every other call
unchanged, and, where it is confined to that behaviour's own part, is it
checked against that operation's callers only? A change to the shared part
is checked through every operation that runs it, as the Verification benefit
field states, and fails nothing. Falsifiers include a moved
caller that branches to choose which new operation to call, which shows its
value was computed rather than fixed; a change confined to one behaviour's
own part that must still be checked against the callers of another, which
shows a part shared beyond the named one; a recorded change that lands
on every new operation, which shows the line was a reason for change rather
than the parameter; a new operation whose result differs from the flagged
operation's with its value; a copy of the shared part in each new
operation, where a later fix reaches one copy only; and a published flagged
operation, parameter value or new operation withdrawn with no requirement
record because no known consumer remains. A flagged operation kept
for callers that compute the value is a supported stopping state, not a
falsifier.

**Inverse/recovery.** Where the new operations were never published,
removing them before any caller moves restores the baseline. Where
they were published, removing or merging one withdraws a published operation,
which is the requirement branch above, whoever has moved and whether or not a
known consumer remains; moving callers back to the flagged operation keeps the
new ones offered and restores the baseline's use while that operation is
offered. Merging the new operations back into one is IRC's stated inverse: "Merge Operations is the
inverse refactoring." (via the register, CM-11). That is [merging units that
change together](entry-merge-units-that-change-together.md) where that
entry's whole predicate holds for the new operations, with the requirement
record for each published one withdrawn: one of its two-sided
tests met by a recorded observation or a stated scenario, the reason for the
split no longer holding, no consumer that depends on the operations staying
apart, and a merged operation that joins no larger coupled cluster. One
owner holding the operations does not settle its release, scaling and
ownership test, or any of the others. IRC warns that a merge can lose a
property that one of the operations had: "idempotence might get lost if a
replacing PUT and an updating PATCH are merged" (via the register, CM-11).
Operations that have come to differ only in a value in their bodies may or
may not meet merging's predicate. Where it is not shown to hold,
parameterising them by that value (Fowler's Parameterize Function) reverses
the split's structure without being merging's move, and is a named unlinked
inverse; where it holds, the merge row states the move.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No caller fixes the value at its call, or no named cost follows from the one operation |
| `alternative-to` | [Split by reason for change](entry-split-by-reason-for-change.md) | Replayed changes land on one concern across every value's behaviour, rather than on one value's behaviour, and that entry's predicate holds |
| `alternative-to` | [Replace type dispatch with variant units](entry-replace-type-dispatch-with-variant-units.md) | A value the operation acts on carries the variant, chosen where the value is made and tested at two or more sites, and that entry's predicate holds; the two predicates exclude each other |
| `alternative-to` | [Inline a wrong abstraction into its callers](entry-inline-a-wrong-abstraction-into-its-callers.md) | That entry's whole predicate holds (a small number of callers, options added as their needs diverged, no decision common to their changes, tolerable copies), and each caller's owner accepts holding its copy rather than the operation's owner keeping every behaviour |
| `alternative-to` | [Separate policy from mechanism](entry-separate-policy-from-mechanism.md) | The value must change without editing its callers, because another party chooses it on its own schedule, and that entry's predicate holds, including its consultation-bound and arbitration conditions |
| `alternative-to` | [Let the caller name the response content](entry-let-the-caller-name-the-response-content.md) | The parameter's values choose which elements a response holds, callers need many and varied selections rather than a few fixed ones, and that entry's predicate holds, including a caller that follows up the response |
| `inverse-of` | [Merge the new operations back into one](entry-merge-units-that-change-together.md) | That entry's whole predicate holds for the new operations (Stocker & Zimmermann's Merge Operations): at least one of its two-sided tests is met by a recorded observation or a stated scenario, the reason the operations were split no longer holds, no consumer depends on them staying apart, the merged operation joins no larger coupled cluster, and no isolation, trust, scaling or independent-ownership need keeps them apart. One owner holding the operations does not by itself meet any of these |
| `inverse-of` | Parameterise the operations by the value they differ in (named unlinked alternative; Fowler's Parameterize Function, alias Parameterize Method) | The new operations have come to differ only in a value in their bodies, and merging's whole predicate is not shown to hold for them; the reversal is structural only, and where merging's predicate holds, the row above states the move |

## Evidence

**Origin.** Adapted from the catalogue-moves register's CM-11: Stocker &
Zimmermann's Split Operation, Fowler's Remove Flag Argument and Ambler &
Sadalage's Replace Parameter with Explicit Methods, with Merge Operations and
Parameterize Function as the inverse direction. The routing predicate,
preconditions, near miss, cases, application steps, transition, obligations
and field structure are our synthesis. They are not quotations or claims
that the cited authors endorsed this entry. No source code, diagram or long
passage is reproduced.

| Claim | Support and limits |
|---|---|
| A parameter used as a flag to dispatch behaviour is removed by giving each behaviour an operation of its own | Fowler: "If a parameter is used as a flag to dispatch different behavior, use Remove Flag Argument (314)." (*Refactoring* 2nd ed., ch. 3, Long Parameter List; the publisher's excerpt), with Remove Flag Argument's former name "Replace Parameter with Explicit Methods" (cards; summary). Ambler & Sadalage's Replace Parameter with Explicit Methods (intent and diagram; summary). Beck's "Method with boolean param <-> 2 methods" (draft list; name only). Via the catalogue-moves register, CM-11 (A). Supports the entanglement, the signals, the mechanism and the aliases |
| An operation that acquired several responsibilities is split so that no provider-side dispatch remains | Stocker & Zimmermann, Split Operation: "Some operations acquire multiple responsibilities because new capabilities are added to the API." and "No provider-side dispatching or branching logic is required anymore." (IRC; full access). Via the register, CM-11 (A: the authors' assertion). Supports a signal, the mechanism and the Result |
| After the split, the client must choose which operation to call | IRC, Split Operation: "As a downside, the client implementation might become more complex because it has to decide which operation to call." Via the register, CM-11 (A). Supports the at-the-call precondition, which is our synthesis from it, the near miss and the computed-value contraindication |
| The number of exchanges usually stays the same | IRC, Split Operation: "The amount of request-response message exchanges usually stays the same, though." Via the register, CM-11 (A). Supports the routing rationale |
| A published flagged operation is migrated through a router, a forwarding original or a hidden flagged method | IRC, Split Operation: a content-based router forwards old requests, and the flag is deprecated or removed according to the lifecycle guarantees given to clients; IRC, Merge Operations: the original operations are kept, forwarding to the merged one (both the register's summaries). Fowler: "one option is to retain the method with the flag argument, but keep it hidden." (bliki FlagArgument). Via the register, CM-11 (A). Supports the Transition field, Application steps 3 and 6 and the shared-body contraindication |
| A split of the body can be messy without duplication | Fowler: splitting can be messy "without significant duplication between the two." (bliki FlagArgument). Via the register, CM-11 (A). Supports the shared-body contraindication, the shared-part obligation and the costs |
| The stated inverse is Merge Operations, and the paired names are Parameterize Function and Parameterize Methods | IRC: "Merge Operations is the inverse refactoring.", with Merge Operations' before-condition "An API endpoint contains two operations with similar, possibly overlapping responsibilities." and its trade-offs "idempotence might get lost if a replacing PUT and an updating PATCH are merged" and "Implementing this refactoring in a backward-compatible way is not trivial"; register §4 lists Split Operation and Merge Operations as "stated (IRC, both pages)". Fowler's Parameterize Function, alias "Parameterize Method": "Several methods do similar things but with different values contained in the method body." (1st-ed. summary). Ambler & Sadalage pair Parameterize Methods with Replace Parameter with Explicit Methods (intents). Beck: "All of the refactorings work bi-directionally" (§4). Via the register, CM-11 and §4 (A). Supports the two `inverse-of` rows and the recovery. By our reading, Parameterize Function starts from operations that differ in values, not in behaviours, so it reverses this split only where the split operations have come to differ in a value; the names give this entry no alias |
| Split Operation also undoes the wish list | IRC, Add Wish List: "Split Operation could be used to undo this refactoring" (via the register, CM-40 and §4; A). Supports the alternative to letting the caller name the response content, and that entry's `inverse-of` row, now linked here |
| Flags that determine the execution path, and what a merged operation costs to implement and to test (the route's first clause; the second signal) | Stocker & Zimmermann's smell index, by our reading under its Combinatorial explosion of input options, one of two of its smells that the record lists without assigning the sentence: "Boolean parameters or other flags that determine the execution path lead to a combinatorial explosion of possibilities." (IRC; full access). Our reading: it is consistent with the route's first clause, a parameter whose value selects a behaviour and on which the operation branches, and no more. It names no caller and no change, and its cost is that of several flags in combination, where this entry splits on one parameter. It is as consistent with the options clause of [inlining a wrong abstraction into its callers](entry-inline-a-wrong-abstraction-into-its-callers.md); it is cited once, here, in the entry that the register names; a visible trade-off. Of the inverse move, by our reading the Merge Operations that this entry gives as its stated inverse: "The implementation logic must distinguish between the merged operations. The tests must cover all possible combinations of the merged operations." It is consistent with the second signal and with the before-state of the Verification benefit, in which each behaviour is checked through the one operation, and no more: it is said of a merge, and it adds two consequences to those that the row on the stated inverse quotes. Via the catalogue-smells register, CS-14 (A). The record reports no false positive and no measured effect, and none is cited |
| **Recorded, not adopted as a signal:** a component with a single, general entry point (Garcia et al.'s Ambiguous Interfaces) | Garcia, Popescu, Edwards & Medvidovic: "Ambiguous Interfaces are interfaces that offer only a single, general entry-point into a component." (QoSA 2009 §5.3; read in full; R: two industrial systems and published cases). They give two criteria. The component offers one public service or method though it processes several, takes every request through it and dispatches inside; and the type that it accepts is, in consequence, overly general. Our reading: the criteria are consistent with the route's first clause and with the fourth signal, and no more. They describe the receiving component. They do not say that capabilities were added, where a sender's request gets what is dispatched on, which the at-the-call precondition records caller by caller, or that a change to one service was made or checked through the entry point. The catalogue-smells register infers that the at-the-call clause fails for messages dispatched by type on a bus. That is its inference: the record shows the clause neither met nor failed. The criteria are not added as a signal. They would widen the signals to a structure of which the record shows one clause, and by the register's report the authors name widely used systems that have it by design, a messaging standard's single receive method among them. Their remedy is a more precise interface, which they credit with understandability by narrowing the possible subscribers. It speaks of who may subscribe and not of operations, names no cost of the kind that the route asks for, and supports no field here. **What the structure buys.** With a single entry point, the system that they studied "is able to easily achieve dynamic adaptation." This is recorded as its authors' own and adds no contraindication or cost: it is a fragment with no case, and by the register's report the smell is the only one of their four with no sentence on an acceptable context. The entry already keeps a parameter, or counts a cost of removing one, in these fields: a clause of the route that fails; a caller that computes the value; a behaviour that cannot be stated apart from another's; a value that selects no behaviour; no named cost; an owner who does not accept the new operations; the contraindications for a value that the caller computes, for values that are not behaviours, and for behaviours that share most of their body, where the flagged operation is kept inside the owner; the near miss and the contrast; the baseline relation; the stopping state in which the flagged operation stays offered; the requirement record's alternatives; the recovery and the two inverse relations, which merge or parameterise the operations again; and, in the Forces and the Costs, a client that must choose the operation and more operations to keep. The nearest is the contraindication for a value that the caller computes, whose alternative, where a choice must change without editing its callers, is to separate policy from mechanism. **No alias.** Ambiguous Interface names a situation, and two of them: Azadi, Arcelli Fontana & Taibi use the name for an abstraction over-built for future requirements (the register's §4.10, which files that sense under its CS-42). The record's second kind, `implicit-composition` at the architecture scale, adds no route here; the evidence register's disposition for CS-14 says where it goes and lists what supports no field. Via CS-14 |
| The at-the-call, contract and named-cost conditions; the Boundary effect by parties; the routing answer; the overlaps with splitting by reason, with inlining and with hiding a decision several units encode, and their choosing facts; the scoped verification benefit; the mutual exclusion with type dispatch; the requirement trigger on publication rather than on the consumer inventory; and the obligations | New synthesis. The requirement branch applies the pattern settled by `seed-contract-weakening-k142`, as in `replace-type-dispatch-with-variant-units` |
| The pair is splitting by reason for change at one operation | The register's inference, which it labels as such (CM-11). Tested here, not adopted: `split-by-reason-for-change`'s predicate holds only where the behaviours are shown to change for distinct reasons and independently, and this entry's does not require that; where both hold they overlap, and the contraindications state the choosing fact |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Distinctions.** [Split by reason for
change](entry-split-by-reason-for-change.md) divides a unit along the reasons
its decisions change; at one operation whose modes change for distinct
reasons it overlaps this entry, and the two differ in what they leave and in
where the replayed changes land. [Decompose a compound
operation](entry-decompose-a-compound-operation.md) starts from an effect
every call performs and some callers do not need; its predicate fails where a
parameter already lets those callers avoid the effect, so it and this entry
apply to different parts of one operation, and neither is the other's
alternative. [Replace type dispatch with variant
units](entry-replace-type-dispatch-with-variant-units.md) starts from a value
that carries its variant to several sites; this entry starts from a choice
each caller fixes at its call, and the two predicates deny each other.
[Inline a wrong abstraction into its
callers](entry-inline-a-wrong-abstraction-into-its-callers.md) gives each
diverged caller a copy; this entry keeps every behaviour with the operation's
owner, and a part the behaviours share rules inlining out. [Let the caller
name the response content](entry-let-the-caller-name-the-response-content.md)
adds a selection parameter, which this entry removes once the selections are
a few fixed shapes. [Hide a changeable
decision](entry-hide-a-changeable-decision.md) requires changes that vary the
decision rather than the operations clients need, and is tested here against
the decision each change varies. For the parameter's encoding, an added
behaviour is a new operation clients need, so hiding's change-axis condition
fails for that decision; a change that only respells the values is hiding's
case, and this entry's cost clause fails. A change that alters an existing
behaviour varies no part of the encoding. Where it varies a decision two or
more units encode, hiding's whole predicate can hold for that decision
beside this entry, and the contraindications state what chooses.

**Kinds considered.** The register proposed `shared-decision`, one operation
holding several behaviours chosen by a mode argument, with a
`caller-obligation` secondary, since the split moves the choice to the
caller. This entry routes only `shared-decision`: the callers and the
operation both know what each value means, and the choice is made at the
call and again in the operation. The choice itself does not move: each
caller made it at its call before the move and makes it after, and what
remains is the necessary, explicit client choice that the
`caller-obligation` key's "Distinguish from" column names. Its question asks
whether callers duplicate an execution or recovery protocol; a value written
at a call is neither. A reader who classifies the case as
`caller-obligation` keeps that rationale and reaches this entry by key.

**Recorded, not adopted.** IRC's result, that no provider-side dispatch
remains, and Fowler's option of keeping the flagged method hidden disagree on
where the dispatch may stay. This entry adopts neither as a condition: it
requires that no moved caller passes the parameter, and it lets the owner
keep the dispatch inside, where the body does not split without duplication.
IRC's "Decompose API Call", an alias of Split Operation, gives no alias: it
reads as [decomposing a compound
operation](entry-decompose-a-compound-operation.md), whose move a key lookup
would lead a reader to expect. Beck's "Method with boolean param <-> 2
methods" is a name only in the register and gives no alias. Merge
Operations, its aliases "Colocate Responsibilities, Consolidate Operations",
Parameterize Function, Parameterize Method and Ambler & Sadalage's
Parameterize Methods name the inverse and give no alias. Parameterize Method
is also Feathers's test-seam technique, which
[breaking a dependency to create a test
seam](entry-break-a-dependency-to-create-a-test-seam.md) and [making inputs
explicit](entry-make-inputs-explicit.md) record as evidence. HaRe's Generalise
a definition, handed here by the CM-10 disposition, is a name in the register
with no mechanics; by our reading of its name it is Parameterize Function at
the scale of one definition, the inverse direction, and it gives no alias.

**What each source preserves.** Fowler's refactorings preserve observable
behaviour (register §8.1). IRC's API refactorings keep the "feature set and
semantics" but "can affect the API behavior as observed by clients" (register
§8.1); Split Operation changes the interface callers see, which is why IRC
routes old requests. Ambler & Sadalage's database refactorings keep "both
its behavioral and informational semantics" (register §8.1). Beck's names
appear without mechanics. This entry's preservation conditions, each moved
caller's behaviour, the flagged operation's promise while offered and the
outcome for a value that selects no behaviour, are stated for the move as a
whole, and no source is credited with them. The catalogue-smells register's
record for CS-14 describes a smell at two scales and states no preserved
property.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-11, CM-40 (Split Operation as the
wish list's undo), CM-06 and CM-10 (for the relations and the handed HaRe
name), §1 (access and licences), §4 (inverse pairs) and §8.1. Access was full
for the *Interface Refactoring Catalog* and Fowler's bliki entry; summary for
Fowler's cards and chapter 3 excerpt and Ambler & Sadalage's intents; names
only for Beck's draft list and HaRe's Generalise a definition. The quotations
are the register's, which it checked against its saved source texts. IRC is
CC BY-ND and briefly quoted; the books are summarise-only; nothing adapts
their wording. The catalogue-smells merge used
`docs/research/catalogue-smells-a.md` CS-14, with the register's §1, §4.10,
§5.3 and §9. Its access was full for Garcia et al.'s paper, in the first
author's copy, and for the *Interface Refactoring Catalog*'s smell index.
The quotations are the register's, which it checked against its saved source
texts. Garcia et al.'s two criteria and their remedy are paraphrased, and
their systems that have the structure by design are the register's report.
Azadi et al.'s paper, which the register read in full in an author's copy
and which is summarise-only, is named for its other sense of Ambiguous
Interface and is not quoted.
IRC is CC BY-ND and Garcia et al.'s paper is summarise-only; each is briefly
quoted and neither adapted. Jerzyk & Madeyski's entry text and the
service-based repository's wording, which register §1 lists as adaptable,
are not used. Ambiguous Interface and Flag Argument name a situation, not
this entry's mechanism, so neither gives an alias; the alias remove flag
argument is unchanged. What was not adopted, and the record's other sources,
are listed in the evidence register's disposition for CS-14.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none.

**Admission record.** Author and admitter of revision 1: the commissioned
admission session `variation-operation-flags-k233`; of revision 2: the
integration session `variation-operation-flags-k241`; each acting under the
repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Revision 3 by the maintenance session
`publication-scoping-incidental-label-c-k554`, its author and admitter, under
the commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Author and admitter of revision 4: the integration session
`publication-scoping-incidental-label-c-k574`, integrating review
`publication-scoping-incidental-label-c-k573`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each
revision's author and admitter are one session, so admission supplies no
independent support; revision 2 applies the findings of an independent
review. Rationale: the full entry was read against the entry form. Both arms
of the cost clause require a change that altered or added a behaviour.
`shared-decision` answers `either`, because the new operations run where the
flagged one ran, consulted within the same bounds or carried as the same
copies, and the move neither needs nor removes a runtime owner; the answer
does not tell the move from splitting by reason or from type dispatch, and
the contraindications state the choosing facts. The Boundary effect
separates nothing: the owner holds every behaviour before and after, so no
regroup is owed. The `transition` field is triggered by a published flagged
operation and callers outside the change, and keeps the kept operation's
published domain; `requirement` by withdrawing the flagged operation or a
value, triggered by publication, not by the consumer inventory;
`checkability` by the claim that a change confined to one behaviour's own
part is checked against that operation's callers only, with the shared part
outside that boundary. The report near miss tests the at-the-call
(well-formedness) condition, the only clause of the predicate it fails; the
pricing contrast tests the selects-a-behaviour (well-formedness) condition,
a different fact on which the cost clause depends. The evidence register
holds the record.

**Revision record.** Substantive revision 4 follows revision 3, revision 2 and revision 1,
the first admitted text. Revision 2, by `variation-operation-flags-k241` integrating
review `variation-operation-flags-k240`: the cost clause's second arm now
requires an added behaviour, so a change that only respells the values meets
neither arm; the narrower check is stated in a Verification benefit field
and scoped to a change confined to one behaviour's own part, with the
shared part, the hidden implementation and a kept dispatcher still checked
through every operation that runs them; hiding is tested against the
decision each change varies, and overlaps this entry where a changed
behaviour varies a decision several units encode; the linked inverse to
merging requires that entry's whole predicate, and the structural inverse
applies where it is not shown; the kept operation keeps its published
domain, and a new behaviour enters it only where that domain admits a new
value or the owner authorises a compatible widening; and the near miss
states a named cost. Consumers identify this text by its enclosing VCS
commit or export digest. An editorial change by
`smells-dispatch-and-inheritance-k321` merged the catalogue-smells
register's CS-14 as evidence, with no alias, signal, contraindication, cost,
route or relation. The *Interface Refactoring Catalog*'s smell sentence is
consistent with the route's first clause, and its sentence on a merged
operation with the second signal, and no more. Garcia et al.'s component
with a single, general entry point is recorded as not adopted as a signal,
and what they say the structure buys as their own. No claim changed.
Revision 3, by `publication-scoping-incidental-label-c-k554`, repairs the
requirement branch under the guide's Conditional fields rule. Its
Classification bullet now says any still-published operation or value needs
its contract owner's decision even if labelled incidental, that only an
evidenced never-published incidental choice or an authorised revision lets the
branch proceed, and that an owed never-published outcome still needs its
accounting and its owner's approval for a drop. The Transition's second
stopping state, which withdrew the flagged operation once no consumer needed
it, now rests on the owner's recorded decision, and the recovery, which
removed or merged the new operations without a record, now treats a
published new operation as an element whose withdrawal needs the record, with
the field, the Affected consumers bullet, the obligation row and a falsifier
following. Revision 2's publication-keyed trigger, the route, the
preconditions, the Verification benefit field and the examples were read whole
and left, and no quotation was added. Revision 2 had no recorded application,
so no exposure is carried.

Revision 4, by `publication-scoping-incidental-label-c-k574` integrating
review `publication-scoping-incidental-label-c-k573` (F1), repairs the
requirement field's exemption. It left the record empty wherever the flagged
operation stays offered with every value, which the recovery's own withdrawal
of a published new operation satisfies throughout, so the widened trigger was
defeated by an unchanged exemption. The exemption now applies only where
nothing published is withdrawn, and says that keeping the flagged operation
offered retains that operation only. The route, the preconditions, the
Transition, the obligation row, the falsifier and the recovery already named
the published new operation and were read and left, and no quotation was
added. Revision 3 had no recorded application, so no exposure is carried.

**Agent premise.** Fowler's case against flag arguments rests on a human
reader, who must open the operation to learn what a literal at a call means.
An agent reads the body cheaply, but it loads every mode's branch to use
one, and the call still does not say what it does. Whether separate
operations reduce an agent's errors at call sites, or its checking effort
per change, is a hypothesis for the trials; the Verification benefit field
states only which checks a one-behaviour change still owes, and claims no
saving. IRC's downside, a client that must choose, costs an agent
little to write, but it is one more branch per caller to keep consistent
with the operations. Which callers fix the value at their call is a fact of
the code, and does not change with who edits it.

## Examples

**Invented positive case.** In the document-conversion library above, the
print service always passes true and the web preview always passes false, and
page-break fixes had been checked against the preview's output. The library
adds `export-paged` and `export-flowing`, which share the document walk
through one helper. The two services move one at a time, with their exports
compared before and after each move. `export(document, as_pdf)` is published
to plugin authors, so it stays, dispatching to the two new operations, and
the requirement record states that finding. The e-book format arrives as a
third operation, `export-ebook`, and no existing call changes. The boolean
`export` keeps its two values and gains no third: a plugin that wants e-books
calls `export-ebook`.

**Invented contrast.** An invented pricing module offers
`price(order, discount_rate)`, and each of its callers passes a literal rate,
one 0.05 and one 0.10. It looks like a flag fixed at the call. But the rate
is a value the body multiplies by: it selects no behaviour, so the
selects-a-behaviour condition fails, a different fact from the near miss's
at-the-call condition. The cost clause names an altered or added behaviour,
so it cannot hold where there is one behaviour; the contrast tests the
selects-a-behaviour fact, on which the cost clause depends, and does not
isolate a single condition. Splitting it into one operation per rate would copy
the body for each rate. Keep the parameter; Fowler's Parameterize Function
goes the other way.
