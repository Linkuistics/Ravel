---
id: specify-each-procedure-by-its-footprint
substantive-revision: 1
title: Specify each procedure by its footprint (the frame rule; analyse procedures independently)
kind: enabling
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [frame rule, footprint specification, local reasoning, separation logic specification, small specification]
conditional: [checkability, transition]
---

# Specify each procedure by its footprint

Adapted from row D32 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK10.12. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

A procedure that changes shared, mutable data is specified by the **footprint**
it touches, the cells it reads and writes, and by nothing else. A **frame rule**
then lets a caller carry through a call every fact about state that lies outside
that footprint, as long as the caller's state and the footprint are disjoint. The
procedure's specification stays small, and a procedure can be analysed without its
callers. The obligation is not removed. It moves to the disjointness of each call,
to the side conditions on what a procedure may modify, to the transfer of cells
from one owner to another, and to a predicate for every structure that two
footprints both reach. CR-A's heading for the family of solutions to this problem
is "Each solution to the frame problem moves the obligation rather than removing it".

The move records what a procedure touches. It does not change who owns the state,
and it is distinct from making the state exclusive, which changes the design so that
a type checker can discharge the same obligation (see [Relations](#relations)).

## Selection

**Entanglement.** An invented playlist service keeps tracks in a linked list and
keeps a second list of bookmarks whose entries point into the same tracks. A
procedure `reorder` sorts the track list. To be useful to a caller that also holds
bookmarks, its specification has to say that the bookmarks are unchanged, and the
caller's scope contains variables that `reorder`'s scope cannot see. So each caller's
proof re-derives, from the body of `reorder`, that the bookmarks survive, and each
new procedure that touches either list repeats the argument for the other. CR-A
quotes Leino: in a modular setting "it is not possible to explicitly list all
unchanged variables".

### Route: joint-verification

**Choose when:** A named property of a procedure, or of its callers, is checked
over mutable state that other references can reach; the procedure's effect can be
confined to a footprint that its specification can name; at each call the caller's
other state can be shown disjoint from the footprint, or a cell is handed over by a
stated transfer; and any structure that two footprints share can be described by a
predicate written for it. Check [the preconditions](#conditions), especially the
disjointness condition and the shared-structure condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The frame rule and the small specification it permits are O'Hearn,
Reynolds & Yang's (2001), Reynolds's (2002) and O'Hearn's (2019); the limit for
shared structures and the incompleteness of the logic are Reynolds's and Jung et
al.'s, via CR D32, CR §4.10 and CR-A §1.2. The requirement that the code be
checked to stay within its footprint, and the counting conditions, are synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. Before the move it does: a
procedure's proof depends on whether some other reference can reach the state the
procedure changes, and the frame is how a specification answers that without listing
the other references. Where nothing outside the procedure can reach what it touches,
there is no such interference, the frame is empty, and the entry is outside the `yes`
stream. It is not offered under `no`, because the sources' cases are of state that
other code could reach. The survey states the frame's obligations; placing the move
under the interference fact is the synthesis's EK10 placement, not a property the
sources state.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The procedures already touch the state they touch and the
holders already hold their references. The move states each footprint in the
specification and leaves ownership where it was. Nothing now under one owner is
separated, so the current-unit regroup counter-move is not owed by this entry.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: each caller's proof has to show that a callee leaves some
  state alone, by reading the callee's body or by a list of unchanged variables, and
  the argument recurs, with small variations, at every call site (CR-A §1.2, on the
  frame problem).
- `joint-verification`: a specification has to mention state that its procedure does
  not touch only because some caller might hold a reference to it, and the
  specification grows with each new caller (CR-A §1.2, on restating frames in every
  superclass, which "would quickly grow to be an unacceptably tedious chore").

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each procedure's footprint can be named in its specification, including state reached through hidden members | Well-formedness | List the cells each procedure reads and writes. A list of what is left unchanged cannot be written in a modular setting; the footprint is stated positively. Where the footprint reaches hidden state, an abstraction has to describe it: CR-A quotes Müller that "abstraction techniques have to be used to specify frame properties" |
| At each call the caller's other state is disjoint from the footprint, the modification side conditions hold, and each transfer of a cell ends the giver's use of it | Well-formedness | For each call site, name the caller's state, show its disjointness from the footprint, and name each cell handed over. CR D32's row names these three obligations. CR's agent-premise cell reads "Ownership is a semantic obligation, not a naming convention", and CR-B adds that "Splitting files or assigning nominal owners does not make the underlying heap disjoint" |
| Every structure that two footprints reach has a predicate written for it, or is left unframed and listed | Well-formedness | Find each shared structure, such as a directed acyclic graph. CR-B: Reynolds's treatment of shared graphs "needs reasoning beyond a simple recursively disjoint tree predicate". CR §4.10 grades the limit High. A structure with no predicate stays under explicit specifications, and the move claims nothing for it |
| The code of each procedure is checked to stay within its stated footprint | Preservation | Prove it, check it with a tool, or test it by observing writes. CR-A on dynamic frames: they "make the frame a specified value, and every method then owes an obligation about it". A footprint the code exceeds makes every caller's frame unsound |
| The footprint is stated at the level callers need, and is not copied from the current implementation | Quality | CR-A reports that frames stated by hand are "tedious and error-prone, and must be repeated whenever the software evolves" (Rivera & Meyer 2019, M), and that inferring them from the code ties the frame to the current implementation, which abstract frames were meant to avoid; the second is CR-A's own inference. A footprint that changes on every edit to the body repays its callers' proofs each time |
| The logic, its tool and someone able to extend its proof rules are available | Quality | Name the tool and the person. CR-A quotes Reynolds that the logic is "not only theoretically incomplete, but pragmatically incomplete: As it is applied in new ways, there will be a need for new kinds of inference". CR-A's gaps record no controlled comparison of framing disciplines and no cost data for ownership types in real code, so an unsupported prediction makes the saving a probe candidate |
| The owner of each procedure accepts its footprint as a published promise | Authority | Callers' proofs rely on what a procedure leaves alone. Widening a footprint is a change that invalidates those proofs, and the owner decides it |

**Contraindications and alternatives.** If the state is a tree under one owner, is not
aliased, and the language or tool supplies ownership or linear types, the type
checker can discharge the same framing and
[making ownership exclusive](entry-make-ownership-exclusive.md) also changes the
design so that it does; that entry's own limit for shared graphs sends the
shared part back to an explicit specification, which is this entry. If the state can
be confined to a library that the logic reaches only through contracts,
[keep it in a verified library](entry-keep-state-and-iteration-in-a-verified-library.md).
If each call stands alone and nothing aliased is reachable,
[a precondition and a postcondition](entry-state-pre-and-postconditions.md) are
enough. If the interference is between threads,
[give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md).
If a shared structure has no predicate that can be written and the code cannot be
restructured, the frame does not reach it: CR-A records that where state is shared,
every framing technique returns the obligation to the specification writer in some
form, which is its inference.

**Near miss.** An invented `format_receipt` builds a text from an order that no other
code changes. It looks like the entanglement, because it is a procedure over data
that a caller also holds, and a footprint could be written for it. But nothing the
procedure reads or writes can be reached by another reference that changes it, so the
footprint would be empty and no caller has anything to carry through. There is no
interference to frame, and the route's premise fails. State a precondition and a
postcondition.

**Forces.** With the frame rule, a specification can "concentrate on only the cells
in the program's footprint" (O'Hearn, Reynolds & Yang 2001, T), and without it a
simple recursive procedure "could not be verified … unless we were to complicate the
initial specification by including some representation of frame axioms" (O'Hearn
2019, R). The price is the disjointness of each call, the modification side
conditions, the transfers and a predicate for each shared structure, in a logic that
one of its authors calls pragmatically incomplete. Combinations of the logic with
interference reasoning accumulate rules, which Jung et al. describe as "increasingly
baroque and bespoke" (via CR-A §2.2). The evidence is theory read by both surveys,
one practitioner article, and the DAG limit that both surveys reach through different
sources. CR grades the row Moderate and the limit High.

## Application

1. The designer names the property and the mutable state that other references can
   reach, and lists each procedure that touches it.
2. For each procedure, the designer states the footprint in its specification, as
   the cells it reads and writes, described through an abstraction where they are
   hidden.
3. At each call, the designer shows that the caller's other state is disjoint from the
   footprint, checks the modification side conditions and names each transfer.
4. Each procedure is proved against its footprint, or checked by a tool or a test that
   it stays within it.
5. Each shared structure is given a predicate, or is left unframed and listed as
   outside the move.
6. The record names the observation that would end the arrangement: a shared
   structure that no predicate describes, a footprint that keeps changing with the
   body, or a call whose disjointness cannot be shown.

**Transition (conditional field).** The procedures already have callers, and some
callers' code relies on what a procedure leaves alone without saying so. State each
footprint as documentation beside the code, and add a check, by test or by
instrumentation, that reports any write outside it, before any proof depends on the
footprint. The documented footprints with the reporting check, and proofs for the
callers whose disjointness has been shown while the others still read the bodies, are
supported stopping states. A procedure found to write outside the footprint its
callers assume stops the move for that footprint, and either the code is corrected or
the footprint is widened, which is a change to a published specification and the
owner's decision.

**Verification benefit (conditional field).** The property is the one named for the
procedure or its callers, and the boundary is the procedure's stated footprint. The
proxy for joint extent is the state a proof has to mention: before, everything a
callee leaves unchanged that some caller needs, established from the callee's body or
listed in its specification; after, the cells the procedure touches, and the
disjointness of each call. The claimed benefit is per-procedure analysis without the
callers and specifications that do not grow with them, and it rests on the sources'
reports, with no comparison of framing disciplines on one program. The composition
obligations that remain are the disjointness at each call, the modification side
conditions, the transfers, the predicates for shared structures, the code's staying
within the footprint, and the incompleteness of the logic. The state a proof still has
to mention, not the number of footprints, is the measure.

## Result

**Contracts.** Each procedure has a specification over its footprint. Each call has a
recorded disjointness argument and lists its transfers. Each shared structure has a
predicate, or is listed as unframed. Each procedure's code is checked to stay within
its footprint. Widening a footprint is a published change.

**Preserved obligations.** Preserve each procedure's behaviour on the state it touches
and every property that callers rely on.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| The procedure's behaviour on its footprint | Retained, stated over the footprint only | The procedure's proof or check |
| What the procedure leaves unchanged | Moved from each specification's list, or from each caller's reading of the body, to the frame rule and the call's disjointness | The per-call disjointness argument |
| Disjointness of the caller's state from the footprint at each call | Introduced at each call site | The recorded argument per call |
| Modification side conditions | Introduced | The list of what each procedure may modify, checked against its code |
| Transfer of cells between owners | Introduced: the giver stops using a cell it hands over | The list of transfers and a check that the giver does not use them afterwards |
| Shared structures | Retained under their own predicates, or left unframed and listed | The predicates, and the list of what is outside the move |
| The code stays within its footprint | Introduced for each procedure | A proof, a tool result or a test of observed writes |
| Callers' behaviour | Retained | The callers' existing tests, before and after |

**Costs and failure modes.** A shared structure needs a predicate beyond the tree case,
and where none can be written the frame does not cover it. The logic is pragmatically
incomplete, so a new use may need a new kind of inference. Frames inferred from code
tie the footprint to the current implementation. Nominal ownership that the heap does
not honour makes every frame unsound. Where state is shared, the obligation returns to
the specification writer, and no source reports the effort or compares it with
another framing discipline.

## Check and recovery

Check **preservation** by running the callers' and the procedures' existing tests, and
a check that reports any observed write outside a procedure's stated footprint, before
and after the footprints are stated. These are proposed checks, not results.

Check **improvement** by counting the caller proofs that still restate what a callee
leaves alone, by comparing the size of each specification with the state it touches,
and by comparing the effort of stating the footprints and predicates with the effort
of the arguments they replace, on one property. Falsifiers include a call whose
disjointness cannot be shown, a shared structure whose predicate keeps growing, a
footprint that widens to the whole heap, a footprint that changes on every edit, and a
write observed outside a stated footprint.

**Inverse/recovery.** Before any proof depends on a footprint, withdrawing it changes
no behaviour, and callers return to reading bodies or to lists of unchanged state.
After callers' proofs rely on it, widening a footprint invalidates each of them, and
narrowing it only frees the callers, so it is safe when the procedure's code stays
within it.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | Nothing outside the procedure can reach the state it touches, or callers' arguments about what it leaves alone are few and stable |
| `alternative-to` | [Make ownership exclusive](entry-make-ownership-exclusive.md) | The state is a tree under one owner and the language or tool supplies ownership or linear types, so a type checker discharges the framing and the design changes to make it so; the two compose on the parts each covers, and this entry covers the shared part |
| `alternative-to` | [Keep state and iteration in a verified library](entry-keep-state-and-iteration-in-a-verified-library.md) | The state can be confined behind contracts proved once, so that the logic never reaches it and needs no footprint |
| `alternative-to` | [State each operation's precondition and postcondition](entry-state-pre-and-postconditions.md) | Each call stands alone and nothing aliased is reachable |
| `alternative-to` | Other framing techniques: dynamic frames, universes and default-modifies ownership (unlinked) | The tool or language in use supplies one of these instead of a separation logic; each has its own evidence, and CR-A read the dynamic-frames primaries only through secondary accounts or abstracts, so none is claimed here |
| `composes-with` | [Give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md) | A rely can be confined to the regions a thread touches when its specifications carry footprints; the survey reports that such combinations need increasingly bespoke rules |
| `inverse-of` | Withdraw the stated footprints (unlinked) | Before callers' proofs rely on them, the footprints prove to be unstable or the shared structures cannot be described |

## Evidence

**Origin.** Adapted from CR's D32 design choice, carried as the synthesis's row EK10.12
under joint verification scope. The routing predicate, the within-footprint and
call-site conditions, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed this
entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| In a modular setting it is "not possible to explicitly list all unchanged variables", because the caller's scope can include variables the callee's scope cannot see | CR-A §1.2, quoting Leino 1998 (A, read full) |
| "modular verification of frame properties requires one to control both static and dynamic aliasing"; abstraction is needed to specify frame properties | CR-A §1.2, Müller 2002 (T, read full) |
| The frame rule lets a specification "concentrate on only the cells in the program's footprint"; without it a simple recursive procedure "could not be verified … unless we were to complicate the initial specification by including some representation of frame axioms" | CR-A §1.2, O'Hearn, Reynolds & Yang 2001 (T, read full) and O'Hearn 2019 (R, read full, an accepted manuscript). O'Hearn is an author of both, so the two are not counted as independent of one another |
| Separation logic is "not only theoretically incomplete, but pragmatically incomplete: As it is applied in new ways, there will be a need for new kinds of inference" | CR-A §1.2, Reynolds 2002 (T, read full). Both surveys read Reynolds 2002 (CR §4.10), so it is one source |
| Shared structures need further predicates, and shared directed acyclic graphs need "reasoning beyond a simple recursively disjoint tree predicate"; "Splitting files or assigning nominal owners does not make the underlying heap disjoint" | CR-B's design-choice row and its paragraph after it, on Reynolds's shared-structure treatment. CR §4.10 grades the limit High: CR-A reaches it independently through linear types being "less suited to DAGs" and Jung et al. 2018 |
| Combinations of separation logic with interference reasoning localise interference to shared regions, but each new logic "accumulates increasingly baroque and bespoke proof rules" | CR-A §2.2, Jung et al. 2018 (T, read partial). One source |
| Each solution to the frame problem moves the obligation rather than removing it: ownership, universes, dynamic frames, separation logic, ownership types and frame inference; dynamic frames "make the frame a specified value, and every method then owes an obligation about it" | CR-A §1.2, its inference from the sources it lists. Kassios 2006 and Smans et al. were read through secondary accounts (CR-A's gap 14) |
| Frames stated by hand are "tedious and error-prone, and must be repeated whenever the software evolves"; inferring them from the code ties the frame to the current implementation | CR-A §1.2, Rivera & Meyer 2019 (M, read full) for the first, and CR-A's own inference for the second |
| No controlled experiment compares framing or ownership disciplines on the same programs, and there are no adoption or cost data for ownership types in real codebases | CR-A's list of gaps, item 13. It is why the saving is a prediction |
| Ownership "is a semantic obligation, not a naming convention" | CR §10.1's D32 row, agent-premise column, quoting CR-B. A statement about what discharge requires, and a hypothesis about agents |
| The routing answer, the within-footprint and call-site conditions, the playlist and receipt cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.1 row D32 and §4.10;
`docs/research/compositional-reasoning-a.md` §1.2, §2.2 and the list of gaps (items 13
and 14); and `docs/research/compositional-reasoning-b.md`'s design-choice row on
footprints and the paragraph after it on shared structures. The D32 row's "Infer"
reference, the words "procedures could be visited independently" and the phrase
"inferred specifications prove weaker properties" appear only in CR-A's design-choice
row, are located nowhere in either survey's text, and are not used. Access here is
survey-mediated, with no fresh read of O'Hearn, Reynolds & Yang, Reynolds, O'Hearn or
Jung et al. No primary text is quoted beyond the surveys' short quotations.

**Kind.** CR's source classification is `M`, and the synthesis's is re-conception.
This entry classifies the actual transformation as `enabling`: it records what each
procedure already touches, so that per-procedure analysis and later moves can rely on
it, and it moves no responsibility (catalogue spec, Move kinds). Making the state
exclusive is a separate entry, which changes the design.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because no
actual application of this entry has been recorded. Known uses of this exact entry:
none. The sources are theory and one practitioner article, and remain source evidence
only.

**Admission record.** Author: the commissioned seed session
`seed-interface-specification-styles-k172`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. The `joint-verification` route answers `yes` because the
procedure's proof depends on whether other references reach the state it changes, and
the receipt near miss tests that premise (interference). The contrast in the examples
tests the shared-structure condition (well-formedness), a different fact. The Boundary
effect is none, so no regroup is owed. It is admitted apart from
`make-ownership-exclusive` because that entry changes the design so that a type
checker discharges the frame, and this one changes only the specification and reaches
the shared structures that entry sends back to an explicit specification. No
`requirement` field is declared: a footprint is a specification promise inside the
system, and the transition says that widening one is the owner's decision. The
evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.

**Agent premise.** CR D32's agent-premise column reads "Ownership is a semantic
obligation, not a naming convention" (quoting CR-B), and CR-B adds that smaller
relevant context could help agents. An agent may draft footprints and predicates
cheaply, and CR-B says it could help find a shared predicate, though not that it would
remove the obligation. It does not change whether disjointness holds, whether a shared
structure needs a predicate, or whether the logic is complete. All are hypotheses for
the trials.

## Examples

**Invented positive case.** In the playlist service, `reorder` is specified by the
cells of the track list it rearranges: given a list of tracks, it returns them sorted,
and it touches nothing else. A caller that also holds the bookmark list carries the
bookmarks through the call by the frame rule, after showing that the bookmark cells
are disjoint from the track cells, which they are, since the bookmarks hold only
identifiers. The specification of `reorder` no longer mentions bookmarks, and a new
procedure that touches only bookmarks needs no change to it. A test that records
writes confirms that `reorder` writes only track cells. The record names the end of
the arrangement: a procedure whose footprint has to include the whole track store.

**Invented contrast.** In the same service, a `merge_playlists` procedure takes two
playlists that share tracks by pointer, so the tracks form a graph and not two trees.
Unlike the near miss, the state is reachable by other references. The
shared-structure condition fails instead (well-formedness): the footprint of the first
playlist and that of the second overlap, so "the two are disjoint" is false at the
call, and a specification that assumes it cannot be satisfied. Give the shared tracks
a predicate that says what is shared and who may change it, or keep them under an
explicit specification outside the move. Naming one playlist the owner of the shared
tracks does not make the heap disjoint.
