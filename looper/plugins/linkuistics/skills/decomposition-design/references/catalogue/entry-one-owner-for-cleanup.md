---
id: one-owner-for-cleanup
substantive-revision: 3
title: Give one owner the lifetime and cleanup guarantee (execute-around, owning resource types)
kind: re-conception
entanglements: [logic-effects, caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [execute-around, pass the steps as a block]
conditional: [transition, requirement, checkability]
---

# Give one owner the lifetime and cleanup guarantee

Adapted from rows C46 and C23 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
survey names as each other's interface-level and type-level analogues. The
cases below are invented; they are neither executions nor results. Selection
comes first: read the route for your tag, its preconditions and the near miss
before the application. The [guide](guide.md) owns the vocabulary, questions
and counter-move rules this entry answers to.

## Selection

**Entanglement.** Several helpers or callers use the same kind of resource (a
file, connection, lock or scratch buffer) and each acquires and releases it
itself. The duty to release on every exit path, including failures, is an
implicit protocol shared among them, guarded only by review. Checking any one
piece of logic requires reasoning about the release on each of its paths.
`logic-effects` names the lifetime dependency of the logic; `caller-obligation`
applies where callers repeat the cleanup protocol.

### Route: logic-effects

**Choose when:** Logic that uses a resource also carries its acquisition and
release, so checking or changing the logic requires reasoning about the
resource's lifetime on every path; and that lifetime can be bounded by one
scope or one owning value that releases it on every exit, with the logic
receiving a usable resource inside it. Check [the preconditions](#conditions),
including the delivery the language supports and the crossings that escape the
guarantee.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the survey places lifetime under this kind, and the scope-bound
condition is synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `logic-effects` question asks whether a decision can
be expressed as values executed under a separate contract. This move leaves the
logic working on a live resource and changes only who guarantees its release,
so it applies whatever the answer.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: caller-obligation

**Choose when:** Several callers or helpers each repeat the acquire-and-release
or cleanup protocol for one kind of resource; one owner, either a scope function
that takes the steps or a resource type that owns release and ownership
transfer, can give that guarantee under the existing contract; and no caller
needs to control release timing separately from that scope, unless the
contract owner's recorded decision drops that published choice through the
requirement record. Check [the preconditions](#conditions), especially the
required-caller-choice condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; both source rows state the scattered cleanup duty as the problem.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** a cleanup protocol repeated by callers is a duplicated
execution or recovery protocol, exactly the question's fact, and this route
requires it. It is necessary, not sufficient: release timing and escaping
crossings still need checking.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** each helper or caller currently owns both its work and its
resource's release. Afterwards one owner holds the release guarantee and each
caller owns only its steps, so a responsibility currently under one owner (each
helper) is separated across two, and the current-unit regroup alternative is
owed. Its natural nomination is the source's own first step: inline the helpers
that share the duty into one unit, so a single current owner holds the work
and the cleanup together.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes unless a tag is named explicitly.

**Signals:**

- `caller-obligation`: several helpers or callers repeat open/close,
  lock/unlock or acquire/release, and a missed release appears only on an
  error path.
- `logic-effects`: checking a rule that uses a resource requires following its
  release through every early return or failure.
- `caller-obligation`: review is the only guard that each caller releases or
  transfers the resource.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The resource's lifetime can be bounded by one scope or one owning value | Well-formedness | Trace every acquisition and release. If the resource must outlive any scope, define explicit ownership transfer first, or keep caller release |
| The language supplies the delivery: closures or an equivalent for the scope function; deterministic release or ownership types for the resource value | Well-formedness | Check the mechanism; the scope function needs closures or equivalent (DM C46). Without either, state the protocol explicitly in the interface instead |
| Foreign interfaces, unsafe operations and shared ownership are inside the guarantee or named as its exceptions | Preservation | Inventory those crossings; each one outside the guarantee keeps a caller obligation (DM C23). An unknown crossing leaves the guarantee's extent unknown |
| Release order and failure-during-release behaviour are preserved | Preservation | Compare normal, failing-step and failing-release paths before and after. Where a moved site's published contract states one of them (even with private acquire and release), a difference is a published guarantee dropped, which waits for the requirement record and the contract owner's decision |
| `caller-obligation` only: no caller needs to control release timing outside the owner's scope | Preservation | Compare caller traces with the public contract. If a required choice, such as holding a resource across several operations, would disappear, this route fails; move the scope to where that extent is stated, or keep explicit release, unless the contract owner's recorded decision drops a published choice through the requirement record. Where public acquire and release operations publish that choice, finding no caller that needs it does not remove it: retiring those operations drops it through the requirement record |
| The owner hides a protocol the callers repeat, and passing steps is no heavier than the protocol | Quality | Count the repeating sites and compare a caller before and after; an unsupported prediction makes this a probe candidate |
| The interface change is authorised | Authority | Retain the existing public acquire and release operations, and each guarantee they publish, for their consumers until the requirement record drops that element on its contract owner's decision; retiring a published operation, or changing a published release promise, goes to that owner whoever currently uses it |

**Contraindications and alternatives.** If callers must choose release timing,
as with pooled or long-held resources, keep explicit acquire and release with a
documented protocol, or transfer ownership through a type. If only one site
uses the resource, leave the design as is. If foreign or shared ownership
covers most uses, the guarantee reaches little; state the protocol in the
interface instead. A language change alone does not supply the guarantee
(DM C23); the ownership boundary still has to be modelled.

**Near miss.** Request handlers take database connections from a pool and
return them, which looks like a repeated acquire/release protocol. But the
handlers deliberately hold one connection across the several statements of a
transaction whose extent only they know. A scope around each statement would
split the transaction. The distinguishing fact is that release timing is a
required caller choice. Put the scope at the transaction, whose extent the
caller states, or keep explicit release.

**Forces.** The guarantee lives in one place and callers stop repeating the
protocol. The scope function needs closures or an equivalent; the resource
value needs ownership or deterministic release; foreign interfaces, unsafe
operations and shared ownership escape either delivery. (DM C46, C23)

## Application

1. The designer lists the sites that acquire the resource and traces each
   one's release on normal and failing paths.
2. Where the duty is spread across helpers, inline them into one unit first,
   so the shared duty is visible in one place.
3. The designer chooses the delivery: a scope function that acquires, runs the
   caller's steps and always releases; or a resource value whose owner releases
   it and whose type states ownership transfer.
4. Move each site onto the owner, one at a time, and name each crossing that
   stays outside the guarantee.
5. Before a site moves, compare the normal, failing-step and failing-release
   paths of its previous behaviour with the owner's. Where they differ in a
   guarantee that the site's published contract states, the move waits for
   step 6; it is a drop, not a preservation.
6. Where the acquire and release operations are public, the owner keeps them
   beside the new owner. Whether or not they are public, the owner retires
   them, or revises a published guarantee (release timing or extent, release
   order, the report of a failure during release, handing the resource on,
   whether the operations or a moved site's contract state it), only after the
   requirement record drops that element with the contract owner's decision,
   even when every known consumer has migrated or none is known. Retiring an
   operation drops the operation; revising a retained operation's guarantee
   drops only that guarantee, and keeping the operation does not exempt it.
   Where no operation and no guarantee that the move ends or revises was
   published, the record states that finding instead.

**Transition (conditional field).** When the acquire and release operations
are public, keep them beside the new owner, marked as the old protocol, while
consumers migrate. The supported stopping states are the old operations beside
the new owner, with the protocol documented, and the owner alone. The end
condition says when the interface owner may retire the old operations: each
consumer's owner has confirmed the migration, and the requirement record that
drops them is complete with the contract owner's decision. Retiring them drops
them whoever has moved, so the confirmation never decides whether a record is
owed. The change does not recover resources already leaked by earlier
releases; those follow the system's own recovery.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move ends an
element the resource's owner published: a public acquire or release operation,
the choice of release timing or extent that those operations give callers, the
ability to hold the resource across operations or hand it on, or a guarantee of
release order, failure during release or the report of that failure that a
retained operation or a moved site's published contract gives and the owner now changes. It is mandatory even when
every known consumer has migrated or none is known, since the promise was
published whoever currently uses it. Retention is judged per element: keeping
the operations does not exempt a guarantee they publish that the new owner
revises, and keeping the owner's scope does not exempt an operation retired.
Where none of these elements was published, whether in the operations or in a moved site's contract, record that finding instead and
leave the rest empty. Keep the record with the campaign's requirement record,
apart from the decomposition work, so that dropping an operation or a guarantee
does not pass for a simplification.

- **Current promise:** the published acquire and release operations, and any
  moved site's published contract, with what each guarantees: who releases and when, whether the resource may be held
  across operations or handed on, the order among resources, and the report of
  a failure during release.
- **Proposed revision:** the owner's scope function or owning value as the
  interface, with each published operation not retained and each published
  guarantee the owner revises named as dropped, separately, and the point at
  which the old operations end.
- **Classification:** whether each dropped element is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Calling a published operation or release
  guarantee incidental does not bypass its contract owner: any still-published
  element needs that owner's decision. Only an evidenced never-published
  incidental choice, or an authorised revision, lets this branch proceed.
- **Affected consumers:** each known consumer that calls an acquire or release
  operation, holds the resource across operations, hands it on, or relies on
  the release order or failure report, and whether it can pass its steps to the
  scope or hold the owning value instead; or the finding that none is known,
  which does not retract the promise.
- **Authorising owner:** the party who owns each published contract the move
  changes: the acquire and release operations' contract and, for a moved site,
  that site's own published contract, which is the operation's owner even where
  its acquire and release are private; and the recorded decision. The branch
  stays a proposal until that decision exists.
- **Alternatives that keep the promise:** keep the old operations beside the
  new owner with each guarantee they publish still given, which is the first
  stopping state of the transition where the owner revises none of them, since
  keeping the operations alone does not keep a release guarantee the owner
  changes; put the scope where the caller states the extent, or keep explicit
  release, as the near miss states; or leave the design as it is. Register
  these as alternatives before the revision is chosen.

## Result

**Contracts.** The owner acquires the resource, makes it available to the
caller's steps or to the owning value's holder, and releases it exactly once on
every exit, reporting a release failure as the contract states. Callers supply
steps, or hold the value, and do not let the resource escape the scope or
ownership the contract grants. Crossings outside the guarantee are listed.
Where the old public operations are kept beside the owner, their consumers see
them with each guarantee they publish that the owner does not revise, and a
moved site keeps each published release guarantee the owner does not revise.

**Preserved obligations.** Preserve each site's results and errors, the release
order among resources, and the behaviour when a step or the release fails, for
moved sites and for published consumers while the old operations are kept. A
published operation the owner retires, or a published guarantee it revises, is
not preserved; it is dropped, as the last row says.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Release the resource on every exit path | Moved from each caller or helper to the owner | Exit-path checks at the owner, including a failing step |
| Report or handle a failure during release | Moved to the owner | Injected release failure |
| Keep the resource within its scope, or transfer ownership explicitly | Introduced for callers (scope function) or stated in the type (resource value) | Escape inspection or the type checker, where the language enforces it |
| Release resources that cross foreign interfaces, unsafe operations or shared ownership | Unchanged; remains with the caller where outside the guarantee | Inventory of crossings and their release paths |
| Perform the work steps correctly | Unchanged in the callers | Existing checks of each site |
| Offer the published acquire and release operations, and the guarantees they give, and each moved site's published release guarantee | Where the old operations stay beside the owner, with each guarantee they publish that the owner does not revise, and where a moved site keeps its published guarantee. Where an operation is retired, or a guarantee (release timing or extent, order, failure report, handing on) of an operation or of a moved site's contract is revised, dropped on that contract's owner's recorded authorisation with no preservation credit, whether or not a known consumer remains; a moved site's guarantee is not accounted for by the owner's handling of the failure. Where neither an operation nor a guarantee was published, nothing is dropped and the record says so | The published interface and each moved site's published contract; the consumer inventory; the requirement record where an element was dropped |

**Costs and failure modes.** Callers pass steps rather than calling in
sequence, which needs closures or an equivalent. A resource that escapes its
scope is used after release. Crossings outside the guarantee keep the old
obligation silently if they are not listed. A caller whose required release
timing differs from the owner's scope loses that choice. Retiring the public
operations drops them, and the timing choice they give, even where every
consumer has migrated or none is known.

## Check and recovery

Check **preservation** by comparing each moved site's normal, failing-step and
failing-release paths with their previous results, errors and release order.
These are proposed checks, not results.

Check **improvement** by counting the sites that still carry release logic, and
by checking one resource-handling change (for example, a new cleanup step)
before and after: how many sites does it touch? Falsifiers include callers that
still release manually, resources that escape their scope, a guarantee that
unlisted foreign crossings bypass, and a published operation retired, or a
published release guarantee revised, with no requirement record because every
consumer had migrated or none was known.

**Verification benefit (conditional field).** The local property is "every
acquired resource is released exactly once on every exit", checked once at the
owner rather than at each caller. That callers do not let the resource escape,
and that the listed crossings release correctly, remain composition assumptions
to discharge at those boundaries. No joint-extent counts or savings have been
measured for this invented case.

**Inverse/recovery.** Before consumers migrate, return the release to each site
behind the same operations; nothing observable changes. After migration, the
reverse is an interface change for consumers and follows the transition path in
reverse; a retired published operation returns only by a new decision of its
contract owner.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | One site uses the resource, or callers must control release timing |
| `alternative-to` | State the acquire/release protocol in the interface (named unlinked alternative) | The language offers no delivery, or foreign and shared ownership dominate |
| `alternative-to` regroup | [Regroup the helpers that share the cleanup duty into one unit](entry-merge-units-that-change-together.md) | Where several current helpers share the duty, inline them so one current owner holds work and cleanup together; compare with a separate owner that callers pass steps to |
| `inverse-of` | Return release to each site (named unlinked alternative) | The owner's scope does not fit the callers' uses; structural only |
| `composes-with` | [Separate calculation from effects](entry-separate-calculation-from-effects.md) | A shell that acquires the resource can give it one owner while the core stays free of it |

## Evidence

**Origin.** Adapted from the combined research's C46 and C23 transformations,
merged here as one mechanism with two deliveries, following the survey's
analogue notes and the synthesis's row EK4.4. The merge, routing predicates,
preconditions, near miss, cases and field structure are our synthesis. They are
not quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Passing the steps to one function puts the cleanup guarantee in one place | DM C46 reports Beck 2025 (A/R: one worked example in which helpers sharing a cleanup duty were first inlined into one unit, then given one scope function). One survey only. |
| Encoding ownership and cleanup in types or resource objects makes lifetime transfer and cleanup explicit; foreign interfaces, unsafe operations and shared ownership escape; a language change alone is insufficient | DM C23 reports one field report (R) on a large rewrite; its author is employed by the model supplier, which the survey discloses. One survey only. |
| The two rows are one mechanism | DM's analogue notes and the synthesis's merged row; survey and synthesis inference, not a source claim |
| The routing answers, release-timing condition and near miss | New synthesis |
| Scope-bound resource handles centralise paired cleanup, including exceptional exits | Catalogue-solutions CS-20: [C++ Core Guidelines R.1](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#rr-raii), R.3, I.11 and CP.20 (bounded primary re-read; A). General-form consistency evidence for the existing owning-resource delivery only. Deallocation ownership does not establish exclusive mutation custody; raw non-owning views remain lifetime obligations and an `owner<T*>` annotation alone changes no pointer semantics. Language delivery, escapes, required release timing, release order/failure and compatibility still need this entry’s checks. CP.22’s unknown-callback warning is recorded in the external disposition without a new field or alias |
| Retiring the published acquire and release operations, or revising a guarantee they give or a moved site's published contract states, is a drop whoever has moved; publication, not the consumer inventory, triggers the requirement record | New synthesis from the guide's Conditional fields rule and the publication-scoping classification record; no new quotation or source read |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.3 row C23 and §8.6 row C46; the
underlying `docs/research/decomposition-moves-a.md` row 41 and its enabling-moves
note on Beck 2025; and `docs/research/decomposition-moves-b.md` row M18. Access
here is survey-mediated, not a fresh primary-source read. No primary text is
quoted, and no permission to reproduce primary prose, code or figures is
inferred from survey access.

The editorial `solutions-interface-and-retrieval-k534` contribution is mapped
in `docs/catalogue-evidence/solutions-interface-and-retrieval-k534.md` in the Grove repository.
Catalogue-solutions CS-20 re-read the saved primary CPP R.1/R.3/I.11/CP.20/CP.22 sections, including Reasons, examples, notes, alternatives/exceptions and enforcement where present. CPP’s introduction grants MIT-style reuse; only fresh summaries are added, no code or adapted passage. This is language-level argument/example evidence, not a type-soundness theorem, lifecycle proof or measured migration. The external record retains ABI, annotation and callback limits.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The source-reported uses remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-logic-effects-k135`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `caller-obligation` predicate requires a repeated
cleanup protocol, which implies `yes`; the `logic-effects` route answers
`either` because the move does not turn the decision into values; the
connection-pool near miss tests a required caller choice of release timing,
distinct from the contrast's quality condition. The evidence register holds the
record.

**Revision record.** Substantive revision 3 repairs three findings of review
`publication-scoping-facade-retirement-b-review-k557`: the moved-site branch
now names its own authorising owner and accounts for the moved site's guarantee
in the obligation row (F1); the alternative of keeping the old operations is
qualified by the guarantees they must still give (F2); and the
`caller-obligation` route states the branch in which the contract owner's
recorded decision drops a published timing choice (F3). The change is material.
Substantive revision 2 declares the `requirement` field,
scoped to the branch that retires a published acquire or release operation or
revises a guarantee it gives, and makes the authority precondition, the
timing-choice precondition, Application, Transition end condition, obligation
rows, costs, falsifiers, recovery and positive case state that publication, not
the consumer inventory, triggers the record. The change is material. Substantive
revision 1 was the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup alternative in Relations; no claim changed.

An editorial change by `solutions-interface-and-retrieval-k534` adds the
solutions register’s scoped consistency evidence only. Substantive revision
1, its original admission and untested exposure remain. No semantic field,
alias, route, relation, obligation, check or example changes; the external
record maps old/new locators and unsupported contracts.

**Agent premise.** The human-era premise is that manual review of every release
path is expensive and fallible, and converting all sites is laborious. The
second survey's reading is that an agent may make broad conversion affordable
while the guarantee still depends on modelling the ownership boundary
correctly; that is a hypothesis for the trials. Cheap conversion does not
list the crossings that escape the guarantee.

## Examples

**Invented positive case.** In an image-processing service, six helpers each
create a scratch file, write to it and delete it, and two of them skip the
delete on an error path. Inline them to see the shared duty, then give one
function the scratch file's creation and deletion around the caller's steps.
The helpers keep their processing; the deletion is checked once, including when
a step fails. Test that no step keeps the file's path after the scope ends. The helpers are
internal and none exports its create or delete step, so no published operation
ends and the record states that finding. Had the service exported them, ending
them would be recorded as dropped even with every known caller migrated.

**Invented contrast.** A one-off import script opens a single log file at
start and closes it at exit. There is one site and no repeated protocol, so a
scope function hides nothing and adds an interface to learn. Unlike the near
miss's required release timing, this tests the quality condition: nothing is
duplicated to remove. Leave it as is.
