---
name: decomposition-design
description: An experimental bounded redesign campaign that changes the decisions keeping a system's parts from being understood, changed or checked separately — declared scenarios and bounds, next-entanglement selection, materially different alternatives from a strategy catalogue, two separate verdicts, existing-system transition and obligation-carrying views. Use when creating or iterating a decomposition, redesigning from a brief, recomposing an existing system, or when an entanglement blocks a requested change or a separate check.
harnesses: [any]
---

<!-- tc: pending because issue 9 converts this skill when it revises it, by the owner's decision in grove-move-k54 -->

# Decomposition design

Make a requested system easier to change and check by changing the decisions
that stop its parts from being reasoned about separately. Responsibility,
representation, algorithm, state ownership, interface, dependency and
coordination are all design variables; a boundary drawing alone is not the
method. **Required behaviour stays the reference throughout.**

**Standing.** This is a candidate method authored for trials. The complete loop
is new synthesis that no source tested, and **no part of it is shown effective**.
A smaller file, more components, fewer diagrams or a shorter explanation proves
no improvement. [S §2.2, §2.8, §5]

## When this skill owns the work, and when it does not

Use it when the work needs a succession of entanglement choices, a comparison
of materially different designs, or a target and a migration design kept
together. Use `designing-code-structure-and-interfaces` directly when the boundary or change is already
chosen and its local workflow settles the task; size alone is not the trigger.
If local work exposes a broader choice, bring it here. [process: Skill ownership]

| Question | Owner |
|---|---|
| Per-interface depth, ownership, caller burden, seams | `designing-code-structure-and-interfaces` |
| Whether a formal or other discriminating probe earns its cost | `choosing-design-checks-and-implementing-from-checked-models` |
| Base preservation ledger and contract-preserving cleanup | `simplifying-a-repository-while-preserving-its-contracts` |
| Generic notation choice and meaning checks for a diagram | `grove-design` (inside Grove); outside Grove, `discussing-designs-with-diagrams` (`design:discussing-designs-with-diagrams`), and without it the textual contract in `references/views.md` |
| Turning a supported design into independently useful work items | `grove-planning` (inside Grove) |

This skill keeps campaign declaration, target selection, alternatives,
comparison, the two verdicts, comparison completeness, carried gaps and
stopping. It never copies those skills' procedures; it calls them.

## Three roles, not a team size

- **Proposer** supplies alternatives.
- **Judge** challenges their evidence. The proposer cannot supply the only
  evidence for promotion.
- **Contract owner** decides required behaviour; only that owner accepts a
  changed requirement. The **decision owner** chooses between supported
  options and accepts trade-offs.

The method grants no authority to change behaviour, deploy, or replace a
system.

## Load the reference the step needs

Read each reference when its condition holds, not before.

- **Starting a campaign, resuming one, or deciding whether to stop** — read
  `references/campaign.md`. It holds the declaration, the three modes, the
  brief start, the no-change-needed exit, the three-part stop and Grove or
  standalone execution.
- **Running an iteration** — select, generate, compare, apply, take the
  verdicts, close the boundary — read `references/iteration.md`.
- **Choosing a transformation for a selected entanglement** — read
  `references/catalogue/guide.md`, then `references/catalogue/index.md`. The
  guide owns the bounded selection procedure; the iteration owns the choice.
  "No candidate", "unmapped" and "no change" are valid returns.
- **Judging a claim, recording an acceptance, or carrying a gap** — read
  `references/evidence.md`.
- **Writing any campaign record** — read `references/records.md` for the
  campaign declaration, the iteration record and the acceptance record.
- **An existing implementation, persisted state or current consumers constrain
  the design** — read `references/existing-system.md` before declaring, and
  again at generation, before application and at judgement.
- **Selecting, comparing or explaining relationships, or any obligation carries
  ordering, delivery, knowledge, concurrent-writer or partial-failure
  assumptions** — read `references/views.md`, even if no diagram is drawn.
- **Wanting to see a whole campaign, or a step unclear in practice** — read
  the worked example for the situation: `references/example-from-a-brief.md`,
  `references/example-entangled-design.md` or
  `references/example-existing-system.md`. Each pairs a case with a
  contrasting one; compare the pair before copying either. They are replays,
  not evidence that the method works. For a single interface choice rather
  than a campaign, `designing-code-structure-and-interfaces`'s design examples are the closer case.

## What holds at every step

- **Name the quantity when you say "small"**: implementation volume, knowledge
  needed for a change, invariant state, operational responsibility, context
  load or transition extent. A component is any responsibility with a
  contract; it need not be a service, package, class or file.
- **Keep four results apart**: behaviour, improvement against the baseline,
  improvement against the fixed campaign reference, and completeness of the
  required comparison. None stands in for another.
- **Missing evidence is a gap, never clearance.** An unknown cost is not zero;
  an unread rival is not rejected; an unobserved region is not preserved.
- **Bounds are fixed before work and spend without refunds.** Required work is
  funded before discretionary work. Acceptance supplies no evidence and no
  authority to spend beyond a limit.
- **Records are plain text in the design's own artifact**, written as each
  decision settles. No tool, score or status file decides a verdict or exit.
- **Keep reserved trial cases out of examples.** An example drawn from a
  system the trials will redesign teaches the method its own test. Invented
  systems are declared as invented.

## Agent-era claims and their standing

The central claim that LLM-assisted development gains more from small modules
and deep decomposition than human development is **graded in parts, not
established**. Smaller units helping agents is not established; unguided finer
decomposition has documented counterevidence; generating more components
because generation is cheap is unsupported. Decomposition that carries
information an agent lacks is a **hypothesis**. Agents perform named moves
better than unconstrained restructuring in the surveyed tasks (**documented
evidence**, task-level). Cheap production of bounded replacements under strong
oracles has conditional support; cheaper phased transition is a hypothesis;
cheaper stateful whole-system cutover is unsupported. [S §4.1–4.2, §5.6]

Every such adaptation in the references carries one of these labels:
**evidence** (documented, with its scope) or **hypothesis — untested** (for
the trials to test).

## Sources

Citations name files of the design pack, relative to its folder,
`skills/design/` in the `Linkuistics/Ravel` repository. A citation of a path
outside the design pack names it as it was in the `Linkuistics/grove`
repository at commit `a0e7825e`. Grove's own documents are now under `looper/`.
The skill states the rules it needs; the specs are the design record and the
full account of edge cases.

- **S** — `docs/research/decomposition-synthesis-a.md`, the entry to the
  evidence. It cites the surveys, which cite the primary sources.
- **DM** — `docs/research/decomposition-moves.md`, with its surveys
  `decomposition-moves-a.md` and `-b.md`; **DI** —
  `docs/research/design-iteration.md`; **ES** —
  `docs/research/existing-system-recomposition-a.md`; **DR** —
  `docs/research/design-representations-a.md`.
- **process** — `docs/specs/decomposition-process.md`; **existing-system** —
  `docs/specs/decomposition-existing-system.md`; **views** —
  `docs/specs/decomposition-views.md`; **catalogue** —
  `docs/specs/decomposition-catalogue.md`; **origin** —
  `docs/specs/decomposition-origin-evidence.md`.

**Labels.** *Sourced recommendation* adopts a finding reported in S or a
survey, with that source's limits. *New synthesis* is a method decision
joining or modifying findings. *Hypothesis* is a benefit trials must
establish. A commissioned agreement between surveys is not independent
support.
