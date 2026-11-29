# Proposals for the writing skills

This file lists the changes to the writing skills that need the owner's
decision. The cleanup of each skill makes the edits that keep the meaning. A
change of what an agent must do, must not do or may do is substantive. The
cleanup lists such a change here, and it does not apply it. The owner
decides every proposal of this folder in one sitting. A later step applies the
approved proposals and nothing else.

Each proposal gives four things:

- **Original text:** the text as it stands, with its file.
- **Proposed text:** the replacement, or the new text.
- **Reason:** why the change helps.
- **Axis:** the aim of the review that the change serves. The review has
  three aims. The text is clear for a person. The skill is effective for the
  model. The skill is good for its purpose.

Some proposals also state a **cost**. A paragraph in quotation marks inside a
proposal is a quotation of the skill. A path without a folder is relative to
the skill's directory, for example
`plugins/writing/craft/technical-communication/` for the writing rules.

## technical-communication: the core and the always-on layers

These proposals come from the cleanup of `SKILL.md`, the two always-on files,
`references/practices.md`, `references/safety.md`,
`references/procedures.md` and `references/descriptions.md`. Most come from
the issue "Plain explanations for the human: reader rules and checks on every
surface" (Linkuistics/Ravel#8). That issue reports a session whose text passed
every sentence rule, but the human could not understand it. The text reasoned
with codes, such as task handles and option codes. A plain rewrite worked.

The last three proposals come from the adversarial review of that cleanup.
The review also corrected the proposals on the reader lines, on upstream
prose and on the report after a step.

### The reader joins the precedence order

**Original text.** `SKILL.md`, section "Precedence":

```text
1. **The human's explicit request** for one output. It wins for that output only.
2. **Meaning.** No rule may cost information, a hedge or a caveat, or add a fact. First
   look for wording that keeps both the rule and the meaning. Depart from the rule
   only when no such wording exists.
3. **This skill's rules** for words and sentences.
4. **House style:** ...
```

`always-on/instruction.md` has the same order in short form.

**Proposed text.** A new item 3 in `SKILL.md`. The rules and house style become
items 4 and 5.

```text
3. **The reader.** The named reader follows the text without decoding it. To
   decode is to translate a code, an identifier or a private term into its
   meaning. The reader is the human, unless the text is for a model or a
   document declares another reader.
```

The instruction gains this line as its item 3:

```text
3. The reader: the named reader follows the text without decoding it.
```

**Reason.** The skill aims at a reader who understands the text on the first
read, but no item of the order names that reader. Issue 8 found that sentence
rules cannot see the reader's vocabulary. The new item sits below meaning, so it
never costs a fact. It sits above the sentence rules, so a sentence rule
yields when it would make the text harder for its reader to follow.

**Axis.** Clear for a person, and good for the purpose of the skill.

### A hard rule against coded references

**Original text.** No rule covers an identifier in prose. Section "Scope" of
`SKILL.md` puts file names and identifiers outside the skill, so prose that
reasons with identifiers passes every rule.

**Proposed text.** A new row in the core table of `SKILL.md`, and in the rule
index for `references/words.md`:

```text
| `coded-reference` | hard | In text for the human, an identifier comes only after the plain statement of what it names |
```

The rule text, for `references/words.md` beside `domain-terms`:

```text
## coded-reference

An identifier is a name that the reader cannot read as English. Examples are
a task handle such as `plan-k1`, an option code such as `B2`, a symbol such as
`max_retries` and a rule identifier. In text for the human, state in plain words what the
thing is. Then give the identifier, only as a pointer that the reader can
find or type.

Test the text by deletion. Delete every identifier. The text keeps its
meaning, and the reader can still follow it.
```

The checker finds candidates by pattern, in prose outside code font:

- Task handles: `\b(?:[a-z0-9]+-)*k\d+\b`.
- Option codes: `\b[A-Z]\d\b`.
- Symbols: `\b[A-Za-z]+_[A-Za-z]+\b`.
- Code spans, in a reply only.

The always-on instruction gains this line in its list of core rules:

```text
- `coded-reference`: in text for the human, say what a thing is before you give its identifier.
```

**Reason.** Issue 8 counted 7 coded references in the explanation that failed,
16 in the question dialog and 0 in the rewrite that worked. The checker scored
both explanations alike. A rule for coded references is the one check that
separated them. The test of need for project terms, `domain-terms`, is the
companion rule. The cleanup of the second half, `tc-references-k76`, proposes
it, because its rule text is in `references/words.md`.

**Axis.** Clear for a person.

**Cost.** The checker can find a pattern, but it cannot tell whether a plain
statement came first. So the rule gives false alarms at the hard level, for
example on "A4 paper" or on a snake-case word that the text explains. The
owner may prefer the advisory level for the symbol pattern. A new hard rule
also adds a key to the counts of the reply log and changes its hard count for
each 100 words. The log records a digest of the checker with each reply, so an
analysis can still separate the records before and after the change.

### A reference file for a decision request

**Original text.** No file of the skill covers a request for a decision.

**Proposed text.** A new file, `references/decision-requests.md`, with a row in
the rule index of `SKILL.md`. The reading guide of `SKILL.md` gains a sentence:
"Read `decision-requests.md` before you ask the human to choose between
options." The new file:

````text
# Decision requests

A decision request asks a person to choose between options. The person must
understand each option before they choose. Otherwise they choose on trust, and
the answer shows nothing about what they understood. This file gives the order
of a decision request. It does not restate a section of ASD-STE100. The rules
of `sentences.md` and `descriptions.md` also apply.

| Identifier | Level | Idea |
|---|---|---|
| `decision-request` | none | A decision request follows one order, and each option has the same parts |

## decision-request

Write a decision request in this order:

1. State the decision in one sentence.
2. Say where the decision sits in what the reader knows. Start from what the
   tool or the project does today.
3. Say what blocks the work, and what the delay costs.
4. Describe each option in the same parts: what it changes now, what it
   changes later, and what it costs.
5. Give your recommendation and its reasons.
6. For each other option, say when it is the better choice.
7. End with one request. Ask the reader to choose, and to say in one sentence
   what the choice changes.

Describe each mechanism in concrete words before you name it. Name each
option by what it does, not by a code alone.

The sentence that the reader writes in step 7 shows whether they understood
the choice. Ask for it in the same message as the choice. A later message is
too late, because the reader has already answered on trust.

This fragment shows the order. It leaves out the reasons and the costs.

```text
Decide where the reply log of each machine goes.
Today each machine keeps its log in its own home folder.
Nothing blocks the release. Each week without a decision adds one more log to merge by hand.
Keep the home folder. Now: nothing changes. Later: each new machine adds a log to merge.
Use a shared folder. Now: each machine needs the path. Later: one log holds every reply.
I recommend the shared folder, because the logs then need no merge.
Keep the home folder if a machine has no access to the shared folder.
Choose an option, and say in one sentence what you expect it to change.
```
````

**Reason.** Finding 6 of issue 8 shows that the structure of the rewrite gave
most of the improvement. The rewrite gave each option the same parts, gave
reasons for its recommendation, and ended with one request for a choice and a
restatement. The file makes that structure a rule that any session can apply.

**Axis.** Clear for a person, and good for the purpose of the skill.

### Four reader lines in the always-on instruction

**Original text.** `always-on/instruction.md` lists 14 core sentence rules. It
says nothing about the reader, the vocabulary or the order of an explanation.
Its last paragraph begins: "The model checks each prose document after each
write. Where no gate runs, the model runs the checker `scripts/ste-lint.py`
itself."

**Proposed text.** A new block before the core rules:

```text
Reader rules:

- Write for the named reader. Do not reason with identifiers.
- Start from what the reader knows and what changes for them.
- Describe a mechanism in concrete, physical terms before you name it.
- Before a decision request, check that the reader can say what each option changes.
```

The last paragraph says what the gate is, and it takes the test of `SKILL.md`
for when the model runs the checker:

```text
The model checks each prose document after each write. If the gate, the hook that checks a write, sent no message in this session, the model runs the checker `scripts/ste-lint.py` itself.
```

**Reason.** Finding 4 of issue 8: the model holds this text while it writes,
and the text points its attention at sentence form only. Every session holds
the instruction, so a line there reaches each text. The word "gate" has no
explanation in the instruction.

The instruction says "Where no gate runs", and the reader cannot tell whether
that means one write or the whole session. `SKILL.md`, section "The checker",
tests the session: "If no gate message came in this session". The proposed
line takes that test, so the two texts agree. A test for each write cannot
work in the same words, because a clean check of the gate shows no message.
A gated write with no finding then looks like a write that no gate checked.

**The other option.** "After each write that shows no gate message, the model
runs the checker itself." This test acts on each write. It costs a run of the
checker after each clean write of the harness's own file tools, and
`SKILL.md` changes to match it. It adds little cover, because `SKILL.md`
already asks for a run on each prose file that a shell command wrote.

**Axis.** Effective for the model, and clear for a person.

**Cost.** The instruction has a budget of 2,500 characters, and it holds 1,928
today. The four lines add about 300 characters, and the new last paragraph
adds about 55. The precedence item and the `coded-reference` line above add
about 165, and the proposal on a departure below adds about 30. The total is
about 2,475 characters, inside the budget.

The spec of the skill lists what the instruction carries, item by item, so the
spec changes too. A change to the instruction also changes the text that the
regression screen measures.

### Score every text of a turn

**Original text.** `scripts/tc_hook.py` scores the field `reply` of the hook
object, which holds the last text of the turn. `SKILL.md`, section "The
always-on layers": "After each reply of the model, a hook scores the reply
with the checker."

**Proposed text.** The reply hook scores each text that the model showed the
human in the turn, also the texts before a tool call. In `SKILL.md`:

```text
- **The reply log.** After each turn of the model, a hook scores each text that
  the model showed the human in that turn, with the checker. ...
```

The hook object of Ravel's skill form must carry those texts. That change
belongs to the node `hook-checks`, which changes the skill form.

**Reason.** Issue 8, finding 3: the explanation that failed was not the last
text of its turn, so no hook scored it. The log then misses the texts that
matter most, the long explanations before a question.

**Axis.** Good for the purpose of the skill: the log measures what the human
reads.

**Cost.** This change breaks the series of the reply log. A record then covers
more text than before, so the counts before and after the change do not
compare. The log version should change, so that an analysis can separate the
two series.

### Check the question dialog before the human sees it

**Original text.** No hook reads a question that the model puts to the human
through a question tool, such as `AskUserQuestion` on Claude Code.

**Proposed text.** A new layer in `SKILL.md`, section "The always-on layers":

```text
- **The question check.** Before the harness shows a question tool to the
  human, a hook checks its text for coded references. The text is the
  question, its header, its options and their previews. When it finds one, it refuses the call
  and returns the findings. The model then rewrites the question.
```

The hook needs an event before a tool runs, and a way to refuse the call. The
skill form has neither today. The node `hook-checks` adds both.

**Reason.** Issue 8 counted 16 option codes in the question dialog that the
human could not follow. A check after the human reads a question is too
late. The record `documents-are-gated-replies-are-measured` names this case as
the condition to reopen a gate: a harness that can check a text before the
human sees it.

**Axis.** Clear for a person.

**Cost.** A false alarm refuses a good question and costs one more turn. The
check gates a question, not a reply, so the series of the reply log holds. The
record changes, as its proposal below states.

### Send reply findings back by blocking the stop

**Original text.** `SKILL.md`, section "The checker": "Nothing checks a reply
before the human sees it, and no gate stops a reply." The reply hook prints
nothing.

**Proposed text.** When a reply holds more coded references than a threshold,
the reply hook blocks the end of the turn and returns its findings. The model
then sends a plain correction at once. In `SKILL.md`:

```text
Nothing checks a reply before the human sees it. When a reply holds 3 or more
coded references, the reply hook stops the end of the turn and returns the
findings. Send a plain correction at once.
```

**Reason.** Issue 8, finding 3: a scored problem never reaches the model during
the session. The model repeats a fault that only the log sees.

The threshold of 3 is a recommendation. The explanation that failed held 7
coded references, and the rewrite held 0. A lower threshold catches more faults and costs more
false alarms. The block acts only on `coded-reference`, because the
passive-voice check matches word shapes and gives false alarms.

**Axis.** Effective for the model, and clear for a person.

**Cost.** This change breaks the series of the reply log. The log then
measures replies under a gate, and a corrected reply is a second reply that
answers the block. The log version should change, and each record should say
whether a block came before it. Any output of a stop hook continues the turn:
up to eight times on Claude Code, and with no limit on Codex. The hook needs a
way to block, which the node `hook-checks` adds to the skill form.

### Check the text in diagram boxes

**Original text.** The document gate checks only files whose names end in
`.md`, `.markdown` or `.txt`.

**Proposed text.** The document gate also reads the label strings of `.d2` and
`.mmd` diagram sources, and it applies `coded-reference` to them alone. In
`SKILL.md`, the gate's bullet gains a sentence:

```text
  For a diagram source in D2 or Mermaid, the gate checks only the text in the
  boxes and on the arrows, for coded references.
```

**Reason.** Issue 8: the human could not follow a diagram because its box text
held 7 task handles and 9 option codes. No hook reads a diagram source.

**Axis.** Clear for a person.

**Cost.** The checker needs a reader for the label strings of each diagram
language. A diagram for a model, not for a person, gets the same check. The
gate uses the quiet channel, as for a document, so the series of the reply log
holds.

### The record on gates and measurement changes with the hooks

**Original text.** `docs/adr/documents-are-gated-replies-are-measured.md` in
this folder. Its title is "Documents are gated, and replies are measured". Its
first paragraph ends: "No reply is held back, blocked or sent back for a
rewrite, and the hook that sees a reply prints nothing." Its second paragraph
says that a reply gate added later would change what the log measures.

**Proposed text.** The record changes only for the hook proposals that the
owner approves. Each sentence below names its proposal. With all four, the
title becomes "Documents and questions are gated, and replies are measured
and sent back", and the first paragraph ends:

```text
A hook checks each question to the human before the human sees it. It refuses
a question with coded references (the question check). After a turn is
complete, a hook scores each text of the turn for the reply log (every text of
a turn). When a reply holds 3 or more coded references, the reply hook blocks
the stop and returns the findings (the blocked stop). The gate also checks the
box text of a diagram source (diagram boxes).
```

The second paragraph then states the new series. "The reply log from version
2 measures replies under the blocked stop, with every text of a turn. Its
series does not compare with version 1." The option "Gate replies too" moves
from rejected to accepted, with its reason: issue 8 showed that a scored
problem must reach the model during the session.

**Reason.** The record says that the hooks measure replies and never gate
them. The proposals for the blocked stop and for the question check break that
statement. The proposal to score every text changes what the log measures.

**Axis.** Good for the purpose of the skill: the records state what the hooks
do.

### Upstream prose converts

**Original text.** `SKILL.md`, section "Existing documents", in the list of
texts that never convert: "Vendored or upstream text."

**Proposed text.** The item "Vendored or upstream text." leaves the list.
After the list:

```text
Upstream prose that a project adapts as its own converts like any other text.
Keep its licence notice with it. Change its provenance comment from "bundled
verbatim" to "adapted", and keep the name of the upstream commit.
```

**Reason.** On 2026-11-29 the owner decided that upstream text converts, so
that the skillset reads as one: "We need to make our skillset consistent."
That is question 13 of the method of the review, `review-method-k29`. It
keeps each licence notice with its text, and it names no directory as an
exception. Licences and legal notices stay on the list, so they never
convert.

**A departure that the owner can choose.** The list can keep one item for
vendored files: "Vendored files: any file inside a `vendor`, `third_party` or
`node_modules` directory." This item departs from question 13. Under it, an
upstream procedure that a project adapts inside `third_party` never converts.
The item suits copies that a tool installs and replaces, such as the packages
in `node_modules`, which nobody adapts. This proposal recommends the text
without the item, because question 13 gives no exception.

**Axis.** Good for the purpose of the skill.

**Cost.** The document gate does not change. It still skips the files inside
`vendor`, `third_party` and `node_modules`, so it does not check an adapted
file there.

The gate's skip set decides what the hook checks. It does not
decide what an author converts. The comment of `never_gated` in
`scripts/tc_hook.py` says that conversion never touches the skipped classes.
That comment changes with this proposal.

### A report after a step that deletes or overwrites

**Original text.** `references/safety.md`, section "Where and when to write
safety text":

```text
**After the step.** When the model already took a step that cannot be undone, say so
plainly in a description. Give four facts: what the model did, what changed, whether
it can be undone, and how to undo it.
```

**Proposed text.**

```text
**After the step.** Some steps need a report after the model takes them. They
are a step that cannot be undone, and a step that deletes, overwrites, migrates
or publishes. Report each such step plainly in a description. Give four facts:
what the model did, what changed, whether the change can be undone, and, if it
can, how.
```

**Reason.** The original contradicts itself: it covers a step that cannot be
undone, and then asks how to undo it. Its two examples are steps that can be
undone, a folder that the next build creates again and a column that a backup
restores.

The proposed scope keeps every step of the original. A payment that
cannot be undone, which "risk-label" names, still gets a report. The scope
also adds the four classes of the list at the top of the file, which the
reading guide of `SKILL.md` names too. The other way keeps "cannot be undone"
alone, drops the fourth fact and replaces both examples. It reports fewer
steps, so this proposal recommends the wider scope.

**Axis.** Effective for the model: the agent gets one rule instead of two
readings.

### The condition of a second sentence in a step

**Original text.** `references/procedures.md`, section "one-action-per-step":

```text
A step can also have a second sentence, when the result of the action follows at once.
This sentence can give a limit, or it can explain the step.
```

**Proposed text.**

```text
A step can also have a second sentence. This sentence can give a limit, or it can
explain the step.
```

**Reason.** The condition "when the result of the action follows at once" has
no clear meaning. Its example, "Export the report. The file must be under 5
MB.", gives a limit on the result, not a result that follows at once. The
cleanup kept the condition, because a rewording would choose one reading.

`references/sentences.md`, section "connect-sentences", already allows one
sentence after a step that explains the step, with no condition. The proposed
text agrees with it.

**The other option.** Keep the condition, and say what it means. The owner
then chooses its meaning, and `sentences.md` gains the same condition.

**Axis.** Clear for a person, and effective for the model.

**Cost.** The proposal drops a condition, so the agent can add a second
sentence to more steps. The limit of 20 words for each instruction still
holds.

### The checkpoints before an edit of an existing document

**Original text.** `SKILL.md`, section "Existing documents", step 1 and the
last paragraph:

```text
1. **Check the document.** Run the checker on the whole document. If it is clean, or
   a departure accepts each finding, make the edit and stop here.
```

```text
Some sessions do not create commits. In such a session, convert the document and
stop. Ask the human to land the conversion, or to allow it, before you make the
edit.
```

**Proposed text.**

```text
1. **Check the document.** Run the checker on the whole document. If it is clean, or
   a departure accepts each finding, make the edit and stop here. This check
   covers only the rules that the checker tests.
```

```text
Some sessions do not create commits. When such a session converts a document in
step 2 or step 3, stop after the conversion. Ask the human to land the conversion
as its own change, or to let you land it. Make the edit after the conversion lands.
```

**Reason.** A fresh reader of the skill found three questions that the text
leaves open. Each answer below keeps a reading that the procedure supports.

- Does the check of step 1 include a read for the rules at level `none`? The
  checker does not test those rules, so a clean check says nothing about
  them. The proposed sentence keeps the reading of today: the check is the
  checker's alone.
- Does the stop apply after a clean check? Step 1 ends the procedure, so the
  stop belongs to a conversion. The proposed text says so.
- What does "allow it" permit? It can mean a commit by the agent, an edit on
  top of a conversion that nobody committed, or an edit with no separate
  commit. The proposed text takes the first reading, because the section
  lands each conversion as its own change.

**The other options.** Step 1 can ask for a read of the rules at level `none`
too. Then more documents convert before an edit, and each edit costs a full
read. The last paragraph can let the agent edit on top of the conversion that
nobody committed. Then one commit of the human can hold the conversion and
the edit together, and the diff no longer shows the change of meaning alone.

**Axis.** Effective for the model, and good for the purpose of the skill.

**Cost.** Each answer can add a checkpoint or take one away, so each is
substantive.
The owner can decide the three questions apart.

### The condition of a departure in the instruction

**Original text.** `always-on/instruction.md`:

```text
A departure that keeps the meaning carries `<!-- tc: depart RULE because REASON -->`.
```

**Proposed text.**

```text
When no wording keeps both a rule and the meaning, a departure carries `<!-- tc: depart RULE because REASON -->`.
```

**Reason.** `SKILL.md`, section "Precedence", allows a departure only when no
wording keeps both the rule and the meaning. The short form leaves out that
condition. A model that holds only the instruction can then depart where a
rewording would keep the rule.

**Axis.** Effective for the model.

**Cost.** The instruction grows by about 30 characters. A change to the
instruction also changes the text that the regression screen measures.

## technical-communication: the other reference files

This proposal comes from the cleanup of `references/words.md`,
`references/noun-clusters.md`, `references/verbs.md`,
`references/sentences.md` and `references/punctuation.md`. The cleanup made
its other edits without a change of a rule. The proposal "The condition of a
second sentence in a step", above, also covers `sentences.md`.

### Project terms stay only where the reader needs them

**Original text.** `references/words.md`, section "domain-terms":

```text
Some projects keep a glossary, or a context file that defines the project's terms.
When the project has such a file, its words are the domain terms. Use them as the
file defines them. Read the file first, because a model does not remember it. When
a reader outside the project may not know a term, define the term at its first use.
```

The row of the rule in the table at the top of `words.md`:

```text
| `domain-terms` | none | A rare word stays only as a term of the field or the project |
```

In section "domain-verbs", a project verb is a domain verb when three
conditions hold. None of them asks whether the reader needs the verb.

**Proposed text.** A new paragraph after the original one:

```text
In text for the human, a project term also needs a reason to stay. First
describe the thing in plain, physical words: what it is, where it is and what it
does. Keep the term only when the reader needs it. The reader needs it to follow
the text, or to make the decision that the text asks for.

To test the need, ask whether the reader could follow and act with the plain
description alone. When they could, leave the term out. Where a term stays, explain it in plain words at its first use,
and give an everyday example.
```

The row of the rule:

```text
| `domain-terms` | none | A rare word stays only as a term of the field or the project. In text for the human, a project term stays only where the reader needs it |
```

The conditions for a project verb gain a fourth:

```text
- In text for the human, the verb passes the test of need in `domain-terms`.
```

The rule index of `SKILL.md` lists the identifier alone, so it does not
change.

**Reason.** Finding 2 of issue 8: the rule keeps every word of a glossary,
and it asks only for a definition at the first use. The explanation that
failed obeyed it. It defined 11 internal terms before the options, and the
human still could not decide.

The issue suggests the remedy: "In text to the
human, a project term stays only when the decision needs it. A physical
description comes first. Each kept term gets an everyday example." The shared
instructions of the clarity reviewer already test each project term by need.
With this change, the rule and the review agree.

**A recommendation inside the proposal.** The words of the issue test the
need against "the decision". Some texts for the human ask for no decision,
such as a report or an explanation. The proposed text also keeps a term that
the reader needs to follow the text. The other option keeps the words of the
issue: "Keep the term only when the decision needs it." Under that option, a
text that asks for no decision keeps no project term.

This proposal
recommends the wider test, because a report can need a term that the human
meets again in the project.

**The scope.** The test applies to text for the human, as the proposal on
coded references does. Text for a model, and a document that declares another
reader, keep the rule of today.

**Axis.** Clear for a person.

**Cost.** The checker cannot judge need, so the rule stays at level `none`,
and the agent judges it by reading. A text for the human grows by its plain
descriptions. The skill is screened, so the change also changes the text that
the regression screen measures.
