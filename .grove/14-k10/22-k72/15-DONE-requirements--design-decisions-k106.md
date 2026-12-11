# design-decisions-k106

## Goal

Put every proposal of the design folder to the owner in one sitting. Follow
the cleanup protocol in the corpus-review brief.

## Context

- `skills/design/docs/semantics/proposals.md`, with each proposal that the
  cleanups and their reviews listed.
- The reports of the folder's reviews and integrations.

## Done when

- The owner decided each proposal: approved, changed or rejected.
- The running log records each decision in the owner's words, beside the
  proposal.
- The owner decided issue 8's suggestions for the moved rules, when
  `core-rules-move` assigned them here.

## Notes

- Group the proposals by skill. For each one, give the original text, the
  proposed text, the reason and the axis, as the cleanup wrote them.
- Ask about one decision at a time where decisions depend on each other.
- `core-rules-move` assigns two decisions here. One is the move of
  `decision-records` to the process folder, and its merge with Grove's format
  of decision records. The other is the general skill for design and
  implementation that holds the policy of
  `docs/adr/project-data-has-one-naming-grammar.md`.

## Decisions (running log)

**Issue 8 came to another session.** This is a fact, not a decision.
`core-rules-move-k94` assigned issue 8's four suggestions to
`looper-decisions-k100`. That session put them to the owner on 9 December
2026. So the condition on issue 8 does not apply to this session.

**One of the two assigned decisions has no proposal.** This is a fact.
`proposals.md` holds the merge of `decision-records`. No text holds the
question of which skill keeps the policy of short specs for project data. So
this session words that question, and it drafts the rule. A review reads the
draft after `design-changes-k107` writes it.

**One linked group meets the threshold.** This is the session's judgement,
not the owner's decision. Three proposals on the audit checklist of
`cli-tool-design` link together. The answer on the short audit lines decides
whether one sentence of precedence covers the lines on identifiers and on
`--yes` and `--force`. So the session asks the three one at a time, the
general one first.

**One pair stays below the threshold.** This is the session's judgement. The
home of the naming policy changes the description of `codebase-design` when
that skill becomes the home. Two linked questions do not meet the threshold,
so the session asks the home first and carries its answer into the
description.

**The other questions go without the full procedure.** This is the session's
judgement. Up to four come in one dialog, each as a separate question with
its own options. The three descriptions of the design kinds form one
question. They follow the descriptions that the owner approved for the
implementation kinds, as question 17 of `looper-decisions-k100` grouped four.

**Every question gets a rehearsal.** This is the session's judgement. The
owner approved a rehearsal before every question on 5 December 2026, in
`requirements-decisions-k84`, with a limit of two. The installed
`grove-requirements` skill predates that decision, so this session applies it,
as the earlier sittings did. A fresh subagent receives the introduction, one
question and the skill-loading obligations, and nothing else.

**The questions carry no preview, and the writes wait.** This is the session's
judgement. A preview can fail to reach the owner, by lesson L133. The running
log records each decision as it settles. No other file changes, and no commit
happens, until the owner agrees a summary of the decisions.

**The order of the questions.** This is the session's judgement. The first
dialog asks the general question on the short audit lines. The second asks
the home of the naming policy, the merge, the log and the visual document.
The third and fourth ask the lines on identifiers, then on `--yes` and
`--force`. The descriptions come last, because a description summarises what
the other answers settle.

**No proposal of the session's own on Grove in `codebase-design`.** This is
the session's judgement. The record of `codebase-design` notes that the skill
names Grove in one paragraph. The layering record forbids such a reference
only in the general skills of the communication, process and engineering
folders. A rule for the design folder would also reach `decomposition-design`,
which names Grove's kinds and stays outside this review. So the session adds
no proposal, and the summary names the open point.

**The inherited open points stay open.** This is the session's judgement. The
records and two integrations list ambiguities that the original text already
had. Each repair would change a rule, and none blocks the application. So
the summary lists them, and the owner can take any of them up.

**Evidence: the first five rehearsals passed.** This is the session's
measurement, not a decision. They read the question on the short audit lines
and the four questions of the second dialog. Each reader stated the decision
and each consequence of each option, with no miss and no change. Each took 3
tool calls, 5.8 to 8.6 minutes, and 78,000 to 98,000 tokens.

The readers' notes led to repairs of wording. No repair changed a decision or
a recommended option, so no rehearsal read the repairs.

- The introduction now names the review's three aims, and it says that an
  agent does not read a skill's record. It explains why twelve proposals make
  ten questions, and how to change a text through "Other".
- The question on the audit lines names the three parts of the audit file
  that its passages come from. It counts six gaps and seven passages. It
  keeps apart the agent that runs a tool and the agent that audits it.
- The question on the policy repairs a broken sentence before the draft. The
  draft says "layout spec", because "spec" also named the records that it
  covers. The question says why both options sit in the design folder, and
  how the owner gives the sentence that the decision record needs.
- The question on the merge lists the other three parts of a minimal record.
  It adds that further current mentions of `decision-records` exist. They are
  in Grove's two READMEs, its context map, three specs and one decision
  record.
- The question on the log keeps "agent" for the session's model and "formal
  model" for Alloy and Quint. It states the cost of the recommended option.
  It also says that the log behind the skill was one Markdown file in Grove's
  repository.
- The question on the visual document gives each option its effects now and
  later. It adds that Ravel stops a session's processes when the session
  ends, so a server that option D starts stops too.

**The plan of the merge misses current mentions.** This is the session's
finding. Step 5 of the merge proposal names the skill texts, the two READMEs
of the folders and `simplify-project` with its record. A search outside
`.grove/`, `target/` and the version-control folders found `decision-records`
in more files.

The current ones are `looper/README.md`, `looper/plugins/README.md`,
`looper/CONTEXT-MAP.md` and three specs: `external-pack-contract.md`,
`pack-membership.md` and `owner-skill-delivery.md`. The decision record
`a-skill-states-what-binds-without-its-dependencies` is current too. The
other hits are history, such as the changelog, inventories, logs and
fixtures, and they stay. The Rust test `plugin_fallback.rs` names the skill
only in comments that tell its history.

**Question 1: the short audit lines state their exceptions.** On 11 December
2026 the owner chose "Change the passages (Recommended)". The question put
three options: change the passages, a statement of precedence, and no
change.

- `references/auditing-and-refactoring.md` of `cli-tool-design` takes option
  A of the proposal "The short audit lines keep the exceptions of SKILL.md".
  Seven passages change, in the checklist's opening, two checklist lines, one
  anti-pattern and refactoring steps 1, 3 and 4.
- The paragraph that opens the refactoring steps gains the proposal's
  sentence: "The exceptions that `SKILL.md` gives for one command also hold
  here."
- The texts are the cleanup's, so they need no second review. No decision
  record holds them, so the session asked for no sentence.
- The answer is the foundation of the linked group. The questions on the
  identifier lines and on `--yes` and `--force` carry it.

**Question 2: `codebase-design` holds the policy on persistent files.** On
11 December 2026 the owner chose "The code design skill (Recommended)". The
question put two options: a principle in `codebase-design`, and a new skill
for the policy alone.

- `codebase-design` gains the session's draft rule as a principle, beside
  "Hide decisions, expose guarantees". The draft is the session's, so a
  review reads it after `design-changes-k107` writes it.
- The decision record `project-data-has-one-naming-grammar` names the skill
  in its section "The policy". The description question for
  `codebase-design` carries the new case of use.
- The decision changes a decision record, so the session asked for the
  owner's sentence in the same message. The dialogs of questions 2 and 6
  returned none. So the session asked for it in plain text after question 6,
  and the owner wrote this sentence on 11 December 2026:

<!-- tc: off because the owner's words are quoted verbatim -->
> Sessions designing file layouts will meet the rule in codebase-design.
<!-- tc: on -->

The sentence matches the decision, by the session's reading. The rule goes
into `codebase-design`, and a session that designs a set of files meets it
there.

**Question 3 stays open: the owner leans to option A, with a concern.** On
11 December 2026 the owner chose no option and wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> I think #1, but my concern is that this makes the reasoning procress
> monotonic, rather then defeasible, and we might end up not revisiting
> decisions when later circumstances change because they are explicitly
> rejected. This may however be a more general problem to be solved ina more
> general, wider context.
<!-- tc: on -->

- "#1" is the first option, "Every record names it". "Procress" means
  "process".
- The session reads the concern as follows. A named rejection can read as
  final, so nobody reopens it when the circumstances that justified it
  change.
- The repository's own decision records already answer that concern for
  each considered option. Each one states what would reopen it, such as
  "Reopen it if a tool that reads project data needs CamelCase." Under
  option A as proposed, that condition stays optional.
- So the session puts a follow-up question: whether a named rejected
  alternative must carry the condition that would reopen it. The question
  gets a rehearsal first. The owner's choice of the merge plan does not
  depend on it.
- The session offers to record the wider problem with the summary, as an
  issue on Linkuistics/Ravel. Publishing waits for the owner's yes.

**Question 4: one log file, without the append-only sentence.** On
11 December 2026 the owner chose "One log file (Recommended)". The question
put four options: one log file, one log file that only grows, a place that
each project chooses, and no change.

- `references/keeping-a-log.md` of `model-led-development` takes option A of
  the proposal "Say where the log of modelling sessions lives", without its
  last sentence. The paragraph goes after the paragraph that ends "stop
  appending (below)".
- The paragraph reads: "Keep the log as one Markdown file in the project's
  repository, beside its design documents. If the project already has such a
  log, append to it. If it has none, the first session that needs the log
  creates it."
- The text is the cleanup's, shortened by one sentence. It adds no new
  wording, so it needs no second review. No decision record holds it, so the
  session asked for no sentence.

**Question 5: a design session alone writes its visual document and serves
nothing.** On 11 December 2026 the owner chose "Write it, serve nothing
(Recommended)". The question put four options: write it and serve nothing,
diagrams only with a person, no change, and always serve it.

- `references/visual-design-discussion.md` of `grove-design` takes option A of
  the proposal "Say what the visual document is for in a session with no
  human present". Its paragraph follows the first paragraph of the section
  "Present in a browser".
- The text is the cleanup's, so it needs no second review. No decision record
  holds it, so the session asked for no sentence.

**Question 6: the identifier lines follow item 10.** On 11 December 2026 the
owner chose "Follow the main rule (Recommended)". The question put three
options: follow the main rule, a compulsory prefix, and no change. It carried
the answer to question 1.

- `references/auditing-and-refactoring.md` takes option A of the proposal
  "The audit line on identifiers follows the skill's rule". Two checklist
  lines replace the line on identifiers in the group "Conventions". The
  anti-pattern "Bare-integer IDs" becomes "Bare integers as the tool's own
  IDs", with its exception for IDs that the tool does not own.
- Item 10 of `SKILL.md` does not change.
- The texts are the cleanup's, so they need no second review. No decision
  record holds them, so the session asked for no sentence.
- The session repaired the question after its rehearsal passed. It quoted
  item 10, gave an example of each kind of ID, and gave each option its
  effects now and later.
- The owner's sentence for question 2 did not come with this answer either.
  So the session asks for it in plain text, and it waits.

**Evidence: seven more rehearsals passed.** This is the session's
measurement, not a decision. They read the questions on the identifier lines
and on `--yes` and `--force`, and the four description questions. They also
read the session's follow-up on rejected alternatives. Each reader stated the
decision and each consequence of each option, with no miss and no change.
Each took 3 or 4 tool calls, 5.3 to 8.6 minutes, and 75,000 to 98,000
tokens.

The readers' notes led to repairs of wording. No repair changed a decision or
a recommended option, so no rehearsal read the repairs.

- The flag question now asks which flag the audit requires, so that its
  first option no longer answers "no". It gives a real safety check as an
  example: `git branch --delete` refuses an unmerged branch, and `--force`
  overrides that check.
- The follow-up names the earlier choice as "every record names it", not
  "the first option". It shows the minimal record's four entries, and it
  says that no process checks a reopening condition.
- The description questions list each small edit, show the approved
  description of `grove-review-impl` as the pattern, and say that "settled
  requirements" is the body's own phrase. The addition to the description of
  `codebase-design` now says that the skill "asks for" a layout spec, because
  "covers" could read as "contains".

**Question 7: the audit requires `--yes`.** On 11 December 2026 the owner
chose "Require --yes (Recommended)". The question put two options: require
`--yes`, and accept either flag. It carried the answer to question 1, and it
was the last question of the linked group.

- `references/auditing-and-refactoring.md` of `cli-tool-design` takes option
  A of the proposal "The audit separates confirmation from a safety
  override". The line under "Behaviour" becomes the proposal's line.
- The skill's record of intended semantics no longer lists the gap as an
  open point. It describes the new line instead.
- The text is the cleanup's, so it needs no second review. No decision
  record holds it, so the session asked for no sentence.

**Question 8, the follow-up to question 3: a specific reason keeps a
rejection open to change.** On 11 December 2026 the owner answered in their
own words:

<!-- tc: off because the owner's words are quoted verbatim -->
> #1, although that require the rejector to be able to forsee every situation
> that might bring it back as an option. We should maybe ensure that the
> rejection reason is *so specific* that any change that invalidates that
> reason brings it back as an option. We can always re-reject it, but at least
> we don't remain commited to obsolete decisions.
<!-- tc: on -->

- "#1" is the first option, "Name what would reopen it". "Forsee" means
  "foresee", and "commited" means "committed".
- The session reads the answer as follows. The owner approves the aim of the
  first option, and changes its means. A writer cannot foresee each change
  that would reopen an alternative. So each reason for a rejection must be
  specific enough that any change that invalidates it reopens the
  alternative.
- A reopened alternative is an option again, and a later decision can reject
  it again. The harm to avoid is a commitment to a decision whose reason no
  longer holds.
- The answer conflicts with one passage of `decision-records`, which the plan
  of the merge carries into the format. The passage says that "Some
  rejections are closed forever", and that "Nothing would reopen this" is
  then a legitimate answer. Under the owner's answer, a rejection stays
  closed only while its reason holds.
- The session drafts the wording for the merged format. The summary carries
  the draft for the owner's agreement. The draft is the session's, so a
  review reads it after `design-changes-k107` writes it.

**Question 3 settles: every record names its rejected alternative.** This
follows from the owner's answers to questions 3 and 8. The merge takes option
A of the proposal "Merge decision-records into recording-decisions", with the
plan of the merge. The fourth entry of the minimal record and the section on
considered options take the wording that the owner agrees in the summary.
Step 5 of the plan also takes the fuller list of mentions above.

**Questions 9 to 12: the four descriptions become plain.** On 11 December
2026 the owner chose the recommended option of each question in the fifth
dialog. While the session recorded the answers, the owner added:

<!-- tc: off because the owner's words are quoted verbatim -->
> These are all easier to understand for a person
<!-- tc: on -->

- Question 9, the skill for formal models: "Plain description
  (Recommended)". `model-led-development` takes the proposal "A plain
  description for model-led-development". The other option was no change.
- Question 10, the skill for command-line tools: "Plain description
  (Recommended)". `cli-tool-design` takes the proposal "A plain description
  for cli-tool-design". The other option was no change.
- Question 11, the skill for designing code: "Plain, with the new case
  (Recommended)". `codebase-design` takes the proposal "A plain description
  for codebase-design", with the session's addition. The other options were
  the plain text for code only, and no change.
- Question 12, the three skills of Grove's design sessions: "Plain, all three
  (Recommended)". `grove-design`, `grove-review-design` and
  `grove-integrate-review-design` each take their proposal "A plain
  description for" the skill. The other option was no change.

The session's addition to question 11 has two parts. The first is the third
sentence: "It also asks for a short layout spec of each set of persistent
files." The second is the last case of use: "or design a set of files that a
person or a tool finds by path".

The texts of questions 9, 10 and 12 are the cleanup's, so they need no second
review. The addition of question 11 is the session's, so a review reads it
after `design-changes-k107` writes it. No decision record holds a
description, so the session asked for no sentence. After the rehearsal, the
session added two sentences to question 11, which link the addition to the
owner's sentence on the policy home. That repair changed no decision and no
recommended option.

**Each proposal has an answer.** This is a fact. The twelve proposals of
`proposals.md` and the session's question on the policy home each have the
owner's answer. `visual-design-discussion` has no proposal. One wording waits
for the owner's agreement in the summary. It covers the reason entry of the
minimal record, and the passage that calls some rejections "closed forever".

**Evidence: the rehearsal of the summary passed.** This is the session's
measurement, not a decision. A fresh reader stated every part that the
agreement approves, each decision, the three texts and the closing writes.
It kept the side question apart from the agreement. It took 3 tool calls,
8.7 minutes and 101,000 tokens.

The reader's notes led to repairs of wording. No repair changed a decision.

- The summary shows the two texts that the wording on reopening replaces, in
  full, and it says what the new entry keeps.
- It says that a record that exists today keeps its form until a session
  revises it. It also says that the description of `recording-decisions` does
  not change, because it already covers writing a record.
- It says that the running log holds the owner's sentence for question 2, and
  which sentence of the naming record changes.
- It names the seven files by kind. It says that one review reads the applied
  changes, and that a repair which would change a rule comes back to the
  owner.
- It replaces "flags" in the line on the anti-pattern, because the skill uses
  the word for command-line options. It replaces "serves nothing" in question
  5, because "it" could name the session or the document.
- It says that the agreement does not decide the open points.
- It adds a note for `design-changes-k107`. The new principle of
  `codebase-design` names its source, because the skill says that its
  principles apply rules of Ousterhout and Hickey.

**A second side question: an issue for the writing skill.** This is the
session's judgement. The reader asked how the rule of L144 and L150 reaches a
session after the remaining sitting. Only the reference `decision-requests.md`
of `technical-communication` would carry it to every session.

That skill is one of the four screened skills, so a change to it also reruns
its part of the screen. So the session recommends an issue on
Linkuistics/Ravel, which a later change to the skill can take with others.
The side question gets its own rehearsal first.

**Evidence: the first rehearsal of the second side question passed.** This
is the session's measurement. The reader stated the decision and the effect
of each answer. It took 3 tool calls, 5.3 minutes and 74,000 tokens. Its
notes asked for the skill's name, the cost of a rerun and the issue's
wording.

**The second side question names another skill.** This is the session's
judgement. While it answered the reader's notes, the session found
`asking-a-person-to-decide` in the communication folder. A session loads that
skill before it asks a person to decide. The skill asks for the sentence in
the same message, as `decision-requests.md` does, and it is not one of the
screened skills. So the issue now asks that skill for the rule, and the
question gets its second rehearsal.

**Evidence: the second rehearsal of the second side question passed.** This
is the session's measurement. The reader stated the decision and the effect
of each answer. It took 3 tool calls, 6.2 minutes and 79,000 tokens. Its
notes led to repairs of wording, and no repair changed the recommendation.

- The question names three answers, "issue", "task" and "no". It offered a
  task, but it asked for yes or no.
- It drops "now", which the introduction defines as the time of the later
  task.
- Both side questions use "publish" for an issue.
- The rule applies at an agreement point, as the note in the brief does.
- The question gives the reason for its recommendation, and it points to the
  texts of both issues.

**The owner's answer to the summary: agreement in general, with one
concern.** On 12 December 2026 the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> I agree in general, however I'm worried that the discussion of persistent
> files is too specific to grove itself. It is a general architectural
> principle, but you seem to be phrasing it only in relation to the grove
> mechanisms. In the general form it is less specific and more a skill about
> how a system that stores things in files should possibly treat those files
> as a compositional/reuse/integration mechanism.
>
> Side issue 1: I don't think we need to record the defeasible reasoning issue
> at this point - the change to the rejected alternatives language is ok for
> now.
>
> Side issue 2: I think we should maybe deal with that in this grove, not as a
> separate issue.
<!-- tc: on -->

- The agreement covers the decisions of the twelve questions, the wording on
  reopening and the writes of the close. The owner calls the wording on
  reopening "ok for now".
- The concern covers the rule on persistent files. The addition to the
  description of `codebase-design` and the section "The policy" of the naming
  record follow that rule, so they wait with it.
- Side question 1: no issue.
- Side question 2: the route "Task", by the session's reading of "deal with
  that in this grove". The close adds a task to the corpus review. It adds
  the rule to `asking-a-person-to-decide`, and a review reads it.

**The rule on persistent files takes its general form.** This is the
session's judgement on the owner's concern. The rule named Grove's own cases:
decision records, task trees, slugs and a status word in a file name. The
naming record already states those details as Ravel's application.

So the session redrafts the rule as a general principle. By that principle, the
files that a system stores are an interface, through which other tools
compose, reuse and integrate. The redraft goes to the owner as one question,
with a rehearsal first.

- A decision record holds the answer, so the question asks for the owner's
  sentence in the same plain message, by lessons L144 and L150.
- "More a skill about" can also mean a skill of its own. That would change
  the answer to question 2. So the question offers it as a third answer, with
  its cost.
- The owner's concern is a correction of how the session wrote, so it is a
  documentation lesson. The close adds it to the lessons record as L152.

**Evidence: the first rehearsal of the general form passed.** This is the
session's measurement. The reader stated the decision and the effect of each
answer. It took 3 tool calls, 8.0 minutes and 95,000 tokens. Its notes found
gaps in the general text itself, so the session repaired the text and the
question. The repairs change the text that the owner decides on, so the
question gets its second rehearsal.

- "Find by path" could cover every file, private caches included. The text
  now says "files that people or other tools use directly".
- A tool cannot write a file without its format. The spec now states what
  each kind of file holds, "in which format".
- The text called the files an interface, but it said nothing of a change. It
  now says: "Change the spec as you change any interface, because other tools
  rely on it."
- "Covers them too" had no clear referent. The text now says that the code
  which writes the files stays hidden behind the spec.
- The question shows the earlier rule, the whole new description, and the
  record's section before and after. It lists what the general text keeps,
  leaves out and adds. It gives each answer its effect now and later.

**Evidence: the second rehearsal of the general form passed.** This is the
session's measurement. The reader stated the decision and the effect of each
answer. It took 3 tool calls, 7.7 minutes and 92,000 tokens. Its notes led to
the last repairs of wording. No repair changed the recommendation.

- The new sentence of the description dropped the condition "that people or
  other tools use directly", so it made every stored file an interface. Both
  new parts of the description now keep the condition.
- The text says "the grammar of their names" again, in place of "how the
  system forms their names".
- "Treat a change to the spec as a change to an interface" replaces "Change
  the spec as you change any interface", which could also mean "update the
  spec with every change".
- The question says that files which only the system's own code reads stay
  private. It names the record's sections that hold Ravel's details of
  naming.
- Under "change", the session waits for the redraft before it closes, and the
  owner can keep the earlier rule. Under "own skill", the record's section
  says that a skill of its own will hold the policy.

**The owner agrees the general form.** On 12 December 2026 the owner answered
the question on the general form:

<!-- tc: off because the owner's words are quoted verbatim -->
> agree
<!-- tc: on -->

- The question put three answers: agree, change and own skill. "Agree" was
  the recommended answer.
- The general text replaces the session's earlier rule as the principle for
  `codebase-design`. The two texts that follow from it change with it. They
  are the addition to the description and the section "The policy" of the
  naming record.
- The answer to question 2 stands, because the principle goes into
  `codebase-design`.
- The question asked for the owner's sentence in the same plain message, and
  the reply held none. The owner's answer to the summary already states the
  intent in their words. It describes "how a system that stores things in
  files should possibly treat those files as a compositional/reuse/integration
  mechanism". By the session's judgement, that answer serves as the sentence,
  so the session did not ask again.
- The new third sentence of the description says "files that other tools use
  directly". The principle and the new case of use say "files that people or
  other tools use directly". So the third sentence keeps a shorter condition
  than the note on the second rehearsal says. The owner agreed the text as it
  stands, and the review of the applied changes can weigh the difference.

**The texts that the owner agreed.** This is a fact. `design-changes-k107`
writes these texts as they stand here. Each one replaces any earlier draft in
this log. The owner agreed the wording on reopening in the answer to the
summary, and the other texts in the answer above.

The principle for `codebase-design`, beside "Hide decisions, expose
guarantees":

```text
- **Treat stored files as an interface.** When a system keeps data in files that people or other tools use directly, those files are an interface of the system. Other tools compose with them, reuse them and integrate through them, without the system's code. So give each set of such files a short layout spec, as a schema states an interchange format. The spec states where the files live, the grammar of their names, and what each kind of file holds, in which format. Another tool then reads and writes the files from the spec alone. Treat a change to the spec as a change to an interface, because other tools rely on it. The spec exposes the guarantees, and the code that writes the files stays hidden, as "Hide decisions, expose guarantees" asks.
```

The description of `codebase-design`. It is the rewrite's proposal, with a
new third sentence and a new last case of use:

```text
Design or review the structure of code with one vocabulary and principles drawn from Ousterhout, Hickey and Feathers, in any language. It covers modules with simple interfaces, concerns that vary independently, and places where a test can replace behaviour. It also treats the files that other tools use directly as an interface of the system that keeps them. Use when you design or review a module's interface, restructure coupled code or state, or decide where a seam goes. Use also when you judge whether an abstraction pays for itself, make code easier to test, or design files that people or other tools use directly.
```

The wording on reopening, in the merged format of decision records. In the
minimal record, the fourth entry gains the word "specific":

```text
- The rejected alternative, and the specific reason for its rejection.
```

A new paragraph follows the list of four entries:

```text
State the reason for a rejection so specifically that a reader can tell when it stops holding. Any change that makes the reason false reopens the alternative. A reopened alternative is an option again, and a later decision can reject it again. The writer does not need to foresee the changes that would reopen it.
```

The section on considered options comes from `decision-records`. Its entry
reads:

```text
- **Considered options**, when more than one rejected alternative is worth remembering. Give each option the specific reason for its rejection, as the minimal record does. A future reader then tests each reason against present conditions, instead of arguing the decision again from the start. When a change that would reopen an option is already known, name it too.
```

The section "The policy" of `docs/adr/project-data-has-one-naming-grammar.md`.
This text replaces the section's three sentences:

```text
This record applies a general principle of design to Ravel's project data. When a system keeps data in files that people or other tools use directly, those files are an interface of the system. Other tools compose with them, reuse them and integrate through them. The principle "Treat stored files as an interface" in `codebase-design` states the general form. This record states Ravel's application: a short spec for each family of its files, and one grammar for the tokens that the project chooses.
```

**The writes of the close.** This is a fact.

- `design-changes-k107` gained Done-when items and Notes. They point to the
  entry "The texts that the owner agreed". They also name the source of the
  new principle and the seven further files of the merge. The task's last
  act is the cut of a review.
- `sentence-in-plain-message-k207` joined the corpus review, after
  `skill-renames-k179`. It adds the rule on agreement points to
  `asking-a-person-to-decide`, and it cuts its own review.
- The brief of the corpus review gained a note. It states the rule on
  agreement points, and it names the lessons and the new task.
- The record of documentation lessons gained L150, L151 and L152.
- Each file that the close wrote passes the checker with no hard finding.

**The check of the tree against the root brief found no signal.** This is the
session's judgement. The session added one task and no node. No chain only
produces more chain, and no review repeats on work that nobody uses yet.

The task and its later review trace to the root brief's condition on the
corpus review. By that condition, the owner decides each substantive change
of policy. The owner chose the task in the answer to the second side question.
