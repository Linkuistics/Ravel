---
id: map-prerequisites-by-attempt-and-revert
substantive-revision: 2
title: Map a goal's prerequisites by attempt and revert (Mikado discovery)
kind: process
entanglements: [dependency-tangle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [Mikado method, Mikado graph, naive approach]
conditional: [process]
---

# Map a goal's prerequisites by attempt and revert

Adapted from the discovery steps of the Mikado method (Ellnestam & Brolund
2014, ch. 1), which the existing-system survey carries as row S3 (ES:
`docs/research/existing-system-recomposition-a.md` §5.1 in the Grove
repository) and the synthesis as row EK11.3. This is a bounded subordinate
procedure, not a design move: it changes nothing that it keeps. The cases below
are invented; they are neither executions nor results. Selection comes first:
read the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to. The redesign loop owns selection, alternatives, judgement,
retention and the exit. The skill's existing-system path owns forced orderings,
and the campaign decides which of the probe's orderings are forced.

## Selection

**Entanglement.** A campaign goal is a concrete change to an existing
implementation: move a group of units into their own module, cut a dependency,
or substitute an interface. The change is obstructed, but nobody can list what
obstructs it. The available views show the declared dependencies. They do not
show which of them the goal actually disturbs, or which further changes each
disturbed dependency would need in turn. The parties are the goal's units and
every unit that breaks when the goal is attempted. The shared knowledge is the
dependency structure between them, which is still unknown.

### Route: dependency-tangle

**Choose when:** The declared goal is an actionable change to an existing
implementation, and dependencies that no available view enumerates obstruct it.
The implementation must be in a known working state that can be restored
exactly. It must also have a named check (build, tests, a start-up run) that
reports breakage in less time than the declared attempt budget. Attempts must
run in an isolated working copy that reaches no live state or consumer. Check
[the preconditions](#conditions), especially check coverage and isolation.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), procedure
claim; the goal, the naive attempt, the errors surfaced "by the compiler or
your tests" and the revert to "the last known working state" are the source's
steps, and the "no view enumerates" and isolation qualifications are synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `dependency-tangle` question asks whether the
obstructing dependency participates in a cycle. The probe is used before that
is known, and its predicate needs no cycle fact, so it applies either way.
The graph's shape does not answer the question. Its nodes are chosen
solutions, not dependencies. An acyclic dependency can still lead to mutually
dependent solutions. A dependency cycle need not be crossed by the chosen
attempts or seen by the named check. A cycle recorded on the graph is a lead
for a dependency trace scoped to the nodes on it. Only that trace establishes
the question's `yes`. The existing-system path treats a cycle of forced
dependencies as a call for an enabling move or a larger unit. Applicability
implies neither answer. **Origin:** new-synthesis. **Evidence:**
[Evidence](#evidence), routing claim.

**Boundary effect:** none. Every attempt is reverted, including a clean one, so
the design after the probe is the baseline. No responsibility or invariant
changes owner, and no regroup is owed. Each prerequisite the campaign later
applies is its own move, with its own boundary effect and counter-moves.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `dependency-tangle`: a first attempt at the goal change breaks in places no
  one predicted, and fixing each break reveals more.
- `dependency-tangle`: an attempt at the goal has left many files edited in a
  state that does not build, and it is unclear which edits the goal needs.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The goal is actionable: a change that can be attempted directly | Well-formedness | State the goal as a change to the code. The source's example of a non-actionable goal is making an algorithm twice as fast, which needs analysis to find a first prerequisite to try. If no actionable form exists, return the goal to the campaign's declaration |
| The baseline is in a known working state, recorded as a revision that can be restored exactly | Preservation | Record the revision, and confirm that the named check passes on it before the first attempt. If the check fails on the baseline, errors cannot be attributed to an attempt; repair or scope the check first |
| Every attempt runs in an isolated working copy that reaches no live state, shared environment or consumer | Preservation | Name the working copy and the environment the check runs in. A solution that needs a live change, such as a firewall rule, a server or a data migration, is recorded as a prerequisite and not attempted. If attempts cannot be isolated, this procedure does not apply |
| The named check exercises the coupling classes the goal can disturb | Quality | List what the check runs, and the classes it misses: reflection, configuration-driven loading, start-up wiring and effects on external systems. Add a start-up or smoke run, or record the classes as unobserved. A clean attempt says nothing about an unobserved class |
| The check is fast relative to the attempt budget | Quality | Time the check once on the baseline. If the budget allows only a few attempts, the graph will stay mostly unexplored; a static dependency view may answer more |
| The decision owner allows attempts on the goal's units and names the probe owner | Authority | The probe owner reverts the working copy and keeps the graph. Without an owner, reverts and records have no one accountable for them |

**Contraindications and alternatives.** If the obstructing dependencies can be
listed from structure or runtime views, the probe adds nothing. Read the views
path's structure and runtime views, and select from them. If the obstruction is
a known cycle, route to a cycle-breaking move such as
[move responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md)
or [invert a dependency](entry-invert-a-dependency.md). If the couplings that
matter are runtime or configuration couplings that no available check reaches,
naive attempts will report false leaves. Build that coverage first, using the
existing-system path's characterisation instruments, or use runtime views. If
the goal cannot be stated as a change, restate it in the campaign's declaration
before any attempt. If no goal-driven change is planned, leave the design as
is.

**Near miss.** A photo-library application's build tool already reports that
its `thumbnails` and `catalogue` modules import each other. The goal is to
build `thumbnails` without `catalogue`. Attempting the move would only
re-derive, one error at a time, a cycle the build tool has already enumerated.
The distinguishing fact is that the obstruction is already enumerated, so the
"no view enumerates" qualification fails. Route to a cycle-breaking entry
directly.

**Forces.** The source's cost premise is that learning dominates editing:
"Making the changes accounts for just a fragment of the total development time".
Reverting is the step people resist ("the undo part is what people struggle with
most"). The graph shows only what the check can see. Its shape also depends on
the solutions the attempter chose, because a different solution to one error
opens a different set of further errors. (Ellnestam & Brolund 2014, ch. 1;
ES §5.1 row S3)

## Application

1. The decision owner writes the goal as an actionable change, and the probe
   owner records the baseline revision and the named check. The owner confirms
   that the check passes on the baseline and declares the attempt allocation
   under the process contract below.
2. The probe owner creates the graph file, with the goal as its root.
3. The probe owner attempts the goal naively, without analysing consequences
   first, and runs the named check.
4. If the attempt breaks, the owner marks the attempted node broken. For each
   distinct error, the owner writes an immediate solution, a change
   that would remove the error, as a prerequisite node with an edge to the node
   attempted. The observed error is recorded beside it. One solution may cover
   many errors with one cause. Where no solution suggests itself, the node is a
   placeholder that names the unsolved errors.
5. The probe owner reverts the working copy to the baseline revision. This
   applies after every attempt, whether it broke or not.
6. The probe owner takes an unattempted prerequisite and repeats from step 3,
   attempting it alone on the restored baseline. A prerequisite whose attempt
   passes the check is marked a leaf, with the revision and check it passed.
   One that breaks is handled as in step 4. A solution that repeats a node
   already on its path records a cycle between the two, and that branch stops.
7. The probe stops at the process contract's exit or cap. It returns the graph
   to the owning campaign, with the working copy at the baseline revision.

**Process contract (conditional field).** *Input:* the campaign's declared goal
in actionable form; the baseline revision; the named check, with the coupling
classes it misses; and an attempt allocation. *Output:* one plain-text graph
file, kept with the campaign's records. It holds the goal; each prerequisite
with the attempted change, the observed errors and the proposed solution; the
edges, each with the solution and error behind it; broken, leaf, placeholder,
cycle and unexplored marks; and the baseline revision, the check and its misses. The working copy is restored to the baseline
revision. *External judge:* the probe has no verdict of its own. The named
check decides one fact per attempt: whether that attempt broke under the check.
The campaign's declared judge takes both verdicts on any prerequisite the
campaign later applies. A clean attempt is not a behaviour verdict, because
passing tests are not usable alone. *Finite allocation:* the decision owner
declares a number of attempts, and a time limit per attempt, before the first
attempt. They come from the iteration's declared per-iteration spend, as
exploratory observations. The source states no allocation, so none is
inherited. Every attempt spends one, including a repeated attempt with a
changed solution. *Observable exit:* the probe is complete when no node remains
unattempted: the root and every other attempted node is marked broken or leaf,
and every other node is a placeholder or the repeat end of a recorded cycle.
Anyone can check that by reading the file. This completion is a fact about the
record and about the check observations it holds, one per attempt on the
baseline design. It is not the campaign's exit. The goal fact that ends the
campaign is judged by the campaign after it applies changes, and a complete
graph neither meets nor refutes it. *Cap consequence:* at the first exhausted
allocation, stop attempting and revert. Mark every unattempted node unexplored, and return the
partial graph. It claims no leaf for an unexplored node, and it claims nothing
about the goal's complete set of prerequisites. *Return to the owning
campaign:* the graph goes back to the selection step as the goal's blockers.
Leaves and placeholders become candidate concerns that the campaign ranks. Each
edge is an ordering conditional on its recorded solution: the observed error
shows that this solution needs that prerequisite, not that every way to the goal
does. The campaign establishes which orderings are forced for the candidate it
selects, before the existing-system path's ordering rule honours them. Each
ordering that it keeps states the observed error as its failure. The recorded
solutions are proposals, not registered challengers. Nothing counts toward N until the
campaign registers it while generating a concern's alternatives, and a recorded
solution cannot stand in for that step's materially different challenger. The
goal fact, the campaign's exit and its caps stay the campaign's. The probe
cannot extend them, and a cap it reaches does not reopen a closed boundary.

## Result

**Contracts.** The probe owner guarantees that the working copy is at the
baseline revision after every attempt and at the end. No attempt reaches a live
environment or consumer. Every attempt appears in the graph, whatever its
outcome. The graph states its baseline, its check and the classes that check
misses. The design's own contracts are unchanged.

**Preserved obligations.** Every required behaviour, because no change is
retained.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Every design obligation of the baseline | Unchanged; its current owners | The working copy's difference from the baseline revision is empty |
| Restoring the baseline after each attempt | Introduced; the probe owner, ending when the graph is returned | The same difference check after each attempt |
| Keeping attempts off live environments and consumers | Introduced; the probe owner | The environment the check ran in is named in the graph |
| A complete record of every attempt | Introduced; the probe owner | The attempt count in the graph matches the allocation spent |

No obligation is removed, moved or dropped.

**Costs and failure modes.** The attempts cost check runs and attention inside
the iteration's spend. The graph can mislead in three ways. A leaf can be clean
only because the check missed a coupling class. A branch reflects the solution
that was chosen, not the only one. And a graph drawn on a whiteboard or kept
only in a session's context is lost when the work pauses (ES §10: "Borrowable
only if kept as a file").

## Check and recovery

Check **preservation**: after the probe, the working copy's difference from the
baseline revision is empty, and no attempt ran against a live environment.
These are proposed checks, not results.

Check **improvement**: has the campaign's selection step gained blockers that
it lacked? Every recorded prerequisite should trace to an error observed in an
attempt, and every leaf should name the revision and check it passed. The
graph's unexplored count should match the cap it reached. Falsifiers include
these cases:

- a prerequisite that analysis wrote in without an attempt, presented as
  observed;
- an unexplored node presented as a leaf;
- a leaf whose recorded check was not run on the restored baseline.

A leaf that later breaks in a coupling class the graph declared as missed is
the recorded limit, not a falsifier.

**Inverse/recovery.** No inverse is owed: the probe keeps no change. If a
revert failed, restore the baseline revision before any other work. If the
check turns out to have been failing on the baseline, or to have been
misconfigured, discard the graph and rerun the probe within the remaining
allocation.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No goal-driven change is planned, or the goal's obstructions are already known |
| `alternative-to` | The views path's structure and runtime views (not a catalogue entry) | The obstructing dependencies can be listed without attempting the change |
| `alternative-to` | [Move responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md) | The obstruction is a cycle that a view already enumerates; the near miss |
| `alternative-to` | [Invert a dependency](entry-invert-a-dependency.md) | The obstruction is an already known dependency in the wrong direction |
| `composes-with` | The existing-system path's ordering rule (not a catalogue entry) | The graph's edges are orderings conditional on their recorded solutions. They enter the path only once the campaign establishes they are forced for its selected candidate, each with its observed error as the failure behind it. The ordering among independent leaves stays the path's |

The entry prescribes no replacement. A delivery is chosen for each
prerequisite the campaign applies, not for the probe.

## Evidence

**Origin.** Adapted from the Mikado method's discovery steps, stopping before
its commit and goal-met steps, which the redesign loop already owns. The
restriction to discovery, the rule to revert clean attempts too, the typed
preconditions, the near miss, the cases and the field structure are our
synthesis. They are not quotations or claims that the authors endorsed this
entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| The procedure: attempt the goal naively; errors come from "the compiler or your tests"; write immediate solutions as prerequisites; "always roll back all changes"; repeat per prerequisite "with a clean working system" | Ellnestam & Brolund 2014, ch. 1, steps 1–7 (A; read in full here; also DI-a §8.1 and ES §3.1, which read it) |
| Graph nodes are the chosen immediate solutions, so the graph depends on those choices | The same chapter, steps 4–5 (A); the dependence on choice is our inference from "Quite often, those solutions will have more underlying restrictions" |
| The check misses runtime couplings it does not exercise | ES §5.1 row S3 ("missing runtime couplings"); the chapter itself counts runtime exceptions that the tests reach (step 3) |
| The method's exit is the goal, and its steps 8–9 commit leaves | The same chapter, steps 8–9 and "The endpoint, or success criteria, of the change" (A); DI §10.1; DI §12 grades goal-met exits Low |
| Passing tests are not usable alone as a stop | DI §12 |
| The graph must be kept as a file | ES §10, walk-away table; the chapter recommends a whiteboard or paper, which the walk-away check rejects |
| Agents struggle with steps that must temporarily break code | ES §3.4: RefactorBench (Gautam et al. 2025; X, structural checks only). It supports small steps; it does not evaluate Mikado |
| The `either` answer, the qualifications and the six typed preconditions identify where the probe applies | New synthesis; no measured retrieval or application result |
| The method helps as claimed | No readable independent evaluation was found; one 2022 paper could not be accessed (ES §15). The authors' benefits section is advocacy |

**Mining provenance.** Exact material used: the publisher's free sample of
Ellnestam & Brolund, *The Mikado Method* (Manning, 2014), chapter 1, pp. 3–14,
read in full by `seed-goal-bound-discovery-k185`. The evidence register records
its address and digest. Also used: the repository surveys
`docs/research/existing-system-recomposition-a.md` §3.1, §3.4, §5.1 row S3, §10
and §15; `docs/research/design-iteration-a.md` §5.2 and §8.1; and
`docs/research/design-iteration.md` §7.4, §10.1 and §12. The synthesis
`docs/research/decomposition-synthesis-a.md` §8.2 row EK11.3 and §8.4 was used
too. Short quotations are from the chapter. The rest of the book, the authors'
2013 article beyond a summary, and the 2022 evaluation were not read.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The authors' reports of using the method remain source
evidence only.

**Admission record.** Revision 1's author and admitter was the
commissioned seed session `seed-goal-bound-discovery-k185`. Revision 2's author
and admitter is the review's integration session
`seed-goal-bound-discovery-k188`, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — for each revision, author and admitter
are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form and the process conditional row. The three limits on
process entries were tested separately. The `either` answer holds because the
probe applies before the cycle fact is known and its predicate needs none. The
near miss tests an already enumerated obstruction, which is distinct from the
contrast's check-coverage condition. The evidence register holds the record,
including which conditional fields were triggered and how each was checked.

**Revision record.** Substantive revision 2. The focused review
`seed-goal-bound-discovery-k186` found three problems in revision 1. Its exit
was unreachable, because attempted nodes that broke were never marked. It sent
every edge on as a forced ordering. And it read the graph's shape as the
routing question's cycle fact. Revision 2 marks broken nodes and states the
exit as the probe's completion, distinct from the campaign's exit. Its edges
are conditional orderings, and a recorded cycle is only a lead. Consumers
identify this text by its enclosing VCS commit or export digest.

**Agent premise.** The human-era premise is that edits are cheap next to
learning, so reverting loses little. ES grades a stronger premise for agents as
a hypothesis: reverts are nearly free, while context is lost between sessions,
so the graph must be a written artifact (ES §5.1 row S3). Documented evidence
(RefactorBench, ES §3.4) is that agents lose track in multi-file intermediate
states. A probe that reverts every attempt never leaves one standing, but
whether agents follow the revert rule is untested. Hypothesis: an agent's
unrecorded exploratory edits are the failure this entry's record and revert
discipline address.

## Examples

**Invented positive case.** A desktop drawing application's campaign goal is
"the export formats build as their own module, without the UI toolkit". The
naive move of the export classes into a new module fails to build. The export
code calls the canvas's colour conversion and reads a preferences singleton.
The owner records two prerequisites: "move colour conversion to a shared
module" and "pass export settings as a parameter". Then the owner reverts.
Attempted alone, the parameter change builds and its tests pass, so it is a
leaf. The colour-conversion move breaks the palette widget, which becomes a
third prerequisite, and the allocation runs out before it is attempted. The
campaign receives two concerns: a hidden input and a shared decision. It also
receives one conditional ordering, colour conversion before the move, and one
unexplored node. It develops alternatives
for each concern through its own steps.

**Invented contrast.** The same application's goal is "the spell checker loads
without the network module". The spell checker finds its dictionaries through
a plugin registry that a configuration file fills at start-up. The naive
attempt builds and every unit test passes, because nothing refers to the
network module in code. The probe reports a clean leaf, and the packaged
application fails when it starts. Unlike the near miss's already enumerated
cycle, this fails the check-coverage quality condition. Add a start-up run to
the check, or record configuration loading as a missed class before trusting
any leaf.
