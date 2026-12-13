# asking-a-person-to-decide: intended semantics

This record states what the general skill `asking-a-person-to-decide` makes
an agent do, what it forbids the agent, and what it leaves the agent free to
do. The agent is any session that asks a person to decide. It is also a
session that writes questions for a later session to put to a person. A
review compares each later change of the skill with this record. A change
that would make the record false is substantive, and the owner decides it.

The skill is new in `person-skills-k185`. That task moved its rules out of
Grove's common skill, `grove`, by the design of `core-rules-move-k94` and the
owner's decisions in `looper-decisions-k100`. The owner named the skill in
follow-up A of that sitting. The task replaced Grove's words with words for
any session, as `docs/adr/skills-are-layered-by-subject.md` directs. It also
wrote four texts that the owner approved in that sitting.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove/references/execute.md`. The request
  in three parts was the section "Handing a question back to a human". The
  rules on the problem, the restatement and a view were in its subsection
  "The exchange in a requirements or design session". That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** The text adapts no public prior art.
- **Changes before the move.** The conversion `spine-loop-conversion-k112`
  and the cleanup `spine-loop-k95` reworded the file by the writing rules.
  The record `skills/looper/docs/semantics/grove.md` gives their readings.
- **The approved texts.** The running log of `looper-decisions-k100` holds
  them, each with the owner's decision:
  - Question 1: the scope sentence, "These rules bind each exchange in which
    a session asks a person to decide."
  - Question 2: the clause "in the same message that asks for the decision"
    in the restatement rule.
  - Question 3: the rule on questions for a later session.
  - Question 4 and its follow-up: the checklist, with its first line on the
    order of a request.
- **The plain message.** The owner chose this change in the second side
  question of `design-decisions-k106`. Lessons L144 and L150 in
  `launcher/docs/documentation-lessons.md` describe what the dialogs returned.
- **Agreement without a restatement.** The owner approved the addition in
  `agreement-without-restatement-k216`. Lesson L109 in
  `launcher/docs/documentation-lessons.md` gives an example.

## Purpose and when the skill applies

The skill lets a session ask a person to decide, so that the person chooses
from what the question says. Its rules bind each exchange in which a session
asks a person to decide. The description names two occasions: before the
session writes such a question, and before it writes questions that a later
session will ask a person.

A question is also a text for a person, so the rules of
`communicating-clearly` bind it too. The skill loads that skill before a
question. The rules on terms and plain names are there.

A Grove session reaches the skill through directed loads. The common skill
loads it in every session. `references/execute.md` loads it before a session
hands a question back. `references/decompose.md` loads it before a session
writes a leaf that holds questions for a person.

## What the skill makes the agent do

- **Check each question against the checklist before it sends it.** The
  checklist has eight lines. The first gives the order of a request, from the
  writing rules' file on decision requests. The other seven restate the rules
  of this skill and of `communicating-clearly`, in short. The full rules
  settle any doubt.
- **Name the trade-off that it wants input on.** A vague invitation, such as
  "Let me know if you have any questions", is not a prompt. The request has
  three parts:
  - The specific trade-off: the decision, and the two or three ways it could
    go.
  - A recommended answer.
  - The evidence behind the recommendation, so that a disagreement is a
    debate about the evidence.
- **State the problem and its cost before any option.**
- **Ask for the person's own sentence at an agreement point.** An agreement
  point is a spec, or a decision that meets the bar of a decision record.
  The session sends one plain message. It asks for the choice and one
  sentence that restates the decision in the person's own words.
  In a dialog the person can choose an option and skip the note.
  A plain message lets the person give both in one reply,
  but they may still give only the choice.
  When the person restates the decision, the session records the
  restatement beside their answer.
  When the person agrees without restating the decision, the session
  quotes their reply exactly. It says that the person gave no restatement.
  It keeps the summary that the person accepted beside their reply.

  The rule holds for a choice between options and for the approval of a
  spec. Before it asks, the session loads `recording-decisions` to tell
  whether a decision meets the bar of a record. It loads `writing-specs` to
  tell whether a design reaches an agreement point. `process-skills-k187`
  added these loads, as the node brief's map directs. The two skills did
  not exist when this skill was written.
- **Word questions for a later session plainly.** When a text hands questions
  to a later session that will put them to a person, it words each question
  and each option plainly. Internal codes, such as the code of an item or an
  option, go into a separate table. The session that asks and records the
  answers uses that table.
- **Load `drawing-figures` before it draws a view for a question.** The
  figure rules bind each view that the session draws for the person.

## What the skill forbids

- A vague invitation does not stand in for a request.
- A request does not withhold a recommendation.
- No option comes before the problem and its cost.
- At an agreement point, the session does not ask for the decision in a
  dialog with options.
  This holds even when the dialog lets the person add a note.
  The session does not ask for the person's sentence after the person chose.
- An internal code never appears in a question, its header, or an option's
  label or description.

## What the skill leaves the agent free to do

- The session chooses the evidence that supports its recommendation.
- The session may discuss the options with the person before the person
  chooses.
- A decision that is not an agreement point needs no sentence from the
  person.
- The session that asks may use the table of internal codes to record the
  answers.

## Reach

Before the move, two reaches applied:

- The request in three parts bound every Grove session that handed a
  question back to a person.
- The rules on the problem, the restatement and a view bound only an
  exchange of a `requirements` or `design` session.

Question 1 of `looper-decisions-k100` widened the second reach. The rules now
bind each exchange in which a session asks a person to decide. No rule
became always-on.

## The checklist and its draft

The owner approved the draft checklist of question 4, with its follow-up
line. The applying task may change the draft's words only to match the
rules. The running log of `person-skills-k185` holds the draft as the owner
saw it. The table shows the three changes that brought the draft into
line with the rules at the time of the move.

| Draft | Skill | Rule that it matches |
|---|---|---|
| "unless the person already knows it" | "Skip a term only when the conversation already explained it, or the person has shown that they know it. When the person voices a doubt about its meaning, explain it, whatever came before." | The rule on terms of `communicating-clearly`, with both of its exceptions and its clause on a voiced doubt |
| "each option and any diagram" | "each option and any figure" | The rule on plain names, which names "any figure drawn for it" |
| the example "the review of the loop part (`spine-loop-k166`)", not "k166 found" | the example "the review of the start-up code (`PROJ-166`)", not "PROJ-166 found" | A general skill names no Grove task, by the record on layers |

The review `looper-changes-k193` found that the first change kept only one
of the two exceptions of the rule on terms. It also lost the clause on a
voiced doubt. `looper-changes-k194` restored both, so the line now matches
the rule.

The draft asked for the person's own sentence in the same message as
the request to decide. After the second side question of
`design-decisions-k106`, the checklist also specifies the medium.
The session sends one plain message outside any dialog with options.

The skill also names the writing rules' file on decision requests by its
path, `../writing-in-controlled-english/references/decision-requests.md`. A path,
and not a directed load, keeps the switch of the writing rules in force. A
load of `writing-in-controlled-english` would apply its rules when a person has
turned them off.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in provenance
notes. Grove keeps three parts:

- The common skill's section "Communicating with a person" loads this skill
  in every session.
- `references/execute.md` keeps the handoff for required input. A session
  that waits for an answer keeps its leaf live and its interactive session
  open, and it runs no ending command. The section loads this skill before a
  session hands a question back.
- `references/decompose.md` loads this skill before a session writes a leaf
  that holds questions for a person.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| "the human" | "the person" | the whole skill |
| "A handback has three parts, and the third is what makes the escalation answerable" | "Such a request has three parts, and the third is what makes the request answerable" | "Name the trade-off" |
| "That turns an escalation into a decision instead of an open-ended handback" | "That turns the request into a decision instead of an open-ended question" | "Name the trade-off" |
| "a decision that meets the ADR bar" | "a decision that meets the bar of a decision record" | the restatement rule |
| "A view drawn for the exchange meets the figure rules of `drawing-figures`" | a load of `drawing-figures` before a view for a question | "Draw a view for a question" |

## Pinned wording

The communication manifest pins four rows of this skill:

- `escalation-names-the-tradeoff` and `problem-before-proposal` keep their
  phrases and their trigger, `on(handing a question back to a human) @
  grove/SKILL.md`.
- `restate-agreement-point-decisions` keeps its trigger. Its phrase is now
  "asks the person to restate the decision in their own words, in the same
  message that asks for the decision". The retired wording is in the list of
  removed paraphrases.
- `questions-for-a-later-session-are-plain` is new. It pins the rule of
  question 3, with the trigger `on(writing a leaf that holds questions for a
  person) @ grove/references/decompose.md`.

The checklist has no row. It restates rules that other rows pin, and its
words differ from each pinned phrase.
