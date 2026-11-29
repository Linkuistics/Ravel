# The campaign's records

Three plain-text records carry the campaign: the **campaign declaration** (in
Grove, the pass declaration a series brief carries), one **iteration record**
per iteration, and an **acceptance record** for each acceptance. A
**termination block** closes the campaign. They are Markdown sections in the
design's existing artifact — a design document or, in Grove, the brief and
task files. They are not a machine schema, a status file or a session log.
[S §2.6, §5.2, §5.6; process: Records and the agent lens]

Rules for all four:

- **Write each entry when it settles**, not reconstructed at the end.
- **Mark unknown as `unknown`**, with the question that would resolve it. An
  empty cell is not a favourable value.
- **Link stable evidence; do not copy it.** Give obligations, behaviours,
  gaps, variants and decisions stable identities and refer to them by
  identity.
- **Label every evidential claim** as scoped support, judged evidence (with
  assessor) or a named gap (`evidence.md`).
- A presence or link check is useful where available; it cannot establish
  that an entry is true, and its absence blocks nothing.

Superseded alternatives and experiments live in version history. The worked
examples (`example-*.md`) show these records filled in, condensed.

## Campaign declaration

Write before generating any alternative (`campaign.md`).

```markdown
## Decomposition campaign: <goal in one line>

| Declaration | Content |
|---|---|
| Goal and scope | Requested outcome; affected responsibilities and composition; what is out of scope |
| Required behaviour | Outcomes, failure cases, invariants, compatibility and resource constraints — each with owner and evidence |
| Design freedom | Incidental choices that may change; unknowns; proposed requirement revisions (kept apart from approved ones) |
| Comparison scenarios | Normal, failing and independent-change scenarios; source, author, limits; who challenged them |
| Mode and selection rule | Risk-led / set-based / bounded search, and why the available judge supports it; recurring-burden rows with better/equal/worse meaning and evidence standard; decision owner for crossing trade-offs |
| Judgement | Judge per verdict, observation surface, evidence scope, disagreement handling, tripwires; who records verdicts |
| Joint evidence | Per row and consuming claim: permitted evidence kind (scoped support / judged / gap), premises, dependencies, acquisition limits |
| Investment | Hard ceilings for D, P, E, X, RC with units; calendar and disruption limits; U horizon; owners; stopping/recovery allocations; current spend snapshot |
| Comparison scope | Campaign reference; current baseline units and shared obligations; regroup nomination rule and extent; searched and unsearched scope; scope challenger; carried gaps |
| Iteration boundary | Allowed move extent; coherent result to judge; evidence required there; per-iteration spend limit; R, F, N |
| Exit and bound | Externally inspectable exit fact; iteration cap; total judgement-attempt limit; action at the bound |

Frame revision: <n> — <date or change id>, <what changed and who authorised it>
Contract owner: <name/role>   Decision owner: <name/role>
Campaign reference: <design identity>, <validated | unvalidated>
```

A frame revision appends a line and triggers rejudgement of the reference and
survivors; it never deletes the earlier frame.

## Iteration record

One per iteration, headed by its number and frame revision (`iteration.md`).

```markdown
### Iteration <k> (frame revision <n>)

**Boundary.** Baseline: <identity> (<retained selection | unvalidated reference>).
Concern: <entanglement statement or missing decision>. Permitted moves: <…>.
Verdict point: <…>. Declared R/F/N: <r>/<f>/<n>; spend limit: <…>.

**Selection.** Candidates considered with consequences; ranking reason and
tie-breaker; carried gaps budgeted first: <gap ids or none>.

**Comparison record.**
| Variant | Mechanism · delivery · unit | Route (catalogue entry id@revision, or synthesis/independent) | Registered under N | Disposition | Reason / reopen condition |
|---|---|---|---|---|---|
| B0 | baseline | — | free | … | … |

Catalogue use: kinds opened in order; question key@revision, answer, evidence;
cards read (R), entries read (F); owed family (regroup, deliveries) and
reservations; unread scope and cursors. Spent/remaining R/F/N.

**Obligation accounting.** Per obligation id: statement, class, owner before →
after, disposition (unchanged / introduced / removed / moved / dropped), evidence.

**Frame.** Candidates as columns, scenarios and obligation ids as rows; each
cell's evidence kind or `unknown`.

**Verdicts.** Per judged candidate:
- Behaviour: supported / failed / undetermined — scope, evidence kind, judge,
  coverage-map link, uncovered cases.
- Improvement vs <baseline>: supported / failed / undetermined — rows, evidence,
  investment check against ceilings (spend snapshot <…>).
- Improvement vs campaign reference (when an exit is claimed): …
Required-comparison completeness: complete on declared scope / incomplete — <items>.
Preference: dominance, equality, incomparability or undetermined, with row witnesses.

**Disposition.** <changed choice | fresh retention | rejection | exploratory |
observation only | unclosed>; retained selection: <id>; incumbent: <id or none>;
operational base (existing systems): <id>. Acceptances: <record ids or none>.
Witnesses recorded: <ids or none>.

**Spend.** Iterations used <i>/<cap>; attempts used <a>/<limit>, including
failed or correction attempts; D/P/E/X/RC spent; remaining split into
unallocated headroom and reserved work with its purpose; hard-limit authority
for any reserved safe response; closing spend snapshot.

**Catalogue feedback.** Per applied entry: id, substantive revision, source
locator, preconditions met, outcome, counterevidence, scope; feedback note
<submitted to maintainer | local, not submitted>.

**Next.** <continue | reframe | stop> — reason, and the next decision's
specific doubt.
```

Carried gaps are listed under their own heading in the campaign artifact, one
entry per gap with the fields in `evidence.md` ("Carried gaps"), so they survive
the iteration that created them.

## Acceptance record

One per acceptance; link it from the iteration's disposition.

```markdown
#### Acceptance <id>: <trade-off | comparative uncertainty | opportunity loss>

- Decision owner: <name/role>; boundary: iteration <k>; date/change id.
- Selected variant: <identity>; behaviour verdict: supported (<evidence link>).
- What is accepted:
  - trade-off: absent gain or worsened/incomparable rows, affected parties;
  - comparative uncertainty: each gap's id, original frame/baseline/units,
    unread route or missing evidence, stopping reason, possible consequence,
    owner, reopen condition, exit implication; completion
    <fundable | not fundable | undetermined> with completion and refresh
    costs, unallocated headroom versus reserved work, and — if not fundable —
    that continuing needs the owner's prospective revision;
  - opportunity loss: dominating rival and its protected rows, current
    obstacle, reopen condition.
- Rationale and limits.
- Not accepted: no evidence, no verdict change, no spending beyond ceilings.
```

## Termination block

```markdown
### Termination

- Declared goal fact: <supported | failed | undetermined> — evidence.
- Campaign exit: <met | unmet | undetermined> — each preventing condition,
  including comparison gaps and selection disadvantages.
- Retained selection: <id> with current support and limits; incumbent: <id or none>.
- Spent: iterations, judgement attempts (failed/abandoned included), D/P/E/X/RC.
- Retained costs and remaining obligations; open carried gaps.
- Next decision's specific doubt.
```
