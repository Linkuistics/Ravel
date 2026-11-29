---
id: no-call-backs-while-invariants-are-broken
substantive-revision: 2
title: No call-backs into a component while its invariants are broken (re-entrancy discipline)
kind: re-conception
entanglements: [split-invariant, joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [re-entrancy discipline, object invariants under re-entrancy]
conditional: [transition, checkability, requirement]
---

# No call-backs into a component while its invariants are broken

Adapted from row D30 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK2.12. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

A component's operation may break its own invariant part-way through, provided
it restores it before returning. If, in between, it calls out to other code,
and that code calls back into the component, the nested call runs against a
broken invariant. The common way of reasoning about invariants, which assumes
each operation starts with the invariant true, is then unsound (Barnett et al.
2004, via CR-A §1.4). The move forbids that situation: no operation of the
component runs while another of its operations has the invariant broken. The
deliveries below are this entry's synthesis of how to meet the restriction:
**restore before calling out**, reordering the operation so that every outcall
happens where the invariant holds; **defer**, queueing notifications until the
update completes; or **refuse**, detecting and rejecting a re-entrant call
while the invariant is broken.

Where the notification point and the re-entrant calls the component accepts
were never published, the move keeps every promise. Where a published
notification is delivered at a different point, or a published re-entrant call
is now refused, the provider stops delivering an outcome it promised, whoever
currently listens or calls, even when every known observer and caller is inside
the change or none is known. That branch earns no preservation credit, and its
[requirement change](#requirement-change) record must be complete before the
move is applied there.

## Selection

**Entanglement.** An invented account ledger's `transfer` debits one account,
notifies its listeners, then credits the other. A fraud listener, on
notification, asks the ledger for its total balance, which is short by the
amount in flight, and freezes the account. The ledger's rule, "the total is
constant", is broken exactly when the listener looks. Checking `balance()`
must now consider every listener that can call it from inside `transfer`.

### Route: split-invariant

**Choose when:** A component keeps a named invariant over its own state; at
least one of its operations calls out to other code at a point where the
invariant is broken; that code can call back into the component; and the
interaction the outcall serves can be met with the invariant restored first,
with the notification deferred, or with the re-entrant call refused. Check
[the preconditions](#conditions), especially the broken-outcall condition and
the needed-interaction condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The restriction, the re-entrancy hazard and its cost in restricted
patterns are CR D30's (Barnett et al. 2004; Leino & Müller 2004). The
deliveries and the needed-interaction condition are synthesis.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. The component is the owner, but a call-back lets a second of
its operations run inside the first, so its operations are not serialised
against its own invariant. The move restores that serialisation. Where the
required interaction needs the nested call at the broken point, the move is
unavailable, and the invariant's timing must be stated instead.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: joint-verification

**Choose when:** A named invariant of one component is to be checked
operation by operation, assuming it at each entry; other components' code runs
inside those operations and can call back; and the same deliveries can meet
the interaction the outcall serves. Check [the preconditions](#conditions).

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. That the common invariant regime is unsound under re-entrancy, and that
the restriction removes the hazard, are CR D30's and CR-A §1.4's.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. A call-back is
interference: another component's code runs inside the owner's operation and
observes or changes its state. The move removes that interference at broken
points. Where no other component's code runs inside the operation, there is
nothing to remove.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The component keeps every operation and its
invariant; the move changes when outcalls happen, or refuses nested entry.
Nothing under one owner is separated, so the current-unit regroup counter-move
is not owed.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes unless a tag is named explicitly.

**Signals:**

- `split-invariant`: an operation notifies listeners, or invokes a supplied
  function, between two updates of state that one rule relates.
- `split-invariant`: a bug appears only when a listener or callback calls back
  into the component that notified it.
- `joint-verification`: a component's invariant proof, or review argument,
  assumes the invariant at each operation's entry, and the component calls
  code it does not control.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The component calls out at a point where its named invariant does not hold | Well-formedness | Trace each operation's outcalls and state whether the invariant holds at each. If every outcall is at a point where it holds, the hazard is absent |
| The outside code can call back into the component, directly or through others | Well-formedness | Trace what each listener or supplied function can reach |
| The interaction each outcall serves can be met with the invariant restored first, with the notification deferred, or with the re-entrant call refused | Preservation | Name what the outside code needs at that point. A pattern such as Composite, in which parts must call their whole mid-update, may need the nested call; routing it through a root instead "would be highly inefficient" (Leavens, Leino & Müller 2007, via CR-A §1.4) |
| Observable behaviour is preserved, including the order and content of notifications that the interface publishes and that consumers rely on | Preservation | Replay each operation's notifications before and after. A consumer that relied on seeing the intermediate state changes behaviour, and a published notification point that moves is a dropped outcome, not a preserved one |
| The invariant concerns this component's state | Well-formedness | An invariant over several objects is where ownership-based invariants are "only a partial solution" (Leavens, Leino & Müller 2007, via CR-A §1.4). Localise it first, with [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) |
| Moving a published notification, or refusing a published re-entrant call, is authorised | Authority | A published notification point, or a published re-entrant call and its outcome, is part of the component's contract whoever currently listens or calls, even when every known listener and caller is inside the change or none is known. Test each element separately, from the component's own interface or contract statement: does it state the point at which the notification is delivered, or offer the nested call and its outcome, to parties outside the change? Where it does, the owner decides, even if the timing is called incidental, and the [requirement change record](#requirement-change) is completed first. Without the record and the decision, keep delivering at the old point and accepting the call. A timing the statement never gave, and a call it never offered, need only that finding for each; the consumer inventory supplies the affected consumers and never decides publication |

**Contraindications and alternatives.** If the interaction needs the nested
call at a broken point, as in parts that must update their whole mid-change,
state in the interface which invariants hold at each outcall, and check the
nested calls against that weaker statement
([State environment assumptions](entry-state-environment-assumptions.md)).
Parkinson (2007) instead argues that properties of aggregate structures should
be the foundation, and Summers, Drossopoulou & Müller (2009) that encoding
invariants into pre- and postconditions "loses important information"; the
sources disagree on the foundation (CR-A §1.4). If the invariant spans several
objects, localise it first.

**Near miss.** An invented playlist component appends a track and updates its
duration total, then notifies listeners; a listener calls back to read the
total. It looks like a call-back during an update. But the notification comes
after both updates, where the rule "the total equals the sum of the tracks"
holds. The distinguishing fact is the broken-outcall condition: no outcall
happens at a broken point, and the design needs no change.

**Forces.** Each operation can assume the invariant at entry, because the
re-entrancy hazard that made per-operation reasoning unsound is gone (Barnett
et al. 2004; Leino & Müller 2004, via CR D30). The costs are restricted patterns such as Observer and Composite
(CR D30), reordered or deferred notifications, and, for the refuse delivery, a
runtime check and an error outcome for callers.

## Application

1. Name the invariant and, for each operation, every outcall and whether the
   invariant holds there.
2. For each outcall at a broken point, trace whether outside code can call
   back.
3. For each such outcall, choose a delivery: restore the invariant first,
   defer the notification to the end of the operation, or refuse re-entrant
   calls while the invariant is broken.
4. For each notification the move would deliver at a different point and each
   re-entrant call it would refuse, read from the component's own interface or
   contract statement whether the point, or the nested call and its outcome, is
   published. A published one is moved or refused only through the requirement
   change record and the owner's decision, even when every known listener and
   caller is inside the change or none is known.
5. Compare the notifications consumers receive, and their order, before and
   after.
6. State in the component's interface when its invariants hold and which
   calls it refuses.

**Transition (conditional field).** Where the notification point, or the
re-entrant call and its outcome, is published, or listeners or callers outside
the change use it, known or not, complete the requirement change record before
the old delivery is withdrawn or the call refused. Deliver the new notification
beside the old one, marking the old as delivered mid-update, and move
consumers one at a time. A refuse guard starts by logging re-entrant calls
without refusing them, which identifies the affected consumers; a refusal
that is only observed to be unused never stands in for the publication test or
the owner's decision. Each step is a supported stopping state; the invariant
argument holds only once no outcall remains at a broken point. The end
condition says when the owner may withdraw the mid-update delivery or turn the
logging guard into a refusal, never whether a record is owed: withdrawing a
published form drops it whoever has moved. It is observable, such as no
mid-update delivery consumed and no logged re-entrant call over a stated window
with every inventoried consumer moved, and it never stands in for the owner's
recorded decision.

**Verification benefit (conditional field).** The property is the component's
invariant, assumed at each operation's entry and established at each exit. With
no call-back at a broken point, each operation is checked against the
component's own operations only, and the re-entrancy hazard that makes that
argument unsound is removed (Barnett et al. 2004; Leino & Müller 2004, T, via
CR D30). The composition obligations that remain are that outside code
respects the refusal or the deferred timing, and invariants over several
objects, where ownership-based methods are "only a partial solution"
(Leavens, Leino & Müller 2007, via CR-A §1.4). CR labels the row Moderate; no
measurement exists for this invented case.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when a notification
point or a re-entrant call the component accepts is a published outcome, its
contract or interface statement offering it to parties outside the change, and
the move delivers the notification at a different point or refuses the call.
It is mandatory even when every known listener and caller is inside the
change, has moved or none is known, since the promise was published whoever
currently listens or calls. Test the notification point and the accepted call
separately: a move may touch one and not the other. Where the old timing was
never stated, or the nested call never offered, record that finding instead for
that element, read from the contract's own statement and not from whether any
consumer is known to rely on it, and leave the rest empty. An element the
component still offers, such as the old mid-update delivery kept beside the new
one, exempts itself only while it is offered; the new delivery or the guard is
not that retention. Keep the record with the campaign's requirement record,
apart from the decomposition work, so that the dropped outcome does not pass
for a simplification.

- **Current promise:** the published notification point, or the re-entrant
  call and its outcome, as stated, and any observed behaviour consumers rely on
  beyond the statement, such as seeing the intermediate state.
- **Proposed revision:** the new notification point, or the refused call and
  its error outcome, with the stage at which the old delivery or the accepted
  call is dropped: when the mid-update delivery is withdrawn or the guard
  starts refusing.
- **Classification:** whether the old timing or call is a required user
  outcome, an external compatibility constraint, an incidental choice or a
  proposed revision (DM C58), with the evidence. A still-published timing or
  call needs its contract owner's decision even if labelled an incidental
  choice. Only an evidenced never-published incidental choice, or an
  authorised revision, lets this branch proceed. A notification or call the
  component was owed but never published still needs its accounting and its
  owner's approval for a drop.
- **Affected consumers:** each inventoried listener or caller that relied on
  the old timing or call, and whether the new one meets its need, and any whose
  use the inventory cannot see; or the finding that none is known, which does
  not retract the promise.
- **Authorising owner:** the party who owns the published interface, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** restore the invariant before the
  existing outcall, which keeps its timing; keep the old mid-update delivery
  and accepted call beside the new ones, which drops nothing while they stay;
  state the weaker invariant that holds at the outcall instead; or leave the
  design as it is. Register these as alternatives before the revision is
  chosen.

## Result

**Contracts.** No operation of the component runs while another of its
operations has the invariant broken. Outcalls happen only where the invariant
holds, or are deferred to the end of the operation; re-entrant calls at a
broken point, if any remain possible, are refused with a stated outcome. The
interface states when the invariant holds. Where the notification point or an
accepted re-entrant call and its outcome was published, the requirement record
names what is dropped, who authorised it, and the withdrawal condition,
whoever has moved or none is known.

**Preserved obligations.** Preserve each operation's result, the invariant, and
the notifications the interface publishes and consumers rely on.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the invariant against nested calls | Removed: no nested call runs at a broken point | Each outcall's point, traced; a re-entrant call at a broken point is refused |
| Notify consumers | Kept, moved to a point where the invariant holds, for a notification point never published. A published point is not moved on this row: it is dropped on the row below | The notification sequence, before and after; the component's own statement of the point |
| Respect the refusal or deferred timing | Introduced for outside code, as an environment assumption | The interface states it; callers' traces |
| Deliver a published notification mid-update | Unchanged while the old delivery is offered. Withdrawing it drops it whoever has moved or none is known, on the owner's recorded authorisation, with no preservation credit; the new delivery at the end of the update is a different element and does not stand in for it | The component's own interface or contract statement of the notification point; the requirement record and the owner's decision |
| Accept a published re-entrant call, and its outcome | Unchanged while the guard only logs. Refusing it drops it whoever has moved or none is known, on the owner's recorded authorisation, with no preservation credit; the refusal's error outcome is a different element and does not stand in for it | The component's own statement of the accepted call and its outcome; the requirement record and the owner's decision. The consumer inventory supplies the affected consumers and never decides publication |

**Costs and failure modes.** Restricted patterns; deferred notifications that
arrive later than before; a runtime guard and its error outcome. The move fails
where the interaction needs the nested call at a broken point, and it does not
by itself cover invariants over several objects.

## Check and recovery

Check **preservation** by replaying each operation with every listener,
including one that calls back, before and after. These are proposed checks,
not results.

Check **improvement** by listing each outcall and confirming the invariant holds
at it, and by attempting a re-entrant call at each remaining broken point.
Falsifiers include an outcall at a broken point, a listener that relied on the
intermediate state, a nested call that the guard does not catch, a published
notification point moved, or a published re-entrant call refused, with an empty
requirement record because the inventory showed no listener or caller relying
on it, and a published call refused because only the notification point was
found unpublished, or the reverse.

**Inverse/recovery.** Before the old mid-update delivery is withdrawn and the
guard starts refusing, recovery is to keep or restore them and route listeners
back; nothing else changed. After withdrawal, move the outcalls back to their
former points and remove the guard; the invariant argument again depends on
every listener's behaviour. A published notification point that was moved is
restored as an interface change for its consumers, and following the transition
in reverse, never on an observation that no consumer remains.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [State environment assumptions](entry-state-environment-assumptions.md) | The interaction needs the nested call: state which invariants hold at each outcall instead |
| `requires` | [One consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) | The invariant relates several objects' state; localise it before applying the restriction |
| `alternative-to` | Baseline: leave as is | Every outcall already happens where the invariant holds |

## Evidence

**Origin.** Adapted from CR's D30 design choice, the synthesis's row EK2.12.
The routing predicates, preconditions, deliveries, near miss, cases and field
structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| The common invariant regime, in which an operation may break the invariant if it restores it before returning, is unsound under re-entrancy | CR D30 and CR-A §1.4: Barnett et al. 2004 (T), "Nothing prevents this reentrancy situation"; Leino & Müller 2004 (T), "if P calls back into m, then m may erroneously divide by 0" |
| No call-backs while invariants are broken removes the hazard, and restricts Observer- and Composite-like patterns | CR D30 (R, Moderate) and CR-A's D30 row (§5.5) |
| Call-backs and multi-object invariants are the two complications in scaling class invariants; ownership-based invariants are only a partial solution | CR-A §1.4: Parkinson 2007 (A); Leavens, Leino & Müller 2007 (A) |
| The foundation is disputed: aggregate-structure properties, or invariants kept separate from pre- and postconditions | CR-A §1.4: Parkinson 2007 (A); Summers, Drossopoulou & Müller 2009 (A) |
| The three deliveries, the needed-interaction condition and the published branch | New synthesis, applying DM C58's classification and the requirement-field pattern settled by `seed-contract-weakening-k142`, keyed on publication of the notification point and of the accepted re-entrant call, whoever currently listens or calls, not on the consumer inventory (`publication-scoping-access-and-calls-k550`) |
| The routing answers, boundary effect and near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The support is formal-methods theory from one survey's corpus; the surveys
record no measured design case.

**Mining provenance.** Exact material used: the repository surveys
`docs/research/compositional-reasoning.md` §10.1 row D30 and interface item I6,
and `docs/research/compositional-reasoning-a.md` §1.4, §1.5's inference on
extension points and its D30 row (§5.5). Access is survey-mediated, not a fresh
primary-source read. Short quotations are the survey's quotations of its
sources.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-ownership-and-aliasing-k149`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; `split-invariant`
answers `yes` because the move restores the owner's serialisation of its own
operations, and `joint-verification` answers `yes` because a call-back is
interference by another component's code; the playlist near miss tests the
broken-outcall condition. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.

Substantive revision 2, by `publication-scoping-access-and-calls-k550`, is
material. It keys the `requirement` field on publication of the notification
point and of the accepted re-entrant call, tested separately from the
component's own statement, not on whether every consumer is inside the change
or none relies on the old timing: the record is owed even when every known
listener and caller is inside the change or none is known, and only an element
never published, or one the component still offers, exempts itself. The
incidental-label sentence is replaced by the contract owner's decision for any
still-published timing or call. The Authority precondition, Application (a new
publication-reading step), the Transition and its end condition, the logging
guard's role, the Contracts text, the Preserved obligations rows (the
notification row now excludes a published point, and the single drop row is
split into the mid-update delivery and the accepted call), the falsifiers, the
Inverse/recovery paragraph and the positive case state the same test. Routes,
aliases, relations, questions and sources are unchanged and no quotation was
added.

**Agent premise.** CR records the obligation as unchanged by who does the
work. An agent adding a listener may not see that it runs mid-update, which
would favour stating the restriction in the interface; that is a hypothesis
for the trials, not documented evidence.

## Examples

**Invented positive case.** In the ledger above, move the notification after
the credit, so that `transfer` calls out only where the total is constant; the
fraud listener now sees consistent balances. The ledger's interface statement
offers its notifications only to listeners inside the repository and states no
point at which they arrive, and it offers no nested call into `balance()` from a
listener, so neither the notification point nor the accepted call was
published: the move proceeds on that finding for each, with no requirement
record, and the listener never relied on seeing money in flight. Had the
statement promised notification before the credit to separately released
listeners, the record and the owner's decision would be owed before the move,
even if the fraud listener were the only known user. Replay a transfer with the
listener before and after.

**Invented contrast.** An invented document outline is a tree of sections,
each keeping its word count and its parent's total; a section notifies its
parent mid-update, and the parent reads the section's children to recompute. A
designer proposes forbidding the call-back. The outcall is at a broken point,
so the near miss's condition holds; but the parent must read the child during
the update, and routing every change through the root would be inefficient.
The failing condition is the needed-interaction (preservation) condition:
state in the interface which totals hold at the notification instead.
