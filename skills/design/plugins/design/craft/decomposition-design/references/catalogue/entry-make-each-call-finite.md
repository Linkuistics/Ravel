---
id: make-each-call-finite
substantive-revision: 3
title: Make each call finite (bounded work per call; the caller chooses resources)
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [finite interfaces, finite interface]
conditional: [checkability, requirement, transition]
---

# Make each call finite

Adapted from row D6 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK5.12. The cases below are invented. They are not
executions or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

An operation that does unbounded work, such as searching a whole table or
walking a whole list, is replaced by calls that each do a bounded amount. The
caller does the iteration, or names the resource it wants, and each call checks
and performs one bounded step. Each call can then be checked on its own, and the
check's cost stops growing with the size of the state.

The move removes, moves **and drops** obligations (CR's R, M, D). Properties of
the whole operation, such as "a free resource is found whenever one exists" or
"no process starves", are no longer covered by the per-call check. Each is
either argued elsewhere or recorded as dropped. A dropped property is never
counted as a simplification. Where a published operation's supplier-chosen
result, its offered call or a property its contract offers would be changed or
dropped, its [requirement change](#requirement-change) record must be complete
before the move is applied there, even when every known caller is inside the
change or none is known.

## Selection

**Entanglement.** A named property is to be checked for each operation on its
own, but one operation's work grows with the state: finding the lowest free
slot scans every slot, and freeing a resource walks a list. The check of that
one operation must then reason about the whole table or list together, with a
loop invariant over all of it, and its cost grows with the table's size though
the code does not change. The operation's own check has become a check of
unbounded state, and it stops scaling at the sizes the system must support.

### Route: joint-verification

**Choose when:** A named property is to be checked per operation, and the
check fails to scale because one operation does work that grows with a resource
parameter; that work can be split into bounded calls, with the caller iterating
or naming the resource it wants; every property of the whole operation that the
per-call check will no longer cover is named, with another argument or a
recorded drop; and the added call overhead and caller work are acceptable.
Where a published operation's result, call or offered property would change or
be dropped, or a required property would be dropped, its owner also authorises
the recorded [requirement change](#requirement-change), whoever currently uses
the operation. Check
[the preconditions](#conditions), especially the unbounded-work condition and
the uncovered-property condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The bounded handlers, the caller-chosen resource and the price are
Nelson et al.'s via CR D6 and CR-A §5.1. The uncovered-property condition
states the price as a precondition.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. In the only reported
case, a single-threaded kernel, the property is hard to check because each
handler's work is unbounded, not because of interference, which gives `no`.
The evidence does not show that the move fails where interference also bears on
the property, so it does not support narrowing the route to `no`, and the route
accepts both answers.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the iteration from the operation that owns it.
Before, the operation owns the whole search or walk and its result. Afterwards,
the caller owns the iteration or the choice of resource, and each call owns one
bounded step and the check that the caller's choice is valid. A responsibility
under one owner is separated across two, so the current-unit regroup
alternative is owed (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `joint-verification`: the time to check one operation, or the solver's
  timeouts, grow with a resource parameter such as the number of slots, pages
  or processes, while the operation's code does not change.
- `joint-verification`: one operation's proof needs a loop invariant over a
  whole table or list, and that invariant is where the proof fails or where
  most of its effort goes.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The operation's check fails to scale because the operation does work that grows with a resource parameter | Well-formedness | Measure the check's time or failures as the parameter grows, or name the invariant over unbounded state that the check needs. If the check is hard because of interference between parties, bounding each call does not address it |
| The work can be split into bounded calls, with the caller iterating or naming the resource | Well-formedness | Write each new call's bounded work and what the caller supplies, such as the slot number it wants. Nelson et al. report "no general recipe" for such interfaces, so this is design work, checked by measuring |
| Every property of the whole operation that the per-call check will no longer cover is named, with another argument or a recorded drop | Preservation | List what the operation guaranteed as a whole, such as finding a free resource whenever one exists, or freedom from starvation. For each, name where it is now established, or record it as dropped under the requirement record, which a property the contract publishes needs whoever relies on it. Hyperkernel's verifier guarantees neither |
| The result the operation promises is preserved, or its change is recorded | Preservation | Compare the operation's contract, and what callers received, before and after. A supplier-chosen result, such as the lowest free descriptor, replaced by a caller-chosen one changes a promise, whether or not any caller is known to rely on it |
| The added overhead and caller work are acceptable | Quality | Measure the per-call overhead and the callers' new loops for the case. Hyperkernel's hypercalls cost five times a system call. An unsupported prediction makes this a probe candidate |
| Changing a published operation, retiring it, excluding calls, or dropping a required or published property from what is guaranteed is authorised | Authority | Each of the supplier-chosen result, the offered call (the old operation, and any call the move excludes) and each property of the whole operation is a separate element. Take publication from the operation's own contract or interface statement: does it offer the element to parties outside the change? A published element is part of the contract whoever currently uses it, even when every known caller is inside the change, has moved to the bounded calls or none is known. Where it is published, or a dropped property is required, the owner decides, even if the element is called incidental, and the [requirement change record](#requirement-change) is completed first. Without the record and the decision, keep the old operation as it is, or as a caller-side routine that still delivers it; adding the bounded calls beside it drops nothing. An element never published needs only the finding that it was not, and that exempts only that element |

**Contraindications and alternatives.** If the unbounded work comes from a
promise callers do not need, such as the lowest free descriptor, weaken that
promise first ([Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md)):
that may remove the work instead of moving it to callers. If a property of the
whole operation is required or published and has no other argument, keep the iteration with
one owner and verify it with an invariant, because a finite interface would
only move the hard part out of the checked scope. For an existing system, the
source warns that "naïvely applying the Hyperkernel approach to verifying an
existing kernel is unlikely to scale". If the check already scales at the sizes
the requirement allows, leave the design as it is.

**Near miss.** A verified message router's check slows as the number of
concurrent senders grows, which looks like a check that fails to scale with a
parameter. But each handler does bounded work: the property, in-order delivery
for each sender, depends on how handlers interleave. The growth comes from
interference, not from unbounded work in one call, so the unbounded-work
condition fails. Treat it as a question about interference between the
handlers instead.

**Forces.** Each call becomes small enough to check on its own, and the check's
cost stops growing with the state. Callers take on loops and resource choices,
each call costs more, some calls cannot be offered at all, and properties of
the whole operation leave the checked scope unless argued elsewhere. There is
no general recipe for finding such an interface. (CR D6)

## Application

1. The designer names the property, the operation whose check does not scale,
   the unbounded work in it, and the resource parameter the work grows with.
2. The designer lists the properties of the whole operation and decides, for
   each, where it will be established or that it is dropped, with the owner's
   authorisation for a dropped property that is required or published.
3. The supplier defines bounded calls: each performs one step and checks that
   the caller's choice is valid, such as that the named slot is free.
4. The iteration or resource choice moves to the caller, or to a caller-side
   library that callers share.
5. The designer checks each bounded call on its own, measuring the check's cost
   as the parameter grows, and argues or records each uncovered property.
6. The old operation is removed only when its result, its call and each
   property it offers were never published, on that finding for each. A
   result that was never published lets the operation stop returning it, and
   exempts nothing more: retiring the operation also ends its offered call and
   the properties its contract offers, which need their own publication read
   from the same statement. Where any of them is published, the operation stays,
   or stays as a caller-side routine that still delivers it, until the
   requirement change record and the owner's decision authorise its retirement,
   even when every known caller has moved or none is known.

**Transition (conditional field).** The operation that does the whole search is
offered to parties outside the change, or consumers outside it call it, known
or not. Where its result, its call or a property its contract offers is
published, complete the requirement change record before retiring it. Publish
the bounded calls beside it. The old operation can stay, reimplemented as a
caller-side routine that iterates over the bounded calls; it keeps its promise,
but its search is outside the per-call check. Both the old interface and the
two together are supported stopping states. Consumers migrate one at a time. The
end condition says when the operation's owner may retire the old operation,
never whether a record is owed: the retirement drops the published result, call
and properties whoever has moved. It is observable, such as no call of the old
operation over a stated window with every inventoried consumer moved, and it
never stands in for the owner's recorded decision. Retrofitting an existing
implementation is the case the source warns about, so measure the checks on the
first migrated operation before planning the rest.

**Verification benefit (conditional field).** The property is the one named for
each operation, checked per bounded call. The boundary is each call. The proxy
for joint extent is the check's time or failure as the resource parameter
grows; flat time under scaling is the claimed benefit, and it rests on one
reported system. The composition obligations that remain are that callers'
loops terminate and choose valid resources, that each property of the whole
operation (completeness, freedom from starvation) is established elsewhere or
recorded as dropped, and that any initialisation the calls rely on is
trusted. No count of removed loops shows a saving.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when a published
operation's supplier-chosen result is replaced by a caller's choice, when
published calls are excluded or the published operation is retired, or when a
property of the whole operation that the requirement needs, or that the
contract publishes, stops being guaranteed by the supplier. It is mandatory even
when every known caller is inside the change, has moved to the bounded calls or
none is known, since the promise was published whoever currently uses it. Where
a result, call or property was never published, record that finding instead for
it; the other elements need the same finding before the operation itself is
retired, and are otherwise recorded as dropped. An operation that stays offered,
or stays as a caller-side routine that still delivers them, exempts only the
result, call and properties it still delivers, and only while it is offered; the
new bounded calls are not that retention. A property established elsewhere by a
named argument is recorded with that argument; where the supplier's published
guarantee of it ends, the record still names that end as a drop. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that a dropped property does not pass for a simplification.

- **Current promise:** the operation's published result, such as the lowest
  free descriptor, the calls that are published, and each property of the
  whole operation that the contract offers or the requirement needs, such as
  completeness or freedom from starvation, together with any observed behaviour
  consumers rely on beyond the statement.
- **Proposed revision:** the bounded calls' contracts, with the replaced
  result, the excluded calls and each property no party will guarantee named
  as dropped.
- **Classification:** for each, whether it is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), and the evidence. A still-published result, call or
  property needs its contract owner's decision even if labelled an incidental
  choice. Only an evidenced never-published incidental choice, or an authorised
  revision, lets this branch proceed. An outcome the operation was owed but
  never published still needs its accounting and its owner's approval for a
  drop.
- **Affected consumers:** each inventoried consumer of the operation or of an
  excluded call, what it relies on, and whether the bounded calls, or the
  caller-side routine, meet that need, and any whose use the inventory cannot
  see; or the finding that none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the operation's published contract
  and the required properties, and the recorded decision. The branch stays a
  proposal until that decision exists.
- **Alternatives that keep the promise:** keep the old operation as a
  caller-side routine over the bounded calls; keep the iteration with one owner
  and verify it with an invariant; weaken only a promise callers do not need;
  or leave the design as it is. Register these as alternatives before the
  revision is chosen.

## Result

**Contracts.** Each call does bounded work, and checks and performs one step,
such as claiming the slot the caller names if it is free and refusing
otherwise. The caller owns the iteration, the choice of resource and its
response to a refusal. Properties of the whole operation are guaranteed only
where the record says another argument establishes them. Where a published
result, call or property was changed or dropped, the requirement record names
what was dropped, who authorised it and the retirement condition, whoever has
moved or none is known.

**Preserved obligations.** Preserve each bounded step's effect as the old
operation's effect for the same choice, the old operation's promise for every
consumer that has not migrated, and every required property of the whole
operation by another argument. A property that no argument establishes is
dropped on the owner's recorded authorisation and earns no preservation credit.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Iterate over the state, or choose the resource | Moved from the operation to the caller or a caller-side library | Review of each caller's loop, and its termination |
| Perform one step and validate the caller's choice | Introduced for each bounded call | The per-call check |
| Check each operation on its own at every size | Moved from one unbounded check to bounded per-call checks | The check's time as the parameter grows |
| Find a resource whenever one exists (completeness) | Moved to the caller's iteration, outside the per-call check, where another argument establishes it. Where the supplier's published guarantee of it ends, dropped from the supplier's contract on the owner's recorded authorisation, with no preservation credit, even when a caller-side argument covers it; otherwise dropped likewise | The operation's own contract statement for publication; the record for the property; a test or argument for the caller's search |
| Keep every party free of starvation | As for completeness: moved to a named argument, or dropped with authorisation | The record for the property |
| Return the supplier-chosen result, such as the lowest free descriptor | Unchanged through the caller-side routine while it exists. Where it was published and the operation is retired or the result replaced, dropped whoever has moved or none is known, on the owner's recorded authorisation, with no preservation credit. Never published: removed on that finding, which exempts only the result | The operation's own contract statement for publication; the requirement record and the owner's decision. The consumer inventory supplies the affected consumers and never decides publication |
| Offer the old whole-search call | Unchanged while the operation or its caller-side routine exists. Where the call was published, retiring it drops it whoever has moved, on the owner's recorded authorisation, with no preservation credit; the bounded calls are different elements and do not stand in for it | The operation's own contract statement for the call; the requirement record and the owner's decision |
| Offer each excluded call | Dropped where published, whoever has moved or none is known, on the owner's recorded authorisation, with no preservation credit. Never published: removed on that finding | The operation's own contract statement for publication; the requirement record and the owner's decision |

**Costs and failure modes.** Each call costs more, since more calls make up
one task. Callers carry loops and handle refusals, and their loops are outside
the per-call check. A property that no party now establishes has left the
system, not merely the proof. The trusted initialisation may grow. An
interface bounded in the wrong place leaves the check as hard as before, and
nothing but measuring says which bound works.

## Check and recovery

Check **preservation** by comparing each bounded step's effect with the old
operation's for the same choice, by running the old operation's tests against
the caller-side routine, and by confirming that each uncovered property has its
argument or its recorded drop. These are proposed checks, not results.

Check **improvement** by measuring the per-call check's time as the resource
parameter grows, against the old operation's check. Falsifiers are a check
whose time still grows, a caller loop that fails to terminate or to find an
existing resource, a required property that no record covers, and a published
result, call or property dropped, or a published operation retired, with an
empty requirement record because no consumer outside the change was known or
every known caller had moved, and a published operation retired because only its
result was found unpublished.

**Inverse/recovery.** While the old operation exists, callers move back to it.
The bounded calls are withdrawn only while they were never published beyond the
change; once published, withdrawing them drops those calls on the owner's
decision and the record, whoever has stopped using them. After the old
operation is retired, restoring it is a contract change, and its check returns
to the unbounded form.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The check already scales at the sizes the requirement allows, or a property of the whole operation is required and has no other argument |
| `alternative-to` regroup | Keep the iteration with one current owner and verify it there with an invariant (unlinked) | Where the baseline holds the search in the operation and in a current caller-side library, give one of them all of it and compare that check with the bounded calls. If the scoped design holds only the operation, record that structural fact rather than invent a pair |
| `alternative-to` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | The unbounded work comes from a promise callers do not need, such as the lowest free descriptor: weakening it may remove the work instead of moving it |
| `inverse-of` | Move the iteration back into the operation (unlinked) | Callers' loops cost more than the check saved, or a dropped property turns out to be required; a contract change once the old operation is retired |

## Evidence

**Origin.** Adapted from CR's D6 design choice, carried as the synthesis's row
EK5.12 under caller-borne obligation. This entry routes it to
`joint-verification` instead, because the move adds caller work in exchange for
a narrower check. The routing predicate, preconditions, near miss, cases and
field structure are our synthesis. They are not quotations or claims that the
cited authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| Hyperkernel changed its interface so that each handler is free of unbounded loops, with user space choosing resources ("`dup(oldfd, newfd)` … requires user space to choose a new FD number"), and verification time did not grow when parameters were scaled 100× | CR-A §5.1 and §4.3 report Nelson et al. 2017 (R, a first-hand report of one system). CR D6 also cites Nelson et al. 2019. One survey only (CR-A); CR labels the row "Low to moderate", and CR-A's table "Weak to moderate" |
| The price: loops moved to user space; "the verifier does not guarantee that the free list contains all the free pages, or that the scheduler is free of starvation"; "hypercalls incurs a 5× overhead compared to syscall"; excluded calls; a larger trusted initialisation | CR-A §5.1 quoting Nelson et al. 2017, and CR-A's D6 row |
| The move removes, moves and drops obligations | CR §10.2 D6, A's R/M/D classification |
| There is "no general recipe for developing interfaces or encodings that are amenable to effective SMT solving", and "naïvely applying the Hyperkernel approach to verifying an existing kernel is unlikely to scale" | CR-A §5.1 quoting Nelson et al. 2017 |
| A finite interface is one of the counterexamples that bound where exponential verification cost applies | CR's counterexample list, from CR-A §4.3 (one report) |
| The routing to `joint-verification` rather than `caller-obligation`, and the `either` answer | New synthesis, reclassifying the synthesis row's placement |
| The relation to weakening the lowest-descriptor promise | CR-A's crosswalk names the finite interface beside the POSIX lowest-descriptor rule; the weakening entry's source for that rule is Clements et al. 2013 via DM. The relation is new synthesis |
| The unbounded-work and uncovered-property conditions, the caller-side routine, the branch and its dropped properties | New synthesis, applying DM C58's classification and the requirement-field pattern settled by `seed-contract-weakening-k142`, keyed on publication of the result, the call and each property, whoever currently uses the operation, not on the caller inventory (`publication-scoping-access-and-calls-k550`) |
| The boundary effect and near miss | New synthesis |
| The mechanism is catalogued at the API scale, driven by response size rather than by a check | Stocker & Zimmermann's Introduce Pagination (full access). Before: "An API operation returns a large sequence of Data Elements.", and clients report "that processing a large amount of data at once is challenging for them". After: "the client indicates the desired amount and position in the sequence of data in their request messages"; "More but smaller messages are exchanged after the refactoring has been applied." Via the catalogue-moves register, CM-42 (A). Our reading: the caller naming the position and amount is this entry's mechanism, and the added messages its call overhead. Its trigger names no check that fails to scale, so it gives no alias and no route here |
| A property of the whole sequence leaves the per-call scope | Stocker & Zimmermann: the ordering must stay consistent, "Otherwise, clients might receive inconsistent or duplicate results across multiple pages", and behind a load balancer either every page request reaches one instance, "effectively making the service stateful", or a cache is needed (Introduce Pagination). Via the catalogue-moves register, CM-42 (A). Supports the uncovered-property precondition: a consistent view of the whole sequence is a property of the whole operation, which the provider must now argue across calls |
| The old whole-result form can stay for existing callers, and keeps its cost | Stocker & Zimmermann: "Provide default values so that existing clients will continue to work.", returning everything as one page; "While this approach is backward-compatible, it does not remove any of the above smells." (Introduce Pagination). Via the catalogue-moves register, CM-42 (A). Supports the Transition field |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**What each source preserves.** Nelson et al. verify each handler against its
specification and state that their verifier does not guarantee a complete
free list or a scheduler free of starvation (via CR-A). Stocker & Zimmermann's API refactorings keep the
"feature set and semantics" but "can affect the API behavior as observed by
clients", and name no property of the whole sequence that the pages keep. This
entry's preservation preconditions are its own (catalogue-moves register
§8.1).

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10 (its column definitions) and
§10.2 row D6, and its counterexample list. Also used: the underlying
`docs/research/compositional-reasoning-a.md`, §4.3, §5.1, the D6 row of its
design-choice table, its agent-premise paragraph on interface design, and its
crosswalk to `decomposition-moves`. Access here is survey-mediated, with no
fresh read of Nelson et al. No primary text is quoted beyond the survey's
short quotations.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-42, §1
(access and licences) and §8.1. Its access was full for the *Interface
Refactoring Catalog*. The quotations are the register's, which it checked
against its saved source texts. The catalogue is CC BY-ND, so it is summarised
and briefly quoted, never adapted. The register files the candidate under
`caller-obligation` and asks whether this route adds that tag. It does not:
pagination adds caller sequencing rather than removing a duplicated protocol,
and a response-size reader would meet none of this route's preconditions. The
catalogue names Extract Information Holder as the alternative, which is the
register's CM-43 and is not related here.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-interface-granularity-k140`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. The synthesis places the row under caller-borne
obligation, but the move adds caller work rather than removing duplicated
caller work, so it routes to `joint-verification`, which answers `either`
because the evidence neither requires nor excludes interference. The Boundary
effect separates the iteration, and the typed regroup alternative is present.
The `requirement` field is triggered by a changed published result, excluded
calls or a dropped required property, and is present, scoped to that branch;
`checkability` states the narrower check and the properties it leaves out. The
router near miss tests the unbounded-work (well-formedness) condition. That is
a different fact from the contrast, which tests whether the check's cost
matters at the required sizes (quality). The evidence register holds the
record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `caller-obligation-merges-k208` merged the catalogue-moves register's
CM-42 as evidence, with no alias and no added route, stating what each source
preserves. No claim changed.

Substantive revision 2, by `publication-scoping-access-and-calls-k550`, is
material. It keys the `requirement` field on publication of the operation's
result, its call and each property its contract offers, not on whether every
caller is inside the change: the record is owed even when every known caller has
moved to the bounded calls or none is known, and only an element never
published, or one that the retained operation or caller-side routine still
delivers, exempts itself. The incidental-label sentence is replaced by the
contract owner's decision for any still-published result, call or property. The
Authority precondition, the result-preservation precondition, Application step
6, the Transition and its end condition, the Contracts text, the Preserved
obligations rows (with a new row for the old whole-search call), the falsifiers,
the Inverse/recovery paragraph, the positive case and the Evidence claim row
state the same test. Routes, aliases, relations and questions are unchanged and
no source support or quotation was added. Revision 1 had no recorded
application, so no exposure is carried.

Substantive revision 3, by `publication-scoping-access-and-calls-k566`
(integrating review `publication-scoping-access-and-calls-review-k565`), is
material. The Preserved obligations sentence of revision 2 let a required
property of the whole operation be preserved by a recorded drop, which
credited a drop as preservation and disagreed with the obligation rows below
it. A property is now preserved only by an argument that establishes it; one
that no argument establishes is dropped on the owner's recorded authorisation
with no preservation credit. No other section, route, alias, relation,
question, source or quotation changed. Revision 2 had no recorded application,
so no exposure is carried.

**Agent premise.** The human-era premise is that designing an interface a
solver can check needs scarce expert effort, and there is "no general recipe".
CR-A states the agent-era version as a hypothesis: an agent could search
interface variants and measure verification time. That is a hypothesis for the
trials. Cheaper search does not change what a finite interface leaves out:
the properties of the whole operation still need their argument or their
recorded drop, whoever designs the calls.

## Examples

**Invented positive case.** An invented block allocator for a storage device is
verified per operation. Its `allocate()` walks the free list to find a block,
and the check of `allocate` times out once the device has more than a few
thousand blocks. The allocator is changed so that `claim(block)` takes the
block the caller names, checks a bitmap entry and claims it or refuses. A
caller-side library keeps a map of likely free blocks and iterates over
`claim`. The check of `claim` no longer grows with the device. Completeness,
that a block is found whenever one is free, moves to the library and is covered
by the library's tests, not by the verified check, and the record says so. The
allocator's interface statement offers `allocate()`, its result and its
completeness to no one outside the repository, and the library and a few
internal callers are its only callers, so neither the call, its result nor the
property was published: `allocate()` is then removed on that finding for each,
with no requirement record. Had the statement offered it to separately released
callers, the record and the owner's decision would be owed before it was
retired, even if every known caller were inside the invented system.

**Invented contrast.** An invented file service's `open` returns the lowest
free slot in a table the requirement caps at 256 entries, and the lowest-slot
rule is a published promise. The check of `open` grows with the table, but at
256 entries it finishes in seconds. Moving the search to callers would change a
promise and add call overhead to save a cost that does not matter. This tests
the quality condition rather than the near miss's unbounded work. Leave it as
it is.
