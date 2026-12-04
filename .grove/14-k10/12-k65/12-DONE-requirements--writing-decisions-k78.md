# writing-decisions-k78

## Goal

Put every proposal of the writing folder to the owner in one sitting. Follow
the cleanup protocol in the corpus-review brief.

## Context

- `skills/writing/docs/semantics/proposals.md`, with each proposal that the
  cleanups and their reviews listed.
- The reports of the folder's reviews and integrations.

## Done when

- The owner decided each proposal: approved, changed or rejected.
- The running log records each decision in the owner's words, beside the
  proposal.
- The owner decided the suggestions of Linkuistics/Ravel#8 for the writing
  rules and for the hooks.
- The owner decided the change of the instruction about upstream text.

## Notes

- Group the proposals by skill. For each one, give the original text, the
  proposed text, the reason and the axis, as the cleanup wrote them.
- Ask about one decision at a time where decisions depend on each other.

## Decisions (running log)

**The full grilling procedure applies.** This is the session's judgement, not
the owner's decision. Several proposals depend on others. The three hook
checks, for the question dialog, the stop and the diagram boxes, all apply the
rule against coded references. The record on gates changes with the hook
proposals that the owner approves.

The reader lines of the always-on instruction also rest on the reader item of
the precedence order. So the session asks one question at a time, and each
foundation comes before the questions that depend on it.

**The order of the questions.** This is the session's judgement. The reader
rules of `technical-communication` come first: the reader item, then the rule
against coded references, then the other reader rules. The hook proposals
follow, and the record on gates closes them. The other proposals of
`technical-communication` come next, then the editorial skills, then the
walkthrough skill. Among the editorial skills, the question on how a stage
waits for a human comes before the two proposals that use the same handoff.

**The scope of issue 8 in this sitting.** Issue 8 makes five suggestions for
the writing rules and four for the hooks. Each has a proposal in
`skills/writing/docs/semantics/proposals.md`, and a tenth proposal changes the
record on gates. The five suggestions for Grove's core belong to the node
`looper-review`, so this sitting does not decide them.

**Question 1: the reader joins the precedence order.** On 2026-11-30 the owner
approved the proposal "The reader joins the precedence order", the
recommended option.

- The precedence order of `SKILL.md` gains item 3, the reader, in the
  proposed text. The sentence rules and house style become items 4 and 5.
- `always-on/instruction.md` gains the short form as its item 3.
- The question named the limit. In a reply, the model could cite the reader
  to break a sentence rule, and only the reply log would show it.
- The owner did not reject the item.

**Evidence for the question on the blocked stop.** This is the session's
measurement, not a decision. The sample is the assistant texts of 20 words or
more in the 40 newest transcripts of this project. They date from 27 to 30
November 2026, and this session is not among them. They hold 103 turns. A
turn reaches a count of 3 or more in these cases:

- The four proposed patterns, over the whole turn: 85 turns.
- The four patterns, on the last text of the turn alone: 51 turns.
- The patterns without code spans, over the whole turn: 8 turns.
- A code span from its second appearance in the turn, with the other three
  patterns: 37 turns.

Most turns of the sample are long unattended sessions, so an interactive turn
may score lower. The patterns cannot tell a pointer after a plain statement
from a code that a text reasons with. The scripts stayed in the session's
scratchpad, outside the repository.

**The sitting resumes.** The session of 30 November ended before the owner
answered question 2. A new session resumed the sitting on 4 December 2026,
and it put question 2 to the owner again.

**Evidence for the question on coded references.** This is the session's
measurement of 4 December 2026, not a decision. A scratch script used the
checker's own masking and the gate's own rule for skipped files. It applied
the three proposed patterns to the prose outside code font of each gated
Markdown file in the repository. It ignores the `off` and `pending` regions,
so it can count too many.

- 529 of the 3,162 gated files hold at least one match.
- 55 of the 56 live task files and briefs match, each on its first line
  alone. That line is the handle that Grove's task format requires.
- The symbol pattern misses a name with two or more underscores, such as
  `last_assistant_message`. It also misses a name with a digit, such as
  `utf_8`.

The script stayed in the session's scratchpad, outside the repository.

**Question 2: the rule against coded references.** On 4 December 2026 the
owner chose "Advisory (Recommended)". The question put four options: the
advisory level, the hard level as proposed, the hard level with symbols
advisory, and no rule.

- The rule joins the skill in the proposed text. That is the row in the core
  table of `SKILL.md`, the rule text in `references/words.md` and the line in
  the always-on instruction.
- The checker reports each finding of the rule at the advisory level, for
  each proposed pattern. So the document gate does not show it. The reply
  log counts it beside the other rules, and its hard count for each 100
  words does not change.
- Three proposed checks would act on the findings of this rule at either
  level. They check the question dialog, the end of a turn and diagram
  boxes. Their own questions decide them.
- The question named the cost. No hook tells the model about a coded
  reference in a document.
- A correction for the application, not a decision of the owner: the symbol
  pattern misses the names that the measurement above names. The application
  widens the pattern to the names that the rule intends.

**Question 3: a reference file for decision requests.** On 4 December 2026
the owner chose "Sentence only when weighty". The question put three
options: the file as proposed (the recommended option), the file with the
sentence only for weighty decisions, and no file.

- The file `references/decision-requests.md` joins the skill. Its row in the
  rule index and its line in the reading guide of `SKILL.md` come with it.
- The seven steps keep their order. Step 7 always asks the reader to choose.
  It asks for the sentence that restates the choice only when a spec or a
  decision record will hold the decision. Grove's exchange rules use the
  same condition today.
- The paragraph after the steps, and the example, change to match.
- The owner changed the proposal, so the application writes the new words.
  The cleanup protocol then decides whether that text needs a second review.
- In this sitting, the session asks for the sentence only at such a
  decision.

**Question 4: project terms stay only where the reader needs them.** On
4 December 2026 the owner chose "Wider test (Recommended)". The question put
three options: the wider test, the test of the issue's words (a decision
alone keeps a term), and no change.

- `references/words.md` gains the proposed paragraph under `domain-terms`,
  and the row of the rule changes as proposed.
- The conditions for a project verb in `domain-verbs` gain the fourth
  condition: the test of need.
- The test applies to text for the human. Text for a model, and a document
  that declares another reader, keep the rule of today.
- The question named the costs. "Needed to follow" is softer than "needed to
  decide", so more terms can stay. Each kept term needs an everyday example,
  so texts for the human grow.

**Question 5: four reader lines in the always-on instruction.** On
4 December 2026 the owner chose "As proposed (Recommended)". The question put
three options: the four lines as proposed, the same lines with the first for
the human alone, and no reader lines.

- `always-on/instruction.md` gains the block "Reader rules:" in the proposed
  text, before the core rules.
- The first line keeps no condition. So "Do not reason with identifiers" also
  reaches text for a model, which is wider than the rule of question 2. The
  question named that limit.
- The instruction then holds 2,390 characters. With the two later proposals
  for the instruction, it holds 2,474 of the 2,500 that the spec allows.
- The spec of the skill lists the instruction line by line, so the session
  asked for a sentence that restates the choice. The dialog returned none,
  so the session asked again in plain text.
- The owner's restatement, in the owner's words:

  > I expect more readable and understandable communication of all forms with the LLM

**A correction of questions 2 and 5: the instruction states facts.** On
4 December 2026 the owner chose "Facts, same meaning (Recommended)". The
other option kept the approved commands and dropped the spec's rule.

- The session found the conflict after question 5. The spec of the skill
  says that the instruction states facts about the session, not commands.
  Claude Code's documentation gives the reason: text framed as an
  out-of-band command can trigger its defences against prompt injection.
  The proposals, their review and questions 2 and 5 missed the conflict.
- The block of reader lines takes this text, in place of the approved
  commands:

  ```text
  Reader rules:

  - A text is for its named reader and never reasons with identifiers.
  - A text starts from what the reader knows and what changes for them.
  - A mechanism gets a concrete, physical description before its name.
  - Before a decision request, the model checks that the reader can say what each option changes.
  ```

- The line of the instruction for `coded-reference` reads: "in text for the
  human, a thing is stated plainly before its identifier."
- With every later proposal for the instruction, it holds 2,495 of its 2,500
  characters.
- The two old commands inside the rule lines stay. They are "write whole
  sentences" in `full-words` and "Name the actor" in `passive-voice`. A later
  cleanup can recast them.
- The words differ from the approved proposals. So the cleanup protocol
  decides whether they need a second review.

**Question 6: when the model runs the checker itself.** On 4 December 2026
the owner chose "Session test (Recommended)". The question put three options:
the session test, a test for each write, and no change.

- The last paragraph of `always-on/instruction.md` takes the proposed text:
  "The model checks each prose document after each write. If the gate, the
  hook that checks a write, sent no message in this session, the model runs
  the checker `scripts/ste-lint.py` itself."
- Item 6 of the spec's list of what the instruction carries changes to the
  same test. `SKILL.md` keeps its test.
- The question named the limit. The gate skips some files, such as a file in
  a temporary folder. After the first gate message, the model leaves those
  files unchecked too.

**The scope of the hook questions.** On 29 November the owner chose to take
on all of issue 8, in question 10 of `review-method-k29`. That decision
brought the two blocking checks, and it named the cost to the series of the
reply log. So the hook questions settle the form of each change. They do not
ask again whether the issue is in scope.

**Question 7: the reply log scores every text of a turn.** On 4 December
2026 the owner chose one record for each text. The question put three
options: one record for each text (the recommended option), one record for
each turn as proposed, and no change.

- After each turn, the reply hook scores each text that the model showed the
  human in that turn. Each text gets its own record.
- The record of the last text of each turn carries a mark. An analysis then
  follows the old series through the marked records alone.
- The version of the log rises. The position counts of the log then count
  texts, not turns.
- The hook form must give the hook those texts. The node `hook-checks`
  changes the form.
- The owner's restatement, in the owner's words: "the log will score
  everything I see".

**Question 8: what the question check counts.** On 4 December 2026 the owner
chose task names and option labels only. The question put three options:
task names and option labels only (the recommended option), every pattern
as proposed, and every pattern without the previews.

- Before a question dialog reaches the human, a hook reads the question, its
  header, each option's label and description, and each preview.
- One task handle or one option code in any part refuses the question, with
  the findings. The model then rewrites the question.
- A symbol and a code span do not count. So a preview can still show a
  configuration example, and a description can still point at a file.
- The question named the cost. A question that reasons with symbols passes
  the check.
- The owner's restatement, in the owner's words: "code previews still work".

**Question 9: what makes the stop send findings back.** On 4 December 2026
the owner chose repeated codes. The question put three options: repeated
codes (the recommended option), codes outside code font, and every pattern
as proposed.

- Task handles, option codes and symbols count. A code span counts from its
  second appearance in the turn.
- Three or more over all the texts of the turn block the stop. The reply
  hook then returns its findings, and the model sends a plain correction at
  once.
- The session added a cap, and the owner accepted it with the option. The
  stop blocks at most once in each turn, so a correction cannot loop on
  Codex.
- In the sample of 30 November, 37 of 103 turns would have blocked. The
  question named that cost: about one turn in three of the sample gets one
  more message.
- Each record of the log says whether a block came before it.
- The owner's restatement, in the owner's words: "a text that reasons with
  codes gets corrected".

**Question 10: a rule for positive instructions.** With the answer to
question 9, the owner raised a principle:

<!-- tc: off because the owner's words are quoted verbatim -->
> the eventual skill/instruction should be *positive* in nature i.e. tell the
> LLM what to do. Negative instructions i.e. *do not ...* have been shown to
> be ineffective. Does this strategy we are developing fall foul of that
> finding?
<!-- tc: on -->

The session found three places that fall foul. They are the first reader
line, the messages of the new checks, and about 79 lines of the writing
pack's skill files. One rule of the pack asks that each item of a list of
prohibitions start with "Do not". On 4 December 2026 the owner answered:

<!-- tc: off because the owner's words are quoted verbatim -->
> I will follow your recommendation. We should not be too budget driven -
> quality is paramount.
<!-- tc: on -->

- The writing skill gains a rule: in text for a model, an instruction says
  what to do. A prohibition that must stay comes after the positive action.
  Text for a person keeps the direct "Do not" before a danger.
- The first reader line takes the positive form: "A text is for its named
  reader and reasons in plain words."
- Each finding message of the new checks says what to write instead.
- The application recasts the instructions of the writing pack. The clarity
  reviewer checks the rule in every later cleanup. The checker cannot find
  the fault, so the reviewer judges it by reading.
- The session reads the owner's words on the budget as a direction. Quality
  decides, and the spec's budget of 2,500 characters yields where quality
  needs room. So the instruction also carries a line for the new rule. The
  owner can correct this reading.
- The owner gave no sentence that restates the choice.

**Question 11: a separate stage for communication.** The owner then asked
whether a separate process should transform the model's output for its
purpose, and added:

<!-- tc: off because the owner's words are quoted verbatim -->
> Maybe our thinking has been misdirected by the ability of an LLM to
> communicate directly, such that we haven't view that output is merely the
> first pass of an output *pipeline*.

> This means that we haven't been focussed or concious on the nature of
> communication *separately* from the fact than an LLM i/o is natural
> language
<!-- tc: on -->

The session put three options. The recommended option was research and
design in this grove, before the node `hook-checks`. The others were a new
issue for a later workstream, and a stop of the sitting. On 4 December 2026
the owner chose the research, and wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> I would like to reserch this. I have been thinking that we should run two
> sessions - one doing the *actual* work, and a second one observing with the
> goal of *knowing* enough to rewrite the output of the first model to better
> communicate i.e. a "communication enhancer*. That enhancer might construct
> a more abstract semantic model of what the first outputs into order to
> produce better prose, better sequenced explanations, tutorials etc. This
> ties in with some of the other live workstreams we have.
<!-- tc: on -->

Soon after, before the session grew the tree, the owner moved the work to a
separate grove:

<!-- tc: off because the owner's words are quoted verbatim -->
> Maybe this research and further work on good prose should be a separate
> grove however - I'm keen to get this grove delivered first.
<!-- tc: on -->

- The research, and further work on good prose, go to a separate grove. This
  grove is delivered first, and it gains no step for the research.
- The node `hook-checks` builds the checks as this sitting decides. A later
  stage of communication can use them as gates on its output.
- The decisions of this sitting keep their value. The approved reader rules
  would become the brief of such a stage.
- When the sitting closes, the root brief's "Out of scope" names the separate
  grove. The session also offers the owner an issue on Linkuistics/Ravel that
  records the idea. It opens the issue only with the owner's agreement.
- The session noted two starting points for that research. UniversalGrammar,
  in `universal-grammar/core/`, discovers and represents how authors explain
  technical subjects. The classic architecture of natural language generation
  plans the content first and words it last.

**Question 12: what moves to the new grove.** The session put the check on
diagram boxes as question 12. Instead of an answer, the owner asked how much
of the work to defer to the issue for the new grove. The session recommended
that the mechanisms move and the words stay. The other options moved only the
undecided hook items, or nothing. On 4 December 2026 the owner wrote: "I
accept your recommendation."

Later, when the session checked the shared understanding, the owner revised
the decision. The session had changed no tree file in between.

<!-- tc: off because the owner's words are quoted verbatim -->
> I would prefer to do the work that was the raison d`etre of this grove, and
> only defer the research and possible new approach.
<!-- tc: on -->

- Only the research and the possible new approach move to the separate
  grove. That approach is the separate stage of communication that question
  11 describes.
- The node `hook-checks` stays in this grove. It builds the decisions of
  questions 7 to 9, and the messages of its checks say what to write
  instead, by question 10.
- The check on diagram boxes and the record on gates stay in this sitting,
  and the session puts them to the owner again.
- The rehearsal before a question stays with the requirements sitting.
- The grove's acceptance for the hooks does not change. The root brief's
  "Out of scope" names the separate grove for the research.

**Question 12, again: the check on diagram boxes.** On 4 December 2026 the
owner chose task names and option labels, the recommended option. The
question put three options: task names and option labels, every pattern,
and no diagram check.

- The document gate also reads the labels in the boxes and on the arrows of
  a D2 or Mermaid source.
- It reports each task handle and option code there to the model, whatever
  the level of `coded-reference`. The model then rewrites the label.
- A symbol and a code span do not count, as in the question check.
- The gate uses its quiet channel, so the series of the reply log holds.
- The owner's restatement, in the owner's words: "diagrams I read stay
  plain".

**Question 27: the record on gates.** On 4 December 2026 the owner answered
"yes it should say this" to the proposal, adjusted to the hook decisions.
The record `documents-are-gated-replies-are-measured` changes as follows.
The node `hook-checks` writes the change.

- The title becomes "Documents and questions are gated, and replies are
  measured and sent back". The file name follows the title, and the node
  updates every citation, as `ADR-FORMAT.md` directs.
- The record states four hook decisions. They are the question check of
  question 8 and the record for each text of question 7. They are also the
  blocked stop of question 9 with its cap, and the check on diagram labels
  of question 12.
- The record states the new series. The version of the log rises. The
  marked records keep the old shape, and each record says whether a block
  came before it. The blocked stop acts on the writing itself, so the series
  before and after the change do not measure the same thing.
- "Gate replies too" moves from rejected to accepted. Its reason: issue 8
  showed that a scored problem must reach the model during the session. The
  stop blocks at most once in each turn, and it acts on coded references
  alone, not on the passive-voice check.
- This is an agreement point. The owner gave no new sentence, and the
  owner's restatements of questions 7, 8, 9 and 12 cover each part of the
  record.

**The shared understanding, and the hand-off.** The session summarised the
decisions and its plan for the close. The owner corrected the deferral, as
question 12 records. After questions 12 and 27, the owner answered "yes" to
the plan for the close and to the draft of the issue.

- The session opened Linkuistics/Ravel#27, "Research a communication
  enhancer: a second session that rewrites model output for its reader". It
  holds the research and the possible new approach of question 11. The
  repository is public, so the issue is public.
- The root brief's "Out of scope" names the issue.
- The cleanup protocol in the brief of `corpus-review-k10` takes the owner's
  direction on upstream content from question 13.

**Question 13: upstream prose converts.** On 4 December 2026 the owner chose
the item by purpose. The question put three options: an item by purpose, no
item as proposed, and an item by folder. The item by purpose was the
recommended option, and the session's refinement of the proposal. The owner
wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> Item by purpose: tool copies stay as installed - let's vendor the upstream
> content completely, and incorporate it organically into our own skills. We
> don't need to maintain the package identity or granularity.
<!-- tc: on -->

- In "Existing documents" of `SKILL.md`, the item "Vendored or upstream
  text." leaves the list of texts that never convert.
- The list gains this item: "Copies that a tool installs and replaces, such
  as the packages in `node_modules`."
- The proposed paragraph follows the list. Adapted upstream prose converts,
  it keeps its licence notice, and its provenance comment says "adapted" and
  names the upstream commit.
- The spec's statement that the skipped classes never convert changes to
  match. So does the comment of `never_gated` in `scripts/tc_hook.py`. The
  gate keeps its skip set.
- The owner's restatement: "tool copies stay as installed".
- The owner's direction reaches further. Upstream content becomes our own
  text, merged into our skills where it fits. A skill need not keep an
  upstream file, its name or its boundaries.
- The licences still bind. Each licence requires its notice or an
  attribution, so the licence files and the provenance comments stay when
  the content merges.
- When the sitting closes, the cleanup protocol in the brief of
  `corpus-review-k10` gains the direction. The later cleanups then merge
  upstream content into our skills.

**Question 14: the report after a step.** On 4 December 2026 the owner chose
"Wider scope (Recommended)". The question put three options: the wider scope
as proposed, the narrow scope, and no change.

- In `references/safety.md`, the paragraph "After the step" takes the
  proposed text.
- A step that cannot be undone, and a step that deletes, overwrites, migrates
  or publishes, get a report of four facts. The fourth fact says how to undo
  the change, when it can be undone.

**Question 15: when a step can have a second sentence.** On 4 December 2026
the owner chose "Drop it (Recommended)". The question put three options:
drop the condition, keep the condition with a meaning from the owner, and no
change.

- In `references/procedures.md`, section `one-action-per-step`, the
  condition "when the result of the action follows at once" goes. The
  proposed text replaces the two sentences.
- `references/sentences.md` already agrees, so it does not change.

**Question 16, first part: what the first check covers.** On 4 December 2026
the owner chose "Checker alone (Recommended)". The question put three
options: the checker alone, the checker and a read, and no change.

- In "Existing documents" of `SKILL.md`, step 1 gains the sentence: "This
  check covers only the rules that the checker tests."

**Question 16, second part: when a session without commits stops.** On
4 December 2026 the owner chose "Only after a conversion (Recommended)". The
question put three options: a stop only after a conversion, a stop before
every edit, and no change.

- The last paragraph of "Existing documents" says that such a session stops
  when it converts a document in step 2 or step 3. A clean document gets its
  edit at once.

**Question 16, third part: what "allow it" lets the model do.** On
4 December 2026 the owner chose "Model may commit it (Recommended)". The
question put three options: the model may commit the conversion, an edit on
top of the uncommitted conversion, and no change.

- The last paragraph of "Existing documents" takes the proposed text. The
  model asks the human to land the conversion as its own change, or to let
  the model land it. The edit follows after the conversion lands.

**Question 17: the condition of a departure in the instruction.** On
4 December 2026 the owner chose "Add the condition (Recommended)". The
question put two options: add the condition, and no change.

- `always-on/instruction.md` takes the proposed text:

  ```text
  When no wording keeps both a rule and the meaning, a departure carries `<!-- tc: depart RULE because REASON -->`.
  ```

**Question 18: what a stop means in the editorial stages.** On 4 December
2026 the owner chose "Ask and wait (Recommended)". The question put three
options: ask and wait in the same session, end the session without
completion, and no change.

- `grove-draft` gains the proposed text after "Do not draft from the sources
  alone." The stage asks the human for the structure brief, and it names the
  missing items.
- `editorial-family` gains the proposed text after "Stop and say so." The
  stage asks the human how to continue, and it names the stage and the
  document.
- Each stop points to the handoff of the spine's execute procedure for a
  question to a human. The leaf stays live, and the session waits for the
  answer in the same session.
- Under the rule of question 10, "Do not cut the third leaf." moves after the
  request to the human.
- The question named the cost. The unattended pipeline waits until a human
  answers.

**Question 19: how a stage gets an independent review.** On 4 December 2026
the owner chose "Ask a human (Recommended)". The question put three options
for a doubt in the stage's own class: ask a human, hand the doubt to
`proof`, and leave the gap.

- In `editorial-family`, the section takes the proposed heading "Review of a
  stage" and the three proposed paragraphs. The section follows the current
  spine, and it says that `proof` corrects every class.
- The list of means gains the fourth item for asking a human: "A question to
  a human, when the doubt is in your own class. Ask as the execute procedure
  directs for a question to a human."
- Housekeeping that the owner did not object to: the row
  `stage-review-allowance-is-the-producers` of `rules.tsv` keeps its pinned
  phrase. Its identifier takes a name that matches the new heading.
- Whether the family needs a review kind stays a separate question, which
  this sitting does not answer.

**Question 20: the owner's reaction before a migration of figures.** On
4 December 2026 the owner chose "Ask and wait (Recommended)". The question
put two options: ask and wait, and no change.

- In `grove-art`, the sentence "Get the owner's reaction before you choose a
  migration of the whole document." gives way to the proposed text. The
  stage asks through the handoff of a stop, with the trial, its evaluation
  and a recommendation. The existing figures stay until the owner answers.

**Question 21: whether the stage that finds a defect runs again.** On
4 December 2026 the owner chose "Yes, unless unreachable (Recommended)". The
question put three options: the finder runs again unless the correction
cannot reach its charter, the finder always runs again, and no change.

- In `editorial-family`, section "Send work back with new leaves, in one
  ordered run", the list gains the proposed third item. The run contains a
  new leaf of the finding stage, and the rule for omission applies to it
  too.

**Question 22: plain descriptions for the four stage skills.** On
4 December 2026 the owner chose "Plain descriptions (Recommended)". The
question put two options: the plain descriptions, and no change.

- The front matter of `grove-draft`, `grove-copy-edit`, `grove-art` and
  `grove-proof` takes the four proposed descriptions.
- The description of `grove-draft` is part of the screened text, so the
  change reaches the regression screen.

**Question 23: a split description for the walkthrough skill.** On
4 December 2026 the owner chose "Split it (Recommended)". The question put
two options: the split, and no change.

- The front matter of `writing-code-walkthroughs` takes the proposed
  description, with the added words "It applies".

**Question 24: one name for a reference that a later slice resolves.** On
4 December 2026 the owner chose "planned" only, the recommended option. The
question put three options: "planned" only, both names with a definition,
and no change.

- In `writing-code-walkthroughs`, "planned reference" replaces each
  "deferred reference". The step reads: "Compare every byte outside a
  planned reference against the authoritative source."

**Question 25: where "If so, continue" leads.** On 4 December 2026 the owner
chose "Name the next test (Recommended)". The question put two options: name
the next test, and no change.

- In `writing-code-walkthroughs`, the interaction test reads: "If so,
  continue to the next test."

**Question 26: the steps after a slice in a walkthrough without
fragments.** On 4 December 2026 the owner chose "Skip those steps
(Recommended)". The question put two options: skip those steps, and no
change.

- In `writing-code-walkthroughs`, section "Leave every increment coherent",
  the proposed paragraph follows the five steps. A walkthrough without
  fragments skips steps 1 to 3 and the fragment ledger. It keeps step 4, and
  the claim ledger when it has one.
