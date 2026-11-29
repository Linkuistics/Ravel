# Worked example: changing an entangled design

<!-- tc: pending because issue 9 converts this skill when it revises it, by the owner's decision in grove-move-k54 -->

Read this when a design already exists and an entanglement blocks a change, or
when the owed regroup counter-move or a reframing step in `iteration.md` is
unclear in practice. The main case, Hughes's Newton iteration, separates only
after a representation change, and the owed regroup proves an equal rival,
settled by an owner preference rather than a score. The contrasting case,
Vernon's refused split, rejects the split the catalogue offers and reframes
the concern; with one current unit, it closes the regroup slot by a scope fact
rather than owing a regroup. What differs is whether one part's state decides
the other part's validity.

**How to read a replay.** Both cases are replays written for this skill. No
source ran this method. Facts from a source carry its locator; roles, bounds,
identifiers, costs, judge outcomes and every observation are the replay's own
and are marked **(replay)** where they could be mistaken for the source's. A
replay is not an application record: it is no evidence that the method works,
and it marks no catalogue entry `exercised`. Record shapes are `records.md`'s,
condensed.

**Sources.** DM — `docs/research/decomposition-moves.md` in the design
pack, with its two surveys DM-A (`decomposition-moves-a.md`) and DM-B
(`decomposition-moves-b.md`).

## Contents

- Main case: Newton iteration, generation fused with the stopping test
- Contrasting case: Vernon's backlog item, a split refused
- What the pair teaches

## Main case: Newton iteration, generation fused with the stopping test

**Source facts.** Hughes's Newton example separates generating approximations
from deciding when they are adequate; changing an absolute tolerance to a
relative one then changes only the consumer. Extraction helped because the
computation was reformulated to expose a useful intermediate object, a
sequence. An iterator analogue must state its resource and termination
behaviour (DM-B, "Worked changes and rejected first designs"; row M4). In the
survey's case table the first form fused generation with the termination
test (DM §9).

### Declaration (condensed)

The baseline B0 is a design document for a numerical library **(replay)**:
`sqrt_abs(n, eps)` and `sqrt_rel(n, eps)` each loop on the next approximation
`(x + n/x) / 2` and stop on their own test, with an iteration cap.

| Declaration | Content |
|---|---|
| Goal and scope | Changing a stopping rule, or adding one, edits no unit that generates approximations. Square roots only |
| Required behaviour | N1 each routine returns an approximation meeting its rule for n ≥ 0; N2 (failing) a sequence that does not meet the rule within the cap reports non-convergence rather than looping. Owner: library owner |
| Design freedom | How generation and stopping are packaged; the sequence mechanism |
| Scenarios | S1 √2, absolute tolerance; S2 a rule never met within the cap (failing); C1 change `sqrt_abs` to a relative rule (from the source); C2 add a rule "stop when successive differences stop shrinking", which needs three approximations **(replay)**. A non-author challenged them |
| Mode | Risk-led: the blocking uncertainty is whether generation is independent of acceptance |
| Rows (lower better, scoped support by enumeration) | G1 generating units C1 edits; G2 generating units C2 edits or adds; G3 copies of the generation step; G4 obligations the author of a new rule must discharge |
| Investment | D ≤ 4 h, RC ≤ 1 h; P, E, X = 0 (design only) |
| Comparison scope | Reference: B0, a pre-existing design. No implementation: no delivery reservations (scope fact) |
| Boundary and bound | R/F/N 2/3/3; cap 1 iteration, 4 attempts |
| Exit fact | A behaviour-supported design with G1 = G2 = 0, judged against B0 |

**No-change check (attempt 1).** B0 is a pre-existing design, so the judge
checks it first (`campaign.md`): behaviour supported on S1–S2 as design
support; the goal is unmet, because C1 edits `sqrt_abs`, which generates. Enter
redesign.

### Iteration 1 (frame revision 1)

**Selection.** E1 — *changing the stopping rule (C1) requires editing the unit
that generates approximations, because generation and the test share one loop
(shared element: the loop's state; trace: C1 over B0), with consequence: every
rule copies the generation step, and a fix to the step lands in every copy.*

**Catalogue use.** Primary key `shared-decision` (the generation step is
repeated in every copy). `kind-shared-decision.md`, question
`shared-decision`@2 answered **yes**: one in-process library, no latency bound
(replay). The designer knew the move, so R1 is the exact-key notice
`key-separate-production-from-acceptance.md` instead of walking the yes
stream; the stream's cards stay unread from card 1 of 8 (input digest
`4067665d2f9edbbe`). Boundary effect: **separates** generation and
acceptance held by one owner, so the regroup is owed: keep the loop fused and
pass the stopping rule in as a parameter (the entry's unlinked `regroup`
relation). No deliveries (scope fact). The library owner closed that scope
before V1's full read. Searched: the two routines. Unsearched: groupings with
the library's other routines. The owed family {V1, V2} is funded before
either is qualified: N 2/3, F 2/3, D 2 h, RC for the scope challenge and the
refresh, and three attempts, one for each member's possible submission and
one for the closing refresh, all three left after attempt 1. The judge
challenged the scope and found no participant it missed **(replay)**; that is
RC work, not an attempt.

- V1 registered (N1), then the full read of
  `catalogue/entry-separate-production-from-acceptance.md` (F1). Every
  precondition satisfied on this design: the next approximation depends only
  on the last and on n; the rule decides how far the sequence is read; a lazy
  sequence holds only the values a rule's look-ahead keeps, at most three,
  and nothing to release; each step is one
  arithmetic update; look-ahead is two for C1 and three for C2; two rules are
  needed.
- V2, the regroup, registered (N2). No entry exists, so its local contract is
  written (D) and read (F2): `iterate(n, make_rule, cap)` makes a fresh rule
  for each call, and `rule(previous, current)` returns stop or continue and
  may keep state between its own calls. The proposer wrote the strongest form
  **(replay)**: a stateless rule would force C2 to change the signature, a
  weaker rival than the regroup deserves.

**Comparison record.**

| Variant | Mechanism · unit | Route | N | Disposition | Reason / reopen condition |
|---|---|---|---|---|---|
| B0 | baseline | — | free | column | — |
| V1 | sequence of approximations, rules as consumers · library | `separate-production-from-acceptance`@1 | 1 | selected, incumbent | — |
| V2 | loop with the rule as a parameter · library | regroup, local contract | 2 | not chosen: equal to V1, owner preference | Reopen if generation comes to depend on acceptance (the entry's near miss) |

Spent R 1/2, F 2/3, N 2/3.

**Obligation accounting.**

| Id | Obligation | B0 | V1 | V2 | Disposition in V1 |
|---|---|---|---|---|---|
| O1 | Compute the next approximation | each routine | producer | the loop | moved |
| O2 | Decide when to stop | each routine | each rule, as consumer | each rule, through the loop's signature | moved |
| O3 | Terminate or report non-convergence (N2) | each routine, locally | joint: producer's step with the rule's cap | the loop's cap | moved, now joint |
| O4 | Produce each next value in finite time | implicit in the loop | producer | the loop | introduced as a stated contract |
| O5 | Bound what the rule retains | implicit | each rule states its look-ahead; the sequence holds the values | each rule keeps and bounds its own history | introduced |
| O6 | Supply what a rule needs to read | — | the rule reads the sequence | the loop passes (previous, current) | introduced in V2 only |

V2's O6 moves work rather than removing it: the loop decides what a rule may
see, so C2's rule, which needs three values, must keep the earliest itself.
In V1 the sequence keeps those values, but the rule shares the cap with the
producer (O3). Each rule author carries one obligation the other does not.

**Frame.**

| Row | B0 | V1 | V2 |
|---|---|---|---|
| G1 | 1 | 0 | 0 |
| G2 | 1 (a third copy) | 0 | 0 |
| G3 | 2 | 1 | 1 |
| G4 (C2's rule) | 3: step, test, cap | 2: rule and its look-ahead, cap (joint, O3) | 2: rule, its stored history; the cap is the loop's |

**Verdicts.** Attempts 2 (V1) and 3 (V2); one scoped submission covered both
baseline and reference, which are the same design.

- V1 behaviour: supported as design support — a non-author replayed S1 and
  S2 (replay). Coverage map: N1 → producer's step and each rule; N2 → each
  rule's cap reading a productive producer. Check owed: a run of S2 on an
  implementation.
- V1 improvement vs B0: **supported** — better on G1–G4, none worse; D 2.5 h,
  RC 0.5 h, within ceilings.
- V2: behaviour supported, same scope; improvement vs B0 supported, better
  on G1–G4.
- Completeness: complete on declared scope — the owed regroup was assessed
  and the scope challenged.
- Preference: both eligible and **equal** — every row evidenced equivalent,
  G4 included, since the two counts trade the cap against stored history.
  Neither dominates, so no score decides. The library owner records an
  **owner preference** for V1: a rule that receives values needs no fresh
  instance per call, while V2's rules must be made fresh for each call; that
  rationale changes no evidence. Choosing between equals leaves no witness.

**Refresh (attempt 4).** V2's qualification and judgement came after V1's
judgement, so they were comparison work that left V1's investment support
stale. The reserved refresh rejudged V1 against B0 on the reconciled spend,
D 2.5 h and RC 0.75 h: improvement still supported, within ceilings. Had V1
been judged last, the refresh would have been released; the order was fixed
before the preference was known.

**Disposition.** Changed choice to V1, by owner preference; retained
selection and incumbent: V1.
Acceptances: none. Iterations 1/1; attempts 4/4.

**Next.** Stop: the exit fact holds. Next decision's doubt: does an
implementation of S2 terminate as the design claims?

**Termination.** Declared goal fact: supported. Campaign exit: improvement
exit met, judged against B0, the fixed reference, by the current refresh.
Retained cost: the sequence abstraction and the stated producer and rule
contracts (O4, O5).

**What would change the outcome.** If the next candidate depended on whether
the last was accepted, as with an optimiser that halves its step on a
rejected point, V1's independent-generation precondition fails and the regroup
V2 is the candidate to keep: the entry's own near miss.

## Contrasting case: Vernon's backlog item, a split refused

**Source facts.** Vernon's example system is fictitious (DM-A §2.4). After an
oversized Product aggregate was split into smaller aggregates, separating Task
from BacklogItem was considered; it would make completion depend on state
outside its owner. The example weighs eventual updates and stakeholder
sign-off, and sign-off changes what completion means. The final design keeps
the tasks with the item and addresses bulky content separately (DM-B, "Worked
changes and rejected first designs"; DM row C32). Vernon's test of a true
invariant is to "ask whether it's the job of the user executing the use case
to make the data consistent" (DM-A §2.2).

**Declaration (replay, condensed).** Baseline B0: one BacklogItem unit holding
its tasks, their remaining hours and their long descriptions. Goal: updating
a task's hours neither conflicts with unrelated work on the item nor loads
content it does not use. Required behaviour: I1 an item is done exactly when
every task has zero hours remaining; I2 (failing) two members updating
different tasks of one item concurrently keep both updates and a correct
status. Scenario D1: update one task's hours.
Rows: K1 concurrent task updates that conflict (judged); K2 data loaded to
update one task (enumeration); K3 parties that must know the completion rule
(enumeration). Cap 2 iterations, 4 attempts; R/F/N 2/2/2 per iteration.
Contract owner and decision owner: product owner. B0 is a design **(replay)**;
no implementation is in scope, so no delivery reservations (scope fact). The
no-change check (attempt 1) finds B0's behaviour supported and the goal unmet:
D1 loads and locks every task.

**Iteration 1.** Concern: *updating one task's hours requires loading and
locking the whole item, because the item and all its tasks form one
consistency unit, with consequence: members' updates conflict.* Primary key
`split-invariant`. Question `split-invariant`@2: the proposer answered no (one
owner cannot serialise the updates in bounds); the judge disputed it,
attributing the cost to loading descriptions. A disputed answer is
**unknown**, so the union stream applies. By exact key,
`key-shrink-a-unit-to-its-true-invariants.md` (R1): boundary effect separates,
so the regroup's scope is named before qualification. Baseline units: one
BacklogItem; shared invariant: I1. The entry's `regroup` relation, "keep the
unit whole", instantiates here to B0 itself: it combines no current units and
alters no scenario, so it fills no nominated place, and the comparison already
carries B0 as its column. Scope fact: **no current pair**, since I1's parties
already sit in one unit and no neighbouring unit takes part in I1. Searched:
{BacklogItem}; unsearched: groupings with other aggregates. Owner: the product
owner, who closed the scope before V1's full read. The judge challenged that
scope and found no participant it missed **(replay)**. No regroup is owed, so
none is registered. The family {V1} is funded with two of the three attempts
left: V1's possible submission and the refresh. V1 registered (N1), full read
of `catalogue/entry-shrink-a-unit-to-its-true-invariants.md` (F1).

Qualification fails on two preconditions. By Vernon's test, the member who
zeroes the last task is the one who must make the item done, so the
completion rule is a true invariant, not a rule that may lag. And tasks would
decide the item's validity, which the entry names as exporting consistency
work. V1 is rejected before judgement; its registration still spends N.

The stakeholder sign-off idea changes what "done" means. It is recorded as a
proposed requirement revision, kept apart from the frame, and sent to the
contract owner, who declines it **(replay)**. Without approval only designs
that keep I1 are compared, so it is not a candidate.

Disposition: rejection; retained selection B0; no attempt spent, and both
allocated attempts released. **Next: reframe.** The judge's dispute is new
evidence that the concern was misstated: the cost is loading content no rule
constrains, not serialising the invariant.

**Iteration 2.** Concern restated: *updating a task's hours requires loading
every task's description, because descriptions and invariant-bearing hours
share one unit, with consequence: K2 grows with description size.* Question
`split-invariant`@2 now **yes**: without the descriptions one owner serialises
the hour updates within bounds (judged). By exact key,
`key-one-consistency-unit-per-invariant.md` (R1). The family {V2} is funded as
V1's was, with two of the three attempts still left. V2 registered (N1), full
read of `catalogue/entry-one-consistency-unit-per-invariant.md` (F1). Moving
content out separates a baseline responsibility, so the regroup's scope is
named again. B0 is still one unit, so the only grouping that holds the
descriptions with the hours is BacklogItem itself. The same scope fact, no
current pair, removes the slot, recorded with the same owner, closure point,
searched and unsearched groupings, and challenged by the judge.

| Id | Obligation | B0 | V2 | Disposition |
|---|---|---|---|---|
| P1 | Keep "done exactly when every task is done" (I1) | BacklogItem | BacklogItem | unchanged |
| P2 | Serialise hour updates | BacklogItem | BacklogItem | unchanged |
| P3 | Store and load descriptions | BacklogItem | a separate description unit | moved |
| P4 | State when a reader loads descriptions | — | each reader | introduced |

**Verdicts (attempt 2).** V2 behaviour: supported as design support, from a
non-author replay of D1 and I2 (replay); P1 stays with one owner. V2
improvement vs B0: supported — K2 better by enumeration, K1 better (judged),
K3 equal. Complete on declared scope: V2 is the family's only member, and the
regroup slot was closed by a recorded, challenged scope fact, not by assessing
B0 as a regroup. Changed choice to V2; retained selection and incumbent V2.
V2's judgement came last, so the refresh was released: attempts 2/4.
**Stop:** the exit fact, "an hour update loads no description and keeps I1",
is supported.

## What the pair teaches

| | Newton iteration | Backlog item |
|---|---|---|
| Proposed separation | Generation from acceptance | Tasks from their item |
| Discriminating fact | The next value is independent of acceptance | Tasks decide the item's validity |
| Owed regroup | Rule as a parameter; equal on every row, V1 kept by owner preference | None owed: no current pair, recorded as a scope fact |
| Where obligations went | Termination became joint and stated; two contracts introduced | The invariant stayed; only unconstrained content moved |
| Loop outcome | Improvement exit met | Split rejected at qualification; reframed; content move supported |

A split succeeds when the separated parts are independent under the required
behaviour. Where one part decides the other's validity, splitting exports the
invariant to a protocol nobody owns, and the useful move is usually to move
what no rule constrains.
