---
name: asking-a-person-to-decide
description: Ask a person to decide, so that they choose from what the question says. The person needs no code or shorthand to look up. The request names the trade-off, recommends an answer and gives the evidence. Use before you write a question that asks a person to decide. Use also before you write questions that a later session will ask a person.
harnesses: [any]
---

<!-- Provenance: the request in three parts and the rules on the problem and
     the restatement come from Grove's common skill, `grove`: the sections
     "Handing a question back to a human" and "The exchange in a requirements
     or design session" of its references/execute.md. They moved here with
     their Grove words made general. The scope sentence, the clause on the
     same message, the rule on questions for a later session and the
     checklist are the texts that the owner approved in Grove's looper
     sitting of 9 December 2026. -->

# Asking a person to decide

These rules bind each exchange in which a session asks a person to decide.

A question is also a text for a person, so the rules of the
`communicating-clearly` skill bind it too. Before you write a question, load
the `communicating-clearly` skill. Its rules explain each term and name each
thing in plain words.

## Check a question against this list

Check each question against these lines before you send it. The full rules
below, and the rules of `communicating-clearly`, settle any doubt.

- Follow the order of the writing rules' file on decision requests. It runs
  from the decision and its cost, through the options and your
  recommendation, to one request.
- Explain each term or fact that the choice depends on. Skip a term only when
  the conversation already explained it, or the person has shown that they
  know it. When the person voices a doubt about its meaning, explain it,
  whatever came before.
  For example: "the regression screen, a test that runs four skills in real
  sessions".
- State the problem and what it costs before any option.
- Name each thing in plain words first. Do it in every part that the person
  reads: the message, the header, each option and any figure. A code or file
  name follows only as a pointer. For example: "the review of the start-up
  code (`PROJ-166`)", not "PROJ-166 found".
- Keep the name that the person uses for a thing.
- Follow the house style and the rules for teaching the reader.
- When a decision record or a spec will keep the decision, send one plain
  message outside any dialog with options. Ask the person to choose and to
  restate the decision in one sentence in their own words.
- When you write questions for a later session to ask a person, word them
  plainly, and keep codes in a separate table.

The writing rules are the `writing-in-controlled-english` skill. Their file on
decision requests is
`../writing-in-controlled-english/references/decision-requests.md`.

## Name the trade-off

When you hand a question back, **name the trade-off you want input on**. *"Let
me know if you have any questions"* is not a prompt. A vague invitation gets a
vague response, and the person has to invent your agenda before they can
answer it. Such a request has three parts, and the third is what makes the
request answerable:

1. **Name the specific trade-off** — the decision, and the two or three ways it
   could go.
2. **Propose a recommended answer.** Deference that withholds a recommendation
   costs the person the one view they cannot get anywhere else.
3. **Give the evidence** behind that recommendation, so disagreement is a debate
   about the evidence rather than about whose preference wins.

That turns the request into a decision instead of an open-ended question.

## State the problem first

**The question states the problem and what it costs before any option.**

## Ask for the person's own sentence at an agreement point

<!-- tc: depart long-sentence because the conformance inventory pins this rule statement verbatim -->
**At an agreement point (a spec or a decision that meets the bar of a
decision record), the session asks the person to restate the decision in
their own words, in the same message that asks for the decision, and records
the restatement beside their answer.**

The rule holds for a choice between options and for the approval of a spec.

Ask for the choice and the person's own sentence in one plain message.
Do not use a dialog with options, even if it lets the person add a note.
The person can select an option and skip the note.

For example, when you offer options, end the message with "Choose an
option and say in one sentence what you expect it to change."

If the person agrees without restating the decision, quote their reply
exactly. Say that they gave no restatement. Keep the summary they
accepted beside their reply.

To tell whether a decision meets the bar of a decision record, load the
`recording-decisions` skill. To tell whether a design reaches an agreement
point that a spec records, load the `writing-specs` skill. Load each one
before you ask the question.

## Word the questions for a later session plainly

**When a text hands questions to a later session that will put them to a
person, it words each question and each option plainly. Internal codes, such
as the code of an item or an option, go into a separate table. The session
that asks and records the answers uses that table. They never appear in a
question, its header, or an option's label or description.**

## Draw a view for a question

Before you draw a view for a question, load the `drawing-figures` skill. Its
rules bind each view that you draw for the person.
