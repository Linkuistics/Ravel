---
name: grove-clarity-review
description: The skill for a Grove `clarity-review` session. The session judges whether a person can read and understand one text, such as a skill or a document. A fresh subagent reads the text alone and explains it, and the session compares that explanation with the record of what the text must say. The session reports findings without fixes. Use when the launch prompt names this skill, or when running a `clarity-review` session in a Grove working tree.
harnesses: [any]
---

# clarity-review

A `clarity-review` session judges whether a person can read and understand
one text. The text is usually a skill, and it can be a document for people.
The session runs alone, with no person present, and it changes nothing in
the text. It reports findings, and a later task makes the fixes.

**Load the `grove` skill now.** `grove` is the bare skill name. If your
harness requires a plugin namespace, use the namespace under which `grove` is
actually installed. Do not assume one. If you cannot find or read the `grove`
skill, follow the launch prompt's rule for a missing kind skill.

A kind is a type of Grove session, and each kind has its own skill. The
`grove` skill, the common skill that every kind loads, holds the constraints,
the bootstrap, and the procedures to execute, decompose, retire and commit.
This skill holds only what belongs to `clarity-review`.

## Why a fresh subagent reads the text

A person who meets the text has only the text. This session cannot read like
that person. Its bootstrap read the task tree, so it already knows the
project's names and history. A fresh subagent that receives only the text
can still read as a newcomer. So the subagent reads, and this session judges
the subagent's report.

The subagent follows `reader.md` in this skill's folder. That file tells it
how to read, which checks to apply and what to report. This skill calls the
subagent **the reader**. The person is the human whom the reader stands in
for.

## What the task names

The leaf that cuts a `clarity-review` task writes these items in its body.
The session reads them after its bootstrap.

- **The text:** the files to read, at a named commit. For a skill, that is
  its directory.
- **The record:** what the text must make its reader or its agent do. For a
  skill, that is usually its record of intended semantics. For a document, it
  is its contract.
- **The earlier version**, when the text changed: its commit and path, and
  the commits of the change.
- **Earlier reports** on the same text, by their task handles.
- **The leaf that acts on the findings**, by its handle.

The body gives no conclusion of its author. It does not say that the text is
clear, or which changes the author judged harmless.

When the body names no text, the session cannot do its work. Ask the
human, as the `grove` skill directs for required input. When it names no
record, read and report anyway. Then state in the report that no comparison
with a record ran.

## Give the reader the text and nothing else

1. Collect every file of the text at the named commit. For a skill, include
   each file in each subdirectory.
2. Create one fresh subagent for each skill or document. Give each subagent
   its own context.
3. Give it `reader.md`, unchanged, and the files of the text.
4. Give it the guidance that your harness requires for every delegate.
5. Tell it to change no file, to run no program and to return the report
   that `reader.md` defines.

Give the reader nothing else. That excludes the task body, the record, the
earlier version, the diff, any proposal, any earlier report and your own
view. Give the whole text, never a section or one file of it. A partial text
produces marks that come from the missing context, not from the text.

One reader for each text is the default. A second reader of the same text
does not give independent evidence, because both readers share one model and
one set of instructions. Create a second reader only when the first report is
unusable. An example is a report without the explanation. Create that second
reader fresh, and say in the report that it ran.

## Check the reader's report

The report has four parts: the stand-in label, the explanation, the marked
passages and the limits of the read. Check that each part is present. Check
also that the explanation states the force of each rule with the text's own
words, such as "must", "only" or "never". When a part is missing, create one
fresh reader, as the previous section says.

## Compare the explanation with the record

The reader cannot see the record or the earlier version, so some failures are
invisible to it. This session finds them. Do each of these comparisons that
the task's items allow:

- **The force of each rule.** Compare each rule in the explanation with the
  record: its force, its scope, each condition and each exception. A meaning
  that the explanation narrows or widens is a finding, also when the reader
  found the passage clear. The reader repeats the text faithfully, so a
  changed meaning in the explanation usually comes from the text.
- **The change.** Compare each changed passage with the earlier version.
  Set each replaced phrase beside the words that replace it. Name what the
  old words carried and the new ones do not. Look also for a dropped
  exception, a dropped condition and a new definition.
- **New definitions and summaries.** Compare each new definition, summary or
  checklist with the files of the text that state the full rule. Compare it
  also with the code or files that it describes, when the task names them.
- **The gaps.** Each "I could not work out" in the explanation is a finding
  of the class "gap".
- **Copies of outside files.** The reader lists each example that claims to
  copy a file that it did not receive. Check each one against that file.

A fact that needs a run of a program, such as the output of a command, is
outside this kind. Name each such fact in the report for the leaf that acts
on the findings.

## Sort the marks

Check each mark of the reader. Read the passage yourself, as the person
would. Then put the mark in one of these groups:

- **A finding.** The passage is in the changed text, or it blocks the
  acceptance of the task that the text serves.
- **An observation.** The passage is in text that the change did not touch,
  and it blocks nothing. List it apart from the findings. It is not an
  obligation of the leaf that acts.
- **A dependency that the text means to have.** An example is the vocabulary
  of a skill that the text tells its agent to load. Drop the mark, unless the
  person cannot follow the passage without that other text.
- **Already raised.** An earlier report that the task names, or a proposal of
  the author, already holds the point. Point to it, and add no new entry.
- **Owned by another leaf.** The passage belongs to another task of the tree.
  Name that task's handle.

When you cannot reproduce a mark from the text, drop it, and say so in the
limits.

## Write the report

The report is the description of this session's commit, as a review's report
is. The leaf that acts on the findings reads it there. Write it in this order:

1. **The stand-in label.** Open with the two sentences that part 1 of
   `reader.md` gives, unchanged.
2. **What was read.** Name the text, its commit, the number of readers and
   what each reader received.
3. **The findings.** Give each finding the fields of part 3 of `reader.md`.
   Add its source: a mark of the reader, or a comparison of this session.
4. **The observations, and the marks that other tasks own.**
5. **The limits.** Copy the limits of each reader. Add each comparison that
   did not run, and the reason. Add each fact that needs a run.

The report states what is missing, and it gives no rewrite. Each finding
names the passage and the need.

## Hand the findings on

The task names the leaf that acts on the findings. That leaf reads this
session's commit. When the task names no such leaf, and a finding blocks the
acceptance of the text's task, cut one. Cut an `integrate-review-impl` leaf as
the next sibling, with `leaf-insert`. Its body names this session's handle
under `**Reviews:**`. When no finding blocks acceptance, cut nothing.

## Cut a `clarity-review` task

Any session can cut a `clarity-review` task for a text that a person reads.
A review session can cut one beside itself, before its integration. The
owner's configuration must route the kind, or the launch refuses and the loop
stops. So cut it only when the grove's brief or the owner says that the route
exists. Write the items of "What the task names" in its body.
