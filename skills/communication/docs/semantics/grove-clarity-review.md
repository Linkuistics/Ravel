# grove-clarity-review: intended semantics

This record states what the skill `grove-clarity-review` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The skill
has two agents. The first is a session of the `clarity-review` kind. The
second is the fresh subagent that the session creates, the stand-in reader,
which follows `reader.md`. A review compares each later change of the skill
with this record. A change that would make the record false is substantive,
and the owner decides it.

The record describes the skill as `clarity-kind-k74` wrote it. That leaf ran
after the corpus review, and the owner decided where the kind lives.

## Sources

- **The original text.** The skill is new. Its reader instructions come from
  the shared instructions of the corpus review, in
  `skills/communication/docs/clarity-reviewer.md` at commit `990e13d6`. The
  reader part of that file became `reader.md`. The rest stayed in the file,
  which is now the maintainers' document.
- **Grove.** The skill did not come from Grove. Grove's teaching and exchange
  rules are among the sources of the reader instructions, and the
  maintainers' document maps each one.
- **Upstream.** The skill adapts no upstream prose.
- **Evidence.** The reports of 30 reviews of the corpus review shaped the
  changes. The maintainers' document names each lesson and where the kind
  applies it.
- **Dependencies.** The skill loads the `grove` skill, which ships in another
  pack. It names `leaf-insert`, a command of Grove's `grove-llm` program, and
  the kind `integrate-review-impl`.

## Purpose and when the skill applies

The skill makes a session judge whether a person can read and understand one
text. The text is usually a skill, and it can be a document for people. A
fresh subagent reads the text alone and explains it. The session compares
that explanation with the record of what the text must say. It reports
findings, and it changes nothing in the text.

A session applies the skill when a Grove mandate names it, or when it runs a
`clarity-review` session in a Grove working tree. The session runs without a
person present.

## What the skill makes the session do

1. Load the `grove` skill. If that fails, follow the launch prompt's rule for
   a missing kind skill.
2. Read the items of the task body. They are the text at a commit, the
   record, the earlier version, earlier reports and the leaf that acts.
3. Without a text, ask the human. Without a record, read and report, and
   state that no comparison ran.
4. Collect every file of the text, with each subdirectory.
5. Create one fresh subagent for each skill or document, each in its own
   context.
6. Give each subagent `reader.md` unchanged, the whole text and the guidance
   that the harness requires for every delegate. Give it nothing else.
7. Check that the reader's report has its four parts. Check also that the
   explanation states the force of each rule in the text's own words.
8. Create one fresh second reader only when the first report is unusable.
9. Compare the explanation with the record. Compare each changed passage
   with the earlier version.
10. Compare each new definition or summary with the full rule. Compare each
    copy of an outside file with that file.
11. Treat each "I could not work out" as a gap.
12. Check each mark by reading the passage as the person. Then sort it into
    one of five groups.
13. Drop a mark that the text does not reproduce, and say so in the limits.
14. Write the report as the description of the session's commit, in five
    parts.
15. When no leaf acts and a finding blocks acceptance, cut an
    `integrate-review-impl` sibling with `leaf-insert`.

The five groups of a mark are a finding, an observation, an intended
dependency, an earlier point and a point of another task. The five parts of
the report are the stand-in label, what was read, the findings, the
observations and the limits. A cut integration names this session's handle
under `**Reviews:**`.

## What the skill makes the reader do

1. Read every file that it received, as a person who knows software
   engineering but not the project.
2. Write its explanation before it applies the checks.
3. Apply each check under one threshold. A person could misread the passage,
   fail to follow it or need to reread it.
4. Report in four parts: the stand-in label, the explanation, the marked
   passages and the limits of the read.
5. State the force of each rule in the explanation with the text's own words.
6. List each dependency on an outside text. List also each example that
   claims to copy a file that it did not receive.

## What the skill forbids

- The session changes no file of the text, and it gives no rewrite.
- The session gives the reader no part of the task body, the record or the
  earlier version. It also gives no diff, proposal, earlier report or view of
  its own.
- The session gives the reader no section or single file in place of the
  whole text.
- The reader opens no file outside what it received, and it searches neither
  the repository nor the web.
- The reader runs no program, including the writing checker, and it uses no
  checker result as evidence of clarity.
- The reader fills no gap from general knowledge.

## What the skill leaves the agent free to do

- The session chooses how to collect the text, within the named commit.
- The session can drop a mark that it cannot reproduce, with a statement in
  the limits.
- The reader chooses its own words for the explanation, and it can name a
  "new pattern" that no check names.
- Any session can cut a `clarity-review` task, when the grove's brief or the
  owner says that the route exists.

## Reasons that the skill gives

- The session read the task tree at its bootstrap, so it cannot read as a
  newcomer. A fresh subagent can.
- A partial text produces marks that come from the missing context.
- A second reader of one text shares the model and the instructions, so its
  agreement is not independent evidence.
- The reader cannot see the record or the earlier version, so the session
  makes those comparisons.
- Ravel refuses a session of a kind without a route, so a task of the kind
  needs a route first.

## Open points

- No review measured the cost of a read in time or tokens.
- No person read a text to check the reader's marks. Each result is a
  stand-in's verdict.

## Pinned wording

The rows of `skills/communication/plugins/communication/conformance/rules.tsv`
whose load predicate is `static({clarity-review})` pin the skill's wording.
