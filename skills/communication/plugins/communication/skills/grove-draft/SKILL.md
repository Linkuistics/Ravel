---
name: grove-draft
description: The `draft` session kind, the first stage of Grove's editorial pipeline. It writes a document from its sources and from a structure brief that a human wrote, and it owns the structure and the technical truth. It works until the final validation passes. Use when a Grove mandate names this skill, or when running a `draft` session in a Grove working tree.
harnesses: [any]
---

# draft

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
and commit. What follows belongs to `draft` alone, and no other file states it.

**draft** runs AFK, with no human at the keyboard. It produces the document
from its sources and its structure brief, until the final validation passes.
It is the first stage of the pipeline. Without it there is no document, and
nothing replaces it.

## A structure brief is a precondition, not an input you can proceed without

A structure brief is a document that a human writes. It says who reads the
document, in what order the document teaches, and what it stresses. The
sources hold none of these. **If this document has no structure brief, stop
and say so.** Do not draft from the sources alone.

To stop, stop the work on the document. Ask the human for the structure
brief. When the brief lacks some of its three items, name them. Ask as the
execute procedure directs for a question to a human. The leaf stays live, and
the session waits for the answer in the same session.

The rule has a reason. Two editorial stages, structure and technical truth,
were folded into `draft`. The evidence for that fold was a document drafted
from such a brief. Without the brief, the fold has no evidence under it.

**How to tell whether you have one: three things that you can cite, from a
named artifact.** The document declares its structure brief as it declares the
rest of its contract. **This leaf's body or the document node's brief names the
brief by path.** That artifact itself states three things:

- **Who the reader is**, and what they should be able to do afterwards.
- **The ordered section plan**: the sequence, and what each section is for.
- **What deserves emphasis**, and what the document does not cover.

**The three citable items carry expertise per domain and representation, the
model-first plan with page purposes and entry routes, and the intended
domain.**

The reader item names the reader's expertise in each domain and
representation. It also names what needs no teaching. The plan puts the
model before the notation and gives each page its purpose. It also names the
learning route and the direct entries. The emphasis item also names the
intended domain. The other fields of the brief are optional, and an absent
field takes its default.

The artifact states all three, in words that you can quote.

The node file of a node holds its brief. **The existence of a node file is not
the test.** `leaf-decompose` gives every node a node file automatically. Each
Grove session reads it in its bootstrap, the reading at the opening of the
session. So a test of existence answers yes for every draft. It answers yes
even in the case that must stop, where no human wrote a structure.

The node's own brief can be the only candidate. When it does not state all
three, you do not have a structure brief. Stop, and name which of the three is
missing. Do not infer a brief from a file name or from the slug of a
neighbouring leaf. Those names follow the convention of one repository, and
this kind runs in any repository.

## What `draft` reads from the contract

The document's contract follows `document-contract-format.md`. That file
resolves each part and the default of each absent part. `draft` reads these
parts:

- the whole structure brief,
- the format and media part,
- the keyword, example-label, normative-aid and layout conventions of the
  prose contract.

`draft` owns the content of the structure, the teaching and the examples. It
owns the subject of each heading, opening and summary. It owns the example
labels, the normative text, the sections, the lists and the tables. It owns
the wording of each normative sentence.

**The section plan outranks a layout convention.** The human decides the
sections, so the headings that the plan states stand. They stand even where
a layout convention would not add them. A layout convention governs what
`draft` adds within the plan: further heading levels, lists and tables.

**The rules in `references/teaching-the-reader.md` bind this drafting.** That
file is part of the `writing-documents` skill. Read the rules before you
write.

## Entries, examples and reference entries

- **Each declared entry carries the local context and example it needs, and
  teaching support at a normative entry stays distinguishable from the
  normative text.** A reader who arrives at a rule, an anchor, an example or a
  figure can use it without reading the pages before it.
<!-- tc: depart long-sentence,semicolon because the conformance inventory pins this rule statement verbatim -->
- **Label each example complete or fragment and say what a fragment omits;
  keep canonical examples complete; place a local excerpt where each construct
  is first met.**
- **Reference entries share fields shaped by the thing described and carry
  identifiers that survive heading edits.** Entries of one kind have the same
  fields.

## Two folded charters, owned explicitly

Structure and technical truth are not separate stages. So `draft` owns both.
It owns them as obligations to discharge, not as things that the brief already
settled.

- **Structure**: the conceptual order, what each section is for, and whether
  the document delivers the reader outcome that its brief asked for. This
  charter covers structure, not sentences.
- **Technical truth**: whether what the document says about its subject is true
  and complete for its scope. It also covers whether the document went stale
  against its sources without notice. The operative test is that **every claim
  about the subject is checked against the subject**. Do not check a claim
  against your memory of the subject, or against an earlier page of the same
  document.

If a drafting session treats these two charters as settled by the brief, that
session leaves two stages of the pipeline undone. Nobody measured whether these
charters survive the fold. So nothing allows you to assume that they do.

**Last act:** cut the `copy-edit` leaf with `leaf-add`, under the rule of the
`coordinating-editorial-stages` skill. That rule has a condition. When a correction run
already queued `copy-edit`, you cut nothing.
