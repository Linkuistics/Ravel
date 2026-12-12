# grove-requirements: intended semantics

This record states what the skill `grove-requirements` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `requirements` kind. A review compares each cleanup of the
skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The skill has three files. `SKILL.md` is the kind's procedure, and it applies
to every `requirements` session. `interview.md` holds the full interview, and
`reader-test.md` holds the procedure of a reader checkpoint. The session reads
each of the two other files only on its condition. This record covers all
three files.

The record states the rules of the text after the application
`requirements-changes-k85` and its integration `requirements-changes-k143`.
That text starts from the original, the snapshot
that the section "Sources" names. The cleanup of `requirements-skills-k83`
changed names but no rule. The owner then decided the cleanup's proposals in
the sitting `requirements-decisions-k84`, and the application applied the
approved ones. The section "Changes that the owner approved" lists them. The
section "Names that changed" gives the original name of each name that the
cleanup or the application changed.

## Sources

- **The original text.** The snapshot commit `b0db3827` on `main` holds it,
  under `packs/requirements/plugins/requirements/skills/grove-requirements/`:
  `SKILL.md`, `grilling.md` and `reader-test.md`. That commit holds the trunk
  of the RequirementsSkills repository at commit `efaeeef9`, unchanged. The
  application renamed `grilling.md` to `interview.md`.
- **Grove.** The skill came from
  `plugins/grove/skills/grove-requirements/` in Grove commit
  `6cdab3a9883342e68fe51b3913d8c72ddb26e3bf`. The pack's `README.md` names
  that commit. `reader-test.md` holds rules that Grove moved there from its
  common skill, the `grove` skill.
- **Upstream.** Two files adapt prose of mattpocock/skills at commit
  `d574778f94cf620fcc8ce741584093bc650a61d3`, under the MIT licence:
  - `SKILL.md` adapts the early exit for "no fog" of
    `skills/engineering/wayfinder/SKILL.md`, step 2 of "Chart the map". It is
    the section "Whether the work needs a task tree".
  - `interview.md` adapts and fuses `skills/productivity/grilling/SKILL.md`
    and `skills/engineering/domain-modeling/SKILL.md`.

  `LICENSES/mattpocock-skills.LICENSE` in the skill's directory holds the
  licence text. Each file keeps its provenance comment, and each comment says
  "adapted".
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the files, and it changed no byte. Then `requirements-skills-k83`
  converted each file by the writing rules, in its own commit, and cleaned it
  up.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`, and then the general skill `drawing-figures`. Its figure
  rules bind each view that the session draws in its exchange with the human.
  `documents-and-figures-k186` added that load. It loads the three general
  skills of the process folder: `writing-specs` before it sketches the seams,
  and `maintaining-the-glossary` and `recording-decisions` from `interview.md`.
  `process-skills-k187` added those loads, because the three format files
  that the skill named left the `grove` skill. Through the document contract,
  it also cites
  `document-contract-format.md` of the general skill `writing-documents`. `reader-test.md` cites the rules of a
  correction run, which the `coordinating-editorial-stages` skill of the writing folder
  states.

## Changes that the owner approved

The owner approved seven changes of rules and one new description on
5 December 2026. The running log of `requirements-decisions-k84` holds each
decision in the owner's words.

1. Below the threshold, the session puts each open question to the human and
   records the human's decisions. The original said only "record the
   decisions and proceed".
2. The session rehearses each question that asks the human for a decision,
   with a fresh subagent. This step is new, and it comes from
   Linkuistics/Ravel#8.
3. After two failed rehearsals of one question, the session asks the human
   and says which part the rehearsals misread.
4. The threshold counts one group of linked questions. Two separate pairs do
   not meet it.
5. Every `requirements` session makes the seam check, whether or not the full
   interview runs.
6. The early exit for work whose shape is already clear applies only to the
   first leaf of a new grove. The section also says how that session ends.
7. In the interview, the running log takes each decision as it settles. A
   spec, a decision record, a brief and new leaves wait for the shared
   understanding.

The owner also gave a general rule on 5 December 2026. A text replaces an
unclear term with a more explicit word, and it does not add a definition.
Lesson L132 of `launcher/docs/documentation-lessons.md` holds it. So the
application replaced the coined terms of the skill with explicit words. The
section "Names that changed" lists them.

## Names that changed

The cleanup added explanations of Grove's terms, and it changed some names.
The application replaced the coined terms with explicit words. Each pair
names the same thing. The integration `requirements-skills-k140` checked each
pair of the cleanup against the snapshot. The last row of the cleanup also
changes the owner that the text names for the rule. The paragraph after the
table explains it.

| Original name | Name now | Where | Changed by |
|---|---|---|---|
| "Whether the journey needs a map" | "Whether the work needs a task tree" | Heading of `SKILL.md` | Cleanup |
| "The threshold for a full grilling" | "When to run the full interview" | Heading of `SKILL.md` | Cleanup, then application |
| "The fresh grove's bootstrap leaf" | "The first leaf of a new grove" | Heading of `SKILL.md` | Cleanup, then application |
| "a brief chain and a relaunch cycle" | "a chain of briefs or a fresh session for each leaf" | `SKILL.md`, the early exit | Cleanup |
| "the increment covers code that will be tested" | "the work that this session specifies covers code that tests will exercise" | `SKILL.md`, the seam check | Cleanup |
| "cut" and "minted", for the creation of a leaf | "created" | `SKILL.md` and `reader-test.md` | Cleanup |
| "grow the tree" | "add leaves to the task tree" | `interview.md`, the interview | Cleanup |
| "the user" | "the human" | `interview.md`, the scenarios | Cleanup |
| "Confirm that figures load" | "Check that figures load" | `reader-test.md`, before the read | Cleanup |
| "the bounded correction rule", stated by "the document's editorial stages" | "the rules of a correction run", stated by the `coordinating-editorial-stages` skill | `reader-test.md`, after the read | Cleanup |
| `grilling.md` | `interview.md` | The file of the full interview | Application |
| "Grilling — the `requirements`-task interrogation procedure" | "The full interview of a `requirements` session" | Heading of `interview.md` | Application |
| "a full grilling", "the full one-question-at-a-time procedure" and "a full interview" | "the full interview" | `SKILL.md` and `interview.md` | Application |
| "a grilling question" | "an interview question" | `SKILL.md`, the pre-decided questions | Application |
| "a grilling move" | "one of the interview's questions" | `SKILL.md`, the seam check | Application |
| "fog" and "session-to-session fog" | "uncertainty about the shape of the work" | `SKILL.md`, the early exit | Application |
| "no real fog" | "the shape of the work is already clear" | `SKILL.md`, the early exit | Application |
| "fits one sitting" | "fits one session" | `SKILL.md`, the early exit | Application |
| "(HITL)" | "runs with a human: a person answers the session's questions while it runs" | `SKILL.md`, the opening | Application |
| "the shared spine" | "the common skill" | `SKILL.md`, the opening | Application |
| "bootstrap session" | "the session of the first leaf" | `SKILL.md`, the first leaf | Application |
| "fresh grove" and "brand-new grove" | "new grove" | `SKILL.md` | Application |
| "launches a session" | "starts a session" | `SKILL.md`, the first leaf | Application |
| "a quoted passage does not establish a route" | "A passage that the reader quotes does not show the path that they took through the document" | `reader-test.md`, the record | Integration of the application |

No skill states a rule by the name "bounded correction rule" now. The
`coordinating-editorial-stages` skill states the rules of a correction run, which the
editorial stages load. The review `requirements-skills-k139` found that the
new name grants no new correction allowance.

The integration `requirements-skills-k140` changed one more phrase. The
opening of the interview file said "Above it", which can leave out exactly
three questions. It now says "When the leaf meets the threshold", which
includes three, as the rule of `SKILL.md` does.

The integration `requirements-changes-k143` changed the last row of the
table. The review `requirements-changes-k142` found that "route" had no plain
meaning there. In the evidence, row X-29 of
`looper/docs/research/documentation-evidence.md`, the route is the path that
the reader took through the document. The new words state that path. The rule
still limits what a quotation shows, and it grants no new evidence.

The application changed no name that Grove's core uses, such as "leaf",
"node", "kind", "driver" and "grove". "Reader checkpoint" names a part of
Grove's document contract, so the body keeps it. The identifier
`fresh-grove-start-contract` is Grove's name, and it stays.

## Purpose and when the skill applies

The skill makes a `requirements` session establish *what* should be built, in
the human's own words. That aim is unconditional. The session runs with a
human, because a person answers its questions while it runs.

<!-- tc: depart synonym-rotation because "launch prompt" is the fixed name of the prompt that the driver writes, not a verb for starting -->
A session applies the skill when the launch prompt names it, or when it runs
a `requirements` session in a Grove working tree. The session loads the
`grove` skill first. It uses the bare name `grove`, or the namespace under
which the skill is actually installed, and it assumes no namespace. When it
cannot find or read the `grove` skill, it follows the launch prompt's rule
for a missing kind skill.

The description in the front matter says four things. The session works with
a human to establish what should be built, in the human's own words. It
interviews the human one question at a time when the answers to three or more
open questions are linked in one group. When its task asks for it, it tests a
finished document with the document's intended reader. The last sentence
says when to use the skill.

## What the skill makes the agent do

### Decide whether the work needs a task tree

These rules bind only in the first leaf of a new grove. In a later leaf, the
tree already exists, and the section does not apply.

- The session judges whether the shape of the work is already clear. It is
  clear when the path to done is already clear and when the whole work fits
  one session.
- When the shape is clear, the session says so and does the work directly.
  It then does not wrap the work in a tree, a chain of briefs and a fresh
  session for each leaf.
- The bare `grove` command scaffolds a tree and a first leaf in any working
  tree without one. That fact is not a reason to keep the tree. The reason is
  uncertainty about the shape of the work from session to session. That is
  work whose shape the session cannot see past the next session or two.
- When the session finishes the work, it retires its leaf. The driver then
  starts the session that finishes the grove, because no live leaf remains.

### Decide whether to run the full interview

- The full interview is the procedure of `interview.md`, one question at a
  time. It runs only when three or more of the leaf's open questions have
  interdependent answers.
- Two answers are interdependent when the answer to one changes the answer to
  the other. The three or more questions form one group that such answers
  link together. A chain counts as one group: when A links to B, and B links
  to C, the three form one group. Two separate pairs do not meet the
  threshold.
- Below that threshold, the session puts each open question to the human
  without the full procedure. It records the human's decisions and proceeds.
- A question whose answer is already decided is not an interview question.
  When the session already knows the answer and only wants it executed, it
  records the answer and continues. It does not ask the human again.
- When all the brief's questions are already decided, the session says so.
  The work behind them is an `impl` leaf.

### Ask one question at a time

- When the threshold is met, `interview.md` is the procedure.
- The session never puts two questions in one prompt, even closely related
  ones, because the answers conflate.
- Where two questions truly depend on each other, the session asks the
  foundational one first and waits for the answer. It then carries that
  answer into the derived question.

### Rehearse each question before the human sees it

These rules bind every question that asks the human for a decision, also
below the threshold.

- The session gives a fresh subagent only the question and its options. The
  subagent states the decision and the consequences of each option in its own
  words.
- The session compares that statement with what it means the question to ask.
  The rehearsal fails when the statement misses the decision, or misses or
  changes a consequence of an option.
- After the first failed rehearsal, the session rewrites the question and
  rehearses the new text with another fresh subagent.
- The session asks the human after a rehearsal passes, or after the second
  failed rehearsal of one question. After the second failure, it does not
  rewrite the question again. It asks the text that the second rehearsal
  tested, and it tells the human which part the rehearsals misread.
- When the harness cannot start a subagent, the session asks the question and
  tells the human that it had no rehearsal.

### Run the interview (`interview.md`)

These rules bind only when the threshold is met.

- The session interviews the human about every aspect of the plan, until they
  reach a shared understanding. "Relentlessly" in the text sets the
  persistence.
- It walks each branch of the design tree, and it resolves the dependencies
  between decisions one by one.
- It gives its recommended answer with each question.
- It asks one question at a time, and it waits for the human's feedback on
  each before it continues.
- It looks up a fact in the codebase instead of asking. It puts each decision
  to the human and waits for the answer.
- It records each decision in the task file's running log as the decision
  settles, as Grove's common skill directs.
- It waits until the human says that they share an understanding. Only then
  does it write decisions into a spec, a decision record or a brief, and add
  leaves to the task tree.
- When the discussion turns to domain relationships, it stress-tests them
  with specific scenarios. It invents scenarios that probe edge cases, and it
  makes the human state the boundaries between concepts precisely.
- What the interview writes follows the skill that owns each artifact. The
  session loads that skill before it writes the artifact.
  `maintaining-the-glossary` owns terms and the glossary. `recording-decisions`
  owns a decision record and its place. `writing-specs` says where the
  agreement on seams is recorded.

### Agree the test seams with the human

- When the work covers code that tests will exercise, the session sketches
  the seams through which the tests will go.
- It puts them to the human before the design is committed, for example:
  "these are the seams — do they match what you expected?"
- The check is one of the interview's questions, but it does not wait for the
  threshold. Every `requirements` session whose work covers code that tests
  will exercise makes it.
- Before it sketches the seams, the session loads `writing-specs`. That
  skill's `spec-format.md` holds the rules for choosing seams, and it says
  where the session records the agreement.

### Run a reader checkpoint (`reader-test.md`)

A document contract declares a reader checkpoint. The session that created the
document's leaf placed the checkpoint's `requirements` leaf after the
document's `proof`. Only in such a leaf does the session read `reader-test.md`,
and then it is the procedure.

- The checkpoint runs outside the editorial stages. The intended reader, or a
  labelled stand-in, reads the document. The session runs the read and
  records what it shows.
- Before the read, the session states the audience, the reader tasks (find,
  understand, use), the entry surfaces and the viewing environment. It takes
  each value from the contract's part for reader checkpoints. It checks that
  figures load in that environment, and it gives the reader the steps that
  make them load.
- An early failure of comprehension stops the read. The session records the
  reader's words and how far the reader got.
- The session observes find, understand and use through tasks, a paraphrase
  of key terms or plus–minus marking. Liking is not the outcome. The counts of
  a guideline are not thresholds.
- The record holds the exact locations and entry surfaces that the reader
  reports. Coverage that the reader did not report stays unknown. A passage
  that the reader quotes does not show the path that the reader took through
  the document. Row X-29 of `looper/docs/research/documentation-evidence.md`
  records this basis.
- The record keeps four classes of evidence apart: results of a model proxy,
  mechanical checks, human acceptance and task performance. The session labels
  the proxy. It counts probes that share one model context as one reader.
- The session does not infer which stage caused a verdict. Agreement between
  independent readers is the signal of validity. The agreement is on a
  specific criticism of the document, and it shows that the criticism is
  valid. It does not show that the document works for its intended reader.
  Row PR-12 of `looper/docs/research/documentation-evidence.md` records this
  basis. Rows PR-15 and PR-28 keep a model proxy apart from human
  comprehension and acceptance.
- After the read, the session routes each correction to the owner of its
  class, with the reader's words attached. The rules of a correction run
  govern the route. The session schedules the next read before dependent
  document work, at the repaired entry.
- Acceptance with a bounded correction can coexist with later ambitions. The
  session records those ambitions as later work, not as instructions to
  rewrite now.

### Run the first leaf of a new grove

- The first leaf of a new grove is a `requirements` leaf. The driver created
  it before any agent existed, and its only input is the human's own words.
- For a small workstream, the session of the first leaf may resolve
  requirements, design and planning in that one leaf. It may also create the
  later leaves itself.
- For a larger workstream, the session of the first leaf records what it
  settled. It adds a `planning` leaf, which a fresh session decomposes.
- The skill cites Grove's rule `fresh-grove-start-contract` for a new grove.

## What the skill forbids

- Two questions in one prompt.
- A full interview over questions whose answers are already decided.
- A full interview below the threshold.
- A decision below the threshold that the session makes in the human's place.
- A question to the human that asks for a decision and had no rehearsal,
  unless the harness cannot start a subagent.
- A third version of a question after two failed rehearsals.
- In the interview: a question about a fact that the codebase can answer.
- In the interview: a decision that the session makes in the human's place.
- In the interview: decisions in a spec, a decision record or a brief, or new
  leaves, before the human says that they share an understanding.
- A read of `reader-test.md` in a leaf without a reader checkpoint.
- In a reader checkpoint: a repair of the document in the checkpoint's leaf.
- In a reader checkpoint: an inference about which stage caused a verdict.
- In a reader checkpoint: a guideline's counts used as thresholds.

## What the skill leaves the agent free to do

- In the first leaf of a new grove, to judge whether the shape of the work is
  already clear.
- To judge which open questions have interdependent answers.
- To judge whether a rehearsal's statement misses or changes a consequence.
- To choose how to rewrite a question after its first failed rehearsal.
- To choose the scenarios that probe a domain relationship.
- In a small new workstream, to resolve requirements, design and planning in
  one leaf, or to add a `planning` leaf.
- In a reader checkpoint, to observe through tasks, paraphrase or plus–minus
  marking.

## Reasons that the skill gives

- An interrogation over settled ground costs the human's attention and
  returns nothing.
- Two questions in one prompt conflate the answers. A derived question is
  only meaningful after the foundation is settled.
- In the interview, several questions at once bewilder the human.
- `interview.md` fuses two upstream skills. Grove has no invocation from one
  skill to another, so a split would be cosmetic. The provenance comment of
  the file gives this reason.

The skill states no reason for the rehearsal, the limit of two or the seam
check in every session. `proposals.md` and the sitting's running log hold
those reasons.

## Open points

None. The sitting `requirements-decisions-k84` decided each open point of the
cleanup.

The first leaf of a new grove now bounds the early exit. The human
decides the open questions below the threshold. The seam check runs in every
session. The running log takes each decision as it settles. The threshold
counts one linked group. The rehearsal before a question is a step of the
skill.

## Pinned wording

The folder's conformance manifest, `plugins/requirements/conformance/rules.tsv`,
pins a phrase of one rule of `interview.md` and of seven rules of
`reader-test.md`. It pins no phrase of `SKILL.md`. The application kept each
pinned phrase word for word. It renamed four rules and gave the rehearsal a
new row, and it changed no pinned phrase.
