---
id: inline-a-function-into-its-only-caller
substantive-revision: 2
title: Inline a function into its only caller
kind: inverse
entanglements: [over-split]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [inline a function, inline method, inline single-call functions, inline code paths, inline function, unfolding]
---

# Inline a function into its only caller

Adapted from row C65 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK9.1. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

A function is called from exactly one place, and the reader who wants to know
what the caller does must open the function to learn which state it changes
and in what order. The move pastes the body into its caller, so the sequence
and its state changes are read in one place. Its argument is about
visibility of state, not size: "Most bugs are a result of the execution state
not being exactly what you think it is", and "If a function is only called
from a single place, consider inlining it" (Carmack 2007, via DM-A). The cost
DM names is the name the function carried, and the row's stated failure is a
function with several callers.

The evidence is thin. It is one practitioner's report, in one survey's corpus,
against an equally advocated opposite view; the survey records that nothing
has measured which is better (DM-A §11, "How small should units be?"). The
entry therefore carries narrow conditions and states the disagreement.

## Selection

**Entanglement.** An invented order-processing routine calls
`apply_discounts`, a function with one call site. It reads the order, changes
a running total and marks coupons as used. To know what the total is when the
routine goes on to add shipping, a reader must open `apply_discounts` and
follow which coupons it consumed. The function's name says what it does but not
what it changed, and it was extracted only to shorten the routine.

### Route: over-split

**Choose when:** A named function has exactly one call site in the whole scope
that can reach it. Following the caller's behaviour requires knowing what the
function changes and in what order, or the function only names a block of the
caller's steps and hides no decision. The function is not the place a named
contract, a test or a separately changing decision lives. Check [the
preconditions](#conditions), especially the single-caller scope and the
hidden-decision conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The single call site trigger, the state-visibility result and the
failure for several callers are DM C65 (Carmack 2007, via DM-A row 57 and
§2.3). The hidden-decision and contract conditions are synthesis from the
row's "lost name" cost.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `over-split` question asks whether the current
units share one changeable decision or invariant. Where the function changes
state the caller then depends on, caller and function share the order and
state of those changes as one invariant, and inlining puts it under one reader:
the `yes` branch. Where the function only names a block of steps and hides
nothing the caller depends on, the two share no decision and the boundary only
costs a jump: the `no` branch. No supported implication ties the move to one
answer.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. Merging a function into its only caller brings
responsibilities under the caller and separates none from its current owner, so
the current-unit regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `over-split`: to follow a caller, a reader opens a function used once and
  finds state changes the caller's later steps rely on.
- `over-split`: a defect was traced to an assumption about what a called
  function had already changed.
- `over-split`: a function was extracted only to shorten its caller, and its
  parameters are the caller's locals.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The function has one call site across everything that can call it | Well-formedness | Search the whole exposed scope: other modules, tests that call it directly, reflection, exported names. A second caller, or a plausible one already scheduled, removes the entry's premise (DM C65: fails for several callers) |
| The function does not hide a decision that changes for its own reasons | Quality | Ask whether the function's body varies with a policy, a formula or an external format that has its own change history. If so the boundary hides something, and inlining buries it |
| No test, contract or name outside the caller depends on the function's separate existence | Preservation | List tests that call it directly and any specification that names it. A tested unit is a contract, and inlining drops it; move those checks to the caller's operation first |
| The inlined caller's behaviour, including error paths, ordering and local names, matches the original | Preservation | Run the caller's tests on the same inputs before and after; check that pasted locals do not shadow the caller's |
| The caller still reads as one sequence after the paste | Quality | Read the result. The argument is about visible state, so a caller whose inlined body buries its own structure has traded one hidden thing for another |
| The function's owner agrees | Authority | Where the function sits in code another team owns, the change is theirs to accept |

**Contraindications and alternatives.** If the function has several callers,
inlining duplicates its body and the copies may drift; keep it, and if the
trouble is its hidden state changes, [separate the calculation from the
effects](entry-separate-calculation-from-effects.md) so that its inputs and
outputs are explicit. If the function hides a decision that changes for its own
reasons, [hide it behind one owner](entry-hide-a-changeable-decision.md) and
keep the boundary. If the caller and the function are units in a larger sense,
and a common change touches both, that is one of the tests of [merging units
that change together](entry-merge-units-that-change-together.md), and that
entry's whole predicate decides: at least one of its two-sided tests met by a
recorded observation or a stated scenario, the reason the units were separated
no longer holding, with no isolation, trust, scaling or independent-ownership
need keeping them apart, no other consumer depending on them staying apart, and
a merged unit that joins no larger coupled cluster. A common change does not
show that nothing keeps the units apart. If no observation supports either
direction, leave the function: the small-function view has as much documented
support as this one.

**Near miss.** An invented invoicing routine calls `round_for_currency`, a
function with one call site, which applies a rounding rule that finance revises
each year. It looks like the entanglement: one caller, and a reader must jump
to learn what the total becomes. But the rule changes for its own reasons and
is owned by finance, and the routine changes for others. The distinguishing
fact is the hidden-decision condition: the function's boundary hides a
decision that changes on its own, so inlining would scatter that rule through
the caller. Keep the function and give it an intention-revealing contract.

**Forces.** State changes and their order are visible in one place, and one
fewer name exists to look up. The price is what DM names: a lost name. The
caller grows, its parts can no longer be tested apart, and a paste that hid a
decision worth naming makes the next reader's job harder. The survey's
opposite side holds that short functions doing one thing are the aim, and the
two are unreconciled by measurement.

## Application

1. Confirm the single call site over the whole exposed scope and record what
   the function reads and changes.
2. Move any test that calls the function directly to a test of the caller's
   operation, so its case survives the removal.
3. Paste the body at the call site, in order, renaming locals that would clash,
   and keep the behaviour of each path the same.
4. Where the function's name carried meaning a reader needs, keep it as a
   comment or a marked section in the caller. This is our synthesis for the
   lost-name cost, not the source's remedy.
5. Delete the function and confirm no other reference remains.

## Result

**Contracts.** The caller holds the sequence and its state changes in one body.
No function remains to be called from elsewhere; a second caller, if it
appears, must extract the body again.

**Preserved obligations.** Preserve the caller's observable behaviour.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Order and state changes of the body | Moved into the caller, where a reader sees them with the caller's other steps | Read the caller's trace before and after; the caller's tests on the same inputs |
| The function's own contract and tests | Dropped as a separate contract; its cases move to the caller's operation | Each moved case still passes against the caller |
| A name for the block | Removed as an identifier; optionally retained as a comment | Nothing else refers to the removed name |
| Keeping the caller understandable at its new length | Introduced for the caller's owner | A reader can follow the caller in one pass; structure inside it is marked |

**Costs and failure modes.** A lost name (DM C65); a larger caller; a function
that later gains a second caller must be extracted again, and a copy pasted into
the second site in the meantime can drift. A paste that buried a changeable
decision. The row records a "possible conflict with other modularity rules"
(DM-A row 57), which our synthesis reads as the small-functions view above.

## Check and recovery

Check **preservation** by running the caller's tests, and any moved test, on
the same inputs before and after, including error paths. These are proposed
checks, not results.

Check **improvement** with one recorded question a reader had to answer about
the caller's state: can it now be answered from the caller's body alone?
Falsifiers include a question that still needs another function, a defect from
the same assumption that recurs, and a change to the function's decision that
now lands in several places in the caller.

**Inverse/recovery.** Extract the pasted body back into a function, from the
section marker kept in step 4. Recovery is cheap while the paste has not been
mixed with other edits. The extracted function's purpose should be a decision
or contract, not only a shorter caller.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Separate calculation from effects](entry-separate-calculation-from-effects.md) | The function has several callers and the trouble is its hidden state changes |
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | The function hides a decision that changes for its own reasons |
| `alternative-to` | [Merge units that change together](entry-merge-units-that-change-together.md) | The units are larger than a function and a common change touches both, which are signals for considering the merge; that entry's whole predicate decides whether to merge, and these facts do not settle its reason, consumer or cluster conditions |
| `alternative-to` | Baseline: leave as is | No observation ties the state visibility to a real question or defect |

## Evidence

**Origin.** Adapted from the combined research's C65 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited author endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Execution state not being what you think it is causes most bugs, and a function called from one place should be considered for inlining | DM C65, DM-A §1.3 and §2.3 report Carmack 2007/2014 (R: one practitioner's argument; the survey read it through a link and quotes short passages) |
| The cost is a lost name and the move fails for functions with several callers | DM C65 and DM-A row 57 (R); "possible conflict with other modularity rules" is DM-A's caveat |
| The opposite position holds that short functions doing one thing are the aim | DM-A §11 reports Martin and Fowler ("Any function more than half-a-dozen lines of code starts to smell") (A). The survey records that no measurement settles it |
| Ousterhout agrees that single-call functions and entangled methods should be combined | DM-A §11 and §1.4 report Ousterhout and Martin (A). Ousterhout and Martin also agree that over-decomposition exists |
| Agents make local moves such as inline cheap to attempt and check | DM-A §2 "Agent lens": hypothesis; the survey's two agent-refactoring results (Gautam et al. 2025; Liu et al. 2024, abstracts only) concern broader, multi-file moves |
| The move is catalogued as the stated inverse of extracting a function, and its catalogue form is broader than this entry | Fowler's Inline Function (alias Inline Method) is the stated inverse of Extract Function (2nd-ed. cards). Its first-edition trigger is "A method's body is just as clear as its name", with no single-caller restriction. HaRe's Simple folding and unfolding states conditions for each direction, and Beck's tidyings run both ways: "Don't like my extracted helper function? Inline it." Via the catalogue-moves register, CM-72 (A; Fowler and Beck summary access, HaRe full). This entry keeps its narrower single-caller scope. Its contraindication for several callers, the drift of pasted copies, is its own reasoning, and no mined source addresses it |
| Inlining also finishes another move: after a function is moved, the old one only forwards, and inlining it points its callers at the new one | Fowler, *Refactoring* 2nd ed. ch. 1: "With that done, I use Inline Function (115) to call the new function directly". Via the catalogue-moves register, CM-72 (A). The forwarder has several callers, so this use is outside this entry's route. Removing a forwarding unit is [merge units that change together](entry-merge-units-that-change-together.md)'s middle-man branch |
| Conjoined and shallow methods at their primary | Ousterhout: two methods are conjoined "if, in order to understand how one of them works internally, you also need to read the code of the other."; a shallow method is one where "Invoking a method isn't much easier than just typing in the code of the method."; and "Entangled methods can usually be improved by combining them so that all the code is in one place." (CS 190 notes and open material; summary access). Via the catalogue-forces register, CF-70 (A). Supports the first signal and the route's clause for a function that only names a block of the caller's steps, where one method is the other's only caller. The source's form is broader: it combines conjoined methods however they are called, which is outside this entry's route, as the catalogued-inverse row above records for Fowler's form |
| The hidden-decision and contract conditions, the rounding near miss and the `either` routing answer | New synthesis from the row's cost and failure statements |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

Every mechanism source is one survey's corpus and advocacy-level or reported
practice; no source measures whether inlining a single-caller function pays
off.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.9 row C65; the underlying survey
`docs/research/decomposition-moves-a.md` §1.3 (Carmack's statement of the
enemy), §2.3 (the single-call-site trigger), §2's agent lens, §11's
size question and row 57 of its move table. Access is survey-mediated, not a
fresh primary-source read. No primary text is quoted beyond short phrases the
survey quotes.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-72 and
§4. Access was summary for Fowler (cards, the free chapter 1 and the old web
entries) and for Beck's free posts, and full for HaRe. The quotations are the
register's, which it checked against its saved source texts. Both books are
summarise-only, and nothing here adapts their wording.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-70
and §1. Access was summary, to Ousterhout's open course notes and extract. The
quotations are the register's, and the material is summarise-only, so nothing
here adapts its wording. The criteria names gave no alias.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-merge-moves-k166`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**: author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows from the state-sharing and
pure-naming branches; the rounding near miss tests the hidden-decision
(quality) condition, distinct from the contrast's several-caller
(well-formedness) condition. The evidence register holds the record.
Revision 2's author and admitter is the maintenance session
`merge-imperative-a-k578`, a child of `merge-inverse-whole-predicate-k242`,
under the commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`), with no review leaf; it remains self-admitted.

**Revision record.** Substantive revision 2, by `merge-imperative-a-k578` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material:
the contraindication said that where the caller and the function are units in a
larger sense and a common change touches both, the answer is to merge them, and
the untyped `alternative-to` row to merging gave the same facts as its
condition. Each now takes a common change as one of merging's tests, the
contraindication lists that entry's whole predicate and says that a common
change does not show that nothing keeps the units apart, and the row hands the
choice to that predicate. The single-caller route, preconditions, near miss and
other relations were read and left, and no quotation was added. Revision 1 had
no recorded application, so no exposure is carried. Substantive revision 1, the
first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `moves-over-split-k196` merged the catalogue-moves register's CM-72.
It added two aliases and the catalogues' evidence, including the broader
catalogue form this entry does not adopt. No claim changed. An editorial
change by `forces-over-split-k263` merged Ousterhout's strand of the
catalogue-forces register's CF-70 as evidence for the first signal and the
route's naming clause, with no alias and without the broader form. No claim
changed.

**Agent premise.** The human-era premise is that reading a call chain is
cheap and names carry meaning. An agent that navigates by tool sees each extra
function as an extra hop and may lose the state a name conceals, which favours
inlining when the state matters (hypothesis; DM-A §5.8's premise audit says
scattering probably costs agents too). Agents also copy patterns already in the
repository, and one vendor's trend data reports copy-pasted lines rising while
moved lines fell (DM-A §5.6: R and M, attributed by time trend only), so a body
inlined here may be copied rather than re-extracted when a second caller
appears; the several-callers precondition guards this. Local moves such as this
one are cheap for agents to attempt and check (DM-A §2, agent lens: hypothesis).
The direction is a hypothesis for the trials.

## Examples

**Invented positive case.** In the order routine above, `apply_discounts`
marks coupons used, and the shipping step depends on which were used. Its
only call site is the routine, no test calls it directly, and it hides no rule
that changes on its own. Paste it into the routine, keep a comment naming the
block, and move the one direct test to the routine's operation. A reader
follows the total from start to shipping in one body.

**Invented contrast.** A `format_receipt` function is called from the checkout
routine and, in an error branch, from the refund routine. Unlike the near
miss, the function hides no decision that changes for its own reasons. The
several-callers condition fails instead: inlining duplicates the body into two
places, which then drift when a line item is added. Keep the function.
