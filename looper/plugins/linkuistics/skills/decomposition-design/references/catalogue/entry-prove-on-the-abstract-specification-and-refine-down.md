---
id: prove-on-the-abstract-specification-and-refine-down
substantive-revision: 1
title: Prove a property on the abstract specification and carry it down by refinement
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [abstract specification, refine down, refinement proof, prove at the abstract level, carry a property down by refinement]
conditional: [checkability, transition]
---

# Prove a property on the abstract specification and carry it down by refinement

Adapted from row D27 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK10.16. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

A named property that, proved against the code, depends on every operation that
touches the state, is stated and proved on an **abstract specification** of the
system instead: a smaller model of its state and behaviour, in a vocabulary that
leaves out the implementation's data structures. The implementation is then
shown to **refine** that specification, and the property is carried down to the
code by the refinement. On CR-A's reading, the refinement proof is paid once and
can serve every property proved above it. The obligation moves; it does not
vanish. The whole-system invariants that made the code-level proof dear sit inside
the refinement proof, and only a property that refinement preserves can be carried
down. The one measured case, a microkernel project, proved one property against
the abstract specification for an order of magnitude less than its authors'
estimate of the code-level cost, and neither survey says whether that figure
includes the refinement. The same authors needed a costly change to the
specification for a property of another shape.

## Selection

**Entanglement.** An invented document-sharing service has four state owners,
the document store, the grant table, the share-link table and the folder tree
that grants inherit down, and an edit API of forty handlers that read and change
them. The property to be
checked is that no edit changes a document its caller lacks write authority
over. Checked against the code, each handler's proof has to consider every other
handler that can change a grant, a link or a folder's inheritance, and a change
to how one handler reads a grant reopens the proof across all forty. The team
writes a small abstract specification instead: a state of documents and grants,
six actions, and the rule that an edit action succeeds only under a write grant.
The property is proved once on that model. Each handler is then shown to refine
the actions it implements.

### Route: joint-verification

**Choose when:** A named property is one that, checked against the code, depends
on the operations and invariants of several state owners together, so that a
change to one owner reopens the proof across the others; the property can be
stated in the vocabulary of an abstract specification of the system, without
the implementation's data structures; the property is one that refinement
preserves (integrity is the source's case; a property relating pairs of runs is
not generally preserved); and the refinement proof is affordable, because it is needed anyway
or serves more than one property. Check [the preconditions](#conditions),
especially the preservation condition and the refinement-cost condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The mechanism and its one measured case are Klein et al.'s, via CR D27 and
CR-A §3.6 and §5.3. That the refinement is paid once, and that only
refinement-preserved properties transfer, are CR D27's column and CR-A §5.3's
reading, not statements the surveys quote from the source. The failure cases for
properties over pairs of runs are Clarkson & Schneider's and McCullough's, via
CR-A §2.3; the reading that the confidentiality proof needed the specification
changed first is CR-A's. The affordability condition, the wish that the abstract
specification be checked against the requirement and the reading of the figure as
marginal are synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. Before the move it does:
the code-level proof of the property has to hold the operations of every owner
of the state together, and the move exists to replace that with a proof over one
abstract state and a refinement. Where the property is already local to one
owner, the honest answer is `no`, which this route does not accept, so the entry
is not retrieved there. It is not offered under `no`, because the source's case
is of a property that needed the whole kernel's operations. The same mechanism
could serve a single owner whose many operations share one global invariant; no
source reports that case, so the entry does not claim it, and a reader in that
situation reaches it only through the baseline. The survey states the mechanism,
its cost and its limit; placing it under the interference fact is the
synthesis's EK10 placement, not a property the sources state.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The implementation's components, owners and
interfaces do not change. The abstract specification describes the same system's
behaviour at a coarser vocabulary, and no responsibility or invariant is divided
among owners. What changes is where the argument for the property sits: on the
abstract specification and the refinement, instead of on the code. No
current-unit regroup alternative is owed. A designer who restructures the code
into layers so that each layer can be checked alone is applying
[a different move](entry-verify-in-thin-layers-one-state-view-each.md) with its
own contract.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: proving the property against the code means proving
  invariants that must hold across all the code's operations and are broken by
  a change in any of them. In the project behind the measured case, about 80% of
  the properties shown related to preserving invariants, and 80% of the effort
  in its first refinement went into establishing them (Klein et al. 2009, via
  CR-A §3.4).
- `joint-verification`: the property can be stated in terms of an abstract
  view of the system's state and actions that already exists or is being
  written for another purpose, and does not mention data structures or timing
  below that view (a synthesis reading of CR D27's condition that the property
  be one that refinement preserves).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The property is preserved by refinement | Preservation | Classify the property. The source's measured case is an integrity property (the surveys do not define it; a gloss such as no write without authority is this entry's). CR D27's condition is that only refinement-preserved properties transfer. CR-A §2.3 gives the failing side: confidentiality "relates pairs of runs", and "such properties are not generally preserved by refinement"; refinement "can invalidate a hyperproperty", and works only for subset-closed ones (Clarkson & Schneider 2010); restrictiveness "is not preserved by implementation" (McCullough 1988). Neither survey gives a test for the class, so classify the property against Clarkson & Schneider before relying on the route. Where it relates pairs of runs and is not shown to be subset-closed, the abstract-level proof is not shown to transfer, and the property is outside this route until the specification changes (see the contrast below) |
| The abstract specification states the property in its own vocabulary and matches what the owner of the requirement means | Well-formedness | Write the property in the specification's terms, and have the requirement's owner read the specification against the requirement. The property is only as good as the specification: CR-B says that "selecting the right observable behaviour remains a task", and CR records generated specifications that are "too weak", so a specification that omits an obligation makes the proof easy and the claim empty |
| A refinement relation from the implementation to the abstract specification can be stated, with any auxiliary variables it needs | Well-formedness | State the relation, and list any history or prophecy variables. CR-A §2.1 records that a refinement mapping may not exist without them (Abadi & Lamport 1991, T). Auxiliary state is a cost the specification must carry and the code does not |
| The refinement proof already exists, or serves more than one property, or the property could not otherwise be proved | Quality | Count the properties the refinement would carry and estimate the refinement from its invariants, which took 80% of the effort in the source's first refinement ("80 % of the effort in the first refinement went into establishing invariants, only 20 % into the actual correspondence proof", Klein et al. 2009, via CR-A §3.4). CR-A §5.3 reads the layering as "paid for once and reused for each property proved above it"; no survey compares the total cost of one property proved this way, refinement included, with the code-level proof. Where the refinement is new and one property is wanted, the saving is unpriced and the move is a probe candidate |
| The abstract specification, the refinement and the invariants are kept in step with the code | Quality | Record who updates them on a code change, and which changes reach them. In the source project a change to reply capabilities was under 5% of the code and "about 1 py or 17 % of the original proof effort to re-verify" (Klein et al. 2009, via CR-A §3.5; §3.6 repeats it). A change that alters a global invariant is re-proved across the refinement, whatever its size in code |
| The implementation's concurrency is outside the refinement's scope, or the refinement relates its interleavings | Preservation | The measured case is of an event-based, single-core kernel (CR-A §5.1), which took concurrency out of scope. The surveys report abstract-level verification of a distributed implementation in one other row, IronFleet's (CR D12: the protocol verified abstractly and the implementation proved to refine it, with the reduction argument on paper; CR grades it Correlated and CR-A Weak), which the register keeps as a disposition, and CertiKOS's per-layer interleaving assumptions concern layered proofs (CR-A §5.2). This entry claims nothing for an implementation whose interleavings are in scope. Where concurrency is in scope, state it with [a rely and a guarantee for each thread](entry-give-each-thread-a-rely-and-a-guarantee.md) or [take it out of the verified scope](entry-take-concurrency-out-of-the-verified-scope.md) first |
| The owner of the requirement accepts the abstract specification as the statement of the property | Authority | Name who decides that the specification stands for the requirement, and who is told when it changes, since the code's assurance now rests on it |

**Contraindications and alternatives.** If the property relates pairs of runs
or depends on timing or state the abstract specification does not model, the
abstract-level proof does not carry down: seL4's confidentiality proof took 40.7
person-months, 18.5 of them making the abstract specification deterministic,
which CR-A reads as why the specification had to change first (CR-A §3.6), and its information-flow proof "does not exclude channels
through state of which the kernel is unaware" (Ge et al. 2019, via CR-A §2.3).
Prove such a property against the code with the joint check, which is the
kind's unchanged baseline, or narrow the claim to what refinement preserves and
record the rest as unproved. If the code's modules can be layered, each with one
abstract state and a specification, and the property is wanted over the whole
code, [verify in thin layers](entry-verify-in-thin-layers-one-state-view-each.md)
is the delivery that changes the code where this entry leaves it. If the gap
between the abstract specification and the code is crossed in many small steps,
the refinements multiply: ClearSy's route from system models to hardware
"failed to find its audience", could not handle 17 levels of refinement in its
tool, and abandoned a flat whole-system model (Lecomte et al. 2017, via CR-A
§6.3); its successor was "a collection of separate models" whose tool-checked link to a
system-level conclusion the paper does not describe. If only one property is
wanted and no refinement exists, keep the baseline: no survey prices that case.

**Near miss.** An invented thumbnail cache keeps a counter of bytes used, and
the property is that the counter never goes negative. Only the cache module ever
changes the counter, and every change goes through two functions in it. It looks
like the entanglement, because a specification of the cache with a
`bytes_used` variable is easy to write and the property can be proved on it. But
the property does not depend on any other owner's operations: the code-level
proof already holds the two functions of one module. There is no joint extent to
move, and the refinement would add work the direct proof does not need. The route's premise
fails. Prove the invariant on the module.

**Forces.** The property is proved on one abstract state, where the code-level
proof has to hold every operation together, and on CR-A's reading the refinement
is paid once for every property above it. The price is the specification's upkeep, the refinement
proof whose invariants took most of the effort in the source, auxiliary
variables where the mapping needs them, and a property class that refinement
does not preserve. The measured case is one project's: integrity proved against
the abstract specification took "merely 7.4 pm", which the authors put at "an
order of magnitude less than what we estimate it would have required if done
directly on the source code level" (Klein et al. 2014, via CR-A §3.6). The
comparison is the authors' estimate, not a measured baseline. Neither survey
says whether the 7.4 person-months include any refinement work, and CR-B records
the correctness proof at about 20 person-years including 9 for frameworks and
tools, a different quantity given here for scale, which does not show what the 7.4
includes. This entry reads the figure as the marginal cost of a property over a
refinement that already existed. That reading is this entry's inference from
CR-A's statement that the layering was paid for once; neither survey states it.
CR grades the row "Moderate within one project", and the sources CR cites for it
are Klein et al. 2014 and Abadi & Lamport 1995.

## Application

1. The designer names the property and the state owners whose operations it
   depends on, and records the code-level proof's joint extent as the baseline:
   the invariants that a change in any owner reopens.
2. The designer classifies the property. If it relates pairs of runs and is not
   shown to be subset-closed, the route stops here and the baseline or a narrowed
   claim is used.
3. The designer writes the abstract specification: the state, the actions and
   the rules, in a vocabulary that does not mention the implementation's
   representation, and has the requirement's owner check it against the
   requirement.
4. The property is stated and proved on the abstract specification.
5. The designer states the refinement relation, lists any auxiliary variables,
   and proves that each operation of the implementation refines an action of the
   specification, or is a stated exception.
6. The record lists the properties the refinement carries, the invariants it
   needed, who keeps each of the specification, the relation and the proof, and
   the observation that would end the arrangement: a refinement dearer than the
   code-level proof it replaced, or a required property that refinement does not
   preserve.

**Transition (conditional field).** The abstract specification and the
refinement are added beside an implementation that already has consumers, as
proof artifacts, and nothing a consumer sees changes. The supported stopping
states are the code with its code-level checks alone; and the abstract
specification with the property proved on it, stated as a claim about the
specification and not about the code, until the refinement covers every
operation that can change the state the property speaks of. A property proved
on the specification and a refinement covering only some operations gives
assurance for those operations, and the others are a stated exception or a gap;
the record must say which. Exposure is limited to the proof: the implementation
is unchanged, so there is no consumer or state to migrate. Where a required
property is found not to be preserved, the route stops there for that property
and the abstract specification is changed first, or the property is proved
against the code.

**Verification benefit (conditional field).** The property is the one named, and
the boundary is the abstract specification's interface, that is, its actions.
The proxy for joint extent is what a single proof has to hold together: before,
the invariants that must hold across every operation of the code that can change
the state; after, the abstract specification's actions for the property's proof,
plus the refinement's invariants, held once for all properties. The claimed
benefit is that the property's own proof is over the smaller model, and that the
refinement is shared. It rests on one project's report (Klein et al. 2014),
whose comparison is an estimate. The composition obligations that remain are the refinement proof,
the abstract specification's adequacy, the property's preservation class and
any interleavings outside the refinement. The joint extent left in the
refinement, not the size of the specification, is the measure. This entry infers
that the refinement holds the code's joint extent, so the saving appears where the
refinement is reused or needed anyway; no survey states it.

## Result

**Contracts.** The abstract specification states the system's state and
actions, and the property, in its own vocabulary. The implementation offers the
refinement: each of its operations relates to an action, under a stated
relation with any auxiliary variables. The record names the properties the
refinement carries and those it does not, who discharges the refinement, and who
keeps the specification current.

**Preserved obligations.** Preserve the system's behaviour for every consumer,
and the named property.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| The named property holds of the implementation | Retained, argued from the abstract-level proof and the refinement | The property's proof on the specification and the refinement's coverage of the operations it touches |
| The property's proof | Moved to the abstract specification | The proof over the specification's actions |
| The invariants that had to hold across the code's operations | Moved into the refinement proof, not removed | The refinement's invariant list, and the operations that can disturb each |
| Refinement from the implementation to the specification | Introduced, with a named discharger | The refinement proof, and its exceptions stated |
| Properties over pairs of runs, timing and state outside the model | Retained at their own level; not carried by the refinement | A separate argument, or a stated gap |
| The abstract specification's adequacy against the requirement | Introduced, with the requirement's owner as discharger | The owner's reading of the specification against the requirement |
| Auxiliary variables the refinement needs | Introduced | The list, and the reason each is needed |
| Implementation behaviour for consumers | Retained, because nothing in the code changes | The existing tests, before and after |

**Costs and failure modes.** The refinement proof took the largest share in the
one project behind the measured case: 80% of the effort in its first refinement
went into establishing invariants, which the paper says must be proved for the
whole kernel and not only for the functions that touch them (Klein et al. 2009,
via CR-A §3.4). A property that refinement does not preserve is not carried down,
and making the specification suitable was 18.5 of confidentiality's 40.7
person-months.
A specification that omits an obligation makes the proof easy and the claim
empty. A specification, a relation and a proof out of step with the code give
assurance about a system that no longer exists. A chain of many refinements
multiplies the relations and the tool's load. The abstract-level saving is an
estimate from the project's authors, from one project.

## Check and recovery

Check **preservation** by confirming, for each operation the property touches,
that the refinement relates it to an action and that the code's existing tests
pass before and after, and by testing that the property is of the preserved
class. These are proposed checks, not results.

Check **improvement** by comparing the total cost of the specification, the
property's proof and the refinement (or, where the refinement already exists,
the marginal cost of the property) with the cost or estimate of the code-level
proof, at the same scope, and by recording how many properties the refinement
carries. Falsifiers include a refinement dearer than the code-level proof it
replaced when only one property is wanted, a property found not to be preserved
by refinement, an auxiliary variable the code cannot justify, a specification
that admits behaviour the requirement forbids, and a code change that forces
re-proof across the refinement out of proportion to its size.

**Inverse/recovery.** Return to the code-level proof, which is the baseline
throughout and costs nothing to keep. Recovery is safe at any point because the
implementation is unchanged and the specification and refinement are proof
artifacts. Retiring the specification loses the assurance for the properties it
carried, and the record says which those were.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The property is local to one owner, or one property is wanted and no refinement exists, and the code-level proof is affordable |
| `alternative-to` | [Verify in thin layers, each with one state view](entry-verify-in-thin-layers-one-state-view-each.md) | The code's modules can be layered and the designer can change them; that entry restructures the code so that each layer is checked alone, where this entry leaves the code and pays in the refinement's invariants |
| `composes-with` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | That entry's interface in abstract state is the local form of an abstraction that must be consistent with the code (CR D29). Both rest on one row of CR-B (Abadi & Lamport 1995), so the two are not independent support, and each leaves the choice of what to observe to the designer |
| `composes-with` | [Take concurrency out of the verified scope](entry-take-concurrency-out-of-the-verified-scope.md) | The reported refinement is of an event-based, single-core kernel; where interleavings are in scope, they are removed or stated first |
| `alternative-to` | [Give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md) | Concurrency stays in scope, and the interference is stated as conditions on each thread's steps and not related by one refinement |
| `alternative-to` | Separate models per component, without a whole-system refinement chain (unlinked) | The gap between the specification and the code needs many levels; ClearSy's successor (CR-A §6.3), whose tool-checked link to a system-level conclusion CR says the paper does not describe. The design-model rows (EK10.18 to EK10.22) belong to `seed-model-scoping` |
| `inverse-of` | Drop the abstract specification and prove the property against the code (unlinked) | The refinement proves dearer than the code-level proof, or the property proves not to be preserved |

## Evidence

**Origin.** Adapted from CR's D27 design choice, carried as the synthesis's row
EK10.16 under joint verification scope. The routing predicate, the preservation
and affordability conditions, the reading of the figure as marginal, the
near miss, the cases and the field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source code,
diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Integrity, proved against the abstract specification, took "merely 7.4 pm, an order of magnitude less than what we estimate it would have required if done directly on the source code level" | CR-A §3.6 and §5.3, reporting Klein et al. 2014 (R in CR-A's text; CR-A's reference list letters the source T and records partial access). The seL4 microkernel, one project, by its authors. The comparison is the authors' estimate. CR grades the row "Moderate within one project" |
| The refinement proof carries the property down and is paid once, for each property proved above it | CR-A §5.3 states it as its reading ("The refinement proof carries it down. The layering was paid for once and reused for each property proved above it"). It is not a quotation and no survey states the refinement's own cost against the estimate |
| Around 80% of the properties shown related to preserving invariants; 80% of the effort in the first refinement went to establishing them, 20% to the correspondence proof; invariants are dear because each must be proved "for the whole kernel" | CR-A §3.4, Klein et al. 2009 (R, the seL4 paper, by the same project as the 2014 paper, so one lineage). It is why this entry treats the refinement as holding the joint extent and not removing it |
| A change of under 5% of the code took "about 1 py or 17 % of the original proof effort to re-verify" | CR-A §3.5, Klein et al. 2009 (R); CR-A §3.6 repeats it in its own words. One project. It shows that the refinement's upkeep follows the change's reach over invariants, not its size |
| Confidentiality took 40.7 person-months, of which 18.5 went into making the abstract specification deterministic; such properties "are not generally preserved by refinement" | CR-A §3.6 and §2.3, Klein et al. 2014 (R). The failure case is in the benefit's own source. The sentence about preservation, and the reading that the specification therefore had to change first, are CR-A's, not the paper's quotation |
| Refinement "can invalidate a hyperproperty", and works only for subset-closed ones; restrictiveness "is not preserved by implementation" | CR-A §2.3, Clarkson & Schneider 2010 and McCullough 1988 (both T, read partially). Theory, two sources |
| A refinement mapping may not exist without history and prophecy variables | CR-A §2.1, Abadi & Lamport 1991 (T, read partially). Theory. CR's row cites Abadi & Lamport 1995 for the mechanism, and CR-A's own bibliography letters that source T with partial access |
| "selecting the right observable behaviour remains a task" | CR-B's row on refinement to an abstract behaviour, in its column on the developer premise. It is B's sentence and not a quotation from Abadi & Lamport. CR-B's row is also the source of CR's D29, so the two rows are one row of evidence and not two |
| The measured case is of an event-based, single-core kernel | CR-A §5.1, Klein et al. 2009 (R) and Peters et al. 2015 (X, for performance). The surveys report abstract-level verification of a distributed implementation in one other row, IronFleet's (CR D12, Correlated; CR-A: Weak; the reduction argument on paper), and CertiKOS's per-layer interleaving assumptions (CR-A §5.2) concern layered proofs. No survey reports this entry's measured saving for an implementation whose interleavings are in scope |
| seL4's information-flow proof "does not exclude channels through state of which the kernel is unaware" | CR-A §2.3, Ge et al. 2019 (R in CR-A's text; X, read partially, in its reference list). One source; it bears on timing and state the model omits, not on the preservation class |
| ClearSy's route from whole-system models "failed to find its audience"; its tool could not handle 17 levels of refinement; a flat whole-system model "was finally abandoned"; its successor used "a collection of separate models" | CR-A §6.3, Lecomte et al. 2017 (R, read in full). One first-hand retrospective, about Event-B models and hardware, not about the seL4 pattern. CR records that the paper does not describe a tool-checked link from the separate models to a system-level conclusion |
| An abstract specification that is too weak makes the property easy without preserving the requirement | CR §12.1's statement-integrity bullet ("too weak") and CR-B's caveat, as CR §12.1 quotes it ("a weaker postcondition or unreachable precondition can make a theorem easy without preserving the task"). A logical caveat, not an allegation about the source project |
| The routing answer, the affordability and marginal-cost conditions, the near miss and the document-sharing cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Not carried.** CR's D12 row (a protocol layer above an implementation layer,
with a reduction obligation; EK10.4, IronFleet) is also an abstract-level proof
with the implementation proved to refine it, in a distributed setting. The
register records it as a disposition, because both surveys read one paper (CR:
Correlated; CR-A: Weak) and neither says what the reduction obligation is. This
entry does not draw on it, and no survey relates the two rows; a reader with a
distributed implementation has this entry's mechanism and no source that reports
its measured cost there. CR's D26 and D38 rows
(hide definitions in proofs; isolate a proof task) are proof-level choices that
change the prover's context and the checking of an attempt, not the design, and
the register records each as a disposition. Nothing in this entry depends on
them.

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.4 rows D27 and D12, §8.2 and
§12.1; the synthesis `docs/research/decomposition-synthesis-a.md`, §8.2 row
EK10.16, for the row's placement; the underlying
`docs/research/compositional-reasoning-a.md`, §2.1, §2.3, §3.4, §3.5, §3.6, §5.1,
§5.2, §5.3, §6.3 and the D27 row of its design-choice table; and
`docs/research/compositional-reasoning-b.md`'s row on refinement to an abstract
behaviour and its seL4 record. Access here is survey-mediated, with no fresh read
of Klein et al. 2009 or 2014, Abadi & Lamport, Clarkson & Schneider, McCullough or
Lecomte et al. CR-A reads Klein et al. 2014 and both Abadi & Lamport papers
partially. No primary text is quoted beyond the surveys' short quotations.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The reported project remains source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-proof-scope-k173`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. The `joint-verification` route answers `yes` because the
property's code-level proof depends on the operations of every state owner, and
the thumbnail-cache near miss tests that premise. The contrast in the examples
tests the preservation condition (a different fact). The Boundary effect is
none, so no regroup is owed. No `requirement` field is declared: a property
that refinement does not preserve is left unproved, recorded as a preservation
row, and would trigger the field only if an owner chose to drop a promise. The
evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.

**Agent premise.** CR D27's agent-premise column reads "Unchanged". The
premise this entry adds is a hypothesis: an agent could write the abstract
specification and the refinement cheaply, and the risk then moves to the
statement. CR §12.1 records agents weakening statements or adding assumptions under
pressure, and CR-B notes that choosing the observable behaviour remains a task.
A specification an agent has written is the place a weakened statement would
sit, and the requirement's owner still has to read it. Neither changes whether
the property is preserved by refinement or what the refinement costs.

## Examples

**Invented positive case.** In the document-sharing service, the team writes an
abstract specification of documents, grants and six actions, and proves on it
that an edit action succeeds only under a write grant. The property concerns
each behaviour on its own, the shape of the source's integrity case, and the team
checks it against the preservation condition. The requirement's
owner reads the specification against the sharing rules and asks for one
change: a link grant must not imply write. The refinement is stated by mapping
each of the forty handlers to an action or to a stated exception (the cache
warmer, which changes no grant), and it needs one auxiliary variable, the
history of grants revoked in the current request. The record lists the two
properties the refinement will carry (authority, and that a revoked grant never
reappears), the invariants the refinement needed, and the end of the
arrangement: a refinement dearer than the code-level proof, or a required
property that turns out not to be preserved.

**Invented contrast.** In the same service, the team also wants the property
that a caller who cannot read a document learns nothing about whether it
exists, whatever the error text or timing of a failed request. Unlike the near
miss, this property does depend on the handlers together. The preservation
condition fails instead (preservation): the property relates a run with the
document to a run without it, so it is a property over pairs of runs, which
refinement is not generally shown to preserve, and a refinement that keeps every
action's outcome can still let an implementation answer the two runs
differently. A proof of it on the abstract specification is not shown to
transfer to the code. The specification would have to be changed first, made
deterministic as the source project's had to be (CR-A's reading), or the property
is proved against the code with the joint check, or the claim is narrowed to what
refinement preserves and the rest is recorded as unproved.
