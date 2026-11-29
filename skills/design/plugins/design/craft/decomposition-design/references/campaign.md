# The campaign: declare, choose a mode, stop

A **campaign** is the bounded application of this method to one stated goal.
An **iteration** is one coherent candidate increment ending at a declared
judgement boundary, including any bounded correction and rejudgement within
it. Several edits may implement one increment. An eliminated option or useful
observation is information progress, not design improvement.

## Contents

- Declare before generating alternatives
- Retain the campaign reference
- The no-change-needed exit for an existing design
- Choose a mode
- Starting from a brief
- Progress, size and the split/regroup criteria
- The three-part stop and the termination record
- Running it in Grove or standalone

## Declare before generating alternatives

**New synthesis** from [S §5.2 steps 0 and 7; DI §10.3, §12]. Write the
campaign declaration (`records.md`) in the owning brief or design artifact
**before** any alternative exists. Its rows are: goal and scope; required
behaviour with owners and evidence; design freedom; comparison scenarios; mode
and selection rule; judgement; joint evidence; investment; comparison scope;
iteration boundary; exit and bound. `records.md` states what makes each usable.

Four of them decide whether the campaign can be judged at all:

- **Scenarios.** Fix normal, failing and independent-change scenarios, with
  source, author and limits. For a design from a brief, prefer an
  independently supplied set. Otherwise label them author-supplied and have a
  non-author challenge them; do not rename them independent.
- **Recurring-burden rows.** Fix each row's meaning, which direction is better,
  and the evidence standard that settles it (`evidence.md`). Unlike rows are
  never summed or weighted.
- **Investment ceilings.** Before generation, fix hard dimensional ceilings for
  one-off work: **D** discovery and decision (including catalogue navigation
  and writing local contracts), **P** production, **E** equivalence, **X**
  transition, **RC** review and coordination. Keep calendar time and
  disruption separate, and **U** upkeep as a recurring row over a stated
  horizon. A missing limit is unknown, not infinite; declare zero where zero is
  required. Brief-only work normally incurs D and RC alone.
- **Bounds.** A numeric iteration cap and a total judgement-attempt limit that
  counts baseline checks, corrections and investment refreshes; per-iteration
  **R** routing reads, **F** full-entry reads and **N** challenger
  registrations for the catalogue; a per-iteration spend limit. Stop new work
  at the first exhausted bound.

When an implementation constrains the design, call the existing-system path
(`existing-system.md`, "Before declaration") for behaviour classification and
preservation scope **before** fixing this frame.

A discovered requirement or scenario is legitimate new evidence: version the
frame and rejudge the retained selection, reference and surviving candidates
against it, spending the same bounds. Never silently replace the scenario a
candidate failed on. An approved requirement revision creates a new comparison
baseline; it is not a simplification credit, and approval of behaviour does
not restart or extend the campaign. [process: Authority, scope and vocabulary]

Before each iteration, record its baseline (the retained selection, or an
explicitly unvalidated reference), selected concern, permitted moves and
verdict point within the declared limits. New information may justify a later
boundary; it cannot extend the current one once results look favourable. No
universal iteration count exists; the chosen number is judgement.

## Retain the campaign reference

Before the first change, fix the **campaign reference**: the pre-existing
design, or the first explicit comparison design drawn from a brief. Later
iterations may compare with a later retained selection, but a terminal
improvement claim also needs judgement against this fixed reference. For an
existing system the migration comparison baseline fills this role.

## The no-change-needed exit for an existing design

**New synthesis** from the leave-as-is option in [DI §10.3, §12]. Before the
first iteration on a pre-existing design, the declared judge checks the
baseline against required behaviour and the exit:

- Both supported on the declared scope → stop with **no change needed**.
  Record adequacy and retained costs; claim no improvement.
- Evidence missing → spend a declared judgement attempt on the named check, or
  stop **undetermined** with a precise handoff.
- Evidence shows an unmet goal or a missing design decision → enter redesign.
  Missing evidence alone is not that decision.

A first candidate drawn from a brief cannot take this exit. The exit cannot be
reused later to forget accepted gaps; resuming a campaign reads them first.

## Choose a mode

**New synthesis; mode effectiveness is a hypothesis — untested.** [S §5.3]

| Mode | Choose when | One iteration delivers | Safeguard |
|---|---|---|---|
| Risk-led | One uncertainty blocks the goal or would reverse a consequential choice | A discriminating observation and, if supported, a revised candidate | Declare the uncertainty and its consequences first; easy observations cannot choose the target |
| Set-based | Commitment is costly and credible alternatives can stay open | A smaller supported set, or a justified choice in one frame | Bound the set and the comparison effort; eliminate on recorded constraints or evidence, not style |
| Bounded candidate search | Executable or modelled checks can discriminate the candidate changes | Checked candidates within the declared search domain | Checks must cover the changed obligations; unmodelled behaviour and improvement still need judgement |

Default to risk-led when a blocking uncertainty is known; set-based when the
problem is premature commitment. One executable property does not make the
whole design suitable for search. A mode change records why the judge or
question changed and keeps the cap and history. Incremental modification,
component replacement and whole-system replacement are transformation choices
within a mode, not further modes.

## Starting from a brief

**New synthesis** adopting [S §5.5].

1. Classify each promise in the brief: required outcome, external
   compatibility, incidental design choice, or proposed revision. Mark
   ambiguities and who has authority over them.
2. Freeze the initial scenarios and judging frame.
3. Draw the smallest candidate that explains a complete normal and failing
   path: responsibilities, state owners, contracts and composition. Record
   absent decisions explicitly. This is a hypothesis to inspect, not a
   settlement of boundaries.
4. Use problem-side views (`views.md`): control, shared phenomena, data
   creation and use, coordination. History, runtime traces and code
   dependencies are unavailable, not zero; do not invent them.
5. If the brief forces a coupling, demonstrate the requirement interaction and
   propose the requirement change separately. Without approval compare only
   designs that keep the promise.

Before claiming the exit, this candidate must face at least one materially
different challenger (or stop **unmet** with evidence that none is feasible),
and the declared non-author must challenge the scenarios and judge. The
behaviour verdict for a brief is **design support** for realisability and
contract fidelity: it names the executable or modelled checks still owed.
Reach an executable skeleton or focused model when it answers the next
consequential question. Worked: `example-from-a-brief.md`.

## Progress, size and the split/regroup criteria

**Sourced recommendation** to measure the next change or check [S §5.4;
DI §11–12]; **new synthesis** for the decision policy.

Record the units, interfaces, assumptions and state needed for the same
change or check before and after. Keep observed execution cost, predicted
footprint and subjective burden apart. Report size and component count beside
structural measures so a denominator change cannot pass as a gain.

- **Split** when a decision has a coherent owner and a useful independent axis
  of change or check, the interface hides more reasoning than it exports, and
  the composition can discharge its assumptions.
- **Stop splitting, or regroup,** when callers inherit the invariant,
  interfaces approach the complexity they hide, parts synchronise on nearly
  every action, or a normal change needs them read and edited together.
  Co-change, common release or common security scope suggest regrouping; they
  do not prove it. Revisit representation, invariants or coordination before
  accepting a merely finer partition. [S §5.4]

Track the largest **observed** coupled cluster for the chosen scenarios and
the obligations forming its joint extent. A call-graph cycle can locate one; a
graph cannot show that its contracts permit separate reasoning. That joint
extent predicts design burden is a **hypothesis — untested**.

Declare tripwires up front: more units with more caller knowledge, singleton
forwarding chains, shifted shared state, new cycles, greater per-unit overhead,
repeated reversal. A tripwire triggers inspection and may defeat an
improvement claim; zero tripwires is not success. [DI §11]

## The three-part stop and the termination record

**New synthesis** from [DI §12].

1. Test the declared exit on the supported design.
2. Enforce the predeclared bound: iterations, judgement attempts, spend.
3. If the bound arrives first, report that honestly.

At a plateau, or a return to an earlier ownership or representation
arrangement, change the question, evidence or mechanism within the remaining
bound, or escalate. Do not call a plateau an optimum. Repeating an option
needs new evidence and its recorded reopen condition. Changing mode or label
does not reset the cap.

Every candidate submitted to boundary judgement spends one attempt, including
failed or abandoned submissions, correction rejudgements and rechecks after a
frame revision. At a numeric bound, record unmet work; only an explicit
campaign-owner decision authorises more, carrying spend forward and stating
the changed bound and its reason.

Exit outcomes and the gaps that decide them are in `evidence.md` ("Exit").
The termination block in `records.md` records the declared goal fact and the
campaign exit separately; each worked example (`example-*.md`) ends on one. Passing tests, an empty review, activity counts and
the author's satisfaction substitute for neither.

## Running it in Grove or standalone

**New synthesis** applying Grove's pass-series and iteration-reuses-the-
existing-species decisions (`docs/specs/pass-series.md`,
`docs/adr/iteration-reuses-the-existing-species.md`).

- **In Grove**, a campaign that declares repetition is a pass series; one
  iteration is one pass. The series brief carries the step kinds, the exit, the
  numeric pass cap and the stop-at-cap action, and names the verdict recorder
  after any review whose evidence the verdict needs. For design-only work that
  is a closing `design` step, or `integrate-review-design` when findings need
  integration. A correction repairs the same increment and spends judgement
  attempts, not a new pass. `review-design` produces findings only; no
  findings supports neither verdict. The method adds no kind, driver state,
  status file or scheduler.
- **Outside Grove**, put the same declarations and evidence in the existing
  design document and use ordinary version history. No `.grove` tree is
  needed.

In both, artifacts describe decisions and evidence, not task lifecycle, and an
executable tool never decides whether the design improved.
