---
id: inline-a-wrong-abstraction-into-its-callers
substantive-revision: 4
title: Inline a wrong abstraction into its callers
kind: inverse
entanglements: [over-split]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [the wrong abstraction, duplication is cheaper than the wrong abstraction, go back, inline the shared abstraction]
conditional: [transition, requirement]
---

# Inline a wrong abstraction into its callers

Adapted from row C67 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK9.3. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

Several callers share one function, class or module because their code looked
alike. Since then each caller's needs have moved, and the shared code has
grown parameters, flags and conditionals so that every caller can select its
own behaviour. The callers now know the abstraction's options, and a change for
one caller edits branches that the others never take. The move inlines the
abstraction back into each caller, deletes what that caller does not use, and
lets the copies stand until a real shared decision reappears. Metz's statement
of it: "When the abstraction is wrong, the fastest way forward is back" (Metz
2016, via DM-A §2.3). What was shared was code, not a decision.

Where the abstraction, every option it offers and every guarantee it gives
across its callers were never part of a published interface, so that every use
is inside the change, deleting it removes no promise. Where any of them is
published, as a library function another package may call, the cases differ.
Deleting a published abstraction, removing one of its published options, or
ending a published guarantee that it gave across its callers stops the owner
delivering a published outcome, whether or not a known consumer still calls it:
publication and the current consumer inventory are different facts. That branch
earns no preservation credit, and proceeds only once its [requirement
change](#requirement-change) record is complete. Keeping the abstraction
offered keeps only what it still offers unchanged: a published option removed
from it, or a published guarantee that its copies no longer give, is dropped
all the same.

The evidence is a practitioner's essay and the reversals of advocates, in one
survey's corpus. The row names copy-paste bugs as its cost, and the survey's
premise audit records that duplication may spread faster under agents, on
partial evidence and as a hypothesis (DM C67, DM-A §5.8).

## Selection

**Entanglement.** An invented notification module has one
`send_notification` function, shared by the signup flow, the billing flow and
the weekly digest. It began as one message template. It now takes `urgent`,
`digest`, `legacy_format` and `skip_dedupe`, and its body branches on them.
Signup passes two of the four, billing another two, the digest a third pair.
Each new flow adds a flag, and a change to the billing wording edits a function
that the other two flows read through.

### Route: over-split

**Choose when:** A shared abstraction is used by a small number of named
callers. Each caller uses a different subset of its options, added as
parameters, flags or conditionals as their needs diverged. No decision is
common to the callers' changes: a change for one caller need not change the
others' behaviour. Duplicating the abstraction into each caller, after each
copy drops what that caller never uses, is tolerable. Check [the
preconditions](#conditions), especially the diverged-needs and no-shared-
decision conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The pile-up trigger, inlining into every caller, and re-extracting later
are DM C67 (Metz 2016, via DM-A row 59). The conditions that no decision is
common to the callers and that the duplication is tolerable are synthesis from
the row's cost and the source's own reversals.

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `over-split` question asks whether the current
units share one changeable decision or invariant. The move applies when they
do not: the callers share code, and the flags and conditionals are the trace
of their needs diverging. Where the callers do share a decision that changes
for all of them, the shared abstraction is the right owner, and
[hiding the decision behind one owner](entry-hide-a-changeable-decision.md) or
[splitting the abstraction by its reasons for change](entry-split-by-reason-for-change.md)
applies. The entry is retrieved from the `no` stream, and a reader who cannot
settle the question reads it in the `unknown` stream beside those.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. The abstraction's behaviour is held by one
owner today; afterwards each caller owns its own copy, so a responsibility under
one owner is divided among several. The current-unit regroup alternative is
owed: keep the abstraction with the callers whose use it still fits, under one
owner, and inline it only into the callers that have diverged.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `over-split`: a shared function's parameter list or conditionals have grown
  with each new caller, and each caller uses a different subset.
- `over-split`: a change for one caller has to be made in the shared code
  behind a flag, with care not to disturb the callers that never take it.
- `over-split`: the shared code's name no longer says what any one caller does
  with it, and callers pass values only to switch parts of it off.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each caller's use has diverged, shown by the options each one passes and the branches it never reaches | Well-formedness | Tabulate the callers against the flags and conditionals. If every caller uses the same path, the abstraction is not wrong, and the parameters are noise to remove another way |
| No decision is common to the callers' behaviour: a change to it would not have to reach all of them | Quality | Name what the callers still do identically, such as a format, a rule or a calculation, and ask whether it changes for one reason. If it does, that is the shared decision: keep it in one owner and inline only the rest |
| The callers are few, and each copy is small once its unused branches are deleted | Quality | Count the callers and sketch each copy. Many callers turn duplication into many places to fix, which is Carmack's copy-paste cost (DM C67), so use the regroup or another mechanism |
| Each caller's observable behaviour is preserved | Preservation | Run each caller's tests on the same inputs before and after its copy replaces the call, including the error paths that the flags selected |
| The abstraction, and each option it offers, may be removed where published | Authority | Name the abstraction's owner and, from its interface's own statement and not from the consumer search, whether the abstraction and each option are published. Name also each guarantee the abstraction gives across its callers, such as one deduplication or one audit point, and whether it is published. Where any published element will be removed, or a published guarantee will stop holding across the callers that use copies, the owner decides and the [requirement change record](#requirement-change) is completed first, even when every known caller has moved or none is known. Where every published element stays offered unchanged and every published guarantee still holds, or none was published, record that finding |
| The owners of the callers accept owning their copies | Authority | Where callers belong to different teams, each team's acceptance, and a named owner for the trigger that reunifies the copies |
| The trigger for re-extracting a shared decision is stated | Quality | Record what would show a real decision reappearing, such as the same fix required in two copies. Without it the copies drift silently, and the move has converted an abstraction problem into a duplication problem |

**Contraindications and alternatives.** If the callers still share one
changeable decision, hide it behind its owner and keep the callers separate:
[hide a changeable decision](entry-hide-a-changeable-decision.md). If the flags
each correspond to a different reason for change, so that the abstraction holds
several decisions, [split it by reason for
change](entry-split-by-reason-for-change.md) rather than copying it. If some
callers still fit the abstraction and others do not, inline it only into the
diverged ones and compare keeping it with the callers it fits, under one owner
(the regroup in Relations). Keeping it is merging's move only where merging's
whole predicate holds for the abstraction and those callers: at least one of
its two-sided tests met by a recorded observation or a stated scenario, the
reason the units were separated no longer holding, with no isolation, trust,
scaling or independent-ownership need keeping them apart, no other consumer
depending on them staying apart, and a merged unit that joins no larger
coupled cluster. That the callers still fit it, or that one owner can serve
them, settles none of those. If the callers are many, or the
copies would be large, the duplication cost dominates: keep the abstraction
and remove the callers' need for options by redrawing it (unlinked; no admitted
entry). If no observation supports divergence, leave the abstraction.

**Near miss.** An invented reporting module has a `render_table` function with
`compact`, `with_totals` and `for_print` flags, shared by five reports. It
looks like the entanglement: many flags, each report using a subset. But every
report must display money the same way, and the display rule changes with each
tax rule revision, reaching all five. The flags select layout only. The
distinguishing fact is the no-shared-decision condition: the callers do share
one changeable decision, the formatting, and inlining would copy it five
times. Keep the shared code for the formatting, and inline only the layout
options.

**Forces.** Each caller reads and changes one small piece of code that does what
it needs. The price is what DM names: the duplication tolerated, copy-paste
bugs, and the loss of one place to fix a real shared defect. Advocates of the
abstraction have reversed themselves in print: "My code traded the ability to
change requirements for reduced duplication, and it was not a good trade"
(Abramov 2020, via DM-A §4.1). The disagreement is over how soon to tolerate
duplication, and no measurement settles it.

## Application

1. List the callers and, for each, the options it passes and the branches it
   reaches. Name what all callers still do identically. From the abstraction's
   own interface, state whether it, each option and each guarantee it gives
   across its callers are published.
2. Decide the scope. Where a decision is common to all, keep only that in
   shared code; where some callers still fit the abstraction, keep it for them
   (the regroup).
3. For one caller at a time, paste the abstraction's body into the caller, fix
   the flags to that caller's values, delete the branches they make dead, and
   rename what is left in the caller's terms. Keep that caller's behaviour
   identical after each step.
4. Where the abstraction was never published, delete it once no caller uses
   it; a caller outside the change keeps it in place, as the transition says. Where it, or an option, is published, deleting it or the option drops
   it, and where a published guarantee across the callers would stop holding,
   inlining drops that guarantee: the requirement record drops it with the
   owner's decision first, even when every known caller has moved or none is
   known. Until then it stays, unchanged, for any consumer, and a caller that
   still needs the guarantee keeps using the abstraction.
5. Record the reunification trigger named in the preconditions, and where the
   copies' shared origin was, so that a later reader can tell a reappearing
   decision from a coincidence.

**Transition (conditional field).** Where the abstraction is used by consumers
outside the change, such as another package or a published library function,
keep it in place for them until each has moved to its own copy or agreed to keep
using it. Callers inside the change move one at a time; after a caller has
moved, the abstraction is unchanged for those that remain. The supported
stopping states are the abstraction kept for the callers that still fit and
inlined into the rest, or removed. The end condition says when the owner may
remove it or an option: a consumer inventory shows that no consumer uses it, and,
where it or an option is published, the requirement record that drops it is
complete with the owner's decision. Removing a published abstraction or option
drops it whoever has moved, so the inventory never decides whether a record is
owed. The copies'
owners are the temporary owners of the reunification trigger.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move removes the
abstraction, or an option it offers, from a published interface, such as a
library function another package may call, or ends a guarantee that the shared
abstraction gave across its callers and that was published, such as one
deduplication, one audit point or one shared rate limit. It is mandatory even when every known
caller is inside the change, has moved, or none is known, since the promise was
published whoever currently calls it. Where the abstraction, its options and its cross-caller guarantees were never
published, or every published one of them stays offered unchanged, record that
finding instead and leave the rest empty. Keeping the abstraction does not
exempt a published option removed from it or a published guarantee its copies no
longer give. Keep the record with the campaign's requirement
record, apart from the decomposition work, so that removing a function does not
pass for a simplification.

- **Current promise:** the published abstraction, with each option and what it
  guarantees to its callers, including each guarantee it gives across them.
- **Proposed revision:** the abstraction, or each option, named as removed, and
  each cross-caller guarantee that no longer holds across the callers using
  copies named as dropped, with what the callers hold instead.
- **Classification:** whether each removed or dropped element is a required
  user outcome, an external compatibility constraint, an incidental choice or a
  proposed revision, and the evidence. Calling an element incidental does not bypass its
  owner: any still-published element needs the owner's decision. Only an
  evidenced never-published incidental choice, or an authorised revision, lets
  this branch proceed.
- **Affected consumers:** each known consumer that calls the removed element or
  relies on the dropped guarantee, and whether it can use its own copy instead; or the finding that none is
  known, which does not retract the promise.
- **Authorising owner:** the party who owns the abstraction's published
  interface, and the recorded decision. The branch stays a proposal until that
  decision exists.
- **Alternatives that keep the promise:** keep the abstraction for the
  consumers and callers that still fit it, inlining only into the diverged ones
  (the regroup), which holds only for the elements and guarantees that stay
  unchanged for them; keep a published option in place; or leave it as it is. Register these as alternatives before the
  revision is chosen.

## Result

**Contracts.** Each caller holds the code it needs, in its own terms, with no
options it does not use. There is no shared function whose parameters name the
callers' differences, except a published one that stays offered to consumers or
callers that still fit it. The reunification trigger names where a shared decision
would return.

**Preserved obligations.** Preserve each caller's observable behaviour, and
every published element while it stays offered. A published abstraction or
option that is removed is not preserved; it is dropped, as the last row says.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Behaviour each caller selected with flags | Moved into the caller as straight-line code | The caller's tests on the same inputs, including flagged error paths |
| Knowing the abstraction's options | Removed from every caller: no caller passes or reads them | No caller mentions a removed option |
| Keeping the same behaviour consistent across callers | Dropped for what the callers do not share, and, where a cross-caller guarantee was published and no longer holds across the callers that use copies, even if the abstraction stays offered to others, on the owner's recorded authorisation with no preservation credit; retained where a shared decision remains in one owner | The named common behaviour still has one site |
| Offer the abstraction, and each of its options, to consumers outside the change | Where never published, removed with its last use inside the change. Where published and kept unchanged for callers that still fit, unchanged; a published option removed from the kept abstraction is dropped as below. Where published and removed, dropped on the owner's recorded authorisation with no preservation credit, whether or not a known consumer remains | The abstraction's published interface; the consumer inventory; the requirement record where one was dropped |
| Reunifying a shared decision that reappears | Introduced for each copy's owner, discharged by the recorded trigger | The trigger fires on a test change made to two copies |

**Costs and failure modes.** The duplication the row tolerates; copy-paste bugs
(Carmack, via DM C67), where one fix is applied to one copy and not another;
copies that drift without a trigger; and a lost single place to fix a real
shared defect. Where the callers are many, the cost dominates. The survey
records the hypothesis that agents spread duplication faster than people do
(DM C67, DM-A §5.8), which raises the cost of leaving copies unreconciled. Removing a published
abstraction or option, or ending a published guarantee across the callers,
drops it, even where no consumer is known to call it.

## Check and recovery

Check **preservation** by running each caller's tests on the same inputs before
and after its copy replaces the call, including the paths a flag selected.
These are proposed checks, not results.

Check **improvement** with a recorded change for one caller: does it now touch
that caller's code only? Falsifiers include a change that must be made in
several copies at once, a caller that gains a flag again, a copy that no owner
recognises as its own, a defect fixed in one copy and found later in another,
and a published
abstraction, option or cross-caller guarantee removed with no requirement
record because no caller was found, including an option removed from an
abstraction that stays offered.

**Inverse/recovery.** Extract the shared part again once the reunification
trigger fires and a decision common to the copies is named: [hide a changeable
decision](entry-hide-a-changeable-decision.md) is the entry for it. That is the
"re-extract later" of the source, and it is a redesign with a named decision,
not a reversal of the paste. Recovery is safe while the copies are still
recognisable; after they drift, forward repair through a named shared decision
replaces reversal. A published abstraction, option or guarantee that was dropped returns only by
a new decision of its owner, not by this recovery.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | The callers share one decision that changes for all of them |
| `alternative-to` | [Split by reason for change](entry-split-by-reason-for-change.md) | The flags mark different reasons for change inside the abstraction |
| `alternative-to` regroup | Keep the abstraction with the callers it still fits, under one owner ([merge units that change together](entry-merge-units-that-change-together.md)), and inline it into the callers that diverged | Some callers still use most of the abstraction, and one owner can serve them |
| `inverse-of` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | The abstraction is the owner such an entry created for a decision that then proved not to be common |
| `inverse-of` | [Unify variants into a general unit](entry-unify-variants-into-a-general-unit.md) | The abstraction is the general unit such an entry created, and the callers' needs have since outgrown its points, so that it grew options and no decision is common to their changes |
| `alternative-to` | Baseline: leave as is | The flags are few, stable and safe, or divergence is forecast rather than observed |

## Evidence

**Origin.** Adapted from the combined research's C67 transformation. The
routing predicate, preconditions, near miss, cases, transition, requirement
branch and field structure are our synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| When an abstraction is wrong, the way forward is back: inline it into its callers and re-extract later | DM C67 and DM-A §2.3 and row 59 report Metz 2016 (R/A: a practitioner's essay; the survey quotes it and does not report a measurement) |
| Parameters and conditionals piling up in a shared abstraction is the trigger | DM C67 (Metz 2016, via DM-A row 59) |
| Duplication breeds copy-paste bugs, so the move fails where callers are many | DM C67 and DM-A row 59 report Carmack (R); the survey gives the cost and failure statement, with no case |
| Advocates of abstraction have reversed themselves: a Strategy pattern where a conditional was simpler; reduced duplication traded against the ability to change | DM-A §4.1 reports Kerievsky (draft preface) and Abramov 2020 (R). Two self-reports |
| Duplication may spread faster under agents, and wrong abstractions get copied | DM C67 and DM-A §5.8 (partial evidence: GitClear, a vendor, by time trend only; SWE-bench; hypothesis). DM-A §5.6 adds OpenAI's report that agents replicate patterns already in the repository (R) |
| **Recorded, adjacent evidence:** studies of code clones, two of which the catalogue-smells register proposes for the choice between unifying and the entries that undo it | Kapser & Godfrey 2008: one author judged sampled clone pairs in two C systems, and judged as many as 71% of them good for maintainability; the share varied with the reason for the copy. Rahman, Bird & Devanbu 2012: the great majority of bugs were not significantly associated with clones (four open-source projects; the register read the abstract and the conclusion). Via the catalogue-smells register, CS-07 (M). The register proposes these two as adjacent evidence that duplication is often the cheaper state, and says that neither measures this move. They are of copies that exist. They say nothing of a shared abstraction whose options grew as its callers' needs diverged, or of what followed when one was inlined, so they show no clause of the route and are credited to no field. The Forces say that no measurement settles how soon to tolerate duplication, and that stands: neither study measures it. A third study, Wagner et al. 2016, found faults in 17% of clones that had already changed inconsistently, with no control for size. The nearest field is the copy-paste bugs of the Costs, a fix applied to one copy and not another. The record does not say what the faults were, so the finding is recorded beside that cost and graded against no field. The route, the preconditions and the Forces are unchanged. The sources' sentences are in the evidence register's disposition for CS-07 |
| The no-shared-decision, tolerable-duplication and reunification-trigger conditions, the report-table near miss and the `no` routing answer | New synthesis from the row's cost and failure statements |
| The requirement trigger on publication of the abstraction rather than on the consumer inventory; the transition's end condition, which says when the owner may remove it and never whether a record is owed; the authority precondition, Application step 4, the obligation row and the falsifier that carry them | New synthesis. The branch applies the pattern settled by `seed-contract-weakening-k142`, as in `give-peers-a-higher-level-owner`, and `replace-inheritance-with-delegation` revision 2 |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

Every mechanism source is one survey's corpus and advocacy-level or reported
practice; no source measures whether inlining a wrong abstraction pays off.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.9 row C67; the underlying survey
`docs/research/decomposition-moves-a.md` §2.3 (the wrong-abstraction trigger),
§4.1 (Kerievsky and Abramov), §5.6 and §5.8 (agent duplication) and row 59 of
its move table. Access is survey-mediated, not a fresh primary-source read. No
primary text is quoted beyond short phrases the survey quotes.

A catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-07,
with its §4.4. That register's §1 and §9 give each source's access; it read
Rahman, Bird & Devanbu 2012 by its abstract and conclusion. The new row
quotes nothing; the sources' sentences are in the evidence register's
disposition for CS-07. No alias. The register files CS-07 under
`shared-decision`, which is not this entry's route, and no route is added.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Revision 1's author was the commissioned seed session
`seed-merge-moves-k166`, and its admitter the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Revision 2's author and admitter is `publication-scoping-facade-retirement-a-k545`,
acting under the repository owner's commission for the catalogue's maintenance
leaves (`catalogue-breadth-k20`). Revision 3's author and admitter is the
integration session `publication-scoping-facade-retirement-a-k556` under the
same commission, after the review `publication-scoping-facade-retirement-a-review-k555`
read revision 2. Independence: **self-admitted**: each
revision's author and admitter are one session, so admission supplies no
independent support. The `requirement` field is triggered by the branch that
removes a published abstraction or option, triggered by publication, not by the
consumer inventory. Rationale: the full entry was read against the entry form; the `no` answer follows because the entry applies where
the callers share no changeable decision, with the `yes` case sent to the
hide-a-changeable-decision entry; the report-table near miss tests the
no-shared-decision (quality) condition, distinct from the contrast's
tolerable-duplication (quality) condition on the number of callers. The
evidence register holds the record. Author and admitter of revision 4: the maintenance session `merge-imperative-b-k579`, a child of `merge-inverse-whole-predicate-k242`, acting under the repository owner's commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf, self-admitted in the same way.

**Revision record.** Substantive revision 3 repairs the review's F2
(`publication-scoping-facade-retirement-a-review-k555`). Revision 2's exemption
accepted "the abstraction stays offered" by itself, so a published option could
be removed from an abstraction that stays, and a published cross-caller
guarantee could stop holding across the callers using copies, with an empty
record. The introduction, the authority precondition, Application steps 1 and 4,
the field's exemption, Current promise, Proposed revision, Classification,
Affected consumers, the regroup alternative, the obligation rows, the falsifier,
costs and recovery now qualify retention per published element: a kept
abstraction keeps only what it offers unchanged. Routes, questions, predicates,
aliases and relations are unchanged. Revision 2 repaired the publication scoping
(`requirement-branch-publication-scoping-k223`, its classification record
`docs/catalogue-evidence/requirement-branch-publication-scoping-k223.md`). The field also covers a published guarantee that the shared abstraction gave across its callers. The
entry declared no `requirement` field, though its final stopping state removed
a published library function "once no caller remains", which drops a published
abstraction on an inventory basis. It now declares the field, scoped to the
branch that removes a published abstraction or option. The introduction, a new
authority precondition, Application steps 1 and 4, the transition's end
condition, the obligation rows, the costs, the falsifiers and the recovery state
the same test: publication triggers the record, whoever currently calls the
element, and the inventory says only when the owner may remove it. An
abstraction that was never published, or that stays offered, drops nothing and
needs only the finding. Revision 1 was the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `variation-unify-and-specialise-k230` linked the now-admitted
unify-variants-into-a-general-unit entry (the catalogue-moves register's
CM-04) as an `inverse-of` row. `variation-unify-and-specialise-k235`
restated its condition, integrating review
`variation-unify-and-specialise-k234` F5: the row holds where the
abstraction is a general unit that entry created and the callers' needs then
outgrew it, which this entry's predicate (diverged options, no decision
common to the callers' changes) already covers, as its row to hiding does;
it does not follow from look-alike code alone. No claim changed. An
editorial change by `smells-duplication-and-shared-code-k328` recorded
studies of code clones, two of which the catalogue-smells register's CS-07
proposes for the choice between unifying and the entries that undo it, as
adjacent evidence credited to no field. No alias, relation or route was
added. No claim changed. Substantive revision 4, by `merge-imperative-b-k579` under `merge-inverse-whole-predicate-k242` (classification record `docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material: the contraindication said that where some callers still fit the abstraction and others do not, the answer is to use the regroup, inlining only into the diverged ones, on a fact that is none of merging's tests and with no hand-over. It now compares keeping the abstraction with the callers it fits, lists that entry's whole predicate and says that the callers still fitting it, or one owner being able to serve them, settles none of the conditions. The typed regroup row, the preconditions cell that names the regroup, Application step 2, the Boundary effect and the invented contrast, which nominate or apply the regroup, were read and left. The routes, preconditions, near miss and other relations were read and left, and no quotation was added. Revision 3 had no recorded application, so no exposure is carried.

**Agent premise.** The human-era premise is that a person who sees a duplicate
pays for the wrong abstraction, so duplication should be tolerated until the
right abstraction is clear. If an agent copies the patterns it finds, a
tolerated duplicate becomes a template for the next change, and a wrong
abstraction is copied too (DM-A §5.8, §5.6). That strengthens the
reunification-trigger and few-callers conditions, and it makes the trigger a
recorded check where a person would rely on noticing. The direction is a
hypothesis for the trials.

## Examples

**Invented positive case.** In the notification module above, the three flows
share only the act of enqueueing a message. Signup passes two flags, billing
two others, and the digest a third pair, and no change to one has ever needed a
change to another. Inline the function into each flow, fix the flags to that
flow's values, and delete the dead branches. Each copy is about a dozen lines.
Record that the reunification trigger is the same fix being needed in two of
them, and keep only the enqueue call as shared code. The module's interface
states that its published operations are the three flows' own, and that
`send_notification` is internal, so the abstraction was never published and the
requirement record states that finding.

**Invented contrast.** A `normalize_address` function has accreted flags for
four callers, which pass different subsets. Unlike the near miss, no
formatting decision spans the callers, and each really has diverged. The
tolerable-duplication condition fails instead: twenty other callers use the
same function with the default options and would all need a copy, and a fix to
address normalisation would have to be made twenty times. Keep the abstraction
for the twenty and use the regroup: inline it only into the four that diverged.
It
stays offered with its options unchanged, and none of its published promises
depends on the four callers using it, so nothing published is dropped.
