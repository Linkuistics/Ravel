---
id: put-distribution-in-the-interface
substantive-revision: 5
title: Put distribution in the interface (unknown outcomes and idempotency keys)
kind: re-conception
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [idempotency keys, make distribution part of the interface]
conditional: [requirement, transition]
---

# Put distribution in the interface

Adapted from row C48 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK5.6. The cases below are invented. They are not
executions or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

An operation that crosses an independent-failure boundary states what the
boundary already imposes. A request can end in success, in failure, or in an
unknown outcome: it may or may not have taken effect. The caller attaches a key
to each logical request and repeats the request with the same key until the
outcome is known. The service applies the effect at most once per key, and
returns the first outcome to every repeat.

Where the operation's reported outcomes were never published, or keyless
requests stay offered unchanged, the move keeps every promise that form still
delivers. Where a published operation reported a timeout as a definite failure,
and that report is to be retired or changed, consumers lose an outcome they
were promised, even though it was not always true, and whoever currently calls
the operation. That branch earns no preservation credit, and its [requirement
change](#requirement-change) record must be complete before the keyless
request's report is retired or changed.

## Selection

**Entanglement.** A remote operation is presented as if it were a local call:
it returns a result or raises an error. When the network or the service fails
partway, the caller cannot tell whether the effect happened, and the interface
gives it no way to find out. Each caller then invents its own recovery. Some
retry and sometimes apply the effect twice. Some give up and sometimes lose it.
Others reconcile by hand afterwards. Checking any caller means knowing the
failure behaviour of the network and the service, which the interface does not
state.

### Route: caller-obligation

**Choose when:** A named operation crosses an independent-failure boundary, so
a caller can survive while not knowing whether the service applied the effect;
the operation has an effect; callers each retry, deduplicate or reconcile on
their own, or lose or repeat effects; and the service can recognise a repeated
request by a caller-supplied key for as long as a caller may retry. Where a
published operation's reported outcomes would change, its owner also
authorises the recorded [requirement change](#requirement-change). Check
[the preconditions](#conditions), especially the independent-failure condition
and the key-retention condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The partial-failure argument is Waldo et al.'s, and the keys and the
unknown outcome are AWS's and Stripe's practice, all via DM C48 and DM-A. The
key-retention condition states what that practice presupposes.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol. When several callers each write
their own retry, deduplication or reconciliation for the same operation, they
duplicate a recovery protocol, which gives `yes`. A single caller that loses or
repeats effects pays the cost without duplicating anything, which can give
`no`. The move applies in both cases.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The caller and the service are already distinct
parties on either side of an independent-failure boundary, and the move adds no
boundary. The recovery protocol that no party owned becomes stated: the caller
owns keeping the key and repeating the request, and the service owns applying
the effect at most once per key. No responsibility now under one owner is
separated, so the current-unit regroup counter-move is not owed. Co-locating
the two parties remains a named alternative (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `caller-obligation`: several callers of one remote operation each contain
  their own retry loop, duplicate check or reconciliation job, and they differ
  in how many times and how long they retry.
- `caller-obligation`: an incident report finds an effect applied twice after a
  retry, or not applied after a reported failure, such as a customer charged
  twice or an order dropped after a timeout.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The operation crosses an independent-failure boundary: the caller can survive while not knowing whether the service applied the effect | Well-formedness | Name the failure that separates the parties, such as a network, a process or a host. If any failure of either aborts both and discards the effect, as with two components in one process sharing one transaction, there is no unknown outcome and the move does not apply |
| The operation has an effect | Well-formedness | Name it. A read with no effect can simply be repeated, and needs no key |
| The service can recognise a repeated request by its key for as long as a caller may retry, and returns the first outcome | Preservation | Name the key's scope, where it is stored, how long it is kept, and what happens when a key is reused with different arguments. Past the retention window, a repeat is a new request, so callers' retry limits must stay within it |
| The service's effect under a key is the effect the operation had before, applied once | Preservation | Compare the effect of one keyed request, and of that request repeated, with the effect of one request before the change |
| Losing or repeating the effect costs something: a broken promise, reconciliation work, or retry code in each caller | Quality | Count the incidents and the callers' recovery code. If a lost or repeated effect is accepted by the requirement and no caller recovers, the move removes no work. An unsupported prediction makes this a probe candidate |
| Retiring or changing a published operation's reported outcomes is authorised | Authority | Test the operation's reported outcomes, the definite failure after a timeout among them, for publication from the operation's own statement of them, not from the list of callers known today. Where a published report is to be retired or changed, the operation's owner decides, even if every known caller is inside the change or none is known and even where consumers treat a reported failure as "it did not happen", and the [requirement change record](#requirement-change) is completed first. An outcome never published needs only the finding |

**Contraindications and alternatives.** If the two parties fail together, the
outcome is never unknown: leave the call as it is. If the operation is only
remote because of how it was deployed, and it need not be, [co-locate the two
parties](entry-consolidate-deployment-keep-the-logical-boundary.md) instead, so that the call becomes local again. The logical and
operational boundaries are different quantities (DM §4.6). If the effect is
already safe to repeat by its nature, state that in the contract and let
callers repeat it without a key. Safe to repeat is more than idempotent: a
repeat must change nothing even where it lands after any other update to the
same state, whether another party's or a later request of the same caller.
Either no such update can fall between the attempts, or the repeat commutes
with every one that can, as adding an item to a set that nothing removes from
does. Replacing a whole named file is safe to repeat only where no other write
to the file can fall between the attempts, including the caller's own next
replacement issued while the first's outcome is unknown: a late repeat of an
absolute value undoes whatever update came between, where a keyed request
returns its first outcome. If a repeated or lost effect is acceptable to the requirement and no caller recovers,
leave the design as it is: keys and their storage would remove no work.

**Near miss.** Two components exchange serialised messages through a
message-passing interface, and one calls the other to record a payment, which
looks like a remote call that pretends to be local. But both run in one process
and write inside one database transaction, and any failure aborts both and
discards the effect. There is no outcome in which one party survives without
knowing, so the independent-failure condition fails. Keep the call as it is.

**Forces.** Callers get a stated way to reach a known outcome, and the service
applies each logical request once however often it is repeated. Callers must
generate and keep keys and handle three outcomes instead of two. The service
must store keys for as long as callers may retry, and callers' code is
restructured around the unknown outcome. (DM C48)

## Application

1. The designer names the operation, its effect, the failure that separates
   caller and service, and each caller's current recovery code.
2. The designer confirms that a caller can survive not knowing the outcome, and
   that the operation has an effect.
3. The service accepts a caller-supplied key with each request, stores the
   first outcome for each key for a stated window, and returns that outcome to
   every repeat. A key reused with different arguments is refused.
4. The operation's contract states three outcomes: success, failure, and
   unknown, which means the caller may repeat the request with the same key.
5. Callers move one at a time: each generates a key for each logical request,
   keeps it until the outcome is known, repeats with it within the window, and
   drops its own deduplication or reconciliation.
6. Where the keyless request's reported outcomes were never published, keyless
   requests are then removed. Where they were published, keyless requests stay,
   with their report of a timeout, until the requirement change record and the
   owner's decision authorise their retirement; every known caller having
   moved does not authorise it.

**Transition (conditional field).** Consumers outside the change, known or
not, may call the operation without a key and treat a reported failure as "it
did not happen".
Add the key as an optional argument, and keep the keyless request's behaviour
exactly as it was, including how it reports a timeout. Both the operation
without keys and the operation that accepts them are supported stopping states.
Consumers migrate one at a time. Key storage must be in place before the first
consumer migrates. The end condition says when the owner may retire keyless
requests, or change how they report a timeout, never whether a record is owed:
where the report was published, doing so drops it whoever has moved. The
condition is observable, such as no keyless request seen over a stated window
with every inventoried consumer migrated, and it never stands in for the
requirement change record's completion and the owner's recorded decision.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the operation's
contract offers its reported outcomes to parties outside the change, such as
separately released callers, other teams' code or other organisations'
integrations, and keyless requests are to be retired, or their report of a
timeout is to change from a definite failure to an unknown outcome. It is
mandatory even when every known caller is inside the change, has moved to keyed
requests or none is known, since the promise was published whoever currently
calls the operation. Recovery that withdraws the keyed form, by removing the
key store or ceasing to accept keys, is a second trigger: it drops the keyed
guarantees the operation offered, and the record names them as dropped with the
owner's decision. Where the reported outcomes were never published, record that
finding instead and leave the rest empty. Keyless requests that stay
unchanged exempt only the outcomes they still deliver, and only while they are
offered. Keep the record with the campaign's requirement record, apart from the
decomposition work, so that dropping the outcome does not pass for a
simplification.

- **Current promise:** the operation's published outcomes, as stated,
  including the definite failure it reported after a timeout, and any observed
  behaviour consumers rely on, such as treating that failure as "not applied".
- **Proposed revision:** the keyed contract, with its three outcomes and the
  key's retention window, and the definite failure after a timeout named as
  dropped, with the stage at which it is dropped: when keyless requests retire
  or change their report.
- **Classification:** whether a definite outcome after a timeout is a required
  user outcome, an external compatibility constraint, an incidental choice or a
  proposed revision (DM C58), and the evidence. A report that was not always
  true is evidence for the classification, not an authorisation. A
  still-published report needs its contract owner's decision even if labelled
  an incidental choice. Only an evidenced never-published incidental choice, or
  an authorised revision, lets this branch proceed. An outcome the operation
  was owed to report but never published still needs its accounting and its
  owner's approval for a drop.
- **Affected consumers:** each inventoried consumer that calls without a key,
  what it does after a reported failure, and whether repeating with a key meets
  that need, and any whose use the inventory cannot see; or the finding that
  none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the operation's published contract,
  and the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** keep keyless requests unchanged
  beside keyed ones; co-locate the parties so the call is local again; or leave
  the design as it is. Register these as alternatives before the revision is
  chosen.

## Result

**Contracts.** The service applies the effect at most once per key within the
retention window, and returns the first outcome to every repeat. A request ends
in success, failure or unknown, and after an unknown the caller may repeat it
with the same key. The caller generates one key per logical request and keeps
it until the outcome is known. Keyless requests keep their old contract while
they exist. Where they were retired, the requirement record names the dropped
outcome and who authorised it.

**Preserved obligations.** Preserve the operation's effect for one request, its
outcome for requests that complete, and the keyless contract, including its
report of a timeout, for as long as keyless requests are offered. Every known
consumer having migrated does not retire it.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Apply the effect | Unchanged in meaning; now applied at most once per key, by the service | One keyed request and its repeats have the effect of one request before |
| Recognise a repeated request | Introduced for the service, for the retention window | A repeat returns the first outcome; a reused key with other arguments is refused |
| Store keys and first outcomes | Introduced for the service | The store's retention matches the stated window |
| Keep one key per logical request, and repeat within the window | Introduced for each migrated caller | Review of each caller's key generation and retry limit |
| Handle an unknown outcome | Moved from each caller's own guess into the stated contract; the caller owns acting on it | Each caller's handling of the unknown outcome |
| Deduplicate or reconcile after a timeout | Removed from each migrated caller: no party still owes it | Each migrated caller's behaviour after a timeout, before and after |
| Report a timeout as a definite failure | Unchanged for keyless requests while they exist. Where retired or changed on a published operation, dropped whoever has moved, on the owner's recorded authorisation, with no preservation credit | The operation's own statement of its outcomes; the requirement record and the owner's decision. The consumer inventory names affected consumers and never supplies the authority |

**Costs and failure modes.** The service stores keys and first outcomes, and a
window that is too short turns a late repeat into a second effect. Callers'
code is restructured around the unknown outcome. A key generated per attempt
rather than per logical request removes nothing. A caller that repeats past the
window, or with changed arguments, is back where it started.

## Check and recovery

Check **preservation** by sending one keyed request and repeating it, and
comparing the effect with one request before the change; by repeating a key
with different arguments and confirming refusal; and by confirming that keyless
requests behave as before. These are proposed checks, not results.

Check **improvement** by injecting timeouts between caller and service, before
and after the effect, and counting doubled and lost effects among the migrated
callers, which should be none. Count the recovery code that remains in them.
Falsifiers are a repeat that applies the effect again, a key that expires while
a caller may still repeat, a caller that treats an unknown outcome as a
failure, and a published keyless report retired or changed because the
inventory shows every known consumer migrated or none, without the owner's
recorded decision.

**Inverse/recovery.** While keyless requests exist, a caller can stop sending
keys and returns to its old behaviour; that moves the caller and withdraws
nothing. The key store backs the keyed contract, and once the operation offers
keyed requests, its recognition of repeats, its first outcome and its
at-most-once effect within the retention window are published elements,
whoever sends keys today. Removing the store, or ceasing to accept keys, drops
them, so it needs the requirement change record's decision on the keyed form,
taken from the operation's own statement and not from the observation that no
caller sends keys. Keys still inside their window stay honoured, or are
refused as that decision states, until the window ends. A keyed form never
offered beyond the change needs only that finding. After keyless requests are
retired, restoring them is a contract change and follows the transition in
reverse.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The parties fail together, or a lost or repeated effect is acceptable and no caller recovers |
| `alternative-to` regroup | [Consolidate deployment, keep the logical boundary](entry-consolidate-deployment-keep-the-logical-boundary.md) | The operation is remote only because of where it was deployed, and one owner can run both parts, so a failure takes both and no outcome is unknown. The target's isolation, trust and scaling record also applies |
| `alternative-to` | State that the operation is safe to repeat (unlinked) | The effect is safe to repeat by its nature: a repeat changes nothing, even after any other update to the same state, another party's or a later request of the same caller, because no such update can fall between the attempts or the repeat commutes with each one that can; no key is needed |
| `alternative-to` | [Assign each condition to its authority](entry-assign-obligation-to-its-authority.md) | Callers check a remote condition and then act, and the fault is that check-then-act race rather than an unknown outcome |
| `inverse-of` | Remove the keys and the unknown outcome (unlinked) | Keys cost more than the effects they protect; removing a keyed form that was offered, or restoring keyless requests once they are retired, is a contract change that needs the owner's decision |

## Evidence

**Origin.** Adapted from DM's C48 transformation. The routing predicate,
preconditions, near miss, cases and field structure are our synthesis. They are
not quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Distribution changes the contract, not just the call: "Many aspects of robustness can be reflected only at the protocol/interface level" | DM-A's interfaces paragraph and §4.2 quote Waldo et al. 1994 (A, argued from systems practice), including "the failure of a network link is indistinguishable from the failure of a processor on the other side of that link". One survey only |
| After a timeout, the outcome is unknown | DM-A §4.2 quotes Gabrielson, AWS Builders' Library: "the result of the request is UNKNOWN. It may or may not have happened" (R) |
| Idempotency keys and explicit unknown outcomes make retries safe; callers handle three outcomes and services deduplicate | DM C48 reports Featonby (AWS) and Leach 2017 (Stripe) as practitioner reports (R). One survey only (DM-A row 43), and no measured result |
| The cost is key storage and restructured calling code | DM C48 reports Airbnb splitting calls into three phases (Chew & Khisti 2019, R, via DM-A row 43) |
| Logical and operational boundaries are different quantities, so co-location is an alternative | DM §4.6, shared between the two underlying surveys (Moderate). Its use here as the regroup alternative is new synthesis |
| **Recorded, supporting no field:** the cost to the client of a service that answers at once and finishes later | Richardson says that a service which answers a request with a partial outcome, and completes the operation later, makes its client more complex: the client must handle partial outcomes and find out the final one (his pages; full access). The catalogue-smells register's CS-44 says that this cost bears on this entry (A, by the register's grading). [Weakening an over-specified promise](entry-weaken-an-over-specified-promise.md) already cites the sentence, as far as the partial outcomes, for its Forces. It shows no clause of this route: it names no failure that separates the parties, no effect that may or may not have been applied, no retry and no key. By our reading its client has been told that the outcome is partial and still to come, where this entry's caller does not know whether the effect was applied; the record does not say how the client finds out the final outcome. The nearest fields are the Entanglement's caller, to whom the interface gives no way to find out, the first signal's callers that each write their own recovery, and the Forces' three outcomes in place of two. No cost, signal or alias is added, and the evidence register's disposition for CS-44 has the quotation |
| The service keeps a record of what it has processed in order to recognise a repeat | Helland 2007: "To ensure the idempotent processing of messages that are not naturally idempotent, the entity must remember they have been processed. This knowledge is state." (§5; via the catalogue-coordination register, CC-30; A). Consistent with the obligation rows that introduce recognising a repeat and storing keys for the service, and no more: it speaks of the messages an entity receives, and names no caller-supplied key, first outcome or retention window |
| **Revisions 2 and 3:** an effect that is safe to repeat without a key must change nothing even after any other update to the same state, which idempotence alone does not give | The catalogue-coordination register infers, against [make updates commute](entry-make-updates-commute.md), that a message carrying an absolute value makes its handler idempotent and does not commute, while a delta commutes and is not idempotent (its §4.12 and CC-30). Its record gives Richardson's case in its own words: an event carrying the current balance is idempotent, and one carrying only the debit is not. By our reading, an absolute value is restored by a late repeat, so a keyless repeat that lands after another update undoes that update, where a keyed request returns its first outcome. Revision 2 named another party's update; revision 3 names any, after review `coordination-receiver-and-trust-edge-k414` F1: a caller whose first replacement committed and lost its reply, and whose second replacement then completed, undoes its own second update by repeating the first, with no other party involved. Who writes does not decide; whether an update can fall between the attempts does. The narrowed condition in the contraindication and the relation row is new synthesis on that inference. Richardson's "Whether or not a message handler is naturally idempotent depends on the details of the business logic." (his post on the idempotent consumer; via the register, CC-30; A) is consistent with the alternative's condition that the effect's nature decides, and no more |
| The independent-failure, effect and key-retention conditions, and the published-outcome branch and its dropped outcome | New synthesis, applying DM C58's classification and the requirement-field pattern settled by `seed-contract-weakening-k142`. **Revision 4:** the branch is keyed on publication of the operation's reported outcomes, so retiring or changing a published keyless report is a requirement change whoever currently calls the operation, even if every known caller is inside the change or none is known; only an outcome never published, or a keyless form that stays offered for what it still delivers, is exempt. New synthesis from the guide's Conditional fields rule, with no new source |
| The routing answer, boundary effect and near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.6 row C48 and §4.6. Also used: the
underlying `docs/research/decomposition-moves-a.md`, row 43, its interfaces
paragraph quoting Waldo et al. and citing Featonby and Leach, §4.2 quoting
Waldo et al. and Gabrielson, and its bibliography entry for Chew & Khisti.
Access here is survey-mediated, with no fresh read of any of these sources. No
primary text is quoted beyond the survey's short quotations.

The catalogue-smells merge used one sentence of
`docs/research/catalogue-smells-a.md` CS-44, with its §1. Access was full
for Richardson's pages, which are summarise-only; the sentence is
paraphrased here, and the quotation is in the evidence register's
disposition for CS-44. It supports no field, and gave no alias, route or
relation.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-30, its §1 (access and licences), §4.1, §4.5 and §4.12. By that register's
record, access was full for Helland 2007 and for Richardson's Idempotent
Consumer page and post, summary for Joshi's Idempotent Receiver, of which it
holds sub-section titles only, and full for the Domain Events entry of Evans's
*Domain-Driven Design Reference*, of which the record quotes nothing. The
quotations are the register's, which it checked against its saved source
texts. Helland's text is adaptable with attribution and is quoted briefly
here, not adapted; the other sources are summarise-only. Joshi's titles, on
expiring saved responses and removing clients, support no field: the
key-retention precondition and the store row already state the window. The
names Idempotent Receiver and Idempotent Consumer gave no alias. The evidence
register's disposition for CC-30 lists the rest.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Author of revision 1: the commissioned seed session
`seed-interface-granularity-k140`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Author and admitter of revision 2: the admission session
`coordination-receiver-and-trust-edge-k368`, acting under the repository
owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Author and admitter of revision 3: the integration session
`coordination-receiver-and-trust-edge-k415`, integrating review
`coordination-receiver-and-trust-edge-k414` F1, under the same commission.
Independence: **self-admitted**. Each revision was
authored and admitted by one session, so admission supplies no independent
support. Rationale: the full entry was read against the entry form.
`caller-obligation` answers `either`, because the
predicate admits several callers each writing recovery code and a single caller
that loses or repeats effects. The `requirement` field is triggered on the
branch where a published operation's report of a timeout changes or keyless
requests are retired, and is present, scoped to that branch. The in-process
near miss tests the independent-failure (well-formedness) condition. That is a
different fact from the contrast, which tests whether losing or repeating the
effect costs anything (quality). Revision 2 narrows the alternative of
stating that the operation is safe to repeat to an effect that a repeat
leaves unchanged even after another party's update, and revision 3 to one
that a repeat leaves unchanged even after any other update, the same
caller's later request included; no route, routing answer, question
revision, precondition or relation target changes, and the near miss and
the contrast test the same conditions. The evidence register
holds the record.

**Revision record.** Substantive revision 4. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. On revision 1, an editorial
change by `seed-boundary-consolidation-k167` linked the now-admitted
consolidate-deployment-keep-the-logical-boundary (DM C69) regroup alternative in
Relations; no claim changed.
An editorial change by `smells-deployment-split-k326` recorded one sentence
of the catalogue-smells register's CS-44, Richardson's cost to the client of
a service that answers at once and finishes later, as supporting no field.
No cost, signal, alias, route or relation was added. No claim changed.
Revision 2, by `coordination-receiver-and-trust-edge-k368`, merges the
catalogue-coordination register's CC-30. Changed: the contraindication and
the `alternative-to` row for an operation safe to repeat say that the repeat
must change nothing even where it lands after another party's update, so
either no such update can fall between the attempts or the repeat commutes
with each one; replacing a whole named file qualifies only where no other
party writes it between the attempts. Editorial in the same revision: an
evidence row for Helland's receiver state, consistent with the service's
obligation rows. Revision 1 had no recorded application, so no exposure is
carried.
Revision 3, by `coordination-receiver-and-trust-edge-k415`, integrates review
`coordination-receiver-and-trust-edge-k414` F1. Changed: the contraindication
and the same `alternative-to` row name any other update to the same state,
the same caller's later request included, where revision 2 named another
party's; the file example names the caller's own next replacement. Revision
2 had no recorded application, so no exposure is carried.
Revision 4, by `publication-scoping-interface-elements-b-k549`, keys the
requirement change on publication of the operation's reported outcomes, not on
whether the operation reaches consumers outside the change or every caller is
inside it; it holds even when every known caller has moved to keyed requests
or none is known. The incidental-label sentence is replaced by the contract
owner's decision for any still-published report. Changed: the introduction, the
Authority precondition, Application step 6, the Transition and its end
condition, the Preserved obligations text, the timeout-report obligation row,
the falsifiers, an evidence claim row and the positive case. Routes, aliases,
relations and sources are unchanged; no quotation was added. Revision 3 had no
recorded application, so no exposure is carried.
Revision 5, by `publication-scoping-interface-elements-b-k564`, integrates
review `publication-scoping-interface-elements-b-k563` F2. Changed: the
Inverse/recovery paragraph no longer lets the key store go once no caller
sends keys, and the requirement change field gains withdrawal of the keyed
form as a second trigger. Removing the store or ceasing to accept keys drops the published
keyed guarantees, so it needs the owner's decision on the keyed form and
honours keys still inside their window; the `inverse-of` relation row says the
same. The forward gate for retiring the keyless report is unchanged. Routes,
aliases, sources and quotations are unchanged. Revision 4 had no recorded
application, so no exposure is carried.

**Agent premise.** The human-era premise is that a developer writing a call
does not think about partial failure unless the interface makes them. An agent
generating calling code from an interface that looks local would likely omit
recovery in the same way, or add inconsistent retries, so a stated three-outcome
contract may matter as much for agents. That is a hypothesis for the trials.
Cheap agent-written recovery code does not remove the unknown outcome, which is
a property of the boundary, not of who writes the caller.

## Examples

**Invented positive case.** An invented booking service exposes
`reserve(room, dates)` over the network. Four client applications each retry
on a timeout, and the service's records show rooms reserved twice for one
request. The service accepts a request key, stores the first outcome for each
key for a day, and states that a timeout means "unknown: repeat with the same
key". The client applications move one at a time, generating a key per booking
attempt and deleting their own duplicate checks. Keyless requests stay accepted,
with their old report of a timeout, beside the keyed ones, so no published
promise is dropped. Retiring them later would drop that report whoever has
moved, and would wait for the requirement record and the owner's decision.

**Invented contrast.** A remote notification service sends a reminder email.
The product accepts an occasional duplicate or missing reminder, and no caller
retries or reconciles. Keys and their storage would remove no caller work and
prevent nothing the requirement cares about. This tests the quality condition
rather than the near miss's independent failure. Leave it as it is.
