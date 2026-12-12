# designing-code-structure-and-interfaces: intended semantics

This record states what the skill `designing-code-structure-and-interfaces` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is any
session that designs or reviews the structure of code. That covers the
interface of a module, coupled code or state, the place of a test seam and the
worth of an abstraction. A review compares each cleanup of the skill with this record. A
change that would make the record false is substantive, and the owner decides
it.

The skill has two files, `SKILL.md` and `references/design-examples.md`. The
cleanup `design-crafts-k104` converted each file by the writing rules, as its
own change. It then added an opening and introduced the three authors,
Linkuistics, Grove and the source keys. It explained the four terms that the
examples reference uses, and it renamed one heading. The section "Names that
changed" lists the renamed words.

The cleanup changed no rule. Its proposal is in `proposals.md`, in the
section "codebase-design".

The owner decided that proposal in the sitting `design-decisions-k106`, and
chose this skill as the home of a new principle. `design-changes-k107`
applied both in the owner's text. The principle is "Treat stored files as an
interface", and the description gained its case of use. The task also changed
the citation of `decision-records` to `recording-decisions`, because the
owner merged the two skills. The integration `design-changes-k209` then
aligned one decision rule of the examples with the new principle.

## Sources

- **The original text.** The snapshot commit `0a294100` holds it, at
  `skills/design/plugins/design/craft/codebase-design/`. The directory holds
  `SKILL.md` and `references/design-examples.md`. That commit is the second
  merge stage's snapshot of DesignSkills.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/codebase-design/` in Grove commit
  `c800d311a541b02237f06b5a9b5ddba4c2993765`. The pack's `README.md` names
  that commit. The move changed nothing in this skill.
- **Upstream.** The skill adapts no text. `plugins/design/PROVENANCE.md`
  maps its source keys to works of John Ousterhout (`O1` to `O5`), Rich
  Hickey (`H1`, `H2`) and Michael Feathers (`F1`, `F2`). The workflow, the
  tables, the deletion test and the dependency categories are a Linkuistics
  synthesis, it states. So are the checklist, the adapter vocabulary and the
  examples. It also keeps an inherited credit to `mattpocock/skills` for the
  exercise of designing twice, with an unverified snapshot. The skill has no
  licence file, and the cleanup changed no provenance text.
- **The new principle.** "Treat stored files as an interface" states in
  general form the policy of the decision record
  `project-data-has-one-naming-grammar` in the Ravel repository. The skill
  and `plugins/design/PROVENANCE.md` name that record. The owner agreed the
  text in `design-decisions-k106`.
- **Dependencies.** The skill names the skills `choosing-design-checks-and-implementing-from-checked-models`,
  `challenging-decisions-during-development` and `recording-decisions`. It names Grove, a tool
  that runs sessions from a tree of task files. It names no Grove command and
  no personal setup.

## Purpose and when the skill applies

The skill applies when the agent designs or reviews the structure of code. It
covers the interface of a module, and code or state whose parts depend on each
other too much. It also covers the places where a test can replace behaviour.
It applies
to code of any size: a function, a class, a package, or a slice of a feature
across several layers.

Its aim has four parts. Interfaces reduce what a caller must know. Internals
separate the concerns that can vary independently. Test seams sit where
behaviour needs substitution. The required behaviour survives, and the agent
accounts for the cost of migration as well as for the result.

The skill also applies when the agent designs files that people or other
tools use directly. Those files are an interface of the system that keeps
them. The description names this case of use.

For a local change, the agent uses only the relevant parts, and a short fix
needs no architecture exercise. A review produces findings, unless the request
asks for edits.

## What the skill makes the agent do

### Keep three questions apart

The skill draws on three authors, and each asks a different question:

- Ousterhout: how much must a caller or a maintainer understand? The evidence
  is interface obligations, information leakage, change amplification and
  obscurity.
- Hickey: which concerns must be understood or changed together? The evidence
  is the entanglement of values, state, policy, timing and implementation
  choices.
- Feathers: where can behaviour be replaced without editing the code at that
  point? The evidence is a seam and the enabling point that selects the
  behaviour.

A convenient interface can hide entangled internals, and independent
internals can impose an awkward protocol on callers. The agent evaluates both.
Tests and points of substitution do not by themselves establish either kind
of simplicity. The workflow and the decision rules are a synthesis by
Linkuistics, not a method that the three authors endorse jointly.

### Use the glossary

The agent uses the glossary's terms consistently, and it keeps a project's
existing domain vocabulary. The glossary defines these terms:

- A **module** is anything with an interface and an implementation.
- An **interface** is everything a caller must know to use a module correctly,
  with its invariants, ordering, failures, configuration, ownership and
  guarantees. A signature alone is not the interface.
- **Depth** is useful behaviour relative to the complexity of the interface.
  The agent assesses obligations, not a ratio of line counts. **Leverage** is
  the benefit to callers, and **locality** is the concentration of change,
  bugs and verification for maintainers.
- **Simplicity** is the independence of concerns, **entanglement** joins
  them, and **ease** is familiarity to one person. The agent records the cost
  of learning separately from structural dependencies.
- A **value** does not change, an **identity** continues across time, and
  **state** is an identity's value at one time. State transitions need
  coordination even with immutable inputs and outputs.
- A **seam** is a point where behaviour can be substituted without editing
  the code there. Its **enabling point** selects the behaviour. A module
  boundary is not automatically a seam. An **adapter** is a concrete
  implementation of an interface at a seam, a role and not a size.

### Apply the principles

- Hide decisions and expose guarantees. The knowledge of representation and
  algorithm has an owner. The semantics of failure, lifetime, ordering and
  consistency stay in the interface, documented or not.
- Treat stored files as an interface. When a system keeps data in files that
  people or other tools use directly, those files are an interface. The
  agent gives each set of such files a short layout spec. The spec states
  where the files live, the grammar of their names, and what each kind of
  file holds, in which format. Another tool can then read and write the files
  from the spec alone. A change to the spec is a change to an interface. The
  code that writes the files stays hidden behind the spec. Files that only the
  system's own code reads need no such spec.
- Apply the deletion test. Imagine the module removed, with its behaviour
  kept. If complexity disappears, the agent inspects whether it was
  redundant. If the work spreads across callers, the module pays for itself.
  The account includes guarantees of compatibility and policy.
- Separate independent concerns, and combine shared knowledge. Decisions or
  invariants justify a group. Counts of files, methods and services decide
  neither depth nor simplicity.
- Separate calculation from changing context. The agent prefers explicit
  values for computation. Necessary state has a clear owner and a contract for its
  transitions. The analysis exposes hidden I/O, ambient context and
  dependencies on time.
- Pull common complexity down into the responsible module, and keep special
  policy above it. Generalise when that simplifies current uses, and defer
  speculative points of variation.
- Explain what the code cannot say. An interface that is hard to explain is a
  reason to reconsider the design, not to omit the explanation.

Two principles have their own sources, and the skill names them. The
deletion test is a Linkuistics heuristic. The principle on stored files comes
from the decision record `project-data-has-one-naming-grammar`. The other
principles apply the works of Ousterhout and Hickey.

When a choice stays unclear, the agent reads `references/design-examples.md`.

### Follow the workflow

1. Establish the obligation: the behaviour, consumers, invariants,
   compatibility, resource limits and deadline. Ask which unknowns could
   change the recommendation, and record the other assumptions.
2. Inspect a real path. Follow one operation and one failure through the
   callers, the implementation and the tests. Cite source locations for
   claims about existing code, and mark the assumptions of a proposal.
3. Assign ownership and write the interface, with normal and failing use. Ask
   who owns state, whether ordering is inherent or imposed by the API, and
   what remains implicit.
4. For consequential choices, design it twice. Compare interfaces or
   arrangements of ownership that differ materially, including the current
   design. Compare depth, entanglement, locality, seams and the costs of
   migration and runtime.
5. Challenge the preference with a failure, an overlap, a repeated call or a
   next change. State a counterexample and the evidence that would reverse the
   decision. Use a focused experiment when that evidence is missing.
6. Make the smallest coherent change. When the request asks for
   implementation, preserve the contract or name the authorised change to it.
   Update callers and documentation together, and verify meaningful outcomes.
   Stop when the task is satisfied, and give deferred work a condition for a
   revisit.

The agent keeps caller burden and internal entanglement as separate
observations, even when one remedy improves both. The skill offers a compact
table of evidence, caller obligation, entangled concerns and consequence.

### Design for testability

- A seam serves a concrete need, with the behaviour to replace and its
  enabling point. Production and test adapters are real variation. A second
  hypothetical implementation is no reason for an extension system.
- Dependencies enter at the responsible composition point. A public caller
  need not assemble every internal dependency.
- The agent prefers values for the results of calculation, because tests can
  inspect them. Where mutation is required, it gets explicit tests of its
  ownership, transitions and concurrent effects.
- Contracts are tested at the appropriate interface, and private seams stay
  private. Behaviours and state combinations determine the coverage.

Before the agent merges a cluster of modules behind one deeper interface, it
establishes that the code shares a responsibility or an invariant. The
dependency category then chooses the verification, and it does not decide the
merge. The skill gives four categories: in-process, local-substitutable,
remote but owned, and true external.

When the agent replaces tests, it moves the externally observable cases to the
deeper interface. It keeps useful algorithmic, property, concurrency and
regression coverage at meaningful internal interfaces. It removes redundant
assertions that are coupled to the implementation only after it accounts for
their behavioural protection.

### Review and report

The agent marks each applicable item of the review checklist as supported,
unresolved or an accepted trade-off. It attaches evidence to consequential
judgements. The checklist has nine items.

The report gives the recommendation, the evidence, the alternatives and the
costs, then the verification and the remaining uncertainty. A finding gives
the location, the consequence and the smallest useful correction. The agent
reports when no material issue is supported.

### Use the other skills

- `choosing-design-checks-and-implementing-from-checked-models` decides whether a property warrants a model.
- `challenging-decisions-during-development` gives independent adversarial review, under its
  own trigger and rules. Parallel design explorations do not replace it.
- `recording-decisions` covers a durable design decision that needs an ADR.
- In a Grove session, Grove's skills own the session procedures, the artifact
  formats and the review scheduling. The agent fits the design evidence into
  the artifact that Grove requires.

### Use the examples

`references/design-examples.md` holds seven decision rules for tensions
between principles. It holds four worked cases, each with a situation, a
candidate and a counterexample. The cases are a report that reads live state,
an error that callers need not handle, a long cohesive parser and a tool near
retirement. It
also holds seven diagnostic patterns, which are prompts for inspection, not
automatic findings.

The decision rule on information hiding hides the layouts of storage that only
the system's own code reads. It sends files that people or other tools use
directly to the principle on stored files, which gives them a layout spec. The
review `design-changes-k208` found that the rule hid every storage layout, in
conflict with the principle. `design-changes-k209` limited the rule to
private storage, as the owner's question on the principle stated.

## What the skill forbids

- Edits in a review, unless the request asks for them.
- A claim that tests or points of substitution establish either kind of
  simplicity.
- A judgement of depth or simplicity from counts of files, methods, services
  or lines.
- Unfamiliarity or brevity taken as evidence of complexity or simplicity.
- An extension system for a second hypothetical implementation.
- Public exposure of private seams.
- Removal of tests that protect behaviour before their protection is
  accounted for.
- In a Grove session, a second report with a competing format.
- A larger invented future to justify abstraction, in the examples.

## What the skill leaves the agent free to do

- Use only the relevant parts for a local change.
- Do a short fix without an architecture exercise. The skill says that a
  short fix does not need one. It does not forbid one.
- Keep the current design, when that is reasonable. The examples call a sound
  existing design a valid outcome.
- Keep a short adapter that carries a real contract.
- Keep focused tests of a meaningful internal module beside public contract
  tests.
- Run parallel design explorations, when they are warranted.
- The skill adds no required number of agents, no review gate and no step
  with a formal model.

## Reasons that the skill gives

- A convenient interface can hide entangled internals.
- Removing documentation removes no obligation.
- A difficult explanation of an interface signals a design problem.
- Tests can inspect a returned value without reconstructing shared mutation.
- Absorbing a module does not make every test of it waste.
- An immutable wrapper or an immutable snapshot proves no guarantee of
  acquisition or consistency, in the examples.

## Names that changed

The conversion and the cleanup replaced these words. Each later name has the
meaning of the earlier one.

| Original name | Name now | Where |
|---|---|---|
| "reduce caller knowledge" | "reduce what a caller must know" | the opening |
| "tier-spanning slice" | "a slice of a feature that crosses several layers of a system" | the opening |
| "Use the relevant checks" | "use the relevant parts of this skill" | the opening |
| "conceal" | "hide" | "Three distinct contributions" |
| "it earns its keep" | "the module pays for itself" | "The deletion test" |
| "confirm", "check whether" | "verify", "verify whether" | the examples reference |
| "tradeoffs" | "trade-offs" | both files, with two headings |
| "name its authorised change" | "name the change to it that someone authorised" | the workflow, step 6 |
| "Deepening a cluster" | "Merging a cluster of modules into a deeper module" | the heading |
| "Composition with other skills" | "How this skill works with other skills" | the heading |
| "Parallel design exploration" | "Design explorations that run in parallel" | the same section |
| "required agent count" | "required number of agents" | the same section |
| "Every caller checks whether a job is active" | "Every caller asks whether a job is active" | the examples reference |

## Open points

- **Two conditions in the description.** The third sentence of the
  description says "the files that other tools use directly". The principle
  and the last case of use say "files that people or other tools use
  directly". The owner agreed the description as it stands. The review
  `design-changes-k208` judged the difference a summary inconsistency, not a
  defect. The whole description still selects the skill for files that only
  people use, and the body states the rule. So the text stays as the owner
  agreed it.
- **A long sentence in the description.** The last sentence of the
  description has 26 words, over the limit of 20 for an instruction. The
  owner agreed the text word for word, so it keeps its length.
- **Grove in a craft skill.** The skill names Grove in one paragraph. The
  record `skills-are-layered-by-subject` forbids a Grove reference in the
  general skills of the communication, process and engineering folders. It
  says nothing of the design folder's craft skills.
- **Dependency categories that overlap.** The table of the four categories
  lets one dependency fit two rows. An owned remote service or a third-party
  service can also have a local stand-in. The skill does not say whether the
  two strategies combine or which row decides. Each row keeps its own rule of
  verification.

## Pinned wording

No conformance manifest pins a phrase of this skill. The process manifest's
row `spec-format-cites-designing-code-structure-and-interfaces-with-fallback` pins a phrase of
`writing-specs/spec-format.md`, not of this skill. The design manifest's row
`design-cites-designing-code-structure-and-interfaces-with-fallback` pins a phrase of
`grove-design/SKILL.md`.
