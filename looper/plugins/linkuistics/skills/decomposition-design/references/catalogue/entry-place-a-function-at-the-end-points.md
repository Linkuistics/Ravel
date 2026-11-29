---
id: place-a-function-at-the-end-points
substantive-revision: 1
title: Place a function at the end points (the end-to-end argument)
kind: re-conception
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [end-to-end argument]
conditional: [transition]
---

# Place a function at the end points

Adapted from row C6 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK1.6. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

A lower layer of a path, such as a transport, a queue or a storage tier,
claims a function that only the parties at the ends of the path can complete:
delivery that the application counts as done, integrity of what the user
wrote, exactly-once effect. The move gives the end points the obligation for
correctness. Lower layers become best effort; any partial version they keep is
there to make the common case cheaper, not to make the result correct. The
source's form, via the survey, is that such a function "can completely and
correctly be implemented only with the knowledge and help of the application
standing at the end points", and that low-level versions "are justified only
as performance enhancements" (Saltzer, Reed & Clark 1984, via DM-A).

## Selection

**Entanglement.** A lower layer has taken on a decision that needs knowledge
it does not have: what counts as delivered, intact or done for the
application. Each layer on the path checks its own hop, and the result is
still wrong at the ends when a failure occurs between the checks, in a buffer,
a restart or a layer nobody checked. The end points trust a guarantee no
single layer can give, and every layer on the path shares a correctness
criterion that belongs to the application.

### Route: shared-decision

**Choose when:** A function's correctness criterion depends on knowledge only
the end points of a path hold; a lower layer implements or promises that
function, and failures can still occur outside what the layer can observe;
and the end points can check and complete the function themselves. Check
[the preconditions](#conditions), especially the lower-layer-cannot-complete
condition and the end-point capability condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The completeness condition and the performance-only role of low-level
versions are Saltzer, Reed & Clark's via DM C6; the capability condition is
synthesis.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The move does not depend on that fact. The
lower layer cannot own the criterion however reachable it is, because it
lacks the end points' knowledge; and the end points need no consultation,
because each checks with what it holds. Under `yes` the end points may still
confirm to each other, such as by an end-to-end acknowledgement, and that
exchange is their obligation. Under `no` each end point completes the check
locally and records what it could not confirm.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. A function the lower layer claimed as its own
responsibility, under one owner, is divided: the end points own its
correctness and the layer keeps at most a best-effort part. The current-unit
regroup alternative is owed. Its natural nomination, where an end point and
the lower layer are both current units, brings the layer's handling into the
end point's unit, so that the unit with the knowledge also performs the
function. The survey lists collapsed protocol layers among documented
regroupings (DM-A §2.3), without tying them to this argument.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: every layer on a path checks its own hop, and the ends
  still see lost, duplicated or corrupted results after a failure between the
  checks.
- `shared-decision`: a lower layer's contract promises an application-level
  outcome, such as "processed exactly once" or "saved", that depends on what
  happens after it hands over.
- `shared-decision`: an end point already repeats a check a lower layer
  claims to guarantee, because the guarantee was not enough in practice.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The function and its correctness criterion can be named, with the end points of the path | Well-formedness | State what counts as correct and who is at each end |
| The lower layer cannot complete the function alone: a failure can occur outside what it observes, or the criterion needs knowledge only an end point has | Well-formedness | Name one failure outside the layer's observation, such as a crash after hand-over or a buffer between hops. If nothing between the layer's guarantee and the end point can break it, the layer already completes the function; see the near miss |
| The end points can check and complete the function, with the storage, identity and computation that needs | Quality | Name what each end point must hold. If they cannot, see the contrast |
| Behaviour the end points observed is preserved or improved, and nothing that relied on the layer's promise loses it silently | Preservation | List consumers of the layer's promise. The layer keeps its current behaviour as a performance aid; retiring the promise is a separate contract change |
| The end points' owners accept the obligation, and the layer's owner authorises describing its version as best effort | Authority | Name who owns each end point's check |

**Contraindications and alternatives.** If the function spans one caller and
one supplier, not a path of layers, and the question is which of them checks a
contract condition, [assign the obligation to its
authority](entry-assign-obligation-to-its-authority.md); the reasoning about
authority is the same, but that entry keeps one discharging party, while this
one lets lower layers keep partial versions. If the end points cannot carry
the check, keep the function in the layer and state its limits in the
contract. If the lower layer's partial version is needed for performance,
keep it as an aid; the source justifies low-level versions only on that
ground (DM C6). The survey's paired alternatives, pulling complexity down
into a module (Ousterhout) or leaving it to the client (Lampson; Gabriel),
are reported as a disagreement settled case by case on whether the receiving
party can discharge the obligation (DM-A §3.4, §11).

**Near miss.** A single queue partition delivers messages in the order they
were written, and a consumer reads directly from it. A designer, citing the
end-to-end argument, adds sequence numbers and reordering at the consumer.
But nothing lies between the partition's ordering and the consumer: no second
hop, buffer or restart that the partition cannot observe can reorder
messages. The distinguishing fact is the lower-layer-cannot-complete
condition. The partition already completes ordering for this path; the
consumer's reordering duplicates it.

**Forces.** Correctness is decided by the parties that can decide it, and
failures between lower-layer checks are caught. The costs are duplicated
checking, where the layer keeps its partial version, and the end points'
extra work and state. Lower layers become simpler, and their partial versions
are justified only as performance aids. (DM C6)

## Application

1. The designer names the function, its correctness criterion and the path's
   end points.
2. The designer lists the failures that can occur outside each lower layer's
   observation.
3. The designer specifies the end points' check: what each holds, when it
   checks and what it does on failure, such as retrying from the source.
4. Add the end points' check, and confirm that it catches the listed failures,
   with the lower layer's version still in place.
5. Restate the lower layer's version as a performance aid: keep it if it
   saves end-to-end retries in the common case, and remove it if it does not.

**Transition (conditional field).** For an existing system, the end points'
check is added while the lower layer keeps its current behaviour, so no
consumer loses anything during the change. The supported stopping state is
the end-point check with the lower layer's version kept as an aid. Weakening
or retiring the layer's published promise is a separate contract change for
its owner, with its own consumer inventory; it is not part of this move, so
no branch here drops a published promise.

## Result

**Contracts.** The end points' contract states the function's correctness
criterion and the check each performs. The lower layer's contract describes
its version as best effort, a performance aid, and not a guarantee of the
application's outcome.

**Preserved obligations.** Preserve every outcome the end points observed
before, and the lower layer's current behaviour for consumers that still rely
on it.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Establish the function's correctness for the application | Moved from the lower layer to the end points | Fault injection outside the layer's observation, such as a crash after hand-over, with the end points' check in place |
| Make the common case cheap | Unchanged in the lower layer, now stated as a performance aid | A measurement of end-to-end retries with and without the aid |
| Hold what the check needs, such as identifiers or digests | Introduced for the end points | Review of each end point's storage and identity |
| Honour the layer's published promise for existing consumers | Unchanged in the lower layer | The layer's existing checks; retiring the promise is outside this move |

**Costs and failure modes.** Checking is duplicated where the layer keeps its
version. End points carry state and computation they did not before. An
end-point check that does not cover the listed failures leaves the gap in
place while appearing to close it.

## Check and recovery

Check **preservation** by running the path on the same inputs before and
after, with and without injected failures inside the layers' observation.
These are proposed checks, not results.

Check **improvement** by injecting each listed failure outside the lower
layers' observation and confirming that the end points detect or correct it.
Falsifiers include a listed failure that still reaches the application
undetected, an end point that cannot hold what its check needs, and an aid
whose removal changes correctness rather than cost.

**Inverse/recovery.** Remove the end points' check; the lower layer's
behaviour was never changed, so this restores the previous state. The failures
outside the layer's observation return with it.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Assign the obligation to its authority](entry-assign-obligation-to-its-authority.md) | One caller and one supplier share a contract condition, rather than a path of layers sharing a function |
| `alternative-to` | [Separate policy from mechanism](entry-separate-policy-from-mechanism.md) | The layer embeds a choice the end points want to vary, rather than a correctness criterion it cannot complete |
| `alternative-to` | Baseline: leave as is | Nothing between the layer's guarantee and the end points can break it, or the end points cannot carry the check |
| `alternative-to` regroup | Bring the layer's handling into the end point's unit (unlinked) | An end point and the layer are current units, and a combined unit could hold the knowledge and perform the function |
| `inverse-of` | Remove the end points' check (unlinked) | The check found nothing the layer missed, and its cost is not justified |

## Evidence

**Origin.** Adapted from the combined research's C6 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A function that can be completely and correctly implemented only with the end points' knowledge belongs at the end points; low-level versions are justified only as performance enhancements | DM C6 and DM-A row 6, §2.2 and §3.4 report Saltzer, Reed & Clark 1984 (A: design argument). One survey only |
| The cost is duplicated checking | DM C6's cost column |
| Pull complexity down, versus leave it to the client, is an unresolved disagreement settled case by case | DM-A §3.4 and §11, reporting Ousterhout 2015, Lampson 1983 and Gabriel 1991 (A, R/A) |
| A broker's exactly-once guarantee does not reach the consumer's own effect | Richardson: "the guarantee only applies to Apache Kafka messaging." and "The message handler will still execute the database transaction repeatedly." (his Idempotent Consumer page or post; the record does not say which; via the catalogue-coordination register, CC-30; A). Evidence for the lower-layer-cannot-complete precondition: the handler's transaction lies outside what the broker observes. Not evidence for the second signal: the sentences state the broker's guarantee as limited to its messaging, and show no lower layer whose contract promises the handler's effect processed exactly once. A consumer that reads the messaging guarantee as covering its own effect would meet that signal only by our reading, which no quotation here supports (review `coordination-receiver-and-trust-edge-k414` F3). Helland 2007's "Duplicate elimination could certainly be built into the scale-aware parts of the application. So far, this is not yet available." (§5; the same record) is consistent with the contraindication that keeps a lower layer's partial version as an aid, and no more. The register names this entry nowhere; the consumer's side is [the transactional outbox](entry-transactional-outbox.md)'s absorb-repeats row |
| Collapsed protocol layers are among documented regroupings | DM-A §2.3's list; not a claim about the end-to-end argument |
| The capability condition, the queue near miss, the transition that keeps the layer's promise, the regroup nomination and the `either` routing answer | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.1 row C6; and the underlying survey
`docs/research/decomposition-moves-a.md` row 6 of its move table, its move
list (§2.2) quoting Saltzer, Reed & Clark 1984, §3.4 on where complexity
goes, the §2.3 regrouping list and the §11 disagreements table.
Access is survey-mediated, not a fresh primary-source read. No primary text is
quoted beyond the survey's short quotations.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-30 and its §1 (access and licences). By that register's record, access was
full for Richardson's Idempotent Consumer page and post and for Helland 2007.
The quotations are the register's, which it checked against its saved source
texts; Helland's text is adaptable with attribution and is quoted briefly,
not adapted, and Richardson's is summarise-only. The evidence register's
disposition for CC-30 lists the rest.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-policy-and-layering-k146`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows because the move depends
neither on consulting a runtime owner nor on its absence; the queue near miss
tests the lower-layer-cannot-complete condition (well-formedness), distinct
from the contrast's end-point capability condition (quality). Reconciled with
`assign-obligation-to-its-authority`, which shares its authority reasoning; a
later review may propose a merge. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `coordination-receiver-and-trust-edge-k368` merged two sentences of
the catalogue-coordination register's CC-30 as evidence for the second signal
and the lower-layer-cannot-complete precondition, and one as consistent with
the contraindication on a partial version. No alias, signal, precondition,
route or relation was added. No claim changed.
An editorial change by `coordination-receiver-and-trust-edge-k415`, from
review `coordination-receiver-and-trust-edge-k414` F3, withdrew that row's
support for the second signal: the sentences limit the broker's guarantee
and show no contract promising the handler's effect. The row stays evidence
for the precondition. No claim changed.

**Agent premise.** The argument is about machines and knowledge, not about
who writes the code, so its core is unchanged by agents. An agent writing one
layer at a time may be inclined to make each layer's check thorough and trust
it end to end, which would make the move more needed; and cheap code makes the
end points' check cheaper to add. Both are hypotheses for the trials.

## Examples

**Invented positive case.** An order service sends each order through two
relays to a fulfilment service. Each relay promises exactly-once hand-over,
yet the fulfilment service sometimes ships an order twice after a relay
restarts mid-hand-over. Have the order service assign each order an
identifier, and have the fulfilment service record identifiers it has acted
on and ignore repeats. The relays keep their de-duplication as a cheap first
filter. Inject a relay restart after hand-over and confirm that one shipment
results.

**Invented contrast.** A fleet of soil sensors sends readings through a
gateway that de-duplicates them. The sensors have a few kilobytes of memory
and no persistent storage, and the collecting service cannot tell a repeated
reading from a new identical one without an identifier the sensors cannot
keep. Duplicates can still arise after a gateway restart, so the near miss's
condition holds, but the end points cannot carry the check; the capability
condition fails. Keep de-duplication in the gateway, and record that
repeats remain possible after a restart.
