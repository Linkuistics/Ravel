---
id: hide-a-delegate-behind-its-server
substantive-revision: 6
title: Hide a delegate behind its server (hide delegate)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [hide delegate]
conditional: [requirement, transition]
---

# Hide a delegate behind its server

Adapted from candidate CM-03 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Fowler's *Refactoring* through its cards and open chapter 3 excerpt, and
Demeyer, Ducasse & Nierstrasz's *Object-Oriented Reengineering Patterns*
(OORP) in full. Fowler's text is summarise-only and OORP is CC BY-SA, so this
entry summarises both and quotes only the register. The cases below are
invented. They are not executions or results. Selection comes first: read the
route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules that
this entry answers to.

A client asks a server for another object, the delegate, and then calls the
delegate: it reaches a service by navigating the server's structure. The move
gives the server an operation that serves the client's need by calling the
delegate itself, and the client calls that operation instead of navigating.
The server's relationship to its delegate stops being something the client
knows. The delegate's operation, and what it returns, is still something the
client knows, now through the server's operation.

Where the server's accessor for the delegate stays published beside the new
operation, the move keeps every promise, but other consumers can still
navigate. Where that accessor is removed from, or narrowed in, a published
interface, the outcome it promised is dropped, whoever navigates through it
today and even if none is known. That branch earns no preservation credit, and
proceeds only once its [requirement change](#requirement-change) record is
complete.

## Selection

**Entanglement.** Several clients each call a server's accessor for its
delegate and then call the delegate, sometimes further along a chain. Each
client is written against the server's structure: that this server reaches
that service through that delegate. Fowler: "Navigating this way means the
client is coupled to the structure of the navigation. Any change to the
intermediate relationships causes the client to have to change." (via the
register, CM-03). OORP states the same for interfaces: "Changes in the
interfaces of a class will affect not only direct clients, but also all the
indirect clients that navigate to reach it." (L387, via the register).

### Route: shared-decision

**Choose when:** At least one named client reaches a service by navigating
from a server to its delegate, so each such client and the server must know the
server's relationship to its delegate, and a change to that relationship
changes them; the relationship is a decision the server can change without
changing what the client is for; each navigating client uses an operation the
delegate offers, as it offers it, rather than computing its own result from the
delegate's data; the server has reasons of its own to stand between the
clients and the delegate, so its interface is not already mostly operations
that forward to that delegate; and the clients to be moved can reach that
operation through the server within their latency and availability bounds.
Check [the preconditions](#conditions), especially the server-owned-structure,
offered-operation and own-reasons conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The before-condition and the mechanism are Fowler's Hide Delegate, via
the catalogue-moves register (CM-03); the offered-operation condition follows
Fowler's own trade-off and OORP's warning against relay accessors; the
own-reasons condition follows Fowler's trigger for the inverse, stated as its
negation in this entry's word, mostly, where his is half. Reading the
navigated structure as a representation that several parties know, and the
consult-the-server condition, are our synthesis.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The affected parties are the navigating
clients the move will serve, the owner of the relationship is the server, and
calling the server's operation for the service is that consultation. The move
makes those clients take the service from the server instead of reading its
structure, so it needs `yes`. A navigating client already calls the server,
so `no` is rare: it arises where the server cannot reach the delegate on a
client's behalf within that client's bound, and that client is left out of the
move, keeps navigating and is listed as still knowing the relationship. The
answer does not tell this move from its inverse, remove the middle man, which
also needs clients that can reach the server; the own-reasons condition in
the predicate does.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates reaching the delegate from each navigating
client. Before, each client owns both reaching the delegate through the server
and its use of the delegate's service. Afterwards, the server owns reaching the
delegate and each client owns only its request to the server. A responsibility
under one owner is separated across two, so the current-unit regroup
alternative is owed. The regroup that removes what the clients share is to
inline the delegate into the server, so that no relationship remains to
navigate (see [Relations](#relations)). Merging the clients into the server
is not nominated: the clients are several, with reasons of their own, and a
merge would give the server all of them.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: a change to how a server holds or reaches its delegate,
  such as replacing the delegate or restructuring the server, changes clients
  that never call the server for anything else.
- `shared-decision`: several clients each call the same accessor and then the
  same operation on what it returns, and each would change if the server's
  structure changed.
- `shared-decision`: clients call chains of accessors across several units to
  reach one service, a message chain.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each named client navigates from the server to the delegate to reach a service, and the relationship it navigates belongs to the server | Well-formedness | Trace each navigation: the accessor the client calls, the delegate it obtains and the operation it calls there. Name the server as the owner of that relationship. Where the navigated structure is itself what the client works with, as when a display or a storage mapping reproduces it, the structure is the client's subject, not the server's hidden decision; leave the navigation (OORP, L543, via the register) |
| Each navigating client uses an operation the delegate offers, as the delegate offers it | Quality | For each navigation, state what the client does with the delegate's result. A client that uses the result as given, such as a contact to show or a request to submit, uses an offered operation. A client that reads the delegate's data only to compute a rule of its own does not: forwarding would give the server operations that only relay that data, and moving the computation to the unit whose data it uses is often the better alternative (Fowler's "often"; OORP, L517, via the register) |
| The server has reasons of its own to stand between the clients and the delegate | Quality | Name the server's own responsibilities, and count the operations in its interface that only forward to this delegate, before and after. A server whose interface is already mostly forwarders to one delegate is the inverse's case: remove its forwarders instead, as the second contraindication says, by the merge's middle-man branch where every operation forwards and by this entry's [recovery](#inverse-recovery) where the server keeps operations of its own, each where its own conditions hold. Mostly is this entry's word; Fowler's trigger is "half the methods are delegating" (via the register). A server with half of its operations forwarding meets his trigger and not this condition, so the route is not refused on it. Nor is it refused where the count after the move would make forwarders most of the interface: the condition reads the interface as it already is, and the improvement check's last falsifier and Application step 6 report such a result |
| The navigating clients can reach the delegate's operation through the server within their latency and availability bounds | Well-formedness | For each navigating client, state its bound and the cost of the hop through the server, and whether the server is available whenever the delegate is. In one process the hop is usually negligible; across a network it is another exchange. This is the route's `yes` answer; where a bound fails, the client keeps navigating |
| Each migrated client gets from the server's operation what it got from the delegate, including failures | Preservation | Compare each client's results and failures through the server with those through navigation, on the same inputs. A server operation that translates, filters or catches the delegate's failures changes what the client observes |
| The relationship has changed, or several clients navigate it | Quality | Count the navigating clients and the changes to the server's structure that changed them. One client of a relationship that has never changed gains little, and the server gains an operation to maintain. An unsupported prediction makes this a probe candidate |
| Removing the server's accessor from, or narrowing it in, a published interface is authorised | Authority | Name who owns the server's interface. Test the accessor for publication from the interface's own statement, not from the list of consumers known today. Where it was published and will stop being offered, in full or in part, the server's owner decides, even if every known consumer is inside the change, has moved to the server's operation or none is known, and the [requirement change record](#requirement-change) is completed first. An accessor never published needs only the finding |

**Contraindications and alternatives.** If hiding each link of a chain would
give every intermediate object operations that only forward, Fowler's
warning applies: "doing this often turns every intermediate object into a
middle man. Often, a better alternative is to see what the resulting object is
used for." (via the register, CM-03). Find what the client uses the end object
for, and move that use to the unit whose data it uses, so one operation there
answers the client: the relocation OORP applies one level of navigation at a
time ([place a responsibility with the data it
uses](entry-place-a-responsibility-with-the-data-it-uses.md), CM-02 in the
register). If the server's interface
is already mostly operations that forward to one delegate, the inverse applies,
and what it removes turns on whether the server keeps operations of its own.
Where it keeps some, let the clients take the delegate and call it, and delete
the forwarders, keeping the server and its own operations: this entry's
structural [recovery](#inverse-recovery), under its conditions. Where every
operation of the server forwards, remove the middle man, the server with its
forwarders, and let the clients call the delegate
([merge units that change together](entry-merge-units-that-change-together.md),
which carries that name), where the rest of that entry's route holds. In
either case, where the server's reason to stand between its clients and the
delegate still holds, as where it is a trust or isolation boundary, leave the
server as it is. If the navigated structure is what the client
displays or stores, leave the navigation. If a client's bound cannot absorb
the hop through the server, leave that client navigating. If the server and
its delegate change together for one reason and nothing else uses the
delegate, the typed regroup row is owed for comparison: they go under one
owner only where [merging's](entry-merge-units-that-change-together.md) whole
predicate holds for them, and changing together and one fact about the
delegate's users do not show that the reason for the boundary no longer
holds. If the relationship has never
changed and one client navigates it, leave the design as it is.

**Near miss.** An invented accounting report reaches an invoice's customer,
then the customer's account, then reads the account's balance and credit terms
and decides whether the account is overdue. A designer proposes hiding each
delegate: the invoice gains an operation for its customer's account balance,
and the customer one for its account's balance and terms. It looks like the
entanglement: the report is written against a chain of relationships. But the
report does not use an operation the account offers as given; it reads the
account's data to compute a lending rule. The distinguishing fact is the
offered-operation condition: forwarding would make the invoice and the
customer relays for data the report then interprets. Move the overdue rule to
the account first. The report then uses an operation the account offers, and
whether the invoice should hide that one operation is this entry's question
again, asked of one forwarder instead of several.

**Forces.** Hiding the delegate makes the server the only party that knows how
it reaches the service, so its structure can change behind the operation, and
the client's direct dependency is on the server alone. The client still
reaches the delegate through the server, and still knows the delegate
operation's contract. It costs the server an
operation for each delegate service a client needs, and a change to the
delegate's operation still reaches the clients through the forwarder. Applied
along a chain, it turns intermediates into middle men (Fowler). OORP warns
that systematic application can produce large interfaces (L532), and that
navigation can be the right design when the objects are presented graphically
or mapped to a database (L543). (Via the register, CM-03.)

## Application

1. The designer lists the clients that navigate from the server to the
   delegate, the operation each calls there, and each one's latency and
   availability bound.
2. For each navigation, the designer confirms that the client uses the
   delegate's operation as it is offered. A navigation whose client computes
   from the delegate's data goes to the relocation alternative instead.
3. The server gains an operation for each delegate service that a navigating
   client needs, which calls the delegate and returns its result, with the
   delegate's failures passed on as they were observed.
4. Clients move one at a time from navigating to calling the server's
   operation, with their results compared before and after each move.
5. Once no client navigates through the server's accessor for the delegate,
   the accessor is removed or narrowed. Where it was published, it stays until
   the [requirement change](#requirement-change) record is complete and the
   server's owner has authorised the removal. Clients having moved does not
   discharge the record: removing a published accessor drops its outcome.
6. The designer records the forwarding operations the server now carries, so
   that a server whose interface becomes mostly forwarders is noticed and the
   inverse is considered.

**Transition (conditional field).** Consumers, known today or not, navigate
through the server's accessor. Add the server's operations beside the accessor
and change nothing else. The server without the new operations, and the server
with both the operations and the accessor, are supported stopping states, but
only the removal of the accessor hides the relationship; while it stays,
consumers can still navigate, and a change to the relationship still changes
them. Consumers migrate one at a time. The server's owner removes the accessor
only after the requirement change record is complete, where the accessor was
published, and the consumer inventory shows no consumer that still navigates
through it. The server's owner is the temporary owner of the intermediate
state, and that inventory is its retirement condition. It says when the owner
may remove the accessor, never whether a record is owed: removing a published
accessor drops its outcome whoever has moved. [Expand, migrate,
contract](entry-expand-migrate-contract.md) owns that sequence and its gate.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the server's
accessor for the delegate is to be removed from, or narrowed in, a published
interface, and when the [recovery](#inverse-recovery) removes a forwarding
operation from a published interface; each record is scoped to its branch.
For the accessor, the record is mandatory even when every known consumer is
inside the change, has moved to the server's operation or none is known, since
the promise was published whoever currently uses it. Where the accessor was
never published, or it stays offered, record that finding instead and leave the
rest empty, element by element: a retained accessor exempts only what it still
delivers, so a narrowed accessor's dropped part is recorded all the same. For a
published forwarder, the record is mandatory even when every known consumer has
moved to the delegate or none is known: the forwarder's outcome is dropped, not
moved. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that removing access or an operation does not pass for a
simplification.

- **Current promise:** the server's published interface, including the
  accessor that returns its delegate and what a consumer can do with the
  delegate it returns; for the recovery, the forwarding operation, with the
  results and failures it promises.
- **Proposed revision:** the interface with the server's new operations and
  without the accessor, or with the accessor narrowed, and the navigation it
  allowed named as dropped; for the recovery, the interface without the
  forwarder, and its outcome named as dropped.
- **Classification:** whether access to the delegate through the server, or
  the forwarder's outcome, is a required user outcome, an external
  compatibility constraint, an incidental choice or a proposed revision, and
  the evidence. Calling a published accessor or forwarder incidental does not
  bypass its contract owner: any still-published promise needs that owner's
  decision. Only an evidenced never-published incidental choice, or an
  authorised revision, lets the branch proceed. An owed outcome that was never
  published still needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each known consumer that navigates through the
  accessor, what it calls on the delegate, and whether a server operation meets
  that need within its bound, or the finding that none is known, which does not
  retract the promise; for the recovery, each consumer of the forwarder,
  whether it may reach the delegate, and whether calling the delegate meets
  its need within its bound.
- **Authorising owner:** the party who owns the server's published interface,
  and the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** keep the accessor beside the new
  operations; for the recovery, keep the forwarder beside the accessor; or
  leave the design as it is. Register these as alternatives before the
  revision is chosen.

## Result

**Contracts.** The server offers an operation for each delegate service its
clients need, and serves it by calling the delegate. A migrated client calls
the server and never obtains the delegate. The server owns its relationship to
the delegate and may change it behind the operation. The operation's result
and failures are the delegate's; a server that later states a contract of its
own makes a separate contract change, outside this move's preservation. While
the accessor stays, the server keeps its published interface. Where a published
accessor was removed or narrowed, the requirement record names it and who
authorised it, whoever navigated through it.

**Preserved obligations.** Preserve every client's results and failures, and
every published element while it exists.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Know the server's relationship to its delegate | Removed for the migrated clients: none of them owes it. Unchanged for the server, which owned it already, and for clients that still navigate, for this or another delegate service | A change to the relationship released changing the server and none of the migrated clients; the clients that still navigate are listed, not credited as isolated |
| Know the delegate operation's contract: its arguments, result and failures | Unchanged for each client that uses the service, which now reaches it through the server's operation; only a later contract of the server's own would change this | A change to the delegate operation's result; the clients that use it still change, and are counted |
| Reach the delegate on the client's behalf | Moved from each migrated client to the server's operation | Each migrated client's results and failures, compared before and after |
| Keep each forwarding operation in step with the delegate | Introduced for the server | A change to the delegate's operation, with the server's operation updated in the same change |
| The accessor for the delegate, and the navigation it allows | Unchanged while the accessor stays. Where removed from, or narrowed in, a published interface, dropped, on the owner's recorded authorisation, with no preservation credit, even when every known consumer has moved or none is known | The interface's own statement of the accessor, not the consumer inventory; the requirement record and the owner's decision |
| Under the [recovery](#inverse-recovery): know the server's relationship to its delegate, and how to obtain and reach the delegate | Introduced for each client redirected from a forwarder to the delegate, which discharges it, including a client that never navigated; removed from the server for that client, which no longer keeps a forwarder in step for it | A change to the relationship after the clients have moved: each redirected client changes with it, and is counted as the recovery's cost, not as isolation |
| Under the recovery: a forwarder in a published interface, and the outcome it promises | Unchanged while the forwarder stays beside the accessor. Where removed, dropped, on the owner's recorded authorisation in the requirement record, with no preservation credit, even when every known consumer has moved or none is known | The interface's own statement of the forwarder, not the consumer inventory; the requirement record and the owner's decision |

**Costs and failure modes.** The server's interface grows by one operation for
each delegate service a client needs, and each new service a client wants
costs another. A client that needs a delegate service the server does not
forward must wait for one, or navigate. Along a chain, the move makes each
intermediate a middle man, and a server that has become mostly forwarders is
Fowler's trigger for the inverse. A change to the delegate's operation still
reaches the clients through the forwarder. A forwarder that catches or
translates the delegate's failures changes what clients observe.

## Check and recovery

Check **preservation** by calling each migrated client's operation through the
server and through navigation on the same inputs, including the delegate's
failure cases, and comparing results and failures. These are proposed checks,
not results.

Check **improvement** by making a change to the server's relationship to its
delegate after the clients have moved, and confirming that only the server
changed, while listing the clients that still navigate; and by counting the
server's operations that only forward. In the support-desk case, moving
escalation contacts from queues to service tiers changes the ticket and none
of its migrated clients; that is the expected result. A change to the
contact's format, which still reaches the clients through the forwarder, is
also expected, not a falsifier. Falsifiers are a change to the relationship
that still changes a migrated client, a forwarder whose failures differ from
the delegate's, a server whose operations become mostly forwarders to one
delegate, and a published accessor or forwarder removed because every known
consumer had moved or none was known, with no completed record.

<a id="inverse-recovery"></a>
**Inverse/recovery.** While the accessor stays, clients move back to
navigating and the server's operations are removed, a published one only
through the requirement record's forwarder branch. After the accessor is
removed, restoring it and moving clients back is Fowler's Remove Middle Man at
the scale of one server's operations, a structural recovery. That is a
contract change for consumers that were moved to the server's operations,
unless those operations stay beside the accessor. The same recovery serves a
server that is already mostly forwarders to one delegate and keeps operations
of its own, whether or not this move made the forwarders, where three
conditions hold. The server's reason to stand between its clients and the
delegate no longer holds or never applied: where the server is a trust or
isolation boundary, or the clients are not permitted to reach the delegate
directly, keep the forwarders; where the relationship is a decision the
server still changes, the reason still holds, so keep the forwarders. A cost
the server's owner accepts does not show that the reason no longer holds.
Each client to be moved may reach the delegate within its latency and availability
bounds; a client that cannot keeps its forwarder. And the obligations that
the redirected clients take on are recorded, as the Result's obligations
table lists them. Then the server offers its delegate, clients move from the
forwarders to the delegate one at a time with their results and failures
compared, and each forwarder goes once no client uses it. A forwarder in a
published interface stays beside the accessor unless its removal is
authorised through the [requirement change record](#requirement-change),
which names its outcome as dropped. The server keeps its own operations.
Check the recovery by a change to the server's relationship to its delegate
after the clients have moved: each redirected client changes with it, which
is the recovery's cost and is counted, not a falsifier. By our reading this is Fowler's refactoring for such a
server; what his mechanics do with a class that keeps methods of its own was
not read. Where every operation of the server forwards to the delegate, the
named inverse is the remove-middle-man branch of
[merge units that change together](entry-merge-units-that-change-together.md),
whose forwarding test then holds, where the rest of its route holds.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The relationship has never changed and one client navigates it, the navigated structure is what the client displays or stores, or no client can afford the hop through the server |
| `alternative-to` regroup | [Inline the delegate into the server: merge units that change together](entry-merge-units-that-change-together.md) | The server and its delegate change together for one reason and nothing else uses the delegate; inlining the delegate into the server would leave no relationship for clients to navigate, where that entry's whole predicate holds for them. Changing together and a delegate with no other user are two facts for comparing, not the reason the boundary exists |
| `alternative-to` | [Move the client's use of the end object to the unit whose data it uses: place a responsibility with the data it uses](entry-place-a-responsibility-with-the-data-it-uses.md) (CM-02 in the catalogue-moves register; OORP's Eliminate Navigation Code applies it one level at a time) | The client computes its own result from the delegate's data, or hiding each link of a chain would make the intermediates middle men |
| `inverse-of` | [Remove the middle man: merge units that change together](entry-merge-units-that-change-together.md) | After hiding, every operation of the server forwards to the delegate, as where its own operations have since moved or gone. That meets the forwarding test of that entry's remove-middle-man branch, and a test is not the justification: whether the server's reason to stand between its clients and the delegate no longer holds, a trust or isolation boundary being a reason to keep it, is that entry's own condition, which every operation forwarding does not settle. Where that entry's whole predicate holds for the server and its delegate, redirect the clients to the delegate and remove the server with its forwarders, that entry's remove-middle-man branch; where the reason still holds, the server stays. A server that is mostly forwarders and keeps operations of its own is this entry's [recovery](#inverse-recovery), not that branch. A fact about the server's operations, not a client's bound |
| `composes-with` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | Consumers, known today or not, navigate through the accessor: the server's operations are the expand step, and removing the accessor is the contract step, with its owner and gate |

## Evidence

**Origin.** Adapted from Fowler's Hide Delegate, via the catalogue-moves
register's CM-03, with OORP's statements of the same entanglement and its
limits. The routing predicate, preconditions, near miss, cases, application
steps and field structure are our synthesis. They are not quotations or claims
that the cited authors endorsed this entry. No source code, diagram or long
passage is reproduced, and neither source's wording is adapted.

| Claim | Support and limits |
|---|---|
| A client that navigates a server's structure to reach a service is coupled to that structure, and changes when it changes | Fowler: "Navigating this way means the client is coupled to the structure of the navigation. Any change to the intermediate relationships causes the client to have to change." (*Refactoring* 2nd ed. ch. 3, Message Chains; open excerpt). OORP: "Changes in the interfaces of a class will affect not only direct clients, but also all the indirect clients that navigate to reach it." (Eliminate Navigation Code, L387). Via the catalogue-moves register, CM-03 (A: the authors' assertion, with worked examples) |
| The server gains operations that hide the delegate | Fowler's first-edition summary: "Create methods on the server to hide the delegate." Via the register, CM-03 (A). The second edition's mechanics are in the web edition, behind a login, and were not read (register §7); the application steps are our synthesis |
| Hiding every link of a chain makes intermediates middle men; seeing what the end object is used for is often better | Fowler: "In principle, you can do this to every object in the chain, but doing this often turns every intermediate object into a middle man. Often, a better alternative is to see what the resulting object is used for." (ch. 3, Message Chains). Via the register, CM-03 (A). Supports the offered-operation precondition, the contraindication and the relocation alternative. "Often" is the source's; the entry keeps it as a condition on what the client does with the end object, not a verdict against forwarding |
| Remove Middle Man is the stated inverse, triggered when half a class's methods delegate | Fowler's cards mark each as the inverse of the other, and: "You look at a class’s interface and find half the methods are delegating to this other class." (ch. 3, Middle Man). Via the register, CM-03 and §4 (A). Supports naming the inverse in the second contraindication, the Inverse/recovery and the `inverse-of` row, and the count that the own-reasons condition, the third precondition, the last falsifier and Application step 6 make. His proportion is half, where those fields say mostly: it is consistent with them where more than half of the methods delegate, and no more, and is not adopted as a threshold. Which inverse applies, the merge's branch for a server with no operation of its own or this entry's recovery for one that keeps some, is our synthesis (revision 2): what his mechanics do with a class that keeps methods of its own was not read (register §7) |
| Relay accessors, large interfaces and structure-mirroring clients are limits | OORP warns against client-level accessors that only relay a provider's attributes (L517), notes that systematic application can produce large interfaces (L532), and says navigation code may be the best solution "when objects are graphically presented or mapped to a database." (L543). Via the register, CM-03 (A). L517 and L532 are the register's summaries, not quotations. Support the offered-operation and server-owned-structure preconditions, the forces and a contraindication |
| **Recorded, not adopted:** eliminating client navigation reduces the clients a low-level change reaches | OORP's result: "Chains of dependencies between classes are eliminated, so changes in classes at the lowest level will impact fewer clients." (L524). Via the register, CM-03 (A). OORP reaches it by moving behaviour towards the data. Under forwarding, a change to the delegate's operation still reaches every client that uses it, so this is not evidence for this entry's result, which claims only that a change to the server's relationship stops reaching the migrated clients |
| Clients call chains of accessors across several units to reach one service, a message chain (the third signal): the smell that the signal names, as its catalogue describes it, the remedy that the catalogue names, and what studies of the smell found | Fowler describes a message chain as a client that obtains an object from another, and from that object a third, and names Hide Delegate as the move to use for it, before the better alternative that the first contraindication quotes (*Refactoring* 2nd ed. ch. 3; full access to the publisher's excerpt). Via the catalogue-smells register, CS-09 (A). This is the chapter that the first row of this table quotes through CM-03, so it is a further reading and not a second source. The description is of the smell that the signal names. It is consistent with the signal, and no more: it does not say that the chain reaches one service, and it is no trace of a named client's navigation, which the first precondition asks for. The remedy names this entry's alias. It is consistent with the mechanism claim, and no more: Fowler's case shows a client that navigates, and none of the route's other clauses. **What studies of the smell found**, by the kind under which the record files each. They limit what the signal can be taken to show. *Agreement:* Hall et al. 2014 found that three detectors did not agree with one another on what a message chain is, and that the tools and two human inspectors picked out different pieces of code (three systems). *Measured effect:* Khomh et al. 2012 report that the message chain was the one anti-pattern whose classes changed significantly more in every system that they studied (classes that take part in 13 anti-patterns, over 54 releases of four systems, by register §4.4). Hall et al. found that message chains raised faults in two of three systems, by under ten per cent (the register's report). Both point the way of the Entanglement's claim, and are consistent with it and no more. The record does not say how either study identified the smell, what the changes were, or whether a change to an intermediate relationship caused them; the Entanglement speaks of clients that a change to the server's structure changes. *Judged:* nothing for a chain as this signal states it. The one judged study in the record is of a rule that no signal states, and is in the next row. No detector's precision is cited as support (register §4.5). **Acting on the smell.** No source tests a move that a smell prompted (register §6), and the record has no study of hiding a delegate. The signals, the first precondition and the route are unchanged. The catalogue-smells register grades the studies M; the evidence register's disposition for CS-09 has the quotations |
| A match of the Law of Demeter is a rule's and no signal of this entry (the Distinctions): what one study of the rule found. **Recorded, not adopted:** a chain length as a threshold, and a fluent chain and a chain of conversions as near misses | **The rule.** By the catalogue-smells register's account the rule behind most detectors of the smell is the Law of Demeter, and OORP says that such code is easy to find mechanically. No signal of this entry states the rule, and the Distinctions keep it as a rule about which objects an operation may call. The register offers one study as evidence that a match of the rule is not the signal. Speicher 2020 applied a strict form of the rule to one small framework, chosen as a carefully designed one, and judged every match, as the only judge, counting a match as true where an experienced developer would be expected to change the code (register §4.1 and §4.3). Of 1215 matches at most 42 were true, 3.5 per cent; with adaptations that hold for any Java program, the author gives 42 of 95, 44.2 per cent, as reachable. By the register's report one of the 42 was a real design fault, a mediator that the code bypassed. The figure is of the strict rule and not of a chain as the third signal states it, and it is one framework and one judge, in a case chosen to report many matches. It is consistent with keeping the rule out of the signals, and no more. **A length.** OORP's filter is a sequence of more than two calls, and the record says that no source gives a chain length that matters. None is added. **The near misses**, by the three tests that the evidence register applies to a proposed near miss. *A fluent chain.* Arcelli Fontana et al. 2016 say that a builder written in a fluent style can be detected as a message chain, often wrongly, since its calls go to one object where the smell is of calls to different objects (a meta-synthesis with no rates). The first test is not met on the route's words: its first clause has a client that reaches a service by navigating from a server to its delegate, and calls that each return the object called reach no delegate. A reader who starts from a detector's report and the name in the third signal could take the signal to fire; the first precondition's trace of the delegate that a client obtains would then find none. *A chain of conversions.* OORP would leave out of a detector's results any run of calls that turn one object into another. It is one line, a filter for a pattern matcher, with no case and no ground. By our reading the route's first clause denies such a chain, since a converted form is made by the object's own operation and is no delegate that the object holds or reaches. That fact is ours and not OORP's, so the third test is not met on the source's words. A second near miss is a material change, and neither class comes with a case. The signals and the near miss are unchanged. Via the catalogue-smells register, CS-09 (A for the catalogues; R for OORP, where the rows above give the catalogue-moves register's A; M for Speicher's study). The evidence register's disposition for CS-09 has the quotations |
| The costs of the move and the cases in which a navigation is left (the Forces, the Costs, the first two contraindications, and the fields that leave a structure which is the client's subject or a relationship that has not changed): what the smell catalogues say of the trade-off with a middle man, of structure that is meant to show, of the size of an interface and of stable elements | **The trade-off.** Mäntylä, Vanhanen & Lassenius put message chains and the middle man in one group and call the two somewhat opposite: less of one brings more of the other. They qualify it at once: not always, because a better answer is often a change to the class hierarchy, in which methods move or subclasses are added (2003 paper §3.5; full access). Jerzyk & Madeyski mark the two smells antagonistic, ask that none of the related smells be let dominate, and say that a middle man can come of refactoring message chains too zealously; Mäntylä's page says that a middle man may be made in the effort to avoid coupling, by constant delegation (their catalogue's entries, full access; the page, open). Via the catalogue-smells register, CS-09 and CS-41 (A). Each is consistent with the cost that this entry already states, and no more. The fields that state it, or refuse on it, are the route's own-reasons clause, the third precondition's cell, the first two contraindications, the Forces, Application step 6, the Costs, the improvement check's count of forwarders and its last falsifier, the Inverse/recovery, and the relocation and `inverse-of` relations. Each source asserts the trade-off and gives no case. Mäntylä's paper groups Fowler's smells (register §1), so it is a further reading of the trade-off that the row above on hiding every link has from Fowler, and no independent source. Moving methods is consistent with the relocation that the first contraindication names, and no more: the sentence names no data whose use decides. Adding subclasses is in no field of this entry, and is recorded as the authors' own. **Structure that is meant to show.** OORP's sentence on objects presented graphically or mapped to a database, which the row above on limits quotes, goes on to give its ground: in those cases the structure between the classes is the thing to be reproduced. It is consistent with the ground in the first precondition's cell, that the structure is the client's subject, and no more: OORP says that navigation may be the best solution, where the cell, the third contraindication and the baseline relation leave it. **The size of an interface.** The Forces report OORP's warning of large interfaces from the catalogue-moves register's summary; the catalogue-smells register quotes it. OORP says it of its own remedy, which by the Distinctions moves the client's behaviour towards the data and does not forward. It is consistent with the Forces' sentence and with the Costs' first sentence, and no more. OORP adds that a class which exposes its internals may have the smaller interface. That is the Costs' first sentence seen from the other side. No field says that a kept accessor keeps the server's interface small, so it is in no field, and is recorded as OORP's own. **Stable elements.** Speicher 2020 remarks, in the study of the row above, that the coupling mattered less where the elements were stable. It is consistent with the sixth precondition's cell, which counts little gain for a relationship that has never changed, and with the last contraindication and the baseline relation's first condition, which leave one, and no more. **A difference, recorded.** Those fields speak of such a relationship only where one client navigates it; where several do, the sixth precondition is met. Speicher's sentence, as the register quotes it, has no such limit. It is one sentence with no case in the record, and nothing is narrowed. **Fowler's stance.** He sets his own moderation against the view that every method chain is bad. It is general and is cited for no field. **The fields in which this entry leaves a navigation, declines the move for another, or counts a cost**, from the entry in its order, for a later reading of an exception. A field with two halves is listed for each. *Leave a navigation as it is:* the opening's branch in which the accessor stays; the route's clauses on a relationship that the server can change without changing what the client is for, and on the clients' bounds; the routing rationale's `no` case; the cells of the first and fourth preconditions, and of the seventh until the owner authorises a removal; the third, fourth and sixth contraindications; the Forces' sentence on OORP, in its second half; Application step 5, for a published accessor; the Transition's two stopping states; the requirement record's alternatives that keep the promise; the Contracts' sentence on an accessor that stays; the obligations table's first row and its row on the accessor, for clients that still navigate and for the accessor; the Costs' client that navigates for a service the server does not forward; the improvement check's list of clients that still navigate; the baseline relation; the Agent premise's last sentence; and, in the Examples, the two reports for which the accessor stays and the contrast. *Decline the move and point to another:* the route's offered-operation and own-reasons clauses; the routing rationale's last sentence; the Boundary effect's regroup; the cells of the second and third preconditions; the first, second and fifth contraindications; the near miss; Application step 2, and step 6 where the inverse is considered; the Costs' trigger for the inverse; the Inverse/recovery's last sentence; the regroup, relocation and `inverse-of` rows of the Relations; and the Distinctions' pointer to the relocation. *Count a cost of the move:* the opening's sentence on what a client still knows, and its branch that removes a published accessor with no preservation credit; the cells of the second, fifth and sixth preconditions, for operations that only relay, for a forwarder that changes what a client observes and for an operation to maintain; the first contraindication's middle men; the near miss's relays; the Forces, from their second sentence to the first half of the sentence on OORP; Application step 6; the requirement record's dropped navigation; the second and fourth rows of the obligations table, and the accessor row's dropped promise; the Costs and failure modes; the improvement check's count of forwarders, its change that still reaches the clients and its last two falsifiers; what the preservation paragraph says a forwarder can change; and the Agent premise's forwarders that are no cheaper to keep. The lists leave out the fields that state the entanglement, the signals, the mechanism, its result and its checks, the recovery's undoing of the move, the `composes-with` relation, and the admission record, which restates fields listed here. No contraindication, cost, alternative or relation is added. The catalogue-smells register grades OORP R, where the rows above give the catalogue-moves register's A. The evidence register's dispositions for CS-09 and CS-41 have the quotations |
| Reading the navigated structure as a representation that several parties know, and the consult-the-server condition | Our synthesis. Fowler names coupling to the structure; the move removes the migrated clients from the parties that know it. Clients that use the delegate's operation still know its contract |
| The preservation condition on failures, the requirement branch and the transition | New synthesis, applying the requirement-field pattern settled by `seed-contract-weakening-k142` and copied from `link-to-related-data-instead-of-embedding-it`. Revision 5 keys the accessor branch on publication of the accessor, whoever currently navigates through it, as the guide's Conditional fields state; the retired scoping, which exempted an accessor where every consumer was inside the change, is not kept. Our synthesis; no source states it |
| The recovery's conditions, its requirement branch for a published forwarder and the redirected clients' obligations (revision 3) | Our synthesis, integrating review `forwarding-test-between-delegate-and-merge-k355`: the reason, permission and bound conditions apply to the recovery the own-reasons condition, the trust and isolation case of the second contraindication and the fourth precondition; the published-forwarder branch applies the guide's rule that an application which stops a published outcome records it as dropped; the obligation rows apply the forward move's rows in reverse. No source states them, and Fowler's mechanics for a class that keeps methods of its own were not read |
| The routing answer, boundary effect and near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Kinds considered.** The register proposed `dependency-tangle` as primary,
since an indirect client depends on the structure behind its provider, and
`shared-decision` as secondary. This entry routes only `shared-decision`,
because its entanglement is that key's: several parties must know one
changeable representation, the server's relationship to its delegate, and
Fowler's statement of the problem is exactly that a change to it changes them.
The `dependency-tangle` question, whether the obstructing dependency lies on a
cycle, does not fit: a navigation chain is usually acyclic, and the move
neither needs nor breaks a cycle. Neither question tells hiding the delegate
from removing the middle man; the own-reasons condition does, and it is in the
predicate. A reader who classifies the instance as `dependency-tangle` keeps
that rationale and reaches this entry by key.

**Distinctions.** OORP's Eliminate Navigation Code, also known as the Law of
Demeter, eliminates the same navigation by applying Move Behavior Close to
Data (the register's CM-02) one level at a time, with the regression tests run
after each level (L508, L511). Its technique moves the client's behaviour
towards the data rather than forwarding, and its warning against relay
accessors (L517) bears on forwarders that only relay data, so its name is not
an alias here. By our reading it is the move Fowler's "better alternative"
points to, the relocation row, now [its own
entry](entry-place-a-responsibility-with-the-data-it-uses.md); the register does not make that
identification. The Law of Demeter, which the register gives only as OORP's
also-known-as name, is by our reading a rule about which objects an operation
may call rather than a move, and stays evidence.

**What each source preserves.** Fowler's refactorings preserve observable
behaviour (catalogue-moves register §8.1). OORP runs the regression tests after
each level of navigation it eliminates: they "should run" (L511, via the
register), so it preserves behaviour as those tests observe it. This entry's
preservation condition is its own, and names the delegate's failures, which a
forwarder can change.
The catalogue-smells register's records for CS-09 and CS-41 describe two
smells, their recognition and their remedies by name, and state no preserved
property.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-03, §1 (access and licences), §4
(inverse pairs), §7 (access gaps) and §8.1. Access was summary for Fowler
(the cards, the first-edition summary and the open chapter 3 excerpt) and full
for OORP, through the register; the quotations are the register's, which it
checked against its saved source texts. Fowler is summarise-only and OORP is
CC BY-SA 3.0, so both are quoted briefly and neither is adapted. The register
leaves the near miss and the check empty, and the transition empty beyond
OORP's level-by-level iteration.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-09,
with the Exceptions line of CS-41 and the register's §1, §4.1 to §4.6, §4.9,
§6 and §9. Its access was full for the chapter 3 excerpt of *Refactoring*'s
second edition, for OORP, for Jerzyk & Madeyski's entries, for Mäntylä,
Vanhanen & Lassenius's paper and for Arcelli Fontana et al.'s 2016 paper,
whose companion catalogue was not readable; Mäntylä's page and the studies
are open, by register §9. Nothing is quoted in the rows that this merge
added: each source is paraphrased, and the quotations are in the evidence
register's dispositions for CS-09 and CS-41, where the mining register
checked them against its saved source texts. A figure given without a
source's sentence is the register's report. Register §1 lists OORP's text and
Jerzyk & Madeyski's entry text as adaptable for this candidate (CC BY-SA 3.0
and MIT), and the taxonomy steward's own wording for any candidate with a row
of the taxonomy; nothing adapts any source's wording. Message Chains, navigation
code and the record's other names name a situation and not this entry's
mechanism, so none gives an alias; Hide Delegate, which Fowler names as the
smell's remedy, is the alias that the entry already carries. The record's
Kinds line gives `shared-decision`, this entry's route, and no route is
added. The evidence register's catalogue-smells block says where this
record's findings about a signal that the entry states were put. The
record's other sources, and what was not adopted, are listed in its
disposition for CS-09.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The sources' worked examples remain source evidence
only.

**Admission record.** Author: the commissioned admission session
`dependency-shape-delegates-and-owners-k213`; revision 2 by
`forwarding-test-between-delegate-and-merge-k352`; revision 3 by
`forwarding-test-between-delegate-and-merge-k356`; revision 4 by
`forwarding-test-between-delegate-and-merge-k358`; revision 5 by
`publication-scoping-interface-elements-b-k549`; revision 6 by `merge-inverse-rows-k576`, a child of `merge-inverse-whole-predicate-k242`, with no review leaf. Admitter: each authoring
session, acting under the repository owner's commission for the catalogue's admission
and maintenance leaves (`catalogue-breadth-k20`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form. `shared-decision`
answers `yes`, because the move makes the navigating clients take the service
from the server, which needs that fact; a client whose bound the hop breaks is
left out of the move. The answer does not separate the move from removing the
middle man; the predicate's own-reasons condition does, and it fails when the
server is mostly forwarders. Such a server goes to the merge's middle-man
branch only where every operation forwards and that entry's route holds, and
to this entry's own recovery where it keeps operations of its own (revision
2), under the recovery's conditions (revision 3), which keep the forwarders
wherever the server's reason still holds (revision 4). An in-session adversarial read of the draft found
that the draft claimed the answer discriminated. The obligation to
know the relationship leaves the migrated clients only; the delegate
operation's contract stays with each client that uses it. The Boundary effect
separates reaching the delegate from each client, and the typed regroup
alternative is present. The `requirement` field is triggered on the branch
that removes the accessor from, or narrows it in, a published interface, and
is present, scoped to that branch, and keyed on publication, not on who
navigates today (revision 5). The accounting-report near miss tests the offered-operation
(quality) condition. That is a different fact from the contrast, which tests
the server-owned-structure (well-formedness) condition. The evidence register
holds the record.

**Revision record.** Substantive revision 6, by `merge-inverse-rows-k576` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`),
repairs three sites that read part of merging's predicate as enough. The typed
regroup row said that a server and its delegate that change together for one
reason, with nothing else using the delegate, are to be merged; it now names
those facts as grounds for comparing and leaves the choice to that entry's
whole predicate, as does the last contraindication, which had said to regroup
them under one owner instead. The inverse row said that because every
operation of the server forwards, the boundary between them hides nothing; it
now says that the forwarding test is met and is not the justification, that
whether the server's reason to stand between its clients and the delegate no
longer holds is merging's own condition, and that a trust or isolation
boundary stays, as the recovery already says. Routes, preconditions, the
recovery, the near miss, relation targets and sources are unchanged, and no
quotation was added. Revision 5 had no recorded application, so no exposure
is carried. Substantive revision 5, by
`publication-scoping-interface-elements-b-k549`, keys the accessor branch of
the requirement change on publication of the accessor, not on whether every
consumer is inside the change: it holds even when every known consumer has
moved to the server's operation or none is known, and a retained accessor
exempts only what it still delivers. The incidental-label sentence is replaced
by the contract owner's decision for any still-published accessor or
forwarder, and the opening, the Authority precondition, Application step 5, the
Transition, the Contracts, the two obligation rows' checks, the falsifiers, the
recovery's first sentence, the `composes-with` condition and the evidence row
state the same test. Routes, aliases, relation targets, questions and sources
are unchanged; no quotation was added. Revision 4 had no recorded application,
so no exposure is carried. Revision 1 was the first admitted text. Revision 4,
by `forwarding-test-between-delegate-and-merge-k358`,
integrating review `forwarding-test-between-delegate-and-merge-k357`, the last
step of the series that the repository owner chose: the recovery's exception
for a relationship the server still changes, which kept the forwarders unless
the server's owner accepted the cost, is withdrawn, since an accepted cost does
not show that the reason no longer holds, and the recovery, the second
contraindication and this record now give one answer (F1); the evidence row on
costs names the obligations table's accessor row by its subject, where it had
said the last row, which revision 3's appended rows had moved (F2). Everything
else is unchanged. Revision 3 had no recorded application, so no exposure is
carried. Revision 3, by `forwarding-test-between-delegate-and-merge-k356`,
integrating review `forwarding-test-between-delegate-and-merge-k355` on the
repository owner's decision to repair and review once more: the recovery takes
a server that is mostly forwarders and keeps operations of its own only where
the server's reason to stand between its clients and the delegate no longer
holds, each moved client may reach the delegate within its bounds, and the
redirected clients' obligations are recorded (F1, F3); removing a published
forwarder needs the requirement record, which names its outcome as dropped
even when every known consumer has moved (F2); the second contraindication
keeps a server whose reason still holds in both branches; two obligation rows,
a recovery check and an evidence row are added, and the third precondition's
cell points to the recovery's conditions. The route, routing answer, kind,
Boundary effect, signals, other preconditions, near miss, Application,
Transition, Contracts, falsifiers and relations are unchanged. Revision 2 had
no recorded application, so no exposure is carried. Revision 2, by `forwarding-test-between-delegate-and-merge-k352`:
a server that is already mostly forwarders to one delegate is sent to the
remove-middle-man branch of [merge units that change
together](entry-merge-units-that-change-together.md) only where every
operation of the server forwards and the rest of that route holds, and
otherwise, where it keeps operations of its own, to this entry's structural
recovery, which now names that case; in the third precondition's cell, the
second contraindication, the Inverse/recovery and the `inverse-of` row. The
cell no longer equates this entry's mostly with Fowler's half, and says what a
server at half and a count after the move get; the predicate origin and the
evidence row on the inverse say the same. Revision 1 had no recorded
application, so no exposure is carried. Consumers identify this text by its
enclosing VCS commit or export digest. An editorial change by
`responsibility-placement-new-moves-k227` linked the now-admitted
place-a-responsibility-with-the-data-it-uses (CM-02) relocation alternative, in
the contraindication, Relations and Distinctions. No claim changed.
An editorial change by `smells-delegates-and-forwarders-k331` merged the
catalogue-smells register's CS-09 as evidence, with no alias, signal,
threshold, near miss, contraindication, cost, route or relation. Fowler's
description of a message chain is consistent with the third signal, and no
more, and what studies of the smell found is recorded by kind beside that
signal, as limits on what it shows. One study of a strict Law of Demeter
rule is recorded beside the Distinctions, which already keep that rule out
of the signals. A chain length as a threshold, and a fluent chain and a
chain of conversions as near misses, are recorded as not adopted. What the
smell catalogues say of the trade-off with a middle man, of structure that
is meant to show, of the size of an interface and of stable elements is
consistent with fields that the entry already has, and no more, where a
field states it; one difference on stable elements is recorded. The row
lists the fields that leave a navigation, that decline the move for another
and that count a cost. No claim changed.

**Agent premise.** The human-era premise is that a developer who meets a
navigation chain must read every unit along it, and that a change to the
structure means finding every navigating client by hand. An agent can find
and rewrite the navigating clients cheaply, which weakens the second cost; it
does not remove the change from each client's contract and review, and it does
not make the forwarders cheaper to keep. An agent may also write navigation
chains more readily, because the accessors are visible in the code it reads.
Both are hypotheses for the trials. Whether the structure is the server's
decision or the client's subject is semantic, and does not change with who
writes the client.

## Examples

**Invented positive case.** In an invented support desk, eleven screens and
reports call a ticket's accessor for its queue and then ask the queue for its
escalation contact. When the desk moves escalation contacts from queues to
service tiers, every one of them would change. The ticket gains an operation
for its escalation contact, which asks the queue today; the screens move to it
one at a time, with each one's result compared before and after. When the
contacts move to tiers, only the ticket changes. The queue accessor stays for
the two reports that list a queue's other tickets.

**Invented contrast.** An invented route planner's map view draws a journey by
walking from the journey to its legs and from each leg to its stops, reading
each stop's position. A designer proposes giving the journey operations for
its stops' positions. But the view draws exactly that structure: legs and stops
are what it shows, and a change to them is a change to what it must display.
This tests the server-owned-structure condition rather than the near miss's
offered-operation fact. Leave the navigation.
