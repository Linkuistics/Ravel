# writing-code-walkthroughs: intended semantics

This record states what the craft skill `writing-code-walkthroughs` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is a session of any kind that writes or revises a code walkthrough.
A review compares each cleanup of the skill with this record. A change that
would make the record false is substantive, and the owner decides it.

The record describes the skill after the cleanup of `editorial-skills-k77`.
The proposals for the skill are in `proposals.md` beside this record, and the
record does not describe them.

## Sources

- **The original text.** The snapshot commit `bfe85a9e` on `main` holds it,
  at `packs/writing/plugins/writing/craft/writing-code-walkthroughs/SKILL.md`.
  That commit holds the trunk of the WritingSkills repository at commit
  `c15934c3`, unchanged.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/writing-code-walkthroughs/` in Grove commit
  `31ec9117c9dacfe993e80313addd432f2930d679`.
- **Upstream.** The skill adapts no upstream prose. It cites published
  sources on instruction, program comprehension, literate programming and
  documentation style. The pack's `plugins/writing/PROVENANCE.md` records
  them and their limits.
- **Changes before this cleanup.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `editorial-skills-k77`
  converted the text by the writing rules, in its own commit. The conversion
  split the second sentence of the description in the front matter into two
  sentences, and it added the words "It applies". Question 9 of
  `review-method-k29` counts a changed description as substantive. So
  `editorial-skills-k127` restored the snapshot description, and a proposal
  puts the split to the owner. The checker reports `long-sentence` for the
  second sentence of the restored description. No marker accepts a finding
  in front matter.
- **Evaluation.** The record `behavioral-acceptance-is-closed-unmet` in this
  folder's `docs/adr/` closes the behavioural acceptance of the skill as
  unmet. The evaluation in `docs/evaluations/writing-code-walkthroughs/` ran
  against the original text. This cleanup leaves both as they are.

## Purpose and when the skill applies

The skill makes the agent write a code walkthrough: an explanation of an
existing codebase for a defined audience, in Markdown. The explanation
follows the order of concepts. The source inventory, the fragments and the
verification keep the source exact, independently of that order.

A session applies the skill when it creates or revises such a walkthrough,
for a Markdown book or a guide to a subsystem. The skill applies especially
when a bounded corpus of source must be covered completely, or reproduced
exactly from explained fragments.

The method scales down. An orientation keeps the contracts for intake,
evidence, order, prose and review, and it omits the exact-source fragments. A
complete-source walkthrough puts every production byte in the fragment graph,
and its final verification proves the reconstruction.

## What the skill makes the agent do

### The authoring contract

- The agent completes the intake before it inspects the target.
- It asks exactly one question in each turn, and it records the answer before
  it continues.
- A broad answer does not settle a narrower field. The agent asks the
  follow-up that freezes each field.
- The intake has eight fields: target, authoritative source, corpus
  stability, audience, depth, output and walk-away behaviour, style, and
  assurance. Each field has the questions that the skill lists.
- The agent does not ask the user to design the chapter sequence before the
  evidence is known.
- The agent freezes the answers as an authoring contract. The contract holds
  the eight fields, the policy for source changes and the acceptance checks.
- A later change of scope is a change of the contract, not an informal
  addition.

### The evidence inventory

- The agent makes an exact inventory of the authoritative manifests and
  production files. It records paths relative to the repository, and the
  revision or digest that freezes their bytes.
- It keeps the material for evidence only and the excluded material
  explicit. So tests, models and examples cannot silently become claimed
  coverage.
- It uses the strongest evidence for each technical claim. Production source
  and manifests support implemented behaviour and dependency versions. Tests
  and formal models support exercised cases and stated invariants.
- The repository's architecture, specifications and decision records support
  intent. Official documentation of a dependency supports behaviour of a
  framework that depends on its version. External research serves only
  decisions about writing and communication.
- For a large walkthrough, the agent keeps a claim ledger. Each entry holds a
  claim or invariant, its evidence, its owning section and its method of
  verification.
- The agent marks an unverified claim as `UNVERIFIED`. It never turns an
  inference into a fact about the source.
- The agent extracts the codebase's purpose, vocabulary, public seam,
  representative operations, invariants and effects. It also extracts the
  concurrency boundaries, rollback behaviour, refusals, environmental failures
  and defects. This inventory supplies the concept graph and the review
  briefs.

### The reader order

- The agent builds a dependency graph over the concepts. It chooses a real
  operation that crosses the important boundaries and can serve as a
  low-resolution view of the whole.
- It orders the walkthrough from the whole, to the path, to the parts, in the
  seven steps that the skill lists. The exact sequence adapts to the target.
- The dependencies between concepts and causes decide the reader order.
  Directories, modules and the order of source lines do not.
- For each stage of a worked operation, the agent states five facts. They are
  the production actor, its input and output, and its invariant. They also
  include why the next layer cannot infer that fact, and an adjacent refusal
  or failure fork where it changes the meaning.
- The worked operation ends with the observable state and the returned
  result.
- The agent adds another fully worked operation only when it introduces a
  materially different invariant, boundary, rollback shape or class of
  refusal.

### Exact source with fragments

This contract applies when the requested depth includes complete or
reproducible source coverage.

- The production files stay authoritative. The walkthrough never overwrites
  them.
- Every in-scope file has exactly one root fragment.
- Every fragment has one globally unique identifier that expresses its
  intent, and one definition.
- A fragment stores literal source bytes, with explicit references to child
  fragments at exact insertion points. A reference adds no indentation and no
  transformation.
- Expansion is a pure recursive concatenation. The reference edges decide the
  source order. The order of definitions in the Markdown decides only the
  reader order.
- A planned reference has a syntax that differs from a resolved reference. It
  names the slice, the increment of authoring, that owns it. No planned
  reference stays in the final artifact.
- Every insertion relationship stays legible in raw Markdown, without a
  renderer.
- The agent keeps a fragment ledger with at least the seven fields of the
  skill's table.
- The agent introduces the notation before its first nontrivial use, with one
  small case. The case has a root, one child inserted elsewhere in reader
  order, its recursive expansion and its byte comparison with the real file.

### Each increment coherent

- Before a slice, the agent declares the concepts, fragments, source ranges,
  links and deferred references that it owns.
- After the slice, it takes five steps in order. It expands every root that
  should be complete. It checks the resolved fragments. It compares every
  byte that is not deferred with the source. It checks the slice's headings,
  anchors, links and navigation. It updates the two ledgers.
- Deferred references keep incomplete work explicit. They do not justify a
  final claim of coverage.
- A change of the source should cause a local failure of the equality check,
  not a silent regeneration.

### The prose

- The agent opens each section with a direct claim. It uses the stable
  vocabulary of the codebase. It names the actor for every effect.
- It explains why a boundary exists, not merely which call follows which.
- It tells a deliberate refusal apart from an environmental failure and from
  a defect of the implementation.
- It sets the detail by the audience contract. It explains the unfamiliar
  domain and surprising behaviour of the language or operating system. It
  omits the mechanics that the reader already knows.
- When it introduces a source fragment, it answers five questions in prose.
  They ask why the fragment is here, which actor owns the behaviour and what
  input becomes what output. They also ask which invariant it uses or
  establishes, and its role in the current example.
- It uses direct, short introductions and descriptive headings.

### Local repetition or a link

At each dependency boundary, the agent applies six tests in order: audience,
interaction, independence, local form, artifact and goal. The skill states
each test.

- Under the interaction test, the reader can need a fact of the codebase with
  the current passage, for one causal claim. Then the skill says "If so,
  continue." Otherwise the agent links to it only for useful optional depth.
- A link names its destination and its purpose, and it carries optional
  lookup or depth.
- The current causal claim must not need a chain of links.

### Check before a claim of completeness

- The agent uses deterministic tools for the properties that a machine can
  decide.
- For an exact-source walkthrough, the final validator rejects the seven
  classes of fault that the skill lists.
- A diagnostic names the source file, the first difference, the owning
  fragment and the reference path.
- The agent runs the target repository's own checks as separate evidence. A
  compilation or copied snippets do not prove that the source is equal.
- The agent commissions two independent passes of judgement, a technical
  review and an editorial review, each with its own brief.
- It uses fresh reviewers or fresh review contexts when the environment
  permits. It keeps the two roles distinct.
- It finishes with a walk-away check. Without the custom tools, the source and
  the Markdown explanation stay readable, and every insertion relationship
  stays visible.
- It reports the exact checks and the observed results.
- It claims complete source coverage only when the checks of inventory,
  reachability, coverage and byte equality all pass.
- It claims technical or editorial quality only as far as the matching
  independent review established it.

## What the skill forbids

- Inspecting the target before the intake is complete.
- More than one question in a turn.
- Asking the user to design the chapter sequence before the evidence is
  known.
- Turning an inference into a fact about the source.
- A reader order that follows directories, modules or source lines.
- A walkthrough that overwrites the production files.
- A planned reference in the final artifact.
- A claim of complete coverage, or of quality, beyond what the checks and
  reviews established.

## What the skill leaves the agent free to do

- To adapt the exact chapter sequence to the target.
- To scale the method down to an orientation, without fragments.
- To build a claim ledger only for a large walkthrough.
- To hand off only review briefs, when the environment allows no fresh
  reviewer.

## Reasons that the skill gives

The skill gives its evidence beside each rule, with links. It states the
limits of that evidence. The guidance on worked examples transfers evidence
from teaching settings, and it claims no controlled outcome for walkthroughs.
The prose conventions are conventions, not a guarantee of comprehension.

## Open points

- **Two names for one kind of reference.** The section on fragments says
  "planned reference", and the section on increments says "deferred
  reference". Both name a reference that a later slice resolves. A proposal
  gives them one name.
- **"If so, continue."** The interaction test does not say what "continue"
  leads to. The tests form a numbered list, so the likely reading is the next
  test. A proposal states that reading.
- **The increment steps in an orientation.** An orientation omits the
  exact-source fragments, and the claim ledger is required only for a large
  walkthrough. The steps after each slice still compare every byte that is
  not deferred, and they update both ledgers, with no condition. The walk-away
  check also asks that every insertion relationship stays visible. So one
  reader skips the steps for the records that an orientation does not have.
  Another reader keeps them. The skill does not say which steps and records
  apply when the walkthrough has no fragments or no claim ledger. The
  conflict is inherited from the snapshot. A proposal states one reading.
