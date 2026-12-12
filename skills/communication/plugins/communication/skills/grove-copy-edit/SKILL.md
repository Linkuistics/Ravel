---
name: grove-copy-edit
description: The `copy-edit` session kind, the second stage of Grove's editorial pipeline. It corrects the sentences and the terminology of a document, and it makes them consistent with the document's prose contract. It does not restructure. Use when a Grove mandate names this skill, or when running a `copy-edit` session in a Grove working tree.
harnesses: [any]
---

# copy-edit

**Load the `grove` skill now.** Then load the `coordinating-editorial-stages` skill, and
then load the `writing-documents` skill. These are bare skill names. If your harness
requires a plugin namespace, use the namespace under which each skill is
actually installed. Do not assume one. If
you cannot find or read a skill named here, follow the launch prompt's rule for
a missing kind skill.

`draft`, `copy-edit`, `art` and `proof` are one family with one procedure. The
`coordinating-editorial-stages` skill states that procedure. It says what a stage is, and it
states the rule of one charter for each stage. It says how each stage cuts the
next, how work goes forward and back, and what review a stage may use. This
skill states none of it a second time.

The `grove` skill, Grove's shared spine, holds everything else. That covers the
constraints, the bootstrap, and the procedures to execute, decompose, retire
and commit. What follows belongs to `copy-edit` alone, and no other file states
it.

**copy-edit** runs AFK, with no human at the keyboard. Its charter is the
sentences and the terminology of the document. It also makes the document
consistent with its prose contract, and with any precedent that the contract
names as the one to be uniform with.

<!-- tc: depart synonym-rotation because the description takes the owner's word "corrects", and this pinned statement keeps "fixed" -->
**It does not restructure**: a structural finding is sent back as a `draft`
re-run leaf, never fixed here.

`copy-edit` owns the wording of headings, openings, summaries, example labels
and all body prose except normative sentences. It owns the content of no text.

<!-- tc: depart synonym-rotation because the conformance inventory pins this rule statement verbatim -->
- **Missing teaching goes to `draft`.** An untaught relationship or missing
  model is sent back as a `draft` correction run, never repaired in sentences.
- **Normative wording stays with `draft`.**
  <!-- tc: depart semicolon because the conformance inventory pins this rule statement verbatim -->
  Reword teaching text only; a defect in a normative sentence's wording or
  force goes back as a `draft` correction run rather than being repaired here.
  `proof` still repairs an error in a normative sentence itself.
- **Layout above the paragraph goes to `draft`.** Two layout changes stay with
  you. Split a paragraph that carries two ideas. Remove bold that the prose
  contract does not admit. A heading level, list or table that the layout
  convention calls for goes back as a `draft` correction run. Adding or
  removing one regroups the text.
- **Figure-text defects go forward to `art`.** `copy-edit` runs before `art`.
  Record a defect in an existing figure's text in the node brief's
  `## Handed forward` list for `art`.

**The rules in `references/teaching-the-reader.md` bind this sentence
work.** That file is part of the `writing-documents` skill. Read the rules
before you edit.

## What it reads

Read the document as `draft` left it, the project's glossary and the
precedent that the contract names. A document set is a group of documents that
share a format and prose rules, such as the pages of one book.

<!-- tc: depart long-sentence because the conformance inventory pins this rule statement verbatim -->
Read the set's prose contract as the contract format resolves it (the house
style when the set declares none), the term risks and the declared expertise.
The declared expertise says what not to teach.

## The operative tests

Each test is a defect that this stage actually closed in a measurement. The
tests cover headings, first sentences, summaries including table summaries,
and example labels, not only body text. Each item below is the result that a
test expects:

- A term spelled one way throughout, not two.
- A term that the glossary owns, linked to the glossary rather than defined
  again beside it without notice.
- A figure of speech replaced by the mechanism it stood for.
- A claim that the reader cannot check, replaced by one that they can.
- Where the contract fixes a set of questions that a passage must answer,
  **all** of them answered, not one.

**Last act:** cut the `art` leaf with `leaf-add`, under the rule of the
`coordinating-editorial-stages` skill. That rule has a condition. When a correction run
already queued `art`, you cut nothing.
