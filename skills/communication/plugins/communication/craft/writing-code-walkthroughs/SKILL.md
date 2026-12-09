---
name: writing-code-walkthroughs
description: Concept-ordered, source-exact code walkthrough authoring for Markdown books and subsystem guides. Use when creating or revising a walkthrough of an existing codebase for a defined audience. It applies especially when a bounded source corpus must be covered completely or reproduced exactly from explained fragments.
harnesses: [any]
---

# Writing code walkthroughs

A code walkthrough explains an existing codebase to a defined audience, in an
order chosen for the reader. It is a checked projection of the authoritative
codebase into that reader order. Its explanation follows the dependencies
between concepts. Its source inventory, its fragments and its verification keep
the source exact, independently of that order.

The method scales down. For an orientation, keep the contracts for intake,
evidence, order, prose and review. Omit the exact-source fragments. For a
complete-source walkthrough, every production byte belongs to the fragment
graph, and the final verification proves the reconstruction.

A fragment is a named block of literal source inside the walkthrough's
Markdown. A fragment can refer to other fragments. The expansion of the
fragments rebuilds each source file. "Own exact source with fragments" below
gives the rules.

> **Provenance.** This method combines evidence from four fields: program
> comprehension, instruction, literate programming and developer
> documentation. The pack's provenance file,
> [`../../PROVENANCE.md`](../../PROVENANCE.md#writing-code-walkthroughs),
> records the adopted sources and their limits.

## Establish the authoring contract

Complete the intake before you inspect the target. The intake asks the user
one question for each field below. Ask exactly one question in each turn.
Record its answer before you continue. A broad answer does not settle a
narrower field. Ask the follow-up that freezes each field below.

1. **Target:** Which repository, package, executable or bounded subsystem is
   the walkthrough about? Which boundaries of the subsystem are in scope?
2. **Authoritative source:** Which manifests and production files are
   included? Classify each of these separately: tests, fixtures, models,
   generated files, examples and dependencies. Each is included source,
   evidence or excluded material.
3. **Corpus stability:** May those bytes change during the writing? If they
   may, which revision, snapshot or other artifact is authoritative? How is a
   change detected?
4. **Audience:** Establish three things separately: proficiency in the
   language, proficiency with systems and tools, and familiarity with the
   target domain.
5. **Depth:** Is the deliverable an orientation, a subsystem explanation,
   complete production-source coverage or another explicit level?
6. **Output and walk-away behaviour:** Which files and Markdown structure are
   required? Which source and prose must stay usable if the tools for
   walkthroughs disappear?
7. **Style:** Freeze the requirements for terminology, prose, citations,
   headings, navigation, repetition and cross-references.
8. **Assurance:** What must deterministic checks prove? Which claims need an
   independent technical review? Which claims need an independent editorial
   review?

Keep the design of the chapter sequence out of the questions to the user until
you have the evidence. Freeze the answers as an authoring contract. The
contract holds the eight fields, the policy for source changes and the
acceptance checks. Treat a later change of scope as a change of the contract,
not as an informal addition.

## Inventory evidence before choosing reader order

Create an exact inventory of the authoritative manifests and production files.
Record their paths relative to the repository, and the revision or digest that
freezes their bytes. Keep the material for evidence only and the excluded
material explicit. Then tests, models and examples cannot silently become
claimed source coverage.

Use the strongest available evidence for each technical claim:

| Claim | Evidence |
|---|---|
| Implemented behaviour and dependency versions | Production source and manifests |
| Exercised cases and stated invariants | Tests and formal models |
| Intent | The repository's architecture, specifications and decision records |
| Behaviour of a framework that depends on its version | The official documentation of the dependency |
| Decisions about writing and communication | External research, which serves these decisions only |

When the walkthrough is large, build a claim ledger. Each entry holds a claim
or invariant, its authoritative evidence, its owning section and its method of
verification. Mark an unverified claim as `UNVERIFIED`. State an inference as an
inference, not as a fact about the source.

Extract these facts from the codebase: its purpose, its vocabulary, its public
seam and its representative operations. The public seam is the interface that
callers use. Extract also its invariants, effects, concurrency boundaries,
rollback behaviour, refusals, environmental failures and defects. This inventory supplies the concept graph and the review briefs.

## Order concepts, then map source into that order

Build a dependency graph over the extracted concepts. Choose a real operation
that crosses the important boundaries. It must be able to serve as a
low-resolution view of the whole. Order the walkthrough from the whole, to the
path, to the parts:

1. Purpose, ownership boundary and observable result.
2. Only the vocabulary and public types that the reader needs to name the
   operation.
3. The complete operation at low resolution, with every major stage present.
4. The public seam and the read path.
5. Mutation decisions, plans, effects, concurrency, rollback and reports,
   along causal dependencies.
6. Interpreters, adapters, reference domains and command-line interfaces,
   after the core model is stable.
7. Cross-cutting invariants and trade-offs, with a return to the opening
   operation at full resolution.

The exact sequence adapts to the target. One rule holds in every case: the
dependencies between concepts and causes decide the reader order. Directories,
modules and the order of source lines do not decide it. Evidence from
instruction and program comprehension supports an order of the whole first,
then its elaboration. The exact chapter sequence stays a design choice for
each context
([Reigeluth and Stein](https://ocw.metu.edu.tr/pluginfile.php/9337/mod_resource/content/1/Reigeluth%201983%20Article.pdf),
[Pennington](https://www.sciencedirect.com/science/article/pii/0010028587900077),
[Letovsky and Soloway](https://www.cs.kent.edu/~jmaletic/cs69995-PC/papers/letovsky-1986-software.pdf)).

For each stage of a worked operation, state these facts:

- The production actor: a type, function, process or command.
- Its concrete input and output.
- The invariant that it uses, preserves or establishes.
- Why the next layer cannot infer that fact itself.
- The adjacent refusal or failure fork, when it changes the meaning of the
  stage.

End with the observable state and the returned result. Add another fully
worked operation only when it introduces a materially different invariant,
boundary, rollback shape or class of refusal. This guidance on worked examples
and self-explanation transfers evidence from teaching settings. It claims no
controlled reader outcome for code walkthroughs
([Sweller and Cooper](https://doi.org/10.1207/s1532690xci0201_3),
[Chi et al.](https://doi.org/10.1207/s15516709cog1302_1)).

## Own exact source with fragments

Use this contract when the requested depth includes complete or reproducible
source coverage. The production files stay authoritative. The walkthrough is
never a generator that overwrites them.

- Associate every in-scope file with exactly one root fragment.
- Give every fragment one identifier that is globally unique and expresses
  its intent. Give it one definition.
- Store the literal source bytes, with explicit references to child fragments
  at exact insertion points. A reference adds no implicit indentation and no
  transformation.
- Make expansion a pure recursive concatenation. The reference edges decide
  the source order. The order of definitions in the Markdown decides only the
  reader order.
- Give a planned reference a syntax that differs from a resolved reference.
  Name the slice, the increment of authoring, that owns it. Permit no planned
  reference in the final artifact.
- Keep every insertion relationship legible in raw Markdown without a renderer.

CWEB and noweb are tools for literate programming. In them, named recursive
expansion separates the order of explanation from the order of the source. It
does not choose a good reader order by itself
([CWEB manual](https://tug.ctan.org/web/cweb/cwebman.pdf),
[Ramsey 1994](https://www.cs.tufts.edu/~nr/pubs/lpsimp.pdf)). This method's
deterministic contract for exactness has four rules. Each file has one root,
each fragment has one definition, each byte is exact, and each file is
compared with the source.

Maintain a fragment ledger that holds at least these fields:

| Field | Meaning |
|---|---|
| fragment | unique identifier |
| definition | Markdown file and anchor |
| source ownership | repository-relative file and byte or line range |
| parents | every insertion site and insertion order |
| children | every referenced fragment |
| slice owner | authoring increment responsible for resolving it |
| invariant roles | cross-cutting claims in which it participates |

Introduce the notation before its first nontrivial use. Use one small case with four parts. The parts are a root, one child inserted
elsewhere in reader order, its recursive expansion and its byte comparison
with the real file.

## Leave every increment coherent

Before you draft a slice, declare what it owns: its concepts, fragments, source
ranges, links and planned references. After you draft it, take these steps:

1. Expand every root that is expected to be complete at this point.
2. Check the identity, edges, reachability and owned coverage of the
   resolved fragments.
3. Compare every byte outside a planned reference against the authoritative source.
4. Check the slice's headings, anchors, links and navigation.
5. Update the claim ledger and the fragment ledger.

A walkthrough without fragments, such as an orientation, has no roots to
expand, no bytes to compare and no fragment ledger. Skip steps 1 to 3, and
skip the fragment ledger in step 5. Update the claim ledger when the
walkthrough has one. Step 4 still applies.

Planned references keep incomplete work explicit. They do not justify a final
claim of coverage. A change of the source should cause a local failure of the
equality check, not a silent regeneration.

## Write self-contained technical prose

Open each section with a direct claim. Use the stable vocabulary of the
codebase. Name the actor for every effect. Explain why a boundary exists, not
merely which call follows which.

Tell a deliberate refusal apart from an environmental failure and from a
defect of the implementation. Set the detail by the audience contract. Explain
the unfamiliar domain, and the behaviour of the language or operating system
that would surprise the reader. Omit the mechanics that the reader already
knows.

When you introduce a source fragment, answer five questions in prose:

- Why does the fragment appear here?
- Which actor owns the behaviour?
- What input becomes what output?
- Which invariant does it use or establish?
- What role does it have in the current example?

Use direct, short introductions and descriptive headings. Maintained guides
for developer documentation follow these conventions. They are not a claim
that one prose style guarantees comprehension
([RFC 7322](https://www.rfc-editor.org/rfc/rfc7322.html),
[Google developer documentation style](https://developers.google.com/style/highlights),
[Google heading guidance](https://developers.google.com/style/headings)).

### Decide between local repetition and a link

Apply these tests at each dependency boundary:

1. **Audience:** Omit ordinary knowledge that the audience contract grants.
2. **Interaction:** Does the reader need a fact of this codebase, together
   with the current passage, to understand one causal claim? If so, continue to the next test.
   If not, link to the fact only for useful optional depth.
3. **Independence:** If each passage is intelligible alone, remove a
   restatement that adds no local relation, condition or consequence.
4. **Local form:** Repeat the shortest exact statement of meaning that makes
   the current claim intelligible. For substantial material, state its current
   implication locally. Then link to the authoritative treatment.
5. **Artifact:** Give each of these one owner: production fragments,
   exhaustive lists of variants, syntax contracts and detailed procedures.
   Repeat their current meaning, not the artifact.
6. **Goal:** A delocalised plan spreads one goal over several sites in the
   code. At each site, state the shared goal when local clues show only the
   role of that site.

A link names its destination and its purpose. It carries optional lookup or
depth. The current causal claim must not need a chain of links. This rule
combines the limits of split attention with the documented costs of lookup
([Ayres and Sweller](https://www.davidlewisphd.com/courses/EDD8121/readings/2006-AyersSweller.pdf),
[Letovsky and Soloway](https://www.cs.kent.edu/~jmaletic/cs69995-PC/papers/letovsky-1986-software.pdf),
[WCAG link purpose](https://www.w3.org/WAI/WCAG22/Understanding/link-purpose-in-context.html)).

## Check before claiming completeness

Use deterministic tools for the properties that a machine can decide. For an
exact-source walkthrough, the final validator rejects each of these:

- A missing or duplicate file root or fragment definition.
- An unresolved reference or a cycle.
- A production fragment that its intended file root cannot reach, or that an
  unintended root can reach.
- Source coverage that is missing, duplicated, overlapping or unintended.
- Any byte difference between an expanded root and its authoritative file.
- A fragment relationship that the ledger does not hold.
- Invalid Markdown structure, a duplicate anchor, a broken local link or an
  unreachable page.

A diagnostic names the source file, the first byte or line that differs, the
owning fragment and the relevant reference path. Run the target repository's
existing checks of format, build, lint, tests and models as separate evidence.
A successful compilation is no proof that the source is equal. The presence of
copied snippets is no proof either.

Then commission two independent passes of judgement, each with its own review
brief:

- **Technical review:** Check the claims against the authoritative source,
  the tests, the models and the documentation of each dependency at its
  version. Check also the API contracts, invariants, control flow and data
  flow, effects, concurrency, rollback, errors and refusals.
- **Editorial review:** Check the dependencies between concepts, local
  completeness, the worked examples and stable terminology. Look also for
  ambiguity, unexplained fragments, repetition, the purpose of each link,
  fragmentation and bloat.

Use fresh reviewers or fresh review contexts when the environment permits.
Keep the two roles distinct, even when you can hand off only the review
briefs. Finish with a walk-away check. Without the custom tools for the
walkthrough, the authoritative source and the full Markdown explanation stay
readable. All insertion relationships stay visible. Only the automated proof
is lost.

Report the exact checks and the observed results. Claim complete source
coverage only when the checks of inventory, reachability, coverage and byte
equality all pass. Claim technical or editorial quality only as far as the
matching independent review established it.
