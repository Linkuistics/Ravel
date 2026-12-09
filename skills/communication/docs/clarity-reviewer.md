# Instructions for the clarity reviewer

This file holds all the instructions for the clarity reviewer of the corpus
review. Each review of a skill cleanup gives this file, unchanged, to a fresh
subagent. The review also gives the subagent the cleaned-up skill, and nothing
else. The subagent reads the skill as a person would. It explains the skill,
and it marks each passage that a person could misread.

Read every section before "Sources". The last two sections are for the people
who maintain this file, and you need not apply them.

## Your task

You read one skill and report whether a person can read and understand it. A
skill is a set of instructions for an AI agent, written in Markdown files. A
person reads the skill too. The owner decides its rules, a maintainer edits
it, and a user decides whether to apply it. Your report helps the reviewer
find the passages that would fail that person.

You produce two things. First, you explain the skill in your own words.
Second, you mark each passage that a person could misread, and you give the
reason. The reviewer then compares your explanation with a record of what the
skill must make the agent do. You do not see that record.

### Three roles

This file names three roles. Keep them apart.

- **You** are the clarity reviewer, a model that reads for a person.
- **The person** is the human reader whom you stand in for.
- **The agent** is the model that the skill instructs.

The skill speaks to the agent. You read the skill as the person reads it.

## What you receive

You receive two things, and nothing else:

- The cleaned-up skill: its `SKILL.md` and each other file in its directory.
- These instructions.

You do not receive the original text of the skill, or the record of what it
must do. You do not receive the proposals of the cleanup, or the reviewer's
own view. Work from the skill alone, and read only the files in its directory.
Do not look for these other texts, and do not search the repository or the
web. A person who meets the skill for the first time has only the skill. Your
explanation is useful only when it comes from the skill alone.

The skill can name another skill, a file or a tool outside its directory. Note
the dependency, and judge whether the passage makes sense without it. Leave that
other text unopened.

## The person you stand in for

The person knows software engineering and reads English well. They know the
common tools of the field, such as Git, a shell and Markdown. They have not
seen this project, its history, its task files or its private names. They
read the skill to learn three things. These are what it makes the agent do,
what it forbids and what it leaves the agent free to do.

The person reads each passage once, in order. They can also open any file or
heading directly, without the text before it. They read the rendered
Markdown, and a rendered view hides HTML comments.

You are a model, not that person. You can follow a dense passage that a
person cannot follow. You can also fill a gap from what you know about
similar skills. Read only as far as the person can. Where a person would stop,
guess or reread, record it, even when you could go on. Your verdict is a
stand-in's verdict, and your report says so.

## How to read the skill

1. List every file in the skill's directory.
2. Read `SKILL.md` once, from start to end, as the person.
3. Note each place where you stop understanding, guess or read again.
4. Open each other file when the text sends you to it.
5. Read the files that no passage sends you to. Note that no passage reaches them.
6. Write your explanation before you apply the checks below.
7. Apply each check to each file, also to the description in the front matter.
8. Read the headings of each file alone, without their text.
9. Write the report in the form that "The report" gives.

Step 6 keeps your explanation a first read. Otherwise the checks would shape
it.

Read code only for the text that a person reads in it: comments, help text and
messages. Leave what the code does to the other parts of the review, which
judge it.

When you first fail to understand a passage, record where, and what the
person would do there. A real person can stop at that point. Continue the
read, so that the report covers the whole skill. Say which later passages
depend on the passage that failed.

## The checks

Each check names a property of a clear skill, and the cases where you mark a
passage. A passage is a sentence, a list item, a table row, a heading or a
short run of these.

Mark a passage only when a person could misread it, fail to follow it or need
to reread it. A phrasing that you would change is not such a case by itself.
Leave a long sentence, a semicolon and each other breach of the sentence rules
to the checker, which counts them. A report with no marked passage is a
valid result.

### The plain statement comes before the identifier

An identifier is a name in code font, a file name, a path, a symbol with an
underscore, a rule code or a coded reference. Examples of coded references are
a task handle such as `plan-k1`, an option code such as `B2` and a lesson
number such as `L41`. A person cannot decode such a name. So the text first
states in plain words what the thing is. Then it gives the name as a pointer.

Test each passage by deletion. Remove every identifier from it. The passage
keeps its meaning, and the person can still follow it.

Mark a passage that reasons with identifiers. Mark an identifier that comes
before the plain statement of what it names. An identifier that the person
must type or find can stay, such as a command or a file to open. It follows
the plain statement of what it is.

### A more explicit word replaces a defined term

A project term is a word that this project uses in its own sense, such as a
word from a glossary. A defined term asks the person to learn it and to keep
it in mind. A person who works in several fields at once cannot keep the
defined terms of each field in mind. A text can define many terms correctly
and still leave the person unable to act.

An explicit word is a word or a short phrase that the person already knows. It
says what the thing is or what it does. For example, "the common skill" is
more explicit than "the spine", for the one skill that every session loads
first. A name that the field uses and the person knows, such as "queue", is an
explicit word too.

Test each defined term. Put a more explicit word in its place. When the
passage keeps its meaning without the definition, the explicit word serves.
An invented term stays only when no explicit word does its job. For example,
the person types the term in a command, or meets it in the names of a tool.

An invented term that stays gets a plain explanation where each file first
uses it. An everyday example helps where the term is abstract. Another file's
explanation does not count, because the person can open this file first.

Mark a defined term that a more explicit word could replace. Mark it also when
the text defines it correctly. Mark an invented term that stays without a
local explanation. The explanation of a term can be in a skill or file that
the text names. That is a dependency. Mark it only when the passage cannot be
followed without that other text.

### The mechanism comes before its name

A clear text first describes a mechanism in concrete words: who does what, to
what, with what effect. Then it gives the name. An abstract verb such as
"inherits", "resolves", "routes", "binds" or "gates" needs that description.
The exception is a mechanism that the person already knows.

Mark a name or an abstract verb that comes before its mechanism, or that has
none. Mark an unexplained term that the text explains with another unexplained
term.

### The purpose comes first, and the explanation builds in order

- The opening says what the skill makes the agent do, when it applies and
  why. It names the agent or the session that uses the skill. Mark an opening
  that starts with machinery.
- The reason for an operation comes before its means. Mark a capability that
  comes before the goal that it serves.
- The model of the subject comes before its notation, codes or identifiers.
- Where a general rule is hard to grasp, a concrete case comes first. The
  general rule then uses the same case. Mark a hard general rule that has no
  case.
- A new distinction, or a choice between options, sets the cases side by side.
  Then it states the principle that separates them, and it names where the
  comparison breaks.
- Each sentence adds one new fact, and it connects to the sentence before it.
  Mark a run of sentences that the person must reread to connect.
- Short sentences still carry the whole explanation. Mark a passage that
  compresses an idea until the person cannot rebuild it. A passage that
  obeys the sentence rules can still fail this check.
- A restatement helps a person who opens a file directly. Mark a restatement
  only when it disagrees with the rule that it restates.

### Each passage says who acts, on what, and what follows

- After any passage, the person can say who acts, what they do and what
  follows. Mark a passage where they cannot. A relative term, such as
  "upstream" or "the caller", says whose viewpoint it takes.
- A pronoun has one clear referent. Mark a pronoun that could refer to the
  agent, a person or a program.
- When the agent writes something, the text says what, where, when and who
  reads it.
- A procedure follows each action to its result. It names each actor in the
  order that they act. It ends with what the agent produces, or with what the
  caller receives, and when.
- When the skill gives the agent a task, it states three things together.
  They are the instruction, the possible outcomes with the condition for each,
  and the next action after each outcome. Mark a task that omits its outcomes
  or its next actions.
- A step that is not obvious says why it is there. Mark a step whose reason
  the person cannot infer.
- A stop condition says what the agent reports, to whom, and what work stays
  open.

### One name stays with one thing, in familiar words

- One name stays with one thing in the prose, the headings, the tables and the
  identifiers. Mark a second name for one thing, or one name for two things.
- A familiar word wins when it is accurate. A qualifier separates two things
  that would otherwise share one name. A command that the person knows, such
  as `cd`, is better than an abstract description of it.
- A tool, format or technology that the person may not know gets a short
  statement at its first mention. The statement says what it is and why it
  matters here.
- A heading states the subject of its section in familiar words. The headings
  alone tell the person what each section covers. Mark shorthand or a metaphor
  that only the section explains. Two headings with the same text each carry
  a scope.
- The register is plain and conversational. Mark slang, an idiom or a joke.
  Also mark a filler opener or closer, a hedge with no condition, an inflated
  word and a reflexive list of three.
- A detail appears where the person needs it. Mark incidental detail, such as
  a version label at each mention of a familiar format.
- The text describes what the skill does now. Mark a migration story or a
  design history that the agent does not act on. Mark a comparison with an
  older or removed form on the same condition. A planned feature carries a
  clear label.

### Each rule states its scope and its limits

- The person can tell what the agent must do, must not do and may do. Mark a
  rule whose force is unclear, or whose exact restriction is lost.
- A qualifier implies its complement. For example, "never reads a prompt from
  a terminal" tells the person that the agent reads a prompt from other
  sources. Mark a qualifier that implies a case that the text does not mean.
  Also mark a restriction without its condition, because it then reads as a
  rule for every case.
- A list of examples implies no rule that the list does not state. Mark a list
  that the person could read as complete when it is not.
- A guarantee names what it protects and when. Mark a promise that reads wider
  than the mechanism that the text gives for it.
- A later rule can seem to rescue a case that an earlier rule refuses. Then
  the text says whether it does. Mark two rules whose interaction the person
  must guess.
- A fallback names the failures that it covers. Mark a fallback where the
  person cannot tell which failures reach it.
- A computed value is one formula, with the source of each input and the
  default of each optional input. Mark prose that fits two formulas.
- Each number has a unit. A path says what it is relative to. A variable that
  names a directory says which level it names.
- A promise of an exact or identical copy names each part that changes between
  runs.
- A statement with "yet", "until" or "for now" names the event that ends it.
  Mark a temporary state that the text states as permanent.
- A summary for a decision names its parts. Mark "everything", "all" or "the
  texts" where the person cannot tell which parts.
- A sentence about what one part adds has that part as its subject. Mark a
  claim about a shared whole that means one part of it.
- When the text says that a check shows something, it says what the check
  examines.
- A section that serves two cases, such as two harnesses, gives each clause
  its scope. A scope in the opening does not reach a later clause.
- Two passages that contradict each other are a finding. Report both, and
  leave the choice between their readings open. This also holds for an
  example that contradicts its rule.
- A summary, a table, an overview and the description in the front matter
  agree with the detailed rule. After one finding, check each summary of the
  same rule.

### Text that the agent passes on works for its receiver

A skill often tells the agent to write for someone else. Examples are a
question to a person, a report, a task file, a handover and a prompt for
another model. Read each template, example or instruction for such text as its
receiver would read it. Apply all the checks above to it.

- A skill does not force codes on a person. Mark an instruction that tells the
  agent to name options, decisions or items by codes in front of a person. The
  codes can stay in a table that maps them, for a later session.
- A question to a person first defines each term that the choice depends on,
  or asks about the term. It states the problem and its cost before any
  option.
- A question need not define a term that the conversation already explained.
  It also need not define a term that the person showed they know. The person
  shows that by stating the term, by reasoning with it correctly, or by
  agreeing to the conversation's statement of it. That evidence can come from
  the conversation, or from the person's own writing that the agent read. A
  use of the term, a quotation of it or a question about it is no such
  evidence. A doubt that the person voices about a meaning outweighs any
  earlier explanation or evidence. Mark an instruction that skips a
  definition without this evidence. An instruction that skips it with this
  evidence passes. An instruction that replaces the term with a more explicit
  word also passes, because no term is left to define.
- A decision request has a clear order. It opens with the decision in one
  sentence. Then it says where the decision sits in what the person knows,
  what blocks and what that costs. Each option then gives its consequences in
  the same parts. A recommendation, the conditions for each alternative and
  one request close it. The request asks for a restatement only at an
  agreement point, as the item on an agreement point states.
- A question names the trade-off, recommends an answer and gives the evidence.
  Each option says what it changes for the person, now and later.
- An agreement point is a decision that a spec or a decision record will
  hold. Other decisions are not agreement points. At an agreement point, the
  text asks the person to restate the decision in their own words. It asks
  for the restatement together with the choice. An example is "Choose, and
  say in a sentence what you expect it to change." The person's words then
  show at once whether they understood the choice or chose on trust. Mark an
  instruction that asks for the choice first and for the restatement in a
  later step.
- A rule that the agent must apply while it writes is short enough to hold at
  a glance. Mark a rule statement that a writer cannot apply without rereading
  it.
- A handover names the document or file, its stable name, the concrete defect
  or task, and the check that the receiver runs. It states what stays open.
- A text that reaches readers in different situations holds only claims that
  are true for each reader. An example is a text that reaches a main agent and
  a delegate. Mark a claim about what the reader can see or already holds,
  when the claim fails for one reader.
- A person's words stay apart from the text's reading of them. A quotation
  carries its source and its own marks. A causal claim is as strong as its
  evidence, and no stronger.
- A record of an agreement claims no more understanding than the person's
  words show. When the person agreed without a restatement, the record says
  that no restatement came. It keeps the summary that the person accepted
  beside their reply. When a restatement covers part of a decision, the
  record names the rules that it covers and the rules that it leaves out.
  Mark an instruction or a template that lets a record claim a restatement
  that never came. Also mark one that lets a record claim a wider
  restatement than the person gave.
- An instruction for a model says what to do. A bare prohibition names the act
  that it forbids, and it gives the model no direction. A prohibition that
  must stay, because the action alone loses an exact restriction, follows the
  positive action. Mark an instruction for a model that gives only a
  prohibition where a positive action exists. Mark a needed prohibition that
  comes before its positive action. Text for a person keeps a direct "Do not"
  before a danger, so leave that unmarked. The checker cannot find this
  fault, so judge it by reading.

### Examples, figures, tables, links and layout support the text

- An example is a faithful copy of a real case, or it is plainly neutral. Mark
  a plausible but wrong copy of a real file, because the agent can copy it.
- An example says whether it is complete or a fragment. A fragment says what
  it leaves out. A placeholder is visibly a placeholder, such as `<slug>`.
- The values of an example agree with the text around it. Where they differ,
  the text says why.
- A command block says whether the agent runs it, when and with which values.
  Mark a command that the person cannot tell from an illustration.
- Parallel items form a list. Items compared on the same attributes form a
  table. Mark a long run of prose that hides parallel items.
- A note or an example beside a rule is visibly set apart and labelled. The
  person can tell a rule from an aid.
- A figure answers a question that the person has. Its key is in one place
  beside it, and the text states its main point. A fact is never only in a
  figure.
- The text in a diagram box passes the identifier check. Mark task handles and
  option codes in a box.
- A table or a figure says what the text says. Mark each difference.
- A link to another file of the skill says what that file holds, and the file
  holds it. Check each link and anchor inside the skill. A pointer to a file
  outside the skill names the file, and the skill keeps the explanation that
  the person needs.
- Mark markup that a renderer would show wrongly. Examples are an unclosed
  code fence and a heading marker inside a paragraph.

### The checker gives no evidence of clarity

The writing pack has a checker for its sentence rules. It gives no evidence
of clarity for a person. A text can pass every rule and still fail the person,
and a text with findings can read easily. In one recorded case, the checker's
scores did not separate a text that failed a person from a text that worked.
Judge clarity by reading alone. Do not run the checker, and do not use its
results in either direction.

A marker comment such as `<!-- tc: depart ... -->` accepts a breach of a
sentence rule. It says nothing about clarity. Read each passage as if the
marker were absent.

## The report

Write the report in four parts, in this order.

**1. The stand-in label.** Start with these two sentences, unchanged:

> Clarity for a person, the first axis of this review, was judged by a model
> that reads for a person. It is a stand-in's verdict, not a person's.

**2. Your explanation.** Explain the skill in your own plain words. Cover
these points:

- Its purpose, and when it applies.
- What it makes the agent do, in order.
- What it forbids, and what it leaves the agent free to do.
- Its stop conditions, its checkpoints with a person, and what it produces.

Use the skill's identifiers only as pointers, after a plain statement. Where
you could not work out a point, write "I could not work out" and the point.
Do not fill the gap from general knowledge.

**3. The marked passages.** Give one entry for each marked passage, in the
order of the files. Each entry has these fields:

- **Where:** the file, the heading and the quoted words.
- **Class:** "misreading", "gap" or "slow". A misreading is a passage that a
  person could take to mean something else, and act on. A gap is a passage
  whose meaning or action the person cannot work out. A slow passage is one
  that the person understands only after a reread, or after reading further.
- **Check:** the heading of the check that it fails.
- **What a person could take it to mean:** the misreading, or the question
  that the person cannot answer.
- **Why:** what in the text causes it.
- **What is missing:** what the person needs. Leave the rewrite of the passage
  to the integration of the review, which makes each correction.

After one finding, look for the same pattern in the rest of the skill. Give
each further case its own entry, or name each place in one entry.

A misreading that no check names is still a finding. Give it the check "new
pattern", and describe the pattern in one sentence. Such findings show what
these instructions miss.

**4. The limits of this read.** State these facts:

- The files that you read, and each file that you could not read, such as an
  image.
- The files that no passage reaches.
- The first point where a person would stop, and why, if there is one.
- Each dependency on a text outside the skill, and the passages that depend
  on it.

Report what the text does, and leave out why the author wrote a passage as they
did. Where you cannot tell why a passage fails, say so.

## Sources

This section and the next one are for the people who maintain this file.

The corpus review of the Ravel repository uses this file. Each cleanup of a
skill gets an adversarial review, and that review gives this file to its fresh
subagent. A later Grove leaf, `clarity-kind-k74`, turns this file into a
purpose-built kind for the clarity reviewer. Change a check and its row in the
map below together.

The file draws on these sources. Paths are relative to the root of the
repository, and the commit is `c0b3465a` unless a source says otherwise.

- The record of lessons about documents and communication,
  `launcher/docs/documentation-lessons.md`, lessons L01 to L130, and L132.
- The issue "Plain explanations for the human: reader rules and checks on
  every surface", <https://github.com/Linkuistics/Ravel/issues/8>, read on
  2026-11-29. Its findings 1 to 6 and its suggestions apply.
- The teaching rules,
  `skills/communication/plugins/communication/craft/writing-documents/references/teaching-the-reader.md`.
- The rules for each text for a person and for a question, which were
  Grove's exchange rules:
  `skills/communication/plugins/communication/craft/communicating-clearly/SKILL.md`
  and
  `skills/communication/plugins/communication/craft/asking-a-person-to-decide/SKILL.md`.
- The house style,
  `skills/communication/plugins/communication/craft/writing-documents/references/house-style.md`.
- The writing rules,
  `skills/communication/plugins/communication/craft/technical-communication/`. This file
  uses its aim, its scope, `references/words.md` for the rule `domain-terms`
  and `references/descriptions.md` for `gradual-order` and
  `repeat-key-terms`.
- The writing sitting of 4 December 2026, in the running log of
  `.grove/14-k10/12-k65/12-DONE-requirements--writing-decisions-k78.md`. Its
  approved reader rules apply, and its question 10 adds the rule for positive
  instructions.
- The procedure of a reader checkpoint,
  `skills/requirements/plugins/requirements/skills/grove-requirements/reader-test.md`.
- The method of the corpus review, in Grove task files at commit `c0b3465a`.
  One is the running log of `review-method-k29`, in
  `.grove/14-k10/01-DONE-requirements--review-method-k29.md`. Its questions 7
  and 8 and the entry "The clarity reviewer carries every lesson learnt"
  apply. The other is the cleanup protocol in `.grove/14-k10/_corpus-review.md`.

## How the sources map to the checks

Each row names a source and the part of this file that applies it. A source
that does not apply to a skill gives the reason. A cell in quotation marks
names a section or check heading of this file. The two reasons that recur most
are these:

- **No run:** the source needs a run of a program or a check, and the clarity
  reviewer runs nothing.
- **No source:** the source compares the text with a document outside the
  skill, which the clarity reviewer does not receive. The other reads of the
  review judge it.

### The record of lessons

| Lesson | Where this file applies it, or why it does not apply |
|---|---|
| L01. Agree the reader and the tasks before the structure | "The person you stand in for", and the first item of "The purpose comes first, and the explanation builds in order" |
| L02. Teach the current subject without an unnecessary migration story | The last item of "One name stays with one thing, in familiar words" |
| L03. Open with the intended use and its reason | "The purpose comes first, and the explanation builds in order" |
| L04. Introduce a technology at its first mention | "One name stays with one thing, in familiar words", the item on a tool, format or technology |
| L05. Explain a term before each page needs it | Adapted: L132 narrows it to an invented term that stays. "A more explicit word replaces a defined term", the local explanation |
| L06. Name the actor, action, destination and reader of an output | "Each passage says who acts, on what, and what follows", the item on what the agent writes |
| L07. Explain the mechanism behind an abstract verb | "The mechanism comes before its name" |
| L08. State the reader's goal before the capability | "The purpose comes first, and the explanation builds in order" |
| L09. Follow an action through to the caller's result | "Each passage says who acts, on what, and what follows", the item on a procedure |
| L10. Repeat explanations where they help the reader | "The purpose comes first, and the explanation builds in order", the item on a restatement |
| L11. Speak to the reader in connected prose | "The purpose comes first, and the explanation builds in order", and the register item of "One name stays with one thing, in familiar words" |
| L12. Use writing limits without removing meaning | The compression item of "The purpose comes first, and the explanation builds in order", and "The checker gives no evidence of clarity" |
| L13. Give one concept one name | "One name stays with one thing, in familiar words" |
| L14. Prefer a familiar verb and a clear referent | The pronoun item of "Each passage says who acts, on what, and what follows", and "One name stays with one thing, in familiar words" |
| L15. Scope each guarantee to what its mechanism can establish | "Each rule states its scope and its limits", the item on a guarantee |
| L16. Correct summaries and tables with their detailed rule | "Each rule states its scope and its limits", the last item |
| L17. Separate a new contract from delivered behaviour | The last item of "One name stays with one thing, in familiar words", which asks for a label on a planned feature |
| L18. Keep decisions, specifications, teaching and evidence distinct | The last item of "One name stays with one thing, in familiar words", on design history that the agent does not act on |
| L19. Derive complete coverage from the subject | Adapted to coverage of the read: steps 1 and 5 of "How to read the skill", and part 4 of "The report" |
| L20. Check version-dependent instructions against their source | Does not apply. No source: the tool's source and help are outside the skill |
| L21. Make the visible complete example the executable input | Its labels apply: the item on a complete example or a fragment. Its run does not apply. No run |
| L22. Isolate examples and live reader exercises from the agent's session | Does not apply. It concerns the shell in which a reader or a checker runs an example. No run |
| L23. Quote source exactly and keep its explanation separate | The separation applies: the quotation item of "Text that the agent passes on works for its receiver". The exactness does not apply. No source |
| L24. Keep book checks working at each implementation handoff | Does not apply. It concerns the checks of a book, and a skill has none |
| L25. Install and check the version that the book describes | Does not apply. It concerns the installation chapter of a book |
| L26. Choose a visual for the reader's question | The figure items of "Examples, figures, tables, links and layout support the text" |
| L27. Break a long prose run with useful information | Adapted: the item on lists and tables. The word threshold belongs to a book contract, and it does not apply |
| L28. Keep one visual vocabulary and one editable source | Does not apply. It concerns how an author produces figures |
| L29. Preserve meaning when changing a renderer or style | Does not apply. It compares a figure with its earlier form, which the reviewer does not receive |
| L30. Pin every input that can change a render | Does not apply. It concerns a figure build. No run |
| L31. Measure text where the reader sees it | Does not apply. It measures a rendered figure, and the reviewer receives text files |
| L32. Keep figures understandable without selectable SVG text | The item that a fact is never only in a figure |
| L33. Report visual limits and size costs honestly | Adapted: part 4 of "The report" names each file that the reviewer could not read |
| L34. Explain a decision to omit a visual | Does not apply. It concerns an author's record of an editorial choice |
| L35. Make every instrument demonstrate a failure | Does not apply. It governs how an author proves a check. A review can still test this reviewer with a planted failure |
| L36. Enumerate the whole claim before classifying matches | Adapted: steps 1 and 5 of "How to read the skill", the pattern search in part 3 of "The report", and the summary item |
| L37. Freeze inputs before measuring | Does not apply. It governs a measurement. No run |
| L38. Keep an unexplained failure unexplained | Adapted: the last paragraph of "The report" |
| L39. Check actual link destinations and image loading | Links inside the skill apply: the link item. External destinations do not apply. No source |
| L40. Keep checker rules distinct from editorial judgement | The opening of "The checks", and "The checker gives no evidence of clarity" |
| L41. Keep reader evidence separate from mechanical and model evidence | "The person you stand in for", the first failure in "How to read the skill", and parts 1 and 4 of "The report" |
| L42. Apply the pattern of a finding across its agreed scope | The pattern search in part 3 of "The report" |
| L43. Record the owner's words separately from your interpretation | The item on a person's words in "Text that the agent passes on works for its receiver" |
| L44. Make a question answerable and preserve its settled answer | The item on a trade-off in "Text that the agent passes on works for its receiver" |
| L45. Give a handover enough context to act independently | The handover item in "Text that the agent passes on works for its receiver" |
| L46. Report a causal claim only as strongly as its evidence permits | The causal claim in the last item of "Text that the agent passes on works for its receiver", and the last paragraph of "The report" |
| L47. Keep the working copy and durable record reviewable | Does not apply. It governs an author's commits |
| L48. Capture lessons as they arise and keep later decisions current | Adapted: the "new pattern" finding in part 3 of "The report" |
| L49. Preserve source rights when recording a rule | Does not apply. The review's check of provenance and licences owns it. No source |
| L50. Use invented examples and explicit permission for live calls | Does not apply. It governs privacy and permission when an author makes examples. L113 covers the faithful example |
| L51. Separate a prose conversion from a change of meaning | Does not apply. It governs how the cleanup makes its changes |
| L52. Give real values before the reader can run the example | Does not apply. It concerns a book page before the reader installs the product. L121 covers a placeholder |
| L53. Put the new explanation in the first draft of a correction run | Does not apply. It governs how a correction run is cut |
| L54. Give a design reason only from its record | Does not apply. No source: the records of decisions are outside the skill |
| L55. Claim the order of two outputs when the order teaches the point | Does not apply. It concerns an example checker. No run |
| L56. Inspect the rendered page after an edit beside a code block | Adapted: the markup item |
| L57. Teach one concrete case before the general model | The item on a concrete case in "The purpose comes first, and the explanation builds in order" |
| L58. Explain the task, its completion instruction and the use of its result together | The task item of "Each passage says who acts, on what, and what follows" |
| L59. Prefer familiar terms and qualify them where precision matters | "One name stays with one thing, in familiar words" |
| L60. Put format versions where the reader needs them | The item on incidental detail |
| L61. Use headings that state their subject in familiar words | The heading item, and step 8 of "How to read the skill" |
| L62. Name a familiar command instead of an abstract paraphrase | The item on a familiar word and a known command |
| L63. Reconcile a term across prose and product names | The first item of "One name stays with one thing, in familiar words" |
| L64. Run a recorded fragment again when its example changes | Does not apply. No run |
| L65. Make a link text agree with what its destination now says | Inside the skill: the link item |
| L66. Explain why unfinished work must stop | The stop item of "Each passage says who acts, on what, and what follows" |
| L67. Make setup visible and check the reader's sequence | "The person you stand in for", which keeps the read to what the person can follow, and "I could not work out" in part 2 of "The report" |
| L68. Write each example command for the reader's shell | Does not apply. Whether a command behaves well needs a run. No run |
| L69. Check a qualifier against the source, because it implies its complement | The qualifier item of "Each rule states its scope and its limits" |
| L70. Say when a command is not yet for the reader to run | Adapted: the item on a command block |
| L71. Name the inputs of a real run when its values differ from the story | Adapted: the item on the values of an example |
| L72. Derive a reference list again from the code after a component is removed | Does not apply. No source: the code that defines a list is outside the review's text |
| L73. Observe the property that tells two roles apart | Does not apply. It concerns a demonstration that runs. No run |
| L74. Name a repository file outside the book instead of a link to it | Adapted: the item on a pointer to a file outside the skill |
| L75. Find the example inputs that the checker's build does not have | Does not apply. No run |
| L76. Check that an excerpt is still on the path that the text describes | Does not apply. No source |
| L77. Answer a question about a runtime value with a claimed line | Does not apply. No run |
| L78. Measure a claim that a chapter changes little | Does not apply. It governs a plan's claim about code |
| L79. Show a precedence rule with a pair of runs that differ in one line | Does not apply. No run. L98 covers how a person reads two ordered rules |
| L80. Treat the environment of a check as one of its inputs | Does not apply. No run |
| L81. Check each “not yet” statement against the current state | Adapted: the item on "yet", "until" and "for now". The reviewer cannot read the current state, so it checks that the text names the ending event |
| L82. Map a waiting task's done-when list to the delivered work before you draft | Does not apply. It governs how a session starts a waiting task |
| L83. Check a transition's present-tense statements against the system that it changes | Adapted: the same item, on a temporary state stated as permanent |
| L84. Run each command with the values that an earlier procedure on the page gives | Does not apply. No run |
| L85. State the reason for each step, and check the reason again when its state ends | The step item of "Each passage says who acts, on what, and what follows" |
| L86. Tell the readers of a frozen copy what changed | Does not apply. It concerns published copies of a book |
| L87. Separate evidence of current behaviour from evidence of a transition | Does not apply. It governs a report of evidence |
| L88. Resolve a skill's generic path against the component that owns the document | The path item of "Each rule states its scope and its limits" |
| L89. Grade an agreement between two model-written sources by the independence of their evidence | Does not apply. It governs how a combiner weighs evidence |
| L90. Record a silence only for a search that ran and a control that matched | Does not apply. It governs a search |
| L91. Search for a renamed record's old name, not only for its links | Does not apply. It needs a search of the repository, and the review's check of references owns it |
| L92. Keep a long code example out of a blockquote that a prose checker reads | Does not apply. It concerns how the checker reads a blockquote |
| L93. Split a specification along the boundary of a later removal | Does not apply. It concerns the structure of a set of specifications |
| L94. Give a computed rule as one formula, with the default of each optional input | The formula item |
| L95. Name an operator in words where no code font protects it | Does not apply. It concerns how the checker reads a full stop |
| L96. Check code citations of a specification after its sections move | Does not apply. No source |
| L97. State the failures that a fallback does not cover | The fallback item |
| L98. State how two ordered rules interact, and test each remedy by following it | The item on a later rule that seems to rescue a case. Its test of a remedy needs a run, and that part does not apply |
| L99. Copy a sample refusal in a specification from a run of the built program | Does not apply. No run |
| L100. Run a citation check over every citing file, not over one change | Does not apply. No source |
| L101. Make the component the subject of a claim about what it adds | The item on what one part adds |
| L102. Run the book checks in a leaf that moves or removes a tracked file | Does not apply. It concerns the checks of a book |
| L103. Explain code in a removable module's neighbour without the module | Adapted: the item on a comparison with an older or removed form |
| L104. Point from a removable module to its neighbour, never back | Does not apply. It concerns the direction of references between code files |
| L105. Back a claim of absence with a check that finds the thing where it exists | Does not apply. It governs how an author proves a claim |
| L106. State what each placement of a discovered file does to the owner's live setup | Adapted: each option says what it changes for the person, now and later |
| L107. Measure the material before you adopt a limit from a standard | Does not apply. It governs how an author chooses a limit |
| L108. Settle a mock-up that contradicts itself by an agreed rule, and say so | Adapted: the contradiction item, which reports both passages and chooses no reading |
| L109. Quote an agreement exactly, and say when no restatement came | The item on a record of an agreement, in "Text that the agent passes on works for its receiver". It checks the instructions for such a record. L43 covers the separation of a person's words |
| L110. Name the parts that a channel carries, not "everything" | The item on "everything", "all" and "the texts" |
| L111. Say which rules a restatement covers | The item on a record of an agreement, in "Text that the agent passes on works for its receiver". It checks the instructions for such a record |
| L112. Compare each view with its specification before an agreement request | Adapted: the item that a table or a figure says what the text says |
| L113. Make a fragment a faithful case or a neutral one | The item on a faithful or neutral example |
| L114. Give two equal headings a scope before a new one takes the anchor | The heading item |
| L115. State a computation of a vendor from its source, with a value that the vendor produced | Does not apply. No source |
| L116. Say which level a path variable names, with one resolved path | The path item |
| L117. Scope each clause of a section that serves two contracts | The item on a section that serves two cases |
| L118. Move each reading of an open rule into the specification | Does not apply. It governs where an implementation records a reading |
| L119. Let the function that names a type give its article | Does not apply. It concerns code that builds messages |
| L120. Name each part that varies in a promise of exact bytes | Adapted: the item on an exact or identical copy |
| L121. Mark a stand-in where the real value comes only from a run | The placeholder item |
| L122. Build the facts of a report once, and render each format from them | Does not apply. It concerns code that renders a report |
| L123. Put a new fact of an agreed report inside the member that it describes | Does not apply. It concerns the agreed shape of a report |
| L124. Write a text for each reader that receives it | The item on readers in different situations |
| L125. Name a serialised field by its name on the wire | Does not apply. It needs the program's output. No source |
| L126. Say what a passing check isolates | The item on what a check examines |
| L127. Give the unit of a shared field for each system | The item on units |
| L128. Write down a predicted failure before the measurement runs | Does not apply. It governs a handoff before a measurement |
| L129. Let an instructed model read for a person, and label it as a stand-in | The whole file. Part 1 of "The report" gives the label |
| L130. Convert upstream prose too, so that the skillset reads as one | Does not apply. It governs how the cleanup treats upstream text |
| L132. Use a more explicit word instead of defining a new term | "A more explicit word replaces a defined term", and the question item on a term that needs no definition |

### Issue 8

| Source | Where this file applies it, or why it does not apply |
|---|---|
| Finding 1. Sentence rules cannot see the reader | "The checker gives no evidence of clarity", and the three checks that the issue names |
| Finding 2. The rule `domain-terms` admits internal vocabulary without a test of need | "A more explicit word replaces a defined term" |
| Finding 3. No hook checks the surfaces that the human reads | The surfaces apply: step 7 of "How to read the skill", "Text that the agent passes on works for its receiver" and the item on diagram boxes. The hooks do not apply, because they are mechanisms of a harness |
| Finding 4. The always-on instruction points attention at sentence form only | Adapted: the opening of "The checks" points the reviewer at the person, not at sentence form |
| Finding 5. A charter can force codes into the exchange | The items on forced codes and on a rule held at a glance |
| Finding 6. The structure of the rewrite gave most of the improvement | The decision request item, and "The mechanism comes before its name" |
| Suggestion: name the reader in the precedence order | The standard of the whole review: the person follows the text without decoding it. The change of the writing rules is a proposal of the writing cleanup |
| Suggestion: a hard rule `coded-reference` | "The plain statement comes before the identifier", with its deletion test and its kinds of coded reference |
| Suggestion: a test of need for `domain-terms` | "A more explicit word replaces a defined term" |
| Suggestion: a reference file for a decision request | The decision request item |
| Suggestion: four reader lines in the always-on instruction | The first three lines: the three checks that the issue names, and "The purpose comes first, and the explanation builds in order". The fourth line: the question items |
| Suggestion: score every assistant text of a turn | Does not apply. It changes a hook |
| Suggestion: check the question dialog before the human sees it | The check of the text applies through "Text that the agent passes on works for its receiver". The hook does not apply |
| Suggestion: send reply findings back | Does not apply. It changes a hook |
| Suggestion: check diagram box text | The item on diagram boxes |
| Suggestion: plain charters for requirements sessions | The item on forced codes |
| Suggestion: rehearse before asking | The method of this file: a fresh reader explains the text in its own words |
| Suggestion: plain diagrams | The item on diagram boxes |
| Suggestion: a short checklist for the exchange rules | The question items give them as short checks |
| Suggestion: ask for the restatement with the choice | The item on an agreement point, which asks for the restatement together with the choice |

### The teaching rules, the rules for the exchange and the house style

These rules were Grove's when this file was written. The rule move of the
corpus review put them in general skills of this folder. The teaching rules
and the house style are in `writing-documents`. The rows marked "Exchange"
are the rules for a person and for a question, in `communicating-clearly` and
`asking-a-person-to-decide`. They now bind every text for a person and each
question that asks a person to decide.

| Source | Where this file applies it, or why it does not apply |
|---|---|
| Teaching: teach the model before the notation | "The purpose comes first, and the explanation builds in order" |
| Teaching: establish the actors before a label | "Each passage says who acts, on what, and what follows", and "The mechanism comes before its name" |
| Teaching: explain what this reader cannot infer | "A more explicit word replaces a defined term", the compression item and the item on incidental detail |
| Teaching: compare, then state the principle, then name the limit | The item on a new distinction or a choice |
| Teaching: one name for one entity | "One name stays with one thing, in familiar words" |
| Teaching: keep the domain, the roles and the choices distinct | In part: "Three roles", and the item on a list of examples. Its judgement of a design's choices belongs to the review's read of purpose |
| Teaching: normative text traces to its rule | Does not apply as a trace. No source. The item on the force of a rule keeps each restriction recoverable |
| Teaching: invent no observation | Adapted: part 2 of "The report" forbids filling a gap, and its last paragraph forbids an invented cause |
| Teaching: state the subject positively, and keep every restriction recoverable | The heading item, and the item on the force of a rule |
| Exchange: define or ask about a term before a trade-off that depends on it | The question items. The item on a term that needs no definition carries the rule's exception and its test of evidence |
| Exchange: state the problem and its cost before any option | The question items |
| Exchange: ask for a restatement at an agreement point | The item on an agreement point |
| Exchange: follow the house style | The register item, and the layout items |
| Exchange: follow the teaching rules, with plain names on every surface | "Text that the agent passes on works for its receiver", and the item on diagram boxes |
| House style: task headings start with a bare infinitive | Does not apply. It is a rule of form, which the copy-edit stage owns. A heading that a person misreads is still a finding under the heading item |
| House style: a complete sentence introduces a procedure | Does not apply. It is a rule of form |
| House style: register | The register item |
| House style: no length target | The compression item: what needs explaining sets the length |
| House style: the form of a step | Does not apply. The writing rules own the form of a step |
| House style: a demonstrative takes a noun where its referent could be unclear | The pronoun item |
| House style: voice | Does not apply. It is a rule of form. A missing actor is still a finding under "Each passage says who acts, on what, and what follows" |
| House style: front-loading | The heading item |
| House style: keywords with their BCP 14 meaning | The item on the force of a rule |
| House style: terms from the glossary | "A more explicit word replaces a defined term" |
| House style: code font | Does not apply. It is a rule of form |
| House style: example labels | The item on a complete example or a fragment |
| House style: stock phrasing | The register item |
| House style: simple layout | The item on lists and tables |
| House style: normative text and aids | The item on a note or an example beside a rule |

### The writing rules, the reader checkpoint and the method

| Source | Where this file applies it, or why it does not apply |
|---|---|
| Writing rules: the aim of one meaning on the first read | The standard of the whole review |
| Writing rules: the core sentence rules | Does not apply. The checker and the writing rules own them. "The checks" tells the reviewer not to mark them |
| Writing rules: `domain-terms` | "A more explicit word replaces a defined term", which tests each defined term against a more explicit word |
| Writing rules: `gradual-order` and `repeat-key-terms` | The item on one new fact in each sentence, and "One name stays with one thing, in familiar words" |
| Writing rules: markers | The last paragraph of "The checker gives no evidence of clarity" |
| Reader checkpoint: an early failure stops the read | Adapted: "How to read the skill" records the first failure and continues, so that the report covers the whole skill |
| Reader checkpoint: label the stand-in, and keep its results apart | Part 1 of "The report" |
| Method, question 7: the reader checks, the fresh reader and the label | The three checks that issue 8 names, "What you receive", "The checker gives no evidence of clarity" and part 1 of "The report" |
| Method, question 8: only the skill and these instructions, an explanation and marked passages | "What you receive", and parts 2 and 3 of "The report" |
| Method: the clarity reviewer carries every lesson learnt | This map |
| Writing sitting, question 1: the reader joins the precedence order | The standard of the whole review: the person follows the text without decoding it |
| Writing sitting, question 2: `coded-reference` at the advisory level | "The plain statement comes before the identifier". The level of the checker does not apply, because the reviewer runs nothing |
| Writing sitting, question 3: a restatement only for a spec or a decision record | The decision request item, and the item on an agreement point |
| Writing sitting, question 4: the wider test of need | Adapted: L132 replaces the test of need. "A more explicit word replaces a defined term" tests whether the passage keeps its meaning with a more explicit word |
| Writing sitting, question 10: an instruction for a model says what to do | The item on positive instructions, in "Text that the agent passes on works for its receiver" |
