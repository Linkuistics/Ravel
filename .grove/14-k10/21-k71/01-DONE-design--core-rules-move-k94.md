# core-rules-move-k94

## Goal

Design the move of four rules out of Grove's core skills, as the owner
decided, and get the owner's agreement.

## Context

- The running log of `review-method-k29`, question 10, its follow-up and
  question 11.
- The four rules in the skill `grove`. They are the charter rule, the figure
  rule for diagrams in `FIGURE-FORMAT.md`, the exchange rules in
  `references/execute.md`, and the restatement rule at an agreement point.
- The four suggestions of Linkuistics/Ravel#8 for Grove: plain charters, plain
  diagrams, a checklist of the exchange rules, and the restatement asked with
  the choice.

## Done when

- The design names the Ravel skill that receives each rule, and how Grove's
  core points to it.
- It names the sitting that decides issue 8's four suggestions for the moved
  rules. That is the sitting of the receiving folder, or `looper-decisions`
  when that folder's sitting has already run.
- It names the conformance rows that move between folders.
- It states whether a receiving skill is one of the four screened skills.
  The screen has run by then. So a screened recipient costs a run of that
  skill's part of the screen, and the design states that cost.
- The owner agreed the design and restated it in their own words.
- When the design is load-bearing enough for an independent challenge, a
  `review-design` leaf is cut with `leaf-insert` on the next sibling entry.

## Notes

- The cleanups of the spine convert the rules before they move.
  `looper-changes` performs the move.
- A Grove workstream that is blocked rebases onto this change. The owner said
  so in `review-method-k29`.

## Decisions (running log)

**Finding: the charter rule has no text today.** This is the session's
finding, not a decision. No file of Grove's core skills says how a session
words the questions in the task file of a requirements session. The closest
rule is the general one in `references/decompose.md`: the creating session
writes the new task's body. A multiline search that allows code font found
the control line in `DOCUMENT-CONTRACT-FORMAT.md` and no such rule.

So the charter rule is new text that issue 8 proposes. The design gives it a
home, and the sitting decides whether to write it.

**Finding: the move reopens a rejected option of a decision record.** This
is the session's finding. Rule 2 of `corpus-rules-have-one-owner` keeps the
file of a family whose kinds ship in several folders in the common skill.
Its considered options rejected a home in one of those folders, because the
other folder's kinds would then depend on a sibling folder. Requirements and
design sessions share the exchange rules, and they ship in two folders.

So the move needs that record reworked in place. The record
`a-skill-states-what-binds-without-its-dependencies` and the pack contract's
family procedure change with it.

**Finding: the writing rules already hold the general order.** This is the
session's finding. The writing sitting added `references/decision-requests.md`
to `writing:technical-communication`. Its step 7 asks for the restatement in
the same message as the choice, under the same condition as Grove's rule.
Its steps 2 and 3 overlap two exchange rules.

**Finding: only one paragraph of the figure contract binds the exchange
alone.** This is the session's finding. The sketch paragraph of
`FIGURE-FORMAT.md` binds requirements and design sessions alone. The other
figure rules also bind `art` and `proof`. So the placement function moves
the sketch paragraph with the exchange rules, and it keeps the rest of the
figure contract in the common skill.

**A rehearsal of the question.** This is the session's choice, not the
owner's decision. The design kind needs no rehearsal, but issue 8 argues for
one. A fresh subagent stated the decision and the main change and cost of
each option correctly. It could not decode "folder", "fallback copy" and
"depend on", and it asked who checks the rules after the move. The question
and its options gained those explanations.

**Question 1: the rules go to a new skill in the requirements folder.** On
7 December 2026 the owner chose "Requirements folder (Recommended)". The
question put three options. They were a new skill in the requirements folder,
the writing rules' file on decision requests, and a new skill in the design
folder.

- The exchange rules, the restatement rule and the sketch paragraph move
  into one new family skill in `skills/requirements/`. The charter rule goes
  there too, if the sitting writes it.
- Requirements and design sessions load the new skill after the common
  skill. A design session loads it from another folder.
- No screened skill changes, so the screen does not run again.
- The dialog returned no restating sentence. So the session asks for the
  restatement in plain text, with the summary of the whole design.

**The owner's principle: the common skill is about running Grove.** On
7 December 2026 the owner answered the summary of the design with two
messages, not a restatement:

<!-- tc: off because the owner's words are quoted verbatim -->
> The requirements skill isn't specific to grove I think, so I don't think it
> belongs in the common skill. The common skill is about running grove,
> independent of any task kind.

> The communications skills (diagramming, figures, language) might also belong
> in their own section, not the common skill, but I'm not so sure about that -
> I'm in two minds.
<!-- tc: on -->

The session reads the messages as follows. The owner's next answer accepts
or corrects the reading.

- The common skill names no kind of session. So it gets no sentence that
  points to the new skill. The charter rule cannot live there in a form that
  names requirements sessions.
- The rules for asking a human to decide are not specific to Grove. So the
  new skill can be a general skill that does not load the common skill.
- The owner has not decided whether the figure rules, the house style and the
  teaching rules leave the common skill.

**Finding: Grove's rule check does not read general skills.** This is the
session's finding. The pack contract says that the conformance runner covers
the kind directories only. A pack's general skills in `craft/` keep the checks
of their own repository. The manifests of the design and engineering folders
say that no row has an owner in `craft/`. So a general skill takes the six
moved rows out of every manifest.

**Finding: about half of the moved text points into the common skill.** This
is the session's finding. The rules on terms, on the problem first, on the
restatement and on plain names are general. The house-style rule, the
teaching rule and the sketch paragraph point into the figure rules, the house
style and the teaching section. Outside the core folder, `grove-design`,
`grove-art` and `grove-proof` name `FIGURE-FORMAT.md`. `grove-draft` and
`grove-copy-edit` name the teaching section.

The figure rules, the house style and the teaching section hold about 2,400
words. `grove-draft` is one of the four screened skills.

**The owner's question: interaction is more fundamental than a kind.** The
session put two follow-up questions, and the owner declined the dialog to ask
first. On 7 December 2026 the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> Are requirements the only time that you need to interact with the user? I
> would have have thought that interaction, communication, diagrams, language
> etc are more fundamental than a particular task, and more fundamental in
> some sense even than grove. Grove's skills are core only in the context of
> grove, in the same way as ravel has core skills to do with e.g. stopping the
> session.
<!-- tc: on -->

The session answered with these facts.

- Every Grove session can hand a question back to the human. The common
  skill's section on that binds them all.
- The skill files of `grove-requirements`, `configure-grove`,
  `editorial-family`, `grove-art` and `grove-draft` put questions to the human
  too. Design sessions do so as their main work.
- The exchange rules bind only requirements and design sessions, because
  someone wrote them for those two kinds. The session recommended the
  requirements folder from that current reach, not from what the rules are.
- The writing rules already work at the level that the owner describes. Their
  always-on part reaches every session, whether it runs Grove or not. They
  ship in the folder that calls itself Grove's writing pack.

So the owner's point reopens question 1.

**Question 2: the rules join the writing rules, in a folder renamed
"communication".** On 8 December 2026 the owner answered the reworded
question. It asked where the skill for interaction, diagrams and language
lives. The session recommended a folder of its own. The owner chose a new
general skill beside the writing rules, and wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> #2, but let's rename that to 'Communication' rather than 'Writing'. Those
> skills will be partially unconditional/always-on/hooks and partially
> on-demand
<!-- tc: on -->

The session reads the answer as follows.

- The writing folder becomes the communication folder. Its general skills
  hold the writing rules, the walkthrough skill and the new skills.
- Grove's four writing stages and their shared skill stay in the renamed
  folder. The owner did not ask to move them.
- The folder's skills are partly always-on, with hooks, and partly loaded
  when a session needs them.
- This answer replaces the requirements folder of question 1. The finding on
  the rejected option of `corpus-rules-have-one-owner` no longer applies,
  because no family skill goes into one folder.

**Question 3: all the communication rules leave the common skill.** On
8 December 2026 the owner chose the recommended option. The four rules move.
So do the figure rules, the house style, the teaching rules and the general
part of the procedure for handing a question back. The question named the
cost. The writing stages and design sessions change how they load the rules,
and the draft stage's part of the screen runs again.

**The design that the session puts for agreement.** These are the session's
choices, and the owner's restatement settles them.

- Three new general skills in the communication folder receive the rules.
  One takes the procedure for asking a person to decide, the exchange rules,
  the restatement rule and the charter rule if the sitting adopts it. One
  takes the figure rules with the sketch paragraph. One takes the house style
  and the teaching rules. None of them names Grove.
- The common skill keeps how Grove runs. A blocked session keeps its task
  open and waits, and the document contract ties a set of documents to its
  rules. The common skill cites the new skills where it needs them and states
  what binds without them. It names no kind of session.
- The writing stages, requirements sessions and design sessions load the new
  skills that they need. Any other session finds them by their descriptions.
- 41 rows leave the manifest of the core folder. 15 come from the sections on
  handing a question back and on teaching, 11 from the figure rules and 15
  from the house style. `looper-changes` extends the rule check to the
  communication folder's general skills. So the rows move into that folder's
  manifest.
  Four rows of the writing stages quote the old places and change their
  wording.
- The draft stage's text changes, so its part of the screen runs again. The
  text of the writing rules does not change, so their part does not run.
- None of the moved rules becomes always-on. An always-on rule reaches every
  session of the screen, so it comes to the owner as a proposal.
- The rename touches about 160 files that name the writing folder, the skill
  names in the screen's records and the delivery of Grove's release.
- `looper-decisions` decides issue 8's four suggestions for the moved rules
  and the names of the new skills. The cleanups of the common skill mark the
  text that moves. `looper-changes` performs the move, the rename and the
  extension of the rule check.
- `corpus-rules-have-one-owner` gains a first step. A rule about
  communicating with a person goes to the communication folder, whatever
  kind it binds today. The pack contract records the rename, the new skills
  and the wider rule check.

**The owner's second principle: records are process, not Grove.** On
8 December 2026 the owner answered the summary with a further point, not a
restatement:

<!-- tc: off because the owner's words are quoted verbatim -->
> The use of ADRs, specs etc, and their locations, is not part of grove -
> those belong in 'Process' skills I think, because they are independent of
> the grove machinery.
<!-- tc: on -->

The session found these facts.

- The common skill holds the formats of decision records, specs and the
  glossary. `ADR-FORMAT.md` has 675 words and 6 rows. `SPEC-FORMAT.md` has
  859 words and 7 rows. `CONTEXT-FORMAT.md` has 810 words and 5 rows.
- `references/grove.md` states where each record lives: `docs/adr/`,
  `docs/specs/` and `CONTEXT.md`.
- Outside the core folder, only `grove-requirements` names the three formats.
  No screened skill names them.
- The design folder already has a general skill for decision records,
  `decision-records`. It overlaps `ADR-FORMAT.md`.

**Correction: the document contract is communication.** This is the
session's correction of its own summary. The summary kept the document
contract in the common skill. `DOCUMENT-CONTRACT-FORMAT.md` states what a
document promises its reader, and `references/documentation-toolchain.md`
holds the dated facts that its format rule uses. By the owner's first
principle, both are communication, so both join the communication folder.

**Question 4: this design moves the record formats too.** On 8 December 2026
the owner chose the recommended option. This design moves the formats of
decision records, specs and the glossary, with the statement of where they
live, out of the common skill. The question named the cost: the design grows
again, and 18 more rows leave the manifest of the core folder.

**Question 5: the record formats go to a new process folder.** On 8 December
2026 the owner chose the recommended option, a new folder of general skills
for working practice. The owner added:

<!-- tc: off because the owner's words are quoted verbatim -->
> #1, making sure we keep folder/file capitalisation/naming consistent and
> principled.
<!-- tc: on -->

Then the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> It is important for tool integration that artifacts and their locations and
> named in a coherent, principled and unambiguous fashion.
<!-- tc: on -->

"And named" means "are named". The design proposal for the sitting puts
`decision-records` into the process folder, because it overlaps the format of
decision records.

**Finding: no written rule names folders and files.** This is the session's
finding. Two decision records cover other names. A kind and a task name use
lower-case ASCII letters, digits and single hyphens. No record covers the
names of folders and files.

- In the skill folders, `SKILL.md`, `README.md`, `LICENSES` and
  `PROVENANCE.md` are upper case. Each is a file that a person or a tool
  finds by a name that never changes.
- Seven format files of the common skill are upper case too, from
  `ADR-FORMAT.md` to `TASK-FORMAT.md`. Other reference files are lower case.
- Tools read some of those names. `grove-loop/src/task_grow.rs` and the rule
  check name `TASK-FORMAT.md`. Grove's tests name `ADR-FORMAT.md`,
  `SPEC-FORMAT.md` and `TASK-FORMAT.md`.

**Question 6: the naming rule.** On 8 December 2026 the session asked which
rule names every folder and file. The options were one lower-case rule, or
the same rule with upper-case format files. The owner answered with neither:

<!-- tc: off because the owner's words are quoted verbatim -->
> I prefer CamelCase. The tooling is in anticipation of tools that might want
> to handle process documents, grove trees etc, using a tiny spec of where
> things are and how they are named. This is good general design policy and
> should be part of core design and impl rules. Like using a standard
> interchange format with a schema.

> The grove tree storage already follows this kind of spec / rules.
<!-- tc: on -->

The session reads the answer as follows.

- Each family of artifacts that tools may read gets a small spec. It states
  where the files live and the grammar of their names.
- That policy becomes a rule of the general design and implementation
  skills.
- The owner prefers CamelCase for names.

**Finding: the tree's grammar and three tools use lower case.** This is the
session's finding.

- `task-names-are-canonical` gives each file of a task tree one reading. A
  kind and a slug are lower case. Upper case marks only the reserved words
  `DONE`, `ABANDONED` and `BRIEF`.
- Ravel's code rejects a skill name or a source name that is not lower-case
  letters, digits and hyphens. The agent harnesses require the same of skill
  names.
- So CamelCase can name only what no grammar sets yet. That is document
  files, files inside a skill and the display names of the folders.
- The repository holds about 114 decision records and specs. 607 files cite
  them by path.

**Question 7: names are lower case, like the task tree.** On 8 December 2026
the owner chose the recommended option. Every name that the corpus chooses
uses lower-case letters, digits and single hyphens. Upper case marks reserved
words and files that a person or a tool finds by a name that never changes.
CamelCase names only the folders' display names, such as
`CommunicationSkills`.

The question named the cost. The seven format files
get lower-case names, so Grove's code and tests change the names they read.

**The design that the session puts for agreement, second version.** This
replaces the first version above. These are the session's choices within the
owner's decisions, and the owner's restatement settles them.

- The common skill keeps Grove's machinery only. It names no kind of
  session, and it cites the general skills where it needs them.
- The communication folder receives three new general skills. One is for
  asking a person to decide. One is for figures. One is for documents: the
  house style, the teaching rules, the document contract and the dated facts
  about tools.
- The process folder is new. It holds general skills for decision records,
  specs and the glossary, and states where each lives.
  `decision-records` joins it from the design folder, at that folder's
  sitting.
- Each family of artifacts that tools may read gets a short spec of where its
  files live and the grammar of their names. A new decision record states the
  lower-case grammar. The policy becomes a rule of the general design and
  implementation skills, and the design folder's sitting places it.
- 69 rows leave the manifest of the core folder: 51 for communication and 18
  for process. `looper-changes` extends the rule check to the general skills
  of both folders, so the rows move into their manifests.
- The draft stage's part of the screen runs again. No other screened skill
  changes.
- `corpus-rules-have-one-owner` gains two first steps. A rule about
  communicating with a person goes to the communication folder. A rule about
  project records goes to the process folder.

**The owner agreed the design and restated it.** On 8 December 2026 the owner
answered the summary of the second version with this restatement:

<!-- tc: off because the owner's words are quoted verbatim -->
> This separates communication, process, grove, and ravel (launcher) skills
> and instructions. It also formalises the naming of the persisten artifacts,
> which form the project data.
<!-- tc: on -->

"Persisten" means "persistent". The restatement names four layers. Ravel's
instructions already sit outside the common skill. The launch prompt carries
the ending commands, and the common skill only cites them. Its text on how
Grove's driver runs Ravel is Grove's machinery. So the design moves no Ravel
text, and the records state the boundary of the Ravel layer.
