---
id: replace-inheritance-with-delegation
substantive-revision: 4
title: Hold the superclass as a component instead of inheriting from it (replace inheritance with delegation)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [replace superclass with delegate]
conditional: [requirement, transition, checkability]
---

# Hold the superclass as a component instead of inheriting from it

Adapted from candidate CM-58 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Opdyke's thesis in full and Fowler's *Refactoring* through its cards, its
chapter 3 excerpt and first-edition summaries. Both are summarise-only; this
entry quotes only the register's quotations and adapts no wording. The cases
below are invented. They are not executions or results. Selection comes first:
read the route, its preconditions and the near miss before the application.
The [guide](guide.md) owns the vocabulary, questions and counter-move rules
that this entry answers to.

A subclass inherits from a superclass, and through inheritance it knows part
of the superclass's implementation: its protected state, its internal
operations, or which of its operations call which. Fowler: "Inheritance can
often lead to collusion. Subclasses are always going to know more about their
parents than their parents would like them to know." (via the register,
CM-58). The subclass also offers every inherited operation, including some it
should not. The move gives the former subclass a field holding its own
instance of the former superclass. The class uses that instance only through
its public operations and forwards those its clients need. Opdyke: "All
behavior inherited by the subclass/client from its superclass before the
refactoring will be delegated to a new component, which is an instance of the
old superclass." (via the register, CM-58).

Where the subtype relation, the extension interface and every inherited
operation or public field the move stops offering were never part of a
published interface, and every consumer that used them is inside the change,
the move keeps every promise. Where any of them is published, the move stops
the subclass delivering a published outcome, whether or not a known consumer
still uses it: publication and the current consumer inventory are different
facts. That branch earns no preservation credit, and proceeds only once its
[requirement change](#requirement-change) record is complete.

## Selection

**Entanglement.** An invented shipping library has a quote class that extends
a rate table. Quotes use the table's lookup, but clients can also call the
table's load, edit and save operations through any quote, which the quote's
owners never meant to offer. The quote's pricing reads the table's protected
row array directly. The table's owners want to index the rows, and every
change to the array must now be checked against the quote.

### Route: shared-decision

**Choose when:** A named subclass inherits from a named superclass and uses a
changeable part of the superclass's implementation (protected state, internal
operations, or which of its operations call which), so a change to that
implementation must be checked against the subclass; the subclass inherits
part of the superclass's interface that it should not offer, so its clients
need only the rest; each use the subclass makes of the superclass's
implementation can be served by a public operation of the superclass stated in
the superclass's own terms; the superclass can be instantiated on its own, and
neither its construction nor any superclass operation the subclass keeps
calls, directly or through the superclass's calls on itself, an operation the
subclass overrides, or hands its own identity to another party where the
subclass's was meant; and the subclass can hold an instance of the superclass
that no other party reaches, and consult it within its bounds. Check [the
preconditions](#conditions), especially the self-call, unwanted-interface and
substitution conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The before-conditions are Fowler's (Insider Trading, and the
interface half of the first-edition trigger for Replace Inheritance with
Delegation); the mechanism and the exclusivity condition are Opdyke's, via
the catalogue-moves register (CM-58). The unwanted-interface condition is
Fowler's trigger, and it negates his trigger for the inverse. Reading the
superclass's implementation as a representation that several parties know,
and the self-call, construction, identity and public-operation conditions,
are our synthesis.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The decision is the superclass's
implementation, and its owner is the superclass's code, which every instance
runs; a held instance is state, not a copy of the decision. The affected
parties are the subclasses that know that implementation. This move serves
one of them, which afterwards consults the superclass's code through the held
instance's public operations; other subclasses that keep inheriting still
know it and are listed as such. The move needs `yes`. The consultation is an
ordinary call on an object the subclass holds, so `no` is rare. It arises
where some use cannot be served through a public operation within the
subclass's bound; the predicate then fails for that subclass, and it keeps
the inheritance. The answer does not tell this move from its inverse,
replacing delegation with inheritance, since a forwarder also consults the
object it holds. The unwanted-interface condition in the predicate does.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Before, the subclass's owner owns one unit
whose instances carry the superclass's state as part of themselves, whose
code reads that state directly, and whose interface is whatever the
superclass offers. Afterwards, the superclass's state lives in a separate
instance with its own identity and lifetime, reached only through the
superclass's public contract, and the former subclass's interface is only
what it forwards or adds. The subclass's single responsibility for its
instances' whole state is separated across two objects, so the current-unit
regroup alternative is owed: fold the subclass into its superclass, where
nothing else uses the superclass, and compare (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: a change to a superclass's protected field or internal
  operation breaks a subclass, or must be checked against each subclass
  before it is made.
- `shared-decision`: a subclass's code reads its superclass's protected state
  or calls its internal operations, so the superclass's owners cannot change
  them without reading the subclass.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each use the subclass makes of the superclass's implementation is named, and a public operation of the superclass can serve it | Well-formedness | List every protected field, internal operation and call to the superclass's version that the subclass uses. Where the superclass offers no public operation for a use, add one in the superclass's own terms first, as its owner's change; that step is [hiding the decision](entry-hide-a-changeable-decision.md) and may be enough on its own (see the contraindications). A use that can only be served by exposing the implementation keeps the knowledge the move exists to remove |
| The superclass can be instantiated on its own | Well-formedness | The superclass is concrete and has a constructor the subclass may call. An abstract superclass, or one whose constructor only subclasses may call, needs a concrete, constructible form first, or the move does not apply |
| Neither the superclass's construction nor any kept superclass operation calls an operation the subclass overrides, or hands out its own identity where the subclass's was meant | Preservation | Trace the superclass's constructor and each operation the subclass keeps through the superclass's calls on itself. Where one reaches an operation the subclass overrides, the held instance will run its own version after the move, not the override. Where one registers the object with another party, compares identities, or tests equality against other instances of the superclass, that party or test will see the component, not the former subclass. Make the call or the identity explicit first, or keep the inheritance |
| The subclass inherits part of the superclass's interface that it should not offer | Quality | List the superclass operations its clients call through it, and name those it should not offer. Where clients call all of them and none is unwanted, the subclass would forward the whole interface, which is the inverse's trigger, and the only gain would be independence from the implementation, which [hiding the superclass's decision](entry-hide-a-changeable-decision.md) gives while the inheritance stays |
| Every inherited public field that consumers read or write through the subclass is named, and none is copied into the former subclass | Preservation | Search for reads and writes of each public field of the superclass through the subclass, its instances and its own subclasses. After the switch the field belongs to the held instance, so such an access is lost. Each consumer inside the change moves to an operation the former subclass offers, forwarding to the held instance; each outside it is migrated or dropped under the authority row below. Never keep a copy of the field in the former subclass: two copies of one state have no rule keeping them equal, and a write through one is lost to the other. By our reading, a language property that forwards both reads and writes to the held instance is a forwarder, not a copy |
| The held instance is exclusive to the former subclass | Preservation | Opdyke: "In order for refactorings involving aggregates and their components to be behavior preserving, each component must be exclusive to one aggregate object." Create the instance with the former subclass and never return or pass it out. Where another party must reach it, [make ownership exclusive](entry-make-ownership-exclusive.md) first or keep the inheritance |
| Every use of the subclass as the superclass, and every extension of it, is found | Well-formedness | Search assignments, parameters, collections and type tests that accept the subclass where the superclass is expected, and every subclass of the subclass that overrides a superclass operation, calls one of its protected operations, or relies on its calls on itself. Each inside the change is changed with it; each outside it shows that the subtype relation or the extension interface is published, for the authority row below. Finding none outside does not show the reverse |
| The subtype relation, the extension interface and the inherited operations and public fields the move stops offering may be dropped where published | Authority | Name the subclass's owner; for each of these elements, whether it is part of a published interface, from the interface's own statement rather than from the consumer search; and every known consumer outside the change that uses the subclass as the superclass, extends it, calls an inherited operation that will not be forwarded, or reads or writes an inherited public field. Where any element is published, the owner decides and the [requirement change record](#requirement-change) is completed first, even when no known consumer remains |

**Contraindications and alternatives.** If the subclass should keep offering
the superclass's whole interface, as a subtype its clients substitute and use
in full, and only its reach into the superclass's implementation is the
concern, keep the inheritance and hide that implementation behind operations
of the superclass's own: [hide a changeable
decision](entry-hide-a-changeable-decision.md). Where both apply, the choice
turns on the interface: hiding leaves the subclass offering everything it
inherits, and this move removes what it should not offer. If the superclass
calls operations the subclass overrides, and that variation is why the
subclass exists, delegation to a held instance would lose it; move the varying
operations into a delegate the superclass holds instead (a named unlinked
alternative; by our reading of its name, Fowler's Replace Subclass with
Delegate), or keep the inheritance. If the superclass has no user but this
subclass and the two change together, consider folding the subclass into the
superclass instead: that is [merging the units](entry-merge-units-that-change-together.md),
and that entry's whole predicate decides: at least one of its two-sided tests
met by a recorded observation or a stated scenario, the reason the units were
separated no longer holding, with no isolation, trust, scaling or
independent-ownership need keeping them apart, no other consumer depending on
them staying apart, and a merged unit that joins no larger coupled cluster. The
superclass having no other user bears on the consumer condition for the
superclass alone, and the two changing together is one test; neither shows that
the subclass's own users, the reason for the hierarchy or the cluster permit the
fold. If the
held instance would be shared with other parties, make its ownership
exclusive first, since Opdyke's preservation argument needs it.

**Near miss.** An invented drawing toolkit has a base widget whose render
operation lays out the widget and then calls its paint operation. A chart
widget extends it, overrides paint, reads the base's protected bounds, and
should not offer the base's editing operations. A designer proposes holding a
base widget and forwarding render. It looks like the entanglement, but the
held widget's render would call its own paint, not the chart's: the chart
would draw as a blank base widget. The distinguishing fact is the self-call
condition. The variation the chart adds is exactly the overridden call. Keep
the inheritance, or give the base widget a painter it holds and calls, which
is the variation move rather than this one.

**Forces.** The former subclass depends only on the superclass's public
contract, so the superclass's implementation can change without it, and
operations it should not offer stop being part of its interface. By the
sources' account the costs are forwarding operations to write (the inverse's
trigger), type requirements to recheck, and behaviour that may need copying
(Opdyke). By our reading they also include two objects where there was one,
each with its own identity, the loss of substitutability and of the extension
interface for consumers that used them, and self-calls that no longer reach
the former subclass. The held instance still carries all of the superclass's
data, so a subclass that did not want that data gains nothing on that count.

## Application

1. The designer lists the subclass's uses of the superclass's
   implementation, the superclass operations called through the subclass and
   those it should not offer, every read or write of an inherited public
   field through it, every use of the subclass as the superclass's type, and
   every subclass of the subclass; and, from the subclass's published
   interface, which of the elements the move will drop are published.
2. The superclass's constructor and each operation the subclass keeps are
   traced through the superclass's calls on itself, and any identity or
   equality they involve, against the subclass's overrides. A reached
   override or a meant identity is made explicit first, or the move stops.
3. Where a use has no public operation to serve it, the superclass's owner
   adds one in the superclass's own terms.
4. Consumers outside the change that use the subclass as the superclass,
   extend it, call an inherited operation that will not be forwarded, or
   read or write an inherited public field move off that use, or the
   requirement record drops it with the owner's decision. Each published
   element the move drops is recorded as dropped there, with that decision,
   even when no consumer used it. The subclass is unchanged meanwhile.
5. In one change, the subclass gets a field holding a new instance of the
   superclass, created with it and never handed out; its own code switches
   from inherited members to that instance's public operations; each
   inherited operation its clients call gets a forwarding operation, and no
   superclass field is copied into it; and the inheritance is removed. Within that change, new members are added before
   old ones are deleted, in Opdyke's order.
6. The designer checks that the former subclass names only public operations
   of the superclass and that nothing reaches the held instance but it.

**Transition (conditional field).** Consumers outside the change may call
inherited operations through the subclass, read or write its inherited public
fields, use it as the superclass, extend it, or hold stored instances whose
form includes the superclass's fields. No
state in which the subclass both inherits and holds an instance is
supported: inherited fields, operations that read another instance's fields,
equality, a second run of the superclass's constructor and any operation the
superclass adds later would all reach the unused inherited state. The
supported stopping states are the baseline, in which consumers outside the
change move off the elements the move will drop while the subclass stays as
it is, and the switched design. The temporary owner of the migration is the
subclass's owner. Its end condition is a consumer inventory showing no use of
the subclass as the superclass, no extension of it, no call on an inherited
operation that will not be forwarded and no access to an inherited public
field, except those the requirement record drops, and that record naming
every published element the move drops. Opdyke's add-before-delete order governs the steps inside the
switching change, not this consumer migration. Where instances are stored or
serialised with the superclass's fields, their stored form changes at the
switch. That is a state move with its own transition, and the switched code
must read the old form, or the stored instances must be converted, before
any switched instance is loaded.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move drops an
element of the subclass's published interface: its subtype relation to the
superclass, its extension interface, or an inherited operation or public
field it will not offer afterwards. It is mandatory even when every known
consumer of that element is inside the change or none is known, since the
promise was published whoever currently uses it. Where none of these elements
was published, record that finding instead and leave the rest empty. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that dropping an element does not pass for a simplification.

- **Current promise:** the subclass's published interface, including each
  inherited operation and public field and what it guarantees, whether
  consumers may use the subclass where the superclass is expected, and what a
  subclass of it may override or call.
- **Proposed revision:** the forwarded operations as the subclass's
  interface, with each operation not forwarded, each inherited public field,
  the subtype relation and the extension interface named as dropped.
- **Classification:** whether each dropped element is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Any still-published element needs its contract
  owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each known consumer that uses the subclass as the
  superclass, extends it, calls a dropped operation or accesses a dropped
  field, and whether it can use the superclass directly or the forwarded
  operations instead; or the finding that none is known, which does not
  retract the promise.
- **Authorising owner:** the party who owns the subclass's published
  interface, and the recorded decision. The branch stays a proposal until
  that decision exists.
- **Alternatives that keep the promise:** keep the inheritance and hide the
  superclass's implementation, or leave the design as it is. Register these
  as alternatives before the revision is chosen.

## Result

**Contracts.** The former subclass holds its own instance of the former
superclass, which no other party reaches, and uses it only through its public
operations. It offers the operations its clients need, some by forwarding. It
is not the superclass's subtype and has no extension interface from the
superclass. The superclass's implementation can change without the former
subclass while its public contract holds.

**Preserved obligations.** Preserve the observable result of every operation
the former subclass still offers, and every published element while it
exists. An inherited operation or public field it stops offering is not
preserved; it is removed or dropped, as below.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the superclass's state and its own rules | Moved from the inherited part of the subclass's objects to the held instance, still discharged by the superclass's code | The superclass's own checks, run on the held instance |
| Offer the inherited operations the subclass's clients call | Moved from inheritance to explicit forwarding in the former subclass | Each forwarded operation's results compared before and after |
| Know the superclass's implementation | Removed from the former subclass, which now names only public operations. Unchanged for the superclass's other subclasses, which still discharge it | A search of the former subclass for any superclass member that is not a public operation; the other subclasses listed |
| Keep any rule relating the former subclass's fields to the superclass's state | Unchanged for the former subclass, now discharged over two objects through public operations; sound only while the held instance is exclusive | The rule's cases replayed, and a review that the instance is never handed out |
| Keep the held instance exclusive | Introduced for the former subclass | A review that the instance is never returned, passed or stored elsewhere |
| Keep the forwarders in step with the superclass's interface | Introduced for the former subclass's owner: an operation the clients need, added later to the superclass, must be forwarded; operations added later are otherwise not offered | A check that each forwarder's target exists with the same meaning |
| Be usable where the superclass is expected, and extensible through it | Where never published and every user is inside the change, removed with those uses. Where published, dropped, on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains | The consumer inventory; the published interface; the requirement record where one was dropped |
| Offer the inherited operations and public fields the former subclass stops offering | Where never published and no consumer outside the change uses them, removed. Where published, dropped on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains. A public field is never kept as a copy | The consumer inventory, including field reads and writes; the published interface; the requirement record |

**Verification benefit (conditional field).** The local property is the
superclass's behaviour against its public contract, checked with no subclass
present. The former subclass's check assumes that contract, so a change to the
superclass's implementation that keeps its contract needs no recheck of the
former subclass; before the move, each such change had to be checked against
the subclass's uses and overrides. A rule relating the former subclass's
fields to the superclass's state stays joint over both objects and holds only
while the instance is exclusive, which is an assumption of that check. No
joint-extent counts or savings have been measured for this invented case.

**Costs and failure modes.** Forwarding operations must be written and kept in
step, and where clients use most of the interface they outweigh what the move
frees. One object becomes two with separate identities. Consumers that used
the subclass as the superclass, extended it, or read or wrote its inherited
public fields lose that use, and a published element is dropped even where
none is known. A kept
operation whose self-call reached an override silently stops reaching it. An
instance handed out makes the component shared, which Opdyke's preservation
argument excludes. Opdyke notes that type requirements must be rechecked and
that "Previously inherited behavior may need to be copied into one of the
classes." (via the register, CM-58); by our reading, a copy into the former
subclass brings back the implementation knowledge the move removes.

## Check and recovery

Check **preservation** by replaying each operation the subclass's clients
call, on the same inputs before and after the switch, including every kept
operation traced for self-calls, the construction path, and every operation
that compares, hands out or tests identity or equality. Stored instances are
loaded after the switch and compared. These are proposed checks, not results.

Check **improvement** with one change scenario to the superclass's
implementation that keeps its public contract, such as indexing a stored
collection: does the former subclass need a change? Falsifiers include a
former subclass that still reaches a superclass member that is not a public
operation, a kept operation whose self-call no longer reaches the behaviour it
used to, a held instance reachable from another party, a forwarder for every
superclass operation with none unwanted, a consumer outside the change still
using the subclass as the superclass, extending it, or reading or writing an
inherited public field at the switch without a requirement record that drops
that use, a copy of a superclass field kept in the former subclass, and a
published element dropped with no requirement record because no consumer was
found.

**Inverse/recovery.** Before the switch, nothing in the subclass has changed,
and consumers that moved off dropped elements may return to them. After the
switch, restoring the inheritance is the inverse: Fowler's first edition
names it Replace Delegation with Inheritance, for when "You're using
delegation and are often writing many simple delegations for the entire
interface." (via the register, CM-58). It restores the subclass's access to
the superclass's implementation. Stored instances written in the new form
move back by a state move of their own.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The superclass's implementation rarely changes, or the subclass is a subtype its clients substitute and use in full |
| `alternative-to` regroup | [Fold the subclass into its superclass](entry-merge-units-that-change-together.md) | Nothing uses the superclass but this subclass, and the two change together for one reason |
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | The subclass should keep offering the whole inherited interface; the concern is what it knows of the superclass's implementation, which the superclass can hide behind its own operations while the inheritance stays |
| `alternative-to` | Move the varying operations into a delegate the superclass holds (named unlinked alternative; by our reading of the name, Fowler's Replace Subclass with Delegate) | The superclass calls operations the subclass overrides, and that variation is why the subclass exists |
| `requires` | [Make ownership exclusive](entry-make-ownership-exclusive.md) | Only where the held instance would be reachable by another party: Opdyke's preservation argument needs each component exclusive to one aggregate |
| `inverse-of` | Replace delegation with inheritance (named unlinked alternative) | The former subclass forwards the whole interface and its clients use it as the superclass; restores the subtype and the knowledge of the implementation, structural only |

## Evidence

**Origin.** Adapted from Fowler's Replace Superclass with Delegate (first
edition: Replace Inheritance with Delegation) and Opdyke's aggregation
refactoring, via the catalogue-moves register's CM-58. The routing predicate,
preconditions, near miss, cases, application steps, transition, obligations
and field structure are our synthesis. They are not quotations or claims that
the cited authors endorsed this entry. No source code, diagram or long passage
is reproduced.

| Claim | Support and limits |
|---|---|
| Subclasses know more of their superclass's implementation than it would like, and that knowledge is a problem | Fowler: "Inheritance can often lead to collusion. Subclasses are always going to know more about their parents than their parents would like them to know." (*Refactoring* 2nd ed., ch. 3 Insider Trading; the publisher's excerpt, full access). Via the catalogue-moves register, CM-58 (A) |
| The move applies where the subclass uses only part of the superclass's interface | Fowler, first edition: "A subclass uses only part of a superclasses interface or does not want to inherit data." (one-line summary; "superclasses" is the source's). Via the register, CM-58 (A). The entry adopts the interface half; the data half is not delivered, since the held instance carries all the superclass's data |
| The subclass's inherited behaviour is delegated to a component that is an instance of the old superclass, and the services come from the component afterwards | Opdyke, §8.9 and §3.4.3 (full access): "All behavior inherited by the subclass/client from its superclass before the refactoring will be delegated to a new component, which is an instance of the old superclass." and "Before the refactoring, the services were inherited by the InodeSystem class; later, they were provided by its components." Via the register, CM-58 (T-style preconditions and a preservation argument; examples from real framework changes) |
| Each component must be exclusive to its aggregate; inside the refactoring, members are added before they are removed | Opdyke, §3.4.2, as quoted in the Conditions, and §8.5: "During refactoring, the new members of the component class are added before the old members are deleted from the aggregate class." §8.9 also states visibility conditions on the moved members, which the register summarises without quoting. Via the register, CM-58 (T). The register (§6) records that Opdyke gives no coexistence transition, since he requires preservation at every step |
| Type requirements must be rechecked, and inherited behaviour may need copying | Opdyke, §3.4.3: the register summarises the first and quotes the second, with no stated reason. Via the register, CM-58 |
| The inverse applies where the delegation forwards the entire interface | Fowler, first edition, Replace Delegation with Inheritance (p. 355; one-line summary). The pairing with this move is the register's inference from adjacent first-edition entries with opposite names (§4). Via the register, CM-58 (A) |
| A subclass reads its superclass's state directly (the second signal) | Ganesh, Sharma & Suryanarayana's Intimate Hierarchy: "This design smell arises when the subtype(s) directly access the state of supertype(s) [ADGN10]." (*Journal of Object Technology* 2013, which the register's table of sources gives as read in full, though the record labels this group of sources a summary; the bracketed key is the article's own citation). Via the catalogue-smells register, CS-11 (A). Our reading: it is consistent with the second signal, and no more. It states the access. It does not say that the state is protected or changeable, or what follows for the superclass's owners. The record gives no finding on this smell |
| **Recorded, not adopted as a signal:** a subclass that refuses what it inherits (Refused Bequest, Rebellious Hierarchy), with Fowler's grading and what was measured | The design-smell authors: "This smell arises when a subtype rejects the methods provided by its supertype(s)." (Rebellious Hierarchy, by our reading of the two smells that the record lists and does not assign; summaries of their book, no chapter read). Their review checklist looks for a derived method that rejects a base method by an empty body, an exception or an error value (the register's report). No signal here states a refusal. Our reading: a refused operation is one that the subclass shows it should not offer, which the unwanted-interface precondition asks to be named, and the sentence is consistent with that precondition, and no more. It is not added as a signal. The route also asks that the subclass use a changeable part of the superclass's implementation, which a refusing subclass need not do, so a refusal bears on one clause of the route and on no other. **Fowler's grading and remedy.** "Nine times out of ten this smell is too faint to be worth cleaning." (*Refactoring* 2nd ed., ch. 3 Refused Bequest; the publisher's excerpt, full access). He does not mind a subclass that refuses inherited implementations; for one that refuses the interface he names Replace Subclass with Delegate or Replace Superclass with Delegate, the second of which is this entry's alias. That is consistent with the alias and with the unwanted-interface precondition, and no more: the sentence shows no other clause of the route. A subclass that should offer everything it inherits fails the route's unwanted-interface clause, whatever it does with inherited implementations. **What was measured**, by kind. *Measured effect:* Sjøberg et al. 2013: "Refused Bequest was significantly associated with decreased effort.", for six hired developers on 298 files in four systems, after adjusting for file size and the number of changes; effort was measured per file (register §4.4). *Judged:* Palomba et al. 2014 put the smell among those whose perception depends on the case (the register's report; 34 subjects, 10 of them original developers). *Detection:* the design-smell authors' detector tests Broken Hierarchy by the absence of any overridden method, which the register calls a different symptom from broken substitutability, and gave one false positive in two detections on the project where it was checked (the register's report, which the record files under recognition; the record does not say who judged, and the register's §4.5 gives the detector's validation as against volunteers' manual findings on one project). *Acting on a smell:* Sjøberg et al.: "Our analyses indicate that refactoring classes with the 12 investigated code smells is unlikely to reduce effort." (register §6). That is an inference from effort on files where smells were detected, and no measurement of this move; it is adjacent evidence. These findings are about a smell for which this entry's route does not hold by itself, and they are cited neither for nor against its claims. Via CS-11 (A for the catalogues) |
| **Recorded, not adopted:** Fowler's grading as a contraindication; a read-only collection as a near miss | The catalogue-smells register proposes both. No contraindication is added: for a subclass that should offer everything it inherits, the route's unwanted-interface clause already fails, and the first contraindication, the baseline relation and the contrast already keep the inheritance for it. The near miss rests on a secondary source. Course notes on the design-smell book, which the register paraphrases, say that rejecting some methods can be a considered choice that avoids multiplying types, as in read-only collections, and that a method not yet implemented or an override emptied for performance may stay. The book was not read, and the register asks that such a field be checked against it first (its §8.1). The entry already keeps the inheritance, or counts a cost of removing it, in these fields: a clause of the route that fails, a use that no public operation can serve within the subclass's bound among them; a superclass that cannot be instantiated on its own; a self-call or an identity that is not made explicit first; an interface with nothing unwanted in it; a held instance that would be shared and is not first made exclusive; a published subtype relation, extension interface or inherited element that its owner has not decided to drop, or that is classified as a required outcome or a compatibility constraint; the first two contraindications; the near miss and the contrast; the baseline relation, and the baseline as a stopping state of the Transition field; the requirement record's alternatives that keep the promise; the recovery and the inverse relation, which restore the inheritance where the former subclass forwards the whole interface; and, in the Costs, forwarding operations that outweigh what the move frees where clients use most of the interface. The near miss was not tested further, since its source is secondary. The nearest field is the published subtype relation: by our reading a read-only collection is used where the collection's type is expected, and the move would drop that use. The baseline relation's second condition does not take it as written, since its clients cannot use it in full. The design-smell authors define a second smell, by our reading their Broken Hierarchy, as inheritance used wrongly where composition should be; that names the move's direction and shows no clause of the route. The evidence register's disposition for CS-11 lists what supports no field, and records for the maintainer that no route removes the operations of a subclass that only refuses them. Via CS-11 |
| The self-call, construction, identity, equality, instantiability, public-operation, type-use, extension, public-field and unwanted-interface conditions; the requirement trigger on publication rather than on the consumer inventory; the refusal of a mixed transition state and the stored-form ordering; the obligations; and the reading that a copy brings the knowledge back | New synthesis. The unwanted-interface condition restates the interface half of Fowler's first-edition trigger and negates his trigger for the inverse |
| The routing answer, boundary effect, near miss and requirement branch | New synthesis; the requirement branch applies the pattern settled by `seed-contract-weakening-k142`, as in `give-peers-a-higher-level-owner` |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Distinctions.** [Hide a delegate behind its
server](entry-hide-a-delegate-behind-its-server.md) keeps the server and its
delegate as they are, and stops clients navigating from one to the other; here
the subclass stops inheriting and becomes the holder of the delegate. [Hide a
changeable decision](entry-hide-a-changeable-decision.md) restates an owner's
interface so that no party knows the decision; it can hide the superclass's
implementation while the inheritance stays, is the alternative where the
subclass should keep its whole interface, and is enabling work here where a
use has no public operation. [Make ownership
exclusive](entry-make-ownership-exclusive.md) is this move's prerequisite
where the held instance could be shared. Opdyke's stated alternative where an
instance's state changes in a way that violates its subclass's invariants
moves the varying behaviour into a component class (§7.10.1, in the
register's words through its CM-06, which reads it as CM-58). That the
superclass holds that component, so the direction is the opposite of this
move's, is our reading. By our reading of its name, Fowler's Replace Subclass
with Delegate is that direction too; the register gives its name only. The
variants survive there as components, so it is a variation move: recorded
here as an unlinked alternative, and not adopted. Opdyke's component, which
starts from conditionals, is the component placement of [replacing type
dispatch with variant units](entry-replace-type-dispatch-with-variant-units.md);
the unlinked row starts from an existing hierarchy, with no site testing a
variant set, which that entry's predicate needs, so it stays unlinked.

**Kinds considered.** The register proposed `dependency-tangle`, since a
subclass depends on its parent's internals. This entry routes only
`shared-decision`, because the entanglement is that key's: several parties,
the superclass and each subclass that uses its implementation, must know one
changeable representation. Fowler's statement of the problem is that
knowledge. The `dependency-tangle` question, whether the obstructing
dependency lies on a cycle, does not fit. A subclass depends on its
superclass, and the superclass's behaviour depends on the subclass only
through dispatch to operations the superclass itself declares, which is not a
dependency on the subclass. A reader who counts that dispatch as a cycle
meets exactly the case where the self-call condition fails. Otherwise the
answer is `no`, which describes a precondition, not the concern. Neither
question tells the move from its inverse; the unwanted-interface condition in
the predicate does. A reader who classifies the instance as
`dependency-tangle` keeps that rationale and reaches this entry by key.

**Recorded, not adopted.** Beck's "Flag field <-> delegate" (the *Tidy
First?* draft list; name only), which the register lists here, names a flag
field replaced by a delegate. By our reading that is a variation move, since
the flag chooses between behaviours, and nothing in the name concerns
inheritance. Fowler's Replace Subclass with Delegate is the alternative
above, with Opdyke's component for varying behaviour. Opdyke's name for the
refactoring, capturing aggregations and reusable components, gives no alias:
he motivates it by a whole-part relationship that is "sometimes not obvious
until implementation is underway." (§3.4), not by a subclass knowing its
superclass's implementation, which the route requires. A key lookup would
lead a reader modelling a whole-part relationship to a predicate they may not
meet.

**What each source preserves.** Opdyke's refactorings preserve behaviour at
every step, under preconditions he states formally, and he states that "The
practical utility of this approach is not known." (via the register, §1).
Fowler's refactorings preserve observable behaviour (register §8.1). This
entry's preservation conditions, the self-call, construction and identity
condition and exclusivity, are stated for the move as a whole. The
catalogue-smells register's record for CS-11 describes a smell and how its
sources grade it, and states no preserved property. Fowler's remedy for a
refused interface is cited with his condition and by its names; his
refactorings preserve observable behaviour, as above.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-58, CM-06 (Opdyke's alternative for
a changing state, §7.10.1, which the register reads as CM-58 and this entry
reads as the opposite direction), §1 (access and licences), §4 (inverse
pairs), §5.1 (Opdyke's low-level refactorings, which this one composes), §6,
§7 and §8.1. Access was full for Opdyke's thesis, and summary for Fowler's
cards and first-edition summaries, with the chapter 3 excerpt in full, all
through the register. The quotations are the register's, which it checked
against its saved source texts. Both sources are summarise-only; the
quotations are short and attributed, and nothing adapts their wording. The
catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-11,
with the register's §1, §4.3, §4.4, §5.3, §6, §8.1 and §9. Its access was
full for the publisher's excerpt of Fowler's chapter 3 and for Ganesh et
al.'s article; summaries for the design-smell book, of which no chapter was
read; and open for the studies. The quotations are the register's, which it
checked against its saved source texts. Palomba et al.'s finding, the review
checklist's test and the detector's figure are the register's report, and
none is a quotation. Every source quoted is summarise-only, and each is
briefly quoted or paraphrased; Jerzyk & Madeyski's entry text, which
register §1 lists as adaptable, is not used. The catalogue-moves register's
CM-58 lists the Refused Bequest passage of Fowler's chapter 3 among its
sources and quotes nothing from it. Fowler's grading of the smell is also
evidence in `unify-variants-into-a-general-unit`, through that register's
CM-05. Refused Bequest, Rebellious Hierarchy, Broken Hierarchy, Convenience
Hierarchy and Intimate Hierarchy name a situation, not this entry's
mechanism, so none gives an alias. The course notes' exceptions are
secondary and are paraphrased. What was not adopted, and the record's other
sources, are listed in the evidence register's disposition for CS-11.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. Opdyke's framework examples remain source evidence
only.

**Admission record.** Revision 1's author and admitter was the commissioned
admission session `test-seams-inputs-and-delegation-k219`. Revision 2's
author and admitter is `test-seams-inputs-and-delegation-k222`, integrating
review `test-seams-inputs-and-delegation-k221`. Both acted under the
repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Revision 3 by the maintenance session
`publication-scoping-incidental-label-b-k553`, its author and admitter, under
the commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Revision 4 by the maintenance session
`merge-imperative-a-k578`, a child of `merge-inverse-whole-predicate-k242`,
its author and admitter, with no review leaf, under the same commission.
Independence: **self-admitted** — each revision's
author and admitter are one session, so admission supplies no independent
support.
Rationale: the full entry was read against the entry form. `shared-decision`
answers `yes`, because the move needs the subclass to consult the superclass's
code through the held instance's public operations; the answer does not tell
the move from its inverse, and the unwanted-interface condition does. The
Boundary effect separates the instances' state across two objects, and the
typed regroup alternative is present. The `transition` field is triggered by
consumers outside the change and stored instances; `requirement` by the
branch that drops a published subtype relation, extension interface or
inherited operation or public field, triggered by publication, not by the
consumer inventory; `checkability` by the claim that the
superclass's implementation is checked against its contract alone, which
names what stays joint. The drawing-widget near miss tests the self-call
(preservation) condition. That is a different fact from the contrast, which
tests the unwanted-interface (quality) condition. The evidence register holds
the record.

**Revision record.** Substantive revision 4, by `merge-imperative-a-k578` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material:
the contraindication said that where the superclass has no user but this
subclass and the two change together, the subclass is to be folded into the
superclass by merging the units. It now takes those facts as signals, lists
that entry's whole predicate, and says that the superclass having no other user
bears on the consumer condition for the superclass alone and that neither fact
shows that the subclass's own users, the reason for the hierarchy or the
cluster permit the fold. The typed regroup row, which only nominates the
regroup, the Boundary effect, routes, preconditions, near miss and other
relations were read and left, and no quotation was added. Revision 3 had no
recorded application, so no exposure is carried. Substantive revision 3 follows revision 2, which integrates review
`test-seams-inputs-and-delegation-k221`. F1: the requirement branch, the
introduction, the authority precondition, Application step 4, the transition's
end condition and the obligation rows no longer treat an empty consumer
inventory as keeping a published promise; a published subtype relation,
extension interface or inherited element is recorded as dropped whether or
not a known consumer remains, as the guide's conditional-field rule requires.
F2: inherited public fields join the inventory, the switch, the transition,
the requirement branch, the obligations and the falsifiers, under a new
precondition that forbids copying a field into the former subclass; the
preserved result is scoped to the operations the former subclass still
offers. The positive case now states that the quote's inheritance was not
published. Revision 1 was the first admitted text. Consumers identify this
text by its enclosing VCS commit or export digest. Revision 3, by
`publication-scoping-incidental-label-b-k553`, repairs the requirement
branch's Classification bullet under the guide's Conditional fields rule: a
still-published element labelled incidental needs its contract owner's
decision, only an evidenced never-published incidental choice or an authorised
revision lets the branch proceed, and an owed never-published outcome still
needs its accounting and approval for a drop. Revision 2's publication-keyed
field, Transition end condition, obligation rows and falsifiers were read
whole and left, and no quotation was added. Revision 2 had no recorded
application, so no exposure is carried. An editorial change by
`variation-type-dispatch-k232` named the now-admitted
replace-type-dispatch-with-variant-units (the register's CM-06) in
Distinctions as the home of Opdyke's component for varying behaviour, and
recorded why the unlinked subclass-to-delegate row stays unlinked; no claim
changed. An editorial change by `smells-dispatch-and-inheritance-k321`
merged the catalogue-smells register's CS-11 as evidence, with no alias,
signal, contraindication, near miss, route or relation. Ganesh et al.'s
Intimate Hierarchy is consistent with the second signal, and no more. A
subclass that refuses what it inherits is recorded as not adopted as a
signal, with Fowler's grading and remedy and what two studies found of the
smell. A contraindication from that grading and a read-only collection as a
near miss are recorded as not adopted. No claim changed.

**Agent premise.** Two human-era premises sit under the sources. Fowler's
trigger for the inverse is the labour of "writing many simple delegations";
an agent writes forwarders cheaply, but they still have to be read and kept in
step, so whether the inverse's trigger weakens is a hypothesis for the trials.
Collusion costs a reader who must understand the superclass's implementation
to change the subclass; for an agent, that is context loaded with every
change, and whether bounding it to the public contract helps is also a
hypothesis. Whether a kept operation's self-call reaches an override is a
semantic fact of the code, and does not change with who edits it.

## Examples

**Invented positive case.** In the shipping library above, the table's owners
first add a public operation that returns the rate for a weight band. The
quote class is internal to the library: its published interface is the
quote's own pricing operations, not its inheritance from the rate table. A
consumer inventory finds no code that passes a quote where a rate table is
expected, no subclass of the quote, no client that calls load, edit or save
through a quote, and no read or write of the table's public currency field
through one. Neither the table's constructor nor its lookup calls
anything the quote overrides. In one change the quote gets a field holding its
own rate table, created with the quote; its pricing calls the new operation
instead of reading the rows; it forwards lookup; and the inheritance is
removed. The table's owners then index the rows without touching the quote,
and recorded quotes price the same before and after.

**Invented contrast.** An invented audit log extends a list of entries and
adds an audit stamp to each append. Its clients append, iterate, filter, sort
and remove through it, and every operation the list offers is one a log
should offer. Its only reach into the list is one protected counter it reads.
Holding a list would mean forwarding the whole interface, with nothing
unwanted to drop. Unlike the near miss, no self-call is at issue; this tests
the unwanted-interface condition. The list's owner adds a public operation
for what the counter gave, which is hiding the decision, and the inheritance
stays.
