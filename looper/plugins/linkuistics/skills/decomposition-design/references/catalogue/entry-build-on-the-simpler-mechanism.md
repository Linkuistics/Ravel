---
id: build-on-the-simpler-mechanism
substantive-revision: 1
title: Build the more powerful mechanism on the simpler one (unfuse two functions)
kind: re-conception
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [unfuse two functions, provide the simple mechanism]
conditional: [transition, checkability]
---

# Build the more powerful mechanism on the simpler one

Adapted from row C4 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK1.4. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

One component provides two functions fused together, so that nobody can use
the simpler one without also taking the more powerful one. The move provides
the simpler mechanism on its own, and builds the more powerful mechanism on
top of it, using only the simpler one's interface. Parnas's examples, via the
survey, are synchronisation fused with message passing, and type checking
fused into the call mechanism (Parnas 1979, via DM-A).

## Selection

**Entanglement.** Every user of a component takes all of the decisions built
into its most powerful function, including users that need only a simpler
part of it. An HTTP client retries every request with backoff, so a caller
that must send a non-idempotent request exactly once cannot. A queue delivers
every message with persistence, so a caller that wants a fast in-memory
handoff pays for storage it never uses. Changing the powerful function's
policy changes behaviour for users that never asked for it, and the simpler
function cannot be checked, reused or replaced without the other.

### Route: shared-decision

**Choose when:** One component provides two functions fused together; one of
them, the more powerful, can be built using only an interface to the other,
the simpler; some users need the simpler function without the decisions the
more powerful one adds; and the fusion is not what makes the component meet a
stated performance bound. Check [the preconditions](#conditions), especially
the buildable-on-the-interface condition and the performance condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move and its examples are Parnas's via DM C4; the performance
contraindication is the survey's failure column; the users-who-need-less
condition is synthesis.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. Unfusing changes which decisions a user of
the simpler function must share; it neither creates nor removes a runtime
owner that parties consult, so the move applies whatever the answer. The tag
follows the synthesis's placement of C4 under EK1: through the fusion, every
user shares the powerful function's decisions.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Two functions held by one component, under one
owner, become two levels, so the current-unit regroup alternative is owed.
Its natural nomination keeps the fused component and gives the users that
need less a narrower way to ask for it, such as an option that switches the
powerful part off, and compares that with the levels.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: callers work around a component's built-in behaviour,
  such as a retry, a lock, a check or persistence, because they need its
  underlying function without that behaviour.
- `shared-decision`: a change to one function's policy, such as a retry limit
  or a validation rule, changes behaviour for callers that only use the other
  function.
- `shared-decision`: a second component reimplements the simpler function
  because the only available version comes fused with the more powerful one.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The two functions can be named, with the operations each provides | Well-formedness | List the component's operations and say which function each belongs to. If every operation mixes both, name the simpler function's operations first |
| The more powerful function can be built using only the simpler one's interface | Well-formedness | Sketch the powerful function over the simpler interface. If it needs the simpler one's internal state, either publish that state in the simpler interface as a deliberate contract, or this move does not apply |
| Some users need the simpler function without the powerful one's decisions | Quality | Name those users or the stated scenario. If every user needs the powerful function, the level is a subset nobody uses; see the contrast |
| The fusion does not carry a stated performance bound | Quality | Measure or bound the cost of the extra level on the powerful path. A fusion that exists because a single pass meets the bound is the source's stated failure case (DM C4) |
| Users of the powerful function see the same behaviour after the split | Preservation | Compare the powerful function's outputs, errors and timing-visible behaviour before and after on the same inputs |
| The owners of both levels are named, and the component's owner authorises the split | Authority | Published consumers keep the fused interface until they move; see the transition below |

**Contraindications and alternatives.** If the fusion is performance-critical,
keep it, or keep a fused fast path beside the levels and state that it must
agree with them (DM C4). If the powerful function needs the simpler one's
internals, first decide whether that internal state is a decision to publish;
if clients depend on how the simpler mechanism works, [open the
implementation](entry-open-the-implementation.md) instead. If the upper part
is not a second mechanism but a choice among the simpler mechanism's
capabilities that users want to replace, [separate policy from
mechanism](entry-separate-policy-from-mechanism.md). If the two parts need
each other, the problem is a loop rather than a fusion; [slice into
levels](entry-slice-into-levels.md).

**Near miss.** A database driver fuses connection pooling with query
execution, and a designer proposes a simple single-connection driver with
pooling built on top. But the pool can only hand a connection back out safely
if it knows whether a transaction is still open on it, and that is internal
to the connection. The pool cannot be built on the simpler interface as it
stands. The distinguishing fact is the buildable-on-the-interface condition.
Either add "transaction open" to the connection's published interface, as a
deliberate contract, and then build the pool on it, or keep the two fused.

**Forces.** The simpler mechanism becomes usable, checkable and replaceable
on its own, and its users stop sharing the powerful function's decisions.
There is an extra level, the powerful path may be slower, and the simpler
interface must now be kept stable for the level above it. (DM C4)

## Application

1. The designer names the two functions and lists which operations belong to
   each.
2. The designer writes the simpler function's interface, containing only what
   its own users need and what the powerful function needs from it.
3. The designer sketches the powerful function over that interface alone, and
   stops if it needs anything the interface does not offer.
4. Build the simpler level, then rebuild the powerful function over it, one
   operation at a time, comparing behaviour on the powerful path.
5. Move the users that need less onto the simpler level.

**Transition (conditional field).** For an existing system, the fused
component's interface stays as the powerful level, so its consumers see no
change. The simpler level is added beside it, and the users that need less
move to it one at a time. The supported stopping state is both levels
published, with the powerful level built on the simpler one. No published
operation is retired by this move.

## Result

**Contracts.** The simpler level offers its function alone, with no decision
of the powerful function in its contract. The powerful level offers the same
contract as the fused component and uses only the simpler level's interface.
Users choose the level they need.

**Preserved obligations.** Preserve the fused component's observable
behaviour for every consumer of the powerful function, including its errors
and any ordering consumers can observe.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Provide the simpler function | Moved to the simpler level | Build and check the simpler level with no upper level present |
| Provide the powerful function | Moved to the powerful level, built on the simpler level | Behaviour comparison on the same inputs, before and after |
| Keep the simpler interface sufficient and stable for the level above | Introduced for the simpler level's owner | A build of the powerful level against the simpler interface on each change |
| Meet the powerful path's performance bound | Unchanged, now across two levels | A measurement against the stated bound |

**Costs and failure modes.** An extra level and an interface to keep stable.
The powerful path may slow down. A simpler interface widened to let the
powerful level reach internals exports a decision that used to be private. A
simpler level nobody uses alone adds cost for no benefit.

## Check and recovery

Check **preservation** by running the powerful function's operations on the
same inputs before and after, including its error and retry paths. These are
proposed checks, not results.

Check **improvement** by having a user that needs less work on the simpler
level with none of the powerful function's behaviour, and by replaying one
change to the powerful function's policy that used to reach every user.
Falsifiers include a simpler level that no user adopts, a powerful level that
reaches past the simpler interface, and a performance bound that is no longer
met.

**Verification benefit (conditional field).** The local property is the
simpler function's behaviour, checked with no upper level present. The
powerful level's checks still need the simpler level, whose contract becomes a
composition assumption for them. No joint-extent counts or savings have been
measured for this invented case.

**Inverse/recovery.** Fold the powerful level back onto the simpler one's
implementation, keeping the powerful interface; users of the simpler level
then need a new home or return to the fused interface. Before any user moves
to the simpler level, the split can be reverted without effect.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Slice into levels](entry-slice-into-levels.md) | Two units need each other and the loop, not a fusion, is the obstacle |
| `alternative-to` | [Separate policy from mechanism](entry-separate-policy-from-mechanism.md) | The upper part chooses among the simpler mechanism's capabilities and is meant to be replaced, rather than adding capability |
| `alternative-to` | [Open the implementation](entry-open-the-implementation.md) | Users depend on how the mechanism works, not only on which functions it bundles |
| `alternative-to` | Baseline: leave as is | Every user needs the powerful function, or the fusion meets a stated performance bound |
| `alternative-to` regroup | Keep the fused component and let users switch the powerful part off (unlinked) | Only a few users need less, and an option is cheaper than a second level |
| `inverse-of` | Fold the levels back into one fused component (unlinked) | The simpler level found no users, or the extra level broke a performance bound |

## Evidence

**Origin.** Adapted from the combined research's C4 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Where a component fuses two functions, provide the simple mechanism and build the powerful one on it; the simple mechanism is then usable alone | DM C4 and DM-A row 4 and its move list report Parnas 1979 (R), with the examples of synchronisation fused with message passing and type checking fused into the call mechanism. One survey only |
| The cost is an extra layer; performance-critical fusions are the failure case | DM C4's cost and failure columns; no measured case is attached to this move in the survey |
| The buildable-on-the-interface and users-who-need-less conditions, the driver near miss, the regroup nomination and the `either` routing answer | New synthesis. The users-who-need-less condition echoes the useful-subset reasoning that `slice-into-levels` carries from the same paper |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.1 row C4; and the underlying survey
`docs/research/decomposition-moves-a.md` row 4 of its move table and the §2.2
move list that cites Parnas 1979 with its two examples. Access is survey-mediated,
not a fresh primary-source read. No primary text is quoted.

The catalogue-forces register (`docs/research/catalogue-forces-a.md`, CF-06)
names this entry as one that its candidate specialises, and proposes no
field for it. It lists Parnas 1979 on components that perform more than one
function (III.C; read in full, as damaged OCR) and Lakos on non-primitive
functionality (slides and headings) without a quotation, so neither adds
support beyond DM C4. CF-06's other form, an interface shaped by one caller,
is admitted as [generalising an interface shaped by one
caller](entry-generalise-an-interface-shaped-by-one-caller.md), which moves a
caller's task out of the provider and states where the two entries overlap.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The source's operating-system examples remain source evidence
only.

**Admission record.** Author: the commissioned seed session
`seed-policy-and-layering-k146`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows because unfusing neither
creates nor removes a runtime owner; the driver near miss tests the
buildable-on-the-interface condition (well-formedness), distinct from the
contrast's performance condition (quality). The evidence register holds the
record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `forces-general-mechanism-k272` recorded, in the mining provenance,
that the catalogue-forces register's CF-06 adds no support to this entry, and
linked the entry admitted for CF-06's interface form. No evidence row, alias,
route or relation was added. No claim changed.

**Agent premise.** The human-era premise is that a simple mechanism, once
available, is reused rather than rewritten. An agent that can cheaply write a
fresh simple mechanism may reimplement it instead of adopting the level, which
would weaken the benefit; an agent reading a fused component may also miss
that callers depend on the powerful part's behaviour. Both are hypotheses for
the trials, not documented evidence.

## Examples

**Invented positive case.** An HTTP client library retries every request with
exponential backoff. A payment service must send each charge request exactly
once and handle failures itself, so it wraps the client to defeat the retries.
Provide a "send once" level that performs one attempt and reports the outcome,
and rebuild the retrying client over it. Existing callers keep the retrying
client unchanged; the payment service moves to "send once". Compare the
retrying client's behaviour on the same failing and succeeding servers before
and after.

**Invented contrast.** A storage engine copies each block into its buffer and
computes the block's checksum in the same pass over memory. A designer
proposes a plain copy level with checksumming built on top. The powerful
function can be built on the copy's interface, so the near miss's condition
holds, but the split makes every block cross memory twice, and the engine's
stated throughput bound depends on the single pass. The performance condition
fails. Keep the fused operation.
