---
id: weaken-an-over-specified-promise
substantive-revision: 4
title: Weaken an over-specified interface promise (embrace specification non-determinism)
kind: requirement
entanglements: [step-coordination, requirement-coupling]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [weaken an over-specified interface, remove an unnecessary promise, embrace specification non-determinism]
conditional: [requirement, transition]
---

# Weaken an over-specified interface promise

Adapted from row C42 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository) and the
requirement-move rule that the same survey records as C58. The cases below
are invented. They are not executions or results. Selection comes first: read
the route for your tag, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules that this entry answers to.

This is a **requirement** move. It proposes a changed promise, and it earns no
preservation credit for the property it drops. Its
[requirement change](#requirement-change) field states what must be decided
before it is applied.

## Selection

**Entanglement.** An interface promises a property that its consumers do not
need, such as an order, a specific or lowest identity, or one deterministic
choice among several acceptable ones. Keeping that property forces the
implementation to coordinate: operations that could otherwise run
independently must agree on a shared counter, lock or sequence. The coupling
comes from the promise, not from an implementation choice that could change
under it. Changing the implementation alone therefore cannot remove it.

### Route: step-coordination

**Choose when:** Operations must agree or run in order across owners, and the
ordering or agreement is required only to deliver a property the interface
promises; consumers' needed outcomes, classified before any weakening, do not
include that property; a weaker promise exists under which the operations
need no such agreement; and the promise's owner can authorise the revision.
Check [the preconditions](#conditions), especially the classification and the
consumer inventory.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the lowest-descriptor and specific-identity cases are the source
examples. The classification step is DM C58.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. This move applies
only when it is, because it changes that promise. If the promise does not
require the ordering, the coordination is an implementation choice, and moves
that keep the promise apply instead.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: requirement-coupling

**Choose when:** A promised property itself forces coupling between parts that
could otherwise be separated, and the property is not one of the consumers'
needed outcomes once classified; a weaker promise without it lets the parts
separate; and its owner can authorise the revision. Check
[the preconditions](#conditions).

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; both DM surveys put the promise, not the implementation, at the root of
the coupling.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `requirement-coupling` question asks whether the
coupling arises from a promised atomic result across independently failing
parties. The source cases fall on both sides. A lowest-descriptor promise
couples threads within one failure domain. A specific-identity promise can
couple partitions that fail independently. The move applies whatever the
answer.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The move changes what the interface promises. It
does not move a responsibility from its current owner: the provider still owns
the operation, and callers still own their use of its result. Any split that
the weaker promise then allows, such as partitioning an allocator, is a
separate move with its own boundary effect. The current-unit regroup
counter-move is not owed by this entry.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

**Signals:**

- `step-coordination`: independent callers contend on a counter, lock or
  sequence whose only purpose is to deliver an order or a specific value that
  the interface promises.
- `requirement-coupling`: a scaling or partitioning proposal fails because
  "the interface says so", and nobody can name a consumer who needs the
  promised property.
- `requirement-coupling`: the specification picks one result where several
  would satisfy every consumer, such as the lowest free slot or a sequential
  number.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The promised property is classified as an incidental choice or a proposed revision, not as a required user outcome or an external compatibility constraint | Preservation | Classify it first (DM C58). Trace each consumer's use of the property. Examples alone may not settle "incidental". An unresolved classification leaves the move inapplicable; return the question to the promise's owner |
| Every consumer that relies on the property is known, including consumers that rely on it without being promised it | Preservation | Inventory consumers by their observed use, not by the documentation alone (Hyrum's law, DM-A §1.6). An unknown consumer set keeps the old promise available |
| A weaker promise exists that satisfies every consumer's needed outcome and removes the coordination | Well-formedness | State the weaker promise, such as "some unused descriptor" or "some unique identity", and check it against each consumer's need |
| Under the weaker promise the operations no longer need agreement | Quality | For operations that commute under the weaker promise, a scalable, conflict-free implementation exists (Clements et al. 2013, via DM-A §1.3). Commutativity is sufficient, not necessary. An unsupported prediction makes this a probe candidate |
| Promises derived from the stronger one are identified | Preservation | List guarantees built on the property, such as a report's ordering. Each is revised, restated or given its own owner |
| The promise's owner authorises the revision | Authority | A changed promise goes to the owner of that promise. A design session alone cannot decide which consumer outcome to give up (DM-B M16) |

**Contraindications and alternatives.** If the property is a required outcome,
such as a compliance ordering, keep the promise. Coordinate only where it is
required (the step-coordination entries), or coordinate once at a late point
with [accumulate, then coordinate once](entry-accumulate-then-coordinate-once.md).
If existing consumers cannot migrate, or the promise's owner will not retire
it, [offer the weaker promise as an
opt-in](entry-offer-a-weaker-opt-in-variant.md) beside the old one (DM C60).
If the requirement refers to something the system cannot observe,
[restate the requirement in observable terms](entry-restate-a-requirement-in-observable-terms.md) (DM C59) instead of weakening it. If nothing contends on
the coordination, leave the design as it is.

**Near miss.** An accounting service promises gap-free sequential invoice
numbers across all its partitions, and the global counter throttles invoice
creation. It looks like a "lowest or next identity" promise that "some unique
number" would satisfy. But the numbering is a legal requirement for the
issuing business, so the classification finds a required external outcome,
not an incidental choice. The distinguishing fact is the classification.
Keep the promise and look for a transformation that preserves it, such as
assigning the number once at a late commit point.

**Forces.** A weaker promise lets independent operations proceed without
agreement. Consumers can no longer rely on the property, and some relied on it
anyway. Two variants of the operation may need to be maintained while
consumers migrate. (DM C42, C58, C60)

<a id="requirement-change"></a>
**Requirement change (conditional field).** Complete this record before
applying the move, and keep it with the campaign's requirement record, apart
from the decomposition work. That keeps the change from passing for a
simplification. Retiring the stronger variant later drops the published
property for every consumer and needs this record again, for that change.

- **Current promise:** the exact property as stated, and the observed
  behaviour consumers rely on where it goes beyond the statement.
- **Proposed revision:** the weaker promise, stated as positively as the old
  one (for example, "returns some unused descriptor"), with the anomalies it
  admits named.
- **Classification:** required user outcome, external compatibility
  constraint, incidental choice or proposed revision (DM C58), and the evidence
  for it. Any still-published promise needs its contract owner's decision,
  even if labelled incidental. Only an evidenced never-published incidental
  choice, or an authorised revision, lets the move proceed. An owed
  never-published outcome still needs its accounting and its owner's approval
  for a drop.
- **Affected consumers:** each consumer that uses the property, what it uses it
  for, and whether the weaker promise meets that need. Also list the promises
  derived from the property. An empty inventory authorises no drop: the
  promise was published whoever relied on it.
- **Authorising owner:** the party who owns the promise, and the recorded
  decision. The move stays a proposal until that decision exists.
- **Alternatives that keep the promise:** coordinate only where the promise
  requires it, coordinate once at a late point, or offer the weaker promise as
  an opt-in (DM C54, C60). Leaving the design as it is also remains available.
  Register these as alternatives before the revision is chosen.

## Application

1. The designer names the promised property and the coordination it forces,
   such as the counter, lock or sequence the implementation shares for it.
2. The designer classifies the property and inventories its consumers by
   observed use, then completes the requirement change record.
3. The designer states the weaker promise and checks it against every
   consumer's need, and checks that the operations no longer need agreement
   under it.
4. The promise's owner decides. Without that decision the move stays a
   proposal, and the unchanged interface remains the baseline.
5. The weaker promise is published, as an opt-in variant where consumers still
   depend on the old one. A separate move then changes the implementation or
   the partitioning that the weaker promise allows.

**Transition (conditional field).** Consumers outside the change can observe
the dropped property, so they need a transition. Publish the weaker promise as
a new, opt-in operation or flag, and keep the stronger one unchanged for the
consumers that have not moved (DM C60). Each is a supported stopping state:
consumers that opt in get the weaker promise, and the rest keep the old one.
The owner of the promise retires the stronger variant only on a requirement
record of its own and the owner's recorded decision, whoever has moved and
whether or not a known consumer still relies on it. Until then the transition has
the opt-in entry's boundary: weak calls need no agreement with one another,
but stronger-variant calls still observe every result, including the weak
calls', so that coordination stays. Once the stronger variant is retired, no
call owes it.

## Result

**Contracts.** The provider guarantees the weaker promise, and the stronger one
where it remains an opt-out or legacy variant. Callers of the weaker variant
rely only on the weaker promise. The requirement record names what was
dropped, who authorised it and which anomalies callers may now observe.

**Preserved obligations.** Every consumer-needed outcome is preserved. So are
all the operation's other results and errors, and every promise that did not
depend on the dropped property.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Deliver the promised property (the order, the specific value) | Dropped for callers of the weaker variant, on the owner's recorded authorisation, with no preservation credit. Unchanged for the stronger variant while it exists | The requirement record and the owner's decision |
| Coordinate operations to maintain the property | Removed between weak-variant calls: no party owes it there. While the stronger variant exists, its calls still observe every result, including the weak calls', so that coordination stays; it is removed when the stronger variant is retired | Inspection that the weaker promise demands no agreement between two weak-variant calls, and, after retirement, that no promise still demands the agreement |
| Do not rely on the dropped property | Introduced for callers of the weaker variant | Consumer inventory and caller review; tests that vary the returned choice |
| Satisfy the rest of the contract, such as uniqueness or validity | Unchanged in the provider | Existing checks of the operation |
| Keep promises derived from the property true | Moved to a named owner, or revised in the same requirement record | The derived-promise list |

**Costs and failure modes.** Consumers that relied on the property without
being promised it break when they move to the weaker variant. Two variants
must be maintained until the stronger one is retired. A promise classified
wrongly as incidental removes a required outcome, and faster code cannot
compensate for that (DM C58). A weaker promise that still needs agreement
removes a guarantee without removing the coupling.

## Check and recovery

Check **preservation** by confirming that each consumer's needed outcome holds
under the weaker promise and that the other results and errors are unchanged,
including stronger-variant behaviour while weak calls run alongside. Test a
weak-variant caller against implementations that return different acceptable
choices. A consumer that fails when the returned choice varies, a derived
promise that silently became false, and a published stronger variant retired
with no requirement record because no known consumer relies on it, falsify
preservation. These are proposed
checks, not results.

Check **improvement** by showing that the weaker promise lets two weak-variant
calls proceed without agreeing: under it they commute. The implementation that
exploits this, such as partitioning an allocator, is a separate move
(application step 5), with its own check. While the stronger variant exists,
the permitted boundary is agreement between stronger-variant calls and all
others; after its retirement there is none. Falsifiers are a pair of weak
calls whose results must agree under the weaker promise, and, after
retirement, any agreement the remaining promise still demands.

**Inverse/recovery.** While the stronger variant exists, recovery moves
consumers back to it, and nothing else changes; withdrawing the weaker variant
once it is published drops what it promised, on its own requirement record,
whoever has moved. After the stronger variant is retired,
restoring the property is a new requirement change that reintroduces the
coordination. Consumers built on the weaker promise can remain.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | Nothing contends on the coordination, or the promise's owner does not authorise the revision |
| `requires` | Classify the obligation before weakening it: the calling process's classification of the promise (DM C58; a process step, not an entry) | Every application; the classification decides whether the move may proceed |
| `alternative-to` | [Offer a weaker variant as an opt-in](entry-offer-a-weaker-opt-in-variant.md) beside the old one (DM C60) | Existing consumers depend on the stronger promise, or its owner will not retire it; this is also this entry's transition route, whose coordination boundary this entry shares until retirement |
| `alternative-to` | [Accumulate, then coordinate once](entry-accumulate-then-coordinate-once.md) | The property is required, but only by a later observer; assign it at commit, as in the sequential-identity case |
| `alternative-to` | [Restate a requirement in observable terms](entry-restate-a-requirement-in-observable-terms.md) (DM C59) | The promise refers to something the system cannot observe |
| `inverse-of` | Restore the stronger promise (unlinked) | Consumers need the property after all; a new requirement change |

## Evidence

**Origin.** Adapted from DM's C42 transformation, with the classification rule
of C58 and the opt-in transition of C60. The routing predicates, precondition
typing, requirement change record layout, near miss, cases and field structure
are our synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Replacement scope must distinguish still-needed behaviour from dispensable legacy choices | Cartwright, Horn and Lewis's [Feature Parity](https://martinfowler.com/articles/patterns-legacy-displacement/feature-parity.html), How It Works / When to Use It / Alternative approaches and the three named examples; fresh public primary read, via catalogue-evolution CE-08 (A for advice; R for the reported cases). General-form support for classification and consumer discovery only. **Our mapping:** an obsolete feature or blanket replacement scope is not itself a published property forcing coordination, so the full weakening predicate is not established. The successful fixed financial-calculation replacement rules out a categorical anti-replacement reading. An authority protocol, general equivalence oracle and cheap-equivalence cost comparison remain unsupported |
| Promising more than consumers need is a design error that restricts the implementations one can build | DM C42 reports Parnas 1972 on the first KWIC design's prescribed order (A). Both underlying surveys cite Parnas, so this strand is correlated, not corroborated |
| When interface operations commute, they can be implemented to scale; weakening the specification can make them commute | DM C42 and DM-A report Clements et al. 2013 (T+M): the lowest-descriptor promise and the opt-in `O_ANYFD`. Commutativity is sufficient, not necessary |
| A restated identity invariant removes coordination until commit | DM-A reports Bailis et al. 2014 (T+X): "some unique ID", with the sequential identity assigned at commit |
| The specific-identity case at record scale: a uniqueness rule over a value the caller chooses needs coordination, and over a value the system chooses does not (the mechanism claim's specific-identity source case, and the weaker-promise precondition's example) | Bailis et al. 2014 (T): the paper distinguishes "grant this record this specific, unique ID" from "grant this record some unique ID", and calls the difference subtle. Via the catalogue-coordination register, CC-12, which also reads the paper's table as giving uniqueness confluent where the system chooses the value and not confluent where a specific value is chosen; that reading is the register's paraphrase. **The same source** as the row above, read in full by the register: it confirms DM-A's report and is not independent corroboration. The commit-time assignment in that row stays DM-A's; the register gives it to another candidate. What the restatement drops, the caller's choice of a specific value (register §4.6), is the property this entry's requirement record names as dropped |
| Callers depend on observed behaviour whatever the contract says | DM-A reports Hyrum's law (R); DM-A holds, as a hypothesis, that it binds agents at least as tightly |
| Classify the obligation before weakening it; a real requirement change needs acceptance | DM C58, B-M16's worked examples (Parnas; Vernon III); B's four-kind table is survey inference |
| A promised automatic coupling between two parts can be stronger than consumers need, and weakening it lets each part act, and hold its state, on its own | Jackson's Loosen, the stated dual of Tighten (NFM 2022 §3.3): "Obviously, the two concepts need to work in concert together, but in practice the synchronization has sometimes been too tight." (§5.3); after loosening, "each concept has its own point, so that focus and exposure can be sam- pled independently." (§4.6; the paper's line break). Via the catalogue-moves register, CM-60 (A: worked examples from familiar products). Our reading: where the synchronisation's always-on coupling is the promised property, classified as not a needed outcome, and the weaker promise itself serves each party that needs the coupled result, by a narrower condition that still covers its cases or an option it turns on, or no party needs it, loosening is this entry's `requirement-coupling` case at the scale of a product's concepts, and giving each concept its own copy of the formerly shared state is the separate move the Boundary effect names. Loosening that instead leaves a party that needs the coupled result to produce it itself (the source's trade-off of automation against control, §3.3) does not meet this entry's weaker-promise precondition: it transfers the coordination to that party rather than removing it. The stronger variant this entry's transition keeps does not rescue it, since its owner may retire that variant. That case is not this entry's; [tighten a synchronisation](entry-tighten-a-synchronisation.md) names it in its recovery as an unlinked inverse. That entry's linked `inverse-of` row names this entry for the case above |
| Relaxing a published promise is a requirement change: its owner must authorise it, and consumers who rely on the promise constrain it | Stocker & Zimmermann's Relax Evolution Strategy (*Interface Refactoring Catalog*), which moves an API between evolution patterns, for example from Two in Production to a Limited Lifetime Guarantee. Its trade-offs: "Not having to maintain different versions in parallel makes the provider team more flexible, but limits the options client developers have."; and "reducing these guarantees for the current version may not be feasible without risking contractual or trust issues". Separately, its advice on timing is that "this refactoring is best applied when planning and releasing a new major version". Via the catalogue-moves register, CM-65 (A: the authors' sample applications and writers' workshops). Our reading: the trade-offs support this entry's authority precondition and its Forces (consumers relied on the property), and nothing more. **Not this entry's case:** the source's before-condition, clients who "complain, for instance about the slow speed of API innovations", with the smells of version sprawl and release inertia, is a cost of keeping versions, not a coordination the promise forces between parts; and the register's CM-90 reads a lifecycle guarantee as "not an architectural construct but a documentation element". A relaxation driven by that cost is the promise owner's requirement decision, which no entry makes. The timing advice and "fewer transitions make sense" are the source's, recorded and not adopted; this entry retires a stronger variant only on its owner's recorded decision and a requirement record of its own, whatever the consumer inventory shows. Separately, by our reading of its name, Zimmermann's "BASEify" (remove ACID; SummerSOC 2015 Table 6, name only) relaxes a promised atomic result, the fact this entry's `requirement-coupling` question asks about. The register gives it no before-condition, so it supports nothing beyond that reading and gives no alias |
| A synchronous response that waits on another party couples their availability, and a partial outcome now, completed later, removes that coupling | Richardson: "Runtime coupling is the degree to which the availability of one service is affected by the availability of another service."; "the Order Service cannot respond to the POST request until the Customer Service responds to it." One remedy is to "respond to a synchronous request with a partial outcome and then asynchronously complete the operation.", which "makes the client more complex since it must be able to handle partial outcomes" (Minimize runtime coupling; full). *The Hard Parts*: "if Service C goes down, all other services become nonoperational because of a transitive dependency" (ch. 7; full). Via the catalogue-forces register, CF-66 (A). Our reading: where the complete outcome at response time is the promised property, classified as not a needed outcome, and the provider still completes the operation, the partial outcome is this entry's `requirement-coupling` case across independently failing parties, and the client's handling of the pending state is the Forces' cost that consumers can no longer rely on the property. For a client that needs the complete outcome before it can proceed, the property is a needed outcome, so the classification precondition fails and this entry does not apply to it. Richardson's other remedy, one service for all of the operation's subdomains, is recorded in the register and not adopted here |
| Parnas's sentence on the prescribed order, which the first row's claim rests on, from a full read of the paper | "By prescribing the order for the shifts we have given more information than necessary and so unnecessarily restricted the class of systems that we can build without changing the definitions." (Parnas 1972, the circular-shift correction; full access). Via the catalogue-forces register, CF-40 (A: the KWIC thought experiment). **The same source and sentence** as the first row, which DM-A also quotes: the register's full read confirms it and is not independent corroboration. The first row's design-error wording is in DM-A's continuation of the passage, not in the register's record. Supports the Entanglement's two claims: the interface gives more than is necessary, and the definition has to change, since changing the implementation alone cannot remove the restriction. Parnas states a restriction on the systems that can be built. He names no agreement between operations and no parts held together, so the sentence shows neither route's coupling clause; those rest on the rows for Clements et al. and Bailis et al. |
| The routing answers, precondition typing, requirement change record layout, near miss, and the transition's coordination boundary shared with the opt-in entry | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**What each source preserves.** The preservation preconditions are this
entry's own. Jackson's Loosen changes a concept design and keeps each
concept's own actions: by his invariant, a synchronisation can "only restrict
which actions happen" (§2.2, via the register, CM-60), so loosening only
widens the histories the application allows. It forbids no history: the
trigger followed by the follow-up stays permitted. What it gives up is the
guarantee that the trigger is always followed by the follow-up, which this
entry records as dropped for callers of the weaker promise, not preserved.
The *Interface Refactoring Catalog* states its own invariant for Relax
Evolution Strategy and its dual: "Both these actions do not change the API
structure, but its developmental qualities and support properties." It
guarantees the API's structure only, at the moment of the change; retiring a
version later withdraws that structure from the version's clients. It
discharges none of this entry's preservation preconditions, and the entry
credits it with none. Richardson's partial outcome keeps only the eventual
completion of the operation; the immediacy it gives up is dropped for the
clients of the weaker promise, not preserved (our reading).

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.6 row C42, §8.7 row C54 and §8.8
rows C58–C60. Also used: the underlying `docs/research/decomposition-moves-a.md`
rows 37 and 53, its interface notes and its requirement-change cases table, and
`docs/research/decomposition-moves-b.md` row M16. Access here is
survey-mediated, not a fresh primary-source read. No primary text is quoted
beyond the survey's own short quotations, and no permission to reproduce
primary prose, code or figures is inferred from survey access.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-60
and §1 (access and licences). The register's access was full for Jackson's
preprint, blog posts and talk decks; the quotations are the register's, which
it checked against its saved source texts. No licence was found for that
material, so it is summarised and briefly quoted, and no passage is adapted.

The merge of CM-65 used the same register's CM-65, §1, and CM-90 for the
reading of a lifecycle guarantee. Its access was full
for the *Interface Refactoring Catalog*, whose CC BY-ND 4.0 licence forbids
distributing an adapted version, so the catalogue is summarised in our own
words with short attributed quotations, each the register's. BASEify is a name
from Zimmermann's SummerSOC 2015 table only, with no licence found.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-66
and §1 (access and licences). Its access was full for Richardson's force page
and *The Hard Parts* chapter 7. The quotations are the register's, which it
checked against its saved source texts. Both are summarise-only, and nothing
here adapts their wording. The criterion's name, runtime coupling, gave no
alias: it names the coupling, not this move.

A second catalogue-forces merge used the same register's CF-40 and §1. Its
access was full for Parnas 1972, from a course copy; the quotation is the
register's, which it checked against its saved source text. The paper is
summarise-only here, and nothing adapts its wording. CF-40's criterion, pull
complexity down, gave no alias, and its other strands are evidence in other
entries, as the evidence register's disposition for CF-40 lists. Parnas's remark judges
a definition and states no preserved invariant.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-12 and its §1, §4.2 and §4.6. That register read Bailis et al. 2014 in
full, from the arXiv extended version, whose licence allows no derivatives, so
the paper is summarised in our own words; the quotations are the register's
checked quotations. CC-12's other restatements are evidence in
`coordinate-only-the-non-confluent-pairs`, as the evidence register's
disposition for CC-12 lists.

The catalogue-evolution merge used `docs/research/catalogue-evolution-a.md`
CE-08, §1 and §5.2, with a fresh full read of Cartwright, Horn and Lewis's
public Feature Parity article. The scoped disposition and locator mapping
are in `docs/catalogue-evidence/evolution-experience-and-parity-k507.md` in
the repository. Copyrighted text is summarised only; no quotation or figure
is reproduced. Feature Parity names a replacement approach, not this move,
so it gives no alias. Its business-scope alternatives are recorded, not
adopted as weakening or a general preference against replacement. The entry's
own authority, retained-outcome and transition duties keep their provenance.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Author of revision 1: the commissioned seed session
`seed-contract-weakening-k137`. Author and admitter of revision 2: the
integration session `seed-promise-revision-k162`, acting under the repository
owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Author and admitter of revision 3:
`publication-scoping-incidental-label-c-k554`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Author and admitter of revision 4: the integration session
`publication-scoping-incidental-label-c-k574`, integrating review
`publication-scoping-incidental-label-c-k573`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — the review `seed-promise-revision-k161` read
revision 1, and each revision was authored and admitted by one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. `step-coordination` answers `yes`, because the
predicate requires the promise to demand the ordering. `requirement-coupling`
answers `either`, because the source cases differ on independent failure. The
triggered `requirement` field and the declared `transition` field are
present. The invoice-numbering near miss tests classification (preservation).
That is a different fact from the contrast's quality condition. The first
requirement-change pattern was reviewed by `seed-contract-weakening-k141`.
The evidence register holds the record.

**Revision record.** Substantive revision 4, by
`publication-scoping-incidental-label-c-k574` integrating review
`publication-scoping-incidental-label-c-k573` (F4), repairs two readers of the
retirement sentence that revision 3 left. The evidence row on Stocker &
Zimmermann's Relax Evolution Strategy (CM-65), which said this entry retires a
stronger variant only on its consumer inventory, now says on its owner's
recorded decision and a requirement record of its own, whatever the inventory
shows. The positive example, which kept ordered `submit` until no consumer
used it, now says the retirement is a separate decision on a record of its
own, which the earlier approval of the weaker operation did not supply. No
field, route, precondition or obligation changed, and no quotation was added.
Revision 3 had no recorded application, so no exposure is carried.
Revision 3, by
`publication-scoping-incidental-label-c-k554`, repairs the requirement record
under the guide's Conditional fields rule. Its Classification line now says any
still-published promise needs its contract owner's decision, even if labelled
incidental, that only an evidenced never-published incidental choice or an
authorised revision lets the move proceed, and that an owed never-published
outcome still needs its accounting and its owner's approval for a drop. The
Transition retired the stronger variant once the consumer inventory showed no
consumer relying on it, which keyed a published property's removal on the
inventory; the owner's decision on a record of its own now governs, the field
says retiring the stronger variant needs the record again, the Affected
consumers line says an empty inventory authorises no drop, the recovery treats
withdrawing the published weaker variant as a drop, and a preservation
falsifier names the unrecorded retirement. The evidence row on Jackson's
Loosen, which described the stronger variant as retired once no consumer
relies on it, now says its owner may retire it. The routes, the preconditions,
the obligations and the examples were read whole and left, and no quotation was
added. Revision 2 had no recorded application, so no exposure is carried.
Substantive revision 2: the review
`seed-promise-revision-k161` (F2) found that revision 1's transition and
obligation check required weak-variant paths to share no coordination with
strong ones, which rejects the mixed coordination the linked opt-in entry
permits, and that its improvement check mixed preservation falsifiers with the
implementation. Revision 2 adopts the opt-in entry's boundary until
retirement, moves those falsifiers to the preservation check, defers the
implementation to its separate move, names owner retention as a route to the
opt-in, and states the scalability rule as DM-A §1.3 reports it. Routes,
predicates, the near miss and the contrast are unchanged. Revision 1 had no
recorded application, so no exposure is carried. Consumers identify this text
by its enclosing VCS commit or export digest. Earlier, on revision 1: an editorial
change by `seed-coordination-avoidance-k151` linked the now-admitted
late-point alternative (DM C54); no claim changed. An editorial change by
`seed-promise-revision-k156` linked the now-admitted opt-in alternative (DM
C60) and named the classification it `requires` as the calling process's step
(DM C58), which is not a catalogue entry; no claim changed. On revision 2, an
editorial change by `seed-environment-assumptions-k157` linked the
now-admitted observable-terms alternative (DM C59); no claim changed. An editorial change by `worked-examples-k30` named the worked example in Examples; no claim changed. An editorial change by `composition-tighten-loosen-k251` merged the loosening side of the catalogue-moves register's CM-60: an evidence row for Jackson's Loosen, a paragraph stating what each source preserves, and mining provenance. No alias, relation, mechanism, predicate, answer, preservation or check changed. An editorial change by `composition-tighten-loosen-k254`, integrating review `composition-tighten-loosen-k253` (F2), narrowed that evidence row's reading to loosening in which the weaker promise itself serves each party that needs the coupled result, or none needs it, recorded loosening that hands the follow-up back to such a party as not this entry's case, and corrected the paragraph on what each source preserves: the guarantee is dropped, and the coupled history stays permitted. No alias, relation, mechanism, predicate, answer, preservation or check changed. An editorial change by `promises-relax-and-exclude-k257` merged the catalogue-moves register's CM-65 as evidence only: an evidence row in which the *Interface Refactoring Catalog*'s Relax Evolution Strategy supports the authority precondition and the Forces, and is recorded as not this entry's case (its driver is a cost of keeping versions, not a coordination the promise forces), with Zimmermann's BASEify read by its name only; a paragraph on what that catalogue preserves; and mining provenance. No alias, relation, mechanism, predicate, answer, preservation or check changed. An editorial change by `forces-invariants-and-requirements-k262` merged the catalogue-forces register's CF-66 as evidence only: an evidence row reading Richardson's partial-outcome remedy as this entry's `requirement-coupling` case where the complete outcome is not a needed one, and as not its case for a client that needs it; a sentence on what it preserves; and mining provenance. No alias, relation, mechanism, predicate, answer, preservation or check changed. An editorial change by `forces-caller-obligation-k266` merged Parnas's strand of the catalogue-forces register's CF-40 as evidence only: an evidence row giving the sentence behind the first row from the register's full read of the paper, as a confirmed reading of the same source, and mining provenance. No alias, relation, mechanism, predicate, answer, preservation or check changed. An editorial change by `coordination-confluence-k361` merged the catalogue-coordination register's CC-12 as evidence only: an evidence row giving Bailis et al.'s specific-versus-some-unique-identity sentence from the register's full read of the paper, as a confirmed reading of the source behind the row before it, and mining provenance. No alias, relation, mechanism, predicate, answer, preservation or check changed.

An editorial change by `evolution-experience-and-parity-k507` merged CE-08
as general-form evidence for classification and consumer discovery only,
recording the successful fixed-calculation replacement as a limit on an
anti-replacement reading. No full-predicate or preservation credit is added;
no semantic field, alias, relation or substantive revision changed. Admission
and untested exposure remain.

**Agent premise.** The human-era premise is that negotiating a promise change
with consumers is slow and costly, so over-specified promises persist. DM-B's
reading is that an agent can produce weaker alternatives and consumer
inventories cheaply, but cannot decide which user outcome to give up. That
decision stays with the promise's owner. DM-A holds, as a hypothesis, that
agent callers depend on observed behaviour at least as much as humans do. The
consumer inventory then matters more, not less. Both are hypotheses for the
trials.

## Examples

**Invented positive case.** A job-queue service promises that `submit` returns
strictly increasing job numbers across all producers. It keeps one global
counter for this, and producers on different partitions contend on it.
Tracing the consumers shows that they use a job number only as a handle for
status lookups. One dashboard sorts by it, and it could sort by submission time
instead. The team classifies the order as incidental. The service owner
approves the revision "returns some unique job number", published as an opt-in
`submit_unordered`. The dashboard moves to submission-time sorting, and the
ordered `submit` stays in place. Once every known producer has moved, the
service owner may retire it, but that is a separate decision on a requirement
record of its own: the earlier approval authorised the weaker operation, and
no consumer's moving authorises the retirement. Test producers against an
implementation that returns numbers out of order.

**Invented contrast.** A single-process configuration loader promises to
return keys in sorted order. Nothing runs concurrently, and producing the order
costs one sort of a few dozen keys. Weakening the promise would remove no
coordination and would risk breaking any consumer that prints the keys. This
tests the quality condition, not the near miss's classification: the promise
may be incidental, but it couples nothing. Leave it as it is.

**Worked example.** The skill's `references/example-from-a-brief.md` replays KWIC, whose redesign removes the circular shifter's order promise, beside a contrasting case. It is a replay, not an application record, and leaves this entry untested.
