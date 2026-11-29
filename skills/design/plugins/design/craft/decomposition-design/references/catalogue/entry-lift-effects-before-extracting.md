---
id: lift-effects-before-extracting
substantive-revision: 3
title: Lift side effects out before extracting
kind: enabling
entanglements: [logic-effects]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
conditional: [transition, requirement, checkability]
---

# Lift side effects out before extracting

Adapted from row C9 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The cases
below are invented; they are neither executions nor results. Selection comes
first: read the route, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules this entry answers to.

Where the fragment's operation is internal, or the previous operation stays
offered as a wrapper that delivers its parameters, ordering, freshness and
error mapping unchanged, the move keeps every promise. Where the previous
operation is a published interface and the move or its transition stops
delivering it, or delivers its ordering, freshness or error mapping
differently, the move drops a published outcome, whether or not a known consumer still depends on it:
publication and the current consumer inventory are different facts. That
branch earns no preservation credit, and proceeds only once its [requirement
change](#requirement-change) record is complete.

## Selection

**Entanglement.** A fragment of logic that should become its own unit makes a
side-effecting call part-way through: a lookup, a clock read, a file or
network read. Extracting it as it stands carries that effect along, so the new
unit needs the same live setup or mocks as its host, and its rule cannot be
checked or changed without the effect. This is a local, enabling move: it makes
one extraction possible and does not re-conceive the enclosing decision.

### Route: logic-effects

**Choose when:** A fragment to be extracted performs a side-effecting call
whose arguments are known before the fragment runs, whose result can be
obtained beforehand and passed in as a value without changing what the
fragment observes, and whose acquisition an orchestrating owner can take on
without every caller re-learning when and how to fetch it. Check
[the preconditions](#conditions), especially data dependence and freshness.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the source states the move and its costs, and the qualifications here
are synthesis from those costs.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `logic-effects` question asks whether the decision
as a whole can be expressed as values executed under a separate
freshness/failure contract. This move needs only that one input's acquisition
can precede the fragment. The enclosing decision may still interleave other
effects or need atomic execution, and the move still applies to the fragment,
so applicability implies neither answer.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent on where the lifted call lands. When
it moves to an orchestrating step inside the same unit, no responsibility
crosses owners here; the extraction it enables is the separating change and is
assessed as its own move. When it moves to callers outside the current unit,
acquisition of that input leaves the unit's owner for those callers: a
responsibility currently under one owner is separated, and the current-unit
regroup alternative is owed. An unknown destination reserves the counter-move.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `logic-effects`: an extraction is blocked because the fragment calls a
  database, clock, network or file read part-way through, and the extracted
  unit would need the same mocks as its host.
- `logic-effects`: a check of a small rule stages an external lookup whose only
  role is to supply one value.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The call's arguments do not depend on values the fragment computes | Well-formedness | Trace the data dependence. If they do, split the fragment around the call, or keep the call behind a purposeful port |
| Acquiring the value earlier preserves what the fragment observes | Preservation | Name the ordering, freshness and consistency the fragment relied on. If the value may change between acquisition and use in a way the promise forbids, keep the call in place |
| Up-front acquisition stays within resource and latency bounds | Preservation | Compare eager acquisition with the paths that actually need the value. If only some do, pass a lazy value or a narrower query, and record that the effect is retained |
| The orchestrating owner can take the call without every caller learning the fetch | Quality | Count and inspect the call sites that must now acquire. If each must know when and how to fetch, this is an unsupported prediction; treat it as a probe or prefer a port |
| The fragment's current contract is known, the extraction is authorised, and a published previous operation may be retired | Authority | Retain its observable ordering and error behaviour; a changed failure mapping goes to its contract owner, and where the operation is published, a changed ordering, freshness or failure mapping is recorded as dropped in the [requirement change record](#requirement-change) as well. Name, from the operation's own published statement and not from the consumer search, whether the previous operation is part of a published interface. Where the move retires it or changes what it delivers, the contract owner decides and the [requirement change record](#requirement-change) is completed first, even when no known consumer depends on it |

**Contraindications and alternatives.** If the call's arguments depend on
intermediate results, split the fragment at the call or keep the call behind a
[purposeful port](entry-purposeful-ports.md). If the effect is an output whose
failure must stop the rest of the work, it is not an input to lift; consider
[separating calculation from effects](entry-separate-calculation-from-effects.md)
for the decision, or keep ownership as it is. If eager acquisition is too
costly and a lazy value would retain the effect anyway, leave the design as is.

**Near miss.** An allocation rule reads the remaining stock inside its loop and
re-reads it after each allocation, because its own allocations change the
level. It looks like a read that could be hoisted, but the value observed
depends on the fragment's own progress, so a value obtained up front is a stale
view. The distinguishing fact is data dependence of the call on the fragment's
own intermediate effects. Keep the call, or restructure the algorithm so the
dependence becomes an explicit value the fragment updates itself.

**Forces.** The extracted part becomes pure and checkable with explicit values.
The caller or orchestrating step takes on the call, all data must be gathered
up front, and performance may force a lazy value that keeps part of the effect.
(DM C9)

## Application

1. The designer identifies the effect call inside the fragment and its
   arguments, and confirms those arguments are available before the fragment
   runs.
2. The designer names what the fragment observes: the value, its freshness, its
   order relative to other effects, and its absent or error cases.
3. Move the call to the orchestrating owner and pass its result, including an
   absent or error variant where the fragment's contract needs one, as a
   parameter.
4. Extract the fragment. Its contract states the new parameter's meaning.
5. Compare the old and new code on the same recorded inputs, including the
   call's failure and its ordering against other effects.
6. Where the previous operation is published, this step comes before steps 3
   and 4 change it. The previous operation is kept as a wrapper. Retiring it drops the
   operation, and changing its ordering, freshness or error mapping while the
   wrapper stays drops only that guarantee; either is dropped by the
   requirement record with the owner's decision first, even when no known
   consumer depends on it. Where it was never published, the
   record states that finding instead.

**Transition (conditional field).** When the fragment's operation has callers
outside the change, or the previous operation is published whether or not a
caller is known, keep the previous operation as a wrapper that performs the
call and delegates to the extracted fragment. Consumers move to the new
parameterised operation at their own pace; the wrapper preserves the previous
ordering, freshness and error mapping, except for any change that the
requirement record has dropped with the owner's decision, which the wrapper then
delivers as the record states. The end condition says when the wrapper's owner may retire it: a
consumer inventory shows that no consumer depends on it, and the requirement
record that drops the previous operation, where it was published, is complete
with the owner's decision. Retiring a published operation drops it whoever has
moved, so the inventory never decides whether a record is owed. The supported
stopping state is either both operations, with the wrapper as the only
acquisition point, or the new one alone.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move, or its
transition's last stopping state, stops delivering the previous operation of a
published interface (its parameters, its ordering against other effects, its
freshness and its error mapping), or delivers its ordering, freshness or error
mapping differently. It is mandatory even when no known consumer
depends on the previous operation or every known consumer has moved, since the
promise was published whoever currently uses it. Where the previous operation
was never published, so the extraction changes no published interface, record
that finding instead and leave the rest empty. Keep the record with the
campaign's requirement record, apart from the decomposition work, so that
retiring an operation does not pass for a simplification.

- **Current promise:** the previous published operation, with the ordering,
  freshness and error mapping it guarantees.
- **Proposed revision:** the parameterised operation as the interface. Where
  the wrapper is retired, the previous operation, with any guarantee the new one
  does not carry, is named as dropped. Where the wrapper stays offered, the
  operation is not dropped: each ordering, freshness or error-mapping guarantee
  that it now delivers differently is named as dropped, with the revised
  guarantee that replaces it.
- **Classification:** whether each dropped element, whether the previous operation or one
  of its guarantees, is a required user outcome, an external compatibility
  constraint, an incidental choice or a proposed revision, and the evidence. Calling an element incidental does not bypass its
  contract owner: any still-published promise needs that owner's decision. Only
  an evidenced never-published incidental choice, or an authorised revision,
  lets this branch proceed.
- **Affected consumers:** each known consumer of the previous operation, and
  whether it can use the parameterised operation instead; or the finding that
  none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the previous operation's published
  interface, and the recorded decision. The branch stays a proposal until that
  decision exists.
- **Alternatives that keep the promise:** keep the wrapper as a permanent
  operation beside the parameterised one, which is the both-operations stopping
  state of the transition, or leave the design as it is. Register these as
  alternatives before the revision is chosen.

## Result

**Contracts.** The extracted fragment receives the value and its declared
absent or error variants as explicit parameters and performs no effect to
obtain them. The orchestrating owner acquires the value under the stated
freshness, handles acquisition failure, and passes the result in. Callers of
any retained wrapper see the previous operation unchanged, except for each
guarantee that the requirement record has dropped, which they see as revised;
where the wrapper is retired, the previous operation is dropped, as the last row
says.

**Preserved obligations.** For the same observed value, preserve the fragment's
results and errors, and preserve the ordering of the lifted call against the
unit's other effects, and every published element of the previous operation
while it exists. A published ordering, freshness or error mapping that the new
design does not deliver is not preserved; it is dropped, as the last row says.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Acquire the value with the required freshness | Moved from the fragment to the orchestrating owner | Freshness and ordering checks at the real acquisition boundary |
| Handle acquisition failure | Moved to the orchestrating owner; the fragment receives a variant only where its contract requires one | Failure injection at the orchestrator |
| Compute the fragment's result from the value | Unchanged; now checkable with explicit values | Fixed-value cases |
| Know when to acquire the value | Introduced for each orchestrating owner | Inspect every call site; a required parameter makes a forgotten acquisition a construction error only where the language enforces it |
| Interpret every declared value variant | Introduced in the fragment | A case for each variant |
| Offer the previous operation, with its ordering, freshness and error mapping | Where it stays as a wrapper delivering all of them unchanged, unchanged. Where it was published and the wrapper stays but delivers any of them differently, only that guarantee is dropped, on the contract owner's recorded authorisation with no preservation credit, and the operation and its other guarantees stay preserved. Where it was never published, removed with the move. Where it was published and the wrapper is retired, the operation is dropped on the same authorisation, whether or not a known consumer still depends on it | The published interface; the consumer inventory; the requirement record where one was dropped |

**Costs and failure modes.** Orchestration moves to the caller, data is
gathered up front, and a lazy value may keep the effect inside the fragment
after all (DM C9). If the value is threaded through several layers to reach the
fragment, the parameter itself becomes knowledge each layer carries. A hoisted
read can observe a different state from the one the fragment used to see.
Retiring the wrapper drops a published operation, even where no consumer is
known to depend on it.

## Check and recovery

Check **preservation** by running the old and new code on the same recorded
inputs, including acquisition failure and the lifted call's order against other
effects. These are proposed checks, not results.

Check **improvement** with one rule change before and after: can it be checked
with explicit values alone, and how many call sites now acquire the value?
Falsifiers include a fragment that still needs mocks because a second hidden
effect remains, callers that acquire the value with divergent freshness, and a
published previous operation retired with no requirement record because no
consumer was found to depend on it.

**Verification benefit (conditional field).** The local property is the
fragment's result for given values, checked at the extracted fragment's
parameter boundary without the effect. The orchestrator's acquisition,
freshness and failure handling remain composition assumptions, discharged at
the real acquisition boundary. No joint-extent counts or savings have been
measured for this invented case.

**Inverse/recovery.** Before external callers adopt the new operation, move the
call back into the fragment behind the same interface; nothing observable
changes. After consumers have migrated and the wrapper is retired, the reverse is an
interface change for them and follows the transition path in reverse; a dropped
published operation returns only by a new decision of its owner.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `enables` | [Separate calculation from effects](entry-separate-calculation-from-effects.md) | Lifting each hidden input is that entry's named enabling work before a core can take values |
| `alternative-to` | [Put external mechanisms behind purposeful ports](entry-purposeful-ports.md) | The call's arguments depend on intermediate values, or many callers would each have to learn the acquisition |
| `alternative-to` | Baseline: leave as is | Eager acquisition costs more than the extraction gains, or no extraction is planned |
| `alternative-to` regroup | Regroup the current callers that would each acquire the value (unlinked) | Where the lifted call would leave the unit for several current callers, give one existing unit the acquisition and the call; compare its knowledge with the unit's current ownership of the read |
| `inverse-of` | Move the call back into the fragment (named unlinked alternative) | The extraction did not happen or did not repay the orchestration; structural only |

## Evidence

**Origin.** Adapted from the combined research's C9 transformation. The routing
predicate, preconditions, near miss, cases, transition, requirement branch and
field structure are our synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Lifting a side-effecting call and passing its result as data makes the extracted part pure | DM C9 reports Sudbery 2020 (R: one worked refactoring of a 41-method class, in which a side-effecting call was lifted out before extraction; the article stops part-way) and Seemann (A). One survey only; no independent corroboration. |
| The caller orchestrates, data is gathered up front, and performance may force a lazy value | DM C9's cost column, as the source states them; no measurement |
| The data-dependence, freshness and caller-burden conditions identify where the move applies | New synthesis from those costs; no measured retrieval or application result |
| The `either` routing answer | New synthesis from the question's meaning |
| The requirement trigger on publication of the previous operation rather than on the consumer inventory; the transition's end condition, which says when the owner may retire the wrapper and never whether a record is owed; the authority precondition's retirement clause; the obligation row and falsifier that carry them | New synthesis. The branch applies the pattern settled by `seed-contract-weakening-k142`, as in `give-peers-a-higher-level-owner`, and `replace-inheritance-with-delegation` revision 2 |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.2, row C9, and the underlying
survey `docs/research/decomposition-moves-a.md` row 9 with its enabling-moves
note on Sudbery 2020. Access here is survey-mediated, not a fresh
primary-source read. No primary text is quoted, and no permission to reproduce
primary prose, code or figures is inferred from survey access.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The source-reported refactoring remains source evidence only.

**Admission record.** Revision 1's author was the commissioned seed session
`seed-logic-effects-k135`, and its admitter the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Revision 2's author and admitter is
`publication-scoping-facade-retirement-a-k545`, acting under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Revision 3's author and admitter is the integration
session `publication-scoping-facade-retirement-a-k556` under the same
commission, after the review `publication-scoping-facade-retirement-a-review-k555`
read revision 2. Independence: **self-admitted** — each revision's
author and admitter are one session, so admission supplies no independent
support. Rationale: the full entry was read against the entry form; the
`transition` field is triggered by consumers outside the change, and
`requirement` by the branch that retires a published previous operation,
triggered by publication, not by the consumer inventory; the route's `either` answer follows because the
predicate concerns one input of a fragment, not the enclosing decision; the
stock-allocation near miss tests data dependence, distinct from the contrast's
caller-burden quality condition. The evidence register holds the record.

**Revision record.** Substantive revision 3 repairs the review's F3
(`publication-scoping-facade-retirement-a-review-k555`). Revision 2 admitted an
authorised change to a retained wrapper's ordering, freshness or error mapping,
but its Proposed revision named the whole previous operation as dropped, its
Contracts and Transition said every retained wrapper delivers the previous
behaviour unchanged, and its last obligation row pointed to a "dropped as below"
row that did not exist. Retirement of the wrapper and revision of one of its
guarantees are now distinct: the first drops the operation, the second only the
changed guarantee, with the operation and its other guarantees preserved. The
Proposed revision, Classification, Application step 6, Transition, Contracts and
obligation row state the two cases. Routes, questions, predicates, aliases and
relations are unchanged. Revision 2 repaired the publication scoping
(`requirement-branch-publication-scoping-k223`, its classification record
`docs/catalogue-evidence/requirement-branch-publication-scoping-k223.md`). The field also covers a changed ordering, freshness or error mapping of a published operation, and the wrapper is kept whenever the operation is published, with the record before any step changes it. The
entry declared no `requirement` field, though its transition lets the wrapper's
owner retire the previous published operation "once no consumer depends on it",
which drops a published operation on an inventory basis. It now declares the
field, scoped to the branch that stops delivering a published previous
operation. The introduction, the authority precondition, a new Application
step, the transition's end condition, a new obligation row, the costs, the
falsifiers and the recovery state the same test: publication triggers the
record, whoever currently depends on the operation, and the inventory says only
when the owner may retire the wrapper. An operation that was never published
needs only the finding. Revision 1 was the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.

**Agent premise.** The human-era premise is that extraction and mock setup are
costly, so enabling work is done only for a planned extraction. An agent may
lift calls cheaply and indiscriminately, spreading acquisition to callers that
gain nothing; whether cheap lifting helps or scatters knowledge is a hypothesis
for the trials. Cheap editing does not change the freshness and ordering
obligations.

## Examples

**Invented positive case.** An invoicing procedure applies a currency discount
rule that calls an exchange-rate service in the middle of the calculation. The
rate for the invoice date is known before the rule runs, and the invoice
promises that date's rate. Lift the lookup to the invoicing procedure, pass the
rate in, and extract the rule; it can then be checked with fixed rates. Test
that the rate's date and failure handling are unchanged before accepting it.
The procedure is internal to the invoicing library and the previous operation
was never published, so no published operation is dropped, and the requirement
record states that finding.

**Invented contrast.** A date-formatting helper reads the user's locale from an
ambient session and is called from forty places. Lifting the read makes all
forty callers fetch and thread the locale, so knowledge the helper hid now
spreads to every caller. The helper was already simple to check with a set
locale. Unlike the near miss's data dependence, this tests the quality
condition: the orchestration burden outweighs the gain. Leave it, or put the
locale behind one purposeful interface.
