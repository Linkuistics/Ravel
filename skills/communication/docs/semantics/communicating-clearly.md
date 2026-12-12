# communicating-clearly: intended semantics

This record states what the general skill `communicating-clearly` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is any session that writes a text for a person. A review compares
each later change of the skill with this record. A change that would make the
record false is substantive, and the owner decides it.

The skill is new in `person-skills-k185`. That task moved its rules out of
Grove's common skill, `grove`, by the design of `core-rules-move-k94` and the
owner's decisions in `looper-decisions-k100`. The owner named the skill in
follow-up A of that sitting. The task replaced Grove's words with words for
any session, as `docs/adr/skills-are-layered-by-subject.md` directs. It also
widened the reach of three rules, as follow-up A decided. The section "Reach"
below states that change.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  under `looper/plugins/grove/skills/grove/`. The section "Human-facing
  communication" was in `SKILL.md`. The rules on terms, the house style and
  plain names were in the subsection "The exchange in a requirements or
  design session" of `references/execute.md`. That commit holds Grove's
  `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** The text adapts no public prior art.
- **Changes before the move.** The conversion `spine-loop-conversion-k112`
  and the cleanup `spine-loop-k95` reworded both files by the writing rules.
  The record `skills/looper/docs/semantics/grove.md` gives their readings.
- **The decisions.** Questions 1 and 7 and follow-up A of
  `looper-decisions-k100` set the reach. The owner's principle of that
  sitting is that these are generic rules for communication, independent of
  the kind of task.

## Purpose and when the skill applies

The skill lets a session write each text for a person so that the person can
follow it without shorthand to look up. Its rules bind every text that a
session writes for a person. Examples are a progress update, a report, a
recommendation, a question, a final reply and the text of a figure. The
description names one occasion: before the session writes any text for a
person.

A Grove session reaches the skill through directed loads. The common skill
loads it in every session, before the first text for a person.
`asking-a-person-to-decide` loads it before a question, and
`drawing-figures` loads it before the text of a figure.

## What the skill makes the agent do

- **Write in a guided, explanatory style.** The session writes connected
  prose that the person can follow without decoding shorthand. It starts with
  the concrete outcome or the question. Then it explains what it tried and
  why the step mattered, and what it saw and what that means for the person's
  goal. Each idea builds on the one before.
- **Give the person enough to form an opinion.** The session introduces a
  technical term in plain words when it first needs it. It states the
  practical consequence of each material limitation or trade-off.
- **Keep the main explanation readable alone.** Detailed logs, identifiers,
  checks and provenance go into a linked technical section or a separate
  evidence document. Before a request for a decision, the session explains
  what accepting the recommendation means and which questions stay open.
  What needs explaining sets the length, and no word budget sets it.
- **Combine this skill with the writing rules.** When the
  `writing-in-controlled-english` skill is on, its rules govern the words and the
  sentences. This skill governs what to explain and in what order. The
  person's explicit request for one output comes before both. Without the
  writing rules, the section "Human-facing communication" binds as it stands.
- **Explain each term that the point depends on.** Before a point that
  depends on a term or a domain fact, the text defines the term or asks about
  it. In a question, the point is the trade-off that the person decides. The
  exception is a term that the conversation already explained, or that the
  person showed they know.
  <!-- tc: depart synonym-rotation because "confirming" is the word of the rule that this item records, and "check" names another act in this record -->
  - The person shows it by stating the term, by reasoning with it correctly,
    or by confirming it as the conversation stated it. The evidence can come
    from the conversation or from the person's own writing that the session
    read.
  - Using, quoting or asking about a term is not that evidence. A doubt that
    the person voices about a meaning outweighs any earlier explanation or
    evidence.
- **Follow the teaching rules, with the person as the reader.** What the
  conversation explained, and what the person showed they know, is what the
  person already read.
- **Keep the person's names.** The session keeps a name that the person used
  for an entity, even when the person has not shown that they know what it
  names. Where the project uses that name for another entity, the text says
  which one it means.
- **Reason with plain names.** An identifier, code or file name, the person's
  own included, follows the plain statement of what it names. It appears only
  as a pointer, where the person needs to find the thing. Where a name or a
  notation is itself the decision, the candidates follow the plain statement
  of what they express.
- **Reach every part that the person reads.** That is the message, a
  question's header, each option's label and description, and the text of any
  figure drawn for it.
- **Follow the house style.** Prose for a person follows the points of the
  house style wherever their form occurs. A text with no document contract
  takes the house style directly. A comparison of options follows the
  teaching rule on comparison.
- **Read the teaching rules and the house style.** Before its first text for
  a person, the session loads `writing-documents`. It reads
  `references/teaching-the-reader.md` and `references/house-style.md` there.

## What the skill forbids

- A text for a person does not need decoding of compressed technical
  shorthand.
- No word budget sets the length of an explanation.
- Using, quoting or asking about a term does not count as evidence that the
  person knows it.
- The session does not replace a name that the person used with a synonym.
- An identifier, code or file name does not come before the plain statement
  of what it names, in any part that the person reads.

## What the skill leaves the agent free to do

- A term needs no definition when the conversation already explained it, or
  when the person showed that they know what the point needs of it.
- The session may put detail in a linked section or a separate evidence
  document, outside the main explanation.
- An identifier may appear as a pointer where the person needs to find the
  thing.
- The person's explicit request for one output overrides the skill for that
  output.

## Reach

Before the move, two reaches applied:

- The section "Human-facing communication" bound every reply of every Grove
  session.
- The rules on terms, the house style and plain names bound only a question
  in an exchange of a `requirements` or `design` session.

Follow-up A of `looper-decisions-k100` widened the second reach. The rules on
terms and plain names now bind every text for a person, not only a question.
The rule on plain names carries the teaching rules, and the skill also holds
the house style for that prose. So both of those reach every text for a
person too. The owner's answer to question 7 and the owner's principle for
that sitting give the reason.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in provenance
notes. Grove's part is the load in the common skill's section "Communicating
with a person". That section loads this skill and `asking-a-person-to-decide`
in every session.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| "the human" | "the person" | the whole skill |
| "the exchange" | "the conversation" | the rules on terms and plain names |
| "Before a trade-off", "what the trade-off needs of it" | "Before a point", "what the point needs of it" | the rule on terms |
| "the question defines it", "the question says which is meant", "A question reasons with plain names" | "the text defines it", "the text says which is meant", "The text reasons with plain names" | the rules on terms and plain names |
| "Prose handed to the human in the exchange" | "Prose for a person" | the rules on the house style and plain names |
| "as the first rule of this list defines both" | "as the rule on terms above defines both" | the rule on plain names |
| "every part the human decides from", "any view drawn for it" | "every part the person reads", "any figure drawn for it" | the rule on plain names |
| "The exchange has no document contract, so its prose takes the house style directly" | "A text with no document contract takes the house style directly" | "Follow the house style" |
| "which this section does not restate" | "which this skill does not restate" | "Follow the house style" |
| "Load the `writing-documents` skill before the exchange" | a load before the first text for a person | "Where the teaching rules and the house style are" |

## Pinned wording

The communication manifest pins four rows of this skill. Their trigger is
`on(writing a text for a person) @ grove/SKILL.md`, which binds every kind:

- `clear-communication-cites-writing-in-controlled-english-with-fallback` pins the
  binding sentence of the citation of the writing rules. The citation left the
  registry of `looper/crates/grove/tests/plugin_fallback.rs`.
- `vocabulary-before-trade-off` keeps its phrase.
- `exchange-prose-follows-the-house-style` keeps its phrase.
- `exchange-reaches-the-teaching-rules` takes the phrase "The rules reach
  every part the person reads". The retired wording is in the list of removed
  paraphrases.

The three moved rows had the trigger "handing a question back to a human".
Their new trigger states the wider reach. The runner reads the file of a
trigger and not its words, so no check differs.
