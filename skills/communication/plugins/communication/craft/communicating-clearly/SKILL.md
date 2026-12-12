---
name: communicating-clearly
description: Write each text for a person so that they can follow it on the first read. Explain each term, and name each thing in plain words. The rules cover replies, progress reports, recommendations, questions and the text of figures. Use before you write any text for a person.
harnesses: [any]
---

<!-- Provenance: the section "Human-facing communication" and the rules on
     terms, plain names and the house style come from Grove's common skill,
     `grove`: its SKILL.md and the exchange section of its
     references/execute.md. They moved here with their Grove words made
     general. -->

# Communicating clearly

This skill lets a session write each text for a person so that the person can
follow it without shorthand to look up. Its rules bind every text that a
session writes for a person. Examples are a progress update, a report, a
recommendation, a question, a final reply and the text of a figure.

A question that asks the person to decide also follows the rules of the
`asking-a-person-to-decide` skill.

## Human-facing communication

Use a guided, explanatory style for **all communication with the person**. This
covers progress updates, reports, recommendations, questions and final replies.
Write connected prose. The reader must be able to follow the work without
decoding compressed technical shorthand.

Start with the concrete outcome or the question. Then explain what you tried and
why the step mattered. Say what you saw and what it means for the person's
goal. Build each idea on the one before.

When you first need a technical term, introduce it in plain words. Give the
reader enough context to form an opinion. State the practical consequence of
each material limitation or trade-off.

Keep the main explanation readable alone. Put detailed logs, identifiers,
checks and provenance in a linked technical section or a separate evidence
document. Before you ask for a decision, explain what accepting the
recommendation means and which questions stay open. What needs explaining sets
the length of an explanation. No word budget sets it.

When the `writing-in-controlled-english` skill is on, its rules govern the words and
sentences. This section governs what to explain and in what order. The
person's explicit request for one output comes before both. Without the skill,
this section binds as it stands.

## Explain each term that the point depends on

<!-- tc: depart long-sentence,synonym-rotation because the conformance inventory pins this rule statement verbatim, and "confirming" is its word -->
**Before a point that depends on a term or domain fact, the text defines it or
asks about it, unless the conversation has already explained it or the person
has shown they know what the point needs of it. The person has shown that by
stating it, reasoning with it correctly, or confirming it as the conversation
stated it, in the conversation or in their own writing the session has read.
Using, quoting or asking about a term is not that evidence. A doubt they voice
about a meaning outweighs any earlier explanation or evidence.**

In a question, the point is the trade-off that the person decides.

## Name each thing in plain words

<!-- tc: depart long-sentence,semicolon because the conformance inventory pins this rule statement verbatim -->
**Prose for a person follows the teaching rules, with the person as their
reader. What the conversation has already explained, and what the person has
shown they know, as the rule on terms above defines both, is what they already
read. A name they have used for an entity is kept rather than replaced by a
synonym, whether or not they have shown they know what it names; where the
project uses that name for a different entity, the text says which is meant.
The text reasons with plain names: an identifier, code or file name, the
person's own included, follows the plain statement of what it names, only as a
pointer where the person needs to find the thing. Where a name or notation is
itself what the person decides, the candidates follow the plain statement of
what they express. The rules reach every part the person reads: the message, a
question's header, each option's label and description, and the text of any
figure drawn for it.**

## Follow the house style

**Prose for a person follows the house style's points wherever their form
occurs.** A text with no document contract takes the house style directly. A
point of the house style applies only where its form occurs. A comparison of
options follows the teaching rule on comparison, which this skill does not
restate.

## Where the teaching rules and the house style are

The `writing-documents` skill holds both. Before you write your first text for
a person, load the `writing-documents` skill. Then read its
`references/teaching-the-reader.md` and its `references/house-style.md`.
