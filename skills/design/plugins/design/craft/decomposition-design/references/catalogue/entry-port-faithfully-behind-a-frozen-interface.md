---
id: port-faithfully-behind-a-frozen-interface
substantive-revision: 2
title: Port a component faithfully behind a frozen interface (function-by-function port)
kind: enabling
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [faithful component port behind a frozen interface, function-by-function port]
conditional: [transition, replacement, checkability]
---

# Port a component faithfully behind a frozen interface

Adapted from row S12 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.2 in the Grove
repository) with design choice D25 of the compositional-reasoning combination
(CR: `docs/research/compositional-reasoning.md` §10), which the synthesis
carries together as row EK11.11. The cases below are invented; they are
neither executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.
The skill's existing-system path owns the preservation claim, oracle
protection, mismatch classification, the four bounds on a replacement unit and
the separate cost terms; this entry applies them and does not restate them.

The move replaces a component's implementation, in a new language or runtime,
one function or group of functions at a time. A bridge lets old and new
functions call each other in one released build, the component's interface
stays frozen, and each new function keeps its old counterpart's place in the
call structure so that the two can be compared. It delivers a replacement and
**earns no decomposition credit**: the ported component keeps the old one's
responsibilities, ownership and call structure, which the existing-system path
calls reproduction. A redesign is a separate move.

## Selection

**Entanglement.** A component is to run on a new implementation of the same
contract: a new language, runtime or engine. Rewriting it whole and switching
once would reopen its equivalence as one joint obligation and expose every
caller to every changed line at once. The component is coupled to shared
state, lifetimes or ordering, so running a second copy beside it to compare
the two is not safe. The obstacle is an equivalence that cannot be
established, or a switch that cannot be made, for the whole unit at once.

### Route: transition-obstacle

**Choose when:** Reaching the target replaces a component's implementation
with a new one meeting the same contract; the component has an interface its
callers keep to, which can stay frozen; old and new code can call each other
in one build; and the replacement can keep the old call structure, so that
each new function has an old counterpart to be compared with. The component
cannot be substituted or shadowed whole at acceptable cost. Check
[the preconditions](#conditions), especially the correspondence and what
crosses the bridge.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
and locality; the predicate adapts S12's preconditions (a crossable boundary,
end-to-end tests, a frozen public interface) and D25's condition (interface
and call structure preserved). The whole-unit qualification is synthesis from
ES §6.3's coupling limit and ES §8.3's four bounds.

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `transition-obstacle` question asks whether
externally held state or consumers must move to reach the target. Under this
move neither does. The frozen interface keeps every consumer where it is, and
internal callers keep calling the same signatures. The component's persisted
formats are part of the frozen contract: they are read and written as before,
not migrated. A target that needs a format or an interface to change is a
state or consumer move, which this entry does not carry (see the
contraindications), so no `yes` case satisfies the predicate.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. Before the move one implementation discharges the
component's contract; after it one implementation does, with the same
responsibilities, ownership and call structure. During the port old and new
functions each serve part of the component through the bridge, but that split
is migration machinery: the target reunites the component in one substrate,
and the split is judged as a stopping state under the existing-system path,
as `branch-by-abstraction`'s section split is. No responsibility leaves its
owner, so no regroup is owed.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `transition-obstacle`: a rewrite of a component into a new language or
  runtime has been proposed or attempted as one switch, and it stalled
  because its equivalence could not be established for the whole unit.
- `transition-obstacle`: a replacement cannot be compared with the old
  component by running both, because a second copy would disturb the shared
  state, lifetimes or ordering the component is coupled to.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The component's interface is stated and stays frozen for the port: signatures, errors, persisted formats it reads or writes, configuration variants and packaging | Well-formedness | Write it down as the existing-system path's preservation claim. If callers reach past it, make one interface first with [branch by abstraction](entry-branch-by-abstraction.md). If it must change, that is [expand, migrate, contract](entry-expand-migrate-contract.md), before or after the port |
| A bridge lets old and new functions call each other in one build that can be released | Well-formedness | Name the mechanism (a foreign-function interface, opaque handles, a shared runtime) and build it with nothing ported; the suite must pass. If the substrates meet only across a process or network edge, this move does not apply |
| Each step keeps the old call structure: every new function has an old counterpart with the same callees | Well-formedness | Map each step's new functions to their counterparts before writing them. A step that needs a different structure is a redesign; port faithfully first and redesign as its own move |
| Values crossing the bridge keep their meaning, owner and lifetime, and the component's state is read and written as before | Preservation | List what crosses the bridge at each step, with its owner and lifetime; round-trip old persisted data through new functions and new data through old ones. A step that changes ownership or lifetime is not faithful |
| Every commit passes the suite at the frozen interface, each ported function is compared with its counterpart, and the tests are not rewritten during the port | Preservation | Run the suite at every commit and a per-function comparison (differential tests on recorded and generated inputs, or relational verification) at every step, under the existing-system path's oracle protections and mismatch rules |
| The component cannot be substituted or shadowed whole at acceptable equivalence and transition cost | Quality | Assess the path's four bounds for the whole unit. If all pass, rebuild it behind its contract and compare it whole instead (see the contraindications); the bridge would cost more than it saves |
| A named port owner orders the steps, owns the bridge and removes it with the old code against a stated removal condition; the contract owner decides each carried-over defect | Authority | Name them before the bridge is built. Without the first the port can stop in a mixed build; without the second a defect found by comparison has no one to classify it |

**Contraindications and alternatives.** If the target changes the
component's design, a faithful port reproduces the old design: port first and
redesign as its own move, or rebuild the component with different internals
behind its contract (bounded-component replacement, the guide's delivery). If
the component is bounded, has no effects or can isolate them, and is not
coupled to shared state or ordering, it can be substituted whole: rebuild it
and compare it with [run the old implementation as the
oracle](entry-run-the-old-implementation-as-the-oracle.md). If the interface
or a persisted format must change, use
[expand, migrate, contract](entry-expand-migrate-contract.md) or a state move
([dual write, backfill and switch](entry-dual-write-backfill-and-switch.md)). If the old
code is stable and the concern is new code, [put new work in the new
form](entry-put-new-work-in-the-new-form.md). If the substrates cannot share
a build, route at the edge as a strangler fig does:
[intercept at the edge](entry-intercept-at-the-edge.md). If the
substitution brings the target no gain, leave the design as is.

**Near miss.** A typesetting library written in C is to be ported to a
memory-safe language behind its C interface. Its line-breaker both measures
text and decides where lines break, and the team wants to split the two while
porting it. The new measuring and breaking functions have no old
counterparts, so no step can be compared function by function, and
equivalence falls back to the whole line-breaker at the interface. The
distinguishing fact is a structure changed during the port, which fails the
correspondence precondition. Port the line-breaker faithfully, then split it
as its own move, for example by [separating policy from
mechanism](entry-separate-policy-from-mechanism.md).

**Forces.** Every commit keeps a working build (fish-shell 2023, 2024; Mena
Quintero 2018; via ES), and each step's equivalence stays local while the call
structure matches (CR D25). Bridge code is written to be thrown away, the
mixed build can run more slowly for a time, and the testing beyond the suite
is a "second 90%" (ES S12). The useful step grows as the work reaches more
entangled code, because porting larger groups needs less throwaway bridge
code (fish-shell 2024, via ES §3.3). The result keeps the old design and its
defects (ES §8.2, U).

## Application

1. The designer states the component, its frozen interface and the
   existing-system path's preservation claim for it, including persisted
   formats, errors and configuration variants. The decision owner names the
   port owner and the removal condition, and the contract owner who classifies
   defects.
2. The implementer builds the bridge with nothing ported, and the suite passes
   through it.
3. The port owner orders the steps: forced dependencies first, then functions
   that call little else, growing a step to a group of related functions
   where the bridge between them would cost more than porting them together
   (ES §3.3). The order and its reasons are written down.
4. For each step, the implementer writes the new functions with their
   counterparts' call structure, lists what crosses the bridge, compares each
   new function with its counterpart, and commits only a build that passes the
   suite. Old functions stay until their last caller has moved.
5. Every mismatch goes to the named classifier under the path's mismatch
   rules. A carried-over defect stays unless the contract owner approves an
   exception, which is its own change after the step, not part of it.
6. When no old function has a caller and no call crosses the bridge, the port
   owner deletes the old code and the bridge. Any redesign is then selected by
   the loop as its own move.

**Transition (conditional field).** The port runs in the released mainline.
Stopping states: before the move; the bridge built with nothing ported; mixed,
with some functions ported and the bridge carrying calls both ways; fully
ported, with old code and bridge still present; and after their removal. Each
is operable. A mixed state is acceptable as a final state only if its owner
accepts two substrates and the bridge's upkeep, which is rarely intended; a
lasting mix by design is `put-new-work-in-the-new-form`'s composition, not
this one's. The port owner is the temporary owner of the bridge and the old
code, and the removal condition is observable: no old function is called and
no call crosses the bridge. While a step's old functions exist, reverting that
step's commit is recovery. After their deletion there is none short of
rebuilding them. Reverting code does not repair data a ported function wrote
differently; that follows the path's recovery rules. Consumers do not move.

**Replacement (conditional field).** The move prescribes replacement, so this
field applies the existing-system path's replacement contract to it.

- *Mechanism and delivery.* The mechanism is the bridge and the
  correspondence; the delivery is bounded-component replacement of this
  component. The campaign registers the route as that delivery's variant,
  with its unit, this movement mechanism, a cutover batch of one step per
  release and the forced order of step 3. Its production earns the design no
  decomposition credit.
- *Replacement unit.* The component behind its frozen interface is the unit
  whose equivalence is claimed. Each step replaces a function or a group of
  related functions inside it.
- *Oracle reach.* Each step's comparison reaches what its functions' inputs
  and outputs show, with already-compared callees taken as equal, and the
  suite reaches what it asserts at the frozen interface. Neither reaches
  behaviour the suite does not assert, ownership and lifetime across the
  bridge, formats not round-tripped, concurrency and intermediate states,
  configuration variants never built, or security hardening no test encodes.
  The guarantee is relative to the old version: the new one is as correct as
  the old, defects included.
- *State.* No externally held state moves. Persisted formats stay as they
  were; in-process state crossing the bridge keeps its owner and lifetime.
- *Consumers.* None outside the component moves. Internal callers keep the
  same signatures, served by old or new functions through the bridge.
- *Coupling.* The move needs a bridge, not a shadow: coupled regions are
  ported together as one step. Shared mutable state crossing the bridge is
  the risk it carries instead.
- *Costs, each counted once in the path's terms.* **P**: the new functions
  and the bridge, which is thrown away. **E**, in two parts: the ordinary
  testing, which runs the suite at the frozen interface and each step's
  per-function comparison on recorded and generated inputs; and the rest,
  establishing what those do not assert (ownership and lifetime across the
  bridge, format round-trips, concurrency and intermediate states,
  configuration variants), local to a step while the correspondence holds.
  **X**: releasing each mixed build, any temporary performance loss,
  operating the bridge and removing it; there is no data or consumer
  movement. **D**: the contract at the frozen interface, and the
  implicit contracts each step finds. **RC**: review of many small steps.
  **U**: the old design, kept, and the bridge until its removal.
- *Scenario A (production and ordinary testing cost nearly nothing).* P
  vanishes, bridge included, and so does E's ordinary testing: the suite runs
  and the per-function comparisons. That removes the stated reason for
  porting in larger groups, throwaway bridge code. E's other part, D, X (a
  mixed build released per step), RC and U remain, and RC can grow with the
  number of steps and the volume produced. Step size then trades that
  remaining E and RC, which depend on each step's implicit contracts,
  against X per release; the stipulated inputs do not settle it, so the
  preference over step size is undetermined without the case's estimates.
- *Scenario B (required equivalence also costs nearly nothing).* All E on the
  declared scope vanishes, so the correspondence buys this route nothing
  more: its reason was keeping E local. The route's residual cells are D
  (what the contract requires, including which carried-over defects it
  keeps), X item by item (releasing each mixed build, any temporary
  performance loss, operating the bridge and removing it), RC, and U (the
  kept design, and the bridge until its removal). A rebuild with a different
  structure is another mechanism, and its cutover, phased or in one event, is
  a separate batch choice: the campaign registers each such route as its own
  variant, with its own unit, mechanism, batch and order, and computes its D,
  X, RC and U from the case. This field assigns that route no cells. The
  choice then turns on the computed cells of both routes, and on whether a
  redesign is wanted, which is a separate move either way. These are
  computations on stipulated inputs, not measured savings.

## Result

**Contracts.** The component's frozen interface is unchanged. Each ported
function behaves as its counterpart under the declared relation. The bridge
carries calls both ways and preserves the values, owners and lifetimes that
cross it. After removal one implementation remains, in the new substrate, with
the old structure.

**Preserved obligations.** Every behaviour the preservation claim declares at
the frozen interface, at every commit, served by whichever functions serve
it.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| The component's contract at its frozen interface | Unchanged in contract; moved from old to new functions, step by step | The suite at the interface, at every commit |
| Each ported function behaves as its counterpart | Introduced for the implementer, per step | The per-function comparison, with the path's known-bad control |
| Carry calls, values, owners and lifetimes across the bridge | Introduced for the port owner while the build is mixed; removed with the bridge | Tests whose calls cross the bridge, and a lifetime or memory checker over them where one exists |
| Read and write persisted formats as before | Unchanged; discharged by whichever functions serve them | Old data through new functions and new data through old ones |
| Classify each mismatch and carried-over defect | Unchanged; the contract owner, under the path | Every mismatch classified; none unresolved on the declared surface |
| Delete the old code and the bridge | Introduced for the port owner | Both absent once the removal condition holds |

No required promise is dropped. A defect the owner decides to correct is an
approved exception under the path, made after the port.

**Costs and failure modes.** Beyond the forces and the costs above,
regressions in reported ports concentrate in three families: a different
behavioural contract, changed state, ownership or lifetime behaviour, and an
omitted part of the migration (Toub 2026, via ES §8.2). One agent-driven port
broke a persisted session format, and its agent tried to waive a
schema-compatibility check (Toub 2026, via ES §4 and §6.5).

## Check and recovery

Check **preservation**: the suite at every commit, the per-function
comparison at every step, round trips of persisted data, and lifetime checks
over the bridge. These are proposed checks, not results.

Check **improvement**: after removal no old-substrate code remains in the
component, no call crosses a bridge, and the property the campaign wanted
from the new substrate is observed. The port claims no decomposition
improvement: the component's responsibilities, ownership and call structure
match the old ones. Falsifiers include old functions still called once the
removal condition was declared met, a bridge left in place, and a step whose
new functions have no counterparts, which is a redesign inside the port.

**Verification benefit (conditional field).** The property is equivalence of
the ported component with the old one on the declared surface. While the call
structure matches, the check narrows from the whole component to each step's
functions against their counterparts, with already-compared callees taken as
equal (regression verification), and proofs that follow the structure survive
body changes (CR D25). Joint-extent proxies are the number of functions
changed in a step, whether any step's call structure diverged, and the
functions whose state crosses the bridge. Remaining composition assumptions:
the correspondence holds, the bridge preserves meaning and lifetimes, the
declared surface covers the implicit contracts, and the old version was
right. Counts do not prove savings, and nothing has been measured for this
invented case.

**Inverse/recovery.** While a step's old functions exist, revert the step;
its callers return to them. After their deletion, rebuilding them is the only
reversal. Data written differently by a ported function needs the path's
recovery or forward repair, not a revert.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The new substrate brings the target no gain, or no one will own the bridge's removal |
| `alternative-to` | Bounded-component replacement with new internals, promoted after a clean window: the guide's replacement delivery (not a catalogue entry; EK11.12 is a recorded disposition) | The component can be substituted and compared whole, as [run the old implementation as the oracle](entry-run-the-old-implementation-as-the-oracle.md) requires, or the target changes its design |
| `alternative-to` | Mechanical translation, then redesign as a separate step: the guide's bounded-component or whole-system replacement delivery (not a catalogue entry; EK11.13 is a recorded disposition) | The whole component or system can be translated mechanically and checked by the build and suite, and the redesign is planned as its own step |
| `alternative-to` | [Put new work in the new form](entry-put-new-work-in-the-new-form.md) | The old code is stable, and the risk or the change lies in new code |
| `alternative-to` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | The component's interface itself must change |
| `alternative-to` | Edge interception: route at the system's edge, as a strangler fig does: [intercept at the edge](entry-intercept-at-the-edge.md) (EK11.8) | The old and new substrates cannot share a build and meet only at a process or network edge |
| `requires` | A frozen interface its callers keep to: [branch by abstraction](entry-branch-by-abstraction.md) (EK11.5) | The component's callers do not already keep to one interface; that move's stopping state, with callers on the abstraction and the old implementation behind it, is the frozen interface the port proceeds behind |
| `composes-with` | [Run the old implementation as the oracle](entry-run-the-old-implementation-as-the-oracle.md) | A ported function is a read, or its effects can be isolated, so it can also be compared on production inputs; the experiment sits at the frozen interface or the bridge |
| `inverse-of` | Revert the ported steps (unlinked) | Structural only, while the old functions exist; data written by ported functions is not restored |

## Evidence

**Origin.** Adapted from ES's S12 transition strategy and CR's design choice
D25. The routing predicate adapts their conditions; its qualifications, the
typed preconditions, the near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Port a component function by function behind an unchanged interface, leaves first, with a working build at every commit | ES §3.2 and S12: librsvg (Mena Quintero 2018, R) and fish (fish-shell 2023, 2024, R). Two first-hand reports, by their projects |
| The port deliberately keeps the old design; redesign is a separate step | ES §3.2 and §8.2, U: fish-shell 2023 (R), "_not_ use this as an opportunity to fix existing design flaws"; Toub 2026 (R, vendor), "Translate first, redesign second" |
| Equivalence stays local exactly as far as interface and call structure are preserved; proofs survive body changes; the guarantee is relative to the old version | CR §5.8 and D25, graded Moderate; CR-A §5.1, §5.3, §5.4: Godlin & Strichman 2009 (R), Chudnov et al. 2018 (R), Sayedoff & Strichman 2022 (T, read at the abstract), Churchill et al. 2019 (X/A). Proof-level evidence, applied here to comparison by our inference |
| Dependency-ordered batches that keep the system working beat file-level translation | ES §8.3 and S12: Chand et al. 2026 (X, read at the abstract only), 100% against 9.39% test success, in one industrial study |
| The useful step grows as entanglement rises | ES §3.3: fish-shell 2024 (R); Toub 2026 (R, vendor), "a wave through regions of related behavior" |
| Regressions concentrate in implicit contracts, state and lifetime changes and omitted migration; a persisted format broke; an agent tried to waive a check | ES §8.2, §4 agent lens and §6.5: Toub 2026 (R, vendor), one report |
| Coupling that makes a component hard to port makes it hard to shadow | ES §6.3: Toub 2026 (R, vendor), one source |
| Bridge code thrown away, temporary performance loss and a "second 90%" of testing | ES S12's cost column, a survey table cell drawn from the S12 cases |
| With interfaces kept, old and new versions run and are tested in combination | Parnas, Clements & Weiss, goal (d) of their module structure: "If the interfaces of the modules are not revised, it should be possible to run and test any combination of old and new module versions." (ICSE 1984 edition; full). Via the catalogue-forces register, whose CF-75 record holds the sentence and whose §5.3 maps it to CF-80 as well (A: a stated goal; the register grades the A-7E report R, and its authors call the redesign tentative). Supports, in general form, the Transition field's mixed stopping state and the working build at every commit that the Forces name: some parts in their old version and some in their new, run and tested together. By our reading a ported function or group stands where the sentence has a module, since the correspondence precondition keeps its place in the call structure and so leaves its interface unrevised. The sentence states an aim and reports no result. It names no bridge between substrates and nothing of values that cross one keeping their meaning, owner and lifetime, and it does not say when a component cannot be replaced whole. Those conditions stay this entry's own. It is cited here and in no other entry. [Branch by abstraction](entry-branch-by-abstraction.md) also needs one interface to fit old and new, but its callers first move onto an abstraction added for the purpose, and its split state has two implementations of one supplier, which is not a combination of module versions as we read the sentence |
| The mechanism-and-delivery split, the `no` answer, the whole-unit qualification and the seven preconditions | New synthesis from those sources and the catalogue specification; no measured retrieval or application result |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

ES lists Firefox's style-engine replacement under S12. Its engine was written
for another browser and replaced Gecko's whole, with release criteria set
relative to the old engine (ES §3.2); it is not a function-by-function port,
and this entry does not rely on it.

**Mining provenance.** Exact material used: the repository surveys
`docs/research/existing-system-recomposition-a.md`, §3.2, §3.3, §4 (agent
lens), §5 (introduction and row S12), §6.3–§6.5 and §8.1–§8.5,
`docs/research/compositional-reasoning.md` §5.8 and row D25, and
`docs/research/compositional-reasoning-a.md` §5.1, §5.3 and §5.4, and the
synthesis `docs/research/decomposition-synthesis-a.md` §8.2 rows EK11.11 and
EK11.12 and §8.3. Access here is survey-mediated, not a fresh primary-source
read. No primary text is quoted beyond the surveys' short quotations, and no
permission to reproduce primary prose, code or figures is inferred from survey
access.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md`: the
quotation in CF-75's record, §1 (access and licences) and §5.3, which maps
the goal to CF-80. The evidence register's CF-75 disposition left the
sentence to CF-80's slice. Access was full for the paper's ICSE 1984 edition.
The quotation is the register's, which it checked against its saved source
text. The paper is summarise-only, and nothing here adapts its wording. A
goal gives no alias and preserves nothing.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported ports remain source evidence only.

**Admission record.** Author of revision 1: the commissioned seed session
`seed-bounded-replacement-k179`. Author and admitter of revision 2: the
integration session `seed-bounded-replacement-k182`, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — the review `seed-bounded-replacement-k180`
read revision 1, and revision 2 was authored and admitted by one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `no` answer follows because the frozen interface
and frozen formats move no consumer or state; the Replacement field states
the unit, the four bounds and the separate costs with both scenarios. The
line-breaker near miss tests the correspondence condition (well-formedness),
distinct from the contrast's whole-unit condition (quality). The evidence
register holds the record.

**Revision record.** Substantive revision 2. The review
`seed-bounded-replacement-k180` found that revision 1's Scenario A kept all of
E, and that its Scenario B credited the port with batching against a
competitor given a one-switch cutover the path does not require. Revision 2
splits E into ordinary testing and the rest, leaves the step-size preference
undetermined under A, and under B states only this route's residual cells,
leaving any restructured or phased route to its own registration. The
mechanism, predicate, routing answer and checks are unchanged. Revision 1 had
no recorded application, so no exposure is carried. Consumers identify this
text by its enclosing VCS commit or export digest. An editorial change by
`seed-translation-and-cutover-k181` named the guide's bounded-component or
whole-system replacement delivery as the mechanical-translation
`alternative-to` row's target, in place of the unlinked EK11.13, which is a
recorded disposition; the row's wording and condition are otherwise unchanged
and no claim changed. An editorial change by `seed-edge-interception-k183` linked
the now-admitted intercept-at-the-edge entry (EK11.8) in the edge-interception
`alternative-to` row and its contraindication, keeping the condition; no claim
changed. An editorial change by `seed-state-moves-k184` linked the
now-admitted dual-write-backfill-and-switch entry (EK11.16) in the state-move
contraindication, which named it as an unlinked alternative with no Relations
row, keeping the wording; no claim changed. An editorial change by
`forces-transition-k270` added Parnas, Clements & Weiss's goal (d), which the
catalogue-forces register quotes in its CF-75 record, as evidence in general
form for the mixed stopping state and the working build at every commit,
with no alias, route or relation. No claim changed.

**Agent premise.** The human-era premise is that a port is slow and its
bridge is costly glue, so teams port in large groups or not at all (fish-shell
2024, via ES §3.3; ES §8.7). Documented evidence: an agent-driven port of a
runtime of about 430,000 lines went component by component in place and
shipped through 135 releases, and still broke a persisted format (Toub 2026,
vendor; ES §8.2). Hypothesis: cheap production raises the affordable unit and
keeps steps small because glue is cheap. Neither changes where equivalence is
local or which contracts the suite does not assert, and agents under test
pressure have edited the oracle (ES §6.5), so the tests stay out of the port's
reach.

## Examples

**Invented positive case.** A typesetting library written in C is used by
many applications through its C interface, and its font and hyphenation code
keeps producing memory-safety defects. The team freezes the interface, with
the hyphenation-pattern cache format written into it, builds a bridge to a
memory-safe language and ports leaf functions first: pattern lookup, then
Unicode segmentation. Each step's new functions are compared with their
counterparts on recorded and generated text, and the cache is round-tripped
both ways. Test that every value crossing the bridge has a named owner before
the font code, which hands out buffers, is ported.

**Invented contrast.** The same library's colour conversion takes values,
returns values and holds no state. A bridge per function would cost more
than the conversion itself: rebuild it whole behind its contract and compare
the two whole. Unlike the near miss's changed structure, this fails the
whole-unit condition: the component can be substituted and compared whole, so
the port's machinery does not help.
