---
id: put-new-work-in-the-new-form
substantive-revision: 1
title: Put new work in the new form only (interop instead of rewrite)
kind: enabling
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [new work in the new form only, interop instead of rewrite]
conditional: [transition]
---

# Put new work in the new form only

Adapted from row S16 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.2 in the Grove
repository), which the synthesis carries as row EK11.15. The cases below are
invented; they are neither executions nor results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to. The skill's existing-system path owns kept stopping states,
and judges whether the mixed state is a supported one.

The move leaves the old code where it is and changes where new work goes.
New work is written only in the new form: a new language, framework or
architecture. It reaches the old code across an interop seam with a stated
contract, and a gate at the entry of new work stops the old form from growing.
The mixed state is designed to last. It ends only if a separate move later
retires the old form.

## Selection

**Entanglement.** The target calls for a new form, such as a memory-safe
language or a service architecture, but the old code is large, mature and
stable. Moving it all would cost a great deal, and would put working code at
risk for returns that shrink as it ages. Meanwhile each new feature written
in the old form adds to what a full migration would have to move.

### Route: transition-obstacle

**Choose when:** The target's gain lies mainly in new work rather than in the
old code; a new feature can be written wholly in the new form, reaching old
code only through an interop seam with a stated contract; and a named owner
gates new work in the old form and accepts the mixed state as a stopping
state. Check [the preconditions](#conditions), especially where the change
concentrates and whether one feature needs only one form.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
and failure mode; the predicate adapts S16's preconditions (interoperability;
old code stable), and the one-form and gate-owner qualifications are
synthesis from S16's failure mode and ES §3.4 and §7.2.

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `transition-obstacle` question asks whether
externally held state or consumers must move to reach the target. The move
applies only where they need not: the old code stays, with its consumers and
state, and S16's intermediate state is "kept indefinitely, by design". A
target that needs held state or consumers to move is not reached by this
move. Where another move is replacing the old code, freezing new work in it
(as Khan Academy did during its rewrite) is that transition's gate, not this
move: the old code there fails the Quality precondition below.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The move places new responsibilities, each in a
new unit in the new form that calls old units through their interfaces. An
extension of an existing unit's responsibility is outside the move: it stays
in that unit's form as a recorded exception, or the whole unit moves by a
move of its own. No current grouping is separated, so no regroup is owed.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `transition-obstacle`: a migration of existing code to a new form has been
  judged too costly or risky to finish, while new code is still being written
  in the old form.
- `transition-obstacle`: the defects or changes the target addresses cluster
  in recently written code rather than in the old code.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| A new feature can be written wholly in the new form, reaching old code only through the seam | Well-formedness | Build one representative feature in the new form. If it also needs new parts in an old form, new work spans both forms and the move does not apply as stated |
| The interop seam has a stated contract in both directions, and old code called through it keeps its behaviour | Preservation | Run the old code's tests with new-form callers across the seam. Name what the seam cannot carry, such as shared in-process state or ownership of resources |
| The target's gain lies mainly in new work: the old code changes little, and the problem the target addresses does not concentrate in it | Quality | Read the change and defect history by age of code. Where the change concentrates in old units, new work there is old-form edits; move the whole unit (see Relations) |
| A named owner runs a gate on new work in the old form, with an exception rule and a record of exceptions | Authority | Name them before the first new-form feature. The gate is a build check, of the kind the existing-system path uses as its ratchet against new uses, or an approval step. Without a gate the old form keeps growing (ES S16) |
| The owner accepts the mixed state as a stopping state, with its upkeep, or names the separate move that will later retire the old form | Authority | Record the decision and the upkeep of two forms, for the existing-system path's judgement of stopping states. ES §13 records that sources disagree whether a transition must finish |

**Contraindications and alternatives.** If the change or the risk
concentrates in the old code, or the old code must go, move that code itself:
[a port behind a frozen interface](entry-port-faithfully-behind-a-frozen-interface.md)
or [intercept at the edge](entry-intercept-at-the-edge.md). A freeze on new
work in old code that another move is replacing is that transition's gate,
not this move. If a new feature still
needs new parts in the old forms, the move adds a form rather than replacing
one; keep new work in the old form, or move whole units. If no one will run
the gate, leave the design as is: an ungated mixed state only adds a form.

**Near miss.** A ticketing company decides that new work goes into a typed
language, leaving its untyped scheduling core in place. The interop works and
a gate is planned. But the coming year's work is almost all changes to the
core's rules. The distinguishing fact is where the change concentrates, which
fails the Quality precondition: gating would push each rule change into
wrappers around the old core. Move the core itself, or keep extending it in
the old form.

**Forces.** Mature old code keeps working untouched, and new work gets the
target's benefit at once. The owner pays for two forms, the interop seam and
the gate for as long as the mixed state lasts (ES S16). Without the gate, the
old form keeps growing.

## Application

1. The designer names the old and new forms, the target the new form serves
   and the interop seam. The owner records whether the mixed state is kept,
   or which move will later retire the old form.
2. Build the seam and state its contract; run the old code's tests with
   new-form callers.
3. The owner installs the gate, a build check or an approval step, with its
   exception rule and record.
4. New work enters only in the new form. Each exception is recorded with its
   reason.
5. Where new work would extend an existing unit, it is outside the move:
   extend the unit in its own form as a recorded exception, or move the whole
   unit first by a move of its own.

**Transition (conditional field).** Stopping states: before the change, and
the gated mixed state, which is operable and may be final; whether it is a
supported stopping state is the existing-system path's judgement, with the
owner's recorded acceptance of its upkeep. A seam built before its gate is an
intermediate step, not a stopping state, because the old form keeps growing.
While the mixed state is kept, the gate and the seam stay, with the gate's
named owner; lifting the gate is a decision recorded against the target, not
a lapse. Where a later move retires the old form, that move's owner removes
the gate and the seam with it, once no old-form code remains to call.
Recovery: lifting the gate lets new work return to the old form; new-form
code stays in service behind the seam, and removing it is a move of its own.

## Result

**Contracts.** The old code keeps its contract, now also served to new-form
callers through the seam. New-form units serve their own contracts. The seam
states what crosses it in each direction.

**Preserved obligations.** Every old unit's observable behaviour, with new
callers through the seam.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Serve each old unit's contract | Unchanged, by that unit's owner | The unit's existing tests, run with new-form callers |
| Carry calls across the seam in both directions | Introduced for the seam's owner | The seam's contract tests |
| Keep new work out of the old form | Introduced for the gate's owner | The ratchet's check or the approval record; the exception record |
| Keep extensions of existing units out of the new form, or move the unit | Introduced for the designer | The exception record, and each whole-unit move registered as its own move |
| Maintain two forms and their toolchains | Introduced for the owner, over the stated horizon | The upkeep recorded with the stopping-state decision |

**Costs and failure modes.** Interop tooling, and living with two forms (ES
S16). The old form keeps growing unless new work is gated. An adoption that
never becomes dominant leaves more forms, not fewer (Peal 2018, via ES §3.4).
Old code that needs large change is extended through wrappers instead of
moved.

## Check and recovery

Check **preservation**: the old units' tests pass with new-form callers
across the seam. These are proposed checks, not results.

Check **improvement**: new work lands in the new form, the old form does not
grow outside recorded exceptions, and the target's measure, such as a defect
class's share, is tracked on new code. Falsifiers include old-form code
growing without a recorded exception, exceptions becoming the usual path, and
new features that need new parts in the old form.

**Inverse/recovery.** Lift the gate; new work may return to the old form.
New-form code stays in service. Removing it, or retiring the old form, is a
separate move.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No one will run the gate, or the new form brings the target no gain |
| `alternative-to` | Move the old units themselves (unlinked) | The change or the risk concentrates in old units, which must themselves move; SoundCloud extracted an old feature when it needed large changes (Calçado 2014, via ES §3.2) |
| `alternative-to` | [faithful component port behind a frozen interface](entry-port-faithfully-behind-a-frozen-interface.md) (EK11.11) | The old units are one component that is to run on the new language or runtime behind an interface its callers keep, keeping its call structure; that entry's preconditions decide |
| `alternative-to` | Edge interception: route at the system's edge, as a strangler fig does: [intercept at the edge](entry-intercept-at-the-edge.md) (EK11.8) | The old system is to be replaced piece by piece at its edge, rather than kept |
| `inverse-of` | Lift the gate (unlinked) | Structural only; new-form code stays in service |

## Evidence

**Origin.** Adapted from ES's S16 transition strategy. The routing predicate
adapts S16's preconditions; its qualifications, the typed preconditions, the
near miss, cases and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A gradual modernisation can deliver new features in the new system | Catalogue-evolution CE-30: [Richardson's Strangler Application](https://microservices.io/patterns/refactoring/strangler-application.html), Solution, and [Fowler 2024](https://martinfowler.com/bliki/StranglerFigApplication.html), small-additions paragraph (fresh public primary read; A). Consistent with the existing new-work mechanism only: neither establishes gain concentrated in new work, whole-feature feasibility, a bidirectional interop contract, a gate/exception owner or accepted indefinite upkeep. Freezing new work beside a separately planned replacement is that transition's gate, not this entry's complete predicate. No new alias or route; `docs/catalogue-evidence/evolution-transition-scaffolding-k525.md` owns the comparison and locator mapping |
| Moving new development to the new form and leaving old code alone was followed by a fall in the target defect class's share | ES §3.2 and S16: Vander Stoep & Rebert 2024 (R, longitudinal counts), memory-safety issues from "76% of Android vulnerabilities in 2019" to "24% in 2024". One organisation's report; attributing the fall to the strategy is the source's claim |
| Old code's returns on rewriting diminish as it ages | ES §3.2: the same source, "Code matures and gets safer with time, exponentially". The source's argument; this entry uses it only as the Quality precondition's rationale |
| New features in the new form, old ones extracted when they need large changes | ES §3.2: Calçado 2014 (R), which kept "only the most coupled part of our domain" in the monolith |
| New work in the old form can be gated, by approval or by a stricter build check for new code | ES §3.4: Kosarchyn 2021 (R), the CTO as "the approver for any new features written in Python", during a rewrite; Lehtosalo 2019 (R), "stricter type-checking rules for new code". Neither is a report of this move's kept mixed state; they show the gate can be run |
| An adoption that never becomes dominant can leave more forms and be reversed | ES §3.4 and §7.2: Peal 2018 (R), "three platforms instead of two". The survey does not give the cause; reading it as a new form added beside the old ones is ours, and grounds the one-form precondition only as a hypothesis |
| Whether a transition must finish is disputed | ES §13: Android never intends to port old code; against, Sato 2014 and Larson 2018a (A) |
| Old code that works and costs little upkeep may stay where it is and never be replaced (the Quality precondition and the Transition's gated mixed state, which may be final): what a reengineering pattern catalogue adds | Demeyer, Ducasse & Nierstrasz (*Object-Oriented Reengineering Patterns*, OORP; full access; R by the catalogue-smells register's grading) say that a legacy system may have parts that are ugly but work well and need no significant maintenance, and that where such parts can be isolated and wrapped they may never have to be replaced. The register's record gives no locator for the passage; its Sources line lists If It Ain't Broke, Don't Fix It and the tolerated cases of two of the book's clusters. By our reading, little maintenance is the Quality precondition's old code that changes little, and a part never replaced is the gated mixed state that the Transition says may be final. The passage is consistent with those two fields, and no more: it names no new form, no new work and no gate, and the record gives no case. Its wrapper is not read as this entry's interop seam: the entry's wrappers are a failure, old code extended through wrappers instead of moved, and OORP's wrapper for a legacy component is in [purposeful ports](entry-purposeful-ports.md), through the catalogue-moves register's CM-14. It is cited here for its second clause, a part whose replacement is given up: among the transition entries, this one alone has a kept state in which old code stays with no move planned to retire it. On the dispute in the row above, by our reading the passage leans to the side of the source that never ports its old code; it is hedged, and says may. **The fields read against it**, from the entry as it stood before this merge, in its order. *Keeping the old code as it is, under the move:* the opening's second paragraph, but for its last sentence; the Entanglement; the route's first clause, and its third for the accepted mixed state; the predicate origin's stable old code; the routing rationale's second sentence; the Boundary effect's first, second and fourth sentences; the second precondition, for old code that keeps its behaviour; the Quality precondition; the fifth precondition, for its first half; the Forces' first sentence; Application step 1, for the owner's record that the mixed state is kept; the Transition's gated mixed state, which may be final; the Contracts' first sentence; the Preserved-obligations sentence and the first row of the obligations table; the preservation check; the rows above on Android's falling share, on returns that shrink with age and on the dispute; the Agent premise's first premise; and the positive case's parsers that stay. *Leaving the design or new work in the old form, or returning to it:* the Boundary effect's third sentence, for an extension that stays in its unit's form; the contraindications' third sentence, for its advice to keep new work in the old form, and their last sentence; the near miss's remedy, for extending the core in the old form; Application step 5, for its first half; the Transition's stopping state before the change, and its recovery, for new work that returns to the old form; the Inverse/recovery's first sentence; the baseline and `inverse-of` relations; and the contrast's remedy, for keeping new screens native. *Declining the move, or part of it, for another:* the opening's last sentence; the routing rationale's third and fourth sentences, of which the third names no other move; the Boundary effect's third sentence, for a unit that moves whole; the first precondition's cell, which names no other move; the Quality precondition's cell; the fifth precondition, for its second half; the contraindications' first two sentences, and the third for its advice to move whole units; the near miss's remedy, for moving the core; Application step 1, for the move that will later retire the old form, and step 5, for its second half; the Transition's later move that retires the old form, and its recovery, for removing new-form code; the Inverse/recovery's last sentence; the relations to moving the old units, to the faithful port and to edge interception; the row above on extracting old features that need large changes, for its second half; and the contrast's remedy, for moving whole stacks. *Counting a cost:* the fourth precondition's cell, for its last sentence; the fifth precondition's cell; the Forces' second and third sentences; the obligations table's last four rows; the Costs and failure modes; and the row above on an adoption that never becomes dominant. On none: the routing answer and the rationale's first sentence, the route's second clause, the signals, the first and fourth preconditions, the second precondition's cell, Application steps 2 to 4, the Transition's seam before its gate and its gate and seam while the mixed state is kept, the Contracts' second and third sentences, the improvement check, the remaining evidence rows, the provenance and the Agent premise's second premise. The nearest field is the Quality precondition. Via the catalogue-smells register, CS-70. The evidence register's disposition for CS-70 has the quotations and the sentences of the record that no entry cites. No signal, precondition, contraindication, cost or relation is added |
| The one-form and gate-owner qualifications, the `no` answer and the scope to new responsibilities | New synthesis from those sources; no measured retrieval or application result |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/existing-system-recomposition-a.md`, §3.2, §3.4, §5.2 row S16,
§7.2 and §13, and the synthesis `docs/research/decomposition-synthesis-a.md`
§8.2 row EK11.15. Access here is survey-mediated, not a fresh primary-source
read. No primary text is quoted beyond the survey's short quotations, and no
permission to reproduce primary prose, code or figures is inferred from survey
access.

A later catalogue-smells merge used the register
`docs/research/catalogue-smells-a.md`, CS-70, with its §1, §8.1 and §8.2. Its
access to the reengineering patterns was full. They are licensed CC BY-SA 3.0,
and register §1 lists their exception text as adaptable for this candidate;
the row that the merge added paraphrases them and adapts no wording, and
nothing is quoted in it.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported uses remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-completion-gates-k177`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `no` answer follows because the move keeps the
old code with its consumers and state, and a freeze beside another move's
replacement is that transition's gate. The
scheduling-core near miss tests where the change concentrates (Quality),
distinct from the contrast's one-form condition. The evidence register holds
the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `seed-bounded-replacement-k179` linked the now-admitted faithful-port
entry (EK11.11) in its `alternative-to` row, keeping the row's condition; no
claim changed. A second editorial change, by `seed-bounded-replacement-k182`
after review `seed-bounded-replacement-k180`, split that row: the original
condition and its SoundCloud support stay on an unlinked row for moving the
old units themselves, since that extraction was not a port, and the link
carries a condition naming the faithful port's own discriminator. The
selection, routing, preservation and check claims are unchanged. An editorial
change by `seed-edge-interception-k183` linked the now-admitted
intercept-at-the-edge entry (EK11.8) in the edge-interception `alternative-to`
row, and linked it and the faithful port in the contraindication that still
called both unlinked, keeping the conditions; no claim changed. An editorial
change by `smells-transition-k334` merged the catalogue-smells register's
CS-70 as evidence: the reengineering patterns' passage on working legacy parts
that may never be replaced, consistent with the Quality precondition and the
Transition's gated mixed state, and no more. No alias, signal, precondition, contraindication, cost or
relation was added. No claim changed.

An editorial CE-30 merge by `evolution-transition-scaffolding-k525` retains
revision 1, seed admission and untested exposure. Evidence, provenance and
revision notes alone change. Fresh public primary access named above is read
alongside CE-30 and §5.2–5.4; linked books and reports were not read.
Summaries only, with no source wording, code or figures adapted. The external
`docs/catalogue-evidence/evolution-transition-scaffolding-k525.md` record maps
the locators; selection, preservation, recovery, aliases and routes remain.

**Agent premise.** The human-era premises are that rewriting mature code is
costly and risky, and that people keep writing in the form they know unless a
gate stops them (ES §3.2, §3.4). ES's hypothesis for S16 is that agents do not
change the age-decay argument, and cheapen the gate and the interop.

## Examples

**Invented positive case.** A camera maker's firmware image pipeline is in C.
Parsers for new file formats have caused most of its crash reports. New
parsers are written in a memory-safe language behind a C-callable interface,
and the old parsers stay. The build fails on a new C file under the parsers'
directory unless the firmware lead records an exception. Track crash reports
by parser age before crediting the move.

**Invented contrast.** Its shape follows Peal 2018 (via ES §3.4); the case is
invented. A note-taking app's team writes new screens in a
cross-platform toolkit and keeps its two native apps. Each new screen still
needs native parts on both platforms for navigation and storage, so new work
now spans three forms. Unlike the near miss, the change is in new work; what
fails is the one-form condition. Keep new screens native, or move whole
screens' stacks.
