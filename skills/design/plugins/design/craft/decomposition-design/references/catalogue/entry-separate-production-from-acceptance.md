---
id: separate-production-from-acceptance
substantive-revision: 1
title: Separate production from acceptance (a lazy sequence of candidates and a separate consumer)
kind: re-conception
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [separate generation from termination]
conditional: [transition, checkability]
---

# Separate production from acceptance

Adapted from row C21 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK1.8. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

An iterative computation both generates candidates and decides when one is
good enough to stop. The move separates the two. A producer exposes the
candidates as a sequence, computed only as far as it is read; a separate
consumer reads that sequence and applies the acceptance rule, deciding how
much of it is ever produced. In Hughes's Newton example, via the survey,
generation of approximations is separated from deciding when they are
adequate, and changing an absolute to a relative tolerance then changes only
the consumer (Hughes 1990, §4.1, via DM-B).

## Selection

**Entanglement.** A loop fuses how candidates are generated with the rule
that ends it. Every caller that needs a different stopping rule, such as a
relative tolerance, an iteration cap or a deadline, gets a copy of the
generation code with its own rule inside. A change to how candidates are
generated must be made in every copy, and the generation cannot be checked
without choosing some acceptance rule.

### Route: shared-decision

**Choose when:** One loop both generates candidates and applies an
acceptance rule that decides when to stop; generation can be restated as a
sequence of candidates that does not depend on the acceptance rule; the
producer can be suspended and resumed on demand, and releases what it holds
when the consumer stops; and several acceptance rules are needed, or the
rule changes separately from generation. Check [the
preconditions](#conditions), especially the independent-generation
condition and the resource condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move and its example are Hughes's via DM C21; the resource,
productivity and retention conditions come from the same row's cost column;
the independent-generation condition restates the survey's observation that
extraction helped only because the computation was reformulated to expose a
useful intermediate.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The move places the acceptance rule with
each consumer, which applies it locally on either answer, and the producer
consults no decision owner at all: it yields candidates when read. The move
neither creates nor removes a runtime owner, so it applies whatever the
answer. The source's case runs producer and consumer in one evaluation; this
entry claims nothing about a producer across a process boundary, where the
resource condition would need its own cancellation contract.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Generation and acceptance held in one loop,
under one owner, become a producer and a consumer joined by a sequence, so the
current-unit regroup alternative is owed: keep the loop fused, with its
acceptance rule as a parameter if variation is needed, and compare.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: several copies of one iterative computation differ only
  in their stopping rule.
- `shared-decision`: a request to stop earlier or later, by tolerance,
  count or time, is a change inside the generation code.
- `shared-decision`: generation cannot be tested without choosing a stopping
  rule, so its tests change whenever a rule does.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Generation and the acceptance rule can be named separately in the loop | Well-formedness | Mark which statements produce the next candidate and which decide to stop |
| Generation does not depend on the acceptance rule's results | Well-formedness | Trace every input to the next candidate. If whether the last candidate was accepted changes the next one, generation is not a sequence independent of acceptance; see the near miss |
| The acceptance rule decides how much is produced: it can stop before the candidates run out | Well-formedness | If every candidate is always needed, as when the rule picks the best of all, there is no extent to decide; see the contrast |
| The producer can be suspended between candidates, resumed on demand, and made to release what it holds when the consumer stops | Well-formedness | Name the language or library mechanism, such as a lazy list, a generator or an iterator, and state what happens to held resources on early stop. The survey requires this to be specified for the language used (DM C21) |
| Each next candidate arrives in finite time | Well-formedness | State why the producer is productive. A consumer whose rule is never met still needs its own bound |
| The consumer's look-ahead, and what the sequence retains, are bounded | Quality | State how many candidates the consumer needs at once, such as the last two for a difference, and that nothing else is kept |
| Several acceptance rules are needed, or the rule changes separately from generation | Quality | Name the rules or the change history. A single rule nobody varies buys little from the split |
| The accepted result under the current rule is unchanged | Preservation | Compare accepted results, and the number of candidates computed where cost matters, on the same inputs |
| The owners of the producer and of each consumer are named | Authority | Consumers may belong to different callers; name who may change each |

**Contraindications and alternatives.** If every candidate is always
consumed, the first part completes a finite result: [split into
phases](entry-split-into-phases.md) instead. If a component must keep control
and consult a replaceable choice at its own choice points, [separate policy
from mechanism](entry-separate-policy-from-mechanism.md). If the producer
holds resources the language cannot release on early stop, or runs across a
process boundary, the cancellation contract comes first; without it keep the
loop and pass the acceptance rule in as a parameter.

**Near miss.** A numerical optimiser takes a step, checks whether the new
point improves the objective, and halves its step size when it does not. A
designer proposes a producer of candidate points and a consumer that decides
when to stop. But the next point depends on whether the last one was
accepted, so the producer would need the acceptance result back on every
step. The distinguishing fact is the independent-generation condition. Keep
the loop, or pass the stopping rule in as a parameter while the step
adaptation stays inside.

**Forces.** Generation and acceptance can be changed, reused and checked
separately, and new acceptance rules can be added without touching the
generation. The costs are the sequence abstraction itself; productivity,
retention and cancellation that must now be stated; and resource ownership
that a stream abstraction can obscure. Extraction helps only where the
computation can be reformulated to expose a useful intermediate. (DM C21)

## Application

1. The designer marks generation and acceptance in the loop and traces
   every input to the next candidate.
2. The designer restates generation as a function from one candidate to the
   next, or as a sequence definition, with no reference to acceptance.
3. Expose that sequence through the language's on-demand mechanism, and
   state what it holds and how it is released when reading stops.
4. Write the current acceptance rule as a consumer that reads the sequence,
   stating its look-ahead, and compose the two behind the original entry
   point. Compare accepted results on the same inputs.
5. Add further consumers for the other acceptance rules.

**Transition (conditional field).** For an existing system, the original
entry point stays as the producer composed with the current rule, so its
callers see no change. The copies that differ only in their rule move to
their own consumers over the one producer, one at a time. The supported
stopping state is the producer with the current rule's consumer behind the
original entry point; copies not yet moved keep their generation code until
they are.

## Result

**Contracts.** The producer's contract states the sequence: its first
candidate, how each next is derived, that each arrives in finite time, and
what it holds and releases. Each consumer's contract states its acceptance
rule, its look-ahead and its result. The composition's contract is the
original computation's under that consumer.

**Preserved obligations.** Preserve the accepted result under the current
rule, and any observable cost callers rely on, such as a bound on candidates
computed.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Generate candidates | Moved to the producer | Checks of the sequence's first candidates with no acceptance rule |
| Decide when a candidate is acceptable | Moved to each consumer | Checks of each rule on hand-built sequences |
| Produce each next candidate in finite time | Introduced for the producer | An argument or test of productivity |
| Release held resources when the consumer stops | Introduced for the producer and the language mechanism | A test that stops early and observes release |
| Bound look-ahead and retention | Introduced for each consumer | A statement of look-ahead, checked against memory use |
| Terminate | Joint: the producer's convergence and the consumer's rule together | A test per rule on inputs that converge, and a stated bound for inputs that do not |

**Costs and failure modes.** A sequence abstraction and its runtime cost. A
producer that is not productive hangs the consumer. A sequence that retains
every candidate grows without bound. Resources held by the producer can leak
when the consumer stops early, because the stream hides who owns them.

## Check and recovery

Check **preservation** by running the original loop and the composition on
the same inputs, including inputs that converge slowly or not at all, and
comparing accepted results and candidates computed. These are proposed
checks, not results.

Check **improvement** by adding a second acceptance rule without changing
the producer, and by checking the producer's sequence with no rule. Falsifiers
include a new rule that needs a producer change, a consumer that retains
more than its stated look-ahead, and resources not released on early stop.

**Verification benefit (conditional field).** The local properties are the
producer's sequence, checked without any acceptance rule, and each rule,
checked on given sequences. Termination remains joint: it depends on the
producer's convergence and the consumer's rule together, and so does any
bound on work. No joint-extent counts or savings have been measured for this
invented case.

**Inverse/recovery.** Fold the producer and a consumer back into one loop,
keeping the original entry point. Before a second consumer exists this
reverts the change without effect; afterwards each consumer becomes its own
loop again, with the copied generation this move removed.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Split into phases](entry-split-into-phases.md) | Every candidate is always consumed, so the first part completes a finite result and the second decides nothing about its extent |
| `alternative-to` | [Separate policy from mechanism](entry-separate-policy-from-mechanism.md) | The component must keep control and consult a replaceable choice at its own choice points, rather than yield to a consumer that drives |
| `alternative-to` | Baseline: leave as is | One acceptance rule serves every caller and never changes |
| `alternative-to` regroup | Keep the loop fused and pass the acceptance rule in as a parameter (unlinked) | Generation depends on acceptance, or the producer cannot be suspended or release its resources on early stop |
| `inverse-of` | Fold producer and consumer back into one loop (unlinked) | The sequence abstraction costs more than the separate rules are worth |

## Evidence

**Origin.** Adapted from the combined research's C21 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Where an iteration loop mixes candidate generation with its termination policy, expose a lazy sequence and a separate consumer; the producer defines candidates and the consumer defines acceptance and look-ahead | DM C21 and DM-B row M4 and its worked change, reporting Hughes 1990, §4.1 (A, worked example; read by DM-B in the authorised reprint). One survey; a constructed example, not a deployed product |
| Changing absolute to relative tolerance changes only the consumer | DM-B's worked change and DM §9, reporting the same example |
| Productivity, retention and cancellation matter; a stream abstraction can obscure resource ownership; extraction helps only because the computation was reformulated to expose a useful intermediate | DM C21's cost column and DM-B row M4. DM-B marks its costs and counterexamples as deductions unless a source case is named, and says its iterator analogue must specify resource and termination behaviour for the language used |
| Failed first decompositions in the surveys were fixed by changing the composition mechanism, with Hughes and JSP as the cases | DM §9's pattern statement; a synthesis across the surveys' worked cases, not a measured result |
| Keeping this entry distinct from `split-into-phases` by who decides the intermediate's extent, the `either` routing answer, the preconditions' typed form, the optimiser near miss and the cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.3 row C21 and the §9 worked-case
table and pattern; and the underlying survey
`docs/research/decomposition-moves-b.md`, row M4 of its representation table
and its worked change on numerical iteration. Access is survey-mediated, not a
fresh primary-source read. No primary text is quoted.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. Hughes's example remains source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-intermediates-and-dispatch-k147`. Admitter: the same session, acting
under the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; it is kept
distinct from `split-into-phases` because the consumer decides the
intermediate's extent, which moves termination, productivity, retention and
cancellation obligations; the `either` answer follows because acceptance
lives with each consumer and the producer consults no owner; the optimiser
near miss tests the independent-generation condition (well-formedness),
distinct from the contrast's extent condition (also well-formedness, a
different fact). The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial change by `worked-examples-k30` named the worked example in Examples; no claim changed.

**Agent premise.** The human-era premise is that people gain a reusable
composition mechanism, so a new stopping rule is written once against a
known sequence. The survey's hypothesis is that agents may generate policy
variants independently if the sequence contract is precise (DM-B row M4).
An agent that can cheaply copy a loop with a new rule may also reproduce the
duplication this move removes. Both are hypotheses for the trials, not
documented evidence.

## Examples

**Invented positive case.** A lending library computes a loan's effective
annual rate by successive approximation. Three callers each copy the loop:
the statement printer stops at an absolute tolerance, the pricing service at
a relative tolerance, and the quote form after twenty steps or fifty
milliseconds. Expose the approximations as a sequence, write each stopping
rule as a consumer reading at most the last two approximations, and keep the
statement printer's entry point as the sequence with its rule. A change to
the approximation method is then made once.

**Invented contrast.** A rota planner generates every valid weekly rota for a
team and keeps the one with the fewest weekend shifts per person. A designer
proposes a lazy sequence of rotas and a separate acceptance consumer. But
the consumer must see every rota to know which is best, so it never stops
early and decides nothing about how much is produced. The extent condition
fails, unlike the near miss's independent-generation condition, which holds
here. Split the generation and the choice into phases over a finite list
instead.

**Worked example.** The skill's `references/example-entangled-design.md` replays Hughes's Newton example through a whole campaign, comparing this entry with its owed regroup, beside Vernon's refused split. It is a replay, not an application record, and leaves this entry untested.
