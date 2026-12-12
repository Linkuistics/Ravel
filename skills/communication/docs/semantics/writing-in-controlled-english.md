# writing-in-controlled-english: intended semantics

This record states what the writing skill `writing-in-controlled-english` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is the model that applies the skill. A review compares each cleanup
of the skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The record describes the skill after the cleanup of both halves, and after the
application `writing-changes-k79`. That application applied the proposals that
the owner approved in the writing sitting, `writing-decisions-k78`. The leaf
`reply-checks-k82` then built the approved hook changes, and "The hooks" below
describes them. The second slice of the application,
`positive-instructions-k128`, recast the instructions of the pack in positive
form. The behaviour that this record states did not change, except in two
places. A prompt for another model gives its action before its warnings, and
the rule on a list of prohibitions applies to text for a person.

The owner then gave a general rule on 5 December 2026, in the requirements
sitting `requirements-decisions-k84`. A text replaces an unclear term with a
more explicit word, and it does not add a definition. Lesson L132 of
`launcher/docs/documentation-lessons.md` holds it. The task
`explicit-terms-k141` applied it to the rule `domain-terms`, and the record
states the rule after that change. The rule now reaches skill files, because
a person reads them too. The integration `explicit-terms-k145` then put the
rule before the code's word, in `synonym-rotation`.

The regression screen then found that a guide could move the risk of a step
after its command. The task `warning-order-k197` changed the wording of
`safety.md` and `procedures.md` in reply. The whole warning of a step, with
its risk, comes before the command of the step. The order for a prompt covers
a prohibition that limits the work of another model, and the order itself did
not change.

## Sources

- **The original text.** The snapshot commit `bfe85a9e` on `main` holds it, at
  `packs/writing/plugins/writing/craft/technical-communication/`. That commit
  holds the trunk of the WritingSkills repository at commit `c15934c3`,
  unchanged.
- **Grove.** Grove's authors wrote the skill in Grove, and WritingSkills took it
  from there. The pack's `plugins/communication/PROVENANCE.md` names Grove commit
  `31ec9117c9dacfe993e80313addd432f2930d679` as the source of its provenance
  text.
- **Upstream.** The checker `scripts/ste-lint.py` is vendored code from
  `danyuchn/asd-ste100-skill`, file `scripts/ste-lint.py`, at commit
  `3944283c183eea13fe5bd902b572da3b4de8bf44`, under the MIT licence. Its notice
  is in `LICENSES/`. The skill text adapts no upstream prose.
- **The standard.** The rules restate Part 1 of ASD-STE100, Issue 9, in the
  skill's own words. The skill takes no text from the standard, by the record
  `technical-communication-carries-no-standard-text` in this folder's
  `docs/adr/`.
- **Changes before this cleanup.** In the snapshot, files for each harness
  delivered the hooks: plugin manifests, hook files for Claude Code and Codex,
  and an extension for Pi. The move to Ravel's one skill form, in
  `pack-form-k28`, replaced them with the hook list in the front matter of
  `SKILL.md`. Then two conversion leaves, `tc-core-conversion-k110` and
  `tc-references-conversion-k111`, reworded the text by the writing rules.

## The first half: the core, the always-on files and four reference files

This half covers `SKILL.md`, `always-on/instruction.md`,
`always-on/reminder.md`, `references/practices.md`, `references/safety.md`,
`references/procedures.md` and `references/descriptions.md`. It also records
the behaviour of the hook scripts, which are code.

### Purpose and when the skill applies

The skill makes each natural-language text of the agent short, plain and
exact. The reader understands the text on the first read, and the text has one
meaning. A complete text with one meaning is the aim, not the shortest text.

A session applies the skill in two cases. The always-on instruction is in its
context, or the human asks for controlled English. When the switch is off, no
hook adds the instruction at a later event. So a new session does not load the
skill for ordinary writing. A running session keeps the text that it already
holds until it ends. The rule "Obey the switch" below covers that session.

The skill governs these texts:

- Replies to the human.
- Documents for people, and the text of commit messages, pull requests and
  issues.
- Code comments.
- Text for other models, such as prompts for subagents, skill files,
  instruction files and task files.

Code, commands, tool output, quoted material, file names, identifiers and the
private reasoning of the model are outside it. House style governs Markdown
formatting, and the rules govern the words inside it.

### What the agent must do

- **Apply the order of precedence.** When rules conflict, the human's explicit
  request for one output wins, for that output only. Meaning comes next: no
  rule may cost information, a hedge or a caveat, or add a fact. The reader
  comes third: the named reader follows the text without decoding a code, an
  identifier or a private term. The reader is the human, unless the text is
  for a model or a document declares another reader. The skill's rules come
  fourth, so a sentence rule yields when it would make the text harder for its
  reader. House style decides the rest.
- **Keep meaning before a rule.** First look for wording that keeps both the
  rule and the meaning. Depart from the rule only when no such wording exists,
  and mark the departure.
- **Keep each hedge.** "May", "might" and "could" stay when the claim is
  uncertain.
- **Spell in British English,** with the -ise forms. Code, identifiers and
  quoted text keep their own spelling.
- **Keep the limits.** An instruction has 20 words at most, and a description
  has 25. A note in a procedure is a description. A paragraph has 6 sentences
  at most, and a list item, a table cell or a heading is not a paragraph.
- **Apply the core rules,** as the core table of `SKILL.md` gives them. Judge
  the rules at level `none` by reading. Judge each advisory finding by reading
  too, because the checker finds it by word shape.
- **Read a reference file when the task needs it.** Read `safety.md` before a
  warning, and before a text that proposes or reports a step that deletes,
  overwrites or publishes. Read `practices.md` before instructions for a model.
  Read `decision-requests.md` before asking the human to choose between
  options.
- **State a thing plainly before its identifier.** In text for the human, the
  agent says in plain words what a thing is. An identifier follows only as a
  pointer that the reader can find or type. The test deletes every identifier,
  and the text keeps its meaning. The checker reports candidates at the
  advisory level, so the agent judges each by reading.
- **Give an instruction for a model in positive form.** In text for a model,
  an instruction says what to do. A prohibition that must stay follows the
  positive action. Text for a person keeps the direct "Do not" before a
  danger.
- **Order a decision request.** The agent states the decision, places it in
  what the reader knows, and says what blocks the work. It describes each
  option in the same parts, recommends one with reasons, and says when each
  other option is better. It ends with one request to choose. When a spec or a
  decision record will hold the decision, the request asks for one more
  sentence. In it, the reader says what the choice changes.
- **Mark each exception.** An output that the human asked for in another form
  carries an `exempt` marker. A departure carries a `depart` marker that names
  its rules and a reason. "The markers" below gives the effect of each marker.
- **Run the checker on four texts.** They are a commit message, the text of a
  pull request or an issue, and a long code comment. The fourth is a prose file
  that a shell command wrote. The agent also reads the text, because the checker cannot
  judge word choice.
- **Act on the document gate.** Fix each finding that the gate reports, or mark
  a justified departure, before the work ends. When no gate message came in the
  session, run the checker on each prose file that the agent writes.
- **Write each reply by the rules.** Nothing checks a reply before the human
  sees it, so the agent applies the rules as it composes the reply.
- **Act on a refused question.** When the question check refuses a question,
  ask it again in plain words. Describe each option by what it does and what
  it changes for the human.
- **Act on a held turn.** When the stop holds the turn, send the human a short
  plain correction at once. State what each code names, and give a code after
  that only as a pointer.
- **Convert an existing document before an edit.** A prose document that the
  agent edits must follow the rules first. The agent first runs the checker on
  the whole document. When the check is clean, or a departure accepts each
  finding, the agent makes the edit with no conversion. This check covers only
  the rules that the checker tests. Otherwise it converts
  the document whole, and lands the conversion as its own change before the
  edit. A document of more than 3,000 prose words, or with more than 60 hard
  findings, converts in part. The agent converts the sections that the edit
  touches, and puts each other section in a `pending` region.
- **Land the conversion first.** Under jj, the agent uses `jj split`, and under
  Git, `git commit` with the document as its path. In a Grove session, the
  conversion is a separate commit before the commit of the task. A session
  that creates no commits stops after it converts a document in step 2 or
  step 3. It asks the human to land the conversion as its own change, or to
  let the agent land it. The agent makes the edit after the conversion lands.
  After a clean check, the agent makes the edit at once.
- **Convert adapted upstream prose.** Upstream prose that a project adapts as
  its own converts like any other text. It keeps its licence notice, and its
  provenance comment says "adapted" and keeps the name of the upstream commit.
- **Obey the switch.** When the human asks, the agent creates or deletes the
  off file. When the human turns the switch off, the agent stops applying the
  rules in that session too.

### What the agent must not do

- Cost information, a hedge or a caveat for a rule, or add a fact.
- Convert the texts that never convert. They are licences and legal notices,
  and copies that a tool installs and replaces. They are also quotations,
  released history, generated files and historical records such as finished
  task files. A
  quotation or released history inside a checked file goes in an
  `off` region.
- Treat a warning in a reply as a request to the human. The safety rules govern
  the words of a warning. The human's instructions and the permissions of the
  harness decide whether the agent may run a step.
- Put a warning, an order or a requirement inside a note.
- Label a step that is safe or easy to undo.
- Use a semicolon, a contraction, a Latin abbreviation or a gendered pronoun
  for a person whose gender is unknown. Never guess a gender from a name.
- Point a pronoun at another pronoun.

### What the agent is free to do

- Depart from a rule, with a marker, when no wording keeps both the rule and
  the meaning.
- Use the passive voice when the actor is unknown or not important.
- Use the present perfect when the link to now is the point.
- Let a recommendation of `practices.md` yield when it would cost meaning.
- Use the warning levels of the project style or a template, and its form for
  a label.
- Use "must" for a limit that a result has to meet, and in safety text.
- Join two actions in one step when they happen at the same time.
- Add a second sentence to a step. That sentence gives a limit or explains
  the step. `sentences.md`, in the second half, allows the same sentence.
- Keep the sense that a field gives a word, such as "a thread waits on a lock".

### The markers

A marker is an HTML comment of the form `tc: VERB [RULES] because REASON`.
`SKILL.md`, section "Markers", states the effects below, and `analyse` in the
checker carries them out.

- **`exempt`.** In a document, the checker skips the whole document. It
  reports no finding, not even for an invalid marker, and counts no word. In
  a reply, the reply log still scores the reply, and it marks the record as
  exempt.
- **`depart`.** The marker names one or more rules and gives a reason. It
  accepts only the findings of those rules, and only in one block. That block
  holds the marker, or it is the next block when the marker is alone on its
  line. A block is a paragraph, a list item, a table row or a heading. The
  rule `marker` cannot take a departure. A departure with no block to apply to
  is invalid.
- **`off` and `pending`.** Each opens a region that ends at the next `on`, or
  at the end of the file. The checker reads no line inside the region. A
  region cannot open while another region is open. The checker counts the
  `pending` regions in its result.
- **`on`.** It takes no rules and no reason, and it closes the open region.
  An `on` with no open region is invalid.
- **An invalid marker.** A marker without a needed reason, with an unknown
  verb or rule, or with no region to close is a hard `marker` finding. It does
  not apply.
- **In a reply.** Only `exempt` has an effect. The checker ignores every other
  marker in a reply, whether it is valid or not.

### The always-on files

- **The instruction.** `always-on/instruction.md` states the scope, the order
  of precedence with the reader as its item 3, and the two markers. A
  departure there carries its condition: no wording keeps both a rule and the
  meaning. Four reader lines follow. A text is for its named reader and
  reasons in plain words. It starts from what the reader knows and what
  changes for them. A mechanism gets a concrete, physical description before
  its name. Before a decision request, the agent checks that the reader can
  say what each option changes.
- **The rest of the instruction.** The core rules follow in short form, with
  `coded-reference` and `positive-instruction`. The last paragraph says that
  the agent checks each prose document after each write. If the gate sent no
  message in the session, the agent runs the checker itself. The skill holds
  the other rules. The instruction states facts about the session, not
  commands. The first reader line reaches text for a model too, so it is
  wider than `coded-reference`, which covers text for the human. The
  instruction holds about 2,600 characters, and the spec's budget is 3,000.
- **The reminder.** `always-on/reminder.md` is one line. It says that the
  session writes by the skill, within its order of precedence.

### The reference files of this half

Each file restates one section of Part 1 of the standard, and the checker
enforces none of their rules except `long-sentence` and `long-paragraph`.

- **`decision-requests.md`.** It restates no section of the standard. It gives
  the order of a decision request, as "Order a decision request" above
  states. It also asks the agent to describe each mechanism in concrete words
  before its name. Each option takes a name for what it does, not a code
  alone.
- **`practices.md`, section 9.** When a word swap fails, the agent tests the
  sentence with three questions and rebuilds it. A word of position, motion,
  sight or the body keeps its physical sense. The same job gets the same
  wording, also across sections and repeated reports. A pronoun or "this"
  points to one thing, and "this" takes a noun. The agent keeps "that" after a
  verb that introduces a clause, and rewrites a "with" that has two readings.
  The file also covers Latin abbreviations, false friends, the possessive and
  neutral words for people. Its first three identifiers restate rules, and the
  others restate recommendations, which are advice. The file also holds the
  skill's own rule `positive-instruction`, which restates nothing of the
  standard.
- **`safety.md`, section 7.** A warning starts with a label. "Warning" marks
  harm that cannot be undone, or harm to people or to the property of others.
  "Caution" marks damage that someone can undo. The first words give the
  action that prevents the harm, or its condition. A safe action follows in a
  sentence that starts with "Instead". Then the warning says what suffers, the
  result and, where the reader needs it, whether the harm can be undone. The
  whole warning, with its label, its order and its risk, goes before the
  step. In a reply, it goes above the command. In a procedure, it goes inside
  the numbered step, before the command of the step. A sentence after the
  command can explain the command, but it does not replace the risk in the
  warning. A prompt that limits the work of another model first gives the
  action that the model takes. Then it lists each forbidden action as a
  warning with its reason. A procedure or a document that the model writes
  for a person keeps the whole warning before each step. Each sentence of
  safety text has 20 words at most.
- **`safety.md`, after the step.** The agent reports two kinds of step after
  it takes them. One cannot be undone. The other deletes, overwrites, migrates
  or publishes. It reports in a description. It gives
  what it did, what changed, whether the change can be undone, and, if it can,
  how.
- **`procedures.md`, section 5.** A step is a command, with one action, and
  the steps carry numbers or letters. A step that carries a risk holds its
  whole warning, before its command. "Must" stays only for a limit that a
  result has to meet, and for safety text. A note gives background only. A
  condition comes first, and a comma ends it. A long step splits into its
  actions, or into its setting and its action.
- **`descriptions.md`, section 6.** A paragraph has one topic, named in its
  first sentence, and the first sentences together give the outline. Each
  sentence adds one fact and builds on the sentence before it. One word names
  one thing in every sentence. A long sentence splits where the subject
  changes.

### The hooks

The scripts are code, outside the writing rules. This section records their
behaviour, because the always-on layers depend on it.

- **The declaration.** The front matter of `SKILL.md` declares a handler for
  seven events of Ravel's skill form. They are the start of a session or of a
  delegate, a prompt, a write, a question, a reply and the reply of a delegate.
  Each handler runs `scripts/tc-hook`. The prompt handler has a timeout of 5,000 ms,
  and the write handler has one of 15,000 ms.
- **The guard.** `scripts/tc-hook` finds `python3` on the path or in three
  fixed places. It runs `scripts/tc_hook.py` with the options that ignore the
  user's modules and write no bytecode. It discards errors, and it exits with
  status 0 on every path, so a failed hook never blocks a turn.
- **The core.** `scripts/tc_hook.py` first looks for the off file, and does
  nothing when it exists. It reads the hook object of the form, version 1, from
  standard input. It prints at most one JSON object. The object adds context,
  or at a question or a reply it blocks with a message for the model.
- **At a start.** At the start of a session or a delegate, the core writes a
  start record to the reply log. It returns the text of the instruction.
- **At a prompt.** The core returns the text of the reminder.
- **At a write.** The core runs the checker on each written prose file, in
  `auto` mode, and keeps the hard findings. Its message lists at most 10
  findings in at most 1,500 characters. It ends with an order to fix them or
  mark a departure, and to convert an unconverted document first. A file
  with no finding gets no message.
- **The diagram labels.** The gate also reads a file whose name ends in `.d2`,
  `.mmd` or `.mermaid`, and each fenced `d2` or `mermaid` block of a prose
  file. It reads only the text of the boxes and the arrows. A box shows its
  label, or its key when it has no label. A D2 box can show the label of a
  class that it applies. A Mermaid state shows its name, unless a description
  or an alias replaces it. Each task handle and option code
  there is a finding, and the message asks for plain words. A symbol and a code
  span do not count.
- **What the gate skips.** The gate skips a file over 1,000,000 bytes and a
  file that is not UTF-8. It skips a file that is neither a prose file nor a
  diagram source. It skips a file in a temporary directory, or inside `.git`, `.jj`,
  `LICENSES`, `vendor`, `third_party` or `node_modules`. It also skips a licence
  file, a finished Grove task file, and a file with a mark of generation in its
  first five lines.
- **At a question.** The core reads the question, its header, and each
  option's label, description and preview. It counts task handles and option
  codes, masked as in a reply. A symbol and a code span do not count. One
  finding refuses the question, and the message lists up to 10 findings. It
  asks for the question again in plain words.
- **At a reply.** The core scores each text of the turn with the checker, and
  it appends one reply record for each text. When Ravel cannot read the texts,
  it scores the reply alone. A text of code alone gets a record with 0
  words. Only an empty text writes no record, because the human sees nothing.
- **At the stop.** Over all the texts of the turn, the core counts task
  handles, option codes and symbols. It counts a code span from its second
  appearance with the same text. A text with an `exempt` marker does not count.
  With 3 or more, the core holds the end of the turn, and its message asks for
  a plain correction at once. Ravel lets one block act in each turn. A
  delegate's reply is logged as one text, and it never blocks.
- **The reply log.** The log has one file for each session, under `sessions/`
  in the state directory. A delegate writes into the file of its parent. A
  reply record holds counts, not text. They are the words, the hard and the
  advisory findings, the hard findings for each 100 words, and a count for each
  rule. The record also holds the exempt flag, the position of the text, the
  model and a digest of the checker. The mark `last` names the record of the
  last text of the turn, and `after_block` says whether a block came before the
  text. The log is at version 2. A failure of any kind writes nothing.
- **The state directory.** It is `technical-communication` in
  `$XDG_STATE_HOME`, by default `~/.local/state`. The variable
  `TECHNICAL_COMMUNICATION_STATE_DIR` moves the whole directory, and it is not
  a second switch.

## The second half: the other reference files

This half covers `references/words.md`, `references/noun-clusters.md`,
`references/verbs.md`, `references/sentences.md` and
`references/punctuation.md`. Each file restates one section of Part 1 of
ASD-STE100, and each opens with a table of its identifiers and their ideas.
Most of the rules are at level `none`, so the agent judges them by reading.
The checker enforces eight rules of this half at the hard level. They are
`synonym-rotation`, `marketing-adjective`, `spelling`, `nominalisation`,
`phrasal-verb`, `long-sentence`, `semicolon` and `dangling-conjunction`. It
reports `passive-voice`, `present-perfect` and `coded-reference` at the
advisory level, and it never fails a check on them.

### Words: `words.md`, section 1

- **Choose the plain word.** Between two words with the same meaning, the
  agent chooses the word that more readers know at once. A plain word that
  says less is no gain, so the exact word stays when only it carries the
  meaning.
- **Use a word in one sense.** A word has one sense in a text, the sense that
  the reader expects first. A word that the text restricts keeps that
  restriction. A word with a defined sense in the project keeps it in every
  text of the project.
- **Keep the job of a word.** A noun stays a noun, and a verb stays a verb. A
  word that the field uses in both jobs, such as "commit", takes each job in
  the sense of the field. A past participle can serve as an adjective.
- **Admit a rare word only as a domain term.** A domain term names a thing or
  a process of the reader's field or of the project. It is the name that the
  field or the project uses, and the text uses it in that sense only. The
  words of a project's glossary or context file are its domain terms, and the
  agent reads that file first.
- **Prefer a more explicit word to a defined term, in text that a person
  reads.** Such text includes replies, documents and skill files. An explicit
  word is a word or a short phrase that the reader already knows. When a
  project term or an invented term is unclear, the agent replaces it with a
  more explicit word. It does not add a definition. The test puts the
  explicit word in the term's place. An invented term stays only when no
  explicit word does its job, and the project records the reason, such as in
  its glossary. A kept term gets a plain explanation and an everyday example
  at its first use. A name that the field uses and the reader knows is an
  explicit word.
- **Keep the glossary's terms in text that only a model reads.** There a
  project term can stay as the glossary defines it. The agent defines it at
  its first use when the model may not know it.
- **State a thing plainly before its identifier.** `coded-reference` sits
  beside `domain-terms`, and the first half states it.
- **Prefer the exact common name.** The name of the field wins over a
  description of the thing. A common word wins over a rare word that says the
  same thing as exactly. An ordinary word with a narrower domain sense takes
  only that sense in a text.
- **Invent no word or form.** The agent adds no suffix to make a new word,
  and irregular verbs keep their forms. A comparative or superlative form
  serves only a word that has one. A word that the field uses, and a name
  that the project gives to its own command, tool or type, are domain terms.
- **Keep a new name short.** A name that the agent makes for a thing with no
  name in the field has three words at most. An adjective joins it only when
  it tells two things apart. When a path, a number, a label or an earlier
  step identifies the thing, the bare noun is enough.
- **Use no slang.** The agent uses no slang, regional word, private jargon,
  idiom or figure of speech, even when a team uses it. Shorthand that depends
  on a past conversation fails too. The test is the size of the audience: a
  term that the whole field knows and the docs define is not jargon.
- **Name one thing with one word.** One word names one thing or one action in
  the whole text. Among synonyms, the word that the code uses wins. In text
  that a person reads, the preference for a more explicit word comes first. An
  unclear word of the code gives way to a more explicit word, which the text
  then uses every time. Two words for two different things stay, and the text
  makes the difference clear. A quotation and an identifier keep their own
  words.
- **Admit a domain verb by three tests.** The field names the process with
  this verb. No common verb says the same thing as exactly. The text uses the
  verb as a verb, in its domain sense. Business or fashion verbs, such as
  "leverage", and soft phrasal verbs never pass. The name of a command is
  code, but a verb of prose is subject to the tests.
- **Admit a project verb by four conditions.** The glossary or context file
  of the project defines it for a process of the project. The text uses it in
  that sense only, and as a verb. A document for readers outside the project
  defines it at its first use, or links to its definition. In text that a
  person reads, no more explicit word does the job of the verb. When the
  glossary has no verb for a process, the agent writes plain words and
  invents no verb. A project verb that is also an ordinary word keeps one meaning.
- **Delete a sales word, or give its measurement.** The rule covers an
  intensifier without a number, and the agent's praise of its own work.
- **Spell in British English.** A user-interface string that the text quotes
  in American spelling stays as it is.

The checker knows ten groups of verbs that models rotate, such as "start",
"launch" and "begin". In each group it keeps the first member that the text
uses, and flags the first use of each later member. It knows no nouns. It
finds a short list of sales words and the American spellings.

For `coded-reference`, the checker finds three patterns in prose outside code
font: task handles, option codes and symbols. A symbol has one underscore or
more, and its parts may hold digits. In a reply, it also counts each code
span. It reports each candidate at the advisory level, so no candidate fails
a check, and the document gate does not show it. The reply log counts it
beside the other rules.

### Noun clusters: `noun-clusters.md`, section 2

- **Limit a cluster to three words.** A cluster is a run of nouns and
  adjectives that works as one noun, and its last word is the head noun. A
  hyphenated unit counts as one word. The agent unpacks a longer cluster with
  a preposition or a verb, so that each part has three words or fewer. It also
  unpacks a shorter cluster with two readings.
- **Shorten a long official name after its first use.** The name stays as it
  is, and its first use gives it in full with a short form of three words or
  fewer. When the reader cannot tell what the name means, the text says it.
  After that, the text uses only the short form.
- **Use an abbreviation with care.** An abbreviation can be the short form
  when it comes from the documents of the project or the field. The first use
  gives the full name. The agent invents no abbreviation unless it defines it
  where it first appears. A name of three words or fewer stays as it is. An
  abbreviation that the whole field knows, such as "API", needs no
  definition, and one that only a team knows is slang.
- **Join a unit with a hyphen only for a true link.** When the agent is not
  sure that the words form one unit, it unpacks the cluster. A hyphenated
  unit has two parts, and rarely three. No chain of hyphens makes a long
  cluster look short. A clear cluster of three words or fewer takes no
  hyphen. A name keeps the hyphens that the field or the project gives it.

### Verbs: `verbs.md`, section 3

- **Use the simple forms.** The simple present gives a fact or a state, and
  the simple past gives an event. "Will" with the base form gives the future,
  and the base form gives a command. A past participle can be an adjective.
  The agent uses no progressive, no past perfect and no chain of auxiliaries.
  "Can", "must" and "will" take the base form, so "can be run" becomes "you
  can run". A hedge is not a fault of tense.
- **Use the present perfect only for a link to now.** A finished event takes
  the simple past, and a state that holds now takes the simple present. The
  perfect stays when the link to now is the point of the sentence. The
  checker flags "has", "have" or "had" with a participle. It skips a modal
  hedge, such as "may have failed".
- **Use a participle adjective for a state.** A participle adjective names
  the condition of a thing, with no actor in view. A participle for an event
  is a passive, and the agent names the actor. The participle is one that
  readers know as an adjective. When the agent judges that a flagged sentence
  gives a condition, it accepts the false alarm.
- **Do not use an "-ing" word as a verb or to start a clause.** The agent
  writes the simple tense or a second sentence. After a preposition, it
  writes a clause, such as "Before you run the tests". An "-ing" word can be a
  domain noun, or a modifier in a domain noun such as "logging library".
  Words that end in "-ing" and are not verb forms, such as "string", stay.
- **Name the actor.** When the text can say who or what acts, the agent
  rewrites a passive. It uses the imperative in a procedure, "you" when the
  reader acts, and "I" in a report of its own work. Otherwise it moves the
  actor to the front. A passive with an auxiliary becomes an imperative in a
  procedure. In a description, it names the actor with "must" or "can". The
  passive stays only when the actor is unknown or does not matter, and the
  agent never invents an actor.
- **Name an action with a verb.** A noun made from a verb, with a weak verb
  beside it, becomes the verb. A noun for an action as the subject is the
  same fault. A noun that names a thing stays. A verb that the field does not
  use is not better than the noun. The checker finds one pattern, such as
  "perform an analysis", and the agent reads for the other weak verbs.
- **Replace a soft phrasal verb with one plain verb.** The checker finds a
  short list, such as "spin up". A phrasal verb that the field uses, such as
  "roll back", stays when it passes the tests for a domain verb. Any other
  phrasal verb becomes one verb when one verb says the same thing.

### Sentences: `sentences.md`, section 4

- **Put each article where it belongs.** "The", "a" or "an" stands before a
  noun for one particular thing, or for one of several. "This" or "these"
  points to a thing that the text named just before. A noun for a whole kind,
  an abstract noun and a noun before an identifier, as in "ticket 4821", take
  no article. When an adjective does not cover every noun of a series, the
  article repeats. A long series needs only its first article, and a short
  series repeats it.
- **Write whole sentences.** Each sentence names its actor and has its verb,
  and each noun has its article. The agent writes no contraction. A heading,
  a table cell and a list label can be a noun phrase. A short commit subject
  in the imperative is a full instruction.
- **Say what happens.** A sentence names the actor, the action and, where it
  matters, the value. When the agent does not know the value, it states the
  direction or says that the value is not known. It never adds a number to
  make a sentence concrete.
- **Give one idea to a sentence.** A second subject gets its own sentence, and
  the text names it again.
- **Keep the limits, and shorten by cutting.** An instruction has 20 words at
  most, and a description has 25. Safety text follows the limit of an
  instruction. The agent cuts a long sentence where the idea changes, and it
  drops no words to shorten it.
- **Connect related sentences.** Related sentences are adjacent, and one
  connector at the start of a sentence says how they relate. No semicolon
  joins two sentences. In a procedure, one sentence after a step can explain
  the step. Neither this file nor `procedures.md` sets a condition for it.
- **Use a list for three or more items, or for several steps.** Each item
  completes the lead-in, and the items are at one level and of one type of
  text. In text for a model, each item of a list of instructions says what to
  do. A needed prohibition follows the action in its item. In text for a
  person, each item of a list of prohibitions starts with "Do not". All items
  have one marker: numbers or letters when the order matters, and bullets
  when it does not. Each item starts with a capital letter, and no item ends
  with a comma or a semicolon. The lead-in is a full sentence that ends with
  a colon. A full sentence ends with a full stop. A fragment has no end mark,
  except the last item, which ends with a full stop.
- **End no list item with "and" or "or".**

The checker treats an item of an ordered list as an instruction. It treats an
unordered item as an instruction only when the item starts with a command
verb.

### Punctuation and the count: `punctuation.md`, section 8

- **Use parentheses for four kinds of information only.** The first is a
  gloss or a substitute, and the second is an abbreviation after the full
  name. The third is a label or a pointer. The fourth is a singular and a
  plural at once, as in "the file(s)". When that last form
  is unclear, the agent writes "one or more files". A parenthesis that needs
  more than a few words becomes a sentence. No parenthesis holds another, or
  hides a hedge, a joke or a second point.
- **Join a compound with a hyphen.** A hyphen joins the words of a modifier
  before a noun, and a prefix before a word that starts with a vowel. The
  prefix takes the hyphen when the joined word would repeat a vowel or could
  be misread. A hyphen also joins a number in words, and a verb that the
  field writes with a hyphen. The agent makes no new hyphenated verb.
- **Do not use the other hyphens.** An adverb that ends in "-ly" takes no
  hyphen, and a pair that is clear alone takes none. A hyphen is never a
  dash, and the two ideas of a dash become two sentences.
- **Use no semicolon.** A full stop replaces it. When the second sentence
  gives a result or a reason, a connector shows the link. A semicolon never
  separates the items of a list. The checker reports it in any prose, a
  heading, a table cell and a list item included. It does not read a code
  block, or a code span or a quotation that starts and ends on one source
  line.
- **Count words in one way.** The checker counts this way, and the agent
  counts in the same way by hand. A word is a token with at least one letter
  or digit. A hyphenated compound is one word. A code span and text in double
  quotation marks count nothing. A number and its unit are two words. Words
  in parentheses count in their sentence. A list lead-in ends at its colon,
  and each list item and each table cell has its own count.
- **Know the one limit of the checker.** The checker reads one source line
  at a time. It masks a code span or a quotation only when it starts and
  ends on one line. A line break inside one makes the checker count its
  words and read them for the hard rules. Quoted text still counts nothing
  by the rule. The checker reads nothing in an `off` region, where
  `SKILL.md` puts a quotation inside a checked file. The snapshot stated no
  such limit. The integration `tc-references-k125` added it, because the
  checker's code shows it.
- **Apply the limits to sentences, not to texts.** A reply or a document has
  no word limit, and the agent never deletes a needed fact to meet a count.

The reply log counts the words of each reply in the same way. Its field
`words` holds the prose words, and code and quoted text add none, within the
same limit for a line break. Its field
`per_100` is the hard findings times 100, divided by `words`, rounded to one
decimal place. A reply with no prose words gets a record with 0 words and a
`per_100` of 0.0. The file tells the
reader to read `per_100` beside `words`, because a short reply with one
finding gives a high value.

### What the agent is free to do in this half

- Keep the exact word when a plainer word would say less.
- Use a domain noun or a domain verb in the job and the sense of the field.
- Use a project verb that meets the four conditions.
- Use an "-ing" word as a domain noun, or as a modifier in a domain noun.
- Use a participle adjective for a state.
- Use a phrasal verb of the field that passes the tests for a domain verb.
- Use an abbreviation that the whole field knows without a definition.
- Write a long reply or a long document, with short sentences.

### Open points of this half

- `sentences.md` restates rules 4.1 to 4.5 and has no coverage table. The
  other four files of this half each have one.
