# Skills are layered by subject

The product's skills and instructions form five layers. A rule lives in the
layer of its subject, not in the skills of the session kinds that use it
today.

- **Communication** covers how a session talks to a person, draws for a person
  and writes for a person. The writing folder, renamed `skills/communication/`,
  holds it. Some of its general skills are always-on, with hooks. The others
  load when a session needs them.
- **Process** covers the project records: decision records, specs and the
  glossary, and where each of them lives. A new folder, `skills/process/`,
  holds it.
- **Engineering practice** covers working practices that improve
  implementation work in any project. Examples are a project's reusable tasks,
  the check of a claim about a whole repository and a measurement. The general
  skills of the engineering folder, `skills/engineering/`, hold it. That
  folder also holds the kind skills of implementation work.
- **Grove** covers Grove's machinery: the task tree, task files and briefs,
  decomposition, the work loop, review and integration, retirement and
  commits. Grove's common skill holds only this machinery. Each kind skill
  holds what its kind alone owns.
- **Ravel** covers the launcher's instructions, such as the commands that end
  a session. The launch prompt carries them. Grove's common skill cites them
  and does not restate them.

A rule of Grove's common skill binds a session whatever its kind. The common
skill names a kind only as part of the machinery, such as the step that a cut
creates. It holds no rule that binds one kind of session alone.

Dependencies run one way. Grove's skills name the general skills of the
communication, process and engineering folders, and those skills never name
Grove. So a general skill names no Grove
task, kind, file or command, and it directs no load of a Grove skill. A
provenance note can still name the origin of a text. A general skill may name
another general skill in any of these folders, as the restatement rule names the bar
of a decision record. A rule in a general skill must still bind a session that
runs no Grove task.

## What moves

The rule move of the corpus review applies the layers to Grove's common skill.
The communication folder receives four new general skills. The sitting for
Grove's core skills named them by the owner's rule for names:

- `communicating-clearly` receives the section on human-facing
  communication, which binds every reply, report, recommendation and question.
  It also receives the rule on explaining terms, the rule on plain names and
  the rule that prose for a person follows the house style. These rules bind
  every text for a person, the text of a figure included.
- `asking-a-person-to-decide` receives the general part of the section on
  handing a question back, the rule that states the problem first and the
  restatement rule. It also receives the rule on wording the questions that a
  text hands to a later session, and a checklist of these rules. These rules
  bind each exchange in which a session asks a person to decide.
- `drawing-figures` receives the figure format, with its paragraph on
  sketches, as `figure-format.md`. Its rule on the text of a figure directs
  the load of `communicating-clearly`.
- `writing-documents` receives the house style, the section on teaching the
  reader, the format of a document contract and the dated facts of the
  documentation toolchain. The format is `document-contract-format.md`.

The process folder receives three new general skills, with names of
activities. `recording-decisions` receives the format of decision records as
`decision-record-format.md`. `writing-specs` receives the format of specs as
`spec-format.md`, and `maintaining-the-glossary` receives the format of the
glossary as `glossary-format.md`. Each of these skills states where its
record lives, so the table of record locations in `references/grove.md`
moves too.

The craft skill `decision-records` overlapped the format of decision records.
At the design folder's sitting, the owner decided to merge it into
`recording-decisions`, and the merged skill keeps that name. The design folder
no longer ships `decision-records`.

A citation of a craft skill moves with the rule that it supports. The citation
of `writing-in-controlled-english` moves with the section on human-facing
communication. The citation of `designing-code-structure-and-interfaces` moves with the three rules
on test seams in the format of specs. The citation of `decision-records` moved
with the format of decision records, and it ended when the two merged.

The writing rules, `writing-in-controlled-english`, stay as they are.
`asking-a-person-to-decide` points to their reference on decision requests
for the order that both share. The first line of its checklist names that
file.

The engineering folder receives four new general skills for the working
rules of `references/execute.md`. The owner chose their names:

- `maintaining-a-taskfile` receives the Taskfile rule, with the sentence on
  the owner's `machine-environment` skill. The citation of that skill moves
  with it.
- `checking-a-repository-wide-claim` receives the six rules for checking a
  claim about a whole repository.
- `taking-a-measurement` receives the three rules on the provenance of a
  measurement.
- `supervising-delegated-work` receives the general part of the section on
  visible delegated work.

## How a moved file splits

A moved file holds general rules and Grove operations together. A Grove
operation needs Grove's machinery: a task, a leaf, a node brief, a running
log, a kind or the order of tasks. The move splits each rule that holds both:

- The general skill receives the guarantee, worded for any session.
- The Grove operation stays in Grove's skills, at the owner that the table
  below names.
- That owner directs the load of the general skill.

The move keeps each current obligation. A change of what a rule requires, or
of whom it binds, is a proposal for the sitting. For example, the rules for
asking bound only an exchange that settles requirements or a design. The
sitting adopted a wider reach as such a proposal. Those rules now bind each
exchange in which a session asks a person to decide. The rules on terms and
plain names now bind every text for a person.

A moved text that uses a Grove example, or cites one of Grove's seven
constraints, states its point in its own words.

The move also keeps the moment at which each rule first binds. Every Grove
session opens `references/execute.md` at its first step of work, so it holds
each rule of that file from that step. A rule that leaves the file loses that
early read. So the directed load of its new skill names the first moment at
which the rule applies, not a later one. The removal of a false clause and the
preparation of a measurement are two such moments.

| Rule | General guarantee | Grove operation that stays | Grove owner |
|---|---|---|---|
| Declaring a document contract | A document declares its contract by path, and a part can be a shared file | The path sits in the leaf body or the node brief of the document's task | `references/decompose.md` |
| Reader checkpoints | A checkpoint names the reader's tasks, entry surfaces and viewing environment. No editorial result stands for reader understanding | The session that cuts a document's leaf cuts a `requirements` leaf after the document's `proof`. The `requirements` kind holds the checkpoint's procedure | `references/decompose.md`, and `grove-requirements` unchanged |
| Editorial work on a document | The contract binds the editorial work. A teaching rule marked for drafting or for copy-editing binds that work alone | The four writing stages load the skill. `draft` and `copy-edit` apply the matching marks, and `copy-edit` sends missing teaching back to `draft` | `coordinating-editorial-stages`, `grove-draft` and `grove-copy-edit` |
| Figures | The figure rules bind each figure that a session draws, keeps or checks, and a sketch in an exchange. The text of a figure follows the rules of `communicating-clearly`. `asking-a-person-to-decide` loads the skill before a view for a question | `art`, `proof`, `design` and `requirements` load the skill | The four kind skills |
| Asking a person to decide | The rules bind each exchange in which a session asks a person to decide. A question also follows the rules of `communicating-clearly` | Every Grove session loads the skill. A session that writes a leaf whose questions a later session puts to a person loads it first | The common skill's `SKILL.md`, and `references/decompose.md` |
| Handing a question back | The request names the trade-off, recommends an answer and gives the evidence | A session that awaits required input keeps its leaf live and its interactive session open, and it sends no ending command | `references/execute.md` |
| Communicating clearly | The rules for each text for a person: replies, reports, recommendations, questions and the text of figures. Each term is explained, and each thing has a plain name. The teaching rules and the house style bind that prose | Every Grove session loads the skill | The common skill's `SKILL.md` |
| The set of decision records | The set is minimum and coherent, and a change edits it in place | The bootstrap reads the records that the briefs cite, and retirement reconciles the set | `SKILL.md` and `references/retire.md`, unchanged |
| When a spec is written | A spec is written at an agreement point, and most work writes none | A `design` task writes it. Without a spec, the agreed design goes into the node's brief | `grove-design` unchanged, and `references/grove.md` |
| The membership of specs | A text that no reader of an unrelated future task needs is not a spec | A node brief holds such a text, and it ends with `.grove/` | `brief-format.md`, unchanged |
| The synthesis of a spec | A spec synthesises the agreed requirements and their decision log, and it asks no question again | The agreed requirements are in the running log of the `requirements` leaf upstream | `references/grove.md` |
| Test seams | The person agrees the seams before the spec. The three rules on seams choose them | Without a spec, the agreed seams go into the node's brief | `references/grove.md` |
| The durable records | Each process skill states where its record lives | The task tree is the only record that ends with the grove. A finding, decision, term or agreed design lands in a durable record while the grove runs | `references/grove.md` |
| Reusable development tasks | A project's repeatable work runs through its Taskfile, and each reusable task joins it | The project's Taskfile is not the task notes under `.grove/`. That section directs the load at each session's first step of work | `references/execute.md` |
| The check of a claim about a whole repository | Six rules check such a claim with controls that must fail on a known defect | None. The register line directs the load before such a claim, and before a session removes a false clause from prose | The common skill's `SKILL.md` |
| The provenance of a measurement | Three rules keep the subject frozen and compare a rerun with the first run item by item | None. A new register line directs the load before a session prepares a measurement, and before it reports or compares a measured result | The common skill's `SKILL.md` |
| Visible delegated work | Each delegated task stays visible, and the parent session keeps the terminal and the completion authority | The paragraph on `grove run` and on what Grove enforces for its child job. That paragraph directs the load. A new register line points to it when a session delegates work | `references/execute.md` |

## How a session reaches a general skill

A Grove kind that a general rule binds directs a load of the general skill.
The load is a required dependency, as the load of the common skill is. This
also holds for the common skill and core's kinds. So the communication,
process and engineering folders form the base of the methodology.
[Ravel ships all three with the Looper](the-programs-and-skills-ship-together.md).
A conformance run of core supplies those three folders.

The common skill loads `communicating-clearly` and `asking-a-person-to-decide`
in every session, because their rules bind every text for a person and every
question. It loads `maintaining-a-taskfile` in
every session too, because the Taskfile rule binds all work in a project. It
loads each other general skill under the condition that its register names,
such as considering a decision record.

A session that runs no Grove task finds a general skill by its description.
So each description names every occasion of the skill's rules, and the
earliest comes first. Only the always-on parts of the communication folder
reach every session unasked.

## Checks

The conformance runner reads the kind directories and the general skills of
the communication, process and engineering folders. The rows of the moved
rules move into the manifests of those folders: 51 rows to communication, 18
to process and 10 to engineering. Five new rows join them:

- In the communication folder, one row pins the rule on questions for a later
  session. Another pins the sentence that states what binds without
  `writing-in-controlled-english`.
- In the process folder, one row pins what binds without `designing-code-structure-and-interfaces`.
  A second row pinned what binds without `decision-records`, until the merge
  removed it.
- In the engineering folder, one row pins what binds without
  `machine-environment`.

Two new rows of Grove's core pin the Grove parts of two document rules. One is
the path of a contract in a document's task. The other is the reader
checkpoint after `proof`. The rows of the writing stages that quote the old places take the
new names.

Each general skill of the three folders is an entry point. The first file of
its loaded path is its own `SKILL.md`, as for a kind. A behavioural row of
a general skill has two halves:

- **The entry half.** The owner file is on the loaded path of the general
  skill that holds it. So a session that loads the skill by its description
  reaches the rule.
- **The Grove half.** The row's load predicate names the Grove kinds that must
  reach the rule, as it does today. Each of those kinds reaches the owner
  through its directed loads.

An alone run of one of the three folders checks the owners, the single site of
each pinned phrase and the entry half. It checks the Grove half only for the
kinds that the folder ships, such as the writing stages. It reports each other
Grove half as not checked, and it counts no such row as delivered.

The run of core is the aggregate of core and the three folders, and it checks both
halves of every row. In that run, a behavioural row of a general skill fails
when its trigger binds no kind. It does not count as unbound. A row that
lists only kinds of a pack that the run lacks, such as the requirements
pack, has its Grove half not checked. The aggregate with that pack checks
it.

Some guarantees stay outside the check. The runner reads the text of a load,
not the session that follows it. No check measures how a session outside Grove
finds a general skill by its description. The hook checks of the
communication folder keep the check of its always-on parts.

The runner reads only the file of a load predicate, not its trigger. So no run
shows that a load comes at the first moment of its rules. The application
reads each changed register line and description for that moment instead.

The draft stage is one of the four skills of the regression screen, and its
text changes. So the application runs that skill's part of the screen again,
with the general skills that the draft stage now loads. The extension of
the runner also changed the text of the writing rules and of
`challenging-decisions-during-development`. It repaired the paths that the runner reads, and
it changed no rule. The screen still measures the final text, so the parts
of those two skills run again too.

No screened skill receives a working rule, so the engineering skills add no
run. The rerun of the draft stage supplies them, because the draft stage loads
the common skill. None of the moved rules becomes always-on. An
always-on rule reaches every session of the screen, so it needs a decision of
its own.

## The trade-off

Placement by subject gives each rule one home that a session outside Grove
can also reach. It shrinks Grove's common skill to Grove's machinery, and it
puts the communication rules beside the writing rules.

It costs more loads. Every Grove session loads the common skill, its own
skill and four general skills:

- `communicating-clearly` and `asking-a-person-to-decide`, for every text for
  a person and every question
- `writing-documents`, which `communicating-clearly` loads for the teaching
  rules and the house style
- `maintaining-a-taskfile`, from the engineering folder

A requirements or design session also loads `drawing-figures`. A session at
an agreement point loads `recording-decisions` or `writing-specs`. A session
that checks a claim or removes a false clause loads one more skill. A session
that takes a measurement or delegates work loads one more skill for each.

A split rule has two owners for its two parts, and Grove's owner must keep its
load. The rename touches about 160 files, the skill names in the records of the regression screen and
the installed skill sources. The rule check grows to three more folders and
a second kind of entry point.

## Why

The owner's words on 7 December 2026 decided it. Interaction, communication,
diagrams and language are more fundamental than a particular task, and in some
sense more fundamental than Grove. Grove's skills are core only in the context
of Grove, as Ravel's skills for ending a session are core only in Ravel.

The rules for the exchange bound only requirements and design sessions,
because someone wrote them for those two kinds. Every Grove session hands
questions back to a person, and so does any session outside Grove. A
placement by the current reach repeats that accident.

On 9 December 2026, the sitting for Grove's core skills widened that reach.
The owner chose that the rules for asking bind every question, and restated
the choice in these words:

<!-- tc: off because the owner's words are quoted verbatim -->
> Every question interaction will be understandable by the user, without
> short hand refs they need to look up. Each will follow a defined procedure
> involving five rules that improve communication and the user's
> understanding.
<!-- tc: on -->

The owner added that these are generic communication rules, independent of
the task kind. So the rules on terms and plain names reach every text for a
person, and the text of a figure follows them too.

On 9 December 2026, the owner placed the working rules in the engineering
folder, as "practices that improve implementation work". Three
classifications of software development agree with that placement:

- SWEBOK V4.0 keeps Software Engineering Process as its own knowledge area. In
  the design session's reading, the Taskfile rule belongs to Software
  Construction. The claim and measurement rules belong to Engineering
  Foundations, which covers measurement and experimental techniques.
- ISO/IEC/IEEE 12207:2017 prescribes no method or technique (clause 1.4). So
  each rule is a technique that supports processes such as Verification and
  Measurement.
- In Essence 1.2, the Way of Working alpha covers a team's practices and
  tools. Each rule is such a practice.

The check of each classification was bounded. It read SWEBOK through its
Wikipedia article and a summary of its topic list. It read 12207 in the
publisher's preview of the first edition. It read Essence through Kemell and
others, PROFES 2020. The owner restated the move in these words:

<!-- tc: off because the owner's words are quoted verbatim -->
> The move rationalises the skill locations according to the development
> ontology.
<!-- tc: on -->

## Considered options

- **A Grove family skill in the requirements folder, which requirements and
  design sessions load.** The owner chose it first and then replaced it. It
  files the rules by the kinds that use them today, and it keeps them tied to
  Grove. Reopen it if a delivery route cannot give a session a general skill
  of another folder.
- **The rules for asking in an exchange that settles requirements or a
  design only.** That was the reach of the agreed design before the sitting.
  The owner rejected it on 9 December 2026, because the rules are generic
  rules for communication, independent of the task kind. Every session asks
  a person to decide, inside Grove and outside it.
- **One skill for every rule on talking with a person.** The owner chose two
  skills. `asking-a-person-to-decide` is specific, and a single skill would
  need a name that also covers every reply and report. The owner's rule for
  names avoids such a general name.
- **A folder of its own for communication, beside the writing folder.** It is
  rejected for one folder that also holds the writing rules. The writing rules
  are communication, so two folders would split one layer. Reopen it if the
  writing stages and the general skills of the folder need separate releases.
- **The reference on decision requests of the writing rules, as the home of
  the rules for the exchange.** It is rejected because it changes a screened
  skill. The screen would run that skill's part again, which costs about 18
  Claude Code sessions, 18 Codex sessions and the judge. Reopen it at the next
  full run of the screen. The same cost rules out the writing rules as the
  home of the section on human-facing communication.
- **The four rules now, and the other communication rules by a later
  proposal.** It is rejected because the new skill would point back into
  Grove's common skill until then. It would still depend on Grove.
- **A move of whole files, with each Grove reference replaced by a general
  word.** It is rejected because several rules schedule tasks or name where a
  task records its input. A general word would remove that operation.
- **A separate design for the process layer.** It is rejected because one
  principle decides both layers. The cleanups of the common skill need both
  answers before they convert its files.
- **The record formats beside `decision-records`, in the design folder.** It is
  rejected because process skills would sit in a folder named for design.
  Requirements sessions would then load them from the design folder.
- **Keep the communication, process and working rules in the common skill.**
  It is rejected because a rule that binds a session outside Grove is not
  Grove's machinery.
- **The working rules in the process folder.** It is rejected because
  "process" has two meanings there. The folder holds the project records, and
  SWEBOK and 12207 use the word for the life cycle. Reopen it if the process
  folder takes a name that covers working practices.
- **The claim and measurement rules in `challenging-decisions-during-development`.** It is
  the nearest existing skill, but it is a screened skill. A change would run
  its part of the screen again, which costs 18 Claude Code sessions and the
  judges. Reopen it at the next full run of the screen.
- **Three skills, with the claim and measurement rules in one skill.** The
  owner chose four skills. A session that needs one group would also read the
  other, and the merged name is broader. Reopen it if sessions nearly always
  load both.
- **One skill for all four groups of working rules.** It is rejected by the
  owner's rule for names, because it needs a general name such as "working
  practices".
