# Worked example: a design from a brief

<!-- tc: pending because issue 9 converts this skill when it revises it, by the owner's decision in grove-move-k54 -->

Read this when starting a campaign from a brief, or when a step of
`campaign.md` "Starting from a brief" or `iteration.md` is unclear in practice.
The main case, KWIC, is a failed first decomposition and the redesign that
followed. The contrasting case is a cleaner-looking split whose orchestration
obligations grew. Compare the two before copying either: the question each
answers is whether the new boundary hides a decision or exports coordination.
The two cases also differ in system, behaviour, goal and kind of split, so
the pair is an illustrative analogy, not a controlled near miss. Read the
discriminator from each case's own obligation table; the print service's V1
against its regroup V2, one concern on one system, is the closer
comparison.

**How to read a replay.** Both cases are replays written for this skill. No
source ran this method. Facts from a source carry its locator; roles, bounds,
identifiers, costs, judge outcomes and every observation are the replay's own
and are marked **(replay)** where they could be mistaken for the source's. A
replay is not an application record: it is no evidence that the method works,
and it marks no catalogue entry `exercised`. Record shapes are `records.md`'s,
condensed.

**Sources.** DM — `docs/research/decomposition-moves.md` in the design
pack, with its two surveys DM-A (`decomposition-moves-a.md`) and DM-B
(`decomposition-moves-b.md`); ES — `existing-system-recomposition-a.md`.

## Contents

- Main case: KWIC, from its brief
- Contrasting case: a print service split into workers (invented)
- What the pair teaches

## Main case: KWIC, from its brief

**Source facts.** Parnas's KWIC index takes lines of words and produces every
circular shift of every line in alphabetical order. He contrasts a
decomposition into processing stages that share storage details with modules
that hide line storage and the circular-shift representation; a virtual
representation can then replace materialised shifts behind operations (DM-B,
"Worked changes and rejected first designs"). The first design fixed the order of the shifts, which Parnas
classed as a design error; the repair specifies only that every shift exists,
with a map back to its line (DM-A §2.2 "Interfaces", §2.4). Whether the second
design is easier to understand was, he wrote, "my subjective judgment" (DM-A
§1.1). It is a constructed comparison, not a production post-mortem (DM-B).
Garlan & Shaw later found that this design loses on changes of algorithm and
function (DM-A §1.6).

### Declaration

```markdown
## Decomposition campaign: storage changes to the KWIC index land on one unit

| Declaration | Content |
|---|---|
| Goal and scope | A KWIC design in which each storage-change scenario edits one unit; the index's behaviour only. Out of scope: function changes, implementation |
| Required behaviour | B1 every circular shift of every line appears once; B2 output in alphabetical order; B3 (replay) an empty input or empty line yields no shift. Owner: contract owner |
| Design freedom | Storage layouts; whether shifts are materialised; when sorting happens; the order shifts are produced in before sorting |
| Comparison scenarios | S1 two-line input (normal); S2 empty input and an empty line (failing, replay); C1 change the line storage layout; C2 replace materialised shifts by index pairs. C1–C2 from the source, so author-supplied; a non-author challenged them |
| Mode and selection rule | Set-based: paper designs are cheap to keep open. Rows, lower better, each settled by enumeration over the written candidates: U1 units C1 / C2 edit; U2 units outside an owner that must know the line storage layout; U3 unit-interface crossings to read one character of a shift while sorting |
| Judgement | Behaviour: design support from a non-author replay of S1–S2 through the contracts; improvement: the same judge checks the enumerations. Disagreement stays per claim |
| Joint evidence | U1–U3 scoped support (enumeration); behaviour judged (non-author). U3's time cost is not a row: no execution exists, so it is unknown, not zero |
| Investment | D ≤ 6 h, RC ≤ 2 h; P, E, X = 0 (no implementation authorised); one week |
| Comparison scope | Reference R0: the processing-stage design, unvalidated. No implementation, so no delivery reservations (scope fact) |
| Iteration boundary | Any redesign of the paper design; R/F/N = 3/2/3; spend limit D 4 h, RC 1 h |
| Exit and bound | Exit fact: a behaviour-supported design where C1 and C2 each edit one unit. Cap 2 iterations, 4 judgement attempts; at the bound, stop and report |

Frame revision: 1 — (replay), declared by the decision owner
Contract owner: brief author (replay)   Decision owner: lead designer (replay)
Campaign reference: R0 processing stages, unvalidated
```

**The scenario challenge (replay).** The non-author reviewer proposed C3, "drop
shifts that begin with a noise word", a function change. The contract owner
kept the goal on storage changes and declined C3, so it is recorded as
unsearched scope. The result below therefore says nothing about function
changes, where the source evidence runs the other way.

### The first decomposition, and why it fails the goal

R0 is the first design drawn from the brief: Input, Circular Shift,
Alphabetizing and Output stages run in turn by Master Control, each reading or
writing shared line storage and a shared shift table. It cannot take the
no-change exit (`campaign.md`): a first candidate drawn from a brief must face
a challenger. Replaying C1 over R0's stage descriptions edits all four stages,
which is the evidence that the goal is unmet.

### Iteration 1 (frame revision 1)

**Boundary.** Baseline: R0 (unvalidated reference). Concern: E1 below.
Permitted moves: any redesign. Verdict point: behaviour and improvement for
each registered candidate. Declared R/F/N 3/2/3; spend limit D 4 h, RC 1 h.

**Selection.** E1 — *changing the line storage layout (C1) requires knowing
and editing all four stages, because each reads or writes the shared storage
directly (shared element: the layout; trace: C1 over R0), with consequence:
a four-unit edit where a missed stage misreads lines silently.* C2 lands the
same way on the shift table, so it joins E1 as one concern: shared
representations. E2, R0's fixed shift order, blocks no scenario and ranks
below; its removal is recorded in the accounting. Carried gaps: none.

**Comparison record.**

| Variant | Mechanism · delivery · unit | Route | N | Disposition | Reason / reopen condition |
|---|---|---|---|---|---|
| R0 | baseline | — | free | kept as column | — |
| V1 | hide each representation in one owner · design only · Line Storage, Circular Shift | `hide-a-changeable-decision`@1 | 1 | selected with trade-off | Reopen U3 when a measured crossing cost exists |

Catalogue use: `catalogue/index.md`, primary key `shared-decision` (four
stages know one changeable representation). `kind-shared-decision.md`,
question `shared-decision`@2 answered **yes**: every stage runs in one
program, and the contract owner confirmed the brief states no latency or
availability bound (replay). The catalogue was read at input digest
`4067665d2f9edbbe`. Card files are named by cursors bound to that digest, so a
live record keeps each cursor with the digest; this replay names each card by
its stream position and result instead, which a regeneration does not rename.
Then, one lookup at a time, down the yes stream:

- R1, card 1 of 8, `build-on-the-simpler-mechanism`: not
  nominated; E1 names no pair of fused functions.
- R2, card 2 of 8, `hide-a-changeable-decision`: nominated. Boundary effect:
  the copies are gathered into one owner, which separates nothing, so no
  regroup is owed; no deliveries are owed (scope fact). The owed family is
  {V1}, funded within N, F, D and RC and with three of the four attempts: R0's
  baseline check, V1's possible submission and the closing refresh. V1
  registered (N1) before the full read of
  `catalogue/entry-hide-a-changeable-decision.md` (F1). Preconditions: sites
  named (satisfied); the scenarios vary the representation (satisfied on this
  frame — C3 would fail it); the interface names no layout (satisfied, below);
  only the owner writes (satisfied); authority (satisfied, one designer).
- R3, card 3 of 8, `move-a-decision-into-its-scope-of-control`:
  not nominated; the layout is a representation read in place, not a
  decision computed once and acted on.

Stopped there: no further card met a Choose-when, and a second mechanism
could not be named from the evidence at hand. Unread scope: the yes stream
from card 4 of 8. Spent R 3/3, F 1/2, N 1/3.

**V1 in brief (replay reconstruction of the source's second design).** Line
Storage owns the lines and answers "characters of word w of line l"; Circular
Shift answers "character c of word w of shift s" and "line of shift s", and
promises that every shift exists, in no order; Alphabetizing answers "the i-th
shift in order"; Input and Output use only these operations; Master Control
sequences them.

**Obligation accounting.**

| Id | Obligation | R0 owner | V1 owner | Disposition |
|---|---|---|---|---|
| O1 | Know the line storage layout | all four stages | Line Storage | moved |
| O2 | Know the shift table layout | Circular Shift, Alphabetizing, Output | Circular Shift | moved |
| O3 | Only one party writes the stored lines | every stage, by phase convention | Line Storage | moved |
| O4 | Produce shifts in a fixed order | Circular Shift | none | removed: no required behaviour consumes it; B2 is Alphabetizing's |
| O5 | Keep each owner's abstraction consistent with its representation | none | Line Storage, Circular Shift | introduced |
| O6 | Sequence the phases | Master Control | Master Control | unchanged |
| O7 | Sort the shifts (B2) | Alphabetizing | Alphabetizing | unchanged |

**Frame.**

| Row | R0 | V1 | Evidence |
|---|---|---|---|
| U1 C1 / C2 | 4 / 3 | 1 / 1 | scoped support |
| U2 | 4 | 0 | scoped support |
| U3 | 0 | 2 | scoped support |
| B1–B3 | supported | supported | judged, design support |

**Verdicts.** Attempt 1 judged R0's behaviour; attempt 2 judged V1.

- R0 behaviour: supported on S1–S2 as design support — non-author replay
  (replay); checks owed: a skeleton run of S1–S2.
- V1 behaviour: supported, same scope and judge. Coverage map: B1 → Circular
  Shift's "every shift exists" and Alphabetizing's ordering of all of them;
  B2 → Alphabetizing; B3 → Input and Line Storage holding no line. Same
  checks owed.
- V1 improvement vs R0: **failed**. U1 and U2 gain, but U3 is a demonstrated
  worsening: reading a character during sorting now crosses Circular Shift
  and Line Storage. Investment within ceilings (D 3.5 h, RC 1 h spent).
- Completeness: complete on declared scope — the owed family was assessed,
  no regroup or delivery was owed, and the declined card has its reason.
- Preference: R0 and V1 incomparable, with complete evidence of a gain each
  way (U1–U2 against U3). No dominance, so no witness.

**Disposition.** Changed choice to V1 under acceptance A1 (below): an
authorised selection without improvement credit. Retained selection: V1;
incumbent: none. Witnesses: none.

**Spend.** Iterations 1/2; attempts 2/4, the refresh released because V1's
judgement came last; D 3.5/6 h, RC 1/2 h; no reserved work.

**Catalogue feedback.** `hide-a-changeable-decision`@1: preconditions met on
this frame; outcome judged by design support only; local note, not submitted.
The replay does not mark the entry exercised.

**Next.** Stop. The declared goal fact is supported; improvement cannot be
recovered without a measured U3 cost, which a brief cannot supply. The next
decision's doubt: does the skeleton run confirm B1–B3, and is U3's time cost
material?

```markdown
#### Acceptance A1: trade-off

- Decision owner: lead designer (replay); boundary: iteration 1.
- Selected variant: V1; behaviour verdict: supported (design support).
- What is accepted: U3 worse (two crossings per character read while
  sorting) for U1 and U2 gains; affects whoever runs the index at scale.
- Rationale and limits: change confinement is the goal; U3's time cost is
  unknown, not zero.
- Not accepted: no evidence, no verdict change, no spending beyond ceilings.
```

```markdown
### Termination

- Declared goal fact: supported — V1 confines C1 and C2 to one unit each, with
  behaviour supported as design support.
- Campaign exit: adequacy exit met; improvement exit unmet (improvement
  failed on U3 under trade-off A1). Comparison complete on declared scope.
- Retained selection: V1, design support only; incumbent: none.
- Spent: 1 iteration, 2 attempts, D 3.5 h, RC 1 h.
- Remaining: the skeleton checks for B1–B3; U3's cost; C3 unsearched.
- Next decision's specific doubt: is U3 material at the expected input size?
```

**What would change the outcome.** A frame with function changes such as C3
fails the entry's change-axis precondition: Garlan & Shaw report that this
design loses there, "because the interactions between components in that
solution are wired into the modules themselves" (DM-A §1.6). A measured U3
cost would make
[collapse the layers in the implementation](catalogue/entry-collapse-layers-in-the-implementation.md)
a candidate, which keeps V1's boundaries in the specification; returning to
R0 would not be the recovery. The source's own judgement was the author's, so
this replay's non-author verdicts are the replay's invention.

## Contrasting case: a print service split into workers (invented)

**Invented system, declared as invented.** A photo lab's brief: accept an
order of images, colour-correct them, lay them out on sheets, print, and
notify the customer. Required behaviour: P1 every accepted order prints
exactly once or is refunded; P2 a cancelled order never prints; P3 the
customer is notified after printing. Scenarios: T1 one order (normal); T2 the
printer fails mid-order (failing); T3 colour correction must handle triple
the load without adding capacity to the other stages (the proposer's motive);
T4 change the cancellation rule. Rows: W1 units a cancellation-rule change
edits; W2 parties that must tolerate a duplicate stage message; W3 whether
T3's extra capacity can be added to correction alone (judged). Cap 1
iteration, 3 attempts; R/F/N 0/2/2; D and RC only.

**Reference.** R0, one deployable: an Order Workflow owns order state and
calls Validate, Correct, Layout, Print and Notify modules in turn.

**Iteration 1.** Concern: *scaling correction (T3) requires scaling the whole
deployable, because every stage runs in one process.* No vocabulary kind
fits a capacity need that is not a knowledge or coordination dependency, so it
is recorded **unmapped** and becomes a design question; no catalogue lookup is
made. The proposer's challenger V1, an independent proposal, deploys each stage
as a worker joined by queues, with images held in a shared store: cleaner
boxes, each scalable alone. Registered (N1), local contract written and read
(F1). V1 separates order-state checks from the Workflow, which owes the regroup
counter-move: V2, keep the Workflow with the stages and run correction as a
bounded worker pool inside the one deployable (N2, F2). Before either was
qualified, the owner closed the grouping scope at the Workflow and its
stages, and funded the family {V1, V2}: N 2/2, F 2/2, D and RC for both
contracts and the scope challenge, and all three attempts, one for each
member's possible submission and one for the refresh. A non-author
challenged the scope and found no missed participant; that is RC work, not
an attempt.

**Local-obligation check on V1** (`views.md`). Projecting T1, T2 and T4 onto
each worker:

| Id | Obligation | R0 | V1 | V2 |
|---|---|---|---|---|
| Q1 | Know whether an order is cancelled before printing (P2) | Workflow | every worker, from state it cannot observe | Workflow |
| Q2 | Print once despite redelivery (P1) | Workflow, one call | Print worker, idempotence **unowned** | Workflow |
| Q3 | Notify only after printing (P3) | Workflow order | order across two queues, assumed | Workflow |
| Q4 | Delete intermediate images | Workflow | none: missing decision | Workflow |
| Q5 | Bound the correction backlog | none needed | queue policy | pool's bounded queue, introduced |

V1 moves Q1 to parties that cannot observe it, introduces Q2–Q4 without an
owner, and so grows its orchestration obligations while its boxes look
simpler.

**Verdicts (replay).** V1 behaviour: **undetermined** — P1 and P2 have no
discharging owner, a missing decision that a listed gap does not waive. V1
improvement: failed (W1 1 → 5, W2 0 → 4). V2 behaviour: supported as design
support; improvement vs R0: supported on judged evidence — W1 and W2 equal,
W3 better within one host. V1 is not eligible, so no witness arises. The
comparison is complete: the owed regroup was assessed and the scope
challenged. Attempts 1 (V1) and 2 (V2); V2's judgement came last, so the
refresh was released: attempts 2/3.

**Disposition.** V2 becomes the retained selection and incumbent on explicit
choice. **Stop at the bound:** the goal needs T3's triple load, and whether
one host carries it is unknown. Goal fact undetermined; exit unmet, with the
named check: a capacity measurement on a skeleton.

## What the pair teaches

| | KWIC | Print service |
|---|---|---|
| First design | Stages sharing representations | One deployable, workflow-owned |
| Proposed split | Hides each representation in one owner | Runs each stage as a worker |
| Where obligations went | Moved to owners who can discharge them; one introduced | Moved to parties that cannot observe them; three unowned |
| Verdicts | Behaviour supported; improvement failed on U3, accepted as a trade-off | V1 undetermined and failed; the regroup V2 supported |
| Stop | Adequacy exit, goal fact supported | Bound reached, goal fact undetermined |

The discriminating fact is whether the new boundary hides a decision or
exports coordination. Across the pair it is read from each obligation table,
not from the differing verdicts, which the cases' other differences also
shape; within the print service, V1 and V2 answer one concern on one system,
which makes theirs the closer comparison. A real system shows a related
cost of a stage split, though not its unowned obligations: Prime Video's
stages passed data through storage and hit "a hard scaling limit at around
5% of the expected load", and the same components in one process removed it
(DM-A §2.4; ES §7.4). That report is cited as a finding, not replayed.
