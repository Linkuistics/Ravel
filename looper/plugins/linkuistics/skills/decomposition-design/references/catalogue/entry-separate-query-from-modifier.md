---
id: separate-query-from-modifier
substantive-revision: 3
title: Separate the query from the modifier (command–query separation)
kind: redraw
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [command-query separation]
conditional: [requirement, transition]
---

# Separate the query from the modifier

Adapted from row C45 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK5.4. The cases below are invented. They are not
executions or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

## Selection

**Entanglement.** One operation both answers a question about the supplier's
state and changes that state. A caller cannot learn the answer without causing
the change. Callers that only want to look must tolerate the change, undo it,
or keep their own copy of the answer so that they never ask twice. Asking twice
gives a different answer, so the answer's meaning depends on how often and in
what order callers ask.

### Route: caller-obligation

**Choose when:** A named operation returns an answer about the supplier's state
and also changes state that its callers can observe; some callers want the
answer without the change, or guard, undo or cache around the operation so as
not to repeat the change; no consumer needs the answer and the change as one
atomic step; and a query can be defined over the supplier's state that returns
the same answer without an observable change. Check
[the preconditions](#conditions), especially the atomicity condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The fused operation and its split are Meyer's and Fowler's via DM C45.
The atomicity qualification generalises Fowler's stated exception.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol. When several callers each keep a
guard ("already asked"), an undo step or a cached answer around the operation,
they duplicate a protocol, which gives `yes`. A single caller that cannot
observe the state without changing it pays the cost without duplicating
anything, which can give `no`. The move applies in both cases.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The supplier owns both the query and the command
afterwards, as it owned the fused operation before. No responsibility or
invariant is separated across owners. The only responsibility that separation
could split is the pairing of the answer with the change, and a consumer that
needs that pairing fails the atomicity precondition below. It does not reserve
a regroup. The current-unit regroup counter-move is not owed by this entry.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `caller-obligation`: callers wrap an operation in a flag, a saved copy of its
  result or a compensating call, because calling it again would change what it
  reports.
- `caller-obligation`: a diagnostic, test or log statement that only reads the
  operation's answer changes the behaviour it was meant to observe.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The answer and the change are named separately: what the operation reports, and which state it changes that callers can observe | Well-formedness | Read the operation's contract and trace which state its callers can observe afterwards. Internal effects that no caller can observe, such as a cache fill, are not a change here |
| A query can return the same answer without an observable change | Well-formedness | Define the query over the supplier's state. If the answer exists only as a by-product of the change, such as a generated identifier, the move does not apply to it |
| No consumer needs the answer and the change as one atomic step | Preservation | For each consumer that uses both, check whether another party can change the state between a query and the following command. If it can and the consumer depends on the pair, keep the fused operation, or make the command check and act in one step ([Assign each condition to its authority](entry-assign-obligation-to-its-authority.md)) |
| The command has the same effect as the fused operation had | Preservation | Compare the state after the command with the state after the fused operation, for the same prior state |
| Callers pay for the fusion: guards, undo steps, cached answers, or observations that disturb what they observe | Quality | Count the callers that do. An unsupported prediction makes this a probe candidate |
| Retiring a published fused operation, or making it return nothing, is authorised | Authority | A published answer is part of the operation's contract whoever currently uses it, even when every known caller is inside the change, has moved to the query or none is known, and even when every known consumer's need survives the split. Take the test from the operation's own contract or interface statement: does it offer the answer to parties outside the change? Where it does, the operation's owner decides, even if the answer is called incidental, and the [requirement change record](#requirement-change) is completed first. Without the record and the decision, keep the fused operation as it is; adding the query and the command beside it drops nothing. An answer never published needs only the finding that it was not, and that exempts only the answer: retiring the whole operation also ends its offered call and its state change, which need their own publication read from the same statement, the owner's decision and a dropped disposition for any that was published |

**Contraindications and alternatives.** If a consumer needs the answer and the
change together, as a stack's pop or a ticket dispenser's "take the next
number" does, keep the fused operation. Fowler keeps it for pop. If callers
query and then act, and their action races with another party's, the fault is
a check-then-act protocol rather than a fused query. Make the supplier check
and act in one step
([Assign each condition to its authority](entry-assign-obligation-to-its-authority.md)).
If no caller pays for the fusion, leave it: the split adds a call.

**Near miss.** A ticket dispenser's `take_next()` returns a number and advances
the counter, so it looks like a fused query and modifier. Splitting it into
`peek()` and `advance()` would let two customers who peek before either
advances receive the same number. The distinguishing fact is that consumers
need the answer and the change as one atomic step, which is the preservation
condition. Keep `take_next()`. A pure `peek()` may still be added beside it for
a display that only watches the counter.

**Forces.** A pure query can be repeated, reordered and called from checks
without changing what it reports. The split costs an extra call. A caller that
needs both must sequence them, which is safe only when nothing can intervene.
(DM C45)

## Application

1. The designer names the answer and the observable change, and lists the
   callers of the fused operation, with what each one uses.
2. The designer confirms that no consumer needs the two as one atomic step. If
   one does, the designer stops and keeps the fused operation for that
   consumer.
3. The supplier adds a query that returns the answer and changes nothing that
   callers can observe.
4. The supplier adds a command that makes the change and returns no answer, or
   only an outcome of the change itself, such as a failure.
5. Callers move one at a time. A caller that only wanted the answer calls the
   query and drops its guard, undo or cached copy. A caller that wanted the
   change calls the command.
6. A fused operation is then removed only when neither its answer nor the call
   itself, with the change it offers, was ever published, on that finding. A
   never-published answer lets the operation stop returning it, with the
   operation's call and change still offered, and exempts nothing more. Where
   the answer, the call or its change is published, the operation stays, with
   its answer and its change, until the requirement change record and the
   owner's decision authorise its retirement, even when every known caller
   has moved or none is known.

**Transition (conditional field).** The fused operation is offered to parties
outside the change, or consumers outside it use it, known or not. Where its
answer, its call or the change it offers is published, complete the requirement
change record before retiring the operation or making it return nothing. Publish the query and the command beside
it, and keep the fused operation's behaviour unchanged. Both the fused
operation alone and all three operations together are supported stopping
states. Consumers migrate one at a time. The end condition says when the
operation's owner may retire the fused operation, never whether a record is
owed: the retirement drops the published answer whoever has moved. It is
observable, such as no call of the fused operation over a stated window with
every inventoried consumer moved, and it never stands in for the owner's
recorded decision. A consumer found to need the answer and the change
atomically keeps the fused operation, which is then not retired.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the fused
operation's answer, its call or the change it offers is a published outcome,
its contract offering it to parties outside the change, and that element is to
be removed, by retiring the operation or by making it return nothing. It is mandatory even when every known caller is
inside the change, has moved to the query or none is known, since the promise
was published whoever currently uses it. Where the answer was never published,
record that finding instead for the answer; the call and its change need the
same finding before the operation itself is retired, and are otherwise recorded
as dropped. A fused operation that
stays offered exempts only the answer and the change it still delivers, and only
while it is offered; the new query and command are not that retention. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that dropping the answer does not pass for a simplification.

- **Current promise:** the fused operation's published result, as stated, and
  any observed behaviour that consumers rely on beyond the statement, such as
  the order in which repeated calls report.
- **Proposed revision:** the query's and the command's contracts, and the fused
  operation's answer named as dropped from the command, with the stage at which
  it is dropped: when the fused operation retires or stops returning it.
- **Classification:** whether returning the answer with the change is a
  required user outcome, an external compatibility constraint, an incidental
  choice or a proposed revision (DM C58), and the evidence. A still-published
  answer needs its contract owner's decision even if labelled an incidental
  choice. Only an evidenced never-published incidental choice, or an authorised
  revision, lets this branch proceed. An answer the operation was owed to report
  but never published still needs its accounting and its owner's approval for a
  drop.
- **Affected consumers:** each inventoried consumer of the fused operation, what
  it uses the answer for, and whether the query followed by the command meets
  that need, and any whose use the inventory cannot see; or the finding that
  none is known, which does not retract the promise. A consumer that needs the
  pair atomically is not affected, because the fused operation stays for it and
  is then not retired.
- **Authorising owner:** the party who owns the operation's published contract,
  and the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** keep the fused operation, with its
  answer and its change, beside the new query and command, since adding them
  drops nothing while it stays; publish only the query beside it; or leave the
  design as it is. Register these as alternatives before the revision is chosen.

## Result

**Contracts.** The query returns the answer and changes nothing that callers
can observe, so it can be called any number of times. The command makes the
change. A caller that needs both calls the query and then the command, and owns
that order. That is safe only because no consumer needed them atomically. Where
the fused operation's answer, call or change was published, the requirement
record names what is dropped, who authorised it, and the retirement condition,
whoever has moved. A fused operation that some consumer needs atomically remains, with its
old contract.

**Preserved obligations.** Preserve the state change for every prior state, the
answer for every prior state (the query's, and the fused operation's while it
stays offered), and every atomic answer-with-change that a consumer needs,
which the fused operation keeps delivering for it.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Report the answer | Moved from the fused operation to the query, in the supplier | The query and the fused operation agree for the same prior state |
| Make the change | Moved from the fused operation to the command, in the supplier | The state after the command equals the state after the fused operation |
| Keep the answer free of observable change | Introduced for the query | Two consecutive queries agree, and callers observe no state change between them |
| Order the query before the command, for a caller that needs both | Introduced for that caller | Review of each such caller, and the atomicity check that nothing intervenes |
| Guard, undo or cache around the fused operation | Removed from each caller that only wanted the answer: no party still owes it | Each caller's behaviour, before and after |
| Offer the fused call and its change | Unchanged while the operation exists. Where the call or its change was published, retiring the operation drops it whoever has moved, on the owner's recorded authorisation, with no preservation credit; the command's own change is a different element and does not stand in for it | The operation's own contract statement for the call and the change; the requirement record and the owner's decision |
| Return the answer with the change | Removed only for an answer never published, on the finding that it was not. Where it was published, dropped from the command and, when the fused operation retires or stops returning it, from that operation, on the owner's recorded authorisation, whoever has moved or none is known, with no preservation credit, and unchanged in the fused operation while it exists | The operation's own contract statement for publication; the requirement record and the owner's decision. The consumer inventory supplies the affected consumers and never decides publication |

**Costs and failure modes.** Callers that need both make two calls. A caller
that sequences them where another party can intervene gains a race that the
fused operation did not have. A query that still changes something observable,
such as a read counter that drives eviction, keeps the entanglement under a new
name.

## Check and recovery

Check **preservation** by comparing, for the same prior states, the fused
operation's answer with the query's and its resulting state with the
command's. Then compare each migrated caller's behaviour before and after.
These are proposed checks, not results.

Check **improvement** by counting the callers that guard, undo or cache around
the operation, which should be none among the migrated callers, and by calling
the query twice in a test. Falsifiers are a query whose second call differs
from its first, a caller that still needs a guard, a caller whose query and
command another party can separate, and a published fused operation retired, or
made to return nothing, with an empty requirement record because the inventory
showed no user of its answer, and a published fused operation retired because
only its answer was found unpublished.

**Inverse/recovery.** Before the fused operation is retired, recovery is to
route callers back to it. Nothing else changed. After retirement, restoring it
is a contract change and follows the transition in reverse.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: keep the fused operation | A consumer needs the answer and the change as one atomic step (Fowler's pop), or no caller pays for the fusion |
| `alternative-to` | [Assign each condition to its authority](entry-assign-obligation-to-its-authority.md) | Callers query and then act, and the action races with another party's: the supplier should check and act in one step |
| `alternative-to` | Add the pure query beside the fused operation, and keep the fused operation (unlinked) | Some callers want only the answer, and a published consumer needs the fused result |
| `inverse-of` | Recombine the query and the command into one operation (unlinked) | Callers that need both find the ordering unsafe or too costly; a contract change once published |

## Evidence

**Origin.** Adapted from DM's C45 transformation. The routing predicate,
preconditions, near miss, cases and field structure are our synthesis. They are
not quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| One call that answers and changes state can be split into a pure query and a command, and the query can then be repeated | DM C45 reports Meyer and Fowler 2005 (A). DM-A's hidden-state notes quote Meyer: "asking a question should not change the answer". One survey only, and no measured result |
| The split costs an extra call, and Fowler breaks the rule for pop | DM C45 and DM-A row 40 (A) |
| The atomicity precondition: a consumer that needs the answer and the change together keeps the fused operation | New synthesis, generalising Fowler's pop exception. The check-then-act owner operation in `codebase-design` is the corpus's statement of the same hazard (DM §13) |
| The routing answer, the boundary effect, the published-answer branch and the near miss | New synthesis. The branch follows the requirement-field pattern settled by `seed-contract-weakening-k142`, keyed on publication of the answer, whoever currently uses it, not on the caller inventory (`publication-scoping-interface-elements-b-k549`) |
| The refactoring is catalogued for its callers' sake | Fowler's Separate Query from Modifier (card; summary access), motivated in *Refactoring* 2nd ed. ch. 3, Mutable Data: "In APIs, use Separate Query from Modifier (306) to ensure callers don’t need to call code that has side effects unless they really need to." Via the catalogue-moves register, CM-47 (A). Supports the route's callers who want the answer without the change |
| Fowler's pop exception, at its source | Fowler's CommandQuerySeparation bliki: "Popping a stack is a good example of a query that modifies state.", ending "I'm prepared to break it to get my pop." Via the catalogue-moves register, CM-47 (A). Supports the atomicity precondition and the first contraindication, which the row above cites through DM |
| The rule is named in the legacy-code literature | Feathers's Command/Query Separation (*Working Effectively with Legacy Code* ch. 10, from the index; name only). Via the catalogue-moves register, CM-47. A name only; the command-query separation alias already covers it |
| Observation without observable side effects and separately stated commands have domain-design precedent | Catalogue-solutions CS-18: Evans’s [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), printed p. 21, complete summary (primary re-read; A). General-form consistency evidence for the existing pure-query/command mechanism only. It supplies neither a named fused operation, callers paying for fusion, same-answer/effect equivalence nor this entry’s no-required-atomic-pair condition. The source’s command guidance does not authorise dropping an existing return value. No new route, alias, obligation, check or requirement exemption |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.6 row C45 and §13. Also used: the
underlying `docs/research/decomposition-moves-a.md`, row 40, its hidden-state
notes quoting Meyer, and its bibliography entry for Fowler's
"CommandQuerySeparation". Access here is survey-mediated, with no fresh read of
Meyer or Fowler. No primary text is quoted beyond the survey's short quotation.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-47 and
§1 (access and licences). Its access was summary for Fowler's card, chapter 3
excerpt and bliki, and name only for Feathers. The quotations are the
register's, which it checked against its saved source texts; both books are
summarise-only, so nothing here adapts their wording.

The editorial `solutions-interface-and-retrieval-k534` contribution is mapped
in `docs/catalogue-evidence/solutions-interface-and-retrieval-k534.md` in the Grove repository.
For catalogue-solutions CS-18, the saved primary DDD Reference’s complete Side-Effect-Free Functions summary, printed p. 21 (PDF index 27), was re-read and the public PDF opened. CC BY 4.0; fresh summary only. The full 2004 book stays unread. This is teaching argument, not another measured application of the sources already reported here; the external record retains every unsupported strand.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-protocol-contracts-k138`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. `caller-obligation` answers `either`, because the
predicate admits duplicated guards and a single caller that cannot observe
without changing. The ticket-dispenser near miss tests the atomicity
(preservation) condition. That is a different fact from the contrast, which
tests whether any caller pays for the fusion (quality). The evidence register
holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `caller-obligation-merges-k208` merged the catalogue-moves register's
CM-47 as evidence; the established name was already an alias. No claim
changed.

An editorial change by `solutions-interface-and-retrieval-k534` adds the
solutions register’s scoped consistency evidence only. Substantive revision
1, its original admission and untested exposure remain. No semantic field,
alias, route, relation, obligation, check or example changes; the external
record maps old/new locators and unsupported contracts.

Substantive revision 2, by `publication-scoping-interface-elements-b-k549`, is
material. It keys the `requirement` field on publication of the fused
operation's answer, not on whether every caller is inside the change: the record
is owed even when every known caller has moved to the query or none is known,
and only an answer never published, or one the retained operation still
delivers, exempts itself. The incidental-label sentence is replaced by the
contract owner's decision for any still-published answer. The Authority
precondition, Application step 6, the Transition and its end condition, the
Contracts and Preserved obligations text, the answer-with-change obligation row,
the falsifiers and the positive case state the same test. Routes, aliases,
relations and questions are unchanged and no source support or quotation was
added.

Substantive revision 3, by `publication-scoping-interface-elements-b-k564`,
integrates review `publication-scoping-interface-elements-b-k563` F3. Changed:
the answer-only exemption no longer permits retiring the whole fused operation.
A never-published answer lets the operation stop returning it, but retiring the
operation also ends its offered call and its state change, so the Authority
precondition, Application step 6, the Transition, the requirement paragraph,
the Contracts text, a new obligation row, the falsifiers and the positive case
test the call and the change for publication too. Routes, aliases, relations,
questions, sources and quotations are unchanged. Revision 2 had no recorded
application, so no exposure is carried.

**Agent premise.** The human-era premise is that the rule helps a reader who
trusts an operation's name to tell a question from a command. An agent that
explores a system by calling operations, adding assertions or logging answers
may disturb the state it observes when a query is fused with a change. That is
a hypothesis for the trials. The atomicity condition is semantic, and it does
not change with who writes the calls.

## Examples

**Invented positive case.** A savings-account library's
`balance_with_interest()` returns the balance and also posts the interest
accrued since the last call. Three report generators each keep an "already
posted today" flag, because a second call would post interest again. The
library owns the account state, and no caller needs the balance and the
posting as one atomic step, since posting is scheduled once a day. Split it
into `balance()`, which reports, and `post_interest()`, which the daily job
calls. The report generators drop their flags one at a time. The library's
interface statement offers `balance_with_interest()` to no one outside the
repository, and the three generators are its only callers, so neither the
answer nor the call, with the posting it offers, was published: the operation is
then removed on that finding, with no requirement record. Had the statement offered it to separately released
callers, the record and the owner's decision would be owed before it was
retired, even if the three generators were its only known users.

**Invented contrast.** A logging sink's `write(line)` returns the number of
bytes written. No caller treats that number as a question about the sink's
state, and no caller guards, undoes or caches around the call. Splitting off a
query would add a call and remove no caller work. This tests the quality
condition rather than the near miss's atomicity. Leave it as it is.
