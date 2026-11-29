---
id: assign-obligation-to-its-authority
substantive-revision: 2
title: Assign each contract condition to the participant with authority over its evidence (renegotiate a demanding contract)
kind: re-conception
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [renegotiate a demanding contract, tolerant precondition]
conditional: [transition, requirement]
---

# Assign each condition to its authority

Adapted from row C44 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository) and row D39 of
the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md`). The synthesis row EK5.3 merges
them. The cases below are invented. They are not executions or results.
Selection comes first: read the route for your tag, its preconditions and the
near miss before the application. The [guide](guide.md) owns the vocabulary,
questions and counter-move rules that this entry answers to.

A move that only adds a defined outcome where the old contract published none,
or only removes callers' own prechecks, keeps every published promise. A move
whose contract change stops the supplier delivering an outcome the old contract
published, whether for an input that violates the moved condition, as the
caller-ward direction does when the supplier's old handling is retired, or a
guarantee the supplier stated about the condition itself, drops that
outcome, whether or not a known consumer still relies on it: publication and the
current consumer inventory are different facts. That branch earns no
preservation credit, and proceeds only once its [requirement
change](#requirement-change) record is complete.

## Selection

**Entanglement.** A contract condition, such as "the slot is free", "the input
is sorted" or "the external receipt exists", is discharged by the wrong party
or by several. Either every caller performs the same check before calling (a
demanding precondition), or the contract makes one party responsible for a
fact it cannot observe or control. In the first case the check is repeated,
and it may race with the call. In the second, the responsible party cannot
discharge the condition, however many internal checks it adds.

### Route: caller-obligation

**Choose when:** A named contract condition is checked by several callers, or
is owed by a party that cannot observe or control its evidence; exactly one
participant can observe and control that evidence at the point where the
condition must hold; and the contract can be restated so that participant
alone discharges it, as the supplier's handled case or as the caller's stated
precondition. Check [the preconditions](#conditions), especially authority
over the evidence and the check-then-act timing.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The repeated precheck is Meyer's signal via DM C44, and the authority
test is CR D39.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol. A precheck that every caller
repeats gives `yes`. A condition that one caller owes but cannot discharge, or
that the supplier owes but only the caller can observe, may involve no
duplication, which gives `no`. The move applies in both cases.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent. When the condition moves from the
callers to the supplier, responsibilities that several callers held come
under one owner, and nothing is separated. When it moves from the supplier to
the caller or the environment, one responsibility that the supplier's contract
held alone is separated across the supplier and that participant. The
current-unit regroup counter-move is owed for that direction, and
conservatively whenever the direction is unknown. Its natural nomination
brings the evidence and the obligation into one current unit, so that the
party that owes the condition can also observe it.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `caller-obligation`: every caller performs the same check before a call, and
  a caller that skips it, or whose check another party's change overtakes
  before the call, gets undefined or wrong behaviour.
- `caller-obligation`: the supplier's contract promises a fact outside what it
  can observe or control, such as a record in another system, or a later
  decision by its caller.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each condition of the contract is listed with the parties that currently check or owe it | Well-formedness | Read the contract and trace the callers' prechecks and the supplier's handling |
| For each condition that moves, exactly one participant can observe and control its evidence at the point where the condition must hold | Well-formedness | Name the evidence and who can read and change it. If no participant can, this move does not apply. The protocol or the requirement must change first; return that as a question (CR D39) |
| A condition moved to the supplier is checked at the moment it acts, not before | Preservation | Check for a gap between the check and the action. The supplier must check and act as one step, or state what may change between them |
| A condition moved to the caller is stated in the contract, and each caller can discharge it | Preservation | Check every caller against the restated precondition. A caller that cannot discharge it keeps the entanglement |
| The outcome when the condition does not hold is defined for the new owner | Preservation | For a supplier-held condition, define the reported outcome, such as "taken". For a caller-held one, define what the supplier may assume |
| Callers repeat the check, or the current owner cannot discharge it | Quality | Count the repeating callers, or name the undischargeable obligation. An unsupported prediction makes this a probe candidate |
| The contract change is authorised, and an outcome the old contract published and the new one no longer delivers may be dropped | Authority | A changed precondition or a newly reported outcome goes to the contract owner, with a transition for consumers outside the change. Name, from the old contract's own statement and not from the consumer search, each outcome it published for an input that violates a moved condition and each guarantee it stated about a moved condition, and whether the new contract still delivers it. Where one is dropped, the owner decides and the [requirement change record](#requirement-change) is completed first, even when every known caller discharges the condition or none is known |

**Contraindications and alternatives.** If no participant can observe the
evidence, change the protocol so that one can, or
[restate the requirement in observable terms](entry-restate-a-requirement-in-observable-terms.md) (DM C59). If the repeated handling is a recovery from an
error rather than a precheck, redefine the case
([Define errors out of existence](entry-define-errors-out-of-existence.md)).
If the check is the caller's own decision about what to do, and not an
obligation the interface exports, it is a client choice; leave it. Meyer
treats demanding and tolerant contracts as a design choice, so a demanding
precondition that callers discharge once, cheaply and correctly, may stay.

**Near miss.** Every caller of a document-signing service confirms that the
signer has read the document before calling `sign`, so moving that check into
the service looks like renegotiating a demanding contract. But no component
can observe whether a person has read something. Moving the condition would
make the service promise a fact it cannot establish. The distinguishing fact
is that no participant has authority over the evidence. Change the protocol
instead, for example by making an explicit acknowledgement the recorded
evidence, and then assign that.

**Forces.** One owner per condition removes duplicated checks and the races
between a check and its call. The owner must be able to see the evidence at the
moment it acts. Moving a condition to the caller adds a stated obligation to
every caller. (DM C44; CR D39)

## Application

1. The designer lists the contract's conditions and, for each, who checks it
   now and who can observe and control its evidence.
2. For each condition with a mismatch, the designer chooses the single
   participant with authority. Where no participant has it, the designer stops
   and returns a protocol or requirement question.
3. A condition moved to the supplier becomes part of the operation: the
   supplier checks it as it acts and reports a defined outcome when it fails.
4. A condition moved to the caller becomes a stated precondition, with what
   the supplier may assume and how a caller can discharge it.
5. The callers' repeated checks are removed, or the new caller obligations are
   added, one site at a time.
6. Where the new contract no longer delivers an outcome the old one published
   for an input that violates a moved condition, or a guarantee the old one
   stated about a moved condition, the requirement record drops
   it with the owner's decision before the supplier's old handling is retired,
   even when every known caller discharges the condition or none is known.
   Where the old contract published no such outcome, the record states that
   finding instead.

**Transition (conditional field).** Consumers outside the change see a changed
contract. For a supplier-ward move, callers' old prechecks stay harmless while
they migrate, and the supplier's new outcome is added beside the old
behaviour. Both are supported stopping states. For a caller-ward move,
publish the new precondition, and keep the supplier's old partial handling
until every consumer discharges the condition. The end condition says when the
contract owner may retire the old handling: a consumer inventory shows that
every consumer discharges the condition, and the requirement record that
drops the handling is complete with the owner's decision. Retiring a published
handling drops it whoever has moved, so the inventory never decides whether a
record is owed.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops the
supplier delivering an outcome that the old contract published for an input
that violates a moved condition, such as the supplier's old partial handling
retired in the caller-ward direction, or an outcome the supplier now reports
differently, or a guarantee that the old contract stated about a moved
condition, such as a promised fact that the condition now becomes the
caller's to establish. It is mandatory even when every known caller discharges the
condition or none is known, since the promise was published whoever currently
relies on it. Where the old contract published no outcome for such inputs and stated no
guarantee about the condition, so the move only defines an outcome, record that
finding instead and leave the rest
empty. Keep the record with the campaign's requirement record, apart from the
decomposition work, so that dropping an outcome does not pass for a
simplification.

- **Current promise:** the old contract's published outcome for each input that
  violates a moved condition, including any partial handling, and each
  guarantee it stated about a moved condition.
- **Proposed revision:** the restated contract, with each outcome it no longer
  delivers named as dropped.
- **Classification:** whether each dropped outcome is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Calling an outcome incidental does not bypass its
  contract owner: any still-published outcome needs that owner's decision.
  Only an evidenced never-published incidental choice, or an authorised
  revision, lets this branch proceed.
- **Affected consumers:** each known consumer that relies on a dropped outcome,
  and whether it can discharge the condition instead; or the finding that none
  is known, which does not retract the promise.
- **Authorising owner:** the party who owns the old contract, and the recorded
  decision. The branch stays a proposal until that decision exists.
- **Alternatives that keep the promise:** keep the supplier's old handling
  beside the new contract, which is the baseline stopping state of the
  transition, or leave the contract as it is. Register these as alternatives
  before the revision is chosen.

## Result

**Contracts.** Each moved condition has exactly one discharging party. The
supplier's contract states the conditions it handles and their outcomes. The
callers' contract states the conditions they must establish. Conditions that
no participant can discharge are listed as open questions, not assigned.

**Preserved obligations.** Preserve every result for inputs that met the old
contract and every other promise. The old outcome for an input that violates a
moved condition, and any guarantee the old contract stated about it, is
preserved while it stays published and delivered. Where the
new contract no longer delivers it, it is dropped, as the last rows say, with no
preservation credit.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Establish a condition that callers used to check | Moved from each caller to the supplier | The supplier checks and acts in one step; tests where the condition changes between calls |
| Report a violated condition | Introduced for the supplier, as a defined outcome | Tests of each violated condition |
| Establish a condition only the caller can observe | Moved from the supplier to the caller, as a stated precondition | Each caller's discharge, by review or test |
| Deliver the operation when its conditions hold | Unchanged in the supplier | Existing checks of the operation |
| Conditions that no participant can discharge | Unchanged, and returned as a protocol or requirement question | The open-question list |
| Deliver the outcome the old contract published for an input that violates a moved condition, including the supplier's partial handling, and any guarantee it stated about the condition | Where the supplier's old handling stays beside the new contract, unchanged. Where it is retired or replaced, dropped on the contract owner's recorded authorisation with no preservation credit, whether or not a known consumer still relies on it. Where the old contract published none, nothing is dropped and the record says so | The old contract's statement; the consumer inventory; the requirement record where one was dropped |

**Costs and failure modes.** A supplier-held condition makes the operation
larger and may add an outcome that callers must handle. A caller-held
condition adds a stated obligation to every caller. A check moved to the
supplier but performed before, rather than while, it acts keeps the race.
Assigning a condition to a party without authority only moves the gap.
Retiring the supplier's old handling drops a published outcome, even where no
consumer is known to rely on it.

## Check and recovery

Check **preservation** by exercising each moved condition held and violated,
before and after, including a change to its evidence between two calls. These
are proposed checks, not results.

Check **improvement** by counting the parties that check each condition,
which should be one, and by listing any obligation that its owner cannot
discharge, which should be none among the moved conditions. Falsifiers are a
condition still checked by several parties, a supplier check that races with
its action, a new caller obligation that some caller cannot meet, and a
supplier's old handling retired, or an outcome replaced, with no requirement
record because the inventory showed no consumer relying on it.

**Inverse/recovery.** Before consumers migrate, the old checks and handling
still run, so the change can be reverted without effect. After the old handling
is retired, moving a condition back changes the contract again and follows the
transition in reverse; the dropped outcome returns only by a new decision of
its owner.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | Callers discharge a demanding precondition once, cheaply and correctly, or the check is the caller's own decision |
| `alternative-to` regroup | Bring the evidence and the obligation into one current unit (unlinked) | For a caller-ward move: where the supplier and the evidence-holding participant are current units, combine them so that the party that owes the condition can observe it; compare with a stated caller precondition |
| `alternative-to` | [Define errors out of existence](entry-define-errors-out-of-existence.md) | The repeated handling is a recovery from an error outcome, not a precheck |
| `alternative-to` | [Restate a requirement in observable terms](entry-restate-a-requirement-in-observable-terms.md) (DM C59) | No participant can observe the evidence the condition needs |
| `inverse-of` | Move the condition back to its former owner (unlinked) | The new owner cannot discharge it in practice; a contract change |

## Evidence

**Origin.** Adapted from DM's C44 transformation and CR's D39 design choice,
merged here as one mechanism, as the synthesis row EK5.3 merges them. The
routing predicate, preconditions, near miss, cases, transition, requirement
branch and field structure are our synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Every client performing the same "Special Treatment" signals an overly demanding contract; a tolerant precondition has each condition checked by exactly one party | DM C44 reports Meyer 1992 (A/R). One survey only. Meyer treats demanding and tolerant contracts as a design choice, not a rule |
| A component proves only what it can observe and control; the caller or environment owns the rest; the protocol may need to change | CR D39: this repository's own modelling record (entry 047, an external receipt and a monotonic verdict) via CR-B, and an ADR's "an obligation no caller could honour" via CR-A. R; commissioned, one subject. Both are records of this repository, so they are not independent of each other or of the grove that wrote this entry |
| C44 and D39 are one mechanism | The synthesis's merged row EK5.3; survey and synthesis inference, not a source claim |
| The check-then-act timing precondition | DM §13 notes the check-then-act owner operation in `codebase-design` as a corpus strength; the precondition's form is new synthesis |
| The routing answer, the parameter-dependent boundary effect and the near miss | New synthesis |
| The requirement trigger on publication of the old contract's outcome rather than on the consumer inventory; the transition's end condition, which says when the owner may retire the old handling and never whether a record is owed; the authority precondition's drop clause; the obligation row and falsifier that carry them | New synthesis. The branch applies the pattern settled by `seed-contract-weakening-k142`, as in `give-peers-a-higher-level-owner`, and `replace-inheritance-with-delegation` revision 2 |
| The supplier-ward direction is catalogued at the schema scale, with the store as the supplier | Ambler & Sadalage's Add Foreign Key Constraint ("Add a foreign key constraint to an existing table to enforce a relationship to another table."), Introduce Column Constraint and Make Column Non Nullable, each with an opposite Drop entry (intents and diagrams; summary access). Via the catalogue-moves register, CM-44 (A). Our reading: the store checks the rule as it writes, which meets the check-then-act timing precondition. The intents name enforcing a rule, not callers repeating a check or a party that cannot discharge it, so the names give no alias |
| Adding a rule to stored data can change what existing data means | Ambler reclassified the constraint and default entries as "data repairs" in 2023, because they can change data semantics (agiledata.org, as the register reports it). Via the catalogue-moves register, CM-44. Supports the authority precondition: stored records that break the new rule were accepted under the old contract, so the change is the contract owner's |
| The two directions are one pair at the code scale | Fowler's Move Statements into Function and Move Statements to Callers, each card marked the "inverse of" the other (cards; summary access). Via the catalogue-moves register, CM-44 (A). Supports the `inverse-of` row. The names move any statements, not a contract condition, so they give no alias |
| **Recorded, not adopted:** a check moved to the caller because the caller can make it | Fowler's Replace Exception with Precheck (web edition; first-edition summary), for "You are throwing an exception on a condition the caller could have checked first." Via the catalogue-moves register, CM-44 (A). The supplier can observe that condition too, so the authority test does not choose the caller; it is the demanding-contract choice the contraindications leave to the designer, and it supports no claim here |
| One supplier taking on work that every caller would otherwise repeat is a stated design criterion | Ousterhout: "Pull complexity down into modules: - Let a few module developers suffer, rather than thousands of users" (the record cites his CS 190 notes and the SE Radio 520 interview for the source as a whole; summary access, the book not read). Via the catalogue-forces register, CF-40 (A: classroom experience). Supports the Forces for the supplier-ward direction: one owner per condition, against an obligation stated to every caller. The source names who takes the work, the module's developers, which is this entry's cost of a larger operation. Our reading, for which cases: the criterion as quoted covers any complexity, states no limit and points toward the module. It is this entry's move only where what the callers carry is a contract condition, and the supplier is the one participant that can observe and control its evidence as it acts. The authority test can also send a condition caller-ward, where the caller is that participant; as quoted, the criterion points the other way there, and this entry keeps the test. The source's own limit, the first edition's §8.3 "Taking it too far", is a title the register did not read, so whether the source would agree is not known |
| **Recorded, not adopted:** an exported configuration parameter as a signal, and a trust region's border as the place checks go | Ousterhout, on configuration parameters: "the user has even less knowledge to set those than the designer did." (sources as in the row above; summary). Wirfs-Brock: "Objects deep inside a trust region can be designed to not check for well-formed or timely requests" (2006 tutorial notes; summary). Via the catalogue-forces register, CF-40 (A), which proposes both for this entry. A new signal would be a material change, and neither sentence supplies the fact the route needs. The route asks for exactly one participant that can observe and control a condition's evidence. Ousterhout's sentence ranks the user's knowledge below the designer's, which it does not call sufficient; it names no participant that holds what a correct setting depends on, so the authority test is not shown to choose the supplier. The observation is evidence in [open the implementation](entry-open-the-implementation.md), whose informed-client condition it bears on. The trust region places checks by trust in the sender, where this entry places each by authority over its evidence; the sentence names no condition's evidence, so it does not say which party the test would choose. It also joins two kinds of fact. Well-formedness stays true of a request once checked, which is the fact [carry the guarantee in the value](entry-carry-the-guarantee-in-the-value.md) routes on, and that entry needs construction restricted to the checking code, which the sentence does not state. Timeliness, by our reading, can lapse between the border's check and a deep object's action, and this entry's timing precondition asks for the check as the supplier acts. The source gives no case that tells these apart, so it supports no claim here |
| A service that its clients must complete is catalogued as an anti-pattern | Bogner et al.'s service-based antipattern repository, Client Completes Service (the repository's entry; the paper not read): "the functionality of the service requires additional implementation for non-functional requirements by the client such as input validation and security checking." Via the catalogue-smells register, CS-35 (A: a literature review). Our reading: consistent with the first signal, a check that callers make before a call, and no more. The sentence does not say that several callers make the same check, what a caller that omits it gets, or which participant can observe and control the evidence of either check, so it shows neither the route's first clause nor its authority clause. It is as consistent with the second signal of [stating each operation's precondition and postcondition](entry-state-pre-and-postconditions.md), a check that callers repeat before an operation that nobody has said requires it. Nothing in the record tells the two apart, and it is cited here, in the entry the register names |
| **Recorded, not adopted:** a check that a client keeps beside the service's | The same repository entry: "The client can still include some code for e.g. data validation or security checking to enhance its performance or usability." Via the catalogue-smells register, CS-35 (A), which lists it as an exception. It is the repository's own: one sentence, with no case. This entry already leaves a caller's check in place where: the check is the caller's own decision about what to do, and not an obligation the interface exports (the contraindication, the baseline relation and the contrast); callers discharge a demanding precondition once, cheaply and correctly (Meyer's choice, in the same two fields); the caller is the one participant with authority over the evidence, so the check is its stated precondition (the route and the caller-ward precondition); no participant has that authority, so the move does not apply (the well-formedness precondition and the near miss); callers do not repeat the check and its owner can discharge it (the quality precondition); and old prechecks stay harmless while callers migrate (the Transition). The first is the nearest, and the exception is consistent with it and no more. **Where this entry is silent:** the improvement check counts the parties that check each condition, which should be one, and its falsifier is a condition still checked by several parties. Neither says how to count a check that a caller keeps by its own choice once the supplier discharges the condition. The contraindications and the check are unchanged |
| **Recorded, not adopted:** the outbound side of a trust region, with the edge read in full | Wirfs-Brock's tutorial notes (pp. 31 to 32), read in full by the catalogue-coordination register (CC-31, A): an object that receives a message from outside its region "may make initial checks, then only pass along known good requests to others"; and an object that sends to a collaborator it does not trust may need to "Check on conditions after the request completes", "Pass along a copy instead of sharing data" and "Employ alternate strategies when a request fails". The register proposes the copies and post-checks as the case where the authority is outside the region. The full read gives no condition's evidence for the edge, so the reading in the row on the configuration parameter and the trust region stands. Read against the route, a condition on the collaborator's own result is one that the collaborator can observe and control as it acts. A caller that checks it again after the request, because it does not trust the collaborator, is a second party checking one condition, which this entry's improvement check counts and its falsifier names. The source places the check by trust in the collaborator, and this entry by authority over the evidence; the source gives no case. Recorded as a disagreement. The silence that the row on a client's own check records covers such a post-check too. The copy is [stop exposing a mutable representation](entry-stop-exposing-a-mutable-representation.md)'s delivery, and the alternate strategies are a caller's outcome for a failed call ([state a failure rule for a remote call](entry-state-a-failure-rule-for-a-remote-call.md)); slide items with no case, cited for neither |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |
| A supplier-held condition has a defined outcome when the proposed action violates it | Srinivasan's [Runtime Architecture Patterns v2](https://arxiv.org/html/2605.20173v2), §2.3 and P4, reconsulted from the saved primary text for the solutions register's CS-43 (A: preprint assertion). A policy gate rejects a proposed out-of-policy write, and the four-part boundary names a typed reject response. Consistent in general form only with this entry's existing violated-condition outcome precondition and Result contract. Neither a gate name nor a pre-effect check establishes exactly one participant's control over every path and the evidence when the effect occurs, atomic check-and-act, delegated authority, or preserved accepted effects. Verifier determinism must be qualified; the paper includes a classifier and describes stochastic validators. Human approval, audit and cancellation are distinct controls, not proof of effect reversal or this complete move. |

**What each source preserves.** Meyer's contracts and the repository's
authority records concern who discharges a condition, and state no refactoring
invariant. Fowler's code refactorings keep observable behaviour. Ambler &
Sadalage's database refactorings keep "both its behavioral and informational
semantics", and Ambler's reclassification of the constraint entries as
"data repairs" takes them out of that claim. Ousterhout's criterion judges
where work should sit and preserves nothing. This entry's
preservation preconditions are its own (catalogue-moves register §8.1). The
catalogue-smells register's record for CS-35 states no preserved property.

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md`, §8.6 row C44 and §13, and
`docs/research/compositional-reasoning.md`, §10.1 row D39, §7's row I11 and
§16.2. Also used: the underlying `docs/research/decomposition-moves-a.md` row 39
and its interface notes on Meyer 1992, `docs/research/compositional-reasoning-b.md`
on entry 047, and `docs/research/compositional-reasoning-a.md` on the
root-lifecycle ADR. Access here is survey-mediated, with no fresh read of Meyer
or of the repository records. No primary text is quoted beyond the surveys'
short quotations. The repository records stay out of this entry's examples.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-44, §1
(access and licences), §4 (inverse pairs) and §8.1. Its access was summary:
Ambler & Sadalage's per-entry intents and diagrams, Fowler's cards, and a
first-edition summary. The quotations are the register's, which it checked
against its saved source texts; both books are summarise-only, so nothing here
adapts their wording. The register's other database moves are not evidence
here: Introduce Cascading Delete and Introduce Trigger for History move an
action, deleting children or writing history rows, from the clients to the
store, and Introduce Default Value moves a default choice; none is a contract
condition. Add Trigger for Calculated Column is CM-22's, in
[derive redundant state](entry-derive-redundant-state.md).

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-40
and §1 (access and licences). Its access was summary for both sources:
Ousterhout's CS 190 notes and SE Radio 520 interview, with the book not read,
and Wirfs-Brock's 2006 tutorial notes. The quotations are the register's, which it checked against
its saved source texts. Both sources are summarise-only, and nothing here
adapts their wording. The criterion's name, pull complexity down, gave no
alias: it names a direction for any complexity, not this entry's move. The
record's other sources, and the proposals not adopted, are listed in the
evidence register's disposition for CF-40.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-35,
§1 and §5.3. Its access was the service-based antipattern repository's entry
file, with the paper that describes the repository not read. The quotations
are the register's, which it checked against its saved source texts. The
repository is MIT; its sentences are briefly quoted and not adapted here. The
record says that no false-positive rate was measured. Client Completes
Service names a situation, not this entry's mechanism, so it gives no alias.
The record's other sources are listed in the evidence register's disposition
for CS-35, with the design-smell authors' Incomplete Abstraction, whose
remedy the register maps to this entry and which supports no field here.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-31 and §1 (access and licences). Its access was full for Wirfs-Brock's
tutorial notes, which the catalogue-forces register had read as summary. The
quotations are the register's, which it checked against its saved source
texts. The notes are summarise-only, and nothing here adapts their wording.
Neri et al.'s sentence on authentication and throttling done once at an API
gateway, which the record also cites, is in the evidence register's
catalogue-smells note on CS-45, and supports no field here. The evidence
register's disposition for CC-31 lists the rest.

The solutions merge uses `docs/research/catalogue-solutions-a.md` CS-43
and §§1–2/§4.3. Access is saved AG2 §2.3 and P4/P6 descriptions and failure
signatures, not its linked audit, incidents or implementation. No adaptation
grant is verified; the addition is a fresh attributed summary. AG1 §4.15's
content/input/output guardrails receive comparison-only status in the durable
solutions-outcome-format-and-authority-k542 record. Repeated sources add no
independence, application or efficacy evidence.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Revision 1's author was the commissioned seed session
`seed-contract-weakening-k137`, and its admitter the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Revision 2's author and admitter is
`publication-scoping-facade-retirement-a-k545`, acting under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Independence: **self-admitted**. Each revision's
author and admitter are one session, so admission supplies no independent
support. Rationale: the full entry was read against the entry form. The
`transition` field is triggered by consumers outside the change, and
`requirement` by the branch that stops delivering a published outcome,
triggered by publication, not by the consumer inventory. `caller-obligation` answers `either`, because the
predicate admits both a duplicated precheck and an undischargeable single
obligation. The document-signing near miss tests authority over evidence
(well-formedness). That is a different fact from the contrast, which tests a
client choice that is not an exported obligation (quality). The evidence
register holds the record.

**Revision record.** Substantive revision 2 repairs the publication scoping
(`requirement-branch-publication-scoping-k223`, its classification record
`docs/catalogue-evidence/requirement-branch-publication-scoping-k223.md`). The field also covers a guarantee the old contract stated about a moved condition, which a caller-ward move withdraws. The
entry declared no `requirement` field, though its caller-ward direction retires
the supplier's old handling "once the consumer inventory shows that it is
unused", which drops a published outcome on an inventory basis. It now declares
the field, scoped to the branch that stops delivering a published outcome for an
input that violates a moved condition. The introduction, the authority
precondition, a new Application step, the transition's end condition, the
obligation rows, the costs, the falsifiers and the recovery state the same
test: publication of the old contract's outcome triggers the record, whoever
currently relies on it, and the inventory says only when the owner may retire
the form. The supplier-ward direction, where the old contract published no
outcome, is stated to need only the finding. Revision 1 was the first admitted
text. Consumers identify this text by its enclosing VCS commit or export
digest. An editorial
change by `seed-environment-assumptions-k157` linked the now-admitted
observable-terms alternative (DM C59); no claim changed. An editorial change
by `caller-obligation-merges-k208` merged the catalogue-moves register's CM-44
as evidence, with no alias, recording one caller-ward form without adopting it
and stating what each source preserves. No claim changed. An editorial change
by `forces-caller-obligation-k266` merged the catalogue-forces register's
CF-40 as evidence for the Forces, with no alias, recording the
configuration-parameter signal and the trust-region border without adopting
them. No claim changed. An editorial change by `smells-caller-obligation-k318`
merged the service strand of the catalogue-smells register's CS-35 as
evidence: Client Completes Service as consistent with the first signal and
no more, and its exception recorded without being adopted, with a note of
what the improvement check does not say. No alias, signal, route or relation
was added. No claim changed. An editorial change by
`coordination-receiver-and-trust-edge-k368` recorded the
catalogue-coordination register's CC-31, the full read of the trust-region
notes, with the outbound post-check as a disagreement on where a check goes.
No alias, signal, precondition, route or relation was added. No claim
changed.

An editorial change by `solutions-outcome-format-and-authority-k542` adds
only AG2 policy-rejection consistency evidence, its provenance and this locator
note. No material claim, route, alias, admission or trial exposure changes;
substantive revision 1 remains. The external evidence register's durable
solutions-outcome-format-and-authority-k542 record maps old/new source locators.

**Agent premise.** The human-era premise behind a demanding precondition is
that callers can be trusted, or trained, to check it. CR records authority over
evidence as unchanged by agents: it is semantic, and no amount of generated
checking gives a party evidence it cannot observe. An agent may make adding or
removing prechecks at every call site cheap. It may also copy existing
prechecks to new callers, which keeps the duplication alive. Both are
hypotheses for the trials.

## Examples

**Invented positive case.** A room-booking library's `book(room, slot)`
requires the slot to be free. Five callers each query availability and then
book, and two of them occasionally double-book when their requests
interleave. The library owns the booking state, so it can observe the
condition as it acts. Restate the contract: `book` checks and books in one
step, and returns "taken" when the slot is not free. The old contract stated
the slot's being free as a precondition and published no outcome for booking a
taken slot, so no published outcome is dropped, and the requirement record
states that finding. Remove the callers' prechecks one at a time, and test two
concurrent bookings of one slot.

**Invented contrast.** Several screens of an application check whether a
search returned any results, and show a placeholder when it did not. The check
repeats, but it is each screen's own decision about what to display, and the
search's contract demands nothing. It is a client choice, not an exported
obligation, so this tests the quality condition rather than the near miss's
authority. Leave it as it is.
