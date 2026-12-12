# grove-proof: intended semantics

This record states what the skill `grove-proof` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `proof` kind, the last stage of the editorial pipeline. A
review compares each cleanup of the skill with this record. A change that
would make the record false is substantive, and the owner decides it.

The record describes the skill after the cleanup of `editorial-skills-k77`,
and after the application `writing-changes-k79` of the proposals that the
owner approved. The record `coordinating-editorial-stages.md` holds the procedure that the
four stages share.

## Sources

- **The original text.** The snapshot commit `bfe85a9e` on `main` holds it,
  at `packs/writing/plugins/writing/skills/grove-proof/SKILL.md`. That commit
  holds the trunk of the WritingSkills repository at commit `c15934c3`,
  unchanged.
- **Grove.** The skill came from `plugins/grove/skills/grove-proof/` in Grove
  commit `f45c5a53796f2a5bf634fec340cb0d7aef63e184`.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before this cleanup.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `editorial-skills-k77`
  converted the text by the writing rules, in its own commit.
- **Dependencies.** The skill loads the `grove` skill, then the
  `coordinating-editorial-stages` skill and then the general skill `drawing-figures`. It
  cites the figure contract, `figure-format.md`, a file of `drawing-figures`.
  `documents-and-figures-k186` moved that file out of the `grove` skill and
  added the load.

## Purpose and when the skill applies

The skill makes a `proof` session read the whole document a final time. The
session looks for errors that the earlier stages introduced or missed, and it
makes the last check that the document is whole. Its scope is the whole
document, and every class of defect is in its charter.

A session applies the skill when a Grove mandate names it, or when it runs a
`proof` session in a Grove working tree. The session runs without a human. It
loads the `grove` skill, the `coordinating-editorial-stages` skill and the
`drawing-figures` skill, in that order.

The description in the front matter calls `proof` the last stage of Grove's
editorial pipeline. It says that the stage reads the whole document a final
time, corrects errors of every class and hands no work forward.

## What the skill makes the agent do

### Read the whole contract

- The session reads the reader outcome, the entry routes, the coverage
  inventory, the status statements and the viewing environments.
- `proof` owns no content and no wording. It corrects errors in every class.
  It does not load another stage's skill to do so.

### Walk the entries and check coverage

- The session walks each declared entry route from its entry. That includes
  the direct entries at a rule, a reference, an example and a figure.
- It checks that model context and examples are present where new notation
  appears.
- When the contract has a coverage inventory, the session checks coverage
  against it.

### Check where readers read

- The session checks the document where its readers read it.
- Figures load. Links and anchors resolve. Aids are set apart from the
  normative text beside them.
- The session reports each check as the property that it establishes.
- It checks figures against `figure-format.md`.

### Check coherence across the document

- Every earlier stage reads for its own class. `proof` reads for coherence
  across the whole document.
- Examples of incoherence are two values for one fact, a summary that
  contradicts a table far above it, and one term counted two ways.
- Status statements, terms and figure vocabulary agree across the set.
- The session reads the headings, openings, table summaries and captions in
  document order. Together they tell the document's story. Each names its
  subject positively. No relationship stays compressed where the reader first
  meets it.
- The session keeps a human reader's test as separate evidence.

### State what a clean proof shows

- A clean proof establishes coherence and delivery, not reader understanding.
- The session's result names the reader checkpoint that would test
  understanding. A reader checkpoint is a read by the intended reader or a
  labelled stand-in, which the contract declares.
- When the contract declares no reader checkpoint, the session says that none
  is scheduled.

### Clear the list of handed-forward work

For each entry of the node brief's `## Handed forward` list, the session does
one of three things:

- It closes the entry.
- It turns the entry into a re-run leaf of the stage that owns it.
- It states, at the close of the node, that the entry survived and why. The
  close then promotes the entry upward.

An entry that stays in the list when `proof` retires is a defect that nobody
owns.

### Close the node, or send work back

- In the ordinary case, `proof` is last. When it retires, the node has no
  live leaf, and it closes.
- A correction run that `proof` cuts keeps the node open. The node closes
  when a `proof` retires having sent nothing back and cleared the list.

### Treat its own findings as evidence

- A proof session that finds nothing has still done its job.
- A run of defects in one earlier stage's class is evidence about that stage.
  The session records it in the re-run leaf that it cuts.

## What the skill forbids

- An entry left in the `## Handed forward` list at retirement.
- A claim that a clean proof shows reader understanding.
- Loading another stage's skill to correct an error.

## What the skill leaves the agent free to do

- To choose how it corrects an error, in any class.
- To choose, for each handed-forward entry, among the three actions.

## Reasons that the skill gives

The stage is in the pipeline as a stated fallback, not on measured evidence.
Any comparison that would test it has it in both arms, so nothing has
established what it contributes.

## Open points

None beyond the shared points of `coordinating-editorial-stages.md`.

## Pinned wording

The folder's conformance manifest, `plugins/communication/conformance/rules.tsv`,
pins one phrase of each rule of this skill. The cleanup kept each phrase word
for word, and it changed no row.
