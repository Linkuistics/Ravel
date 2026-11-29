# Worked example: recomposing an existing system

<!-- tc: pending because issue 9 converts this skill when it revises it, by the owner's decision in grove-move-k54 -->

Read this when an existing implementation, persisted state or current
consumers constrain the design, or when a step of `existing-system.md` is
unclear in practice. The main case keeps the target design and the migration
design apart and stops at a kept state. The contrasting case, Istio's control
plane, is one where consolidation won and the evidence reaches the target but
not the route. What differs is whether the units share a decision that needs
an owner, or only a release cadence.

**How to read a replay.** Both cases are replays written for this skill. No
source ran this method. Facts from a source carry its locator; the main case
is invented throughout, including every observation, and the contrast's roles,
rows and verdicts are the replay's. A replay is not an application record: it
is no evidence that the method works, and it marks no catalogue entry
`exercised`. Record shapes are `records.md`'s, condensed.

**Sources.** DM — `docs/research/decomposition-moves.md` in the design
pack, with its surveys DM-A (`decomposition-moves-a.md`) and DM-B
(`decomposition-moves-b.md`); DI — `design-iteration.md`; ES —
`existing-system-recomposition-a.md`.

## Contents

- Main case: a climbing gym's statements (invented)
  - Before declaration: discovery and the ledger
  - Declaration
  - Iteration 1: the target and its route
  - Iterations 2 to 4: the kept states
  - Termination
- Contrasting case: Istio's control plane
- What the pair teaches

## Main case: a climbing gym's statements (invented)

**Invented system, declared as invented.** A climbing gym's front desk app
computes each visit's fee at check-out with its `fees` module, charges the
member's stored card and writes the charged amount to `visits.fee_pence`. A
monthly statement job, written before that column existed, recomputes every
visit's fee with its own copy of the rule and emails each member a statement.
The accountant's export script reads `visits.fee_pence` directly from the
database. When the front desk made off-peak visits half price for members on
the ten-visit plan, the statement copy was not changed.

### Before declaration: discovery and the ledger

The decision owner set a discovery limit of 6 hours for one decision: which
unit should know the fee rule. Starting from a statement line, discovery
followed a normal visit and a refunded one through check-out, charging, the
table and the statement job, then widened to the table's other readers.

| Instrument | Found | Limit recorded |
|---|---|---|
| Code search for fee arithmetic, revision r412 | `fees` module; statement job's copy | Configuration-driven prices were not searched |
| Database access log, 30 days | The accountant's export reads `fee_pence` | Readers idle in those 30 days are unseen |
| Finance lead and accountant, interviewed | Statements must match charges; the export relies on `fee_pence` meaning pence charged | Tacit reliance by members is unknown |

| Id | Behaviour | Classification | Treatment |
|---|---|---|---|
| L1 | A statement lists every visit of the month with its amount | Required (finance lead) | Preserve |
| L2 | A line's amount equals the charge; today it is recomputed, and off-peak ten-visit lines overstate | Known defective | Correcting it needs an approved exception |
| L3 | Statement total equals the sum of its lines | Required | Preserve |
| L4 | `fee_pence` holds pence charged, read by the export | Required (supported reliance) | Preserve; no format change |
| L5 | How a refunded visit appears | Unknown: no refund in the window | Preserve by default. Old and new statements both show the charged amount unless a refund writes back, so the unknown changes no unit or verdict |

### Declaration

| Declaration | Content |
|---|---|
| Goal and scope | A fee-rule change edits one unit, and every statement line equals its charge. Statements and fees only; payments and the export out of scope |
| Required behaviour | L1, L3, L4; L2 as corrected under exception X1. Contract owner: finance lead |
| Design freedom | Where the rule lives; how statements get amounts; statement layout code, provided the output is unchanged |
| Scenarios | S1 a month's statements (normal); S2 the statement job fails midway and is rerun (failing); C1 change a fee rule. From discovery; a non-author challenged them |
| Mode and rows | Risk-led: the uncertainty is what else differs when statements stop recomputing. Rows: F1 units C1 edits (enumeration); F2 computations of one visit's fee that must agree (enumeration); U upkeep of temporary or retained machinery over 12 months (judged) |
| Judgement | Behaviour: preservation evidence against the old job, adjudicated by the finance lead as non-producer; improvement: enumeration checked by a second developer |
| Investment | D ≤ 3 days, P ≤ 2 days, E ≤ 2 days, X ≤ 1 day, RC ≤ 1 day; no member-facing outage; U over 12 months |
| Comparison scope | Migration baseline and campaign reference: B0, the current system. Operational base: B0 |
| Boundary and bound | R/F/N 2/5/7 in iteration 1; cap 4 iterations, 8 attempts |
| Exit fact | At a kept state acceptable as final: F1 = 1, and statements equal charges on the covered months |

**No-change check (attempt 1).** B0's behaviour holds for L1, L3 and L4, and L2
is the known defect: the goal is unmet. Enter redesign.

**Preservation claim.** Surface: statement lines and totals per member and
month; layout is outside it, because iteration 1 must leave layout code
untouched. Reference: the current job rerun on database snapshots, with the
finance lead's rule for L2. Relation: equality of amounts, except
**X1** — off-peak ten-visit lines show the charged amount from the switch
month on, past statements not reissued, members told on their first corrected
statement; approved by the finance lead. Uncovered: refunds, and months never
replayed.

### Iteration 1: the target and its route

**Selection.** E1 — *changing a fee rule (C1) requires editing both the `fees`
module and the statement job, because each encodes the rule, with
consequence: statements disagree with charges whenever one copy lags (L2).*

**Catalogue use.** Primary key `shared-decision`; question `shared-decision`@2
**yes**, since both parties run on one server with no latency bound on the
statement. R1: exact-key notice `key-hide-a-changeable-decision.md`, because
the designer knew the move. Boundary effect: gathering the two copies
separates nothing, so no regroup is owed. Existing system, so the mechanism
owes three deliveries: **I** modification, **C** bounded-component
replacement, **W** whole-system replacement. The proposer adds an independent
proposal with no entry: statements read the recorded charge. It removes the
statement's copy and separates nothing, so it owes no regroup, but it owes its
three deliveries. Owed family: six variants. Before any qualification it was
funded within N and F, and with seven attempts: one for each variant's possible
submission and one for the closing refresh, all seven left after attempt 1.

| Variant | Mechanism · delivery · unit | Route | N | Disposition | Reason / reopen condition |
|---|---|---|---|---|---|
| B0 | baseline | — | free | column | — |
| V1·I | one Fee Rules owner consulted by both · modify · both units | `hide-a-changeable-decision`@1 | 1 | rejected: improvement failed | Reopen if statements must show a fee never charged |
| V1·C | same · rebuild the statement job on Fee Rules · job | same | 2 | rejected: needs V1's rule history, so U worse | As V1·I |
| V1·W | same · replace front desk and statements · system | same | 3 | rejected: known excess on X | Moves the export and stored cards |
| V2·I | statement reads `fee_pence` · modify the job's amount lookup · lookup | synthesis, local contract | 4 | selected | — |
| V2·C | same · rebuild the statement job · job | same | 5 | rejected: behaviour undetermined | Layout is outside the claim's surface |
| V2·W | same · replace front desk and statements · system | same | 6 | rejected: known excess on X | As V1·W |

Reads: R1 key notice; F1 `catalogue/entry-hide-a-changeable-decision.md`; F2
V2's local contract; F3 and F4 one delivery supplement per mechanism, covering
its three deliveries. Spent R 1/2, F 4/5, N 6/7.

**Four bounds per unit** (`existing-system.md`). V1 needs the fee rule as it
stood on each visit's date, so it adds rule history, a new table to backfill,
and its correctness depends on history nobody has recorded (a discovery
question). V2·I changes one lookup: its oracle reaches every obligation on the
surface, no state moves, no consumer changes apart from X1, and it only reads
the table the export reads. V2·C rebuilds the PDF code, whose layout the claim
does not cover, so its behaviour stays undetermined unless the surface grows.

**Obligation accounting.**

| Id | Obligation | B0 | V1 | V2 | Disposition in V2 |
|---|---|---|---|---|---|
| O1 | Know the fee rule | `fees`, statement job | Fee Rules | `fees` | moved |
| O2 | Keep statement amounts equal to charges | nobody; it fails (L2) | Fee Rules history plus both callers | by construction: one computation | removed |
| O3 | Record each rule's effective dates | — | Fee Rules | — | not introduced |
| O4 | Write `fee_pence` once per visit | front desk | front desk | front desk; now also read by statements | unchanged, with a new reader |
| O5 | Show X1 lines at the charged amount | — | — | statement job | introduced, under exception X1 |

**Frame and verdicts.** The other four variants were rejected at assessment,
before any submission, and each released its attempt. Attempts 2 and 3 then
judged V1·I and V2·I, in that order, as design support with planned checks.
V2·I's judgement came after all the iteration's comparison work, so the
refresh's attempt was released as well: attempts 3/8, none reserved.

| Row | B0 | V1·I | V2·I |
|---|---|---|---|
| F1 | 2 | 1 | 1 |
| F2 | 2 | 2 | 1 |
| U | two live copies | rule history table | none new |

- V1·I behaviour: supported as design; improvement: **failed** — U worse (a
  history table to keep), F2 not better.
- V2·I behaviour: supported as design, owing the shadow run; improvement vs
  B0: **supported**. One-off costs within every ceiling (D 1.5 days spent;
  P, E, X, RC estimated inside).
- Completeness: complete on declared scope — all six variants disposed with
  reasons.
- Preference: V2·I strictly dominates V1·I (F2 and U better, F1 equal), so
  choosing it leaves no witness.

**Limiting scenarios** (`existing-system.md`), recomputed from the same cost
record. A, production and ordinary testing free: V2·C's P vanishes, but its
layout equivalence stays open and its RC rises with a whole rebuild to review,
so the preference holds. B, equivalence on the declared scope also free: V2·C
is still undetermined, because layout lies outside that scope. Both are
computations on stipulated inputs, not savings.

**Target design.** The `fees` module alone knows the rule; the statement job
reads `fee_pence` for each visit and totals it.

**Migration design**, kept apart. The transition question
`transition-obstacle`@1 was answered **no**: no state or consumer moves, and
the obstacle is the oracle gap. Its lookup was
`key-run-the-old-implementation-as-the-oracle.md` (R2) and F5 on its entry.
The route is part of V2·I's identity; a different route would be a new
variant, returned to comparison.

| State | Composition | Usefulness if work stops here | Temporary machinery; owner; removal | Recovery |
|---|---|---|---|---|
| K1 | Job computes both amounts, sends the old, logs mismatches to an isolated file | Mismatch evidence only | Dual computation; developer; at K2 | Remove the shadow: code only |
| K2 | Job sends `fee_pence` amounts; the old copy stays behind a switch, off | The target's statements, with recovery; fee rules frozen, so C1 cannot run | Dormant copy, switch and freeze; developer; one clean month, then K3 | Switch back: code only, valid while fees are frozen |
| K3 | Old copy and switch removed; a check forbids fee arithmetic outside `fees` | The target | None | Forward repair only |

Each state's readers and writers are unchanged: the front desk alone writes
`fee_pence`, and the statement job and the export only read it. Operating
cost at every state is one monthly job run; each state's upkeep is its
temporary machinery column.

Forced order: K1 before K2, because the mismatch evidence and X1's approval
precede exposure. Recovery at K2 is switching back, a code change with no
state to restore, valid only while no fee rule changes, so fee rules are
frozen until K3. K2 therefore cannot exercise C1, the goal's own change
scenario: a fee change there either edits the dormant copy too or voids
recovery. The goal can be met only at K3. Sending corrected statements
cannot be undone: the finance lead, as cutover authority, accepted forward
repair by reissue in advance, a designed-only route with one named
unrehearsed risk — a member who queried a wrong line before the reissue
receives two differing statements. The switch-back is owed a rehearsal on an
archived month before K2 goes live.

**Disposition.** Changed choice: V2·I, with this route. Retained selection
and incumbent: V2·I, as design; operational base: B0. The decision owner
authorised the route K1 to K3 within the declared ceilings; its three
kept-state judgements, each with a refresh reserved beside it, fit the five
attempts left. A trade-off acceptance at a kept state leaves that authority in
force. Next: continue to K1.

### Iterations 2 to 4: the kept states

**Iteration 2, K1 (attempt 4, with a refresh reserved).** The shadow ran on
three archived months and the next live batch. Oracle controls: the old job's
code digest was recorded before the run; a comparator given one line altered
by a penny rejected it; the finance lead, not the developer, classified
mismatches. Attempt 4's verdict, recorded before classification finished: K1
behaviour undetermined, three mismatches unclassified. Observed: 214
mismatched lines. 211 were X1 lines, intended differences. Three were "comped"
visits the desk charged at zero, which the old job billed in full. Their
classification, a known defect, widened the exception: the finance lead
approved **X2** (comped visits show zero). Widening an exception revises the
frame (revision 2), so K1 and the reference B0 were rejudged against it in one
scoped submission, **attempt 5**: a correction rejudgement from unallocated
attempts. It was the iteration's last judgement, so the reserved refresh was
released. V1·I is not rejudged: its rejection rests on U, which X2 does not
touch, and unjudged under revision 2 it is not eligible, so it can raise no
witness against V2·I. K1 behaviour: supported, since members received the old
output and the log stayed isolated. K1 improvement: **failed**, because dual
computation is worse on U, and removing it later earns nothing. The owner
accepted the trade-off as temporary machinery (acceptance A1). Retained
selection: K1 under A1; incumbent: none; operational base: K1.

**Iteration 3, K2 (attempt 6, with a refresh reserved and later released).**
Before the switch, switching back was rehearsed on an archived month and
reproduced the old job's statements exactly. After the switch, the next month's
statements matched charges on every line under X1 and X2, totals held, and a
rerun after an induced midway failure (S2) produced identical statements. K2
behaviour: supported on the covered months. K2 improvement vs the migration
baseline B0: **failed**. F2 is better, 2 → 1, but the freeze bars C1: with
recovery kept, a fee change edits `fees` and the dormant copy, so F1 stays 2,
and U adds the freeze to the dormant copy and switch — a change B0 permits is
now forbidden. The owner accepted the trade-off as temporary machinery
(acceptance A2), with K3's removal condition, one clean month, now met;
work continues under the route authority from iteration 1.
Retained selection: K2 under A2; incumbent: none; operational base: K2.

**Iteration 4, K3 (attempt 7, with the eighth reserved for its refresh).** The
developer removed the old copy and its switch and added the check. Controls:
the check rejected a fee computation planted in the statement job on a scratch
branch; the next month's statements again matched charges on every line under
X1 and X2, with totals held. Recovery is forward repair, which the finance
lead, as cutover authority, accepted for this state in advance; the fee freeze
ends. K3 behaviour: supported on the covered months. K3 improvement vs B0:
**supported** — a second developer enumerated C1's edits at K3 as `fees`
alone, so F1 2 → 1; F2 2 → 1; U judged better, one check against two live
copies. Removing the dormant copy earns nothing against K2: the gain is judged
against B0, with cumulative investment inside every ceiling. That judgement
was the iteration's last work, so the eighth attempt was released. No
selection disadvantage. Retained selection, incumbent and operational base:
K3.

### Termination

- Declared goal fact: supported at K3 on the covered months.
- Campaign exit: improvement exit met, judged against B0, the fixed
  reference. The iteration cap is spent; one attempt was released unspent.
- Retained costs: the check against fee arithmetic outside `fees`.
- Open: L5's refund question; months never replayed.
- Spent: 4 iterations, 7 of 8 attempts; D 2 days, P 1.25 days, E 1 day, X 0.5
  day, RC 0.75 day.
- Next decision's specific doubt: does a refunded visit (L5) appear as
  members were told?

## Contrasting case: Istio's control plane

**Source facts.** Istio's control-plane components were separately deployable
yet "have always been released at the same version, at the same time", and one
team ran them. They were consolidated into one binary, istiod, "just a
packaging and optimization change" that kept the logical separation and APIs.
The data plane and the external certificate authority stayed separate, with
reasons to exist. Complexity was removed from operators, and replacing one
component independently became an expert's option (DM-A §2.4; DM-B, "Worked
changes and rejected first designs"; ES §7.4). Istio's own test: splitting
pays "when they map services to disparate teams that deliver them, or when the
value of independent rollout and the value of independent scale are greater
than the cost of orchestration" (DM-A §2.3).

**Declaration (replay, condensed).** Baseline B0: the separate control-plane
deployables. Goal: an operator installs and upgrades the control plane as one
unit, keeping its APIs. Required: the control plane's APIs to the data plane
and the certificate authority. Failure isolation among control-plane
components is current but not promised (maintainers' classification), so
changing it is design freedom. Scenarios: T1 a release (normal); T2 one
component crashes (failing); T3 add a control-plane function. Rows: M1
deployables an operator installs and upgrades per release (enumeration); M2
control-plane functions lost when one component crashes (enumeration).
Contract owner and decision owner: the maintainers. R/F/N 2/1/3; cap 1
iteration, 5 attempts. The no-change check (attempt 1) finds behaviour
supported and the goal unmet.

**Iteration 1.** Concern: *operating a release requires installing and
upgrading every component together, because they share one release cadence
and one team, not a decision.* Primary key `over-split`; question
`over-split`@1 answered **no**, since each component keeps a responsibility of
its own. No stream, at input digest `4067665d2f9edbbe`:

- R1, card 1 of 5, `collapse-layers-in-the-implementation`: not
  nominated; its trigger is a measured crossing cost on a hot path, not
  operator burden.
- R2, card 2 of 5, `consolidate-deployment-keep-the-logical-boundary`:
  nominated. Boundary
  effect none, so no regroup; deliveries I, C and W owed. I repackages the
  existing components; C and W add production and equivalence work that
  addresses nothing in the concern, and are rejected on that recorded reason.
  Before any qualification the family was funded with four attempts: one
  for each delivery's possible submission and one for the refresh, all four
  left after attempt 1. C and W released theirs.

The full read of
`catalogue/entry-consolidate-deployment-keep-the-logical-boundary.md` checks
the source facts against its preconditions. The co-lifecycle is observed. The
failure and trust record excludes the data plane and the external certificate
authority, which stay outside. The logical interfaces survive packaging.

| Id | Obligation | B0 | Consolidated | Disposition |
|---|---|---|---|---|
| Q1 | Keep each component's contract | the network boundary | build rules and tests | moved |
| Q2 | Keep component versions consistent | the operator, per release | one release | removed by construction |
| Q3 | Isolate one component's failure from the others | separate processes | none | dropped: unpromised, so an approved difference, not a revised promise |
| Q4 | Roll out one component alone | the operator | an expert's option | dropped as a default, likewise unpromised |

**Verdicts (replay, attempt 2).** Behaviour: supported as design, given the
logical APIs and the excluded parts. Improvement: **failed** — M1 better, M2
worse, since a crash now takes the whole control plane. The maintainers
accepted the trade-off, which gives the selection no improvement credit. I's
judgement came last, so the refresh was released: attempts 2/5.

**Stop: the route is a named gap.** The surveys report the target, not how
operators moved from separate deployables to one: mixed versions during
upgrade, rollback and the old deployables' retirement are absent. No kept
state can be judged, so application is not authorised: goal fact supported as
design, exit unmet. The next question is the migration design itself.

## What the pair teaches

| | Climbing gym | Istio |
|---|---|---|
| What the units share | A changeable decision, drifted into a defect | A release cadence and a team |
| Move | Give the decision one owner; statements read the charge | Pack the deployables, keep the logical boundaries |
| Where obligations went | Agreement with charges removed by construction; one exception introduced | Version consistency removed; failure isolation and solo rollout dropped with approval |
| Route | Designed apart, judged state by state | Unknown in the evidence: a named gap |
| Stop | Exit met at K3, after two kept states accepted as temporary machinery | Target supported as design; exit unmet |

A shared decision needs an owner, and the route to that owner must be judged
state by state. Units that share only a lifecycle can be packed together, but
the drop in isolation is a trade-off, and a supported target does not
authorise a route no one has designed.
