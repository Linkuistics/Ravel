---
id: give-each-thread-a-rely-and-a-guarantee
substantive-revision: 1
title: Give each thread a rely and a guarantee (rely-guarantee for shared-state concurrency)
kind: enabling
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [rely-guarantee, rely and guarantee conditions, interference specification, per-thread proof of shared-state programs]
conditional: [checkability, transition]
---

# Give each thread a rely and a guarantee

Adapted from row D8 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK10.13. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

Several threads write shared mutable state, and a proof about one thread has to
allow for whatever the others do between any two of its steps. The move writes
that interference down. Each thread gets a **rely**, a relation on the shared
state that describes the steps its environment may take, and a **guarantee**, a
relation that describes the steps the thread itself takes. CR-B puts it as "A
rely condition describes environment steps; a guarantee constrains the
component's steps". Each thread is then proved on its own under its rely, and the
composition owes a check that every thread's guarantee is within every other
thread's rely. The interference has not gone. It has moved out of a
thread-by-thread proof obligation and into the specification, where the surveys
report it is global and hard to write. The move records a rule that already
binds the threads; it does not change who writes what.

## Selection

**Entanglement.** An invented job-queue service has a producer thread that
appends jobs to a shared list, a worker thread that takes the first pending job
and marks it done, and a compactor thread that removes done jobs. The property
to be proved is that a job runs at most once and is never lost. To prove the
worker, the proof has to consider a step of the producer or the compactor between
any two of the worker's steps, and to show that each such step keeps every
assertion the worker's proof uses. The same argument is made for the compactor
against the worker, and again for each pair when a fourth thread is added. If one
pair's argument fails, the separate proofs are redone.

### Route: joint-verification

**Choose when:** A named property of a program is to be proved thread by thread,
over mutable state that more than one thread writes; the interference each thread
has to tolerate can be written as a relation on that state, and what the thread
does to the state as another; each thread's proof can use only assertions that
the others' steps preserve; and every writer of the state is known and can be
held to the relation. Check [the preconditions](#conditions), especially the
interference condition and the auxiliary-state condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The rely and the guarantee are Jones's (1983), via CR D8 and CR-B's
design-choice row. The baseline whose obligations it replaces, the cost of
stating interference globally, the auxiliary-state limit and the thin treatment
of progress are Jones, Hayes & Colvin's, Vafeiadis & Parkinson's, Feng,
Ferreira & Shao's and Xu, de Roever & He's, via CR-A §2.1 and §2.2. The wish to
count every writer of the state is synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. Before the move it does:
each thread's proof depends on what the others may do to the shared state, and
that dependence is what the rely states. Where the threads share no mutable
state, or only one of them writes it, the proof of each is already independent
and the entry is outside the `yes` stream. CR-A cites Lamport 2002 (A) that
"Disjoint-state compositions are generally straightforward and present no
problems". It is not offered under `no`, because the sources' cases are of
threads whose interference had to be accounted for. The survey states the
obligations; placing the move under the interference fact is the synthesis's
EK10 placement, not a property the sources state.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The threads already interfere and already rely on one
another's behaviour. The move states the relation and leaves each thread's
responsibilities where they were. The composition obligation becomes named: it was
an unstated one. Nothing now under one owner is separated, so the current-unit
regroup counter-move is not owed by this entry.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: a proof or check of one thread has to consider a step of
  another between any two of its own, and the argument that one thread's step
  preserves another's assertions is repeated pair by pair (CR-A §2.2, on the
  post-hoc baseline whose obligations are "the product of the number of statements
  in the two threads").
- `joint-verification`: a defect needed one particular interleaving and could not
  be found by reading. CR-A §2.2 records that findings that needed an interleaving
  were "Not available by reading", in the corpus's own record.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| More than one thread writes the shared state, and one thread's proof has to allow for the others' steps | Well-formedness | List the writers of each shared location. If one thread writes it, use [a single writer](entry-single-writer.md); if the threads' states are disjoint, no rely is needed (Lamport 2002, A, via CR-A §2.2) |
| The interference each thread tolerates can be written as a relation on the shared state, and each thread's guarantee is within every other thread's rely | Well-formedness | Write each rely and guarantee, and check the inclusion pair by pair. CR-A §2.2 quotes Feng, Ferreira & Shao 2007: "assumptions and guarantees are usually complicated and hard to define, because they specify global invariants for all shared resources during the program execution". If a rely can only be written by describing every shared location, the move has not localised anything and the baseline row applies |
| The rely is checked against every state update of the thread, and the record says which updates that covers | Quality | Count the shared locations each rely mentions against the locations the thread touches. CR-A §2.2 quotes Vafeiadis & Parkinson 2007: "the specification of interference is global: it must be checked against every state update, even if it is 'obvious' that the update cannot interfere with anything else". Where a rely can be confined to the regions a thread touches, [specifying each procedure by its footprint](entry-specify-each-procedure-by-its-footprint.md) is the localising form, and its own limits apply |
| The assertions each thread's proof uses are preserved by the other threads' steps | Well-formedness | List the assertions the proof of each thread relies on across a step of another, and check each against the others' guarantees. CR-B's obligation for the move is to "preserve the assertions used during interference" |
| The proof needs no auxiliary or ghost state that records arbitrary information about another thread | Well-formedness | List every auxiliary variable and what it records. CR-A §2.1: both rely-guarantee and Owicki–Gries are incomplete without auxiliary variables (Xu, de Roever & He 1997, T), and "the use of auxiliary variables can lose the key property of compositionality … relying on that information means that the implementation of that process is severely constrained" (Jones, Hayes & Colvin 2015, A). State each auxiliary variable over the shared state, or the proof has moved back into the implementation |
| Progress and liveness are argued separately | Preservation | CR-A §2.3: "Progress arguments are thinly treated in rely-guarantee". Name the liveness argument or test for each property that consumers rely on, and record what the safety rely and guarantee do not establish |
| Every writer of the state meets the rely, including code that is not one of the threads named | Preservation | List each caller, callback and outside process that can write the state. CR-B: "overly restrictive relies still need deployment justification". A writer outside the list breaks the rely without breaking any thread's proof |
| The conditions cost less to state and keep than the alternatives | Quality | Estimate the size of each rely against the thread pairs and statements the post-hoc check would visit, and against a global invariant that every action maintains. No source measures the three against one another (CR-A's gap 12), so an unsupported prediction makes the saving a probe candidate |
| The owner of the shared state accepts the relies as a constraint on every current and future writer | Authority | Name who decides what a writer may do to the state, and who is told when a rely changes, since each thread's proof now rests on it |

**Contraindications and alternatives.** If the property is a single invariant, such
as mutual exclusion, prove that one invariant is maintained by every action instead.
Lamport called process-by-process design "rather silly" for that case, and CR-A's
inference is that the global-invariant method is cheaper to state and dearer to
maintain, from seL4's cost-of-change record. If the threads share no state or one
thread can own it, there is no interference to state. If the interleavings come from
concurrency the system can do without,
[take it out of the verified scope](entry-take-concurrency-out-of-the-verified-scope.md).
If the components are concurrent objects,
[choose linearizable objects](entry-choose-linearizable-objects.md). If the parties
interact by calls or messages and not through shared state,
[state what each assumes of its environment](entry-state-environment-assumptions.md).
If the property is model-checked one component at a time, and not proved thread by
thread,
[split the joint check along small, tight interfaces](entry-split-a-joint-check-along-small-tight-interfaces.md).
The theory's own advocates warn that the method's rely conditions are global and that
its completeness needs ghost state, so budget for both.

**Near miss.** An invented cache-refresh thread and a request thread both read a
configuration table, which is only ever replaced whole by a single atomic swap of a
pointer to a new table. No thread changes a table in place. It looks like the
entanglement, because two threads use one table and a refresh could happen between
two reads. But each thread reads a snapshot that no other thread changes, so no
step of one alters anything the other has read. There is no interference to state,
and the route's premise fails. Check each thread against the snapshot it reads and
argue the swap as one atomic step.

**Forces.** A per-thread proof under a stated rely does not have to consider each
statement of every other thread. The post-hoc alternative proves each thread apart
and then checks interference freedom, and its obligations are the product of the
statement counts of pairs of threads, redone if the check fails (Jones, Hayes &
Colvin 2015, A, via CR-A §2.2; VCC's authors report the same quadratic growth,
Cohen et al. 2009, R). The price is that the rely is a global statement, that a
complete proof needs auxiliary state that can defeat the point of decomposing,
and that progress is thinly treated. Combinations with separation logic localise
interference to shared regions, and each new logic "accumulates increasingly
baroque and bespoke proof rules" (Jung et al. 2018, T, via CR-A §2.2). The evidence
is theory, with an advocates' account. CR-A reports no measured comparison of
proof effort for rely-guarantee, Owicki–Gries and global-invariant proofs, and CR
grades the row Moderate.

## Application

1. The designer names the property and the shared state, and lists every writer of
   that state, including writers outside the threads being proved.
2. For each thread, the designer writes a rely, the steps of its environment it
   must tolerate, and a guarantee, the steps it takes, as relations over the shared
   state.
3. The designer checks that each thread's guarantee is within every other thread's
   rely, and lists the assertions each proof uses across another thread's step,
   checking each is preserved.
4. Each thread is proved against its guarantee under its rely. Any auxiliary
   variable is stated over the shared state and listed.
5. Liveness and progress are argued separately for each property consumers rely on.
6. The record names the observation that would end the arrangement: a rely that
   can only be written by describing every shared location, an auxiliary variable
   that records another thread's history, or a writer outside the list.

**Transition (conditional field).** The threads already run against shared state
that consumers depend on. Write the relies and guarantees as documented conditions
beside the code, and add a monitor that reports any observed write outside its
thread's guarantee, before anything enforces them. The documented conditions with
the reporting monitor, and per-thread proofs for the threads whose relies have been
discharged while the rest are still proved together, are supported stopping states.
A thread or writer that violates a rely stops the move for that rely, and the rely
is corrected, or the writer is changed, which is a decision for the state's owner.

**Verification benefit (conditional field).** The property is the one named for the
threads, and the boundary is each thread's rely and guarantee over the shared state.
The proxy for joint extent is the interference a proof has to hold together:
before, each thread's assertions checked against every step of every other thread,
with obligations that are the product of the pairs' statement counts and restart on
failure; after, one proof per thread under its rely, and one check that guarantees
are within relies. The claimed benefit is a per-thread proof, and no source
measures it against the alternatives. The composition obligations that remain are
the relies themselves, which are global and are checked against every state update,
the assertions' preservation, the auxiliary state a complete proof needs, the
writers outside the list, and progress. The interference left after the move is the
measure, not the number of threads.

## Result

**Contracts.** Each thread states a rely and a guarantee over the shared state.
Every guarantee is within every other thread's rely, and every writer of the state
is listed and held to the relies. The assertions each proof uses are named and
preserved. Auxiliary state is stated over the shared state. Progress is argued
separately.

**Preserved obligations.** Preserve each thread's behaviour and every property that
consumers rely on.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| The named property holds of the threads together | Retained, argued from the per-thread proofs and the inclusion of guarantees in relies | The assembled argument |
| Each thread meets its guarantee under its rely | Moved to the per-thread proof | The thread's proof |
| Each thread's guarantee is within every other thread's rely | Introduced, and now a named composition obligation | The pairwise inclusion check |
| The assertions a proof uses across another thread's step are preserved | Introduced | The list of assertions checked against each guarantee |
| Every writer of the state meets the rely | Introduced for each writer outside the threads | The list of writers, and a monitor of observed writes |
| Auxiliary state the proof needs | Introduced, stated over the shared state | The list of variables and what each records |
| Progress and liveness | Not carried by the rely and the guarantee; retained as a separate argument | A named liveness argument or test |

**Costs and failure modes.** The relies are global, and a rely that has to describe
every shared location has localised nothing. A complete proof needs auxiliary state,
and state that records arbitrary information about a thread constrains the
implementation and can defeat compositionality. Progress is thinly treated, so a
proof under the rely may show safety while the threads make no headway. A writer that
is not on the list breaks the rely without breaking any thread's proof. A rely that
is too restrictive needs justifying against what the deployment permits. Where no
source measures the effort against a global invariant or the post-hoc check, the
saving is a prediction.

## Check and recovery

Check **preservation** by running each thread's existing tests and a monitor that
reports any observed write outside its thread's guarantee, before and after the
conditions are stated, and by checking each writer against the list. These are
proposed checks, not results.

Check **improvement** by counting the pair-by-pair arguments that the proof still
makes, by comparing the size of each rely with the shared state it mentions, and by
comparing the cost of the stated conditions with the post-hoc check and a global
invariant on one property. Falsifiers include a rely that mentions every shared
location, an auxiliary variable that records another thread's history, an assertion
that another thread's step does not preserve, a writer outside the list, and a
property whose safety proof holds while the threads cannot make progress.

**Inverse/recovery.** Before enforcement, withdrawing the stated conditions changes
no behaviour, and the joint proof of the threads is the reference. After a monitor
or a review enforces them, weakening a rely only widens what the environment may do
and is safe when the guarantee still holds. Strengthening one is a requirement
change for every writer.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The threads share no state, or one owns it, or each proof already makes a small, stable argument about the others |
| `alternative-to` | Prove one global invariant that every action maintains (unlinked) | The property is a single invariant, such as mutual exclusion, and each action's maintenance of it is cheap to check; CR-A's inference is that it is cheaper to state and dearer to maintain |
| `alternative-to` | [Single writer](entry-single-writer.md) | One thread can be given the write path, so no rely is needed |
| `alternative-to` | [Take concurrency out of the verified scope](entry-take-concurrency-out-of-the-verified-scope.md) | The interleavings come from concurrency that the system can do without |
| `alternative-to` | [Choose linearizable objects](entry-choose-linearizable-objects.md) | The parties are concurrent objects, and the locality theorem gives separate proofs with no rely to write |
| `alternative-to` | [State what a component assumes of its environment](entry-state-environment-assumptions.md) | The interaction is an exchange of calls or messages, not interference over shared state |
| `alternative-to` | [Split a joint check along small, tight interfaces](entry-split-a-joint-check-along-small-tight-interfaces.md) | The property is model-checked component by component, and not proved thread by thread |
| `composes-with` | [Specify each procedure by its footprint](entry-specify-each-procedure-by-its-footprint.md) | A rely can be confined to the regions a thread touches when its specifications carry footprints; the survey reports that such hybrids need increasingly bespoke rules |
| `inverse-of` | Prove the threads jointly, with the post-hoc interference-freedom check (unlinked) | The relies can only be written globally, or the proof needs auxiliary state that constrains the implementation |

## Evidence

**Origin.** Adapted from CR's D8 design choice, carried as the synthesis's row
EK10.13 under joint verification scope. The routing predicate, the writer-listing and
monitor conditions, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed this
entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A rely condition describes environment steps and a guarantee constrains the component's steps; the composition must show the others meet the rely and preserve the assertions used during interference, and handle progress separately | CR-B's design-choice row, citing Jones 1983 (T); CR-A §1.6 cites Jones 1983 and Xu, de Roever & He 1997 (both T, read partial) for conditions "describing the interference a component tolerates and inflicts", which are CR-A's words in a list and not a quotation of either paper. Both surveys reach Jones 1983, so this is one source read twice, and CR's own confidence label for D8 is Moderate |
| The post-hoc baseline proves each thread separately and then checks interference freedom, with obligations that are "the product of the number of statements in the two threads", and "if this post-facto interference freedom … property does not hold, the separate developments must be repeated" | CR-A §2.2, quoting Jones, Hayes & Colvin 2015 (A, read partial). It is an advocates' account of the alternative, and Jones is an author of both it and Jones 1983 (CR-A's bibliography), so it is not counted as corroboration of the method. VCC's authors note the same quadratic growth (Cohen et al. 2009, R, read partial) |
| The specification of interference is "global": it "must be checked against every state update" | CR-A §2.2, Vafeiadis & Parkinson 2007 (T, read partial), a paper that combines rely-guarantee with separation logic |
| The assumptions and guarantees are "usually complicated and hard to define" | CR-A §2.2, Feng, Ferreira & Shao 2007 (T, read partial). CR does not say how these sources relate to one another |
| Rely-guarantee and Owicki–Gries are incomplete without auxiliary variables, and using them "can lose the key property of compositionality" | CR-A §2.1, Xu, de Roever & He 1997 (T, read partial) and Jones, Hayes & Colvin 2015 (A) |
| Progress arguments are thinly treated in rely-guarantee | CR-A §2.3, Jones, Hayes & Colvin 2015. One source |
| Overly restrictive relies still need deployment justification; agents may draft the conditions cheaply | CR §10.2's D8 row, agent-premise column, citing CR-B. A hypothesis for the trials |
| The global-invariant method is cheaper to state and dearer to maintain | CR-A §12 item 4, its own inference, resting on seL4's cost-of-change record and on Lamport's remark; it is cited here as the baseline's limit and not as a finding |
| No measured comparison of proof effort for rely-guarantee, Owicki–Gries and global-invariant proofs exists | CR-A's list of gaps, item 12. It is why the saving is a prediction |
| The routing answer, the writer and monitor conditions, the job-queue and cache-refresh cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.2 row D8;
`docs/research/compositional-reasoning-a.md` §1.6, §2.1, §2.2 and §2.3, its list of open
questions (item 4) and gaps (item 12), and the D8 row of its design-choice table;
and `docs/research/compositional-reasoning-b.md`'s design-choice row on permitted
concurrent interference. Access here is survey-mediated, with no fresh read of Jones
1983 or of the follow-on papers. No primary text is quoted beyond the surveys' short
quotations.

**Kind.** CR's source classification is re-conception. This entry classifies the
actual transformation as `enabling`: it records interference that already binds the
threads, so that per-thread proof can rely on it, and it moves no responsibility
(catalogue spec, Move kinds), as `state-environment-assumptions` does for calls and
messages.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because no
actual application of this entry has been recorded. Known uses of this exact entry:
none. The source papers are theory, and CR-A reports no case of the method on a
system.

**Admission record.** Author: the commissioned seed session
`seed-interface-specification-styles-k172`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. The `joint-verification` route answers `yes` because each
thread's proof depends on interference that the move states, and the cache-refresh
near miss tests that premise (interference). The contrast in the examples tests the
auxiliary-state condition (well-formedness), a different fact. The Boundary effect is
none, so no regroup is owed. No `requirement` field is declared: the relies constrain
future writers of the state, and the transition says that a violating writer is the
state owner's decision and that strengthening a rely is a requirement change. The
evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.

**Agent premise.** CR D8's agent-premise column reads "Agents may draft conditions
cheaply; overly restrictive relies still need deployment justification". An agent
may draft relies and guarantees cheaply, and the survey gives no cost of checking
them. It does not change whether the relies are global, whether a complete proof
needs ghost state, or whether a writer outside the list exists. All are hypotheses
for the trials.

## Examples

**Invented positive case.** In the job-queue service, the worker's rely is: other
threads only append jobs at the tail, and only remove jobs already marked done. Its
guarantee is: it marks a job done only after running it, and never removes a job.
The compactor's rely is that other threads mark jobs done and append, and its
guarantee is that it removes only done jobs. The producer's guarantee is that it only
appends. Each guarantee is checked against each rely, and the worker's proof, that a
job runs at most once, uses only the assertion "a pending job at the head stays
pending until the worker marks it", which the other threads' guarantees preserve. A
monitor confirms that no thread, and no maintenance script found on the writer list,
removes a pending job. Progress, that the worker eventually takes each appended job,
is argued separately from the scheduler's fairness. The record names the end of the
arrangement: a fourth thread whose rely can only be written by describing the whole
list.

**Invented contrast.** In the same service, a designer proves that no job is lost by
adding a ghost list of every job each worker has ever taken, so that the compactor's
proof can say what the workers did. Unlike the near miss, the threads do interfere.
The auxiliary-state condition fails instead (well-formedness): the ghost list records
arbitrary information about another thread, so the compactor's proof now depends on
how the workers are implemented, and the per-thread proofs no longer compose. State
the fact the compactor needs as a relation over the shared list, such as "a job is
marked done before it is removed", and keep the ghost list out of the compactor's
proof.
