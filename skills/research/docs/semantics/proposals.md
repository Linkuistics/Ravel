# Proposals for the research skills

This file lists the changes to the research skills that need the owner's
decision. The cleanup of each skill makes the edits that keep the meaning. A
change of what an agent must do, must not do or may do is substantive. The
cleanup lists such a change here, and it does not apply it. The owner decides
every proposal of this folder in one sitting, `research-decisions-k87`. A
later step, `research-changes-k88`, applies the approved proposals and
nothing else.

The owner decided every proposal below on 6 December 2026, in the research
sitting `research-decisions-k87`. Its running log holds each decision in the
owner's words and the full text of each approved change. The owner approved
each proposal and chose the recommended option of each. The sitting changed
four texts before the owner approved them:

- The split of a question that is too big for one session gained a sentence.
  Every part adds to the one file that its kind writes.
- The note for each case where the search found no primary source gained a
  new label. It also gained a known item for each place that the search
  looked in.
- The three labels for the independence of an agreement became a record of
  sources. The record names the sources that each survey gives, and it says
  how far they are independent.
- Three of the plain descriptions gained repairs. They restored "literature
  and prior art" for `research-b` and the sense of "union" for the combining
  skill. They also replaced "beside".

The application `research-changes-k88` applied the approved changes. This
file keeps the proposals as the cleanup wrote them.

Each proposal gives four things:

- **Original text:** the text as it stands, with its file.
- **Proposed text:** the replacement, or the new text.
- **Reason:** why the change helps.
- **Axis:** the aim of the review that the change serves. The review has
  three aims. The text is clear for a person. The skill is effective for the
  model. The skill is good for its purpose.

Some proposals also state a **cost** or the **alternatives**. A path without a
folder is relative to `plugins/research/skills/`. Each original text quotes
the text after the cleanup of `research-skills-k86`. The record of each skill
states the rules of the snapshot text at commit `2136d0de`. It also lists each
name that the cleanup changed.

## All four skills

### A plain description for each skill

**Original text.** The descriptions in the front matter of the four
`SKILL.md` files. The cleanup did not change them.

```text
research-family: The procedure that the research-a and research-b session kinds share — what a survey owes and what the pair owes each other. Use when the grove-research-a or grove-research-b skill directs you here.

grove-research-a: The `research-a` session kind — a citation-disciplined, breadth-seeking literature and prior-art survey. Use when a grove mandate names this skill, or when running a `research-a` session in a grove working tree.

grove-research-b: The `research-b` session kind — a citation-disciplined, breadth-seeking literature and prior-art survey. Use when a grove mandate names this skill, or when running a `research-b` session in a grove working tree.

grove-combine-research: The `combine-research` session kind — union two surveys' coverage into one research document, flag every disagreement, and carry the adversarial move neither survey can perform on itself. Use when a grove mandate names this skill, or when running a `combine-research` session in a grove working tree.
```

**Proposed text.**

```text
research-family: The procedure that the research-a and research-b session kinds share. It states what each survey must contain, how the two surveys of a pair relate, and which file each kind writes. Use when the grove-research-a or grove-research-b skill directs you here.

grove-research-a: The skill for a Grove `research-a` session. The session surveys the literature and the prior art on one question. Its survey cites its sources and looks for breadth. A `research-b` session can survey the same question beside it. Use when the launch prompt names this skill, or when running a `research-a` session in a Grove working tree.

grove-research-b: The skill for a Grove `research-b` session. The session surveys the same question as a `research-a` session, from the same task text, and it writes a second survey. Its survey cites its sources and looks for breadth. Use when the launch prompt names this skill, or when running a `research-b` session in a Grove working tree.

grove-combine-research: The skill for a Grove `combine-research` session. The session merges the two surveys of a research pair into one document, and it flags each disagreement between them. It counts an agreement as weak evidence unless the two surveys reached it through different primary sources. Use when the launch prompt names this skill, or when running a `combine-research` session in a Grove working tree.
```

**Reason.** A harness shows the description when it lists the skills, and a
person reads it to decide whether a skill applies. The originals use words
that only Grove's texts explain: "citation-disciplined", "union", "the
adversarial move" and "a grove mandate". The family description uses "owes"
for what a survey must contain. The proposed descriptions say what the
session does in plain words. They name the launch prompt, as the approved
description of `grove-requirements` does. Question 9 of `review-method-k29`
counts a changed description as substantive, so the owner decides it.

**Axis.** Clear for a person.

## research-family

### Say how the rule against new leaves meets a leaf that is too big

**Original text.** `research-family/SKILL.md`, "What the two kinds do":

```text
Both kinds normally run without a human. Like every Grove session, a session
of either kind may still stop and ask a person, as the `grove` skill allows.
A research session does not interview a human, and it does not add leaves to
the task tree.
```

**Proposed text.** Option A replaces the last sentence:

```text
A research session does not interview a human. It does not create leaves for
new work that it finds. When its question proves too big for one session, it
decomposes its own leaf, as Grove's common skill directs.
```

Option B replaces the last sentence:

```text
A research session does not interview a human, and it does not add leaves to
the task tree. When its question proves too big for one session, it writes
the survey that it can complete. The survey then lists the parts of the
question that it did not cover.
```

**Reason.** Grove's common skill tells every session to decompose a leaf that
proves bigger than its task. This skill forbids a research session to grow
the tree. Neither text says which rule wins, so a session must guess.

The `grove-planning` skill calls planning "the only kind that grows the tree
generatively". That phrase suggests that the original rule forbids new leaves
for new work, and that it leaves the decomposition of a leaf alone. Option A
states that reading, and it is the recommendation.

**Cost.** Option A can split one half of a pair across several leaves. The
output path of each half then needs a reading, because the rule names one
file for each kind. Option B keeps one file for each half, but a big question
gets a partial survey, and a later leaf must cover the rest.

**Axis.** Effective for the model.

### Keep each survey independent of the other survey's file

**Original text.** None. No rule tells a researcher to leave the other
survey's file unread. The nearest text is in `research-family/SKILL.md`, "How
the two surveys of a pair relate":

```text
A `research-a` leaf without a pair still writes the `-a.md` file, and a `-b`
survey added later renames no file.
```

**Proposed text.** A new paragraph in the same section, after the paragraph
"Neither researcher looks for the other's errors":

```text
**Each researcher builds its survey from its own search.** Do not open the
other survey's file, even when it is already in the working tree. This rule
also holds for a `-b` survey that a later leaf adds after the `-a` survey
exists. A survey that starts from the other survey takes on its frame and its
sources. The pair then loses its breadth.
```

The application also adds a row for the new rule to the folder's manifest,
`plugins/research/conformance/rules.tsv`, with the load
`static({research-a,research-b})`.

**Reason.** The pair exists for breadth, and breadth needs two independent
searches. A `research-a` session usually runs first, so its file is often in
the working tree when the `research-b` session runs. Grove's
`references/decompose.md` creates the three leaves of a pair in one call for
the same reason: a `-b` leaf created after the `-a` session would inherit its
frame. The skill still lets a `-b` survey arrive later, and nothing then keeps
it from the `-a` file. The combining session needs two independent surveys
to judge whether an agreement rests on different sources.

**Cost.** A researcher can repeat a search that the other survey already
made. That repetition is the independence that the pair pays for.

**Axis.** Good for its purpose.

### Say where the search looked when it found nothing

**Original text.** `research-family/SKILL.md`, "What each survey must
contain":

```text
- **A note where the search found nothing.** "No primary source found" is a
  finding. The absence tells a reader how much confidence a claim deserves.
  The note also stops a later reader from running the same fruitless search
  again.
```

**Proposed text.**

```text
- **A note where the search found nothing.** "No primary source found" is a
  finding. Name the places that the search looked in and the terms that it
  used. The absence tells a reader how much confidence a claim deserves. With
  the places and the terms, the note also stops a later reader from running
  the same fruitless search again.
```

**Reason.** The skill's own reason for the note is that a later reader skips
the same search. A note without the places and the terms cannot show that a
new search would be the same, so it cannot serve that reason. Survey B of the
harness research, `launcher/docs/research/harness-delivery-b.md`, already
names its places before its list of silences. Lesson L90 of
`launcher/docs/documentation-lessons.md` asks for the same record.

**Alternatives.** Lesson L90 also asks for a control: the same search finds a
known item. The skill could require that too. It would make each silence
stronger evidence, and each survey longer. This proposal leaves the control
out.

**Axis.** Good for its purpose.

## grove-combine-research

### Record the disagreements and the independence of each agreement

**Original text.** `grove-combine-research/SKILL.md`, "What the session
writes" and "Why this session challenges the surveys":

```text
The session flags every disagreement between the
two surveys.
```

```text
For each claim on which the two surveys agree, ask whether
they reached it through *different* primary sources. If they cite the same
blog post, or neither cites anything, that agreement is worth less than a
disagreement.
```

**Proposed text.** The first sentence becomes:

```text
The session lists every disagreement between the two surveys in the combined
document, with the evidence that each survey gives.
```

A new sentence follows the second passage:

```text
Record the answer beside each agreed claim in the combined document:
independent sources, a shared source, or no source.
```

The application also adds a row for the new rule to the folder's manifest,
with the load `static({combine-research})`.

**Reason.** The skill makes the session ask about independence, but it does
not say that the session keeps the answer. A reader of the combined document
then cannot tell a strong agreement from a weak one. Each combined document
in this repository already records both checks in sections of its own.
Examples are `launcher/docs/research/harness-delivery.md` and
`looper/docs/research/specification-capture.md`. The proposal writes that
practice into the skill, so that the next combining session does not depend
on the habit.

**Axis.** Good for its purpose.
