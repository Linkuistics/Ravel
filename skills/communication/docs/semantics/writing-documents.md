# writing-documents: intended semantics

This record states what the general skill `writing-documents` makes an agent
do, what it forbids the agent, and what it leaves the agent free to do. The
agent is any session that writes or reads a document contract. It is also
any session that drafts, copy-edits or proofreads a document, or that writes
any text for a person. A review compares each later change of the skill with
this record. A change that would make the record false is substantive, and the
owner decides it.

The skill is new in `documents-and-figures-k186`. That task moved its files
out of Grove's common skill, `grove`, by the design of `core-rules-move-k94`
and the owner's decisions in `looper-decisions-k100`. The rules came through
the cleanup `spine-documents-k98` and the application `looper-changes-k101`.
The move changed no rule. It replaced Grove's words with words for any
session, as `docs/adr/skills-are-layered-by-subject.md` directs.

`person-skills-k185` then widened the reach of the teaching rules and the
house style. They bound an exchange that settles requirements or a design.
Now they bind each text that a session writes for a person, as follow-up A
of `looper-decisions-k100` decided. The rule that carries that reach is in
the general skill `communicating-clearly`, which loads this skill.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  under `looper/plugins/grove/skills/grove/`. The files were
  `DOCUMENT-CONTRACT-FORMAT.md`, `references/house-style.md`,
  `references/documentation-toolchain.md` and the section "Teaching the
  reader" of `references/execute.md`. That commit holds Grove's `main` at
  commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** `references/house-style.md` adapts several points of Google's
  developer documentation style guide, <https://developers.google.com/style>,
  as checked on 2026-09-30, under CC BY 4.0.
  `LICENSES/google-developer-documentation-style-guide.LICENSE` holds the
  notice. `references/documentation-toolchain.md` quotes two short phrases of
  its sources: "There is no such thing as GitHub-flavored AsciiDoc" and
  "still very incomplete".
- **Changes before the move.** The conversion `spine-documents-conversion-k115`
  and the cleanup `spine-documents-k98` reworded the files by the writing
  rules. The record `skills/looper/docs/semantics/grove.md` gives their
  readings and the names that they changed. The owner approved the default
  format of a set with no document in question 14 of `looper-decisions-k100`,
  and `looper-changes-k101` applied it.
- **The move.** Each file took a lower-case name in this skill. The section
  "Teaching the reader" became `references/teaching-the-reader.md`.

## Purpose and when the skill applies

The skill lets a session write a document that its intended reader can find,
understand and use. Its `SKILL.md` names four files and the moment for each:

- `document-contract-format.md`, before the session writes or reads a
  contract, and before any editorial work on a document.
- `references/teaching-the-reader.md`, before the session drafts or
  copy-edits a document, and before its first text for a person.
- `references/house-style.md`, when a set takes the house style, or when the
  walk of a prose contract reaches it. A text for a person with no document
  contract also takes the house style.
- `references/documentation-toolchain.md`, before a choice of format,
  renderer or viewing environment turns on a dated fact.

The description names the same occasions, the contract first. A Grove
session reaches the skill through directed loads. The common skill loads it
when a session writes or reads a contract, or cuts a document's task. The
general skill `communicating-clearly` loads it before the first text for a
person, and the common skill loads that skill in every session.
`coordinating-editorial-stages`, `grove-draft` and `grove-copy-edit` load it for the
editorial stages.

The editorial work has four stages, in order: drafting, copy-editing, the
figures and a last proofreading. The skill uses the word "stage" for each of
them.

## What the skill makes the agent do

### Write and read a document contract

- **Treat the contract as the record of the decisions that the text serves.**
  It names the reader, the structure, the prose rules and the format. An
  author writes it before the first editorial stage runs. No stage invents a fact
  that the contract omits.
- **Declare the contract by path.** The task that commissions the document
  names the path. A part may be its own file, shared across a document set. A set is the
  documents that share a format and prose rules. The structure brief belongs
  to one document. The prose contract and the format part usually belong to
  the set. A reader checkpoint can belong to either.
- **Leave the substantive structure decisions to the human.** The authoring
  session records the human's own words and the locations that the human
  identifies, not a paraphrase. It may propose a plan, ask and show the
  consequences of each option. It chooses no reader, section plan, emphasis
  or exclusion for the human.
- **State the reader outcome in the structure brief.** The outcome is what the
  reader can find, understand and do. A readability score, a grade level or a
  length limit is not an outcome, and it gates nothing.
- **Give the structure brief its fields.** They are the expertise per domain
  and representation, with what needs no teaching. They are also the intended
  domain, apart from what motivated the document. The section plan comes in
  conceptual order, model before notation, with the purpose of each page.
  The entry routes, the emphasis and exclusions, and the term risks follow.
  A coverage inventory comes from the subject itself, when the document
  claims coverage. The examples policy and the figure needs are stated as the
  reader's questions and levels, never as counts.
- **Give the prose contract its fields.** It names its base and its
  exceptions, its keyword convention, its term list, its code typography and
  its example labels. It states how a reader tells normative text from an
  aid. A layout convention, when the contract states one, governs the
  headings, lists and tables that a stage adds.
- **Resolve each point of prose by the walk.** A set with no prose contract
  takes the house style. A contract names one base or none, and none means
  the house style. The walk goes from the set's contract, follows each base
  and ends at the house style. The first contract on the walk that states a
  point governs it. A style guide on the walk has the house style as its
  base. Where the guide settles a point otherwise than the house style, the
  guide governs the whole point. Each other point comes from the house
  style.
- **End the walk at a break, and record the break once.** The walk cannot
  follow a path that names no file, resolved from the file that names it. It
  also cannot follow a file that it has already met, the set's own contract
  included. Then the
  house style governs each point still open. The session records the break
  once, where its work records its decisions, and the break blocks no stage.
- **Read a style guide for what it states itself.** The walk does not follow
  the guides that it defers to. A guide that the session cannot consult is
  still the base. The session applies what it can establish of the guide,
  and it records what it could not check.
- **Choose the format per document set, with the human.** The session weighs
  reader tasks, publishing targets, source readability, accessibility,
  cross-reference checking, reuse, generation and tool cost. Before a choice
  in the format part turns on a dated capability fact, it rechecks the fact
  and cites it with its date.
- **Name the media and the environments in the format part.** The part names
  the admitted figure media and renderers with pinned versions, any
  generation step, and the viewing environments that readers use.
- **Run a reader checkpoint after the last editorial stage.** A person is
  present. The checkpoint names the reader's tasks, the entry surfaces and
  the viewing environment. It is not an editorial stage, and it does not
  change the order of the stages. The task that commissions the document
  schedules it. No editorial result stands for reader understanding.
- **Apply the default of an absent part, and continue.** The table gives the
  defaults. No coverage inventory means no coverage claim. No term risks,
  examples policy or figure needs means that each stage applies its own
  rules. No prose contract means the house style. No format part means the
  set's existing format. A set with no document yet takes the format of the
  repository's other documentation, else Markdown. Figures are in the page's
  own bytes only, and the raw file is the viewing environment. No reader
  checkpoint means that none is
  scheduled. An absent part blocks no stage.
- **Treat a stage's required field as that stage's precondition.** A stage's
  own rules can require fields of the structure brief. That requirement is
  not a default of this file.

### Teach the reader

- **Apply the teaching rules** in drafting and in copy-editing. They also
  bind each text that a session writes for a person, such as a reply or a
  question. Each rule binds within the stage's charter, and a rule marked for
  one editorial stage binds that stage alone. The mark does not remove the
  rule from a text for a person.
  Drafting writes what the text teaches. Copy-editing repairs how the
  sentences carry that teaching. The rules are these:
  - Teach the subject model and the reader's task before the notation,
    identifiers or codes that express them.
  - Before an abstract label, establish who acts, on what, with what
    consequence, and whose viewpoint a relative term takes. After any
    passage, the reader can say who acts, what they do and what follows. A
    synonym for an abstract noun does not close that gap.
  - Explain the referents, relationships, conditions and consequences that
    this reader cannot infer, in an example as in running text. Each
    sentence adds meaning that the reader needs, and none narrates what the
    reader already read. The need sets the length, and a length limit yields
    to it. Removing narration never compresses an unfamiliar concept back
    into jargon.
  - Teach a distinction or a choice by setting the cases side by side,
    stating the principle that separates them and naming where the
    comparison breaks. An analogy states its basis and where it fails.
  - Text read together uses one name for one entity. A use that collides
    with a declared term risk is flagged.
  - Drafting alone: establish the domain before comparing alternatives. Keep
    the subject, producer and consumer roles apart. Keep what the problem
    requires apart from what the design chose, with its costs and
    alternatives. A list of examples implies no property that the list does
    not establish.
  - Drafting alone: every normative statement traces to its rule, and a
    rejected form names the rule that rejects it. An ambiguity in the
    subject is recorded, not resolved in silence. Added teaching keeps the
    normative force and the exact restrictions.
  - Drafting alone: invent no observation. An expected observation is
    checkable by inspection, and no output appears that no tool produced.
  - Copy-editing alone: headings and openings name the subject, its operation
    and its conditions positively. Every exact prohibition and rejection
    condition stays recoverable from its rule.

### Apply the house style, and treat the dated facts as facts

- **Apply the house style's points as a closed list.** The house style follows
  Google's guide on the points that it names and on no others. A Google rule
  that the list does not name, such as US spelling, does not reach a set. A
  set that wants the whole guide names it as its base.
- **Apply each point of sentences and words.** The first word of a task
  heading is a bare infinitive, as in "Create a release". A complete sentence introduces a procedure, or nothing
  does when the heading says what it does. The register is plain written
  prose in a conversational tone, with no slang, idiom or joke. No length
  target applies. A procedure step puts what the reader needs first before
  the action, and the result after it. The step's first sentence states its
  action in the imperative mood, and running text is indicative. Neither
  rule of mood applies to a normative sentence. A demonstrative takes a noun where its
  referent could be unclear. The voice is active where the actor matters.
  Headings, list items and paragraph openings put their information first.
- **Apply the points on keywords, terms, code and examples.** A set that uses
  capitalised keywords states once that they carry their BCP 14 meaning, and
  that only the capitalised forms do. Lowercase "should" stays out of
  normative sentences. The term list is the
  glossary with the term risks, and a glossary term is linked at its first
  use on each page. Code font marks identifiers, commands, file names, paths
  and literal values. A code block is fenced, and tagged with its language
  when it has one. The first words of an example
  label are "Complete example" or "Fragment", and a fragment's label says what it
  omits.
- **Avoid stock phrasing.** The text has no filler opener or closer, no
  signpost that repeats its heading and no closing restatement. It has no
  hedge without a condition, no inflated word and no reflexive list of three.
- **Apply the layout points.** The headings of the section plan stand. A
  further heading level needs at least two subsections. A paragraph carries
  one idea. Parallel items form a list, and items compared on the same
  attributes form a table. Bold marks only a run-in label or a term at its
  definition. In a reference or definition document, an aid beside normative
  text is set apart and labelled. In Markdown it is a blockquote that opens
  with its label, each line carries `>`, and a blank line closes it. The aid
  is not normative, and a restatement links to its rule.
- **Under Google's guide, let Google govern code.** When a set names Google's
  guide as its base, every point applies except **Code**. Google indents
  Markdown code blocks by four spaces, so its version governs that point.
- **Treat the toolchain file as facts, not rules.** It holds dated facts, with
  their sources and a few example recipes. It states no rule and no
  recommendation. Each fact was checked on 2026-09-30 unless it says
  otherwise. Before a choice turns on a fact, the session rechecks it and
  cites it with its date.

## What the skill forbids

- No stage invents a fact that the document contract omits.
- The authoring session decides no substantive structure for the human, and
  it records no paraphrase in place of the human's words.
- No readability score, grade level or length limit is a reader outcome or a
  gate.
- No absent part and no recorded break of the walk blocks a stage.
- The walk follows no guide that a style guide defers to.
- No editorial result counts as reader understanding, and a reader
  checkpoint is not an editorial stage.
- No Google rule outside the house style's list reaches a set. Lowercase
  "should" stays out of normative sentences.
- The toolchain file states no rule and no recommendation.
- Removing narration never compresses an unfamiliar concept back into
  jargon.

## What the skill leaves the agent free to do

- A contract part may be its own file, shared across a set.
- The authoring session may propose a plan, ask questions and show the
  consequences of each option.
- A prose contract may name one base, or none.
- The session applies what it can establish of a guide that it cannot
  consult.
- A set may name Google's whole guide, or another guide, as its base.
- A length limit yields to the reader's need for explanation, and the draft
  records the override.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in provenance
notes. Two Grove operations of the moved rules stay in Grove's
`references/decompose.md`, in the section "The tasks of a document":

- The leaf body or the node brief of a document's task names the path of its
  contract. The looper row `document-task-names-its-contract-path` pins it.
- The session that cuts a document's leaf cuts a `requirements` leaf after
  the document's `proof` for each declared reader checkpoint. The looper row
  `reader-checkpoint-leaf-follows-proof` pins it.

The family skill `coordinating-editorial-stages` holds the rest of the editorial
operation. `draft` and `copy-edit` apply the rules marked for them, and
`copy-edit` sends missing teaching back to `draft`.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| `DOCUMENT-CONTRACT-FORMAT.md` | `document-contract-format.md` | the file |
| "Teaching the reader" in `references/execute.md` | `references/teaching-the-reader.md` | the file |
| "House style — Grove's default prose contract" | "House style — the default prose contract" | `references/house-style.md` |
| "Create a leaf" and "To create a leaf:" | "Create a release" and "To create a release:" | `references/house-style.md` |
| "*Source: Grove.*" | "*Source: this house style.*" | `references/house-style.md` |
| "The stage rules on explanation" | "The teaching rules on explanation" | `references/house-style.md` |
| `draft`, `copy-edit`, `art` and `proof` | drafting, copy-editing, the figures and a last proofreading | `document-contract-format.md` |
| "*`draft` alone*" and "*`copy-edit` alone*" | "*drafting alone*" and "*copy-editing alone*" | `references/teaching-the-reader.md` |
| "a `requirements` or `design` session in its exchange with the human" | "an exchange that settles requirements or a design with a person" | `references/teaching-the-reader.md` |
| "in its running log" | "where its work records its decisions" | `document-contract-format.md` |
| "the figure contract's rule" | "the rule of the `drawing-figures` skill" | `references/documentation-toolchain.md` |

## Pinned wording

The communication manifest pins the rules of this skill. The 15 rows of the
house style take the trigger `on(a set takes the house style) @
writing-documents/document-contract-format.md`. The ten rows of the contract
keep the trigger at Grove's common skill, and the nine teaching rows keep
their list of kinds. Two phrases changed:

- `contract-declared-by-path` pins "declares its contract by path. A part of
  the contract can be its own file". The retired wording is in the folder's
  list of removed paraphrases.
- `reader-checkpoints-scheduled-after-proof` pins "No editorial result stands
  for reader understanding". Its old wording now pins the Grove part in
  `references/decompose.md`, so that wording is not retired.
