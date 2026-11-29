---
id: verify-in-thin-layers-one-state-view-each
substantive-revision: 3
title: Verify in thin layers, each with one state view (certified abstraction layers)
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [certified layers, thin layers, one abstract state per layer, layered verification]
conditional: [checkability, transition]
---

# Verify in thin layers, each with one state view

Adapted from row D11 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK10.3. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

A system whose properties are checked as one body of code is divided into a
stack of thin layers. Each layer has one abstract view of the state, a
specification written in that view, and an implementation that uses only the
layer below's interface. Each layer is checked once, against its own
specification and over the layer below's specification, and no check has to
consider the code of two layers at once. An invariant that one function keeps can
no longer be broken by a call into another module, because a layer reaches the
one below only through its specification.

The move moves an obligation into the layer interfaces and their upkeep. The
intermediate specifications have to be written and kept; invariants can be
proved again in each layer when the set of invariants changes; and the
assumptions about the environment that each layer makes are discharged
separately. CR records a counter-case: an earlier layered approach for a file
system was abandoned, so layering alone is not sufficient.

## Selection

**Entanglement.** An invented storage controller is checked as one body of code.
Its page allocator, its block cache and its request scheduler all read and write
the same tables, and the property to be checked is that the tables stay
consistent. An invariant that the allocator keeps can be broken by a call the
scheduler makes into the cache, because nothing says which module may touch
which fields. Each function's check has to consider every other module's
functions, and the check of the whole never finishes.

### Route: joint-verification

**Choose when:** A named property is checked over code where modules read and
write shared state, so that an invariant held in one module can be broken by a
call into another; the system can be ordered into layers, each using only the
layer below through a stated interface; each layer can be given one abstract
view of the state and a specification in it; and the upkeep of the intermediate
specifications, and of the invariants that cross layers, is affordable. Check
[the preconditions](#conditions), especially the one-state-view condition and the
upkeep condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The layer structure, its motive and its two costs are Gu et al.'s via CR
D11 and CR-A §5.2; the catalogue-coordination register has since read Gu et al.'s
two papers (CC-42), and the two layer kinds are theirs. The requirement that layers use only the layer below, and the
condition on layers that share invariants, are synthesis, from the survey's cost
and counter-case.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. In the code as it stands
it does: modules touch shared state, and a call into one module can break what
another holds. The layers exist to remove that interference from each check. Where
the modules share no state and every interaction is already through a stated
interface, the entry is outside the `yes` stream. It is not offered under `no`.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the modules' shared state into one view for each
layer. Before, the modules share fields that each may touch. Afterwards, each
layer has one abstract state view, introduced by it or kept from the layer
below, and holds its own invariants; lower layers are reached only by
specification. A responsibility under one owner is separated across
several, so the current-unit regroup alternative is owed (see
[Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: an invariant that one function maintains is broken, or
  is hard to protect, by calls that reach into another module's state ("an
  invariant held in one function can be easily broken when it calls a function
  defined in another module", Gu et al. 2015, via CR-A §5.2).
- `joint-verification`: the check of one function needs to consider "arbitrary
  module interaction or dependencies", and that is where the proof fails or where
  its effort goes.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The modules can be ordered into layers, each implemented using only the layer below through its interface | Well-formedness | Draw the uses relation and show it is loop-free. Where two modules each need the other, [slice one into levels](entry-slice-into-levels.md) first |
| Each layer has one abstract state view and a specification written in it | Well-formedness | Write each layer's state, operations and specification, and show the layer implements it over the specification below. A layer either introduces a new abstract state and hides the representation below it (Gu et al.'s getter-setter kind), or keeps the view of the layer below and adds operations specified over it (their abs-fun kind, whose refinement proof is trivial and whose work is verifying the code). A layer that is only a directory of code, with neither a view nor a specification of its own, is not one |
| The invariants each layer's checks use are stated, and each is kept by that layer's operations | Preservation | List each layer's invariants and the operations that can disturb them. Gu et al. report that "many invariant proofs get duplicated across the layers whenever there is a minor change to the entire set of invariants" (2016, via CR-A §5.2), so the list also tells which changes will touch several layers |
| Each layer's assumptions about its environment are stated and discharged | Preservation | State the assumption, such as a fair interleaving, and where it is discharged. The reported system discharged some "in a separate paper" (Gu et al. 2016). An assumption stated and discharged nowhere is an unchecked premise |
| The intermediate specifications can be written, kept and used | Quality | Write the first specifications and check that the layers above can use them. CR-B reports that FSCQ's earlier layered language and compiler approach was abandoned because its specifications were difficult to express and use; PikeOS's authors named "how to find the right auxiliary specifications and specifications of interfaces between modules" as the bottleneck (Baumann et al. 2012, via CR-A §5.2) |
| Each layer is thin enough for its check to be small | Quality | Measure the largest layer's check against the tools' limits. The source's claim is that layering "decomposes an otherwise prohibitive verification task into many simple and easily automatable ones" (Gu et al., via CR D11), which is a claim about the reported system |
| Each layer has an owner, and the interfaces are authorised | Authority | Name who owns each layer's specification and its invariants, and who decides when a lower layer's change forces a change above it |

**Contraindications and alternatives.** If the hard part is one concern, such as
crashes and concurrency, and not arbitrary module interaction, [confine that
concern to one layer](entry-confine-crash-safety-and-concurrency-to-one-layer.md)
and leave the rest as it is. If two layers change together, or one only forwards
to the next, those are tests of [merging them](entry-merge-units-that-change-together.md),
and that entry's whole predicate decides: at least one of its two-sided tests
met by a recorded observation or a stated scenario, the reason the layers were
separated no longer holding, with no isolation, trust, scaling or
independent-ownership need keeping them apart, no other consumer depending on
them staying apart, and a merged layer that joins no larger coupled cluster. A
layer with no view of its own and no operations of its own costs specification
upkeep and buys no check, as the Costs say, but changing together or
forwarding does not show that nothing keeps the layers apart. If the layers'
invariants span more than one layer, so that each change reaches several, keep
the tightly coupled parts together and check them jointly, which is the kind's
unchanged baseline. Layering alone does not make the move work: PSOS, as Klein's
survey recorded it, had 17 layers and 0% of implementation proofs (via CR-A
§3.4, secondary).

**Near miss.** An invented web service is organised as controller, service and
repository layers, and its per-operation checks are hard. It looks like the
entanglement, because it is layered. But every layer reads and writes the same
database rows and none has its own state view or specification; the layers are
directories, and a call from the controller can reach any field. The
one-state-view condition fails (well-formedness). The layers are not the ones this
entry needs, and giving each a view and a specification is the work the entry
asks for.

**Forces.** Each check considers one layer over the specification of the one
below, and an invariant cannot be broken by a module that reaches across a layer.
The price is the intermediate specifications, upkeep of invariants that cross
layers, and separately discharged environment assumptions. The evidence is one
project's kernel work (CR D11: "Moderate"; CR-A: "Weak to moderate"), with a
counter-case beside it, and CR-A's agent premise is that layer upkeep is labour
that agents may lower while the counter-case shows layering is not sufficient.

## Application

1. The designer names the property, the shared state modules touch, and the
   calls through which one module breaks another's invariant.
2. The designer orders the modules into layers with a loop-free uses relation,
   slicing where two need each other.
3. For each layer the designer writes one abstract state view, the operations'
   specification in it, and the invariants the layer keeps. A layer that
   introduces a new view hides the representation below it; a layer that keeps
   the view below adds operations specified over it.
4. Each layer is checked against its specification over the specification below,
   and each layer's environment assumptions are stated and discharged.
5. The designer records which invariants cross layers, and which changes will
   therefore reach more than one.
6. The record names the observation that would end the arrangement: upkeep that
   exceeds the checks it saves, or a specification the layers above cannot use.

**Transition (conditional field).** Where the system exists and its modules share
state, the layers are introduced from the bottom. Specify the lowest layer and
check it over the code as it stands, move the modules above it to call only its
specification, and repeat upward, keeping the old paths available until each
layer's check has passed. The supported stopping states are the modules as they
are, and a lower stack of specified layers beneath modules that still reach across
them, with the checked scope stated as the lower stack only. Consumers of the
system's interface see no change; the change is inside.

**Verification benefit (conditional field).** The property is the one named for
each layer, checked over the specification of the layer below. The boundary is
each layer's interface. The proxy for joint extent is the number of modules'
functions a single check must consider: those of one layer against none from
another. The claimed benefit is many small checks in place of one prohibitive one,
and it rests on one project's reports. The composition obligations that remain are
that each layer implements its specification, that invariants crossing layers
survive a change, and that each layer's environment assumptions are discharged.
No count of layers shows a saving.

## Result

**Contracts.** Each layer offers a specification in one abstract state view, and
each layer's operations are implemented using only the specification below.
Invariants are stated for each layer, with those that cross layers listed.
Environment assumptions are stated for each layer, with where each is discharged.

**Preserved obligations.** Preserve each function's specified behaviour, the
property named for the whole, and the invariants that held over the shared state,
each now kept by the layer that owns its view.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| The property named for the whole system | Retained, now assembled from each layer's check | Each layer's check over the specification below |
| Invariants over shared state | Moved to the layer that owns the view | The per-layer invariant list and the operations that can disturb each |
| Intermediate specifications | Introduced for each layer | The layers above use the specification, and no more |
| Invariants that cross layers | Retained; proved again in each layer when the set changes | The list of crossing invariants; the changes that touch more than one layer |
| Each layer's environment assumptions | Moved to a separate discharge | The assumption and the place it is discharged |
| Behaviour of code beneath the lowest layer | Retained in the trusted base or another check | The stated base |

**Costs and failure modes.** The intermediate specifications are work to write,
and they can prove difficult to express and use; an earlier layered approach for a file system was
abandoned for that reason. A minor change to the set of invariants
can force the same proof to be redone in several layers. Environment assumptions
move out of sight if they are discharged elsewhere. A layer that introduces no
abstract state and specifies no operations of its own, so that it only forwards,
gives no benefit. A layered design with no completed implementation
proofs, as PSOS is recorded to have been, is a specification exercise and not a
checked system.

## Check and recovery

Check **preservation** by checking each layer's implementation against its
specification, by confirming that each layer uses only the one below through its
specification, and by running the system's tests against the layered code beside
the old. These are proposed checks, not results.

Check **improvement** by comparing the largest single check before and after, and
by recording how many layers a change to an invariant reaches. Falsifiers include
a layer that introduces no abstract state and specifies no operations of its
own, a call that reaches past the layer below,
a specification the layers above cannot use, and an invariant change whose
re-proof exceeds what the layers saved.

**Inverse/recovery.** Merge the layers back into one unit, keeping the code and
dropping the intermediate specifications. Recovery is safe while the code is
unchanged, and the checked property then returns to the joint form.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The check of the whole is affordable, or the invariants span so many layers that upkeep exceeds the saving |
| `alternative-to` regroup | Keep the modules as one unit and check them jointly (unlinked) | Where the baseline holds the modules in one body of code, compare that check with the layered ones. If the scoped design holds one module only, record that structural fact rather than invent a pair |
| `alternative-to` | [Merge units that change together](entry-merge-units-that-change-together.md) | Two layers change together, or one only forwards to the next, which are signals for considering the merge; that entry's whole predicate decides whether the boundary can go, and these facts do not settle its reason, consumer or cluster conditions |
| `alternative-to` | [Confine crash safety and concurrency to one transaction layer](entry-confine-crash-safety-and-concurrency-to-one-layer.md) | The hard part is one concern and not arbitrary module interaction |
| `composes-with` | [Slice one unit into levels](entry-slice-into-levels.md) | Two modules each need the other, so one is sliced first to make the uses relation loop-free |
| `composes-with` | [State the environment's assumptions](entry-state-environment-assumptions.md) | Each layer's assumptions about its environment are stated and discharged |
| `inverse-of` | Merge the layers back into one unit (unlinked) | The intermediate specifications cost more than the checks they save |

## Evidence

**Origin.** Adapted from CR's D11 design choice, carried as the synthesis's row
EK10.3 under joint verification scope. The routing predicate, the
uses-only-the-layer-below and one-state-view conditions, preconditions, near
miss, cases and field structure are our synthesis. They are not quotations or
claims that the cited authors endorsed this entry. No source code, diagram or long
passage is reproduced.

| Claim | Support and limits |
|---|---|
| CertiKOS decomposes the kernel into thin certified layers, each with one abstract-state view: "Without using layers, we may have to consider arbitrary module interaction or dependencies: an invariant held in one function can be easily broken when it calls a function defined in another module" | CR-A §5.2 reports Gu et al. 2015 (R, a first-hand account of one project). CR labels the row's evidence "Moderate"; CR-A labels it "Weak to moderate". The catalogue-coordination register (CC-42) read both papers in full and holds no quotation of this sentence, so it stays CR-A's |
| The layer rule: "Each interface should come with a single abstract state (abs) used by its primitives; and its client can only access the same abs throughout its execution." and "Layers are introduced to limit interaction among different modules: only modules with identical state views ... can be composed horizontally." | Gu et al., as the catalogue-coordination register's CC-42 record quotes them (T, R); the record does not say which paper holds each sentence. Evidence for the one-state-view precondition, a single view per layer, which modules composed side by side in one layer share. Neither sentence says that a client may use only the layer immediately below: three interfaces can share one inherited view while the top one calls a primitive two layers down. The uses-only-the-layer-below precondition stays the entry's synthesis, as the predicate origin says. It adds no precondition |
| Two layer kinds: "The getter-setter pattern establishes memory abstraction by introducing new abstract states and erasing the corresponding memory permissions for the overlay." and "The abs-fun pattern implements key functionalities, but does not introduce new abstract state."; for the second, "the proof of refinement is trivial. The main task for the abs-fun pattern is to verify the code" | Gu et al., as the CC-42 record quotes them (T, R); the record does not say which paper. The ground of revision 2's text in the one-state-view precondition and Application step 3, and of the Costs and the falsifier, which no longer count a layer that keeps the view below as giving no benefit |
| "Abstract in minimal steps, specify full behavior, and hide all underlying details." | Gu et al., as the CC-42 record quotes it (R), a rule of thumb. Consistent with the thinness precondition and the getter-setter kind, and no more; not adopted as an Application step |
| The cost moved into intermediate specifications and into upkeep: "many invariant proofs get duplicated across the layers whenever there is a minor change to the entire set of invariants" | CR-A §5.2 reports Gu et al. 2016 (R). The 2015 and 2016 accounts share a lead author and one system, so they are not counted as independent. The catalogue-coordination register (CC-42) holds no quotation of this sentence, so it stays CR-A's |
| Per-layer environment assumptions, such as a fair interleaving, are discharged "in a separate paper" | CR-A §5.2 reports Gu et al. 2016 (R). The catalogue-coordination register (CC-42) quotes the assumption itself, for progress: "we must assume that the multicore hardware (or the OS scheduler) always generates a fair interleaving" (T, R); it holds no quotation of "in a separate paper", which stays CR-A's |
| Concurrency is reasoned about layer by layer under rely conditions: "We can impose specific invariants over the environment contexts (i.e., the “rely” conditions) and use them to ensure that per-CPU or per-thread reasoning can be soundly composed" | Gu et al., as the CC-42 record quotes it (T). Evidence for the environment-assumption precondition and for the `composes-with` relation to stating the environment's assumptions. It adds no condition |
| The trusted base: "943 lines of code used to specify the lowest layer axiomatizing the hardware machine model, and 450 lines of code for the specification of the abstract system call interfaces. These are in our trusted computing base." | Gu et al., as the CC-42 record quotes it (R). Evidence for the obligation row on behaviour beneath the lowest layer, which the machine model stands for. The top interface's specification is trusted as every checked property's specification is, and adds no row |
| Effort: "The planning and development of mCertiKOS took 9.5 person months plus 2 person months on linking and code extraction. With the infrastructure in place, mCertiKOShyp only took 1.5 person months"; concurrency "took less than 2 person years" | Gu et al., as the CC-42 record quotes them (R, by the authors); the register's §4.3 carries the figures. Evidence for the Costs and for the Verification benefit, which rests on one project's reports. The register finds no source that compares a design with and without the structure (its §6), so the figures show a cost and no saving |
| The reported code base did not follow the calculus: "the current code base does not yet reflect the calculus presented in Sec. 3 in its entirety. Notably, vertical composition is done at the level of the whole-machine contextual refinements" | Gu et al., as the CC-42 record quotes it (R). A limit on the mechanism claim's support: the per-layer composition the entry describes is the calculus's, and the reported kernel composed its layers vertically by whole-machine refinements. It is not a failure of the move and adds no field |
| Layering "decomposes an otherwise prohibitive verification task into many simple and easily automatable ones" | The quoted benefit in CR's D11 row; a claim about the reported system, not a comparison with an unlayered baseline |
| The PikeOS verification named the bottleneck: "how to find the right auxiliary specifications and specifications of interfaces between modules" | CR-A §5.2 reports Baumann et al. 2012 (R). It was a function-modular verification of an existing kernel, not a layered one, and is cited for the cost of interface specifications only |
| FSCQ's earlier layered language and compiler approach was abandoned because its specifications were difficult to express and use; layering alone did not suffice | CR-B, on FSCQ (Chen et al. 2015, §8), the counter-case CR D11 names |
| PSOS had 17 layers and 0% of implementation proofs | CR-A §3.4, reporting Klein's survey of OS verification (secondary; the survey names no primary here). It shows layering is not sufficient; it does not show what the layers cost |
| The `yes` routing answer, the uses-only-the-layer-below condition, the storage-controller and web-service cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.3 row D11; the underlying
`docs/research/compositional-reasoning-a.md`, §5.2 (CertiKOS and PikeOS), §3.4
(PSOS) and the D11 row of its design-choice table; and
`docs/research/compositional-reasoning-b.md`, its FSCQ record. At admission,
access was survey-mediated, with no fresh read of Gu et al., Baumann et al. or
Chen et al., and no primary text was quoted beyond the surveys' short quotations.

Revision 2 used `docs/research/catalogue-coordination-a.md` CC-42, with the
register's §1, §4.1, §4.3 and §6. That register read Gu et al. 2015 §1 to §8
and 2016 §1 to §5 in full; both are summarise-only. Wherever an evidence row
above names the register, its quotations are the register's checked quotations
of those papers. Each other quotation is still the survey's, and its row says
so. The register read neither Baumann et al. nor Chen et al. Its §5.1 row on the
layer calculus and its §5.2 row on the kernel variants name this entry, and are
dispositions of the closing slice of `catalogue-coordination-k38`. The record's
proposals that were not adopted, and the reasons, are in the evidence register's
disposition for CC-42.

**Lifecycle/trial rationale.** Active after seed admission, and again after the
admission of revision 2. Untested, because no actual application of this entry has
been recorded. Known uses of this exact
entry: none. The reported kernel remains source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned seed
session `seed-verified-layering-k169`, acting under the repository owner's scope
grant for the seed catalogue (`strategy-catalogue-k29`). Author and admitter of
revision 2: the admission session `coordination-verified-library-and-layers-k360`,
acting under the repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Independence: **self-admitted** — each revision was
authored and admitted by one session, so admission supplies no independent support.
Rationale: the full entry was read
against the entry form. It is admitted apart from `slice-into-levels` because
its trigger is a broken invariant across modules and its check is per-layer
verification, where that entry's trigger is a cycle in the uses relation and
its remedy is to break it. It is admitted apart from EK10.2 because it slices the
whole system by state view, not one concern by layer. The Boundary effect
separates state into views, and the typed regroup alternative is present. No
`requirement` field is declared: the move changes no promise to consumers. The
web-service near miss tests the one-state-view condition (well-formedness), and
the invented compiler contrast tests the upkeep condition (quality). Revision 3's
author and admitter is the maintenance session `merge-hides-nothing-k577`, a
child of `merge-inverse-whole-predicate-k242`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf;
it remains self-admitted. Revision 2
states that a layer may keep the view of the layer below and add operations
specified over it, as the source's abs-fun layers do, so that only a layer with
neither a new view nor operations of its own counts as giving no benefit; the
near miss's layers, with neither, still fail. The evidence register holds the
record.

**Revision record.** Substantive revision 3, by `merge-hides-nothing-k577` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material:
the contraindication said to merge two layers that change together or where one
only forwards, because a layer that hides nothing costs upkeep and buys no
check, and the `alternative-to` row to merging said that in those cases the
boundary hides nothing. Each now takes changing together and forwarding as
tests of merging, the contraindication lists that entry's whole predicate and
the row hands the choice to it, and the contraindication says that those facts
do not show that nothing keeps the layers apart. The Costs' statement that a
layer with neither a view nor operations of its own gives no benefit, the
unlinked structural recovery, routes, preconditions, near miss and other
relations were read and left, and no quotation was added. Revision 2 had no
recorded application, so no exposure is carried. Substantive revision 2.
Consumers identify this text by its
enclosing VCS commit or export digest. Revision 1 was the first admitted text.
Revision 2, by `coordination-verified-library-and-layers-k360`, merges the
catalogue-coordination register's CC-42, its primary read of Gu et al. The
one-state-view precondition and Application step 3 name the source's two layer
kinds, one that introduces a new view and hides the representation below and one
that keeps the view below and adds operations specified over it. The Costs, a
falsifier and the Boundary effect no longer count a layer that keeps the view
below as having no view: revision 1 said that a layer "with no state view of its
own" gives no benefit, which read against the source's abs-fun layers. Seven
evidence rows were added from the register's checked quotations, and the
environment-assumption row adds the primary's fairness sentence; each row whose
quotation the register does not hold says so. The predicate origin
names the register's read. The route, routing answer, kind, signals, other
preconditions, contraindications, near miss, Transition, obligations, relations
and aliases are unchanged.

**Agent premise.** CR D11's agent-premise column: layer upkeep is labour that
agents may lower, and the counter-case shows layering alone is not sufficient.
That is a hypothesis for the trials. Whoever does the work, choosing a layer's
state view and stating what it hides is a design decision, and an
intermediate specification that the layers above cannot use is no cheaper to
discover.

## Examples

**Invented positive case.** In the storage controller above, the design is
divided into three layers. The lowest gives the page allocator one view: a set of
free and used pages, with allocate and free. The cache is specified over that
view alone, with its own state of cached blocks. The scheduler is specified over
the cache's view. Each layer's invariants are listed, and the scheduler can no
longer write an allocator field. Each layer is checked over the specification
below it, and a fairness assumption the scheduler makes is stated and discharged
in its own check. A change to the cache's write-back rule alters one layer's
specification and the proofs above it that use that rule, and the record lists
which.

**Invented contrast.** An invented compiler back end is divided into twelve thin
layers, each with an intermediate specification. Most of its invariants concern
the shape of the instruction stream and cross nine of the layers, so each change
to that shape means proving the same lemma nine times. Unlike the near miss, each
layer does have its own view and specification. The upkeep condition fails
instead (quality), the same cost the source reports. Use fewer, thicker layers
that keep the stream's invariants in one, or check the coupled stages jointly.
