---
id: make-inputs-explicit
substantive-revision: 3
title: Make each part's inputs explicit before splitting or moving it
kind: enabling
entanglements: [dependency-tangle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [pass shared fields explicitly, remove local-state obstacles, replace query with parameter, replace static variable with parameter]
conditional: [transition, checkability]
---

# Make each part's inputs explicit before splitting or moving it

Adapted from rows C7 and C8 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository) and, from
revision 2, from candidate CM-56 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md`), which gives the move for static and
global variables and for a nested definition's free variables. The cases
below are invented; they are neither executions nor results. Selection comes
first: read the route, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules this entry answers to.

## Selection

**Entanglement.** Code that should become two parts communicates through
values nobody declared: a temporary computed early and read far below, a long
list of parameters threaded through every step, or an instance field that one
group of methods writes and another reads. Splitting as it stands forces the
new parts to pass everything to each other, or to share the field, so they
still depend on each other's order of execution. The channel can also lie
outside the unit: a function reads a static or global variable, or a nested
definition reads a variable bound in the definition that encloses it, so it
cannot be reused elsewhere or lifted to a wider scope without taking that
variable with it. This is an enabling move: it makes one split, lift or reuse
possible and does not choose it.

### Route: dependency-tangle

**Choose when:** A candidate boundary, whether a split, an extraction, a
nested definition lifted to a wider scope or a part reused in another context,
is obstructed because a part receives values through temporaries, threaded
parameters, a shared field, a static or global variable, or a variable bound
in an enclosing definition, rather than through declared inputs; each such
value can be recomputed from declared data, grouped with the data it travels
with, or passed at the point where the receiving part is called; and doing so
preserves the order in which the values are written and read. Check [the
preconditions](#conditions), especially write order, parameter growth and,
in a typed language, the new parameter's type.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the sources state the move, its techniques and its costs, and the
write-order and parameter-growth conditions are synthesis from those costs.
The static, global and enclosing-definition cases, and the typing condition's
source instance, are the catalogue-moves register's CM-56.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `dependency-tangle` question asks whether the
obstructing dependency participates in a cycle. A hidden input may flow one
way, as a temporary read by a later step or a global set once at start-up and
read by a function, or both ways, as a field or global each group of methods
writes for the other. The move applies to both: in the one-way case it
removes the obstacle, and in the loop it makes the cycle visible so a
cycle-breaking move can act on it. Applicability therefore implies neither
answer.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent on who supplies the made-explicit
input. When it is passed between parts of the same unit, no responsibility
crosses owners here; the split it enables is the separating change and is
assessed as its own move. When callers outside the current unit must now
supply it, as they may for a former global read, producing that value leaves
the unit's owner for those callers: a responsibility currently under one owner
is separated, and the current-unit regroup alternative is owed. An unknown
supplier reserves the counter-move.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `dependency-tangle`: an attempted extraction must pass many temporaries or
  parameters to the new part, so the result is scarcely more readable than
  the original.
- `dependency-tangle`: two groups of methods in one unit use disjoint
  operations but share an instance field that one writes and the other reads.
- `dependency-tangle`: a function wanted in another context reads a static or
  global variable, so it cannot be reused or checked without setting that
  variable first.
- `dependency-tangle`: a nested definition wanted at an outer scope uses
  variables bound in the definition that encloses it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each hidden value's producers and consumers are known, and which write a read observes is decided by execution order alone | Well-formedness | Trace every write and read of the temporary, field or variable; for a static or global variable, every writer in the program is a producer. A value written in several places under some other rule for which wins is a shared decision or invariant, not a hidden input; classify it there |
| Every reader of the value within the part takes it from the new parameter | Well-formedness | List the part's callees, helpers and nested definitions that read the same field or variable. Each takes the value from the part, or the part is not free of it and the parameter and the variable can disagree; pass it on, or leave the design as is |
| Passing or recomputing the value preserves the order of writes and reads the parts rely on | Preservation | Name the write that each read must observe. If a read depends on a write made later in the same call, or recomputation would observe a different state, keep the value where it is or restructure the step first. A static or global variable passed in is read by the caller before the call. If the part or anything it calls wrote the variable before its former read, or another thread, callback or handler can write it between the caller's read and that former read, the passed value differs from what the part read: a changed behaviour, perhaps a race removed, not a preserved one. A value passed at construction is read once, at creation, and preserves behaviour only where the variable does not change between creation and each use |
| A nested definition lifted to a wider scope only reads its former free variables, and each of its call sites can supply them | Preservation | A variable the nested definition writes loses the write-back when it becomes an ordinary parameter; a variable the enclosing definition changes between creating the nested one and calling it is read at a different time; and a nested definition passed as a value, such as a callback, is called by code that cannot supply the parameters without wrapping them again in a new closure, which hides them once more. Where any holds, return the written value explicitly, pass the value at each call, or leave the definition where it is. HaRe's conditions are for its own language and do not state these |
| Each new parameter can be given one type that serves every use of the value | Well-formedness | In a statically typed language, name the value's type at each of its uses. A value used at several types where it is bound, such as a polymorphic definition in an enclosing scope, may lose that generality as an ordinary parameter; HaRe's lifting states the condition as "Free variables converted to arguments must not be used polymorphically". Where it fails, pass one parameter per type or leave the definition where it is |
| Recomputing a replaced temporary stays within cost bounds | Preservation | Compare the query's cost at each use with the stored value. Where it is costly, pass the value rather than query it |
| The resulting parameter lists stay small enough to read | Quality | Count the declared inputs after the change. Values that always travel together can form one parameter object; if the lists still grow, the split may be in the wrong place, which is an unsupported prediction to probe |
| The unit's current contract is known and the change is authorised | Authority | Retain its observable behaviour; a changed published operation goes to its contract owner |

**Contraindications and alternatives.** If the hidden value is a side
effect's result, such as a lookup or a clock read, [lift the effect
out](entry-lift-effects-before-extracting.md) instead; the same holds for a
global that holds a service whose operations are effects, such as a
connection, since passing the service keeps the effect inside the part. If
every caller would pass a value the part can obtain from its own declared
inputs, the parameter only duplicates them: the inverse applies, and the part
obtains the value itself; by our reading, that is when Fowler's Replace
Parameter with Query, which moves the obtaining back into the callee, applies. If the parts
write the same value under a rule that must hold between them, it is a
`split-invariant` or `shared-decision` concern; making it a parameter would
only move the rule to every caller. If a value must reach a part through many
layers that do not use it, the parameter becomes "tramp data" (DM C7); give it
one owner reachable where it is used, or leave the design as is. The survey
records Martin's `PrimeGenerator3`, which keeps shared static fields, as the
opposite choice (DM C8); it does not record when that choice is better.

**Near miss.** A report builder keeps a running total in a field. Each
section method appends its lines through a helper that adds each line's
amount to the field, and then reads the field to print the section's
subtotal. Passing the total to each section as a parameter looks like the
move, but the subtotal read must observe the writes the helper makes during
the same call, and a value passed at the call is the total before any of
them. The distinguishing fact is write order: the read depends on writes made
later than the point where the caller supplies the value. Have the helper
return the updated total, so each write the read needs becomes a visible data
flow, or keep the field. Being both a reader and a writer is not the failure:
a section that reads the total once on entry and writes it once on exit, with
nothing writing it between, can take it as a parameter and return the new
total, which is this move.

**Forces.** Each part declares its inputs, so it can be moved, called and
checked without the other's execution. Parameter lists grow, values that pass
through unused layers become tramp data, and replacing a temporary with a
query may recompute it. (DM C7, C8) A part that stops reading a global no
longer depends on every writer of that global, but its callers now read it,
so knowledge of the global moves to them rather than disappearing; the
last sentence is our synthesis, since the catalogue-moves register's sources
state no trade-offs outside HaRe's conditions; Moseley & Marks state the
general trade-off it instances (catalogue-forces register, CF-31).

## Application

1. The designer names the candidate boundary and lists every temporary,
   threaded parameter, field and outside variable that crosses it, with its
   producer and consumers.
2. For each value, the designer chooses one technique: replace the temporary
   with a query over declared data, group values that travel together into
   one parameter object, pass the whole object a part reads from instead of
   its pieces, or pass a shared field explicitly or inject it at
   construction. A method with many such values can become its own object
   whose fields are the method's former temporaries. For a static or global
   variable, each caller reads it and passes the value; the value is passed at
   construction only where the variable does not change after creation. For a
   nested definition lifted to a wider scope,
   each variable it used from the enclosing definition becomes a parameter,
   supplied at every call.
3. Apply one value at a time, keeping observable behaviour identical after
   each step.
4. Confirm that no value crosses the boundary except through a declared input,
   then perform the enabled split, lift or reuse as its own move.

**Transition (conditional field).** When an operation whose signature changes
has callers outside the change, keep the previous operation as a wrapper that
obtains the new inputs as the part used to, and delegates. Consumers move to
the new operation at their own pace, and each that moves supplies the values
explicitly; for a former global read, it reads the global itself. The wrapper
is then the one place that still obtains the former hidden values implicitly,
on behalf of the previous operation's callers; migrated callers are explicit
suppliers. The supported stopping states are both operations, in any mix of
migrated and unmigrated callers, with the wrapper as the only implicit
supplier and each migrated caller supplying its own values, and, where the
previous operation had no consumer outside the change, the new one alone. Retiring a wrapper that consumers outside the change could
call drops a published operation; that is not part of this move, and its
owner records it as dropped in the campaign's requirement record before
retiring it, even when no known consumer remains. No state moves: a global
stays for its other readers, and retiring it is a separate move.

## Result

**Contracts.** Each part states the values it receives, their meaning and who
supplies them. No part reads a value another part left in a shared field,
temporary or outside variable. Callers of any retained wrapper see the
previous operation unchanged.

**Preserved obligations.** Preserve the unit's observable results and errors,
and the order in which each value is produced before it is read.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Produce each value before it is read | Moved from an implicit execution order to an explicit call or parameter at each supplier. For a global, the order between its writers and each caller's read stays implicit, now at each caller | Trace each read to its declared producer; for a global, name the writes each caller's read must follow |
| Supply the value to the part that needs it | Introduced for each supplier; outside the unit only where callers now supply it | Inspect every call site; a required parameter makes a missing value a construction error only where the language enforces it |
| Compute each part's result from its inputs | Unchanged; now checkable with explicit inputs | Fixed-input cases per part |
| Keep a parameter object's members consistent | Introduced for the object's constructor, when one is created | Construction cases for each combination the parts accept |
| Know the former global's meaning and when it is valid to read | Moved from the part and its callees to each caller that now reads and passes it; kept by any retained wrapper, which still reads it; unchanged for the global's other readers, which still discharge it. The move removes one reader and its callees, not the global | A search for the global's remaining readers, including the wrapper and the part's callees, listed rather than credited as removed |

**Costs and failure modes.** Parameter lists grow, values threaded through
layers that ignore them spread knowledge, and a query that replaces a stored
temporary may recompute it at each use (DM C7, C8). A value whose read depends
on writes made during the call, passed as though it were an input, is stale
and hides the order it used to enforce. A former global read spreads to every caller, and a value passed
through layers that ignore it becomes tramp data at that wider scale.

## Check and recovery

Check **preservation** by running the old and new code on the same recorded
inputs and comparing results and errors, including a case that exercises the
order in which each former hidden value was written. These are proposed
checks, not results.

Check **improvement** by attempting the enabled split, lift or reuse: does
each new or moved part compile and run with only its declared inputs, and how
many values now cross the boundary? Falsifiers include a part, or a callee of
it, that still reads a shared field or outside variable, a parameter list that grew without the split, lift or reuse
becoming possible, a caller that must now compute a value it never knew about,
and a caller that reads a global at a different point from the part's former
read, so that a write between the two changes the value.

**Verification benefit (conditional field).** The local property is each
part's result for given inputs, checked at its declared parameters without
executing the other part, or setting a global, first, provided none of its
callees reads that global. The suppliers'
production of those values in the right order remains a composition
assumption, discharged where each supplier calls the part. No joint-extent counts or savings have been measured
for this invented case.

**Inverse/recovery.** Before external callers adopt a changed signature,
restore the temporary, field or variable read behind the same interface;
nothing observable changes. Fowler names this direction Replace Parameter with
Query. After consumers have migrated, the reverse is an interface change for
them and follows the transition path in reverse.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `enables` | [Move responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md) | Where the made-explicit values flow both ways, the cycle is now visible and its shared responsibility can be located |
| `alternative-to` | [Lift side effects out before extracting](entry-lift-effects-before-extracting.md) | The hidden value is the result of an effect rather than a computed value |
| `alternative-to` | Baseline: leave as is | The part will not be split, lifted or reused, and the shared state or outside variable it reads is acceptable |
| `alternative-to` regroup | Regroup the current callers that would each supply the value (unlinked) | Where the made-explicit input would leave the unit for several current callers, give one existing unit its production; compare its knowledge with the unit's current ownership of the value |
| `inverse-of` | Restore the shared temporary, field or variable read: Replace Parameter with Query (named unlinked alternative) | The split, lift or reuse did not happen or did not repay the parameters, or every caller passes a value the part can obtain from its own declared inputs; structural only |

## Evidence

**Origin.** Adapted from the combined research's C7 and C8 transformations
and, from revision 2, the catalogue-moves register's CM-56. The routing
predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Temporaries and parameters obstruct extraction; replacing temporaries with queries, parameter objects, whole objects and method objects come first | DM C7 reports Beck & Fowler 1999 and Fowler 2015 (A): refactoring catalogue argument, no measurement. One survey only. |
| A shared instance field used as a global between methods blocks a class split; passing it explicitly or injecting it enables the split | DM C8 reports Johnson & Foote 1988 (A/R) and Sudbery 2020 (R: one worked refactoring of a 41-method class, in which shared fields were injected before extraction; the article stops part-way). One survey only. |
| Parameter lists grow, tramp data and recomputation are the costs; `PrimeGenerator3` makes the opposite choice | DM C7 and C8's cost columns as the sources state them; no measurement |
| A function that depends on a static variable is made reusable by passing the value as a parameter | Vittek's Replace Static Variable with Parameter, from the old refactoring.com list: "A function depending on a static variable needs to be reused in more general context." (one-line intent). Fowler's Replace Query with Parameter card names the move (summary access; the motivation and mechanics are in the login-only web edition). Via the catalogue-moves register, CM-56 (A) |
| A nested definition lifted to a wider scope takes its free variables as parameters, under stated conditions | HaRe's Widen definition scope with compensation (λ-lifting): "compensate for any free variables unbound at the outer scope by making them parameters of the lifted definition.", with "Free variables converted to arguments must not be used polymorphically" among its preconditions and "Static scope analysis; call graph; type checking; module analysis." as the analysis required (full access). Via the register, CM-56 (A: the project's formalisation papers were not read) |
| The move has a stated inverse | Fowler's cards pair Replace Query with Parameter with Replace Parameter with Query (stated); Beck's list of bidirectional tidyings, "All of the refactorings work bi-directionally", includes "Global <-> local state" (name only). Via the register, CM-56 and §4 (A) |
| Hidden state lets a part gain an input without its callers changing; declared inputs show what controls its result | Moseley & Marks: "Working within a stateful framework it is possible to add state to any component without adjusting the components which invoke it."; against it, in a functional program one can tell "exactly what will control the outcome of a procedure (i.e. function) simply by looking at the arguments supplied where it is invoked."; and "The trade-off is between complexity (with the ability to take a shortcut when making some specific types of change) and simplicity (with huge improvements in both testing and reasoning)." (*Out of the Tar Pit*, §5.2.4; full). Via the catalogue-forces register, CF-31 (A). Supports both sides the Forces weigh: a part with declared inputs can be checked without the other's execution, and knowledge of a made-explicit input moves to its callers. It also supports the Agent premise's human-era premise, since the shortcut is an editing saving. The source favours explicit inputs overall; neither it nor this entry settles the balance in general. Our reading, for which cases: the stateful side covers any hidden state, including state a part keeps between calls. Making that state explicit is this move only where each caller can supply it and take back the updated value in the order the part relied on, as the near miss's returned total does; where a read needs writes made during the call that the caller cannot see, the write-order precondition fails |
| What a smell catalogue says of a global variable that a part reads (the third signal), and of what passing a value costs (the tramp-data contraindication, the Forces and the Costs) | Jerzyk & Madeyski's Code Smells Catalog: "Each Global Variable is a hidden dependency that a tester has to mock." (full access). It is consistent with the third signal, and no more: the signal has a function wanted in another context, which cannot be reused or checked until the variable is set, and the sentence speaks of every global variable and of a tester alone. The register's record gives the sentence to the catalogue, and to none of the three entries of it that the record lists. It does not say whether the global holds a value or a service. Where it holds a service whose operations are effects, the contraindication for such a global sends the case to lifting the effect, and [breaking a dependency to create a test seam](entry-break-a-dependency-to-create-a-test-seam.md) has a reference to a global among the constructs of its route. The register also reports that the same catalogue marks Global Data as antagonistic to Tramp Data and to Long Parameter List (its §4.9, with no quotation; by its §5.1 the catalogue states no method for its relations between smells). The mark is consistent with the contraindication for a value that reaches a part through layers that do not use it, which names tramp data and offers leaving the design as it is, and with the Forces and the Costs, which have parameter lists grow, and no more: it has no case. Via the catalogue-smells register, CS-52 (A). That record says that no false positive was measured and that it holds no evidence. No signal, contraindication or cost is added. The record's two other sentences are cited in no entry, and the evidence register's disposition for CS-52 gives them |
| For a static or global variable, every writer in the program is a producer (the first precondition), and a former global read spreads to every caller, where a value passed through layers that ignore it becomes tramp data (the Costs' last sentence): what two smell catalogues say of global data and of its cure. **Recorded, not adopted:** an exception for a larger object on which the receiver would come to depend, as a contraindication | Fowler says of global data that any part of the code base can modify it, and that nothing shows which code touched it (*Refactoring* 2nd ed. ch. 3; the publisher's excerpt; A). That is consistent with the first precondition's statement for a global, and no more: the precondition asks that the writers be traced, and the sentence says only that they can be anywhere. It is as consistent, in general form, with the opening of [making ownership exclusive](entry-make-ownership-exclusive.md), and is cited once, here, where a field has its word; a visible trade-off. By the catalogue-smells register's report, which has no quotation, Jerzyk & Madeyski say that data passed through units that do not use it can come from a cheap way of removing global data, and mark Global Data as antagonistic to Message Chain as well as to the two smells in the row above (their catalogue; full access; A). The statement is consistent with the Costs' last sentence, and no more: it is the register's paraphrase, with no quotation. The register proposes tramp data as a failure mode of threading a former global through callers that do not use it. The Costs already state that, and nothing is added. The mark for Message Chain bears on no field here. **An exception.** Fowler's first edition, on a long parameter list, makes one exception to its remedies: where the called object is not to depend on the larger object (the first edition's sample pages; A). The register proposes it as a contraindication, for grouping parameters into a larger object that would be a new dependency. The record does not say which remedies the sentence excepts. The second step of this entry's Application lists, among its techniques, passing the whole object that a part reads from in place of its pieces, and the first row of this table has whole objects among its sources' techniques. By our reading that is the technique that the exception is about, and no field counts a dependency of the receiving part on the object that it is passed. The entry keeps a value where it is in these fields: the cells of the second, third, fourth and fifth preconditions, each of which offers leaving the value or the definition where it is; the fourth contraindication, for its half that leaves the design as it is, and the fifth, which records the opposite choice; the near miss, which may keep the field; the Transition field, under which a global stays for its other readers; the baseline relation; and the contrast, which leaves the field. It counts a cost of passing a value in these: the Boundary effect, where callers outside the unit must supply the value; the recomputation and parameter-growth preconditions; the Forces; the obligations introduced for each supplier, for a parameter object's constructor and for each caller that now reads a former global; the Costs; and the composition assumption of the Verification benefit. Left off both lists: the route, a failed clause of which can send a reader to another move; the first three contraindications, which send an effect, a value that the part can obtain itself or a rule between the parts to another move or to the inverse; the falsifiers, which test the result; the recovery and the inverse relation, which undo the move; the regroup and the `enables` relation; and the Agent premise. The nearest is the obligation for a parameter object's members, which is introduced where such an object is created and reads no dependency. The sentence is one exception with no instance, and a contraindication would be a new field, so it is recorded as Fowler's own and nothing is added. The signals, the route, the preconditions and the contraindications are unchanged. The evidence register's disposition for CS-21 has the quotations. Via the catalogue-smells register, CS-21 (A) |
| The static, global and enclosing-definition scope of the predicate; the typing condition in general form; the callee, stale-read, concurrency, construction-time and closure conditions; the global's remaining readers; the inverse's applicability condition; the new Forces and Costs sentences on globals; and the wrapper-retirement boundary | New synthesis from the CM-56 sources above, which state no trade-offs outside HaRe's conditions; HaRe states the typing condition for its own language only |
| The write-order and parameter-growth conditions, the running-total near miss and the `either` routing answer | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Recorded, not adopted.** Kerievsky's Inline Singleton, the "away from"
direction of his Limit Instantiation with Singleton pair: the register gives
the names and the direction only, not the mechanics, so no alias rests on it.
Feathers's Parameterize Constructor and Parameterize Method pass a dependency
in to create a test seam, a driver of their own; the second name is also
Fowler's alias for Parameterize Function, which merges methods that differ
only in values in their bodies (the register's CM-11). Feathers's two are the
parameter placement of [breaking a dependency to create a test
seam](entry-break-a-dependency-to-create-a-test-seam.md), which disposed of
the catalogue-moves register's CM-57. HaRe's Widen definition scope
with compensation, λ-lifting, names the lift together with its compensation;
this entry's mechanism is the compensation, and the lift is the move it
enables, so neither name is an alias and both stay evidence. Beck's Explicit
Parameters tidying is a name only (its text is paid, and the register saw a
preview), so it gives no alias either, as for Inline Singleton.

**What each source preserves.** Beck & Fowler's and Fowler's refactorings
preserve observable behaviour (register §8.1). HaRe states each direction's
preconditions and the analysis that checks them; the register records no
separate invariant statement. Vittek's one-line intent states none. This
entry's preservation condition, the write order, is its own. The
catalogue-smells register's record for CS-52 describes a smell and states no
preserved property.
The catalogue-smells register's record for CS-21 describes a smell and states
no preserved property.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.2, rows C7 and C8, and the
underlying survey `docs/research/decomposition-moves-a.md` rows 7 and 8 with
its enabling-moves note quoting Beck & Fowler 1999, Johnson & Foote 1988 and
Sudbery 2020. For revision 2, the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-56, §1 (access and licences), §4
(inverse pairs), §7 and §8.1. Access here is survey- and register-mediated,
not a fresh primary-source read: HaRe in full, Fowler's cards and Vittek's
one-line intent in summary, Kerievsky and Beck by name. The added quotations
are the register's, which it checked against its saved source texts; each is
a short attributed quotation within the summarise-only terms the register
records (§1). Revision 1 quoted no primary text beyond the survey's term
"tramp data". No permission to reproduce primary prose, code or figures is
inferred from survey or register access.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-31
and §1. Access was full for Moseley & Marks's paper. The quotations are the
register's, which it checked against its saved source texts. The paper is
summarise-only, and nothing here adapts its wording. The criterion's name gave
no alias, and it preserves nothing: the write order stays this entry's
preservation condition.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-52,
with the register's §1, §4.9, §5.1 and §5.3. Access was full for Jerzyk &
Madeyski's catalogue. The quotations are the register's, which it checked
against its saved source texts. The catalogue's entry text is MIT-licensed
and may be adapted with its copyright notice; it is briefly quoted here and
not adapted. Hidden Dependencies names a situation, not this entry's
mechanism, so it gives no alias. The record's other sources, and what was not
adopted, are in the evidence register's disposition for CS-52.

A second catalogue-smells merge used the same register's CS-21, with its §1,
§4.9 and §5.2. Its access was open for the publisher's excerpt of Fowler's
chapter 3 and for the sample pages of the first edition, and full for Jerzyk
& Madeyski's catalogue, whose statement the register reports without a
quotation. Fowler's text is summarise-only. Each is paraphrased here and
none is quoted or adapted, and the quotations are in the evidence register's
disposition for CS-21. Tramp Data and Global Data name a situation, so
neither gives an alias. The record gives `dependency-tangle`, this entry's
route, for the hidden input, and no route is added.

**Lifecycle/trial rationale.** Active after revision 3's admission;
untested because no actual application of this entry has been recorded.
Known uses of this exact entry: none. The source-reported refactoring remains source evidence only.

**Admission record.** Revision 1's author and admitter was the commissioned
seed session `seed-dependency-tangle-k143`, under the repository owner's scope
grant for the seed catalogue (`strategy-catalogue-k29`). Revision 2's author
and admitter was the commissioned admission session
`test-seams-inputs-and-delegation-k219`, and revision 3's is
`test-seams-inputs-and-delegation-k222`, integrating review
`test-seams-inputs-and-delegation-k221`; both under the repository owner's
commission for the catalogue's admission leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support. Rationale: the full
entry was read against the entry form; the `either` answer follows because a
hidden input, local or global, may be one-way or looped and the move applies
to both; the running-total near miss fails the write-order (preservation)
condition, because its subtotal read needs writes the section's own helper
makes after the caller would supply the value, distinct from the contrast,
which fails the route's first clause because no boundary is obstructed. The evidence register
holds the record.

**Revision record.** Substantive revision 2 (CM-56) widens the title,
entanglement, predicate, signals and Application from one unit's
temporaries, threaded parameters and fields to static and global variables
and a nested definition's free variables. It adds callee, typing and closure
preconditions; stale-read, concurrency and construction-time clauses with a
matching falsifier; an effectful-service contraindication; the inverse's
condition and name; the global's remaining readers and the wrapper in the
obligations; the wrapper-retirement boundary in the Transition; an invented
outside-variable case; and a corrected statement of what the contrast
tests.
Substantive revision 3 integrates review
`test-seams-inputs-and-delegation-k221`. F3: the Transition's stopping state
now admits the partial migration it permits, with the wrapper as the only
implicit supplier and each migrated caller an explicit one, agreeing with the
obligation rows. F4: the running-total near miss now fails the write-order
condition as revision 2 states it, through a subtotal read that needs writes
made during the call, and says that a total read on entry and written on exit
is the move; the cost sentence follows.
Revision 1 was the first admitted text. An editorial change by
`test-seams-dependency-breaking-k220` linked the now-admitted seam entry
(CM-57) in the Recorded, not adopted paragraph, as the home of Feathers's
Parameterize Constructor and Parameterize Method; no claim changed. An
editorial change by `forces-effects-and-verification-k265` merged the
catalogue-forces register's CF-31 as evidence for the Forces and the Agent
premise, with no alias, and re-attributed the Forces' synthesis note to the
catalogue-moves register; no claim changed. An editorial change by
`smells-dependency-surface-k324` merged the catalogue-smells register's CS-52
as evidence, with no alias, signal, contraindication, cost, route or
relation. Jerzyk & Madeyski's sentence on a global variable is consistent
with the third signal, and their mark that global data is antagonistic to
tramp data and to a long parameter list with the tramp-data
contraindication, the Forces and the Costs, and no more. No claim changed.
Consumers
identify this text by its enclosing VCS commit or export digest.
An editorial change by `smells-invariants-k329` merged the catalogue-smells
register's CS-21 as evidence, with no alias, signal, contraindication, cost
or route. Fowler's description of global data is consistent with the first
precondition's statement for a global, and a smell catalogue's statement
that tramp data can come from removing global data with the Costs' last
sentence, and no more. An exception of Fowler's first edition, for a larger
object on which the called object would come to depend, is recorded as not
adopted as a contraindication. No claim changed.

**Agent premise.** The human-era premise is that long parameter lists are hard
to read and tedious to change, so they are kept short and shared fields are
tolerated. An agent may read and update long signatures cheaply; whether that
makes explicit inputs cheaper or merely hides tramp data in machine-edited
code is a hypothesis for the trials. Cheap editing does not change the
write-order obligation. Likewise, a part that reads a global obliges a reader,
human or agent, to find every writer before trusting its input; declared
parameters shrink what must be read, which is a hypothesis for the trials.

## Examples

**Invented positive case.** A payroll class computes gross pay, then deductions,
in one long method; the deduction steps read three temporaries the gross-pay
steps left behind. Replace two temporaries with queries over the employee's
record and pass the third, the gross amount, as a parameter. The deduction
calculation can then be extracted and checked with fixed gross amounts. Test
that net pay is unchanged on recorded payslips before accepting it.

**Invented positive case, outside variable.** A single-threaded command-line
tool sets a module-level region once at start-up from its configuration, and
its tax function reads it; a new batch command needs tax for many regions in
one run. The region becomes the function's parameter, and the existing
command reads the configured region and passes it. Nothing writes the region
after start-up, and neither the function nor its rounding helper, which now
takes the region from the function, wrote it before reading, so the passed
value is the one the function used to read. The logging code still reads the
module-level region and is listed as its remaining reader. Test that tax is
unchanged on recorded runs before accepting it.

**Invented contrast.** A rendering helper reads a colour theme from a field set
once at construction and used by every method. Passing the theme through every
call would add a parameter to thirty methods and to every layer between the
application and the helper, although no split is planned and nothing ever
writes the field again. Unlike the near miss, which meets the route's first
clause and fails write order, this fails the first clause: no candidate
boundary is obstructed, and the parameters would spread knowledge for
nothing. Leave the field.
