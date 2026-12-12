# grove-draft: intended semantics

This record states what the skill `grove-draft` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `draft` kind, the first stage of the editorial pipeline. A
review compares each cleanup of the skill with this record. A change that
would make the record false is substantive, and the owner decides it.

The record describes the skill after the cleanup of `editorial-skills-k77`,
and after the application `writing-changes-k79` of the proposals that the
owner approved. The record `coordinating-editorial-stages.md` holds the procedure that the
four stages share.

## Sources

- **The original text.** The snapshot commit `bfe85a9e` on `main` holds it,
  at `packs/writing/plugins/writing/skills/grove-draft/SKILL.md`. That commit
  holds the trunk of the WritingSkills repository at commit `c15934c3`,
  unchanged.
- **Grove.** The skill came from `plugins/grove/skills/grove-draft/` in Grove
  commit `f45c5a53796f2a5bf634fec340cb0d7aef63e184`.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before this cleanup.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `editorial-skills-k77`
  converted the text by the writing rules, in its own commit.
- **Dependencies.** The skill loads the `grove` skill, then the
  `coordinating-editorial-stages` skill and then the general skill `writing-documents`.
  It cites the format of a document contract, `document-contract-format.md`,
  and the teaching rules, `references/teaching-the-reader.md`. Both are files
  of `writing-documents`. `documents-and-figures-k186` moved them out of the
  `grove` skill and added the load.
- **The screen.** The regression screen compares the original, the
  simplified and the no-guidance variants of this skill on two tasks.

## Purpose and when the skill applies

The skill makes a `draft` session produce a document from its sources and its
structure brief, until the final validation passes. A session applies it when
a Grove mandate names it, or when it runs a `draft` session in a Grove working
tree. The session runs without a human.

The session loads the `grove` skill, the `coordinating-editorial-stages` skill and the
`writing-documents` skill, in that order. It uses the bare skill names, or the namespace under which each skill is
actually installed. If it cannot find or read one of them, it follows the
rule of its launch prompt for a missing kind skill.

`draft` is the first stage. No document exists without it, and no other stage
replaces it.

The description in the front matter calls `draft` the first stage of Grove's
editorial pipeline. It names the sources, the structure brief that a human
wrote, the structure and the technical truth, and the final validation.

## What the skill makes the agent do

### Require a structure brief

- The session finds the structure brief by path. The leaf's body or the brief
  of the document's node names it.
- The named artifact states three items, in words that the session can quote:
  - Who the reader is, and what they should be able to do afterwards. This
    item carries the reader's expertise for each domain and representation,
    and what needs no teaching.
  - The ordered section plan: the sequence and the purpose of each section.
    This item carries the model-first plan with page purposes, the learning
    route and the direct entries.
  - What deserves emphasis, and what the document does not cover. This item
    carries the intended domain.
- The other fields of the brief are optional. An absent field takes its
  default.
- When the document has no structure brief, the session stops and says so.
- When the node's own brief is the only candidate and it lacks one of the
  three items, the session stops and names the missing item.
- To stop, the session stops the work on the document and asks the human for
  the structure brief. It names the missing items of an incomplete brief. It
  asks as the spine's execute procedure directs for a question to a human.
  The leaf stays live, and the session waits for the answer in the same
  session.

### Read the contract

The session reads these parts of the document's contract:

- The whole structure brief.
- The format and media part.
- The keyword, example-label, normative-aid and layout conventions of the
  prose contract.

### Own the content

- `draft` owns the content of the structure, the teaching and the examples.
- It owns the subject of each heading, opening and summary.
- It owns the example labels, the normative text, the sections, the lists
  and the tables.
- It owns the wording of each normative sentence.
- The headings that the section plan states stand, even where a layout
  convention would not add them. A layout convention governs what `draft`
  adds within the plan: further heading levels, lists and tables.
- The rules in `references/teaching-the-reader.md` of the `writing-documents`
  skill bind the drafting. The session reads them before it
  writes.

### Entries, examples and reference entries

- Each declared entry carries the local context and the example that it
  needs. A reader who arrives at a rule, an anchor, an example or a figure
  can use it without the pages before it.
- Teaching support at a normative entry stays distinguishable from the
  normative text.
- Each example has a label: complete or fragment. A fragment says what it
  omits. Canonical examples stay complete. A local excerpt stands where the
  reader first meets each construct.
- Reference entries of one kind share the same fields, shaped by the thing
  that they describe. They carry identifiers that survive heading edits.

### Own structure and technical truth

- Structure: the conceptual order, the purpose of each section, and whether
  the document delivers the reader outcome of its brief. This charter covers
  structure, not sentences.
- Technical truth: whether each statement about the subject is true and
  complete for its scope. It also covers whether the document went stale
  against its sources without notice.
- The session checks every claim about the subject against the subject
  itself.
- The session discharges both charters itself. The brief does not discharge
  them.

### Last act

The session cuts the `copy-edit` leaf with `leaf-add`, under the rule of the
`coordinating-editorial-stages` skill. When a correction run already queued `copy-edit`,
the session cuts nothing.

## What the skill forbids

- Drafting from the sources alone.
- Treating the existence of a node file as the test for a structure brief.
  `leaf-decompose` gives every node a node file, so that test always passes.
- Inferring a brief from a file name or from the slug of a neighbouring leaf.
- Checking a claim against memory, or against an earlier page of the same
  document.
- Treating structure and technical truth as settled by the brief.

## What the skill leaves the agent free to do

- To add heading levels, lists and tables within the section plan, as the
  layout convention allows.
- To choose the words of the document, under the prose contract and the
  teaching rules.

## Reasons that the skill gives

The sources do not hold the audience, the conceptual order or the emphasis.
Two editorial stages, structure and technical truth, were folded into
`draft`. The evidence for that fold was a document drafted from a structure
brief. So without a brief the fold has no evidence. Nobody measured whether
the two charters survive the fold, so the session may not assume that they
do. The skill runs in any repository, so one repository's naming convention
proves nothing.

## Open points

None beyond the shared points of `coordinating-editorial-stages.md`.

## Pinned wording

The folder's conformance manifest, `plugins/communication/conformance/rules.tsv`,
pins one phrase of each rule of this skill. The cleanup kept each phrase word
for word, and it changed no row.
