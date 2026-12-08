# Skills are layered by subject

The product's skills and instructions form four layers. A rule lives in the
layer of its subject, not in the skills of the session kinds that use it
today.

- **Communication** covers how a session talks to a person, draws for a person
  and writes for a person. The writing folder, renamed `skills/communication/`,
  holds it. Some of its general skills are always-on, with hooks. The others
  load when a session needs them.
- **Process** covers the project records: decision records, specs and the
  glossary, and where each of them lives. A new folder, `skills/process/`,
  holds it.
- **Grove** covers Grove's machinery: the task tree, task files and briefs,
  decomposition, the work loop, review and integration, retirement and
  commits. Grove's common skill holds only this machinery, and it names no
  kind of session. Each kind skill holds what its kind alone owns.
- **Ravel** covers the launcher's instructions, such as the commands that end
  a session. The launch prompt carries them. Grove's common skill cites them
  and does not restate them.

Dependencies run one way. Grove's skills name the communication and process
skills, and those skills never name Grove. A rule in a general skill must
still bind a session that runs no Grove task.

## What moves

The rule move of the corpus review applies the layers to Grove's common skill.
The communication folder receives three new general skills:

- A skill for asking a person to decide receives the rules for the exchange
  and the restatement rule. It also receives the general part of the section
  on handing a question back. The rule on wording the questions of a task file
  goes there too, if the sitting adopts it.
- A skill for figures receives `FIGURE-FORMAT.md`, with its paragraph on
  sketches.
- A skill for documents receives the house style, the section on teaching the
  reader, `DOCUMENT-CONTRACT-FORMAT.md` and the dated facts of
  `references/documentation-toolchain.md`.

The process folder receives `ADR-FORMAT.md`, `SPEC-FORMAT.md`,
`CONTEXT-FORMAT.md` and the table of record locations in `references/grove.md`.
The general skill `decision-records` overlaps the format of decision records.
It moves from the design folder to the process folder at the design folder's
sitting, and the two merge there.

The writing rules, `technical-communication`, stay as they are. The new skill
for asking a person to decide points to their reference on decision requests
for the order that both share. The names of the new skills are provisional.
The sitting for Grove's core skills decides them.

## How a session reaches a general skill

A Grove kind that a general rule binds directs a load of the general skill.
The load is a required dependency, as the load of the common skill is. This
also holds for the common skill and core's kinds. So the communication and
process folders form the base of the methodology, and Grove's formula carries
both. A conformance run of core supplies those two folders.

The common skill states only Grove's part of a general rule. For example, a
blocked session keeps its task open and waits for the answer. The skill for
asking a person to decide states how the session asks.

A session that runs no Grove task finds a general skill by its description.
Only the always-on parts of the communication folder reach every session
unasked.

## Checks

The conformance runner reads only the kind directories today. The application
of the review extends it to the general skills of the communication and
process folders. Then the rows of the moved rules move into the manifests of
those folders. There are 51 rows for communication and 18 for process. The
rows of the writing stages that quote the old places change their wording.

The draft stage is one of the four skills of the regression screen, and its
text changes. So the application runs that skill's part of the screen again.
The text of the writing rules does not change, so their part does not run.
None of the moved rules becomes always-on. An always-on rule reaches every
session of the screen, so it needs a decision of its own.

## The trade-off

Placement by subject gives each rule one home that a session outside Grove
can also reach. It shrinks Grove's common skill to Grove's machinery, and it
puts the communication rules beside the writing rules.

It costs more loads. A requirements or design session loads the common skill,
its own skill and up to four general skills. A design session loads the skill
for asking a person to decide from another folder. The rename touches about
160 files, the skill names in the records of the regression screen and the
delivery of Grove's release. The rule check grows to two more folders.

## Why

The owner's words on 7 December 2026 decided it. Interaction, communication,
diagrams and language are more fundamental than a particular task, and in some
sense more fundamental than Grove. Grove's skills are core only in the context
of Grove, as Ravel's skills for ending a session are core only in Ravel.

The rules for the exchange bound only requirements and design sessions,
because someone wrote them for those two kinds. Every Grove session hands
questions back to a person, and so does any session outside Grove. A
placement by the current reach repeats that accident.

## Considered options

- **A Grove family skill in the requirements folder, which requirements and
  design sessions load.** The owner chose it first and then replaced it. It
  files the rules by the kinds that use them today, and it keeps them tied to
  Grove. Reopen it if a delivery route cannot give a session a general skill
  of another folder.
- **A folder of its own for communication, beside the writing folder.** It is
  rejected for one folder that also holds the writing rules. The writing rules
  are communication, so two folders would split one layer. Reopen it if the
  writing stages and the general skills of the folder need separate releases.
- **The reference on decision requests of the writing rules, as the home of
  the rules for the exchange.** It is rejected because it changes a screened
  skill. The screen would run that skill's part again, which costs about 18
  Claude Code sessions, 18 Codex sessions and the judge. Reopen it at the next
  full run of the screen.
- **The four rules now, and the other communication rules by a later
  proposal.** It is rejected because the new skill would point back into
  Grove's common skill until then. It would still depend on Grove.
- **A separate design for the process layer.** It is rejected because one
  principle decides both layers. The cleanups of the common skill need both
  answers before they convert its files.
- **The record formats beside `decision-records`, in the design folder.** It is
  rejected because process skills would sit in a folder named for design.
  Requirements sessions would then load them from the design folder.
- **Keep the communication and process rules in the common skill.** It is
  rejected because a rule that binds a session outside Grove is not Grove's
  machinery.
