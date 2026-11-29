# technical-communication: intended semantics

This record states what the writing skill `technical-communication` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is the model that applies the skill. A review compares each cleanup
of the skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The record describes the skill after the cleanup of its first half. The
proposals for the skill are in `proposals.md` beside this record, and the
record does not describe them.

## Sources

- **The original text.** The snapshot commit `bfe85a9e` on `main` holds it, at
  `packs/writing/plugins/writing/craft/technical-communication/`. That commit
  holds the trunk of the WritingSkills repository at commit `c15934c3`,
  unchanged.
- **Grove.** Grove's authors wrote the skill in Grove, and WritingSkills took it
  from there. The pack's `plugins/writing/PROVENANCE.md` names Grove commit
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
  rule may cost information, a hedge or a caveat, or add a fact. The skill's
  rules come third, and house style decides the rest.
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
  overwrites or publishes.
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
- **Convert an existing document before an edit.** A prose document that the
  agent edits must follow the rules first. The agent first runs the checker on
  the whole document. When the check is clean, or a departure accepts each
  finding, the agent makes the edit with no conversion. Otherwise it converts
  the document whole, and lands the conversion as its own change before the
  edit. A document of more than 3,000 prose words, or with more than 60 hard
  findings, converts in part. The agent converts the sections that the edit
  touches, and puts each other section in a `pending` region.
- **Land the conversion first.** Under jj, the agent uses `jj split`, and under
  Git, `git commit` with the document as its path. In a Grove session, the
  conversion is a separate commit before the commit of the task. In a session
  that creates no commits, the agent converts the document, stops, and asks
  the human to land the conversion or to allow it. The text leaves open
  whether this stop also applies after a clean check, and what "allow it"
  permits. `proposals.md` puts both questions to the owner.
- **Obey the switch.** When the human asks, the agent creates or deletes the
  off file. When the human turns the switch off, the agent stops applying the
  rules in that session too.

### What the agent must not do

- Cost information, a hedge or a caveat for a rule, or add a fact.
- Convert the texts that never convert. They are licences and legal notices,
  vendored or upstream text, quotations, released history, generated files and
  historical records such as finished task files. A quotation or released history inside a checked file goes in an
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
- Add a second sentence to a step "when the result of the action follows at
  once", in the words of `procedures.md`. That sentence gives a limit or
  explains the step. The meaning of the condition is unclear, and the cleanup
  kept it unchanged. `sentences.md`, in the second half, allows an explanatory
  sentence after a step with no condition. `proposals.md` puts the choice to
  the owner.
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
  of precedence, the two markers and the core rules in short form. It also
  says that the agent checks each prose document after each write, and runs the
  checker itself where no gate runs. The skill holds the other rules. The
  instruction states no rule that `SKILL.md` lacks. Two of its short forms
  leave out a condition that `SKILL.md` states. A departure there needs only
  to keep the meaning, and "where no gate runs" names no scope. `SKILL.md`
  adds that no wording keeps both the rule and the meaning, and it tests for
  a session with no gate message. `proposals.md` holds a proposal for each.
- **The reminder.** `always-on/reminder.md` is one line. It says that the
  session writes by the skill, within its order of precedence.

### The reference files of this half

Each file restates one section of Part 1 of the standard, and the checker
enforces none of their rules except `long-sentence` and `long-paragraph`.

- **`practices.md`, section 9.** When a word swap fails, the agent tests the
  sentence with three questions and rebuilds it. A word of position, motion,
  sight or the body keeps its physical sense. The same job gets the same
  wording, also across sections and repeated reports. A pronoun or "this"
  points to one thing, and "this" takes a noun. The agent keeps "that" after a
  verb that introduces a clause, and rewrites a "with" that has two readings.
  The file also covers Latin abbreviations, false friends, the possessive and
  neutral words for people. Its first three identifiers restate rules, and the
  others restate recommendations, which are advice.
- **`safety.md`, section 7.** A warning starts with a label. "Warning" marks
  harm that cannot be undone, or harm to people or to the property of others.
  "Caution" marks damage that someone can undo. The first words give the
  action that prevents the harm, or its condition. A safe action follows in a
  sentence that starts with "Instead". Then the warning says what suffers, the
  result and, where the reader needs it, whether the harm can be undone. The
  warning goes before the step: above the command in a reply, or inside the
  numbered step. A prompt for another model lists each forbidden action as a
  warning with its reason. Each sentence of safety text has 20 words at most.
- **`safety.md`, after the step.** When the agent already took a step that
  cannot be undone, it says so in a description. It gives what it did, what
  changed, whether the change can be undone, and how to undo it. The text
  contradicts itself here, and `proposals.md` holds the proposal.
- **`procedures.md`, section 5.** A step is a command, with one action, and
  the steps carry numbers or letters. "Must" stays only for a limit that a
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
  six events of Ravel's skill form. They are the start of a session, the start
  of a delegate, a prompt, a write, a reply and the reply of a delegate. Each
  handler runs `scripts/tc-hook`. The prompt handler has a timeout of 5,000 ms,
  and the write handler has one of 15,000 ms.
- **The guard.** `scripts/tc-hook` finds `python3` on the path or in three
  fixed places. It runs `scripts/tc_hook.py` with the options that ignore the
  user's modules and write no bytecode. It discards errors, and it exits with
  status 0 on every path, so a failed hook never blocks a turn.
- **The core.** `scripts/tc_hook.py` first looks for the off file, and does
  nothing when it exists. It reads the hook object of the form, version 1, from
  standard input. It prints at most one JSON object, and only when it adds
  context.
- **At a start.** At the start of a session or a delegate, the core writes a
  start record to the reply log. It returns the text of the instruction.
- **At a prompt.** The core returns the text of the reminder.
- **At a write.** The core runs the checker on each written prose file, in
  `auto` mode, and keeps the hard findings. Its message lists at most 10
  findings in at most 1,500 characters. It ends with an order to fix them or
  mark a departure, and to convert an unconverted document first. A file
  with no hard finding gets no message.
- **What the gate skips.** The gate skips a file over 1,000,000 bytes, a file
  that is not UTF-8, and a file whose name does not end in `.md`, `.markdown` or
  `.txt`. It skips a file in a temporary directory, or inside `.git`, `.jj`,
  `LICENSES`, `vendor`, `third_party` or `node_modules`. It also skips a licence
  file, a finished Grove task file, and a file with a mark of generation in its
  first five lines.
- **At a reply.** The core scores the reply with the checker, and it appends a
  reply record to the log. It returns nothing, so no finding reaches the model.
  A reply with no prose words writes no record.
- **The reply log.** The log has one file for each session, under `sessions/`
  in the state directory. A delegate writes into the file of its parent. A
  reply record holds counts, not text. They are the words, the hard and the
  advisory findings, the hard findings for each 100 words, and a count for each
  rule. The record also holds the exempt flag, the position of the reply, the
  model and a digest of the checker. A failure of any kind writes nothing.
- **The state directory.** It is `technical-communication` in
  `$XDG_STATE_HOME`, by default `~/.local/state`. The variable
  `TECHNICAL_COMMUNICATION_STATE_DIR` moves the whole directory, and it is not
  a second switch.

## The second half: the other reference files

The cleanup of the second half, `tc-references-k76`, writes this section. It
covers `references/words.md`, `references/noun-clusters.md`,
`references/verbs.md`, `references/sentences.md` and
`references/punctuation.md`. Until that leaf writes it, this section holds no
record.
