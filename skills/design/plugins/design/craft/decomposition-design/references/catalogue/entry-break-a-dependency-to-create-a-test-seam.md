---
id: break-a-dependency-to-create-a-test-seam
substantive-revision: 4
title: Break a dependency to create a test seam before changing the code (seams)
kind: enabling
entanglements: [dependency-tangle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [test seam]
conditional: [requirement, transition, checkability]
---

# Break a dependency to create a test seam before changing the code

Adapted from candidate CM-57 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Feathers's *Working Effectively with Legacy Code* through its open chapters 1
and 4, its contents, preface, introduction and index, his 2002 paper and his
2009 slides. The book is summarise-only, and its technique chapters were not
read. This entry quotes only the register's quotations, states no technique's
steps, preconditions or pitfalls, and names the techniques only through the
register's grouping of them. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its
preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules that
this entry answers to.

Feathers's seam is "a place where you can alter behavior in your program
without editing in that place", and each seam has an enabling point, "a place
where you can make the decision to use one behavior or another." (ch. 4, via
the register, CM-57). The move makes such a place at a dependency that stops
a unit being checked, so that a check can substitute the dependency while
production keeps its current behaviour. Its purpose is the check, and the
check's purpose is a change: the book's dependency-breaking techniques "are
special in that they are meant to be done without tests, in the service of
putting tests in place." (Introduction). The move creates a check boundary,
not a component boundary. The unit still depends on what it depended on, and
restating that dependency is a later move, made under the check.

## Selection

**Entanglement.** A unit of existing code is to change, and no check covers
it. It cannot be run in a check without a dependency that is slow, external
or hard to build, because it fixes that dependency in a construct a check
cannot replace: it constructs the dependency itself, calls it through a
static or non-overridable operation, or reaches it through a global or a
singleton. The change cannot be checked, and nor can the change that would
restate the dependency in the unit's own terms: that is the same unchecked
edit, only larger. Feathers: "One of the biggest challenges in getting legacy
code under test is breaking dependencies." (ch. 4, via the register, CM-57).

### Route: dependency-tangle

**Choose when:** A named unit of existing code is to change, and no current
check protects the change; the unit cannot be run in a check because a named
dependency is fixed in a construct the check cannot replace (a construction
inside the unit, a static or non-overridable call, or a reference to a global
or singleton), and that dependency is a collaborator the unit constructs or a
service it calls, not a value it reads; restating the dependency in the
unit's own terms is itself a change that no current check protects; and a
seam can be made at that construct, by edits small enough for review or the
compiler to establish that they preserve behaviour, such that every path from
the unit and its callees to the dependency passes through it and the current
behaviour stays the production choice. Check [the
preconditions](#conditions), especially the single-path, production-choice
and protection conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The seam, its enabling point, the purpose of putting checks in place
before a change, and the edits made without tests are Feathers's (ch. 4 and
the Introduction, via the register, CM-57). The list of constructs follows
his 2009 slides. The protection condition, which decides whether this move
or a direct restatement of the dependency comes first, the single-path
condition and the production-choice condition are our synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `dependency-tangle` question asks whether the
obstructing dependency participates in a cycle. The seam applies in both
cases. Off a cycle it admits the check. On one, the dependency the unit
constructs also calls back into the unit: the check substitutes the
dependency, the cycle stays in production, and a move that breaks it can then
be made under the check. Applicability therefore implies neither answer. The
answer does not tell this move from [inverting the
dependency](entry-invert-a-dependency.md) or [making inputs
explicit](entry-make-inputs-explicit.md), which are also `either`. The
collaborator-or-service condition in the predicate excludes making inputs
explicit: it fails where the obstruction is a value the unit reads. The
protection condition does not exclude inversion, whose predicate asks
nothing about checks, so both can apply to one unit; it orders them. Where
the checks that exist protect the restatement, this predicate fails and the
restatement is made directly. Where they do not, this move comes first and
the restatement follows under its check (see the contraindications).
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent on where the production choice sits.
Where the unit keeps making it, no responsibility changes owner in
production. Examples are a previous constructor or operation that stays and
supplies the current dependency, an operation made overridable whose own body
is the production behaviour, and a global that keeps its value unless a check
sets it. The enabling point adds a second chooser that only checks use, and
the unit still knows the dependency's own interface. Where production callers
must now supply the dependency, constructing it leaves the unit for those
callers: a responsibility currently under one owner is separated, and the
current-unit regroup alternative is owed (see [Relations](#relations)). An
undecided placement reserves the counter-move.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `dependency-tangle`: a change to a unit is deferred, or made without a
  check, because the unit cannot run in a check without a database, file,
  network service, long computation or other dependency it reaches itself.
- `dependency-tangle`: a test-unfriendly feature ("File IO, database access,
  long computation, message sink to external lib, etc") sits inside a
  test-unfriendly construct ("Static method, non-virtual function,
  constructor, static initializer blocks, new expressions, singletons, special
  generics cases"), which Feathers's 2009 rule "Never Hide a TUF within a TUC"
  forbids (via the register, CM-57).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The change wanted, the unit, the dependency that obstructs its check and the construct that fixes it are named, and the dependency is a collaborator the unit constructs or a service it calls | Well-formedness | Name each. Where the obstruction is a value the unit reads from a temporary, field, global or enclosing scope, the case is [making the input explicit](entry-make-inputs-explicit.md), whose preservation conditions apply to it |
| Every path by which the unit and its callees reach the dependency passes through the seam | Well-formedness | Trace each construction, static call, global or singleton reference and callee that reaches the dependency. A path that bypasses the seam keeps the check reaching the real dependency. Make a seam on that path too, or the check does not establish what it claims |
| The production choice at the enabling point is the current behaviour, made at the same point in execution | Preservation | A previous constructor or operation kept for production supplies the dependency the unit used, created when and from what the unit created it; an operation made overridable keeps the code it replaced as its own body; a global or singleton keeps its value unless a check sets it. A default created at another time, or from other data, changes behaviour |
| Each edit that creates the seam can be shown to preserve behaviour without a check of the unit | Preservation | No check yet protects the edit. Keep each edit small enough that review or the compiler establishes that it preserves behaviour. Where one is not, get a coarser check first, such as a recorded run of the program through the unit, and leave the unit as is until then |
| The choice made at the enabling point reaches only what the check means to substitute | Preservation | A setter on a global or singleton changes the choice for every reader while it is set. The check restores the production choice, and no reader outside the check runs while it is set. Otherwise place the enabling point where the choice is local to the unit, such as a parameter |
| No production path chooses other than the current behaviour at the enabling point | Preservation | Search for production calls of a new setter, production overrides of an operation made overridable, and production callers that pass something new to a new parameter. Each one found is a change of behaviour, not a seam |
| A substitute used in a check agrees with the real dependency on every operation the unit uses, for the behaviour the check claims | Preservation | A check against a substitute establishes the unit's behaviour with that substitute only. Name the operations, results and failures the unit relies on, and compare the substitute with the real dependency on them, or confine the claim to the substituted composition |
| Restating the dependency in the unit's own terms cannot be made under the checks that exist | Quality | Name the restatement and the checks that cover the unit. Where they already protect it, or its edits are themselves small enough for review to establish, the seam adds a temporary substitution point for nothing; make the restatement directly (see the contraindications). An unsupported claim that no check protects it makes this a probe |
| The unit's owner is known, and whether the seam weakens a published promise is decided from the published interface | Authority | Name the unit's owner and the owner of the change the check protects. For a setter on a global or singleton that consumers outside the change reach, or an operation of theirs made overridable, decide from its published interface, not from a consumer search, whether consumers were promised that its value, its single instance or its behaviour is fixed. Where they were, the owner decides and the [requirement change record](#requirement-change) is completed first, even when no known consumer relies on the promise. Withdrawing a published enabling point, such as a parameter form kept as the final state, needs the same decision and record |

**Contraindications and alternatives.** This move does not compete with
the restatements below; it can precede them. Their predicates do not ask
whether a check protects them. Inversion's, for instance, asks for a policy,
an abstraction in the policy's terms, a detail that can implement it, and a
real variation or check scenario. So a unit with no check and a
collaborator it constructs can satisfy both. The protection condition is
then a sequencing rule: where no current check protects the restatement,
make the seam, check the unit, and make the restatement under that check
(the `enables` row). If the checks that exist already
protect restating the dependency in the unit's own terms, make the
restatement directly: [invert the dependency](entry-invert-a-dependency.md)
onto an abstraction the unit owns, [put an external mechanism behind a
purposeful port](entry-purposeful-ports.md), or, where the decision can
become values, [separate the calculation from the
effects](entry-separate-calculation-from-effects.md). If what obstructs the
check is a value the unit reads rather than a collaborator it constructs or a
service it calls, [make the input explicit](entry-make-inputs-explicit.md). If
the dependency is pervasive and no seam in the program text reaches every
path, Feathers reserves seams outside the program text for that case: "I like
to reserve preprocessing seams and link seams for cases where dependencies are
pervasive and there are no better alternatives." (ch. 4, via the register,
CM-57). The register screens those as instruments, not moves (§5), so they
are a named unlinked alternative here. If nothing in the unit is to change,
leave it as it is: the seam's only purpose is to protect a change.

**Near miss.** An invented invoicing renderer opens its own database
connection in its constructor, and a formatting change is wanted. A designer
adds a constructor parameter for the connection, keeps the previous
constructor to open the real one, and passes an in-memory substitute in a
new check. It looks like the move, but the renderer calls a currency helper
that obtains a connection of its own through the connection factory's static
operation, so the check still reaches the real database whenever an invoice
has a foreign currency. The distinguishing fact is the single-path condition:
a callee reaches the dependency without passing through the seam. Make a
seam on the helper's path too, or confine the check to invoices the helper
does not touch and say so.

**Forces.** The seam admits a check before a change with the least editing,
which Feathers advises for the worst code: "in particularly nasty legacy
code, often the best approach is to do what you can to modify the code as
little as possible when you are getting tests in place." (ch. 4, via the
register, CM-57). It changes nothing the unit depends on, so the design gains
only the check. A substitute must agree with the real dependency, and some
seams weaken a promise to make a check possible. Feathers's 2009 slides
accept that cost for a time and no longer: "You may not be able to avoid hacks
when first getting a system under test, but you are better off when you
eventually refactor to make your test seams explicit" (via the register,
CM-57). The same slides state the prevention, "Never Hide a TUF within a
TUC".

## Application

1. The designer names the change wanted, the unit, the dependency that stops
   the unit being checked, the construct that fixes it, and every path from
   the unit and its callees to it, and records that no current check
   protects the change or the restatement.
2. The designer chooses where the enabling point goes. It can be a parameter
   of the unit's constructor or operation, with the previous form kept to
   supply the current dependency. It can be an operation of the unit, holding
   the call to the dependency, that a checking subclass overrides. Or it can
   be a setter on the global, singleton or field through which the unit
   reaches the dependency. By the register's grouping, not by the techniques'
   own text, Feathers's parameter, override and global-weakening techniques
   are these three placements. A parameter keeps the choice local to the unit
   and stated in its interface; a setter's choice reaches every reader.
3. The implementer makes the seam in edits small enough to review, keeping the
   production choice, and confirms that every path passes through it.
4. The check substitutes the dependency at the enabling point and covers the
   behaviour the change touches. Its owner records the operations on which
   the substitute is claimed to agree with the real dependency.
5. The seam's owner records whether the seam is kept or temporary, and, for a
   temporary one, its retirement owner and the restatement whose landing
   makes retirement due (see the transition).
6. The wanted change is made under the check. A later change, also under
   the check, restates the dependency in the unit's own terms; the checks
   then move to the restatement and the seam is removed, as the `enables`
   relation to inversion describes.

**Transition (conditional field).** Consumers outside the change may call the
unit's constructor or operation, extend the unit, or read the global or
singleton the seam makes settable. A new parameter comes with the previous
constructor or operation kept, supplying the current dependency, so no
consumer has to move. The supported stopping states are three. The first is
the baseline. The second is the seam in place, with the production choice
unchanged and checks using the enabling point. The third follows retirement:
the dependency is restated in the unit's own terms under the check and the
seam removed, or the seam is kept under a contract its owner states for
the enabling point. Which seam is temporary is our
synthesis: the register records temporariness for the whole technique
catalogue only (the 2009 slides), and this entry claims none per technique. A
seam is temporary where production code could use its enabling point to
choose other behaviour under no stated contract, as with a setter on
something the unit fixed, or an operation made overridable only for checks.
Its temporary owner is the owner of the change it protects, who also
names the restatement that is to retire it. Retirement becomes due when that
restatement has landed under the check, which is observable before anything
is removed. The retirement is then done in order: the checks move off the
setter or the overriding subclass to substitute at the restatement's
abstraction, and the enabling point is removed. Retirement is complete when
the enabling point is gone. The second stopping state holds while the
restatement is named and not yet landed; once it has landed, a temporary
seam left in place is an unfinished retirement, not a stopping state. A
temporary seam is kept only by giving up the property that made it
temporary: its owner states, in the unit's interface, a contract for the
enabling point, saying what production may choose there and who may choose
it. That makes it an explicit test seam and no longer temporary. Where that
contract weakens a published promise, the requirement record is completed
first. A reason alone does not keep a setter, or an operation made
overridable only for checks. A parameter stated in the unit's interface,
with its production default, already has such a contract and may be the
final state by decision; the substitute's agreement obligation then stays
owned. Retiring a previous constructor or operation that consumers outside
the change could call drops a published operation. That is not part of this
move, and its owner records the drop in the campaign's requirement record
first, even when no known consumer remains. The same holds for an enabling
point published outside the change, whether it is a parameter form the owner
stated in the unit's interface or any enabling point consumers outside the
change could call, set or override: the retirement above ends a seam that no
one outside the change was offered, and removing a published one drops it
whoever has moved off it.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the seam's
enabling point weakens a published promise, and on the branch that withdraws
an enabling point published outside the change. Weakening happens with a
setter on a published global or singleton whose consumers were promised a
fixed value or a single instance, and with a published operation made
overridable whose consumers were promised its behaviour for every instance of
the unit's type. It is mandatory whether or not a known consumer relies on the
promise, since the promise was published whoever uses it now. A new parameter
with the previous form kept drops nothing when it is added; withdrawing it
later drops it. Where no such promise was published and no published enabling
point is withdrawn, record that finding instead and leave the rest empty. Keep the record with the
campaign's requirement record, apart from the decomposition work, so that a
weakened promise does not pass for a seam.

- **Current promise:** what the global, singleton or operation promised
  every consumer, and where that promise is published; on a withdrawal, the
  published enabling point's contract.
- **Proposed revision:** the promise as the seam leaves it, such as "fixed
  unless a check sets it", and how use of the enabling point is confined to
  checks, if it is; on a withdrawal, the enabling point no longer offered.
- **Classification:** whether the promise is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Any still-published promise needs its contract
  owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each known consumer that relies on the promise, or
  the finding that none is known, which does not retract it.
- **Authorising owner:** the party who owns the published interface, and the
  recorded decision. The branch stays a proposal until that decision exists.
- **Alternatives that keep the promise:** a parameter placement, a seam
  outside the program text, or leaving the unit as it is. Register these as
  alternatives before the revision is chosen.

## Result

**Contracts.** In production the unit behaves as before, with the current
dependency chosen at the enabling point. A check chooses a substitute there.
The unit still knows the dependency's interface and, where it keeps the
production choice, its construction.

**Preserved obligations.** Preserve the unit's observable behaviour in
production, including when the dependency is created, and every published
promise not recorded as dropped.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Choose the dependency's implementation in production | Unchanged in the unit where it keeps the production choice; moved to production callers where the placement makes them supply it | A search of production paths to the enabling point, finding only the current dependency, supplied by the retained previous form, the unit's own body or the named callers |
| Choose a substitute for a check | Introduced for the check's owner, at the enabling point | The check fails if it reaches the real dependency |
| Keep substitutes in agreement with the real dependency | Introduced for the check's owner, for the operations the unit uses | The same operations run against the substitute and the real dependency |
| Keep production from choosing other than the current behaviour through the enabling point | Introduced for the seam's owner while the seam exists | A search for production setter calls, production overrides and production values passed, each found to supply the current dependency, created when and from what the unit created it |
| Restore the production choice after each check, for a setter | Introduced for the check's owner | A read of the global or singleton after each check |
| Retire a temporary seam | Introduced for the owner of the change it protects | Once the restatement has landed, checks moved off the enabling point and the enabling point removed, with the requirement record first where it was published outside the change; or, to keep it, its contract stated first |
| Know the dependency's interface | Unchanged in the unit; the move hides no decision and moves no knowledge away from it | A search of the unit for the dependency's types and operations |
| Deliver a published promise the seam weakens | Where published, dropped on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains | The published interface; the requirement record |
| Offer an enabling point published outside the change | Kept; dropped on withdrawal, on the owner's recorded authorisation, whether or not a known consumer remains; nothing is dropped where it was never published, on evidence | The interface it appears in; the requirement record |

**Costs and failure modes.** The unit's structure is unchanged, so the move
repays itself only through the change it protects. A substitute more
permissive than the real dependency lets a check pass while the real
composition fails. A check through a testing subclass runs the unit with one
operation replaced, so that operation itself stays unchecked. A setter left
reachable in production, or an override point production later uses, turns
a seam into an unrecorded change of behaviour. A temporary seam left in place after its
restatement lands, or kept for a reason with no stated contract, leaves a
temporary substitution point in the design indefinitely. A default
created at another time than the unit created the dependency changes
behaviour under an edit that no check yet covers.

## Check and recovery

Check **preservation** by review or the compiler for each edit that creates
the seam, since no check of the unit exists yet. Where a coarser check or a
recorded run of the program through the unit exists, run it before and
after. These are proposed checks, not results.

Check **improvement** by running the unit in a check without the dependency,
and by making the wanted change under that check. Falsifiers include:

- a check that still reaches the real dependency;
- a production path that chooses other than the current behaviour through
  the enabling point, such as a production setter call, a production
  override, or a production caller passing a dependency other than the
  current one, created at another time or from other data (a retained
  previous form or a production caller supplying the current dependency
  there is the production choice, not a falsifier);
- a substitute that disagrees with the real dependency on an operation the
  unit uses;
- a default that creates the dependency at another time or from other data;
- a temporary seam with no owner or no named restatement;
- a temporary seam's enabling point still present, or still used by a check,
  after the restatement has landed, with no contract stated for it;
- a published promise weakened with no requirement record because no
  consumer was found;
- a published enabling point withdrawn with no requirement record because
  every known consumer had moved off it or none was found.

**Verification benefit (conditional field).** The local property is the
unit's behaviour, on the paths the change touches, with the substitute,
checked without the dependency. Composition assumptions remain: the real
dependency agrees with the substitute on the operations the unit uses;
production takes the current choice at the enabling point, whether the
unit's own body, a retained previous form or a production caller supplies
it; no production path chooses anything else through it; and, for an
override, the replaced operation is checked
elsewhere or not at all. The seam narrows what a check must run, not what
the unit depends on. No joint-extent counts or savings have been measured for
this invented case.

**Inverse/recovery.** Remove the seam: restore the construction, static call
or fixed reference, and delete the enabling point. Where the enabling point
was never offered outside the change, on evidence, nothing observable changes
for production, and the checks that relied on it lose their substitute. Where
it was published outside the change, such as a parameter form stated in the
unit's interface, deleting it drops it, so its owner records the withdrawal
first, even when every known consumer has moved off it or none is known; a
consumer that used it moves before the withdrawal.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | Nothing in the unit is to change, or the change is accepted without a check of the unit |
| `alternative-to` regroup | Regroup the current production callers that would each supply the dependency (unlinked) | Where the placement makes production callers supply the dependency, give one existing unit its construction; compare that unit's knowledge with the unit's own construction |
| `alternative-to` | [Invert a dependency](entry-invert-a-dependency.md) | The unit's need can be stated in its own terms, and the checks that exist already protect the inversion |
| `alternative-to` | [Put external mechanisms behind purposeful ports](entry-purposeful-ports.md) | The dependency is an external mechanism whose use can be stated as the application's purposes, and the checks that exist already protect introducing the port |
| `alternative-to` | [Separate calculation from effects](entry-separate-calculation-from-effects.md) | The decision can be expressed as values, and the checks that exist already protect the separation |
| `alternative-to` | [Make each part's inputs explicit](entry-make-inputs-explicit.md) | What obstructs the check is a value the unit reads from a temporary, field, global or enclosing scope, not a collaborator it constructs or a service it calls |
| `alternative-to` | A link or preprocessing seam outside the program text (named unlinked alternative; the register screens these as instruments, §5) | The dependency is pervasive and no seam in the program text reaches every path, as Feathers reserves them |
| `enables` | [Invert a dependency](entry-invert-a-dependency.md) | A temporary seam's check protects the later inversion of the dependency onto an abstraction the unit owns, which retires the seam |
| `inverse-of` | Remove the seam (named unlinked alternative) | The enabling point was never published outside the change, or its withdrawal is recorded and authorised, and the seam proved unnecessary; structural only |

## Evidence

**Origin.** Adapted from Feathers's seam model and dependency-breaking
techniques, via the catalogue-moves register's CM-57. The routing predicate,
preconditions, near miss, cases, application steps, transition, requirement
branch, obligations and field structure are our synthesis. They are not
quotations or claims that the cited author endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A seam is a place to alter behaviour without editing there, and its enabling point is where the choice is made | Feathers, ch. 4: "A seam is a place where you can alter behavior in your program without editing in that place." and "a place where you can make the decision to use one behavior or another." (sample chapter; open). Via the catalogue-moves register, CM-57 (A) |
| Breaking dependencies is a main obstacle to checking existing code, and the techniques are done without tests to put tests in place | Feathers, ch. 4: "One of the biggest challenges in getting legacy code under test is breaking dependencies."; Introduction: "The refactorings in Dependency-Breaking Techniques are special in that they are meant to be done without tests, in the service of putting tests in place." Via the register, CM-57 (A) |
| Edit as little as possible while getting tests in place | Feathers, ch. 4, quoted in Forces. Via the register, CM-57 (A). Supports the edit-size precondition |
| Seams in the program text are preferred; seams outside it are for pervasive dependencies | Feathers, ch. 4: "In general, object seams are the best choice in object-oriented languages. Preprocessing seams and link seams can be useful at times but they are not as explicit as object seams." and the reservation quoted in the contraindications. Via the register, CM-57 (A). Supports the unlinked alternative. Which seams in the program text are "object seams" is not in the register's quotations; the entry does not use the term |
| Seams made first are often hacks, later refactored into explicit test seams | Feathers, 2009 slides, quoted in Forces, with "Favor explicit factoring for testing" (via the register, CM-57; A). The register records this for the whole technique catalogue only; per-technique statements are in excluded excerpts. Supports the temporary stopping state and its retirement; the reading that a parameter stated in the interface may be kept, and a setter or an override point made only for checks may not be kept as it stands but only once its owner states a contract for it, making it explicit, is our synthesis |
| A test-unfriendly feature inside a test-unfriendly construct obstructs checks | Feathers, 2009 slides, the TUF and TUC rule quoted in the second signal. Via the register, CM-57 (A). Supports the signal and the predicate's list of constructs. The register reads the rule as `logic-effects`, close to [purposeful ports](entry-purposeful-ports.md); see Kinds considered |
| The techniques create a seam through a parameter, an override, or a weakened global or lifetime promise | The register's own grouping of the 24 techniques of ch. 25 by the seam they create, from the contents and index; the technique text is not read. Supports the three placements in Application step 2, and nothing about any technique's steps |
| A dependency can be severed by inversion | Feathers 2002: "Fortunately, you can easily sever the connection between any two objects. This is known as dependency inversion". Via the register, CM-53 (A). Supports the `enables` row to [invert a dependency](entry-invert-a-dependency.md) |
| **Recorded, not adopted:** a stateless static operation as a near miss | Jerzyk & Madeyski's Code Smells Catalog, on making a static method replaceable (the register's description of the passage): "At the very present moment, when there are no different algorithms yet requested or planned, this is a stateless operation, which is acceptable for static methods." and "statics should be reserved for behavior that will never change" (full access). The register proposes the first as a near miss. It is not adopted. The source's facts are that the operation is stateless and that no other algorithm is requested or planned. Neither says whether the operation is slow, external or hard to build, which is what the Entanglement has obstruct a check, and no clause of the route reads a planned variation. So the source does not supply the fact that tells the case from the move, and a second near miss would be a material change. The field that reads a variation is in an entry that the register does not name for this candidate: [inverting a dependency](entry-invert-a-dependency.md) keeps the direct dependency when nothing varies. By our reading the two sentences are consistent with that contraindication, and no more, and they are cited here only, where the register proposes them. This entry's own grounds turn on other facts. It leaves a unit as it is in the route's clauses, whose failure leaves no seam to make; in the edit-size precondition's cell, until a coarser check exists; in the authority precondition and the requirement record, whose branch stays a proposal without the owner's decision and whose alternatives include leaving the unit; in the last contraindication and the baseline relation; in the Transition's first stopping state; and in the recovery and the inverse relation. It counts a cost of a seam in the Forces, in the protection and substitute-agreement preconditions' cells, in the obligations that the Result introduces, in the Costs and failure modes, in the falsifiers and in the Verification benefit's composition assumptions. Left off are the fields that say what makes an edit a seam, or that send a reader to another seam, another move or another design: the other preconditions' cells, the other contraindications, the near miss, the contrast, the Boundary effect's regroup and the relations to other entries. The nearest is the last contraindication, which turns on a change to the unit, where the source's facts are of the operation that the unit calls. Via the catalogue-smells register, CS-52 (A). That record says that no false positive was measured and that it holds no evidence. The evidence register's disposition for CS-52 has the tests for a near miss, and the record's other sentences, which are cited in no entry |
| The protection, collaborator-or-service, single-path, production-choice, scope-of-choice, production-use and substitute-agreement conditions; temporariness by the seam's property; the requirement branch triggered by publication; the obligations; the parameter-dependent boundary effect; the `either` answer and the near miss | New synthesis. The requirement branch applies the pattern of `replace-inheritance-with-delegation` revision 2, as the guide's conditional-field rule requires |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Distinctions.** [Invert a dependency](entry-invert-a-dependency.md)
restates the dependency as an abstraction in the unit's own terms, owned
beside it, and its result is that no path from the unit reaches the detail;
its first precondition refuses an abstraction that copies the detail's calls.
A seam may keep the dependency's own shape, or have no abstraction at all, and
leaves every path from the unit to the dependency in place. It is the step
before an inversion that no check yet protects: where both apply, the seam
comes first. [Purposeful
ports](entry-purposeful-ports.md) and [separating calculation from
effects](entry-separate-calculation-from-effects.md) likewise change what the
unit knows, where the seam changes only what a check can substitute. [Making
inputs explicit](entry-make-inputs-explicit.md) turns a value the unit reads
into a parameter, and its own contraindication sends a service whose
operations are effects to lifting instead. A seam passes or substitutes
exactly such a service, for a check. [Lifting side effects
out](entry-lift-effects-before-extracting.md) removes an effect from a
fragment; a seam leaves the effect in the unit. [Branch by
abstraction](entry-branch-by-abstraction.md) puts an abstraction between a
supplier and its callers to swap implementations in production, section by
section. A seam serves checks and swaps nothing in production. Branch by
abstraction's Evidence records its survey's synthesis that every substitution
needs a seam, made first by behaviour-preserving edits where none exists.
[Running the old implementation as the
oracle](entry-run-the-old-implementation-as-the-oracle.md) compares a
candidate with a running operation. Feathers's characterization tests, which
the register screens as evidence for that entry (§5), record what a unit does
now; this entry creates the place such a check can run and claims no oracle.
The override placement uses a subclass of the unit only in a check, and
changes no inheritance relation in production, unlike [replacing inheritance
with delegation](entry-replace-inheritance-with-delegation.md).

**Kinds considered.** The register proposed `dependency-tangle` as primary,
with `logic-effects` secondary, and read the 2009 rule as `logic-effects`
close to purposeful ports. This entry routes only `dependency-tangle`. The
move acts on the test-unfriendly construct, which fixes the binding of a
dependency and so prevents a check boundary. That is a hidden input or fixed
dependency direction in `dependency-tangle`'s terms. The move leaves the
test-unfriendly feature, the effect or long computation, inside the unit, so
it does not answer `logic-effects`' concern. A long computation is not an
effect at all. The rule is a signal here, and it is not merged into purposeful
ports as evidence, since it states no purpose-specific interface. The legacy
dilemma may also be read as `transition-obstacle`, an oracle gap on the way
to the change. The oracle gap is why the check is wanted, not what the move
changes: the seam moves no state or consumer, and supplies no oracle. A
reader who classifies the instance as `transition-obstacle` keeps that
rationale and reaches this entry by key.

**Techniques accounted for.** By the register's grouping (CM-57), with no
technique's text read, so none gives an alias or supports a field:

- The parameter family (Parameterize Constructor, Parameterize Method, Adapt
  Parameter, Extract Interface, Extract Implementer, Introduce Instance
  Delegator) is the parameter placement. Parameterize Method is also Fowler's
  alias for Parameterize Function, and Extract Interface is also Fowler's
  refactoring for shared client subsets, both with other drivers.
- The override family (Subclass and Override Method, Extract and Override
  Call, Extract and Override Factory Method, Extract and Override Getter,
  Replace Global Reference with Getter) is the override placement.
- The global-weakening family (Encapsulate Global References, Introduce
  Static Setter, Supersede Instance Variable) is the setter placement.
- The restructuring family (Break Out Method Object, Expose Static Method,
  Primitivize Parameter, Pull Up Feature, Push Down Dependency) creates no
  enabling point by our reading of the names, so it is not this entry's; the
  catalogue-moves dispositions record each.
- The seams outside the program text are the register's §5 instruments.

**What each source preserves.** Feathers holds that "Adding features,
refactoring, and optimizing all hold existing functionality invariant."
(ch. 1, via the register, CM-57). The dependency-breaking techniques are done
without tests, so for them nothing but the edit's own review establishes
that. This entry's preservation conditions are its own. The catalogue-smells
register's record for CS-52 describes a smell and an exception to it, and
states no preserved property.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-57, CM-53 (Feathers 2002), CM-56
(the parameter family's hand-off), §1 (access and licences), §2 (the
excluded excerpts), §4 (the inferred Pull Up Feature and Push Down Dependency
pair), §5.1, §7 and §8.1 to §8.3. Access was to Feathers's open chapters 1 and
4, preface, introduction, contents and index, the 2002 paper and the 2009
slides, all through the register. The register quotes none of the
third-party excerpts of the technique chapters and relies on none of them,
and nor does this entry. The quotations are the register's, which it checked
against its saved source texts. The book is summarise-only; the quotations
are short and attributed, and nothing adapts its wording.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-52,
with the register's §1 and §5.3. Access was full for Jerzyk & Madeyski's
catalogue. The quotations are that register's, which it checked against its
saved source texts. The catalogue's entry text is MIT-licensed and may be
adapted with its copyright notice; it is briefly quoted here and not
adapted. Inappropriate Static names a situation, not this entry's mechanism,
so it gives no alias. The record's other sources, and what was not adopted,
are in the evidence register's disposition for CS-52.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. Feathers's practice with clients remains source
evidence only.

**Admission record.** Revision 1's author and admitter was the commissioned
admission session `test-seams-dependency-breaking-k220`. Revision 2's author
and admitter was `test-seams-dependency-breaking-k225`, integrating review
`test-seams-dependency-breaking-k224`. Both acted under the repository
owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Revision 3's author and admitter is the
maintenance session `publication-scoping-incidental-label-a-k552`, under the
repository owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Revision 4's author and admitter is the maintenance
session `publication-scoping-incidental-label-a-integrate-k570`, integrating
review `publication-scoping-incidental-label-a-review-k569`, under the same
commission. Independence: **self-admitted** — each revision's author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form. `dependency-tangle`
answers `either`, because a seam admits the check whether or not the
dependency lies on a cycle; the answer does not tell the move from inversion
or from making inputs explicit. The collaborator-or-service condition in the
predicate excludes making inputs explicit. Inversion's predicate asks nothing
about checks, so the protection condition does not exclude it; it orders the
two where both apply, seam first, which the contraindications state. The Boundary effect is parameter-dependent on
where the production choice sits, and the typed regroup alternative is
present. The `transition` field is triggered by consumers outside the change;
`requirement` by the branch that weakens a published promise or withdraws a
published enabling point, triggered by publication, not by the consumer
inventory; `checkability` by the claim that
the unit is checked without the dependency, which names the assumptions left
for composition. The invoicing near miss tests the single-path
(well-formedness) condition. That is a different fact from the contrast,
which tests the protection (quality) condition. The evidence register holds
the record.

**Revision record.** Substantive revision 4, by
`publication-scoping-incidental-label-a-integrate-k570` (review k569 F2),
extends the requirement branch to withdrawing an enabling point published
outside the change, such as a parameter form stated in the unit's interface:
the recovery had deleted the enabling point once a consumer moved, and its
relation row whenever nothing used it, and the Transition's retirement
accounting covered only the previous form, so a published new form could be
dropped on the consumer inventory. The Transition, the Authority row, the
requirement paragraph and its Current promise and Proposed revision bullets, a
new obligation row, the retirement row, a falsifier, the recovery and the
inverse row agree; an enabling point never offered outside the change, on
evidence, is removed without a record. The route, routing answer, predicate
text, mechanism, near miss, contrast and other relations are unchanged, and no
quotation was added. Revision 3 had no recorded application, so no exposure is
carried. Substantive revision 3, by
`publication-scoping-incidental-label-a-k552`, repairs the requirement
branch's Classification bullet under the guide's Conditional fields rule: a
still-published promise labelled incidental needs its contract owner's
decision, only an evidenced never-published incidental choice or an authorised
revision lets the branch proceed, and an owed never-published outcome still
needs its accounting and approval for a drop. The branch's publication trigger,
Affected consumers, Transition, obligation row and falsifier already key on
publication and were read and left; the route, routing answer, predicate text,
mechanism, near miss, contrast and relations are unchanged, and no quotation
was added. Revision 2 had no recorded application, so no exposure is carried.
Revision 2 integrates review `test-seams-dependency-breaking-k224`. F1: revision 1 claimed that the
protection condition tells this move from inversion, reasoning from
inversion's positive illustration; inversion's predicate asks nothing about
checks, so the routing rationale, the predicate's origin note, the
contraindications and the Distinctions now state the protection condition as
a sequencing rule between moves that can both apply. F2: the production-use
obligation, falsifier and composition assumption rejected any production
choice through the enabling point, although a retained previous form or a
production caller supplying the current dependency is the supported
production choice; they now reject only a choice other than the current
behaviour. F3: the retirement condition included the enabling point being
gone, so its falsifier could not fire, and a reason alone could keep a
setter; retirement now becomes due when the named restatement lands and is
complete when the enabling point is removed, and a temporary seam is kept
only under a contract its owner states for the enabling point, in the
transition, Application steps 5 and 6, obligations, costs, falsifiers and
Evidence. Route, routing answer, predicate text, mechanism, near miss,
contrast and relations are unchanged. Revision 1 was the first admitted
text. An editorial change by `smells-dependency-surface-k324` merged the
catalogue-smells register's CS-52 as evidence, with no alias, signal, near
miss, contraindication, cost, route or relation, and with no field
supported. Jerzyk & Madeyski's stateless static operation is recorded as not
adopted as a near miss, with the fields in which this entry already leaves a
unit as it is. No claim changed. Consumers identify this text by
its enclosing VCS commit or export digest.

**Agent premise.** The human-era premise is that an edit without a test is
risky because people slip, so the edits that create a seam are kept small
and checks come before the change. Two hypotheses for the trials follow. An
agent may write characterization checks cheaply, but an edit no check covers
is still unchecked, whoever makes it, and whether an agent's untested edits
preserve behaviour more often is not documented. The root brief's rewrite
hypothesis also bears on the move: where rewriting is cheap, the seam lets
the existing unit run in a check and serve as a reference for its
replacement, and whether that makes the seam more or less worth making is
also for the trials. Whether a callee bypasses the seam, or a substitute
agrees with the real dependency, is a fact of the code and does not change
with who edits it.

## Examples

**Invented positive case.** An invented freight-billing class computes
surcharges. In its constructor it opens a connection to a rates database, and
one of its operations writes an audit line to a file. No check covers it, and
a new surcharge rule is wanted. Restating the rates source as an abstraction
the billing class owns would touch every surcharge path, which no check
protects. The designer adds a constructor parameter for the rates source and
keeps the previous constructor, which opens the real connection as before. The
audit write moves into its own overridable operation, which a checking
subclass replaces with a recorder. Each edit is one the compiler and a review
can check, and a trace shows that nothing else in the class, or anything it
calls, reaches the rates database or the audit file. The class is internal to
its library, so the requirement record states that no promise was published.
Checks then cover the surcharge calculation with a fixed rates table, and the
new rule lands under them. The overridable audit operation is recorded as
temporary, owned by the billing team's lead, and retired when the audit write
moves behind a port under the same checks. The parameter is kept, by
decision.

**Invented contrast.** An invented rostering service's shift planner
constructs its own staff-directory client. Service-level checks already run
the planner against a recorded directory server, and a second directory is
to be supported. The planner's need can be stated in its own terms, "staff
qualified for this shift on this date", and the existing checks protect that
restatement. A seam in the client's own shape would add a substitution point
only to retire it again. Unlike the near miss, which fails the single-path
condition, this fails the protection condition: invert the dependency
directly.
