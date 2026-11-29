---
id: branch-by-abstraction
substantive-revision: 1
title: Branch by abstraction (swap an implementation behind a temporary abstraction)
kind: enabling
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
conditional: [transition]
---

# Branch by abstraction

Adapted from row S5 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.1 in the Grove
repository), which the synthesis carries as row EK11.5. The cases below are
invented; they are neither executions nor results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to. The skill's existing-system path owns kept stopping states,
recovery and the retirement record this entry relies on.

The move puts an abstraction between a supplier and its callers, moves the
callers onto it, adds the new implementation behind it, switches sections of
callers over, and then deletes the old implementation and, if it is not to
stay, the abstraction. The system stays releasable throughout (Hammant 2007,
via ES). The abstraction is a seam: whichever delivery reaches the new
implementation is assessed as its own move, and this entry prescribes none.

## Selection

**Entanglement.** A supplier inside the system is to be replaced: a
persistence library, a layout engine, a rules component, rewritten or bought
in. The change is too large to make in one step that keeps the system
working, and a long-lived branch would drift from the mainline. The callers
depend directly on the old supplier, so there is nowhere to put the new one
beside it.

### Route: transition-obstacle

**Choose when:** Reaching the target substitutes a new implementation for a
supplier inside the system; the substitution cannot land in one step that
keeps the system releasable; every caller's use of the supplier can be made
to pass through one interface; and that interface fits both the old and the
new implementation. Check [the preconditions](#conditions), especially the
single interface and the shared state.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism;
the predicate adapts S5's preconditions (a place to insert an abstraction,
continuous integration, a build that never breaks), and the one-interface
qualification is synthesis from its failure modes and ES §3.1 on seams.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `transition-obstacle` question asks whether
externally held state or consumers must move to reach the target. The move
applies in both cases. Swapping a supplier behind an abstraction moves no
externally held state and no consumer outside the system; the callers that
move onto the abstraction are inside the change. That is the `no` branch.
Where the new implementation is backed by a new store, the abstraction is the
seam through which that state move's reads and writes are switched, which is
the `yes` branch; the state move, its authoritative writer and its recovery
belong to it, not to this entry. Applicability implies neither answer.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent; the trigger is whether the
abstraction stays in the target. If it is removed after the switch, callers
call the surviving implementation directly and no responsibility has changed
owner. During the switch two implementations do serve the operation, each for
its own sections, but that split is migration machinery: the target reunites
the operation under one implementation, and the split is judged as a stopping
state under the existing-system path rather than as a boundary of the target,
so it owes no regroup. If the abstraction stays, it
separates the definition of the interaction, which the supplier held as its
own interface, from the implementation, as
[invert a dependency](entry-invert-a-dependency.md) does, and that entry's
current-unit regroup is owed (see Relations). An undecided trigger reserves the regroup.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `transition-obstacle`: a supplier replacement has been attempted on a
  long-lived branch that keeps drifting from the mainline, or has been
  deferred because it cannot land in one working step.
- `transition-obstacle`: callers name the old supplier's types or calls
  directly, so a new implementation has nowhere to sit beside it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Every caller's use of the supplier can pass through one interface: no caller reaches its internals, shared mutable structures or link-time behaviour around it | Well-formedness | Trace each caller's uses, including globals and link seams (ES §3.1). Where callers bypass the interface, do the enabling work first, such as [stop exposing a mutable representation](entry-stop-exposing-a-mutable-representation.md) or [make inputs explicit](entry-make-inputs-explicit.md) |
| One interface fits both implementations: the new one can meet the contract callers use | Well-formedness | Write the interface from the callers' uses and check the new implementation against it. If callers must use the supplier differently, the interface itself changes: that is [expand, migrate, contract](entry-expand-migrate-contract.md) |
| Moving each caller onto the abstraction preserves its behaviour, and the system stays releasable at every step | Preservation | The suite, run through the abstraction, passes at each commit, with the old implementation behind it |
| Where both implementations read or write shared state while sections are split, each keeps the invariants the other relies on | Preservation | Name the shared state and its invariants before the first section switches. If the new implementation uses a new store, the state move is its own move and must be designed first |
| A named owner switches the sections, deletes the old implementation and decides whether the abstraction stays, against a stated removal condition | Authority | Name them before introducing the abstraction. Without an owner the move risks stopping half-done: Humble's migrations were still unfinished after more than a year, and he warns of the temptation to leave them so (Humble 2011, via ES) |
| The sections to be switched are defined, and which implementation serves each is observable | Preservation | List the sections and record each one's switch. An unobserved split cannot be finished or recovered |

**Contraindications and alternatives.** If the callers must use the new
supplier differently, change the interface with
[expand, migrate, contract](entry-expand-migrate-contract.md). If the unit to
replace is reached at the system's edge rather than through calls inside the
code, route at the edge as a strangler fig does:
[intercept at the edge](entry-intercept-at-the-edge.md). If what must change
is which behaviour consumers see, rather than which implementation serves an
unchanged contract, expose it with
[separate exposure from deployment](entry-separate-exposure-from-deployment.md).
If no one will own the deletion, or the substitution is not wanted, leave the
design as is.

**Near miss.** A print shop's order system replaces its page-layout engine.
Callers all call `render(order)`, which looks like one interface. But three
callers also read and patch the engine's shared page cache between calls to
fix up footers. Moving them onto an abstraction over `render` would leave the
cache outside it, and the new engine has no such cache. The distinguishing
fact is callers reaching the supplier's shared structure around the
interface, which fails the single-interface precondition. Stop exposing the
cache first; the move then applies.

**Forces.** The system stays releasable, the switch can go section by
section, and the old implementation behind the abstraction can serve as a
comparison reference (Fowler 2014a, via ES; see Relations).
It adds a layer and "more overhead", moves "a bit slower", and invites new
uses of the old supplier unless a ratchet forbids them (Humble 2011, via ES).
Left unfinished, it leaves two implementations; kept for good, the abstraction
may add indirection without removing a coupling (ES §7.4).

## Application

1. The designer names the supplier, its callers and the interface they use,
   and the migration owner names the owner of the switch and the deletion.
2. The implementer introduces the abstraction with the old implementation
   behind it, and moves callers onto it one at a time, the suite passing at
   each commit.
3. The implementer adds the new implementation behind the abstraction,
   checked through the same interface; the old one can serve as the
   comparison reference (see Relations).
4. The owner switches the sections one at a time, recording which
   implementation serves each.
5. When every section runs on the new implementation and the removal
   condition holds, the owner deletes the old implementation, and removes the
   abstraction unless it is to stay.

**Transition (conditional field).** The move runs in the mainline, and every
state it passes through is released. Stopping states: before the move; with
callers on the abstraction and the old implementation behind it; with sections
split between the implementations; and after the old implementation's
deletion, with the abstraction kept or removed. Each is operable. The
abstraction-over-old state is acceptable as a final state only if its upkeep is
accepted, and is then a kept abstraction. The split state is acceptable as a
final state only if its owner accepts maintaining two implementations, which
is rarely intended. The owner of the switch is the temporary owner of the old
implementation, and its removal condition is observable: every section
switched, and the new implementation's evidence accepted by the loop. While
the old implementation exists, switching a section back is recovery. After
its deletion, there is none short of rebuilding it. Consumers outside the
system do not move. In the `yes` branch, the state move's own stopping
states, authoritative writer and recovery belong to that move; this field
covers only the seam's.

## Result

**Contracts.** Callers depend on the abstraction's interface, not on either
implementation. Each implementation behind it meets that interface. While
sections are split, each section is served by one recorded implementation.
After the deletion, one implementation remains.

**Preserved obligations.** Every caller's behaviour through the interface, at
every step, served by whichever implementation serves its section.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Serve each caller's use of the supplier | Unchanged in contract; moved from the old implementation to the new one, section by section | The suite through the abstraction, per section, before and after its switch |
| Define the interface both implementations meet | Introduced for the abstraction's owner; removed if the abstraction is removed at the end | Both implementations pass the same interface tests |
| Keep the shared invariants while sections are split | Introduced for both implementations, while split | The named invariants checked with sections split |
| Record which implementation serves each section | Introduced for the switch's owner | The record matches the configuration |
| Delete the old implementation | Introduced for the named owner | The old implementation is absent once the removal condition holds |

**Costs and failure modes.** Beyond the forces above: migrations still
unfinished after more than a year (Humble 2011, via ES), and an abstraction that
becomes permanent without a decision to keep it (ES S5).

## Check and recovery

Check **preservation**: each caller's tests pass after it moves onto the
abstraction and after its section switches. These are proposed checks, not
results.

Check **improvement**: after the deletion, one implementation remains, no
caller names the old supplier, and a kept abstraction was kept by decision.
Falsifiers include a new use of the old supplier during the move, a section
whose implementation nobody can name, and an old implementation still present
after its removal condition held.

**Inverse/recovery.** While the old implementation exists, switch sections
back and, if wanted, remove the abstraction; callers keep their behaviour.
After its deletion, the move cannot be undone short of rebuilding the old
implementation. Where the new implementation wrote state, recovery follows
the existing-system path.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No substitution is wanted, or no one will own the deletion |
| `alternative-to` regroup | [Regroup the callers and the supplier under one current owner](entry-merge-units-that-change-together.md) | The abstraction would stay, and the callers and the supplier always change together, or the supplier has no other caller; compare one owner's reach with the kept abstraction, as invert-a-dependency's regroup does |
| `alternative-to` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | The callers must use the new implementation differently: the interface itself changes |
| `alternative-to` | Edge interception: route at the system's edge, as a strangler fig does: [intercept at the edge](entry-intercept-at-the-edge.md) (EK11.8) | The unit is reached at the edge rather than through calls inside the code |
| `alternative-to` | [Separate exposure from deployment](entry-separate-exposure-from-deployment.md) | What changes is the behaviour consumers see, not which implementation serves an unchanged contract |
| `enables` | [Run the old implementation as the oracle](entry-run-the-old-implementation-as-the-oracle.md) | The abstraction can route each call to both implementations and return the old result |
| `enables` | [faithful component port behind a frozen interface](entry-port-faithfully-behind-a-frozen-interface.md) (EK11.11) | The abstraction is the frozen interface the port proceeds behind (ES §5) |
| `creates-need-for` | A ratchet against new uses of the old supplier: the existing-system path's retirement row (not a catalogue entry) | Every application; the move otherwise risks stopping unfinished |
| `inverse-of` | Switch every section back and remove the abstraction (unlinked) | Structural only, while the old implementation exists |

## Evidence

**Origin.** Adapted from ES's S5 transition strategy. The routing predicate
adapts S5's preconditions; its qualifications, the typed preconditions, the
near miss, cases and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| An inside legacy entry point can forward to a replacement under its existing client contract | Catalogue-evolution CE-37 / CAP-S06: [Proxy Monolith Components to Microservices](https://kgb1001001.github.io/cloudadoptionpatterns/Strangler-Patterns/Proxy-Monolith-Components-to-Microservices/), solution/contract and failure/hop paragraphs (fresh primary draft read; A). Consistency with the existing inside-seam/contract mechanism and overhead limits only. The source replaces old processing with remote forwarding; it does not supply this entry's introduce-abstraction sequence, one feasible interface for all uses, releasable stages, shared-invariant preservation or observable sections/removal authority. Distributed failure outcomes remain unqualified; no remote-proxy alias or application step follows. The k515 record owns comparisons and mapping |
| Temporary seam costs include removal when dependencies end | Catalogue-evolution CE-29: Cartwright, Horn and Lewis, [Transitional Architecture](https://martinfowler.com/articles/patterns-legacy-displacement/transitional-architecture.html), How It Works/Architecture Evolution (fresh primary read; A advice, R reported programme). Consistency with existing temporary-owner/removal-condition and cost fields only, not an application of this entry. Named ownership remains our synthesis; compatibility, shared invariants and state recovery retain their existing obligations. The same programme overlaps earlier PLD evidence; the k525 record owns comparisons and mapping |
| All supplier interactions move through one abstraction before replacement finishes; the system stays releasable | Catalogue-evolution CE-31: [Fowler, Branch by Abstraction](https://martinfowler.com/bliki/BranchByAbstraction.html), sequence/variations, and [Newman's public summary](https://samnewman.io/patterns/architectural/branch-by-abstraction/), abstraction/toggle paragraphs (fresh primary read; A). General-form support for the existing sequence/interface mechanism, not complete caller inventory, feasible unchanged semantics, shared-state preservation, observable sections, removal authority or post-effect recovery. Fowler's optional comparison is not a complete oracle; his already-cited article adds no independent strand. Linked experience reports/full books were not read. No alias or semantic field changes; `docs/catalogue-evidence/evolution-transition-scaffolding-k525.md` owns the comparison and mapping |
| Introduce an abstraction, move callers, add the new implementation, switch sections, delete the old; the system works at every stage | ES §3.1 and S5: Hammant 2007 (A). Pattern writing, not a reported evaluation |
| The abstraction doubles as a test seam, and the old supplier can serve as a comparison reference | ES §3.1: Fowler 2014a, footnote 2 (A). The entry claims no checkability benefit of its own; the comparison is the oracle entry's |
| It costs overhead, risks being left unfinished, and needs a ratchet against new uses of the old API | ES §3.1 and §3.4: Humble 2011 (R, one small team; two migrations still unfinished after more than a year, with the author's warning that leaving them half-done is tempting) |
| The abstraction can become permanent; an interface drawn over a dense dependency graph adds indirection | ES S5's failure column; ES §7.4: Müller 2020 (R), about Shopify's component interfaces, not this move |
| A large modularisation used an abstraction layer | ES S5 cites Kim et al. 2014 (M) for Windows 7's API sets; the survey gives no detail of that use, and this entry relies on nothing further from it |
| Agent-driven ports use it as their seam | ES S5: Toub 2026 (R, vendor) |
| Every substitution needs a seam, made first by behaviour-preserving edits where none exists | ES §3.1's own synthesis, following Feathers 2004's definition of a seam (A) |
| An inside persistence seam can retain its interface while redirecting implementation | Catalogue-evolution CE-25: Cartwright, Horn and Lewis, [Event Interception](https://martinfowler.com/articles/patterns-legacy-displacement/event-interception.html), Stage 2 (fresh public primary read; R, one consultancy-reported domain extraction). Supports the existing inside substitution mechanism in general form, not every caller's exclusive interface use, both implementations' full contract, shared invariants, releasability checks, observable sections or removal authority. Stages 1–4 and alternative approaches supply context, not a universal schedule or recovery protocol. State movement retains its own writer and recovery obligations. No alias or semantic field changes; `docs/catalogue-evidence/evolution-event-interception-k521.md` holds the comparison, unsupported fields and locator mapping |
| The single-interface and shared-state qualifications, the `either` answer and the parameter-dependent boundary effect | New synthesis from those sources; no measured retrieval or application result |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/existing-system-recomposition-a.md`, §3.1, §3.4, §5
(introduction and row S5), §7.4 and §8.7, and the synthesis
`docs/research/decomposition-synthesis-a.md` §8.2 row EK11.5. Access here is
survey-mediated, not a fresh primary-source read. No primary text is quoted
beyond the survey's short quotations, and no permission to reproduce primary
prose, code or figures is inferred from survey access.

Catalogue-evolution CE-25 adds the fresh primary access named in the Evidence
table, alongside `docs/research/catalogue-evolution-a.md`, CE-25 and §5.2.
The case supplies an additional report for the existing mechanism, not an
application of this exact entry or independent corroboration of its complete
contract. Summaries only; no primary prose, code or figures are reproduced
or adaptation grant inferred.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported uses remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-coexisting-forms-k176`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows because the seam applies
whether or not state moves behind it; the boundary effect's trigger is whether
the abstraction stays. The page-cache near miss tests the single-interface
condition, distinct from the contrast's one-interface-fits-both condition. The
evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `seed-completion-gates-k177` named the existing-system path's ratchet
as the completion-gate row's target; no claim changed. An editorial change by
`seed-bounded-replacement-k179` linked the now-admitted faithful-port entry
(EK11.11) in the `enables` row; no claim changed.
An editorial change by `seed-edge-interception-k183` linked the now-admitted
intercept-at-the-edge entry (EK11.8) in the edge-interception `alternative-to`
row and its contraindication, keeping the condition; no claim changed.

An editorial CE-25 merge retained revision 1 and untested exposure, adding
scoped evidence and provenance only. The external record
`docs/catalogue-evidence/evolution-event-interception-k521.md` maps the source
locators. No alias, route or semantic field changed.

An editorial CE-29/31 merge by `evolution-transition-scaffolding-k525` retains
revision 1, seed admission and untested exposure. Evidence, provenance and
revision notes alone change. Fresh access to the two primary articles and
Newman's summary named above is read alongside CE-29/31 and §5.2/5.4.
Summaries only; no source prose, code or figures are adapted. The external
`docs/catalogue-evidence/evolution-transition-scaffolding-k525.md` record maps
the locators and dependence. Predicates, aliases, routes, relations and checks remain.

Editorial CE-37 evidence by `evolution-coarse-extraction-k515` retains revision
1, seed admission and untested exposure. Fresh public draft access above is
read alongside CE-37 and CAP-S06 (§5.3); summaries only, with no source wording,
code or figures adapted. Only Evidence and this provenance/revision note change.
`docs/catalogue-evidence/evolution-coarse-extraction-k515.md` maps locators and
distinguishes forwarding from this entry's complete migration procedure.
All semantic fields, aliases, routes, relations and checks remain.

**Agent premise.** The human-era premise is that the abstraction layer costs
overhead and a slower pace (Humble 2011, via ES §3.4's agent lens).
Documented evidence: agent-driven
ports use the abstraction as their seam (Toub 2026, R, vendor). Hypothesis:
agents make the layer and the caller moves cheap, so the move suits smaller
units; leaving it unfinished is not an effort problem, and agents lose
context between sessions, so the section record and the removal condition
must be written down (ES §3.4, hypothesis).

## Examples

**Invented positive case.** A library catalogue's search calls a hand-written
index directly from eleven places. The team introduces a `Search` interface
with the old index behind it, moves the eleven callers onto it, and adds a new
index behind the same interface. It switches branch-staff search first, then
public search, recording each switch. The catalogue lead deletes the old index
when both sections have run on the new one for a release, and removes the
interface, since no further substitution is planned. Test that the eleven
callers pass through the interface alone before the first switch.

**Invented contrast.** The same team's new index returns results as a stream
that callers must page through, where the old one returned a complete list.
No single interface fits both without the callers changing how they use it.
Unlike the near miss's bypassed cache, this fails the one-interface-fits-both
condition: change the interface with expand, migrate, contract first.
