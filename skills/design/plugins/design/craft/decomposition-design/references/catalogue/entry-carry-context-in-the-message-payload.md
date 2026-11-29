---
id: carry-context-in-the-message-payload
substantive-revision: 3
title: Carry context in the message payload instead of the transport (encapsulate context representation)
kind: re-conception
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [encapsulate context representation, add context metadata to payload, extract QoS information from headers]
conditional: [transition, requirement]
---

# Carry context in the message payload instead of the transport

Adapted from candidate CM-09 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Stocker & Zimmermann's *Interface Refactoring Catalog* (IRC) in full. That
catalogue is CC BY-ND, so this entry summarises it and quotes only the
register's quotations; it adapts none of its wording. The cases below are
invented. They are not executions or results. Selection comes first: read the
route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules that
this entry answers to.

A published interface receives some of its inputs, and returns some of its
outputs, outside its messages: in the metadata of the transport protocol that
carries them, such as HTTP headers or a message broker's properties. These are
context items, information about the exchange rather than the operation's
subject: a credential, a session or correlation identifier, or a
quality-of-service property such as a priority or a deadline. The source's
before-condition: "Technical metadata such as API Keys, session IDs, or other
QoS properties … travel exclusively in the form of protocol headers." (via the
register, CM-09). Every client that writes an item, every party on the path
that reads it and the provider's code that reads it all know how that one
protocol represents it.

The move states the context in the interface's own terms. The interface's
owner defines one context element, and the target operations' request and
response messages carry it in their payload. The source: "Design a data
structure, the Context Representation, to represent the context
information.", after which "application-level Metadata Elements are bundled
and included in the payload of the response message." (via the register,
CM-09). The transport then carries the context as part of the payload and
represents none of it. Parties on the path that read the metadata lose the
items that moved, unless they parse the payload. The source names the cost:
where the payload is encrypted and an intermediary routes on the context, the
move "might cause undesired decrypt/encrypt steps in the intermediary." (via
the register, CM-09). This entry makes that cost a condition, item by item.
An item that a party on the path must read, and cannot read in the payload
within its bounds and the payload's confidentiality, stays where that party
reads it. A party that can read it there, and whose owner accepts that, reads
it in the element.

## Selection

**Entanglement.** An invented freight-booking API is offered over HTTP.
Clients send an API key, a correlation identifier and a booking priority as
headers, and each response returns the client's remaining request quota as a
header. Each operation reads the three request headers, and each client's
integration code writes them. The provider must now offer the same operations
over a message queue for large shippers' batch systems, whose integration
platforms rewrite message properties on the way. Every operation's context
handling would need a second mapping for the queue, and every batch client
would need to learn where the queue puts each item. The context has no
representation of its own; it has one per transport.

### Route: shared-decision

**Choose when:** A named interface is published between a provider and its
clients, and one or more named context items reach its operations, or return
from them, only through a transport protocol's metadata, so that the clients,
the provider's code that reads the metadata and any party on the path that
reads it all know that protocol's representation of those items; each item
concerns the exchange with the operation, not the transport's handling of the
message; a named change varies how the items are represented apart from the
operations, such as a second or replacement transport, or a change in which
items are carried or how, that would land on every operation or client that
reads or writes them; each item can be stated in the interface's own terms as
a field of one context element of the request or response messages, whose
schema the interface's owner states; every party on the path other than the
client and the provider that reads or writes an item can read or write it in
the payload within its bounds and the payload's confidentiality, or no longer
needs it; and each operation's behaviour on every value of each item, and each
client's receipt of the response context, is preserved. The move applies item
by item: an item that fails a condition stays in the metadata. Check [the
preconditions](#conditions), especially the path-reader and named-change
conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The before-condition, the two smells, the context element in the
request and response payloads, the transition in which clients choose, and
the intermediary cost are Stocker & Zimmermann's Encapsulate Context
Representation, via the register (CM-09). Reading the metadata as a
representation that several parties must know, and the item-scope,
named-change, path-reader and preservation conditions, are our synthesis.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The affected parties are the clients, the
provider's code and the path's readers of the metadata. The move changes, at
design time, where the context is represented: after it, each endpoint, and
each path party that reads an item in the payload, reads and writes the
context in the message it already holds, and consults no owner for it, whether
or not one is reachable. The answer therefore implies nothing about
applicability. It does not tell this move from [hiding a changeable
decision](entry-hide-a-changeable-decision.md), which also answers `either`;
the path-reader condition and the contraindications state what chooses.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates, stated by the parties before and after.
Before, the transport's binding on each side both represents the moved items
and carries them: each client's code writes them into the protocol's
metadata, parties on the path read them there, and the provider's code reads
them there. After, the interface's owner states the items' representation as
the context element of its messages; clients write the element and the
provider's operations read it; the transport binding carries it as payload
and knows none of it; and a party on the path sees an item only by parsing the
payload. Representing the context is separated from carrying the message, a
responsibility that the transport binding on each side held, so the
current-unit regroup counter-move is owed. Where the baseline has several
current units on one side that each read or write the metadata, such as
operations that each parse the headers, inspect grouping that knowledge in
one of them, as the typed regroup row states. If each side already handles the
metadata in one unit, record that structural fact rather than invent a pair.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: adding or replacing a transport means rewriting how every
  operation and every client obtains the same credential, identifier or
  quality-of-service property.
- `shared-decision`: context items are spread over headers or properties that
  differ by operation or by transport, which the source calls
  "Quality-of-Service (QoS) fragmentation and dispersion" (via the register,
  CM-09).
- `shared-decision`: the interface's contract cannot be stated without naming
  one protocol's metadata, the source's "Tight coupling to a communication
  protocol" (via the register, CM-09).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each context item to be moved is named, with every client that writes it, every party on the path that reads or writes it, the provider's code that reads it, and the operations that carry it | Well-formedness | Trace each item from the client to the operation and back, through gateways, proxies, load balancers, caches, message brokers, loggers and monitors. An item whose readers cannot be listed is not yet a candidate |
| Each item concerns the exchange with the operation, not the transport's handling of the message | Well-formedness | Framing, length, content encoding, compression, connection handling and caching directives tell the transport or the path what to do with the message. They are the transport's own and stay in its metadata |
| A named change varies how the items are represented apart from the operations | Quality | Name it: a second or replacement transport, a transport that cannot carry an item unchanged, or a change in the items that lands on every operation or client. A single transport with a convention that has not changed fails; see the contrast. An unsupported forecast makes this a probe candidate |
| Each item can be stated in the interface's own terms, as a field of one context element with its type, its meaning and whether it is required, and the interface's owner states the element's schema | Well-formedness | Write the element. An item whose meaning is defined only by the protocol's own mechanism, such as a challenge that the transport's authentication scheme issues and answers, cannot be restated this way; leave it where the mechanism acts on it |
| Every party on the path other than the client and the provider that reads or writes an item can do so in the payload, within its bounds and the confidentiality the payload is given, or no longer needs it | Preservation | For each party that authenticates, routes, rate-limits, traces or logs by an item, state whether it can parse the payload, and whether it would have to decrypt and re-encrypt it (the source's trade-off). Where it cannot, or must not, that item stays in the metadata; see the near miss |
| Each operation's behaviour on every value of each item, including an absent or invalid one, is preserved, and each client that read an item of the response context still receives it | Preservation | Replay each operation with each item absent, invalid and valid, before and after, and compare the results and failures; list the clients that read each response item |
| The interface's owner accepts the context element into its published messages; each path party's owner accepts the change in where it finds an item; and stopping offering either published form of an item, its metadata form or, once offered, the element, is authorised | Authority | Where the provider will stop accepting or returning an item in the metadata, or in the element, see the [requirement change](#requirement-change) |

**Contraindications and alternatives.**

- **A party on the path must read the item and cannot read it in the
  payload.** A gateway that checks the key, a rate limiter that counts by
  client, a load balancer that routes by session or a tracer that follows the
  correlation identifier reads the metadata. Where it cannot parse the
  payload, or where the item in an encrypted payload would make it decrypt
  and re-encrypt each message (the source's trade-off) beyond its bounds or
  the confidentiality the payload is given, it would lose the item. Keep that
  item in the metadata. A path party that can read the item in the payload
  within those bounds, and whose owner accepts the change, does not keep it
  there: it reads the element, and now knows the interface's schema for that
  item, which the obligations count. Where several parties encode its metadata representation,
  give that representation one owner on each side, such as a client library
  and a provider filter, which is [hiding a changeable
  decision](entry-hide-a-changeable-decision.md) where that entry's predicate
  holds. The near miss is this case.
- **Overlap with hiding, chosen by who must read the item.** Hiding's
  predicate, as written, can hold beside this entry's. Its decision is the
  protocol's representation of the context, encoded by every client and by
  the provider's code; the named change varies it; and the operations can be
  stated without it. The rest is hiding's own: one design-time binding owner
  can hold the representation, built into each party as a versioned copy (its
  `no` branch), and its maintainer is named and accepted by the clients'
  owners. Where all of that holds, the two change different things. Hiding
  keeps the context in the metadata, where the path can read it, and leaves a
  copy of the binding in every party, with version skew between them. This
  entry moves the context into the interface's messages, where the endpoints,
  and any path party that reads it in the payload, read it against the
  interface's schema, and it is versioned with the interface. Choose hiding
  where a party on the path must read the item and cannot read it in the
  payload within its bounds and the payload's confidentiality, or its owner
  does not accept reading it there, or where every client can take one shared
  binding and the named change stays inside it. Choose this entry where every
  party on the path that needs the item can read it in the payload and its
  owner accepts that, or none needs it, and the named change must reach
  clients that write the metadata themselves.
- **The change reaches only the provider.** If the clients stay on one
  transport with a stable convention, and the named change reaches only the
  provider's operations, such as an internal framework whose request context
  is being replaced, [put the mechanism behind a purposeful
  port](entry-purposeful-ports.md) inside the provider. A port for the
  caller's context, stated in the provider's terms, has an adapter per
  transport, and the published contract is unchanged. That entry's predicate
  can hold for the provider's implementation where the operations read the
  metadata themselves and its adapter-semantics and quality conditions hold.
  What chooses is whether the named change must reach
  the clients. The two compose: a provider that moves the context into the
  payload can still read it through a port.
- **The item is the transport's own.** Content encoding, length, compression
  and caching directives are read by the transport and the path to handle the
  message. Moving them makes the message unreadable to the parties that need
  them, and states nothing about the exchange. Leave them.
- **No named change.** If one transport carries the interface and its
  convention has not changed, moving the context changes every client's
  messages and buys nothing named. Leave the design as it is; the contrast is
  this case.

**Near miss.** An invented ticket-booking API runs on HTTP behind a load
balancer that sends each request to the server holding the caller's session,
by the session identifier header. The provider is adding a message-queue
interface over which partner systems will call the same operations under the
same sessions, keys and priorities, a named change that lands on every
operation's handling of all three items. A designer moves the session
identifier, the API key and the booking priority into a context element in
the encrypted payload. Each item concerns the exchange; each can be stated as
a field of the element; the operations would behave as before. But the load
balancer routes by the session identifier and cannot read the encrypted
payload within its latency bounds. It would have to decrypt and re-encrypt every request, or lose
session affinity. The distinguishing fact is the path-reader condition, and
for the session identifier it is the only clause of the predicate that fails.
Move the API key and the priority, which no party on the path reads, and keep
the session identifier where the load balancer reads it.

**Forces.** The context gets one representation, stated in the interface's
own terms and versioned with its messages, and the same whatever transport
carries it. A transport can then be added without any operation's context
handling, or the context handling of any client that writes the element,
changing, and dispersed items are gathered into one element. A client still on
the metadata form keeps that protocol's representation, as the Transition
permits: a transport that replaces its own reaches it, and it then moves to
the element, or the provider keeps the replaced transport's mapping for it, a
retained burden. Replacing that transport also stops offering the metadata
form there, under the requirement record. Clients still write each item, now against the interface's
schema rather than the protocol's, so a change to an item's meaning still
reaches them. The costs the source names are the intermediary's decryption
and re-encryption where it routes on the context, and the two ways of
supplying context that clients choose between during the transition (via the
register, CM-09). By our reading the costs also include parties on the path
that no longer see the items or must now parse the payload for them, facilities the transport or its libraries apply
to their own metadata that no longer act on the moved items, credentials that
now travel wherever payloads are logged or stored, and a change to every
target operation's messages.

## Application

1. The designer lists the context items, and for each one names every client
   that writes it, every party on the path that reads or writes it, the
   provider's code that reads it and the operations that carry it.
2. The designer sets aside the items the transport or the path needs to
   handle the message, and the items a party on the path must read and cannot
   read in the payload within its bounds and the payload's confidentiality, or
   whose owner does not accept reading them there. They stay in the metadata; where several parties encode an item's metadata
   representation, hiding it behind one owner per side is considered
   separately.
3. For each remaining item, the designer states its field in one context
   element: its type, its meaning, whether it is required, and whether it
   belongs to the request, the response or both. The interface's owner
   accepts the element's schema.
4. The provider accepts the element in each target operation's request and
   writes it in each response, beside the metadata form, under the dual-form
   rule of the Transition field. Each operation reads each item from whichever
   form the request carries, and is replayed on each value before and after.
5. Each path party that will read a moved item in the payload reads it from
   whichever form the message carries before any client sends it in the
   element alone. Clients then move to the element one at a time. A second
   transport, where that was the named change, carries the element only.
6. The provider stops accepting or returning an item's metadata form only
   after the requirement change record for it is complete.

**Transition (conditional field).** The interface is published, so clients and
path parties outside the change use the metadata form. The provider accepts
each moved item in the metadata and in the element, and returns response
items in both, so that "the refactoring allows clients to choose between the
old and new ways of providing context information." (via the register, CM-09).
Where one request carries an item in both forms, the two are two sources of
one fact. Before the provider accepts the second form, it states one rule for
that case: the two must agree and a disagreement is rejected with a stated
failure, or one form is named authoritative and the other ignored. That rule
is our synthesis; the source states none. The supported stopping states are
two. In the first, both forms stay offered under the rule, for as long as the
interface's owner chooses. In the second, the element alone, once the
requirement record authorises dropping the metadata form. Where the owner
takes the second, that record is due before the change that stops offering
the metadata form, and the transition is complete when that change is
released. A path party that reads a moved item's
metadata form, and does not read it in the payload, keeps reading it while
the form is offered, and the requirement record lists it; one that reads it in
the payload reads either form (Application step 5). The first stopping state
admits any mix of clients on the two forms; a later replacement of their
transport reaches the clients still on the metadata form (see the Forces). A second transport carries only the element, so the rule
never applies there. The temporary owner of the transition is the interface's
owner.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops the
provider accepting or returning a context item in the transport's metadata,
the published metadata form of the interface, and when a recovery stops it
accepting or returning an item in the context element, which was published
when it was first offered. It is mandatory even when every known client and
path party is inside the change or none is known, since the form was
published whoever currently uses it. Where both forms stay offered,
record that finding instead and leave the rest empty. Keep the record with the
campaign's requirement record, apart from the decomposition work, so that
dropping a form does not pass for a simplification.

- **Current promise:** the operations' acceptance and return of each item in
  the form to be dropped, the transport's metadata or the element, and what
  each path party does with it there.
- **Proposed revision:** the element alone, with each item's metadata form,
  and each path party's use of it, named as dropped; or, in the recovery, the
  metadata form alone, with the element and each party's use of it named as
  dropped.
- **Classification:** whether each dropped form is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Any still-published form needs its contract
  owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each known client that writes or reads the dropped
  form, and each path party that reads it; or the finding that none is known,
  which does not retract the promise.
- **Authorising owner:** the party who owns the interface's published
  contract, and the recorded decision. The branch stays a proposal until that
  decision exists.
- **Alternatives that keep the promise:** keep both forms under the dual-form
  rule; keep the item in the form to be dropped; or leave the design as it
  is. Register
  these as alternatives before the revision is chosen.

## Result

**Contracts.** Each target operation's request carries one context element
whose schema the interface's owner states, and each response carries the
response items in it. Each item keeps its meaning. The provider's operations
read the moved items from the element and from no other source, except under
the dual-form rule while the metadata form is offered. The transport binding
on each side carries the element as payload and represents none of its items.
Items that a party on the path must read and cannot read in the payload, and
the transport's own items, stay in the metadata; a path party that reads a
moved item reads it in the element, against the interface's schema. Where a
published form, the metadata form or the element, was dropped, the
requirement record names it and who authorised it.

**Preserved obligations.** Preserve each operation's behaviour on every value
of each moved item, including an absent or invalid one; each client's receipt
of the response items; and each path party's use of the items it reads, in
the metadata for those that stay there and in the element for moved items it
reads in the payload. A published form the provider stops offering, the
metadata form or the element, is dropped, not preserved, on the recorded
authorisation below.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Represent each moved item | Moved from the transport protocol's metadata convention to the interface owner's context element | The element's schema names each item; no target operation reads a moved item from the metadata once its form is dropped |
| Write each item into the request | Retained by each client: into the element for each client that has moved, against the interface's schema rather than the protocol's; into the metadata for each client still on that form while it is offered, which still knows the protocol's representation | Each moved client's requests carry the element; each client still on the metadata form is listed, and a transport change that replaces its transport reaches it; a change to an item's meaning reaches every client that writes it, and is counted, not credited as isolated |
| Read each item and act on it | Retained by the provider's operations, now from the element | Each operation replayed with each item absent, invalid and valid |
| Return the response items | Retained by the provider, now in the element, and in the metadata while that form is offered | Each client that read a response item receives it |
| Carry the context between client and provider | Retained by the transport binding, as payload it does not interpret | A second transport carries the element with no context mapping of its own |
| Keep an item's two forms in agreement while both are accepted | Introduced for the provider, under the dual-form rule, until the metadata form is dropped | A request whose two forms disagree receives the stated result |
| Give the moved items the handling their metadata form had in logs and stores | Introduced for the parties that log, store or display payloads; our synthesis | A credential in the element is redacted wherever the metadata form was |
| Serve each path party that reads an item | Retained for items that stay in the metadata. For a moved item the party reads in the payload, retained by that party, now from the element, whose schema it now knows, counted and not credited as isolated. For a moved item it does not read in the payload, retained while its metadata form is offered, then dropped for that party on the requirement record | The path inventory; each path party's function replayed on each form the message may carry |
| Offer the context element | Introduced by the provider when it is first offered, and published from then, whoever uses it. Retained while offered. Dropped only at a change that stops offering it, on the owner's recorded authorisation, with no preservation credit | The requirement record for the dropped element, dated no later than the change that drops it |
| Offer each item's metadata form | Assessed per item. Retained while offered. Dropped at the change that stops offering it, on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains | The consumer inventory; the requirement record for each dropped form, dated no later than the change that drops it |

**Costs and failure modes.** A party on the path that needed a moved item
loses it, or must parse the payload, decrypting and re-encrypting it where it
is encrypted (IRC). A facility that the transport or its libraries apply to
their own metadata, such as a standard authentication scheme, no longer acts
on the moved item. Credentials in the payload reach payload logs unless they
are redacted there. Every target operation's messages change, and each client
changes. During the transition there are two forms of each moved item and a
rule for their disagreement. By our reading, an element that bundles
unrelated items can become a catch-all that every operation carries.

## Check and recovery

Check **preservation** by replaying each operation with each moved item
absent, invalid and valid, in the metadata form, in the element and in both,
including two forms that disagree; by comparing each client's receipt of the
response items; and by replaying each path party's function on the path.
These are proposed checks, not results.

Check **improvement** by routing the named change. For a second transport,
confirm that no operation's context handling changes, and that it carries the
element with no mapping of its own. For a replacement transport, confirm the
same for the operations and for every client that writes the element, and
count each client still on the replaced transport's metadata form: it moves
to the element, or the replaced mapping stays for it, a retained burden rather
than a failure, and the metadata form is dropped there only under the
requirement record. For a change to an item, confirm that it lands on the element's
schema, the operations that read the item and the clients that write it,
counted rather than credited as isolated. Falsifiers include a transport
change that still needs a context mapping per transport in the operations or
in a client that writes the element; a path party that lost an item it
needed; a request carrying both
forms whose disagreement has no stated result; and an item moved that the
transport needs to handle the message. Both forms offered under the dual-form
rule, with any mix of clients on each, is a supported stopping state, not a
falsifier.

**Inverse/recovery.** The source names no inverse: "Undoing the content
encapsulation is possible, but our Interface Refactoring Catalog does not
contain an explicit inverse refactoring at present." (via the register,
CM-09). While the metadata form is offered, clients can move back to it.
That is client rollback only. The element was published when it was first
offered, whoever uses it, so the provider stops accepting or returning it only
under the requirement record, due before the change that withdraws it. After
the metadata form is dropped, moving an item back into the metadata is a
contract change for every client that writes the element, under the same
record. It is the inverse, where a party on the path must come to read the
item and cannot read it in the payload, or where the transport change that
justified the move is withdrawn.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | One transport carries the interface, its metadata convention has not changed, and no change to it is named |
| `alternative-to` regroup | Regroup the current units on each side that read or write the context metadata into one of them (unlinked) | Several current units on one side, such as operations that each parse the headers, each know the protocol's representation of the items; gather that knowledge in one existing unit, such as a request filter already in front of them, and compare its reach with moving the context. If each side already handles the metadata in one unit, record that structural fact |
| `alternative-to` | [Hide the metadata representation behind one owner per side](entry-hide-a-changeable-decision.md) | A party on the path must read the item, or every client can take one shared binding and the named change stays inside it, and that entry's predicate holds with the binding owner built into each party (its `no` branch); the context stays where the path reads it |
| `alternative-to` | [Put the caller's context behind a purposeful port in the provider](entry-purposeful-ports.md) | The named change reaches only the provider's operations and the clients' transport and convention stay as they are, and that entry's predicate holds for the provider's implementation; the published contract is unchanged |
| `composes-with` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | The metadata form is to be dropped, and that entry's predicate holds: offering the element beside the metadata form is the expand step, and dropping the metadata form is the contract step, with its owner and removal condition stated before the element is offered |
| `enables` | Replace or add a transport behind the unchanged interface (unlinked; register §5 screens Zimmermann's Replace Transport Protocol as a platform change behind an unchanged boundary) | The moved items were the part of the contract that depended on the transport; after the move, a transport change reaches no operation's context handling and no context handling of a client that writes the element. A client still on the metadata form is reached, and replacing its transport drops that form under the requirement record |
| `inverse-of` | Move the context back into the transport's metadata (named unlinked alternative; the source states none) | A party on the path must come to read the item and cannot read it in the payload, or the transport change that justified the move is withdrawn; a contract change for every client that writes the element |

## Evidence

**Origin.** Adapted from the *Interface Refactoring Catalog*'s Encapsulate
Context Representation, via the catalogue-moves register's CM-09. The routing
predicate, preconditions, near miss, cases, application steps, transition,
obligations and field structure are our synthesis. They are not quotations or
claims that the cited authors endorsed this entry. No source code, diagram or
long passage is reproduced, and the source's wording is not adapted.

| Claim | Support and limits |
|---|---|
| Context carried only in a protocol's headers is a condition worth changing | Stocker & Zimmermann's before-condition: "Technical metadata such as API Keys, session IDs, or other QoS properties … travel exclusively in the form of protocol headers.", with the smells "Quality-of-Service (QoS) fragmentation and dispersion" and "Tight coupling to a communication protocol" (IRC; full access). Via the catalogue-moves register, CM-09 (A: the authors' sample applications and writers' workshops). Supports the entanglement and the second and third signals |
| The move defines one context structure and carries it in the request and response payloads | "Design a data structure, the Context Representation, to represent the context information."; the register's summary that it is added to the request and response messages of the target operations; and the result, "application-level Metadata Elements are bundled and included in the payload of the response message." Via the register, CM-09 (A). Supports the mechanism, Application steps 3 and 4 and the Result's contracts |
| Context metadata has a representation in message payloads independent of the remoting protocol | Zimmermann, Stocker, Lübke, Zdun and Pautasso's [MAP Context Representation](https://api-patterns.org/patterns/structure/specialPurposeRepresentations/ContextRepresentation), public Problem/Solution, directly read on 6 October 2026 (A: pattern argument; book consequences unread), also summarised by the evolution register CE-01/MAP-27. Supports the existing mechanism, Application steps 3–4 and Result's context-element contract in general form. It does not establish this entry's header-only before-condition, named change, path-reader feasibility, preservation, dual-form rule or recovery. Its conversation-wide/local context distinction adds no field here. No efficacy or independent replication claim; this is related work with overlapping authors, not a second measured result |
| During the transition, clients choose between the two forms | "the refactoring allows clients to choose between the old and new ways of providing context information.", with the headers kept (via the register, CM-09; A). Supports the Transition field's first stopping state. The dual-form rule, and the requirement branch for dropping either published form, are our synthesis; the source states neither |
| An intermediary that routes on the context pays for an encrypted payload | The source's trade-off: if the payload is encrypted but an intermediary routes on the context, the move "might cause undesired decrypt/encrypt steps in the intermediary." (via the register, CM-09; A). Supports the path-reader precondition, the first contraindication and the near miss. The source offers it as a cost; making it a precondition that keeps an item in the metadata only where a path party cannot read it in the payload within its bounds and the payload's confidentiality is our synthesis. The source's cost does not decide the case of a party that can: that party reads the element |
| The source states no inverse | "Undoing the content encapsulation is possible, but our Interface Refactoring Catalog does not contain an explicit inverse refactoring at present." (via the register, CM-09, and its §4 inverse table; A). Supports the recovery and the unlinked `inverse-of` row |
| A transport can then be replaced behind the unchanged interface | By our reading of the smell "Tight coupling to a communication protocol", which the move removes for the moved items. Zimmermann's Replace Transport Protocol is a name only, which register §5 screens as a platform change behind an unchanged boundary. Supports the `enables` row and the improvement check; nothing read reports such a replacement |
| Reading the metadata as a representation that several parties must know; the item-scope, named-change, path-reader, restatement and preservation conditions; the routing answer; the Boundary effect by parties; the requirement trigger on publication; the near miss; and the obligations | New synthesis. The requirement branch applies the pattern settled by `seed-contract-weakening-k142`, as in `split-an-operation-on-its-dispatch-flag` |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The mechanism source is advocacy-level (A). No source read measures whether
carrying context in the payload pays off, or how often an intermediary needs
the context it carries.

**Distinctions.** [Hide a changeable decision](entry-hide-a-changeable-decision.md)
gives a decision one owner that the other parties consult or copy; its
predicate can hold beside this entry's, and the contraindications state what
chooses. Its data-transfer object at the API scale (the CM-07 disposition)
separates a message from the implementation's types, not from the transport.
[Put external mechanisms behind purposeful ports](entry-purposeful-ports.md)
moves the mechanism's knowledge into adapters inside the application, and its
recovery holds because the port was internal and no consumer sees it; this
entry changes a published contract that clients and path parties see. [Make
each part's inputs explicit](entry-make-inputs-explicit.md) turns temporaries,
threaded parameters, shared fields, globals and enclosing definitions' free
variables into declared inputs where a boundary is obstructed. A transport's
metadata is a declared channel of the transport, not one of those, so that
entry's predicate fails as written. [Place a function at the end
points](entry-place-a-function-at-the-end-points.md) moves a function whose
correctness only the ends can decide; its predicate needs a lower layer that
cannot complete the function. A header that carries an API key completes its
carriage, and the driver here is coupling to one protocol, so that entry's
predicate fails. [Keep protocols' message forms
disjoint](entry-keep-protocol-message-forms-disjoint.md) carries the alias
protocol independence for security protocols whose guarantees must hold in
composition; it concerns a different sense of independence and has no
relation here.

**Kinds considered.** The register proposed `shared-decision`: every
operation depends on how one transport represents context. This entry routes
only that key. `dependency-tangle` was considered, since the interface depends
on a lower layer's representation, but the dependency is not a cycle and is
not a hidden input in the vocabulary's sense; that question would not tell the
move from its inverse. `caller-obligation` was considered for the dispersed
items that clients set per operation, but clients write a representation, not
a protocol the interface makes them reconstruct. A reader who classifies the
case under either keeps that rationale and reaches this entry by key.

**What the source preserves.** Stocker & Zimmermann's API refactorings keep
the "feature set and semantics" but "can affect the API behavior as observed
by clients" (catalogue-moves register §8.1). This entry's preservation
conditions are its own and are narrower: each operation's behaviour on every
value of each item, each client's receipt of the response items, and each path
party's use of the items it reads, where it reads them. A published form the
provider stops offering, the metadata form or the element, is dropped, not
preserved.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-09, §1 (access and licences), §4
(inverse pairs), §5 (Zimmermann's Replace Transport Protocol, screened) and
§8.1. Access was full for the *Interface Refactoring Catalog*, through the
register; the quotations are the register's, which it checked against its
saved source texts. The catalogue is CC BY-ND, so nothing here adapts its
wording. The source's also-known-as string, "Add Context Metadata to Payload,
Extract QoS Information from Headers", holds a comma, so its two names are
separate aliases.

**Evolution evidence.** `evolution-context-representation-k502` merged CE-01
and its MAP-27 strand editorially. The public MAP Problem/Solution was read
directly; its mechanism is general-form support for the existing element and
payload fields only. The book's full consequences and the page's cited
experience reports remain unread. The page's alternative names describe a
broader context pattern, so none is an alias for this entry's complete
transport-to-payload move. No source wording or icon is adapted. The Grove repository record
`docs/catalogue-evidence/evolution-context-representation-k502.md`
retains access limits and locator mapping.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The source's sample applications remain source
evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned
admission session `message-context-in-payload-k245`. Author and admitter of
revision 2: `message-context-in-payload-k249`, integrating review
`message-context-in-payload-k248`. Both act under the repository owner's
commission for the catalogue's admission leaves (`catalogue-breadth-k20`).
Author and admitter of revision 3: the maintenance session
`publication-scoping-incidental-label-a-k552`, under the repository owner's
commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form. `shared-decision`
answers `either`, because the move changes at design time where the context is
represented, and each endpoint then reads it from the message it holds,
consulting no owner. Hiding's and purposeful ports' predicates were each read
as written and can hold beside this one; the overlaps are stated and chosen by
whether a party on the path must read the item and cannot read it in the
payload, with its owner's acceptance, and whether the named change must reach
the clients. The Boundary effect separates representing the
context from carrying the message, so the typed regroup row is present. The
`transition` field is triggered by a published interface with clients and
path parties outside the change; `requirement` by stopping offering an item's
metadata form, or a recovery's withdrawal of the element, triggered by
publication, not by the consumer inventory. The
session-affinity near miss tests the path-reader (preservation) condition, the
only clause it fails; the inventory-service contrast tests the named-change
(quality) condition. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text.
Substantive revision 3, by `publication-scoping-incidental-label-a-k552`,
repairs the requirement branch's Classification bullet under the guide's
Conditional fields rule: a still-published form labelled incidental needs its
contract owner's decision, only an evidenced never-published incidental choice
or an authorised revision lets the branch proceed, and an owed never-published
outcome still needs its accounting and approval for a drop. The branch's
publication trigger, Affected consumers, Transition, obligation rows and
recovery already key on publication and were read and left; the route, routing
answer, near miss, contrast and relations are unchanged, and no quotation was
added. Revision 2 had no recorded application, so no exposure is carried.
Substantive revision 2 reconciles the route, contraindications, Application,
Result, obligations and admission rationale with the predicate's path-reader
clause, so that a path party that can read an item in the payload reads it in
the element (review k248 F1); scopes the transport-change claim in the Forces,
obligations, improvement check and `enables` row to clients that write the
element, counting clients the Transition leaves on the metadata form (F2); and
extends the requirement branch, the Authority precondition, the obligations
and the recovery to a withdrawal of the published element (F3).
Editorial merge `evolution-context-representation-k502`, made on revision 2,
adds MAP Context Representation evidence for the unchanged mechanism,
Application and Result fields, and changed no claim. Its admission, by
`message-context-in-payload-k249`, is the historical admission of revision 2;
revision 3's own admission is the record above, and revision 2 had no
recorded application to carry. The external editorial record maps the old and new source
locators.
Consumers identify this text by its enclosing VCS commit or export digest.

**Agent premise.** The human-era premise is that a transport's metadata is
where developers and operators look for context, and that changing every
client's messages is costly to coordinate. An agent can rewrite each client's
context code cheaply, which lowers the cost of the move but not the cost of
the path parties that lose an item, or of the published form that must be
kept or authorised away. Whether agents read context more reliably from a
schema-stated element than from protocol conventions is a hypothesis for the
trials. The path-reader condition is a fact of the deployment, not of who
writes the code.

## Examples

**Invented positive case.** In the freight-booking API above, no gateway,
balancer or cache reads the three request headers: the provider checks the
key and logs the correlation identifier itself. The provider defines a
context element holding the API key, the correlation identifier and the
priority for requests, and the remaining quota for responses, and redacts the
key in its payload logs as it did in its header logs. It accepts both forms,
rejecting a request whose header and element disagree with a stated error,
and writes the quota to both. The queue interface carries the element only.
HTTP clients move at their own pace; the owner keeps both forms offered and
records that finding. Replaying each operation with each item absent,
invalid and valid gives the same results in either form, and adding the queue
changed no operation's context handling.

**Invented contrast.** An invented internal inventory service is called over
HTTP only, by three in-house clients, with an API key and a request
identifier in headers that no party on the path reads. The convention has not
changed in years, and no other transport is planned. The items could be
stated as an element, but moving them would change every client's messages
and buy nothing named. Unlike the near miss, which fails the path-reader
(preservation) condition, this case fails the named-change (quality)
condition. Leave the design as it is.
