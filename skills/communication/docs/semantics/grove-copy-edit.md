# grove-copy-edit: intended semantics

This record states what the skill `grove-copy-edit` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `copy-edit` kind, the second stage of the editorial pipeline.
A review compares each cleanup of the skill with this record. A change that
would make the record false is substantive, and the owner decides it.

The record describes the skill after the cleanup of `editorial-skills-k77`,
and after the application `writing-changes-k79` of the proposals that the
owner approved. The record `coordinating-editorial-stages.md` holds the procedure that the
four stages share.

## Sources

- **The original text.** The snapshot commit `bfe85a9e` on `main` holds it,
  at `packs/writing/plugins/writing/skills/grove-copy-edit/SKILL.md`. That
  commit holds the trunk of the WritingSkills repository at commit
  `c15934c3`, unchanged.
- **Grove.** The skill came from `plugins/grove/skills/grove-copy-edit/` in
  Grove commit `f45c5a53796f2a5bf634fec340cb0d7aef63e184`.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before this cleanup.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Part of the snapshot text already
  followed the writing rules. Then `editorial-skills-k77` converted the whole
  text, in its own commit.
- **Dependencies.** The skill loads the `grove` skill, then the
  `coordinating-editorial-stages` skill and then the general skill `writing-documents`.
  It cites the teaching rules, `references/teaching-the-reader.md` of
  `writing-documents`. `documents-and-figures-k186` moved them out of the
  `grove` skill and added the load.

## Purpose and when the skill applies

The skill makes a `copy-edit` session correct the sentences and the
terminology of a document. It makes the document consistent with its prose
contract. It also makes it consistent with any precedent that the contract
names as the one to be uniform with. The session does not restructure.

A session applies the skill when a Grove mandate names it, or when it runs a
`copy-edit` session in a Grove working tree. The session runs without a
human. It loads the `grove` skill, the `coordinating-editorial-stages` skill and the
`writing-documents` skill, in that order.

The description in the front matter calls `copy-edit` the second stage of
Grove's editorial pipeline. It names the sentences, the terminology and the
prose contract, and it says that the stage does not restructure.

## What the skill makes the agent do

### Own the wording, not the content

- `copy-edit` owns the wording of headings, openings, summaries, example
  labels and all body prose, except normative sentences.
- It owns the content of no text.

### Send each other class to its owner

- A structural finding goes back as a `draft` re-run leaf. `copy-edit` does
  not correct it.
- Missing teaching, such as an untaught relationship or a missing model, goes
  back as a `draft` correction run. `copy-edit` does not correct it in sentences.
- `copy-edit` rewords teaching text only. A defect in the wording or the
  force of a normative sentence goes back as a `draft` correction run. The
  skill notes that `proof` still corrects an error in a normative sentence.
- Two layout changes stay with `copy-edit`. It splits a paragraph that
  carries two ideas. It removes bold that the prose contract does not admit.
- A heading level, list or table that the layout convention calls for goes
  back as a `draft` correction run. Adding or removing one regroups the text.
- `copy-edit` runs before `art`. A defect in the text of an existing figure
  goes into the node brief's `## Handed forward` list, for `art`.

### Read before editing

- The rules in `references/teaching-the-reader.md` bind the sentence work. The session
  reads them before it edits.
- The session reads the document as `draft` left it, the project's glossary
  and the precedent that the contract names.
- It reads the set's prose contract, as the contract format resolves it. When
  the set declares none, the house style is the prose contract. A set is a
  group of documents that share a format and prose rules.
- It reads the term risks and the declared expertise. The declared expertise
  says what not to teach.

### Apply the operative tests

The tests cover headings, first sentences, summaries including table
summaries, and example labels, as well as body text. Each test names a defect
that this stage closed in a measurement. Each expects this result:

- A term is spelled one way throughout, not two.
- A term that the glossary owns links to the glossary. The text does not
  define it again beside the glossary without notice.
- A figure of speech is replaced by the mechanism that it stood for.
- A claim that the reader cannot check is replaced by one that they can.
- Where the contract sets a list of questions that a passage must answer, the
  passage answers all of them.

### Last act

The session cuts the `art` leaf with `leaf-add`, under the rule of the
`coordinating-editorial-stages` skill. When a correction run already queued `art`, the
session cuts nothing.

## What the skill forbids

- Restructuring the document.
- Correcting missing teaching in sentences.
- Rewording a normative sentence, or changing its force.
- Adding or removing a heading level, a list or a table.
- Correcting the text of an existing figure.

## What the skill leaves the agent free to do

- To choose the wording of teaching text, under the prose contract and the
  teaching rules.

## Open points

None beyond the shared points of `coordinating-editorial-stages.md`.

## Pinned wording

The folder's conformance manifest, `plugins/communication/conformance/rules.tsv`,
pins one phrase of each rule of this skill. The cleanup kept each phrase word
for word, and it changed no row.
