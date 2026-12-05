# requirements-decisions-k84

## Goal

Put every proposal of the requirements folder to the owner in one sitting. Follow
the cleanup protocol in the corpus-review brief.

## Context

- `skills/requirements/docs/semantics/proposals.md`, with each proposal that the
  cleanups and their reviews listed.
- The reports of the folder's reviews and integrations.

## Done when

- The owner decided each proposal: approved, changed or rejected.
- The running log records each decision in the owner's words, beside the
  proposal.
- The owner decided the rehearsal before a question.

## Notes

- Group the proposals by skill. For each one, give the original text, the
  proposed text, the reason and the axis, as the cleanup wrote them.
- Ask about one decision at a time where decisions depend on each other.

## Decisions (running log)

**The full interview applies.** This is the session's judgement, not the
owner's decision. Three proposals form one linked group. The answer on who
settles open questions below the threshold changes what the count of the
threshold decides. The decision on the count then sets the wording of the
plain description. So the group meets the threshold under either reading of
the count.

The answer below the threshold also sets how many questions reach the owner,
and so how many get a rehearsal. The session asks one question at a time, and
each foundation comes first.

**The order of the questions.** This is the session's judgement. The question
on who settles open questions below the threshold comes first. The rehearsal
from Linkuistics/Ravel#8 follows, in two questions: which questions get a
rehearsal, and then the limit on rehearsals. The count of the threshold, the
seam check, the early exit for "no fog" and the meaning of "commit decisions"
come next. The plain description comes last, because its wording follows the
count.

**The writes wait for the shared understanding.** This is the session's
judgement. The running log records each decision as it settles, as Grove's
spine directs. The session changes no other file, and it makes no commit,
until the owner agrees that both share an understanding. That satisfies both
readings of the proposal on "commit decisions". The writing sitting worked
the same way.

**A rehearsal of the rehearsal question.** This is the session's choice, not
a rule. A fresh subagent rehearsed the question on the rehearsal before the
owner saw it, as the proposal describes. Its result is evidence for the
owner's decision on that proposal.

**Question 1: the owner settles open questions below the threshold.** On
5 December 2026 the owner chose "Ask the human (Recommended)". The question
put two options: ask the human, and no change.

- `SKILL.md` takes the proposed text in the section "When to run a full
  grilling". Below the threshold, the session puts each open question to the
  human without the full procedure, and it records the human's decisions.
- The next paragraph, on pre-decided questions, stays as it is. The session
  does not ask such a question again.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Evidence for the question on the rehearsal.** This is the session's
measurement, not a decision. A fresh subagent rehearsed the question while
the owner answered question 1. It received the question, its options and the
skill-loading obligations of the session, and nothing else.

- The rehearsal passed. The subagent stated the decision and each
  consequence of each option, with no miss and no change.
- It added one inference that the text left implicit. Under the narrower
  option, a question without a rehearsal can still fail as in issue 8.
- It took about 4.9 minutes, 11 tool calls and about 93,000 tokens. The task
  needs no tool, so the start-up reading that Ravel requires of each
  subagent probably took most of that.
- The rehearsal overlapped the owner's answer to the question before it. A
  question that depends on the answer before it cannot overlap in this way.

**Question 2: every question gets a rehearsal.** On 5 December 2026 the owner
chose "Every question (Recommended)". The question put three options: every
question, only weighty decisions, and no rehearsal.

- `SKILL.md` gains the section "Rehearse each question before you ask it",
  after "When to run a full grilling". Its first two paragraphs take the
  proposed text.
- Each question that asks the human for a decision gets a rehearsal, also
  below the threshold.
- The third paragraph, the limit on rehearsals, waits for question 3.
- The application adds the rule's row to the folder's manifest, with the
  load `static({requirements})`.

**This sitting rehearses its own questions.** This is the session's
judgement. From question 3 on, each question gets a rehearsal before the
owner sees it. The writing sitting applied its decision on decision requests
in the same way. A rehearsal runs while the owner answers the question before
it, where the two questions do not depend on each other.

**Question 3: two rehearsals, then ask.** On 5 December 2026 the owner chose
"Two, then ask (Recommended)". The question put three options: two
rehearsals then ask, one more rewrite without a rehearsal, and no limit.

- The third paragraph of the new section takes the proposed text. After the
  second failed rehearsal, the session asks the text that the second
  rehearsal tested. It tells the human which part the rehearsals misread.
- A harness that cannot start a subagent asks the question. It tells the
  human that the question had no rehearsal.
- The question passed its rehearsal. The subagent noted that the option of
  one more rewrite did not tell the human which part was misread. That
  difference was intended.
- The rehearsal took about 6.5 minutes, 8 tool calls and about 99,000
  tokens.

**Question 4: one linked group meets the threshold.** On 5 December 2026 the
owner chose "One linked group (Recommended)". The question put three options:
one linked group, a count of every linked question, and no change.

- `SKILL.md` takes the proposed text in the section "When to run a full
  grilling". The three or more questions form one group that interdependent
  answers link together. Two separate pairs do not meet the threshold.
- The question passed its rehearsal. The subagent read a chain as one group:
  when A links to B, and B links to C, the three form one group. That is the
  intended meaning, and this sitting relies on it. The proposed words imply
  it, but they do not state it.
- The session proposes that the application states the chain. It puts that
  wording to the owner with the summary.
- The plain description words its phrase on linked questions by this
  decision.
- The rehearsal took about 7.4 minutes, 10 tool calls and about 111,000
  tokens.

**Question 5: every session makes the seam check.** On 5 December 2026 the
owner chose "Every session (Recommended)". The question put three options:
every session, the full interview only, and no change.

- `SKILL.md` takes the proposed text in the section "Agree the test seams
  while the human is here". The check does not wait for the threshold. Every
  `requirements` session whose work covers code that tests will exercise
  makes it.
- The rule's internal name, `agree-the-seams-during-grilling`, no longer
  fits. The application gives the row in `rules.tsv` a name that matches the
  section's heading. A search of the repository, with a control in
  `.grove/`, found the old name only in that row, in the record of the skill
  and in `proposals.md`.
- The question passed its rehearsal. The subagent added two consequences
  that follow from the text. Small sessions bring seam questions too. Under
  the narrow reading, a spec could follow with no seam check.
- The rehearsal took about 6.3 minutes, 10 tool calls and about 103,000
  tokens.

**Question 6: the early exit for "no fog" covers a new grove only.** On
5 December 2026 the owner chose "New grove only (Recommended)". The question
put three options: a new grove only, every session with one added sentence,
and no change.

- The section "Whether the work needs a task tree" takes the proposed text.
  A new first paragraph limits it to the bootstrap leaf of a fresh grove. A
  new last paragraph says that the session retires its leaf, and the driver
  then starts the finish of the grove.
- The middle two paragraphs stay as they are.
- The question passed its rehearsal. The subagent found a gap in the
  session's wording of the alternative: the first session of a new grove
  also runs in a leaf. The owner did not choose that alternative.
- The rehearsal took about 5.5 minutes, 10 tool calls and about 86,000
  tokens.

**The owner's direction on unclear terms.** At question 7, on "commit
decisions", the owner chose no option. The owner wrote a note instead:

<!-- tc: off because the owner's words are quoted verbatim -->
> Spine is not a common usage for most readers.
<!-- tc: on -->

The owner then added:

<!-- tc: off because the owner's words are quoted verbatim -->
> We should in general resolve ambiguous or unclear terms not by defining
> them, but by using more explicit and obvious terminology.
<!-- tc: on -->

- The session reads the direction as general. An unclear term gets a more
  explicit word. A definition is not the remedy.
- Today two texts point the other way. Lesson L05 of the lessons record says
  "Explain a term before each page needs it". The clarity reviewer's
  instructions give each needed term a plain explanation.
- The session puts question 7 again in explicit words. It also words the
  plain description in explicit words.
- The session asks how far the direction reaches in this grove, as a
  question of its own.
- At the close, the session records the direction as a lesson in
  `launcher/docs/documentation-lessons.md`, by the owner's standing wish.

**The owner's term for the spine.** The owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> I think 'common skills' is better than 'spine', if that is in fact what you
> meant
<!-- tc: on -->

- The session answered that the spine is one skill, `grove`. Every kind's
  skill loads it first. Grove's other core skills, such as `grove-planning`
  and `grove-finish`, each serve one kind. So the singular fits: "the common
  skill".
- Unless the owner objects, the application writes "the common skill" where
  the requirements texts say "spine". An approved text that names the
  `grove` skill in that role takes the same term.
- Grove's core still says "spine" until its own review. The session passes
  the owner's term to that review.

**Evidence for the question on the reach of the direction.** This is the
session's observation, not a decision. The first rehearsal of that question
failed. The subagent could not tell what happens to Grove's rule for
questions, because the question named it and the options did not. It also
could not decode five of the session's own words: "this folder", "the
application", "this sitting", "the cleanup protocol" and "the corpus".

The first rehearsal of the reworded description also failed. Its option
claimed to replace "leaf", which the present description does not use.

**The direction is a general rule.** Before the second rehearsal of that
question started, the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> The idea that better, more explicit terms are superior to defining new
> terms is a general rule. I know DDD focuses on term definitions, but for
> software engineers usings LLMs to build systems, we tend to work over a
> number of domains concurrently, and humans, unlike machines, are not good
> at remembering context apply defined terms. Better to not require new
> terms.
<!-- tc: on -->

- The session reads this as the answer to the question on the reach: the
  rule reaches everywhere. So the session does not put that question.
- The session's plan follows. The owner accepts or corrects it with the
  summary.
  - The task that applies this sitting's decisions also replaces the coined
    terms of the requirements skills with explicit words. The approved texts
    take explicit words too. A review then checks the new words, because the
    owner has not seen them.
  - The clarity reviewer's instructions and the writing rule on project
    terms change before the cleanup of the research skills reads them.
  - The rules that every later cleanup follows gain the rule. The cleanup of
    Grove's core skills applies it to Grove's rule for questions, to its
    glossary rules and to its coined names, such as "leaf" and "node". A new
    command name changes the product, so that cleanup puts each one to the
    owner.
  - The lessons record gains the rule and the owner's reason.
- The session reads the rule as a change of aim for Grove's glossary rules.
  A glossary records the explicit word for each thing, and a new term needs
  a reason. The cleanup of Grove's core takes that reading, unless the owner
  corrects it.

**Question 7: "commit decisions" means the documents.** On 5 December 2026
the owner chose "The documents (Recommended)". The session had put the
question again in explicit words. The first time, the owner chose no option
and wrote the note on "spine" above. The question put three options: the
documents, version control, and no change.

- `grilling.md` takes the proposed text in the section "The interview". The
  running log takes each decision as it settles. A spec, a decision record
  or a brief takes decisions only after the human agrees that both share an
  understanding. New leaves wait too.
- The proposed text names the `grove` skill in place of "Grove's spine". By
  the owner's term, the application writes "as Grove's common skill
  directs".
- The question passed its new rehearsal. It took about 6.8 minutes, 13 tool
  calls and about 113,000 tokens.

**Question 8: the plain description, in explicit words.** On 5 December 2026
the owner chose "Plain description (Recommended)". The question put two
options: the plain description, and no change.

- The front matter of `SKILL.md` takes this description. The session worded
  it by the owner's rule on explicit words:

  ```text
  The skill for a Grove `requirements` session. The session works with a
  human to establish what should be built, in the human's own words. It
  interviews the human one question at a time when the answers to three or
  more open questions are linked in one group. When its task asks for it, it
  tests a finished document with the document's intended reader. Use when
  the launch prompt names this skill, or when running a `requirements`
  session in a Grove working tree.
  ```

- The cleanup's version used "session kind", "leaf", "reader checkpoint" and
  "mandate". The approved text replaces them. Its interview sentence follows
  question 4.
- The first rehearsal of this version failed, because its option claimed to
  replace "leaf". The second rehearsal passed. They took about 4.5 and 4.7
  minutes.

**The summary for agreement, first attempt.** The session put the summary in
the preview of a dialog option. The first rehearsal of that dialog failed.
The subagent could not tell what "write the plan" covered, or what decision
8 changed. The second rehearsal passed, in about 6.4 minutes, 10 tool calls
and about 104,000 tokens. It noted that "the shared rules" could be read as
the rules for later cleanups.

The owner chose no option and wrote a note:

<!-- tc: off because the owner's words are quoted verbatim -->
> preview not shown
<!-- tc: on -->

So the session shows the summary as text in its message, in the tested
words, and it asks for a reply. A preview can fail to reach the human. At
the close, the session records that lesson too.

**The shared understanding, and the close.** On 5 December 2026 the owner
answered the summary:

<!-- tc: off because the owner's words are quoted verbatim -->
> yes, although I'm not happy with "commit decisions" - commit seems like an
> adjective, whereas I think you mean "committed decisions"?
<!-- tc: on -->

- The owner's "yes" approves the eight decisions, the three added points and
  the writes of the close.
- The session answered the point on "commit decisions". The old sentence
  used "commit" as a verb. Quoted alone, the two words read as if "commit"
  described the decisions. The meaning is committed decisions: decisions
  that become binding. The approved text of question 7 drops the word, and
  it names what waits.
- The session wrote the close:
  - The body of `requirements-changes-k85` gains the owner's rule, the chain
    sentence, "the common skill", the new name of the seam rule and a review
    at its end.
  - `leaf-insert` placed `explicit-terms-k141`, kind `impl`, before the node
    of the research review. It changes the clarity reviewer's instructions
    and the writing rule on project terms, and it cuts its own review.
  - The cleanup protocol in the brief of `corpus-review-k10` gains the rule.
    Its list of steps names the new task.
  - The brief of `looper-review-k71` gains notes on the rule, the owner's
    word for the spine, the glossary reading and new command names.
  - The lessons record gains L132 on explicit words, L133 on previews and
    L134 on quoted phrases.
- The new task meets the scope test of Grove's decomposition rules. It
  directly unblocks the corpus review's judgement of clarity for a person
  under the owner's rule. The obstacle is two shared texts that resolve an
  unclear term with an explanation. The handoff is those two texts in their
  new form, before the research cleanup reads them.
- The check of the tree against the root brief found no signal. The new task
  traces to the three axes of the corpus review and to the owner's rule.
