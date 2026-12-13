# writing-in-controlled-english

## Problem

The human wants every piece of natural language that a model writes to be in
controlled English modelled on ASD-STE100. That covers replies to the human,
documents for people, and text for other models, on OpenCode, Claude Code and Codex.
A skill that the model reads on demand cannot cover every reply.
The configuration must apply it to each kind that needs its hooks. The result must also be measurable, because the human runs it as an
experiment, and one switch must turn all of it off.

## Solution

Five parts provide the six layers that the reader sees.

| Part | What it is | When it acts |
|---|---|---|
| Skill | `SKILL.md` and its references: every rule, the procedures, the switch | At session start when applied, or on demand when available |
| Always-on text | A short instruction and a shorter reminder, independent of any harness | Session start, and each prompt |
| Checker | The vendored `ste-lint.py`, extended: lint, markers, scoring, log, the reader checks of the hooks | Each write of a prose document or a diagram, each question, each turn, and on request |
| Hook core | One script that reads the off file, then serves the harness's events | On every hook event |
| Ravel adapter | Maps the events of one harness to the hook core | At session start and on each event |

The hooks provide these layers. The instruction reaches each new
session and subagent. The reminder qualifies each prompt. The document gate
checks each prose file and diagram that the model writes.

The question check
refuses a question dialog with task handles or option codes before the human
sees it. The reply log scores each text of a turn. The blocked stop sends a
turn with coded references back to the model once.

[Documents and questions are gated, and replies are measured and sent back](../adr/documents-and-questions-are-gated-replies-are-measured-and-sent-back.md)
records the four hooks that check what the human reads. [The off file is the only
switch](../adr/the-off-file-is-the-only-switch.md) records the switch. The
skill carries no text from the standard
([writing-in-controlled-english carries no text from the standard](../adr/technical-communication-carries-no-standard-text.md)).

The precedence order is the human's. From the highest: (1) the human's
explicit request for one output. (2) Meaning: no rule may cost information, a
hedge or a caveat, or add a fact. (3) The reader: the named reader follows the
text without decoding it. (4) This skill's rules for words and sentences.
(5) House style, for everything the rules leave alone.

Spelling is British, with
the -ise forms. Lazy conversion applies: an edit to an existing prose document
converts the whole document first, as its own change.

## Decisions

### Layers and layout

Everything lives in one skill directory, in the `craft/` root of the communication
pack. The skill declares its hooks in its own front matter, in Ravel's one
skill form. The pack holds no manifest and no hook file for any harness.

```text
plugins/communication/
└── craft/writing-in-controlled-english/
    ├── SKILL.md                     the skill, with its hooks in the front matter
    ├── references/                  one file for each section of the standard's Part 1
    ├── always-on/
    │   ├── instruction.md           sent at session and subagent start
    │   └── reminder.md              sent with each prompt
    ├── scripts/
    │   ├── ste-lint.py              the checker (vendored, then extended)
    │   ├── tc-hook                  POSIX sh guard: finds python3, always exits 0
    │   └── tc_hook.py               the hook core
    └── LICENSES/                    the vendored checker's MIT notice
```

- **The front matter declares one handler for each of the seven events of the
  form.** Each handler is `run: [scripts/tc-hook]`. The handler of `prompt`
  has a timeout of 5 seconds, and the handler of `after-write` has 15 seconds.
  The other handlers keep the default of 10 seconds. Ravel's
  [skill discovery specification](../../../../launcher/docs/specs/skill-discovery.md#hooks)
  owns the form.
- **Each handler is `run`, never `inject`.** Each event checks the off file,
  and the start and reply events also write the log. An `inject` handler only
  adds the text of a file, so it would lose the switch and the log.
- **The hooks run only for an applied skill.** Ravel never runs the hooks of
  an available skill. The owner's configuration applies the skill to each
  kind that writes by it.
- **The rules are laid out for progressive disclosure.** `SKILL.md` holds what
  the model needs for most text. That is the scope and the exclusions, the
  precedence order, spelling, and the text types with their limits. It also
  holds the core rules, a one-line index of every rule with its identifier, the
  conversion procedure, the markers, the checker and the switch.
  Each reference file restates one section of Part 1 in full, with invented
  examples. The model reads a reference when the task needs it: `procedures.md`
  for steps, `safety.md` for a warning, `words.md` for a choice of word.
  The nine files are `words.md`, `noun-clusters.md`, `verbs.md`,
  `sentences.md`, `procedures.md`, `descriptions.md`, `safety.md`,
  `punctuation.md` and `practices.md`, in the order of the standard's sections.
- **Every rule has one identifier and one owner.** The identifier is a short
  kebab-case name. An enforced rule uses the checker's identifier for that
  rule. `SKILL.md` owns every rule. The instruction repeats only the core rules,
  each with its identifier, and states no rule that `SKILL.md` lacks.
  Identifiers are stable once the log exists, because the log keys its counts by
  them.
- **The description loads the skill only on a signal.** It names the capability.
  It says to use the skill when the always-on instruction is in context, or
  when the human asks for controlled English. So with the layers off, ordinary
  writing does not load it.

**Size budgets.** The always-on text costs context in every session, and the
reminder costs it again with each prompt.

| Text | Budget | Reason |
|---|---|---|
| `instruction.md` | 3,000 characters | Once for each start and each subagent. Well under Claude Code's cap of 10,000 characters and Codex's cap of 2,500 tokens. The budget was 2,500 characters until the writing sitting of 4 December 2026. The owner then put quality above the budget, and the reader rules needed the room |
| `reminder.md` | 200 characters | Kept in the transcript with every prompt on each harness that persists it |
| A gate message | 1,500 characters | Once for each write that has findings |
| `SKILL.md` | 300 lines, and never more than 500 | The house rule for progressive disclosure |
| Each reference file | 300 lines, or a table of contents above that | The same rule |
| The description | 400 characters | In every session's context on every harness |

**What the instruction carries**, in this order:

1. The session writes its natural language by this skill.
2. What is outside the skill.
3. The precedence order, with the reader as its item 3, and its markers. The
   marker of a departure states its condition: no wording keeps both a rule
   and the meaning.
4. The reader rules. They cover the named reader, the order of an
   explanation and the decision request.
5. The core rules, each with its identifier, including `coded-reference` and
   `positive-instruction`.
6. British spelling.
7. Documents are checked after each write. If the gate sent no message in this
   session, the model runs the checker itself.
8. The skill holds the rest.

The instruction states facts about the session, not commands. Claude Code's
defences against prompt injection can show hook text that reads as a command to
the human, instead of using it. The reminder is one sentence that qualifies the
human's message. Codex places it after the prompt, and a model can take a bare
directive there as the task.

<!-- tc: pending because the conversion has not reached this part of the document -->

### The switch

The switch is the off file, `technical-communication/off` in
`$XDG_STATE_HOME`, by default `~/.local/state`. The human creates it to turn the
layers off and deletes it to turn them on, or asks the model to do either. Its
content does not matter. [The off file is the only
switch](../adr/the-off-file-is-the-only-switch.md) records the choice. The
variable `TECHNICAL_COMMUNICATION_STATE_DIR` moves the whole state directory for
a test run. It is a location, not a second switch. The state directory is
`technical-communication` in `$XDG_STATE_HOME`: it holds `off` and `sessions/`.
The variable names that directory itself, so with the variable set the off file
is `$TECHNICAL_COMMUNICATION_STATE_DIR/off`. A value of `$XDG_STATE_HOME` that is
not an absolute path counts as unset.

| Layer | Effect of the off file |
|---|---|
| Instruction | Not sent to a session or subagent that starts afterwards |
| Reminder, gate, reply log | Stop at the next event: the core exits 0, prints nothing and writes nothing |
| Text already in a running session | Stays until that session ends. Nothing retracts it. When the human turns the switch off in a session, `SKILL.md` tells the model to stop applying the rules there too, because the human's request is precedence 1 |
| The skill | Stays installed. Its description loads it only on the instruction or an explicit request |
| A line the human pastes into a global `AGENTS.md` | Obeys the switch only because the offered line names the off file |

<!-- tc: on -->

### The reply log

The log lives in the state directory as one JSON Lines file for each session:
`sessions/<harness>--<session>.jsonl`. Characters outside `[A-Za-z0-9._-]` in
the session identifier become `_`, and a missing identifier is `unknown`. Ravel
uses the root session identifier for the file and the delegate identifier
for `agent`. On OpenCode the delegate identifier is the child session ID. To read the
whole log: `cat sessions/*.jsonl | jq …`.

Each record is one line. Every record has `v` (2), `kind`, `ts` (UTC, ISO 8601,
to the second), `harness`, `session` and `agent` (null for the main thread).
`harness` is `opencode`, `claude-code` or `codex`, and records from before the skill form
can also hold `pi`. The record keeps the session identifier as the harness
gave it. Only the file name is cleaned. A missing `harness` or
`session` is `unknown`, in the record and in the file name.

- **A start record** (`kind: "start"`) is written each time the instruction is
  sent. It adds `source`: `startup`, `resume`, `clear` or `compact` from the
  hook object, or `subagent` for a delegate. Ravel gives a forked session the
  source `resume`, and an unknown native source `null`.
- **A reply record** (`kind: "reply"`) adds `model` (null when the harness does
  not give it), `seq`, `since_start`, `last`, `after_block`, `words`, `hard`,
  `advisory`, `per_100`, `rules`, `exempt` and `checker`.

**One record for each text.** After a turn, the core scores each text in the
`texts` of the hook object. A text before a tool call counts. When Ravel cannot
read the texts, the core scores `reply` alone. The records of one turn go into
the file in one locked write. A delegate's reply is one text.

**The series changed with version 2.** Version 1 wrote one record for the last
text of a turn. Version 2 began with the hooks of the writing sitting of
4 December 2026. The record of the last text carries `last`, so the marked
records follow the shape of version 1. Version 1 wrote no record for a reply
without prose words, so its series is the marked records with `words` above 0.
The blocked stop acts on the writing
itself, so the two series do not measure the same thing, also through the
marked records.

| Field | Meaning |
|---|---|
| `seq` | The position of this text among this agent's reply records in the file, from 1 |
| `since_start` | The position since this agent's last start record, from 1. It equals `seq` when there is no start record. A start record of another agent does not reset it |
| `last` | `true` for the record of the last text of the turn that the human sees |
| `after_block` | `true` when a block of the stop came before the text in its turn. Such a text is a correction |
| `words` | Prose words scored. An exempt reply is scored too. A text of code alone has 0 |
| `hard`, `advisory` | Counts of findings at each level |
| `per_100` | Hard findings per 100 words, to one decimal place |
| `rules` | A count for each rule identifier, at both levels |
| `exempt` | `true` when the reply carries the exemption marker |
| `checker` | The first 12 hex digits of the SHA-256 of `ste-lint.py`, so scores from a changed rule set are visible as such |

These fields answer the experiment's questions. `seq` and `since_start` show
whether compliance fades within a session, and `after_block` separates the
corrections, and a compaction resets
`since_start` because it sends the instruction again. `harness` and `model`
show whether harnesses differ. `ts` and `checker` show whether replies improve
over time and across versions of the rules. Advisory findings (passive voice,
compound tenses and coded references) are counted in `rules` and `advisory` but
not in `per_100`, because they match word shapes and patterns, not grammar. A faulty `exempt` marker
in a reply is a hard `marker` finding, like any other hard finding.

**Where `model` comes from.** The core takes the `model` field of the hook
object. OpenCode supplies the provider and model ID when known.
Codex's hook payloads carry the model.

Claude Code's reply payloads
do not, so Ravel reads the model of the latest assistant entry at the end of the
transcript. A subagent has its own transcript. When the read fails, the record
holds null. The transcript can lag the reply, so the first reply after a model
change may carry the old name.

**The log stores no reply text and no matched fragment**, and not the reason in
an exemption marker. To judge a false alarm, the human runs the checker on the
reply again. Each text that the human sees gets a record, as the owner
decided in question 7 of the writing sitting. A text of code alone, or of code
and an `exempt` marker, has 0 words and a `per_100` of 0.0. Only an empty
text, or a text of white space alone, writes no record.

**The writer** is the checker. It takes an exclusive `flock` on the session's
file, counts the earlier records, appends one line and releases the lock. It
waits two seconds at most for the lock. When it cannot write, for any reason, it
writes nothing and exits 0. A lost record shifts `seq` for later replies, and
the design accepts that. The file mode is 0600.

A bad argument also writes nothing: the two log modes parse their own arguments
and exit 0 on a usage error too. They skip a line of the file that is not JSON
when they count. A crashed writer can leave the last line without its newline,
and then they start a new line first. They read the reply as UTF-8 and replace
bytes that are not, so a bad byte does not lose the score.

### The checker's contract

The checker is `scripts/ste-lint.py`: Python 3.9 or later, standard library
only. Every change to the vendored file is marked as ours. It checks only rules
that need no dictionary.

**Text types and limits.** A sentence is an instruction or a description.

- The limit is 20 words for an instruction and 25 words for a description. Both
  report as `long-sentence`.
- A paragraph has six sentences at most (`long-paragraph`). This applies to a
  paragraph, not to a list item, a table cell or a heading.
- The default mode is `auto`. In it, a sentence is an instruction in two
  cases: it is in an ordered-list item, or its first word is an imperative. An
  imperative is a base-form verb from the checker's own list, or "do not",
  "never" or "always". A leading clause that starts with "if", "when",
  "before", "after" or "once" and ends with a comma is skipped first.
- `--text-type instruction` or `description` sets one type for all the text.
  `--text-type commit` reads a commit message (below).
- A word is a token that has at least one letter or digit. Markup tokens such as
  `#`, `-`, `|` and `---` are not words.

**What counts as prose.**

- *In Markdown* (`.md`, `.markdown`), prose is the text of paragraphs,
  headings, list items, table cells and block quotes. The text of links and
  emphasis is prose too. These are not prose: fenced code, inline code, link and
  image targets, reference definitions, bare URLs and autolinks. HTML comments
  (which hold the markers) and HTML tags are not prose. Front matter (in `.md`
  and `.markdown` files only) is not prose, except the value of a `description`
  key. A fence closes only on a fence
  of its own kind and at least its own length. A span in double quotation marks
  on one line is a quotation, and it is masked as code is. Text inside an `off`
  or `pending` region is not checked.
- *In a commit message* (`--text-type commit`), the subject and the body are
  prose, checked as descriptions. A leading `<token>:` on the subject is an
  identifier, and the final block of `Key: value` trailers is not prose.
- *In a code comment*, the words are prose for the model, which writes them by
  the rules. The checker does not scan source files, and the gate does not check
  them. Comment syntax differs by language, and a scan would give false alarms on
  commented-out code, licence headers and directives. The model can check a long
  comment by giving it to the checker on standard input.
- *In a plain-text file* (`.txt`), every line is prose, read by the Markdown
  rules.

**British spelling without a dictionary.** The rule `spelling` (hard) finds
American forms with suffix patterns and a short word list that the checker
owns. The patterns and the list cover:

- -ize and -ization, with exceptions such as "size", "prize" and "seize"
- -yze
- the -or words that are -our in British English
- the -er words that are -re in British English
- the -ense nouns
- the single-l forms that British English doubles, such as "labeled" and
  "modeling"
- a few single words

The rule flags only a form that British usage does not also accept. So it
leaves "program", "disk", "dialog", "meter", "license", "practice" and
"judgment" alone. The rule does not check code or identifiers. An identifier
is a token with an underscore, a dot, a slash or a leading hyphen. It does not
check words with internal capitals or words in capitals only either.

A word that starts with a capital inside a sentence is a name and is not
checked. Hedges ("may", "might", "could") are never flagged.

**Markers.** A marker is an HTML comment, so rendered Markdown hides it. Its
grammar is `<!-- tc: VERB [RULES] because REASON -->`.

| Verb | Use | Scope |
|---|---|---|
| `exempt` | The human explicitly asked for this output in another form (precedence 1) | A document: not checked. A reply: scored, and logged with `exempt: true` |
| `depart RULE[,RULE]` | No wording keeps both the rule and the meaning (precedence 2) | The block that holds the marker. A marker alone on its line applies to the next block. Block means a paragraph, list item, table row or heading |
| `off` | Text that is not ours to change: a quotation, vendored text, released history | To the next `on`, or to the end of the file |
| `pending` | Text that a large document's conversion has not reached | To the next `on`, or to the end of the file |
| `on` | Ends the open `off` or `pending` region | Takes no rules and no reason |

A departure accepts only the findings of the named rules in its scope. A marker
that lacks `because` and a reason, names an unknown verb or rule, or closes
nothing is a hard `marker` finding, and it does not apply. Two more cases are
faults of the same kind. One is a `depart` marker alone on its line with no
block after it. The other is an `off` or `pending` marker while another region
is open.

So a justified departure is accepted and a bare one is not. A valid `exempt` marker
anywhere in a document makes the whole document unchecked. In a reply, only
`exempt` has an effect: the checker ignores every other verb there, faulty or
not.

**Rule identifiers.** The vendored rules keep their identifiers, except that
`nominalization` becomes `nominalisation` for the British spelling. New rules
are `long-paragraph`, `spelling`, `marker` and `coded-reference`. The levels
are `hard` and `advisory`. `passive-voice`, `present-perfect` and
`coded-reference` are advisory and never fail a check.

`coded-reference` finds
task handles, option codes and symbols in prose outside code font. A symbol
has one underscore or more, and its parts may hold digits. In a reply, the rule
also counts each code span. Messages name this skill's rule, and they never cite the standard's
numbering or name.

**Modes, output and exit codes.**

| Invocation | Output | Exit |
|---|---|---|
| `ste-lint.py [--json] [--text-type T] [--baseline N] [--disable R,…] [FILE…]` | Findings, then a summary. Reads standard input when no file is named | 0, 1 or 2 |
| `ste-lint.py --markers FILE…` | Each marker with its line, verb, rules and reason, and each faulty marker | 0, 1 or 2 |
| `ste-lint.py --log-start --harness H --session S [--agent A] --source X` | Nothing. Appends a start record | Always 0 |
| `ste-lint.py --log-reply --harness H --session S [--agent A] [--model M]` | Nothing. Scores the reply on standard input and appends a reply record | Always 0 |
| `ste-lint.py --selftest` | `selftest OK` | 0, or 1 on a failed assertion |

- Exit 0: no unaccepted hard findings above the baseline. Exit 1: more
  unaccepted hard findings than the baseline allows. Exit 2: a usage error, or a
  file that cannot be read or is not UTF-8. Text that is not UTF-8 is an exit 2,
  not a traceback, so exit 1 always means findings.
- Text output prints `FILE:LINE:COL RULE: MESSAGE` for each unaccepted
  finding. One summary line follows. It gives the findings at each level, the
  accepted departures, the pending regions, the words, and the hard findings
  per 100 words. The message of a rule that matches a word or phrase names it,
  so a gate message needs no other field.
- `--json` prints one object: `findings` (each with `file`, `line`, `col`,
  `rule`, `level`, `match` and `message`), `hard`, `advisory`, `accepted` (a
  count for each rule), `pending` (the number of pending regions), `words`,
  `per_100`, `exempt`, `text_type` and `baseline`. Only this command-line
  output carries `match`. The log never does.
- `--markers` prints one line for each marker, `FILE:LINE VERB [RULES] [because
  REASON]`, and one line `FILE:LINE:COL marker: MESSAGE` for each faulty
  marker. With `--json` it prints `{"markers": [...]}`, each marker with `file`,
  `line`, `col`, `verb`, `rules`, `reason` and `error` (null when valid). It
  exits 1 when any marker is faulty.
- The hook core does not read exit codes. It loads the checker by path and calls
  the same functions in its own process. The function is
  `analyse(text, filename, text_type, reply)`. It returns a dict with
  `findings` (the unaccepted ones), `accepted`, `pending`, `words`, `exempt`,
  `markers`, `first_prose_line`, `unclosed` and `text_type`. `first_prose_line`
  is the first line that holds prose, so a gate can tell whether a first marker
  comes before any prose. `unclosed` is the verb of an `off` or `pending`
  region that the end of the text leaves open, or null. `lint(text, filename, text_type)` returns the findings and
  the word count. Neither function writes anything. With `reply` true, a valid
  `exempt` marker sets `exempt` and the reply is still scored. With `reply` false
  it makes the document unchecked.

### The document gate and conversion

**Which files the gate checks.** A prose document is a file whose name ends in
`.md`, `.markdown` or `.txt`, in any letter case. A diagram source is a file
whose name ends in `.d2`, `.mmd` or `.mermaid`. The gate skips these files:

- A path inside a temporary directory (`$TMPDIR`, `/tmp`, `/private/tmp`,
  `/var/folders`), or inside `.git` or `.jj`.
- Licences and legal notices: any path inside a `LICENSES` directory, and file
  names that start with `LICENSE`, `LICENCE`, `COPYING` or `NOTICE`.
- Vendored text: any path inside `vendor`, `third_party` or `node_modules`.
- Historical records: grove task files with a `DONE` or `ABANDONED` infix.
- Generated files: `@generated` or `DO NOT EDIT` in the first five lines.
- A file whose first marker, before any prose, is `off` or `exempt` with no
  closing `on`.

Quotations and released history inside a checked file take `off` regions. The
skip set decides what the gate checks, not what an author converts. Licences,
copies that a tool installs and replaces, generated files and historical
records never convert. Upstream prose that a project adapts as its own
converts, also inside `vendor` or `third_party`, where the gate does not check
it.

**What the gate does.** On each successful write through the harness's tools
for files, the hook core finds the written paths. It checks each prose document
as a whole, in `auto` mode. When a file has unaccepted hard findings, the core
returns one message of added context, of 1,500 characters at most.

The message names each file with its count of findings. It lists up to ten
findings (`LINE:COL RULE: MESSAGE`), and it says how many more there are. One
line tells the model to fix the findings, or to mark a justified departure,
before it finishes. The same line says to convert the document first if nobody
converted it. A file with no unaccepted hard findings gives no message.
Advisory findings never reach the gate's message.

**The check on diagram labels.** For a diagram source, the core reads only the
text in the boxes and on the arrows. It also reads each fenced `d2` or
`mermaid` block of a prose document, because a page shows that block as a
diagram. The text of a box is its label, or its key when it has no label. In
D2, a box without its own label shows the label of the last class that it
applies. A class definition alone shows nothing.

Each task handle and option code there is a finding, whatever the level of
`coded-reference`. A symbol and a code span do not count. The findings join the
gate's message, with a line that asks for plain words. These findings are the
one exception to the rule that advisory findings never reach the gate.

The reader of labels knows the syntax of D2, and of a Mermaid flowchart, a
sequence diagram and a state diagram. A quoted flowchart label ends at its
closing quote, so a bracket inside the quotes does not end the box. A state
shows its name, unless a description, an alias or the shape of a choice, a
fork or a join replaces it. In any other kind of Mermaid diagram, the reader
reads each quoted string, each bracketed text and each text after a colon. The writing sitting
decided the check on 4 December 2026, and the owner's words were "diagrams I
read stay plain".

No harness's gate sees a file that the shell writes, so the skill tells the
model to check such a file itself.

**Lazy conversion.** Before the model edits an existing prose document outside
the never-convert classes, it runs the checker on the whole document. When the
document is clean, or a departure accepts each finding, the model makes the
edit. This check covers only the rules that the checker tests. Otherwise:

1. **Convert.** The model converts the whole document to the rules. Meaning wins
   over a rule. When no wording keeps both, the model marks a departure.
2. **Large documents convert in part.** A document is too large for one
   session in two cases. It has more than 3,000 prose words, or more than 60
   hard findings. Then the model converts the sections that the edit touches.
   It puts each other section in a `pending` region. A later edit converts more
   of it. These thresholds are starting values, and field use tunes them.
3. **Land the conversion first, as its own change.** Under jj,
   `jj split -m "<handle or summary>: convert <document> to controlled English" <document>`
   puts the converted document into its own parent change. Other work in
   progress stays in the working copy on top. This also works when the
   conversion is the only change. Under git, `git commit -m "…" -- <document>`
   commits that file alone. A test in a scratch jj repository with jj 0.46.0
   showed this behaviour.
4. **Edit.** The model makes the requested edit in the next change. The gate
   checks it like any other write.

The model converts before it touches the document, so the conversion and the
edit never share a file's change. In a grove session, the conversion is a
preparatory commit before the task's own commit.

Some sessions may not create commits on their own. When such a session
converts a document in step 1 or step 2, the model stops after the conversion.
It asks the human to land the conversion as its own change, or to let the model
land it. The model makes the edit after the conversion lands.

### Precedence in grove's own text

`grove-communication-reword-k15` edits grove's "Human-facing communication"
section to these requirements. The section was in grove's `SKILL.md`. The rule
move of the corpus review moved it to the general skill
`communicating-clearly`, as its section of the same name.

- **It keeps what house style owns.** Start with the outcome or the question.
  Explain what was tried, why, what was seen and what it means. Build each idea
  on the one before. Introduce terms in plain language. Give the reader enough
  context to form an opinion, and the practical consequence of each limitation
  or trade-off. Keep the main explanation readable alone, with logs and evidence
  in a linked section. Before asking for a decision, explain what accepting the
  recommendation means. Let what needs explaining set the length.
- **It drops what pulls against the rules.** "Conversational" invites idiom and
  long sentences. It becomes "guided and explanatory". "Rather than terseness"
  can read as permission for long sentences. The section says instead that
  what needs explaining sets the length of an explanation, and that no word
  budget does.
- **It names the order once.** One sentence states the order. When the
  `writing-in-controlled-english` skill is on, its rules govern words and sentences,
  and this section governs what to explain and in what order. The human's
  explicit request still comes first. Without the skill, the section
  binds as it stands. It restates no rule of the skill.
- **The plugin hub lists the dependency.** `references/grove.md` lists
  `writing-in-controlled-english` by its bare name with the other craft skills that
  Grove cites, and it says that the section itself is what binds without it.
- **Grove's commit procedure allows the conversion commit.**
  `references/commit.md` gains one sentence. It says that a change another
  skill needs to land first, such as a document's conversion, is its own commit
  before the task's commit. The task's commit stays one focused commit.

The explanatory output style and its insight blocks are house style. The rules
govern the words inside them, and nothing in that plugin changes.

### The question check and the blocked stop

Two hooks act on what the human reads, before the model moves on. Each acts on
coded references alone. The checker finds `passive-voice` by word shape, so a
block on it would act on false alarms.

**The question check.** The event `question` happens before the harness shows
a question dialog. The core reads the text of each question, its header, and
each option's label, description and preview. Each task handle and option code
is a finding.

The core masks each part as it masks a reply. So a code in a code span, a link
target or a quotation does not count. A symbol and a code span do not count
either.

One finding refuses the call: the core answers `{"block": MESSAGE}`. The
message lists up to ten findings, each with its place, and it asks for the question again in plain words. The owner chose
these counts on 4 December 2026: "code previews still work".

**The blocked stop.** At `reply`, the core counts over all the texts of the
turn. Each task handle, option code and symbol counts. A code span counts from
its second appearance with the same text in the turn. A text with an `exempt`
marker does not count, because the human asked for it in another form.

<!-- tc: depart synonym-rotation because "correction" is the owner's name for the second text, and the gate's findings are fixed -->
With 3 or more, the core answers `{"block": MESSAGE}`. The message lists up to ten
findings, each with the number of its text, and it asks for a short plain
correction at once. The owner's words were "a text that reasons with codes gets
corrected".

**Each message says what to write instead.** The owner decided this on
4 December 2026: an instruction for a model states the action, and a needed
prohibition follows it. The self-test runs the checker on the prose of each
message.

**Ravel owns the limits.** Ravel lets one block of `reply` act in each turn,
and it ignores a second one. The core therefore needs no guard. It still logs
each correction, with `after_block`. Ravel sets no limit on the rewrites of a
question, because the model makes each call. `delegate-reply` never blocks.

**The question tool exists only in some modes.** Claude Code offers it in the
interactive mode, and Codex in Plan mode. OpenCode checks the
`question` tool before execution. Elsewhere the model asks in a text,
and the blocked stop sees that text. Ravel's specification names the
conditions in the section "Hooks on each harness".

**False alarms.** The patterns cannot tell a code from a name of the same
shape. "D2", the name of a diagram language, matches the option code. Such a
question costs one more call, and the owner accepted that cost.

### Harness mapping

Each adapter calls `ravel skills hook` for events with handlers.
The [launcher contract](../../../../launcher/docs/specs/skill-discovery.md#hooks-on-each-harness)
defines the order and payloads. The table lists what each harness must
deliver. A trial must demonstrate these effects on each connection.

| Form event | Claude Code | Codex | OpenCode server plugin |
|---|---|---|---|
| `session-start` | `SessionStart` | `SessionStart` | First context at start, resume, clear or successful compaction |
| `delegate-start` | `SubagentStart` | `SubagentStart` | Child prompt and first context |
| `prompt` | `UserPromptSubmit` | `UserPromptSubmit` | Each human input the model takes, by message ID |
| `after-write` | `PostToolUse` on `Write`, `Edit` or `NotebookEdit` | `PostToolUse` on `apply_patch` | Input and successful result of a write, by call ID |
| `question` | `PreToolUse` on `AskUserQuestion` | `PreToolUse` on `request_user_input` | `execute.before` on `question` |
| `reply` | `Stop` | `Stop` | Parent `experimental.idle` after child work settles |
| `delegate-reply` | `SubagentStop` | `SubagentStop` | Final child idle with an answer |

- **A command route carries no handler.** Ravel refuses a session that
  applies the skill there with `skill_hook_unsupported`. Route that kind
  to OpenCode, Claude Code or Codex. Offering the skill as available
  runs no writing hooks.
- **One correction per turn.** A tool call, compaction, child completion
  or steering input leaves the same turn open. Input held for the next
  turn gets a fresh allowance. The reply log includes the correction.
- **The core reads one object on every harness.** Ravel gives each handler
  the hook object of the form on standard input. The core serves the event
  that the object names. It answers with `{"context": TEXT}`, with
  `{"block": MESSAGE}` for `question` and `reply`, or with nothing. Ravel
  places the text in the native output of the harness. The core reads
  no native payload.
- **Ravel fills the fields of the object.** On Codex, Ravel reads the paths of
  the gate from the headers of the patch. OpenCode delivers the findings
  on the next request of the agent that wrote the file. Ravel supplies
  the texts in order and gives the questions of a dialog in one shape. On Claude Code, a reply event takes
  the model from the transcript. A forked session reaches the core with the
  source `resume`.
- **Every handler fails open and quietly.** The core prints at most one
  complete JSON object, written once, and only when it adds context or blocks.
  For `delegate-reply` it prints nothing. It exits 0 on every path: when
  `python3`, the checker or the state directory is missing, and on any error.
  Ravel also treats a failed handler as no output, so a broken handler blocks
  nothing.
- **No handler writes inside the source.** Ravel digests every file of a
  source, and it runs each handler from a snapshot of the source. The core
  writes only in the state directory. `tc-hook` runs Python with `-I -B`, and
  the core sets `sys.dont_write_bytecode` before it loads the checker. The
  import therefore writes no bytecode into `scripts/__pycache__`. The root task
  `check:pack-form` runs each handler against a read-only and a writable copy
  of the skill, and the writable copy's tree must not change.
- **`tc-hook` has an execute bit.** The form runs the program of a `run`
  handler directly, with no shell.
- **This repository never writes the human's global instruction files.** The
  priming sections in `~/.codex/AGENTS.md` and `~/.pi/agent/AGENTS.md` are
  maintained outside this repository. Text there is outside every hook. The
  user document offers one optional line that the human can paste. That line
  names the skill and says that it applies unless the off file exists.
- **No installer writes a hook registration.** Ravel declares the hooks in
  each session that it starts, and it writes nothing into the configuration
  of a harness. A session that the human starts without Ravel runs no layer.
  Ravel's specification names the gaps of each harness, such as a Codex
  release that changes the trust hash.

<!-- tc: pending because the conversion has not reached this part of the document -->

### Restatement discipline

These rules bind every leaf that writes the skill's text or its examples.

- **Read the standard only as page images**, with the `Read` tool's `pages`
  option. Do not extract its text by any tool. Keep working notes in the
  session's scratchpad, never in the repository or `.grove/`.
- **Write each rule from its idea, not from its sentence.** Close the pages
  before writing a rule's text. Give each rule this skill's own identifier and
  title. Do not reuse the standard's rule titles. Merge or split rules where that
  makes the skill clearer.
- **Invent every example, about software and model work**: code, commands,
  repositories, reviews, sessions. Never adapt an example from the standard,
  which is about other domains. The domain distance is itself a safeguard.
- **Copy no word list.** Word choice is stated as principles. A short pair of
  words in an example comes from general plain-English practice or from the
  vendored MIT checker, never from the standard's dictionary.
- **Cite only numbers.** A reference file may say which section of Part 1 it
  restates. For the coverage check, it may also list the rule numbers that it
  covers. It cites no title and no text.

**The sweep before publication.** `publication-k16` follows these steps. Their
results go into its running log, with no text from the standard.

1. **Enumerate the surface.** List every file that differs between `main` and
   the working copy (`jj diff --from main --to @ --summary`). Add every file in
   `.grove/`, and each file under `plugins/`, `docs/` or `.grove/` that the VCS
   ignores. The sweep covers that list, not a list of expected files.
2. **Read in pairs.** For each of the nine sections, open its pages as images
   beside the matching reference file and its lines in `SKILL.md`. For each rule
   and example, decide if it reproduces a sentence, a rule title, an example's
   scenario or a list in the same order. A phrase of five or more words that is
   not ordinary technical English counts too. Record a verdict for each rule.
3. **Check the examples' domain.** An example about aircraft, maintenance or
   hardware is checked against the pages and rewritten.
4. **Probe with phrases, with controls.** From the pages, type in the
   scratchpad three to five distinctive phrases of each section, eight words at
   most each. Search the enumerated surface for each phrase, case-insensitively,
   allowing any whitespace between words. First put one phrase into a scratch
   copy of a repository file and show that the search finds it. Then change one
   word of the phrase and show that the search does not. Only then credit a clean
   result. Delete the phrase list at the end of the session.
5. **Sweep for the trademark.** Search the same surface for the standard's full
   title, for its short code with the digits after it, and for the initials of
   its owner and of its title as whole words, matching case. Type each pattern
   in the scratchpad, so that this spec holds none of them. Classify each hit.
   Three classes are allowed: the phrase "modelled on ASD-STE100", the upstream
   repository's name `danyuchn/asd-ste100-skill` in provenance and attribution,
   and the licence file. Fix each other hit. A hit in the log of a finished leaf
   is a finding for the human, because that log records the human's own
   decisions and the VCS history keeps it anyway.
6. **Decide on a fresh read.** If a leaf that wrote the text asked for a
   fresh-context read in its commit message, run it here, within the session's
   reviewer allowance.

<!-- tc: on -->

## Verification

The checker's own self-test runs in `task check:tc-checker`. The human decided
in the first plan of the skill that no other tests are built. Each leaf shows
its behaviour by running it. The checker leaves run it on real documents and
replies. Each always-on leaf runs a real session and shows each layer and the
switch working.

The self-test also covers the hooks of the writing sitting. It tests the
question check, the count at the stop, the reader of diagram labels and the log
of each text. It replays the evidence of Linkuistics/Ravel#8 as a
reconstruction. The question check refuses a dialog with 16 option codes, and
its plain rewrite passes.

The root task `check:pack-form` checks all packs through Ravel. It compares
inspection, preview and session start on all three adapters. It checks every bare
name, the seven handlers and the two blocking events. It checks the command
refusal and its remedy. It also checks that an available skill stays silent.

Each handler runs against a read-only and a writable copy. The switch must
stop output and logging. Separate mutations remove an event, the question
block and the reply block. Each must fail its check.

The root task `check:shared-hooks` exercises the generated declarations
and plugin with the writing rules. It checks both blocks and the switch
on each adapter. Both tasks use stand-ins. The
[real trials](../../../../launcher/docs/specs/skill-discovery.md#lua-harness-trials)
must show what the programs deliver and when they act.

## Out of scope

- **A second block in one turn.** Ravel lets one block of the stop act in each
  turn. See [Documents and questions are gated, and replies are measured and
  sent back](../adr/documents-and-questions-are-gated-replies-are-measured-and-sent-back.md).
- **The layers on a command route.** Ravel refuses a
  session there that applies the skill, as *Harness mapping* states. A kind on
  such a route can still offer the skill as available, without any layer.
- **Checking code comments and commit messages automatically.** No hook sees a
  commit message, and comment syntax differs by language. The skill tells the
  model to check a commit message, a pull request or an issue text with the
  checker before it sends it.
- **Retracting the instruction from running sessions.** The human chose the
  simpler switch, which acts at each layer's next event.
- **Reply text in the log.** The human chose scores and counts only.
- **A dictionary, or vocabulary control beyond principles.** See
  [writing-in-controlled-english carries no text from the
  standard](../adr/technical-communication-carries-no-standard-text.md).
- **Any write to the human's global instruction files.** See *Harness
  mapping*.
