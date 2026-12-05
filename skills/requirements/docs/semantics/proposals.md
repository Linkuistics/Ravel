# Proposals for the requirements skills

This file lists the changes to the requirements skills that need the owner's
decision. The cleanup of each skill makes the edits that keep the meaning. A
change of what an agent must do, must not do or may do is substantive. The
cleanup lists such a change here, and it does not apply it. The owner decides
every proposal of this folder in one sitting, `requirements-decisions-k84`. A
later step, `requirements-changes-k85`, applies the approved proposals and
nothing else.

The owner decided every proposal below on 5 December 2026, in the
requirements sitting `requirements-decisions-k84`. Its running log holds each
decision in the owner's words. The owner approved each proposal and chose the
recommended option of each. The sitting worded the plain description again in
explicit words. It also added a sentence that counts a chain as one group.

The application `requirements-changes-k85` applied the approved changes. By
the owner's rule on explicit words, it also replaced the coined terms of the
skills, such as "grilling", "fog" and "spine". The skills now say "the full
interview", and the file `grilling.md` is now `interview.md`. This file keeps
the proposals as the cleanups wrote them.

Each proposal gives four things:

- **Original text:** the text as it stands, with its file.
- **Proposed text:** the replacement, or the new text.
- **Reason:** why the change helps.
- **Axis:** the aim of the review that the change serves. The review has
  three aims. The text is clear for a person. The skill is effective for the
  model. The skill is good for its purpose.

Some proposals also state a **cost** or the **alternatives**. A path without a
folder is relative to the skill's directory,
`plugins/requirements/skills/grove-requirements/`. Each original text quotes
the text after the cleanup of `requirements-skills-k83`. The record of each
skill states the rules of the snapshot text at commit `b0db3827`. It also
lists each name that the cleanup changed.

## grove-requirements

These proposals come from the cleanup of `SKILL.md`, `grilling.md` and
`reader-test.md`. The first one comes from the issue "Plain explanations for
the human: reader rules and checks on every surface" (Linkuistics/Ravel#8).
That issue reports a session whose questions passed every sentence rule,
but the human could not understand them. A plain rewrite worked.

### Rehearse each question before the human sees it

**Original text.** None. No file of the skill rehearses a question.

**Proposed text.** A new section in `SKILL.md`, after "When to run a full
grilling":

```text
## Rehearse each question before you ask it

Before the human sees a question that asks for a decision, rehearse it with a
fresh subagent. Give the subagent only the question and its options, and no
other context. The subagent states the decision and the consequences of each
option in its own words.

Compare that statement with what you mean the question to ask. The rehearsal
fails when the statement misses the decision, or misses or changes a
consequence of an option. After the first failed rehearsal, rewrite the
question. Then rehearse the new text with another fresh subagent.

Ask the human after a rehearsal passes, or after the second failed rehearsal
of one question. After the second failure, do not rewrite the question again.
Ask the text that the second rehearsal tested, and tell the human which part
the rehearsals misread. If the harness cannot start a subagent, ask the
question, and tell the human that it had no rehearsal.
```

The application also adds a row for the new rule to the folder's manifest,
`plugins/requirements/conformance/rules.tsv`, with the load
`static({requirements})`.

**Reason.** Issue 8 reports a question that passed every sentence rule, and
the human still chose on trust. A fresh reader who sees only the question
fails in the same place as the human. So the rehearsal finds the gap before
the human pays for it.

`reader-test.md` already uses a fresh reader for a
document. This step uses one for a question. The section sits in `SKILL.md`,
so it binds every question to the human, also below the threshold of a full
grilling.

**Axis.** Good for its purpose: the human decides from a question that they
understand. It also serves clear for a person, for the question's reader.

**Cost.** Each question to the human costs one subagent, or two after a
failed rehearsal, and the time to compare. A rehearsal tests the words of the
question only. It cannot show that the human shares the session's context.

A pass is a check of communication only. It does not show that the
recommendation is right, or that the human understood. A subagent without
context can explain the options and still miss a consequence that neither
the question nor its author stated. The limit of two controls the cost, and
it does not prove that the question is clear. The note to the human without
a subagent keeps the session moving, but it checks nothing.

**Alternatives.**

- No limit on the rehearsals. The proposed limit of two keeps a question from
  holding the session. Grove guides, and it does not gate. Nothing in Grove's
  spine fixes the number two, so the number is the owner's choice.
- After the second failure, rewrite the question once more and ask that text
  without a rehearsal.
- Rehearse only a question at an agreement point: a decision that a spec or a
  decision record will hold. That costs less, and it leaves most questions
  untested.
- No rehearsal.

### Put each question below the threshold to the human

**Original text.** `SKILL.md`, section "When to run a full grilling":

```text
Below that threshold, record the decisions and proceed.
```

**Proposed text.**

```text
Below that threshold, put each open question to the human without the full
procedure. Record the human's decisions, and proceed.
```

**Reason.** The original does not say who decides below the threshold. A
reader can take it to mean that the session decides the open questions itself.
The kind's aim is what should be built in the human's own words, and that aim
is unconditional. The proposed text states the reading that the aim implies.

**Scope.** The next paragraph of the section, on pre-decided questions, stays
as it is. A pre-decided question is not an open question, so the session
records its answer and does not ask the human again.

**Axis.** Clear for a person, and good for its purpose.

### Say how the threshold counts its questions

**Original text.** `SKILL.md`, section "When to run a full grilling":

```text
It runs **only when three or more of this leaf's open questions have
interdependent answers**. Two answers are interdependent when the answer to
one changes the answer to the other.
```

**Proposed text.** The same sentences, then two new sentences:

```text
It runs **only when three or more of this leaf's open questions have
interdependent answers**. Two answers are interdependent when the answer to
one changes the answer to the other. The three or more questions form one
group that such answers link together. Two separate pairs of linked
questions do not meet the threshold.
```

**Reason.** The rule says when two answers are interdependent. It does not
say how to count the questions.

Take four open questions in two separate
pairs, with dependence inside each pair only. One reading counts four
questions with interdependent answers, and the full interview runs. The
other reading needs one linked group of three or more, and the interview
does not run. So the reading decides whether the human gets the full
interview. The review `requirements-skills-k139` raised this point, and its
fresh reader found the same doubt.

The proposed text takes the group reading. Inside a pair, the rule that asks
the foundational question first already orders the two questions. The
interview walks a tree of decisions, which needs three or more linked
questions.

**Axis.** Clear for a person, effective for the model, and good for its
purpose.

**Alternatives.** The count reading: "Count each open question whose answer
depends on the answer to another open question. Two separate pairs of linked
questions meet the threshold." The full interview then runs more often, and
it costs more of the human's attention.

### Say whether the seam check needs the full grilling

**Original text.** `SKILL.md`, section "Agree the test seams while the human
is here":

```text
That check is a grilling move. This session has a human in the loop, so it
makes the check.
```

**Proposed text.**

```text
That check is a grilling move, but it does not wait for the threshold. Make it
in every `requirements` session whose work covers code that tests will
exercise.
```

**Reason.** "A grilling move" can mean that the check runs only inside a full
grilling. The manifest's rule ID, `agree-the-seams-during-grilling`, supports
that reading. But the manifest loads the rule in every `requirements`
session, and `SPEC-FORMAT.md` asks for the check before every spec. The
proposed text takes the wider reading.

**Axis.** Clear for a person, and effective for the model.

**Alternatives.** The narrow reading: "Make the check inside the full
grilling. Below the threshold, record the seams that the brief already
states." The application then renames nothing, because the rule ID fits.

### Scope the early exit for "no fog" to a fresh grove

**Original text.** `SKILL.md`, section "Whether the work needs a task tree":

```text
Fog is uncertainty about the shape of the work. If this session finds no real
fog, say so and do the work directly. No real fog means that the path to done
is already clear, and that the whole work fits one sitting. Such work does not
need a tree, a chain of briefs or a fresh session for each leaf. Do not wrap it
in them.

Running `grove` with no arguments scaffolds a tree and creates a first leaf in
any working tree that has no tree yet. That mechanical fact is not the signal
to keep a tree. The signal is fog from session to session: work whose shape
you cannot see past the next session or two.
```

**Proposed text.** The whole section, with a new first paragraph and a new
last paragraph. The middle two paragraphs stay as they are:

```text
This section applies to the bootstrap leaf of a fresh grove. In a later leaf,
the tree already exists, and this section does not apply.

Fog is uncertainty about the shape of the work. If this session finds no real
fog, say so and do the work directly. No real fog means that the path to done
is already clear, and that the whole work fits one sitting. Such work does not
need a tree, a chain of briefs or a fresh session for each leaf. Do not wrap it
in them.

Running `grove` with no arguments scaffolds a tree and creates a first leaf in
any working tree that has no tree yet. That mechanical fact is not the signal
to keep a tree. The signal is fog from session to session: work whose shape
you cannot see past the next session or two.

When you finish the work, retire this leaf. The driver then starts the finish
of the grove, because no live leaf remains.
```

**Reason.** The section reads as a rule for every `requirements` session. Its
sentence about the bare `grove` command shows that it concerns a new tree. In
a leaf deep in a live tree, "do the work directly" can read as an instruction
to implement inside a requirements session. The original also does not say
how the session ends after the exit. The proposed end follows Grove's
`references/retire.md`: the driver, not the session, finds that a grove is
finished.

**Axis.** Clear for a person, and good for its purpose.

**Alternatives.** Keep the section for every leaf. Then say what "do the work
directly" means in a leaf of a live tree.

### Say what "commit decisions" means beside the running log

**Original text.** `grilling.md`, section "The interview":

```text
Commit decisions and add leaves to the task tree only after the human
confirms that you share an understanding.
```

**Proposed text.**

```text
Record each decision in the task file's running log as it settles, as Grove's
spine directs. Wait until the human confirms that you share an understanding.
Only then write decisions into a spec, a decision record or a brief, and add
leaves to the task tree.
```

**Reason.** The interview holds back committed decisions until a shared
understanding. Grove's spine, in `references/execute.md`, records each
settled decision in the running log at the moment it settles. A reader cannot
tell whether the running log is a commit of a decision. The proposed text
keeps both rules, and it names the artifacts that wait.

**Axis.** Clear for a person, and effective for the model.

**Alternatives.** "Commit" can mean a commit in version control. Then the
proposed text says: "Make no commit of the decisions, and add no leaves, until
the human agrees that you share an understanding."

### A plain description for grove-requirements

**Original text.** The description in the front matter of `SKILL.md`:

```text
The `requirements` session kind. It establishes what should be built, in the
human's own words. It decides whether the open questions meet the threshold
for a full grilling. Use when a grove mandate names this skill, or when
running a `requirements` session in a grove working tree.
```

**Proposed text.**

```text
The `requirements` session kind. It works with a human to establish what
should be built, in the human's own words. It interviews the human one
question at a time when three or more open questions depend on one another.
When a leaf holds a reader checkpoint, it runs that read of a finished
document. Use when a Grove mandate names this skill, or when running a
`requirements` session in a Grove working tree.
```

**Dependency.** The phrase "three or more open questions depend on one
another" follows the owner's decision in the proposal "Say how the threshold
counts its questions". The application words the phrase by that decision.

**Reason.** "Grilling" means nothing to a person who has not read the skill.
The description also omits the reader checkpoint, which is a whole procedure
of the skill. The proposed text names it only for a leaf that holds one,
because the body reaches that procedure on that condition. A harness shows the description when it chooses a skill, so the
person reads it first. Question 9 of `review-method-k29` counts a changed
description as substantive.

**Axis.** Clear for a person.
