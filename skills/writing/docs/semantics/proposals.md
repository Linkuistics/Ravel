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

The last paragraph names the gate in plain words:

```text
The model checks each prose document after each write. When no hook reports findings after a write, the model runs the checker `scripts/ste-lint.py` itself.
```

**Reason.** Finding 4 of issue 8: the model holds this text while it writes,
and the text points its attention at sentence form only. Every session holds
the instruction, so a line there reaches each text. The word "gate" has no
explanation in the instruction.

**Axis.** Effective for the model, and clear for a person.

**Cost.** The instruction has a budget of 2,500 characters, and it holds 1,928
today. The four lines add about 260 characters, and the precedence item and the
`coded-reference` line above add about 160. The total stays inside the budget.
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

**Proposed text.**

```text
- Vendored files: any file inside a `vendor`, `third_party` or `node_modules`
  directory.
```

And after the list:

```text
Upstream prose that a project adapts as its own converts like any other text.
Keep its licence notice with it. Change its provenance comment from "bundled
verbatim" to "adapted", and keep the name of the upstream commit.
```

**Reason.** On 2026-11-29 the owner decided that upstream text converts, so
that the skillset reads as one: "We need to make our skillset consistent."
That is question 13 of the method of the review, `review-method-k29`. The
narrower list keeps the classes that the document gate already skips, so the
gate needs no change.

**Axis.** Good for the purpose of the skill.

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
**After the step.** When the model already took a step that deletes, overwrites,
migrates or publishes, say so plainly in a description. Give four facts: what the
model did, what changed, whether the change can be undone, and, if it can, how.
```

**Reason.** The original contradicts itself: it covers a step that cannot be
undone, and then asks how to undo it. Its two examples are steps that can be
undone, a folder that the next build creates again and a column that a backup
restores. The proposed scope matches the list of steps at the top of the file,
and the reading guide of `SKILL.md`. The other way keeps "cannot be undone",
drops the fourth fact and replaces both examples. It narrows the report, so
this proposal recommends the wider scope.

**Axis.** Effective for the model: the agent gets one rule instead of two
readings.
