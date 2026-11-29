---
id: define-errors-out-of-existence
substantive-revision: 4
title: Define errors out of existence (widen the specification so the case is normal)
kind: re-conception
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [introduce null object, introduce special case]
conditional: [requirement, transition]
---

# Define errors out of existence

Adapted from row C43 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The cases
below are invented. They are not executions or results. Selection comes first:
read the route for your tag, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules that this entry answers to.

Where the error was never published, the move is a re-conception of the
operation. Where the error is a published outcome, one the operation's contract
offers to parties outside the change, applying it also proposes a changed
promise: the provider stops reporting that outcome. That holds even when every
known catcher is inside the change, has moved or none is known, since the
outcome was published whoever currently catches it. That branch earns no
preservation credit for the dropped outcome, and its
[requirement change](#requirement-change) record must be complete before the
move is applied.

## Selection

**Entanglement.** An operation reports a case as an error, and every caller
handles that error in the same way: it catches it, ignores it, or performs the
same fallback. The recovery is a protocol that the interface exports to its
callers, and each caller repeats it. Checking any caller means checking its
copy of the recovery, and a caller that forgets it fails.

### Route: caller-obligation

**Choose when:** Several callers handle one error outcome of an operation with
the same recovery; the operation can be redefined so that the case is a normal
result that meets every caller's need; no caller needs to distinguish the case
from the normal result; and the case is not a failure that some party must
learn of. Where the error is a published outcome, its owner also authorises
the recorded [requirement change](#requirement-change). Check
[the preconditions](#conditions), especially the distinguishing caller, the
failure that must surface and the published-outcome authority.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the repeated caller handling is the source's stated entanglement.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** callers that repeat one recovery for the same error
duplicate a recovery protocol, which is exactly the question's fact, and this
route requires it. The answer is necessary, not sufficient: a caller that
must distinguish the case still defeats the move.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. Each caller currently owns a copy of the recovery.
Afterwards the operation owns the redefined case, so a responsibility that
several callers held separately comes under one owner. Nothing now under one
owner is separated, so the current-unit regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `caller-obligation`: several call sites wrap one operation in the same catch,
  ignore or fallback, and a site that omits it fails on a case the others
  treat as harmless.
- `caller-obligation`: the operation's documentation tells every caller to
  check for a case, such as an absent key or an already-finished job, before
  or after the call.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| A normal-case definition meets every caller's need, such as "afterwards the key is absent" or "the result is clamped to the available range" | Well-formedness | State the redefined contract and check it against each caller's handling. If no single definition fits every caller, the callers do not share one protocol; leave the error |
| No caller needs to distinguish the case from the normal result | Preservation | Inspect each caller's handling, and any downstream record that the error feeds. A caller that must tell the outcomes apart, such as billing, defeats the move (DM C43). Keep the distinction as a result value, or keep the error |
| The case is not a failure that a party must learn of | Preservation | Name who needs to know. A resource failure, lost data or a broken invariant is not an avoidable case. Returning success for it hides the failure rather than removing an error |
| The operation can absorb the work within its own contract and bounds | Quality | Compare the operation's cost and complexity before and after. An unsupported prediction makes this a probe candidate |
| The error outcome was never published, or its owner authorises dropping it | Authority | A published error is part of the contract whoever currently catches it, even when every known catcher is inside the change, has moved or none is known, and even when every known consumer's need survives the redefinition. Take the test from the operation's own statement of its outcomes. Complete the [requirement change](#requirement-change) record and obtain the owner's decision; without it, keep the error and offer no redefined operation, not even an opt-in beside the old one, since callers of the redefined operation lose the error when they are offered it. An error that is never published needs only the finding |

**Contraindications and alternatives.** If some callers must distinguish the
case, return it as an explicit result value rather than an error, or keep the
error. If the case is a genuine failure, keep the error and make its handling
one owner's responsibility, such as the caller that can act on it. If callers
repeat a precheck rather than a recovery, assign the checked condition to one
party ([Assign each condition to its authority](entry-assign-obligation-to-its-authority.md)).
If only one caller sees the error, leave the design as it is.

**Near miss.** Every caller of a payment operation turns "authorisation
pending" into the same "try again later" message, so defining pending as a
normal, still-open result looks attractive. But the settlement report must
separate pending payments from completed ones, and it reads the error to do so.
The distinguishing fact is a consumer that must tell the outcomes apart. Keep
the distinction, perhaps as an explicit status in the result, rather than
absorb it.

**Forces.** Callers lose an error path, and the module absorbs the work. A
redefined case can hide a distinction that someone needed, and "success" that
covers a real failure is worse than the error. (DM C43)

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the error is a
published outcome: the operation's contract offers it to parties outside the
change, such as separately released callers, other teams' code or other
organisations' integrations. It is mandatory even when every known catcher is
inside the change, has moved to the redefined operation or none is known, since
the promise was published whoever currently catches it. Where the error was
never published, record that finding instead and leave the rest empty. An error
that stays offered, because the old operation or an option still reports it,
exempts only that element, and only while it is offered. Keep the record with
the campaign's requirement record, apart from the decomposition work, so that
dropping the outcome does not pass for a simplification.

- **Current promise:** the operation's published error for the case, as
  stated, and any observed behaviour consumers rely on beyond the statement,
  such as a message or a count, and any support window stated for the error.
- **Proposed revision:** the redefined normal result, stated as positively as
  the other results (for example, "afterwards the key is absent"), and the
  dropped error outcome named, with the stage at which it is dropped: for
  callers of the redefined operation, when they are offered it, and for the old
  operation or option, when it retires.
- **Classification:** whether reporting the case as an error is a required
  user outcome, an external compatibility constraint, an incidental choice or
  a proposed revision (DM C58), and the evidence. A still-published error needs
  its contract owner's decision even if labelled an incidental choice. Only an
  evidenced never-published incidental choice, or an authorised revision, lets
  this branch proceed. An outcome the operation was owed to report but never
  published still needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each inventoried consumer that catches, logs or
  counts the error, what it uses it for, and whether the redefined result meets
  that need, and any whose use the inventory cannot see; or the finding that
  none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the operation's published
  contract, and the recorded decision. The branch stays a proposal until that
  decision exists.
- **Alternatives that keep the promise:** keep the error; or return the case as
  an explicit result value beside it. Leaving the design as it is also remains
  available. An opt-in redefined operation beside the old one is the
  revision's first stage, not an alternative to it: the old operation keeps its
  error, but the opt-in's callers lose it when they are offered it, so that
  offer waits for the record and the owner's decision. Register these as
  alternatives before the revision is chosen.

## Application

1. The designer lists the callers of the operation and each one's handling of
   the error, and confirms that the handling is the same.
2. The designer states the redefined contract: what the operation now
   guarantees in the formerly erroneous case.
3. The designer checks the redefinition against each caller and each
   downstream consumer of the error, and names who, if anyone, must still
   learn of a failure.
4. The operation implements the redefined case, and the callers' copies of the
   recovery are removed one at a time. Where the error was published, the
   redefined case is first offered only beside the old error, as the
   Transition says, once the requirement record is complete and the owner has
   decided.
5. Each caller's behaviour is compared on the case before and after.
6. Retiring the old error, or the old operation or option that still reports
   it, is a separate step. Where the error was published, it drops that
   outcome whoever has moved, and it waits for the owner's decision and the
   Transition's retirement condition.

**Transition (conditional field).** When the error is a published outcome,
whoever currently catches it, complete the requirement change record first.
Then publish the redefined operation beside the old one, or behind an explicit
option, and keep the old error until the owner decides to retire it. Both are
supported stopping states. The end condition says when the operation's owner
may retire the old error, never whether a record is owed: the retirement drops
the published outcome whoever has moved. It is observable, such as no catch of
the old error for a different purpose over a stated window with every
inventoried consumer moved, and it never stands in for the owner's recorded
decision. Consumers that logged or counted the error lose that signal. Record
that loss in the transition, and give those consumers a replacement
observation if they need one.

## Result

**Contracts.** The operation guarantees a normal result for the redefined case,
stated as positively as its other results. Callers no longer handle that
error. Errors that remain are genuine failures, or distinctions a caller needs.
Where the error was published, the requirement record names the dropped
outcome, who authorised it, and the old operation's retirement condition. The
outcome stays offered, unchanged, only by the old operation or option while it
exists; the redefined operation does not offer it.

**Preserved obligations.** Preserve each caller's observable behaviour on the
case, all other results and errors, and every failure that a party must learn
of.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Recover from the redefined case | Moved from each caller into the operation | Callers' behaviour on the case, before and after |
| Deliver the redefined result correctly | Introduced for the operation | Tests of the formerly erroneous case, including repeats and races |
| Report the case as the old error | Removed where the error was never published: no party was offered it. Where the error was published, dropped for callers of the redefined operation, and for the old operation when it retires, on the owner's recorded authorisation, whoever has moved or none is known, with no preservation credit, and unchanged in the old operation while it exists | The operation's statement of its outcomes; the requirement record and the owner's decision |
| Report genuine failures | Unchanged in the operation | Injected failures still surface as errors |
| Keep a needed distinction available | Unchanged, as an explicit result or a remaining error | Each distinguishing consumer's check |

**Costs and failure modes.** The operation grows. A redefinition that masks a
genuine failure turns a visible error into silent misbehaviour. Catching every
failure and returning success is not this move. A consumer that relied on the
error to count or log the case loses its signal.

## Check and recovery

Check **preservation** by exercising each caller on the formerly erroneous
case and comparing its behaviour. Inject genuine failures and confirm that
they still surface. These are proposed checks, not results.

Check **improvement** by counting the call sites that still handle the case,
and by changing its handling once: how many sites does the change touch?
Falsifiers are a caller that still needs the distinction, a failure that no
longer surfaces, callers that reintroduce the removed check, and a published
error dropped or retired with no record because no catcher was known.

**Inverse/recovery.** While the old operation or option exists, consumers move
back to it, and nothing else changes. After it is retired, restoring the error
is an interface change for consumers: it offers a dropped outcome again by a
new decision, and follows the transition in reverse.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | Only one caller sees the error, or callers handle it differently |
| `alternative-to` | Return the case as an explicit result value (unlinked) | Some consumers must distinguish the case, but none should treat it as a failure |
| `alternative-to` | [Assign each condition to its authority](entry-assign-obligation-to-its-authority.md) | Callers repeat a precheck of a condition rather than a recovery from an error |
| `inverse-of` | Restore the error outcome (unlinked) | A consumer needed the distinction after all; an interface change, and for a published error a new offer of an outcome that was dropped |

## Evidence

**Origin.** Adapted from DM's C43 transformation. The routing predicate,
preconditions, near miss, cases and field structure are our synthesis. They
are not quotations or claims that the cited authors endorsed this entry. No
source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| When every caller handles the same error, widening the specification so that the case is normal gives callers fewer error paths, and the module absorbs the work | DM C43 reports Ousterhout 2015 (A: course notes) and the corpus's `codebase-design` example. One survey only |
| The move fails where callers must distinguish outcomes, such as billing | DM C43, from the same `codebase-design` example. That example also warns that defining an acceptable state differs from catching every failure and returning success |
| The failure-that-must-surface precondition and the explicit-result alternative | New synthesis, drawn from that warning |
| Dropping a published error is a requirement change even when every known consumer's need survives, and whoever currently catches it, since publication and the catcher inventory are different facts; the redefined operation's callers lose the error when they are offered it, before the old error retires | New synthesis, applying DM C58's classification and the catalogue's dropped-obligation rule; raised by the focused review of revision 1 |
| The routing answer and near miss | New synthesis |
| The move is catalogued at the object scale, where the case is a null the provider returns | Demeyer, Ducasse & Nierstrasz's Introduce Null Object (OORP, Transform, L762–880; full access). Before: "Client methods are always testing that certain values are not null before actually invoking their methods." (L773). Mechanics: "encapsulate the null behavior as a separate provider class so that the client class does not have to perform a null test." (L786). Also Fowler's Introduce Special Case, alias Introduce Null Object (card; summary), and Kerievsky's Introduce Null Object (online summary). Via the catalogue-moves register, CM-45 (A). Our reading: every client's null test is the repeated recovery the route requires, and the null object is the redefined normal result; the entry's second signal already covers a check made after the call |
| Callers get simpler | OORP: "The client code is much simpler after applying the pattern." (L827). Via the catalogue-moves register, CM-45 (A). Supports the moved recovery; it reports no measure |
| One default must fit every caller, or the error stays | OORP: "Multiple clients may not agree on the reasonable default behavior of the Null Object. In this case, multiple Null Object classes may need to be defined." (L841); keep the tests "If clients do not agree on a common interface." (L847). Via the catalogue-moves register, CM-45 (A). Supports the normal-case precondition. Our reading: several Null Object classes are this move applied to each group of callers that shares one default, and the kept tests are the precondition's failure |
| A module that handles a case itself spares every caller the handling, at its own developers' cost | Ousterhout: "Solve, don't punt: - Handle error conditions rather than throwing exceptions", with the criterion "Pull complexity down into modules: - Let a few module developers suffer, rather than thousands of users" (the record cites his CS 190 notes and the SE Radio 520 interview for the source as a whole; summary access, the book not read). Via the catalogue-forces register, CF-40 (A: classroom experience). Supports the Forces (callers lose an error path, and the module absorbs the work) and the human-era premise that the Agent premise attributes to Ousterhout. **The same author's teaching** that DM C43 rests on: DM-A cites the 2015 edition of the course notes' error-handling lecture, where its quotation of the criterion begins with push, not pull. The register's record does not say which of its sources, or which edition, each quotation is from. A second reading of one teaching, not independent corroboration. Our reading, for which cases: the remedy as quoted states no condition. It is this move only where callers repeat one recovery that the operation can perform, so that the case becomes a normal result. Where a caller must tell the case apart, or a party must learn of a failure, the preconditions keep the error, and handling that returns success for a real failure is what the Costs exclude. The source's own limit, the first edition's §8.3 "Taking it too far", is a title the register did not read |
| Null tests spread through client code are catalogued as a smell | Jerzyk & Madeyski's Null Check (entry; full access): the checks are "everywhere: in guard checks, in condition blocks, and verifications clauses." OORP's recognition for Introduce Null Object: "Look for idiomatic null tests." Via the catalogue-smells register, CS-35 (A; R for OORP). Our reading: both are consistent with the before-state in the row on the object-scale form, clients that test a value for null, and no more. Neither says that the tests follow one provider's result or that the clients handle the null alike, which the route requires. Jerzyk & Madeyski's sentence is as consistent with a precheck that callers repeat ([assign each condition to its authority](entry-assign-obligation-to-its-authority.md)), with a guard on data already validated ([carry the guarantee in the value](entry-carry-the-guarantee-in-the-value.md)) and with defensive checks added where no contract is stated ([state pre- and postconditions](entry-state-pre-and-postconditions.md)). Nothing in the record tells these apart. It is cited in one entry, the one the register names first |
| A null object is not worth introducing where little code tests the value | OORP: the move is not worth it "When very little code uses the variable directly or when the code that uses the variable is well-encapsulated in a single place." (Introduce Null Object; full access). Via the catalogue-smells register, CS-35 (R). The record does not say what a single place is. By our reading it is one site that handles the null. On that reading the sentence is consistent with the contraindication that leaves the design as it is where only one caller sees the error, and with the baseline relation's first condition, and no more. The source speaks of code that uses the variable, not of callers of one operation, and it gives no number |
| Handling one kind of failure in one place is a stated remedy | Ousterhout: "Find a code structure where each category is only handled in one place." (extract and notes; summary access, the book not read). Via the catalogue-smells register, CS-35 (A: classroom experience). The record gives the sentence in its Remedy field. It does not say which of the author's two red flags the sentence answers, what a category is, or whether the exception is kept. By our reading a category is a category of exception. If the exception goes, the one place is the operation, which is this entry's move. If it stays, the one place is the single owner that the contraindication names for a genuine failure. The sentence is consistent with either, and no more |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**What each source preserves.** Ousterhout's advice states no preserved
invariant. OORP states that "the interface of the provider does not have to be
modified." (L829). Our reading: the signature stays, but the provider stops
returning the null its clients tested for, so a client that needed to tell the
case apart loses the distinction, which is this entry's distinguishing-caller
precondition. Fowler's code refactorings keep observable behaviour. This
entry's preservation preconditions are its own (catalogue-moves register
§8.1). The catalogue-smells register's record for CS-35 states no preserved
property.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.6 row C43. Also used: the
underlying `docs/research/decomposition-moves-a.md` row 38 and its interface
notes on Ousterhout 2015, and the example "An error condition callers need not
handle" in `plugins/linkuistics/skills/codebase-design/references/design-examples.md`.
Access here is survey-mediated for Ousterhout, with no fresh primary read. The
corpus example was read directly. No primary text is quoted, and no permission
to reproduce primary prose is inferred from survey access.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-45 and
§1 (access and licences). Its access was full for OORP, from its LaTeX
sources, and summary for Fowler's card and Kerievsky's online entry. The
quotations and line locators are the register's, which it checked against its
saved source texts. OORP is CC BY-SA 3.0, so it is summarised in this entry's
own words and briefly quoted, and no passage is adapted; the books are
summarise-only. Feathers's Pass Null, which the register names as the
test-only contrast, is not evidence here.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-40
and §1 (access and licences). Its access was summary: Ousterhout's CS 190
notes and SE Radio 520 interview, with the book not read. The quotations are the register's, which it
checked against its saved source texts. The source is summarise-only, and
nothing here adapts its wording. The criterion's name, pull complexity down,
gave no alias: it names a direction for any complexity, not this entry's
move. The paragraph on what each source preserves already says that
Ousterhout's advice states no preserved invariant, which covers this reading
too.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-35,
§1 and §5.3. Its access was full for Jerzyk & Madeyski's entries and for
OORP, and summary for Ousterhout: the author's course slides and notes and an
open extract, with the book not read. The quotations are the register's,
which it checked against its saved source texts. Jerzyk & Madeyski's
catalogue is MIT and OORP is CC BY-SA 3.0; each is briefly quoted and neither
is adapted here. Ousterhout's book is summarise-only. The record says that no
false-positive rate was measured. Null Check names a situation, not this
entry's mechanism, so it gives no alias. The record's other sources, and what
was not adopted, are listed in the evidence register's disposition for CS-35.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none.

**Admission record.** Author: the commissioned seed session
`seed-contract-weakening-k137` (revision 1), revised by the integration
session `seed-contract-weakening-k142` (revision 2). Admitter: the integration
session, acting under the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted**. The author and the
admitter of revision 2 are one session, so admission supplies no independent
support; the focused review read revision 1, not this text. Rationale: the full
entry was read against the entry form. `caller-obligation` answers `yes`,
because the predicate requires a recovery repeated by callers. The `requirement`
field is triggered on the published-error branch and is present, scoped to that
branch; the `transition` field is present. The settlement-report near miss tests
a distinguishing consumer (preservation). That is a different fact from the
contrast, which tests a genuine failure that has no normal-case definition
(well-formedness). The evidence register holds the record.

**Revision record.** Substantive revision 2. Revision 1 treated a published
error's removal as an authority precondition with a transition, and did not
account for the dropped outcome. Revision 2 scopes a requirement change record
to that branch and records the outcome as dropped there. Revision 1 had no
recorded application, so no exposure is carried. Consumers identify this text
by its enclosing VCS commit or export digest. An editorial change by
`caller-obligation-merges-k208` merged the catalogue-moves register's CM-45:
two aliases for established names, the catalogues' evidence and a paragraph
stating what each source preserves. No claim changed. An editorial change by
`forces-caller-obligation-k266` merged the catalogue-forces register's CF-40
as evidence for the Forces and the Agent premise's human-era premise, with no
alias, as a second reading of the source DM C43 already rests on. No claim
changed. An editorial change by `smells-caller-obligation-k318` merged the
null-test strand of the catalogue-smells register's CS-35 as evidence, each
credit consistent with a field and no more: two statements of null tests
with the object-scale form, OORP's limit with the one-caller
contraindication, and Ousterhout's one-place remedy with either this entry's
move or the contraindication's alternative for a genuine failure. No alias,
signal, route or relation was added. No claim changed.

Substantive revisions 3 and 4 are material. Revision 3 keyed the `requirement`
field on publication, not on the catcher inventory, and added the separate step
that retires the old error. Revision 4 (review
`publication-scoping-interface-elements-a-review-k561`, F2) removes the
Authority row's permission to offer the redefined operation beside the old one
without the record, and the Alternatives no longer list the opt-in offer as one
that keeps the promise: keeping the old error exempts only that element, and
the redefined operation's callers lose it when offered it. Route, question
revision, aliases and relations are unchanged, and no source support changes.

**Agent premise.** The human-era premise is Ousterhout's: many callers each
pay for an error that one module developer could remove. An agent may make it
cheap to update every caller, so the duplication itself may cost less. The
move's benefit then rests on each caller's reasoning burden and on the risk of
a missed copy, not on editing effort. That is a hypothesis for the trials.
Agents that copy existing handling may also spread the recovery to new callers
unless the operation stops exporting it, and that is a hypothesis too.

## Examples

**Invented positive case.** An application's internal cache module has an
`evict(key)` that raises "not present" when the key is absent. All nine call
sites, all in the same application, catch it and carry on, and the module's
contract is not offered to any party outside the change. One recently added
site forgot to, so it crashes when two evictions race. Redefine `evict` so that
it guarantees the key is absent afterwards. An absent key is then a normal
case. The nine catches go, and the racing site is fixed. No consumer counted
the error, and the "not present" outcome was never published, so it is removed
rather than dropped, on that recorded finding. Test repeated and concurrent
evictions of the same key. Had `evict` been a published library call, the
requirement record would name the dropped "not present" outcome and its owner's
decision, even if all nine sites were in this application and no outside
catcher were known. The raising `evict` would stay beside an opt-in variant
until its owner decided to retire it.

**Invented contrast.** A backup tool's `write_chunk` raises "disk full", and
every caller aborts the backup the same way. The handling is repeated, but no
definition makes a full disk a normal result: the backup must fail and
someone must learn of it. This tests the well-formedness condition, not the
near miss's distinguishing consumer. Keep the error, and consider giving one
owner the abort.
