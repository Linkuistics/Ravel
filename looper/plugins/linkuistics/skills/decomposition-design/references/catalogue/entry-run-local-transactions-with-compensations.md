---
id: run-local-transactions-with-compensations
substantive-revision: 6
title: Run local transactions with compensations (saga)
kind: re-conception
entanglements: [step-coordination, requirement-coupling]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [saga, saga with compensations, compensating transactions]
conditional: [transition, requirement]
---

# Run local transactions with compensations

Adapted from row C40 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK3.8. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route for your tag,
its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to.

A long unit of work spans several owners and is, or would be, one transaction
across them. The move runs it as a sequence of local transactions, one per
owner, each paired with a compensation that semantically undoes it; when a
later step fails, the completed steps' compensations run (DM C40, citing
Garcia-Molina & Salem 1987). Two properties are given up. There is no
isolation: other work sees the intermediate states. And undo is semantic only:
compensation "does not necessarily return the database to the state that
existed" (DM-A §2.2, quoting Garcia-Molina & Salem).

The limits are the move's first fact, not its footnote. Irreversible "real"
actions, such as a shipped parcel or a sent message, cannot be compensated
(Gray 1981), compensations can themselves fail, and anomalies from the missing
isolation need countermeasures (DM C40; DM-A row 35). Richardson names one,
the semantic lock: a pending state stops other work from updating an entity
while a saga is changing it, and a command that meets the pending state is
refused and its caller told to try again later (MIO, through the
catalogue-coordination register's CC-17). The lock keeps conflicting work off
the pending state; it does not hide that state from a reader. A study of
microservice applications reports that sagas are rare in practice (Laigner et
al. 2021, via DM C40). The survey found no empirical study of defects in saga
or compensation logic (DM-A §11). The evidence is one survey's corpus: one
advocacy-level paper, one theory-level limit and one measurement of use; and,
for the countermeasure and the rule for which steps need a compensation, the
author's own writing, read in full by a mining register.

## Selection

**Entanglement.** An invented travel-booking service reserves a flight, a hotel
and a car from three separate providers for one trip. The trip is promised as
a whole: the customer is not charged for a partial trip. The providers cannot
join one transaction, and holding all three reservations open until the last
confirms would block each provider's inventory for minutes.

### Route: step-coordination

**Choose when:** Steps at several owners must together reach an outcome the
external promise names, or be undone; the owners cannot commit through one
protocol, or holding the steps open is unacceptable; every step has a
compensation whose semantic undo the promise accepts, or is an irreversible
step placed after every step that can fail; and the promise tolerates other
work seeing intermediate states. Check [the preconditions](#conditions),
especially the compensation condition and the isolation condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. Local transactions with compensations, the lost isolation, semantic
undo and the failure cases are DM C40 (Garcia-Molina & Salem 1987; Gray 1981;
Laigner et al. 2021, via DM-A row 35 and §2.2).

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. The move applies
when it is: the promised outcome needs every step or none, and the saga is an
explicit protocol for it, sequencing the steps and their compensations. Where
the sequence is incidental, redesigning the dataflow may remove it, and the
`no` stream applies.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: requirement-coupling

**Choose when:** A promised all-or-nothing result spans parties that fail
independently; a coordinated commit is unavailable or too costly; and the
promise can be kept in its semantic form, every step completed or compensated,
with intermediate states visible. Where a published promise named isolation or
exact undo, its owner authorises the weaker form first. Check [the
preconditions](#conditions), especially the isolation condition and the
authority condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; as for the other route.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `requirement-coupling` question asks whether the
coupling arises from a promised atomic result across independently failing
parties. The move applies when it does: it keeps the result's all-or-nothing
outcome by compensation rather than by one commit, which is the weaker promise
the question's `yes` side allows once authorised. Where the promise requires
isolation and cannot be revised, [keep the coordination](entry-keep-the-coordination.md).
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates one atomic unit of work into local transactions,
one under each owner, and a coordinator that sequences them and their
compensations. Before, one transaction owned the whole outcome; afterwards,
each owner commits its own step and the saga owns the outcome. A
responsibility under one owner is separated, so the current-unit regroup
alternative is owed: where the participants' state can live under one owner,
put it in one consistency unit and use its local transaction (see
[Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

**Signals:**

- `step-coordination`: a multi-step operation across owners leaves partial
  results after a failure, and the repair is written case by case.
- `step-coordination`: a transaction spans several owners and holds locks or
  reservations while waiting for a slow or remote step.
- `requirement-coupling`: a promise names an all-or-nothing outcome across
  parties that cannot join one commit protocol.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Every step that can be followed by a failure has a compensation | Well-formedness | For each step, write its compensation. An irreversible step, such as shipping or sending a message, has none (Gray 1981, via DM C40); place it after every step that can fail, or the move does not apply |
| Each compensation's semantic undo is acceptable to the promise | Preservation | For each compensation, state what it leaves behind, such as a refund instead of an unmade charge. Compensation "does not necessarily return the database to the state that existed" (DM-A §2.2) |
| Other work may see intermediate states | Preservation | Name each reader of the owners' state during the saga, what it must not see and what it must not act on. Anomalies from the missing isolation need countermeasures (DM-A row 35). One, for work that must not act on a partial state, is a semantic lock: a pending state on the entity, which each command that must not act on it checks, refusing the command so that its caller retries later (MIO, CC-17). The pending state stays visible: the lock hides nothing from a reader |
| Compensations complete, or their failure has a stated handling | Well-formedness | Name what happens when a compensation fails: retry, escalation or manual repair. Failing compensations are a named failure case (DM C40) |
| The unit of work is long enough, or its owners separate enough, that one transaction is unavailable or too costly | Quality | Name why [keep the coordination](entry-keep-the-coordination.md) or one consistency unit does not fit. Sagas are rare in practice (DM C40) |
| Observable behaviour is preserved where every step succeeded before | Preservation | Replay the unit of work with and without a failure at each step, before and after, and with a concurrent command against each state a semantic lock holds. A refusal that changes an outcome the command had before, such as its acceptance, its completion within the call after any wait, its completion after the submission without a resubmission, or its order among other commands, is a changed outcome for its caller, recorded on the refusal branch where a contract published that outcome |
| Changing a published isolation, exact-undo or command-outcome promise is authorised | Authority | Where a published contract promised that no partial state is visible, that a failed unit leaves no trace, or an outcome for a command which a semantic lock would refuse while the unit runs (whatever the contract published, with its timing, ordering and retry terms: for example its acceptance, its success within the call at once or after a bounded wait, its completion after the submission without a resubmission, or its order among other commands), the owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If the owners can commit through one
protocol within the bounds, [keep the coordination](entry-keep-the-coordination.md)
and keep isolation. If the participants' state can share one owner, [put each
invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md).
If the process can gather its contributions and decide once, [accumulate then
coordinate once](entry-accumulate-then-coordinate-once.md) has fewer steps to
undo. If a step is irreversible and cannot be moved last, the move fails:
keep the coordination, or revise the promise. If the only need is that a
message follows a committed change, [the transactional
outbox](entry-transactional-outbox.md) needs no compensation.

**Near miss.** An invented payroll run debits the company account and credits
each employee within one bank, and a designer proposes a saga with
compensating reversals. It looks like the entanglement: many steps, and a
failure part-way leaves a partial run. But the bank's ledger is one owner and
its transaction covers every posting in the run. The distinguishing fact is
the quality condition that one transaction is unavailable: it is available, so
compensations would buy only lost isolation.

**Forces.** Each owner commits locally and holds nothing open across owners,
so the unit of work survives slow steps and owners outside any shared
protocol (DM C40). The costs are a compensation for every step, lost
isolation with its anomalies, undo that is semantic only, and compensations
that can fail (DM C40), with each countermeasure's own price: a semantic lock
adds pending states, a check of them in every command that must not act on
one, and retries for the callers it refuses (MIO, CC-17). The sources
disagree on whether compensation is enough: often, for Garcia-Molina &
Salem; not, for Gray and Greenfield et al., because real actions cannot be
undone and isolation is missing (DM-A §11).

## Application

1. Name the unit of work, its steps and owners, and the promise it keeps.
2. Write each step's compensation and what it leaves behind; move each
   irreversible step after every step that can fail.
3. Name each reader of intermediate states and the countermeasure it needs:
   one that hides a state from a reader that must not see it, or one that
   stops work that must not act on it. For a semantic lock, which does the
   second and leaves the state visible, give the entity a pending state while
   the saga changes it, make each command that must not act on that state
   check it and refuse, and name each refused command's caller and how it
   retries.
4. Choose who sequences the steps, one coordinator or each step triggering the
   next, and record the saga's state so it can resume after a crash.
5. Replace the spanning transaction, or the case-by-case repair, one unit of
   work at a time; replay a failure at every step.
6. Record the steps, compensations, countermeasures and compensation-failure
   handling.

**Transition (conditional field).** Units of work already in progress under
the old transaction finish under it; new units start as sagas. Readers outside
the change keep a path that hides intermediate states wherever a contract
published isolation, whether or not any such reader is known, or their data
does not move until the requirement record's authorisation is recorded. Where a semantic lock will refuse a command whose
callers are outside the change, the command keeps its old outcome until each
such caller can retry; where a contract published that outcome, it keeps it
also until the requirement record's authorisation is recorded. A caller's
ability to retry readies the migration; it does not authorise the change, and
an unapproved record authorises nothing.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on two branches. On the
isolation branch, a published contract promised that no partial state of the
unit of work is visible, or that a failed unit leaves no trace, and the saga
now exposes intermediate states and undoes by compensation. On the refusal
branch, a published contract promised an outcome for a command on the
participants' state, and a semantic lock now refuses the command while a unit
of work runs, so that the outcome can come only from a later submission. The
outcome is whatever the contract published, with its timing, ordering and retry
terms; the cases include the command's acceptance, its success within the call
at once or after a wait the contract bounds, its completion after the
submission has returned, by a reply or an event, without a resubmission, and
its order among other commands, which resubmissions can change. The list is
not exhaustive. Where no such promise was published, record that finding
instead and leave the rest empty. Keep the record with the campaign's requirement record, apart from the
decomposition work, so that the lost isolation or command outcome does not
pass for a simplification.

- **Current promise:** the published isolation or exact-undo guarantee; on
  the refusal branch, the command's published outcome that the refusal
  changes, as the contract states it, with any timing, ordering or retry
  terms: for example its acceptance, its success within the call with any
  bound on the wait, its completion after the submission without a
  resubmission, or its order among other commands. Name what is lost, not an
  outcome the provider still supplies.
- **Proposed revision:** every step completed or compensated, with visible
  intermediate states and the traces each compensation leaves; on the refusal
  branch, the command refused while the unit runs, with an error that tells
  its caller to try again later, and the published outcome only from a later
  submission after the unit ends; no order among resubmitted commands is
  promised unless a named mechanism enforces it.
- **Classification:** whether the guarantee is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each reader or party that relied on the guarantee,
  and each caller of a refused command that relied on its published outcome.
  An empty inventory, or all known parties inside the change, does not
  authorise dropping a published guarantee or outcome.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** keep the coordination; put the state
  in one consistency unit; on the refusal branch, a countermeasure that
  refuses no command whose outcome a published contract promised; or leave the
  design as it is.

## Result

**Contracts.** Each step commits locally at its owner. The unit of work ends
with every step completed, or with every completed step compensated.
Intermediate states are visible to other work while it runs. Where a semantic
lock is the countermeasure for work that must not act on a pending state, a
command that meets one is refused while the unit runs and its caller submits it
again later; the pending state stays visible.

**Preserved obligations.** Preserve the promised outcome of the unit of work in
its semantic form, and each owner's local invariants.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Complete every step or none | Moved from one transaction to the saga's sequencing and each step's compensation | A failure at every step replayed; completed steps compensated |
| Undo a failed unit exactly | Moved to compensation code as semantic undo; dropped as exact undo on the isolation branch, with no preservation credit | Each compensation's trace against the promise |
| Hide intermediate states | Dropped on the isolation branch, on the owner's recorded authorisation, whether or not a known reader remains; otherwise moved to a countermeasure that hides the state from each reader that must not see it. A semantic lock hides nothing and has no credit here | The published contract and the requirement record; the reader inventory scopes who is affected, not whether a record is owed |
| Keep conflicting work off an intermediate state | Moved from the spanning transaction's locks to a countermeasure, such as a semantic lock held in the entity's states and checked by every command that must not act on a pending state | A command replayed against each pending state, and a reader replayed during the unit, which still sees the pending state |
| Retry a command that a semantic lock refuses | Created, moved to the command's caller. Where a published contract promised an outcome that the refusal changes, such as the command's acceptance, its success within the call, its completion after the submission without a resubmission, or its order among other commands, that outcome is dropped on the refusal branch, on the owner's recorded authorisation, with no preservation credit | A command replayed against each pending state: refused while the unit runs, succeeding on a submission after it ends, and retried by its caller; the requirement record |
| Handle a failed compensation | Created, with a stated retry, escalation or repair | A compensation failure replayed |
| Resume after a crash | Created, with the saga's recorded state | A crash replayed at each step |

**Costs and failure modes.** A compensation for every step; lost isolation and
its anomalies; recorded saga state; each countermeasure's states and checks,
and the retries a semantic lock moves to callers. The move fails for
irreversible steps that cannot be moved last, for compensations that cannot
complete, and where readers must not see partial states.

## Check and recovery

Check **preservation** by replaying the unit of work with a failure and a
crash injected at every step, with concurrent readers, and with a concurrent
command against each pending state, before and after.
These are proposed checks, not results.

Check **improvement** with one recorded change: add a step to the unit of
work. Does it need only the step, its compensation and a place in the
sequence? Falsifiers include a step with no compensation before a failing
step, a reader that acts on a partial state, a command that a semantic lock
refuses with no caller that retries, a compensation failure with no
handling, and a published isolation, exact-undo or command-outcome promise
dropped with no requirement record because no known reader or caller relied on
it.

**Inverse/recovery.** Return the unit of work to one transaction where the
owners can join one, draining in-progress sagas first.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | The participants' state can live under one owner; its local transaction keeps the outcome and isolation |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | The owners can join one commit protocol within the bounds, or isolation is required |
| `alternative-to` | [Accumulate then coordinate once](entry-accumulate-then-coordinate-once.md) | The contributions can be gathered and decided at one late point |
| `alternative-to` | [Write the message in the state change's transaction](entry-transactional-outbox.md) | The later step only needs to learn of a committed change, and nothing must be undone |
| `alternative-to` | Baseline: leave as is | The spanning transaction meets its bounds, or partial results are rare and cheap to repair |

## Evidence

**Origin.** Adapted from the combined research's C40 transformation. The
routing predicates, preconditions, near miss, cases and field structure are
our synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Local transactions with compensations; no isolation; undo semantic only | DM C40; DM-A row 35 and §2.2: Garcia-Molina & Salem 1987 (A). One survey's corpus (A only) |
| Irreversible real actions and failing compensations; anomalies need countermeasures | DM C40; DM-A row 35 and the §11 disagreement row: Gray 1981; Greenfield et al. 2007 |
| Sagas are rare in practice | DM C40; DM-A row 35: Laigner et al. 2021 (M) |
| No study of defects in compensation logic | DM-A §11, recorded as a silence |
| Whether the lost isolation matters depends on the operation, and collocating the state removes the compensations | Richardson asks whether the distributed form needs compensating transactions, and whether its lack of isolation allows "what is termed a dirty read"; for a two-step create-then-notify operation, "the lack of ACID transactions is not a significant problem." He would "eliminate the need for compensating transactions by collocating" the operation's subdomains (Prefer ACID over BASE; full). Via the catalogue-forces register, CF-10 (A). Supports the isolation precondition's reader inventory, and the contraindication for participants' state that can share one owner |
| A transaction that spans several owners, and a repair after a partial failure (the second and first signals): what a catalogue of service anti-patterns and a book say. A remedy that names this move | The service-based anti-pattern repository has an entry for transactions that cross service boundaries (the repository's own wording; a literature review; A). It is compatible with the first clause of the second signal and states less: it says nothing of locks or reservations held while a step is awaited. *The Hard Parts* says that after a partial failure data is left inconsistent, and needs complex and error-prone handling to reverse the first step or to correct it otherwise (ch. 7; full access; A). That is consistent with the first signal, and no more: it does not say that the repair is written case by case. It is as consistent with the first signal of [keeping the coordination](entry-keep-the-coordination.md), and is cited once, here, in the entry that the catalogue-smells register's heading names first; a visible trade-off. The repository's remedy names three patterns, of which saga is an alias of this entry, and gives no condition for choosing among them, no compensation and no promise. It is consistent with the move, by its name, and no more, and shows no clause of either route. The register hands that list to the coordination cluster. No signal, alias or route is added. The evidence register's disposition for CS-22 has the quotations, and a third catalogue's sentence that is cited in no entry. Via the catalogue-smells register, CS-22 (A) |
| The semantic lock: a pending state that refuses a conflicting command, and the retry it moves to the caller (the reader and authority preconditions, the Forces, Application step 3, the Transition, the refusal branch, the Contracts, the conflicting-work and retry rows, the Costs and the checks) | Richardson's writing on sagas, his pattern page, articles and QCon SF 2022 talk transcript; the record does not say which text holds each of his sentences quoted in this entry: "The use of a PENDING state is an example of what is known as a semantic lock counter-measure. It prevents another transaction/saga from updating the Order while it is in the process of being created." and "If the state is PENDING, cancelOrder() returns an error to the client indicating that it should try again later." (full; A). One worked case in the author's own writing, a pending order whose cancellation is refused; the register found no study of saga defects or of countermeasure correctness. Isolation moved into the entity's states and into each command that checks them, and the retry moved to the client, are the record's Obligations line. What the quoted sentences show the lock enforcing is that a conflicting update is refused, so the entry credits it with keeping conflicting work off a pending state, not with hiding that state from a reader, which the record's isolation, moved into the entity's lifecycle states, does not establish; register §4.5 lists the retry among the caller obligations that a move creates. The refusal branch is our reading of the guide's Conditional fields rule, under which a refusal can drop whatever outcome a contract published for the command, such as its acceptance, its success within the call at once or after a bounded wait, its completion after the submission without a resubmission, or its order among other commands. Via the catalogue-coordination register, CC-17 (A) |
| Which steps need a compensation (the first precondition), and the decisions the design makes (Application steps 1 to 4) | Richardson: "Each step of a saga that is followed by a step that can fail (for business reasons) must have a corresponding compensating transaction." (his writing on sagas, as above; full; A). It states the first precondition for failures for business reasons. The precondition names any failure that can follow a step and is not narrowed: the record quotes nothing on how other failures are handled. The rule is consistent with placing an irreversible step after every step that can fail, and does not state it, so that clause stays synthesis (below). His "You need to define the steps, their order, and compensating transactions. You need to choose a coordination mechanism: choreography or orchestration. You must also select countermeasures" names the decisions that Application steps 1 to 4 make. The workflow exception patterns' "with compensation actions, the corresponding compensation task(s) must also be identified." (Russell et al., BPM-06-04 §3.4; full; A) states step 2's compensation for each step. Via the catalogue-coordination register, CC-17 |
| Collocating the participants removes the saga; a remedy list that names it | Richardson's "A simpler solution would be to eliminate the need for compensating transactions by collocating" the three subdomains "in a single Order Service" is the sentence that the row above on whether the lost isolation matters quotes in part from his force page; the register holds it from his writing on sagas. It is evidence for the one-owner contraindication and the regroup relation, as that row says, and adds no field. The service-based anti-pattern repository's three remedies, with no condition, are the CS-22 row's; register §6 records that no source states a condition for choosing among them. Via the catalogue-coordination register, CC-17 (A) |
| What a saga is, and who owns its compensation: two disagreements, recorded and not resolved | **What a saga is.** Richardson's saga is eventual: "it’s a way to make sagas, which are inherently ACD, ACID again", and two-phase commit "is not an option" (his writing on sagas, as above; full; A). *The Hard Parts* names eight transactional sagas, four of them atomic, and Ford places Richardson's among them: "Chris Richardson names two sagas, which are transactional workflows. We ended up naming eight different ones" (a talk; A). This entry's Contracts make intermediate states visible and undo semantic, which is Richardson's sense. The register infers that his two sagas are *The Hard Parts*' two asynchronous, eventual ones, and that the atomic forms belong to [keeping the coordination](entry-keep-the-coordination.md); that is its reading. **Who owns compensation.** Bailis et al.: "Compensatory actions could be captured under I-confluence as a specialized merge procedure."; Hellerstein & Alvaro leave it to domain code that "often goes beyond typical type system logic"; Alvaro et al. propose tool-supported guesses and apologies. The workflow exception patterns offer rollback as a recovery action, while the resource patterns say that "it is generally not possible to wind back the state of data elements"; that tension is the register's reading, and neither source states it. Application step 2 writes a compensation for each step and chooses none of these owners. Via the catalogue-coordination register, §4.8 and §4.10 |
| **Recorded, not adopted:** two anti-patterns of *The Hard Parts*, as a near miss and a contraindication | Horror Story, an atomic outcome demanded of an asynchronous, choreographed workflow: "the combination of asynchronous communication choreography, but atomic transactionality" (Ford, a talk); and Fantasy Fiction, an atomic orchestrated workflow made asynchronous for speed: "it was the best intention of making something async but it doesn't change the responsiveness" (Richards, a talk) (A; the register's ratings table is one reader's transcription, secondary). The register proposes the first as a near miss, an atomic promise with no coordinating party, and the second as a contraindication. Neither is adopted. Each is a remark in a talk, with no case. An atomic promise already fails the routes' clauses that let other work see intermediate states, and goes to the authority precondition or to [keeping the coordination](entry-keep-the-coordination.md), with which register §4.8 places the book's atomic forms; a second near miss would be material. Via the catalogue-coordination register, CC-17 |
| Place irreversible steps last; the reader inventory; resumable saga state | New synthesis |
| Tentative business state and remembered partner state: limited consistency with the existing pending-state and recorded-saga-state duties | Helland, [Life beyond Distributed Transactions: an Apostate's Opinion](https://www.cidrdb.org/cidr2007/papers/cidr07p15.pdf) (CIDR 2007), §§5–6, through catalogue-coordination CC-16 (A: author's argument). The record describes uncertainty held in business state, per-partner activities, later confirmation/cancellation and timeout/reneging risks. These are consistent with the entry's already visible intermediate states, recorded saga state and stated failure handling, and no more. They establish neither acceptable compensation for every step nor completion under the application's failure assumptions. In particular, "Every tentative operation eventually confirms or cancels." is the author's assertion, not a proved liveness guarantee. A locally committed reservation may still be business-tentative; the existing travel-booking example already reserves and cancels. No confirm/cancel alias or new protocol is admitted. |
| The routing answers, near miss, boundary effect and isolation branch | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |
| Compensation actions and their failure handling in a fan-out composition | Srinivasan, [Runtime Architecture Patterns v2](https://arxiv.org/html/2605.20173v2), §3 P2, §4.3 and §5.2 P2 (saved primary text; A: preprint argument). Logged compensating actions and warnings about incorrect order or repeated compensation are consistent with the existing compensation and failure-handling duties only. A side effect, useful partial answer or expensive inconsistent write does not establish this entry's whole-outcome promise, acceptable semantic undo for every step, irreversible-step placement or authorised intermediate visibility. Strict reverse order, idempotence and smaller-step advice are recorded without adopting a new protocol, condition or cost claim. Linked SagaLLM/ALAS bodies remain unread; `docs/catalogue-evidence/solutions-process-and-gather-k539.md` retains access limits, comparisons and unsupported fields. |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 row C40; and
`docs/research/decomposition-moves-a.md` row 35 (§7.5), §2.2's saga item, the
§11 disagreement row on compensation, and its silences. Access is
survey-mediated, not a fresh primary-source read. Short quotations are the
survey's quotations of its sources.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-10
and §1 (access and licences). Its access was full for Richardson's force page.
The quotations are the register's, which it checked against its saved source
texts; nothing here adapts the page's wording. The force's name, Prefer ACID
over BASE, gave no alias: it names a reason to keep the state together, which
is this entry's alternative, not its mechanism.

Revision 2 used `docs/research/catalogue-coordination-a.md` CC-17, with the
register's §1, §4.1, §4.5, §4.8, §4.10, §5.3 and §6. That register read
Richardson's pattern pages, his posts and his QCon SF 2022 talk transcript in
full, the service-based anti-pattern repository's entry files in full, and
Russell et al.'s workflow pattern reports. It read *The Hard Parts* only
through its contents and the authors' slides and talks, so its glosses of the
book's sagas are secondary. §4.10's sentences are from Bailis et al.,
Hellerstein & Alvaro and Alvaro et al., which the register read in full.
Richardson's pages, the book, the workflow reports and Bailis et al. are
summarise-only; Hellerstein & Alvaro and Alvaro et al. carry Creative Commons
attribution licences, and the repository's MIT-licensed wording is not adapted
here. Each is summarised in our own words with short attributed quotations,
which are the register's checked quotations. Saga, semantic lock
and Transactional Integration give no new alias: the first is one already, the
second names a countermeasure and the third a situation. The records'
proposals that were not adopted, and the reasons, are in the evidence
register's disposition for CC-17.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-22,
with the register's §1, §3.3, §3.8, §5.3 and §8.2. Its access was open for
the service-based anti-pattern repository's entry files, whose paper was not
read, and full for chapter 7 of *The Hard Parts*. The repository's own
wording is MIT-licensed and the book is summarise-only; both are paraphrased
here and neither is quoted or adapted, and the quotations are in the
evidence register's disposition for CS-22. Transactional Integration names a
situation, not this entry's mechanism, so it gives no alias. The record
gives `step-coordination` and `requirement-coupling`, this entry's routes,
as secondary kinds, and no route is added. The record states no preserved
property.

The editorial merge by `coordination-tentative-operations-k380` uses
`docs/research/catalogue-coordination-a.md` CC-16, §1, §4.1 and §5.3's HEL07
mapping. The register read Helland's CIDR 2007 paper in full; its short
quotation above is CC-16's checked Mechanics sentence. This session also read
the official PDF's §§2–3 and 5–6, printed pp. 136–137 and 138–141, a scoped,
correlated re-read that supplies no independent corroboration or grade upgrade.
HEL07 is CC BY 2.5, attributed to Pat Helland and CIDR 2007; the row paraphrases
it with one short quotation. The evidence register accounts for the proposed
new entry and alternative relation, neither adopted. No application or exact-
entry use is established by the source's illustrative workflow.

The solutions CS-33 merge reconsulted saved primary AG2 §3 P2, §4.3's
coordination predicates and §5.2's P2 failure signatures. Fresh summaries only;
no adaptation grant verified. Reported systems, audits and linked compensation
papers are not inspected. EIP Splitter, Composed Message Processor and
Scatter-Gather were read separately for comparison; distribution/reduction
supplies no semantic undo or saga evidence. Earlier AG2 P1 and EIP join
contributions retain their actual limits rather than supplying independent
corroboration. `docs/catalogue-evidence/solutions-process-and-gather-k539.md`
owns the complete source referrals and unadopted composition contracts.

**Lifecycle/trial rationale.** Active after seed admission, and again after
the admissions of revisions 2 to 5. Untested, because no actual application
of this entry has been recorded. Known uses of this exact entry: none. The
pending order on Richardson's pages remains source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned seed
session `seed-transactional-coordination-k153`, acting under the repository
owner's scope grant for the seed catalogue (`strategy-catalogue-k29`). Author
and admitter of revision 2: the admission session
`coordination-sagas-and-keep-k365`, of revision 3 the integration
`coordination-sagas-and-keep-k401`, of revision 4 the integration
`coordination-sagas-and-keep-k403`, and of revision 5 the integration
`coordination-sagas-and-keep-k405`, each acting under the repository owner's
commission for the catalogue's admission leaves (`catalogue-breadth-k20`); of
revision 6 the maintenance session `publication-scoping-incidental-label-b-k553`,
under the commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision was authored and admitted by
one session, so admission supplies no independent support. Rationale: the full
entry was read against the entry form; `step-coordination` answers `yes`
because the promised outcome needs every step or none and the saga is an
explicit protocol for it; `requirement-coupling` answers `yes` because the
move keeps a promised atomic result across independently failing parties in
its weaker, semantic form; the payroll near miss tests the
one-transaction-unavailable condition. Revision 2 names the semantic lock as
one countermeasure for a reader of intermediate states, with the retry it
moves to a refused command's caller, and adds a refusal branch to the
requirement field for a command whose acceptance was published. No route,
routing answer or question revision changes: the countermeasure is chosen
after the route, and the near miss and the contrast still fail the conditions
they tested. Revision 3, integrating review
`coordination-sagas-and-keep-k400`, scopes the refusal branch to the published
outcome a refusal drops, the command's acceptance or its success within the
call, separates a caller's readiness to retry from the owner's authorisation
in the Transition, and credits the semantic lock with keeping conflicting work
off a pending state, not with hiding it. Revision 4, integrating review
`coordination-sagas-and-keep-k402`, makes those two outcomes cases of the
published outcome a refusal changes, with a completion after the submission
and an order among commands beside them, rather than an exhaustive list.
Revision 5, integrating review `coordination-sagas-and-keep-k404` on the
repository owner's recorded decision, withdraws the order of arrival that
revision 4's Proposed revision promised for resubmitted commands, which no
named mechanism enforced. No route, routing answer or question revision
changes. The evidence register holds the record.

**Revision record.** Substantive revision 6. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. On revision 1, an editorial change by
`forces-invariants-and-requirements-k262` merged the catalogue-forces
register's CF-10 as evidence for the isolation precondition and the one-owner
contraindication, with no alias. No claim changed. An editorial change by
`smells-invariants-k329` merged the catalogue-smells register's CS-22 as
evidence, with no alias, signal or route. A catalogue's entry for transactions
across services is compatible with the first clause of the second signal, and
*The Hard Parts*' account of a partial failure is consistent with the first
signal, and no more. A remedy that names saga among three patterns, with no
condition, is consistent with the move by its name and no more. No claim
changed. Revision 2, by `coordination-sagas-and-keep-k365`, merges the
catalogue-coordination register's CC-17, its primary read of Richardson's
writing on sagas. Changed: the semantic lock is named as one countermeasure,
in the opening paragraphs, the reader precondition's enabling work, the
Forces, Application step 3, the Contracts, the hide-intermediate-states row,
the Costs and the preservation check; the retry of a refused command is a
created obligation moved to its caller, in a new obligation row and a
falsifier; and the requirement field gains a refusal branch for a command
whose acceptance was published, with the authority and behaviour-preservation
preconditions and the Transition. Evidence rows were added from the register's
checked quotations for the countermeasure, the compensation rule, the design's
decisions and the collocation sentence, with the register's two disagreements
recorded and not resolved and two anti-patterns recorded as not adopted.
Revision 3, by `coordination-sagas-and-keep-k401`, integrates review
`coordination-sagas-and-keep-k400`. Changed: the refusal branch, the authority
and behaviour-preservation preconditions, Current promise, Proposed revision,
Affected consumers, the alternative countermeasure, the retry row and the
Contracts name the published outcome a refusal drops, the command's acceptance
or its success within the call at once or after a bounded wait, not its
acceptance alone (F1); the Transition keeps a published outcome until the
owner's authorisation is recorded, and a caller's readiness to retry no longer
substitutes for it (F2); the hide-intermediate-states row no longer credits
the semantic lock, a new row moves keeping conflicting work off a pending
state to it, and the opening paragraphs, the reader precondition, Application
step 3, the Contracts and the evidence row say that the pending state stays
visible (F3). Revision 4, by `coordination-sagas-and-keep-k403`, integrates
review `coordination-sagas-and-keep-k402`. Changed: the refusal branch, the
authority and behaviour-preservation preconditions, Current promise, Proposed
revision, the retry row, the Contracts and the semantic-lock evidence row name
the published outcome a refusal changes, with its timing, ordering and retry
terms, and give acceptance and success within the call as cases beside a
completion after the submission without a resubmission and an order among
commands, so that a published asynchronous completion or ordering is no longer
left out by an exhaustive list (F1). Revision 5, by
`coordination-sagas-and-keep-k405`, integrates review
`coordination-sagas-and-keep-k404` on the repository owner's recorded
decision. Changed: Proposed revision on the refusal branch no longer promises
the outcomes of resubmitted commands in the order the resubmissions arrive,
which neither the semantic lock nor a caller's retry establishes; it promises
no order among them unless a named mechanism enforces it. A published order
the refusal changes is still named in Current promise and dropped on the
retry row (F1). Revisions 1 to 4 had no recorded application, so no exposure
is carried. Revision 6, by `publication-scoping-incidental-label-b-k553`,
repairs the requirement field's Classification bullet under the guide's
Conditional fields rule: a still-published promise labelled incidental needs
its contract owner's decision, only an evidenced never-published incidental
choice or an authorised revision lets the branch proceed, and an owed
never-published outcome still needs its accounting and approval for a drop.
Changed with it as a material claim: the Transition keeps a path that hides
intermediate states for readers outside the change wherever a contract
published isolation, not only for readers known to rely on it; Affected
consumers says an empty inventory retracts no published guarantee; the hide
row's check and a new falsifier agree. The routes, routing answers,
preconditions, the refusal branch, near miss, contrast and relations are
unchanged, and no quotation was added. Revision 5 had no recorded
application either, so no exposure is carried.

An editorial change by `coordination-tentative-operations-k380` adds CC-16's
limited evidence consistent with already visible pending states, remembered
saga state and failure handling. No alias, route, predicate, obligation,
protocol, check, example or other design field changes. At that change, revision 5
and its original admission/admitter remained current, active, self-admitted
and untested; revision 6, above, is current now.

An editorial change by `solutions-process-and-gather-k539` adds only AG2
compensation/failure-handling consistency Evidence. No design field, alias,
route, substantive revision, admission or trial exposure changes. Revision 5
was retained then; `docs/catalogue-evidence/solutions-process-and-gather-k539.md`
maps the parent source to this commit and records the unchanged-meaning reason.

**Agent premise.** Compensations are code, and an agent can write one per step
and replay a failure at every step cheaply. Whether a compensation's trace is
acceptable, and whether a step is irreversible, are facts about the world the
code acts on, not about who writes it. The survey found no study of defects in
compensation logic, so whether cheap replay finds them is a hypothesis for
the trials.

## Examples

**Invented positive case.** In the invented travel-booking service, the saga
reserves the flight, then the hotel, then the car, and charges the customer
last. If the car fails, it cancels the hotel and the flight; each provider's
cancellation is the compensation, and the customer is never charged for a
partial trip. The booking page shows "reserving" while the saga runs, so no
reader promises a partial trip as confirmed.

**Invented contrast.** An invented print shop takes an order, prints the job
and then charges the card. Printing looks like a step with a compensation,
discarding the prints, and the shop has separate owners, unlike the near miss.
The failing condition is the compensation condition: printing consumes paper
and press time that cannot be undone, and charging can fail after it. Moving
the charge before printing makes printing the last step, and then the saga
applies.
