---
name: designing-code-structure-and-interfaces
description: Design or review the structure of code with one vocabulary and principles drawn from Ousterhout, Hickey and Feathers, in any language. It covers modules with simple interfaces, concerns that vary independently, and places where a test can replace behaviour. It also treats the files that other tools use directly as an interface of the system that keeps them. Use when you design or review a module's interface, restructure coupled code or state, or decide where a seam goes. Use also when you judge whether an abstraction pays for itself, make code easier to test, or design files that people or other tools use directly.
harnesses: [any]
---

# Codebase Design

This skill applies when you design or review the structure of code. It covers
the interface of a module, and code or state whose parts depend on each other
too much. It also covers the places where a test can replace behaviour. It
gives one vocabulary and a set of principles for a design or a review.

The aim is this. Design modules whose interfaces reduce what a caller must know, and whose
internals separate concerns that can vary independently. Place test seams
where behaviour actually needs substitution. Preserve the required behaviour.
Account for the cost of migration as well as for the resulting design.

The skill's terms apply to code of any size. That can be a function, a class,
a package, or a slice of a feature that crosses several layers of a system. For a local
change, use the relevant parts of this skill. A short fix
does not need an architecture exercise. A review produces findings, unless the
request asks for edits.

## Three distinct contributions

The skill draws on three authors. John Ousterhout writes on software design,
Rich Hickey on simplicity, and Michael Feathers on legacy code and its tests.
Each author answers a different design question.

| Source | Design question | Evidence |
|---|---|---|
| **Ousterhout** | How much must a caller or maintainer understand? | Interface obligations, information leakage, change amplification, obscurity. |
| **Hickey** | Which concerns must be understood or changed together? | Entanglement of values, state, policy, timing, and implementation choices. |
| **Feathers** | Where can behaviour be replaced without editing the code at that point? | A seam and the enabling point that selects the behaviour. |

A convenient interface can hide entangled internals. Independent internals can
impose an awkward protocol on callers. Evaluate both. Tests and substitution
points do not by themselves establish either kind of simplicity.

The workflow and the decision rules here are a **Linkuistics synthesis**.
Linkuistics, who maintain this skill, combined the three sources. The result
is not a method that these authors endorse jointly.
[The provenance record](../../PROVENANCE.md#designing-code-structure-and-interfaces) maps the source
keys `O1–O5`, `H1–H2` and `F1–F2`. Each key in parentheses below, such as
`O2`, names a source in that record.

## Glossary

Use these terms consistently, and keep the existing domain vocabulary of a
project.

**Module** — anything with an interface and an implementation. Use this term
when you discuss modularity, whatever the language calls the concrete
construct.

**Interface** — everything a caller must know to use a module correctly:
signatures, invariants, ordering, failures, required configuration, ownership,
and relevant performance or consistency guarantees. A signature alone is not
the interface. **Implementation** — what fulfils that contract. (`O2`)

**Depth** — useful behaviour relative to the complexity of the interface. A
deep module needs comparatively little knowledge from its callers. A shallow
one exposes nearly as much complexity as it hides. Assess obligations, not a
ratio of line counts. (`O2`)

**Leverage** is the benefit to callers. **Locality** is the concentration of
change, bugs and verification for maintainers. (These two terms are
synthesis.)

**Simplicity** — independence of concerns. **Entanglement** — concerns joined
so that reasoning about one needs the others. **Ease** — familiarity or
accessibility to a particular person. Record the cost of learning separately
from structural dependencies. Neither unfamiliarity nor brevity establishes
complexity or simplicity. (`H1`)

**Value** — information that does not change. **Identity** — an entity whose
continuity is modelled across time. **State** — the value associated with an
identity at a particular time. State transitions still need coordination when
their inputs and outputs are immutable. (`H2`)

**Seam** — a point where behaviour can be substituted without editing the code
there. Its **enabling point** selects the behaviour, for example through an
argument or a choice at link time. A module boundary is not automatically a
seam. **Adapter** — a concrete implementation that satisfies an interface at a
seam. It is a role, not a measure of the size of an implementation.
(`F1–F2`. The use of "adapter" is synthesis.)

## Principles

- **Hide decisions, expose guarantees.** Give the knowledge of representation
  and algorithm an owner. Keep the required semantics of failure, lifetime,
  ordering and consistency in the interface. Removing their documentation
  removes no obligation.
- **Treat stored files as an interface.** When a system keeps data in files that people or other tools use directly, those files are an interface of the system. Other tools compose with them, reuse them and integrate through them, without the system's code. So give each set of such files a short layout spec, as a schema states an interchange format. The spec states where the files live, the grammar of their names, and what each kind of file holds, in which format. Another tool then reads and writes the files from the spec alone. Treat a change to the spec as a change to an interface, because other tools rely on it. The spec exposes the guarantees, and the code that writes the files stays hidden, as "Hide decisions, expose guarantees" asks.
- **The deletion test.** Imagine removing a module while you preserve its
  behaviour. If complexity disappears, inspect whether it was redundant. If the
  same work spreads across callers, the module pays for itself. Include the
  guarantees of compatibility and policy in that account. A short adapter may
  carry a real contract.
- **Separate independent concerns, and combine shared knowledge.** Identify the
  decisions or invariants that justify grouping code. Internal composition can
  support a deep external interface. The counts of files, methods and services
  decide neither depth nor simplicity.
- **Separate calculation from changing context.** Prefer explicit values for
  computation. Give necessary state a clear owner and a contract for its
  transitions. During analysis, expose hidden I/O, ambient context and
  dependencies on time.
- **Pull common complexity downward, and keep special policy above it.** Solve
  recurring caller problems in the responsible module. Generalise operations
  when that simplifies current uses. Defer speculative points of variation.
- **Explain what the code cannot say.** Use consistent names, and document the
  semantics that are absent from signatures. An interface that is difficult to
  explain is a reason to reconsider the design, not to omit the explanation.

Two rules have their own sources. The deletion test is a retained
Linkuistics heuristic. "Treat stored files as an interface" states in general
form the policy of the decision record `project-data-has-one-naming-grammar`
in the Ravel repository. The other rules apply `O1–O5` and `H1–H2`. For
worked applications, counterexamples and longer
trade-offs, read [Design examples](references/design-examples.md) when the
choice remains unclear.

## Workflow and questions

1. **Establish the obligation.** State the requested behaviour, consumers,
   invariants, compatibility needs, resource limits and deadline. Ask which
   unknown answers could change the recommendation. Record the other
   assumptions.
2. **Inspect a real path.** Follow one representative operation and one
   failure through the callers, the implementation and the tests. Cite source
   locations for claims about existing code. Mark the assumptions of a proposal
   as such. Ask what must change together, and what knowledge a caller must
   reconstruct.
3. **Assign ownership and write the interface.** Name the responsibility and
   the hidden decisions of each module. Sketch normal use and failing use. Ask
   who owns state, whether ordering is inherent or imposed by the API, and what
   remains implicit.
4. **Design it twice for consequential choices.** Compare interfaces or
   ownership arrangements that differ materially. Include keeping the current
   design, when that is reasonable. Try different priorities: the common
   caller, minimal obligations, actual variation, or a required test seam.
   Compare depth, entanglement, locality, seam placement, and the costs of
   migration and runtime. (`O2`)
5. **Challenge the preference.** Try a relevant failure, overlap, repeated call
   or plausible next change. State a counterexample, and the evidence that
   would reverse the decision. When that evidence is missing, use a focused
   experiment.
6. **Make the smallest coherent change.** When the request asks for
   implementation, preserve the contract, or name the change to it that
   someone authorised. Update
   the affected callers and the documentation together. Verify meaningful
   outcomes. Stop when the task is satisfied. Give deferred work a concrete
   condition for a revisit.

Keep caller burden and internal entanglement as separate observations, even
when the same remedy improves both. A useful compact record is:

| Evidence | Caller obligation | Entangled concerns | Consequence |
|---|---|---|---|
| Code, contract, trace, or proposal fact | Knowledge or protocol required | Decisions that cannot vary independently | Failure or change impact |

## Designing for testability

- **Choose a seam for a concrete need.** Show the behaviour that needs
  replacing, and its enabling point. Production adapters and test adapters are
  real variation. Two production implementations are not a prerequisite. A
  second hypothetical implementation is not a reason to add an extension
  system.
- **Accept dependencies at the responsible composition point.** An operation
  that receives a gateway or a clock can be exercised with controlled
  behaviour. A public caller need not assemble every internal dependency.
- **Prefer values for calculation results.** Tests can inspect a returned
  result without reconstructing shared mutation. Where mutation is required,
  test its ownership, its transitions and its concurrent effects explicitly.
- **Test contracts at the appropriate interface.** Keep private seams private.
  Focused tests of a meaningful internal module can coexist with public
  contract tests. Fewer entry points may reduce setup. Behaviours and state
  combinations still determine the coverage that is needed.

### Merging a cluster of modules into a deeper module

Deepening a cluster means merging a group of related modules behind one deeper
interface. First establish that the code shares a responsibility or an
invariant. Then use the dependency category to choose the verification. The category does not
decide whether to merge the modules.

| Dependency category | Test strategy |
|---|---|
| **In-process**: computation or memory, no I/O | Exercise the contract directly. Examine the assumptions about shared state and ordering. |
| **Local-substitutable**: a local stand-in exists | Use an internal seam where substitution is needed. Verify the contract of the real adapter as well as the stand-in. |
| **Remote but owned**: your own network services | Exercise consumer behaviour with a controlled adapter. Exercise transport and protocol behaviour with integration tests. |
| **True external**: a third-party service | Control the relevant outcomes through an adapter. Verify external assumptions with suitable contract or integration checks. <!-- tc: depart synonym-rotation because a contract or integration check names a kind of test, and verify names the act --> |

**Preserve useful coverage when you replace tests.** Move the externally
observable cases to the deepened interface. Retain useful algorithmic,
property, concurrency and regression coverage at meaningful internal
interfaces. Remove redundant assertions that are coupled to the
implementation, after you account for their behavioural protection. Absorbing
a module does not make every test of it waste.

## Review checklist

Mark each applicable item as supported, unresolved or an accepted trade-off.
Attach evidence to consequential judgements.

- Required behaviour and invariants hold, including material failure cases.
- Each module owns identifiable decisions, and shared implementation knowledge
  is accounted for.
- Normal and failing callers can use the documented interface correctly.
- State owners, implicit I/O, ordering, and time dependencies were examined.
- Claimed simplification identifies the dependencies removed and the costs
  introduced.
- Seams have concrete substitution needs and enabling points.
- Plausible change impact and migration cost support the chosen scope.
- Alternatives and a reversal condition support consequential decisions.
- Existing useful coverage survives, and verification limits are explicit.

Report the recommendation, the evidence, the alternatives and the costs, then
the verification and the remaining uncertainty. For a finding, include the
location, the consequence and the smallest useful correction. Report when no
material issue is supported.

## How this skill works with other skills

Use `choosing-design-checks-and-implementing-from-checked-models` when you decide whether a property warrants a
model. Use `challenging-decisions-during-development` for independent adversarial review,
under its own trigger and coordination rules. Design explorations that run in
parallel, when they are warranted, compare alternatives. They do not replace
that review. This skill adds no required number of agents, no review gate and
no step with a formal model.

Use `recording-decisions` when a durable design decision needs an ADR, a
decision record. Grove is a tool that runs sessions from a tree of task files.
In a Grove session, Grove's skills own the session procedures, the artifact
formats and the review scheduling. Fit the design evidence into the artifact
that Grove requires. Do
not add a second report with a competing format.
