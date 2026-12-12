---
name: writing-in-controlled-english
description: Controlled-English writing rules, modelled on ASD-STE100, for all natural language a model writes. Use when the always-on writing-in-controlled-english instruction is in context, or when the human asks for controlled English.
harnesses: [any]
hooks:
  session-start:
    run: [scripts/tc-hook]
  delegate-start:
    run: [scripts/tc-hook]
  prompt:
    run: [scripts/tc-hook]
    timeoutMs: 5000
  after-write:
    run: [scripts/tc-hook]
    timeoutMs: 15000
  question:
    run: [scripts/tc-hook]
  reply:
    run: [scripts/tc-hook]
  delegate-reply:
    run: [scripts/tc-hook]
---

# writing-in-controlled-english

This skill keeps everything that a model writes in natural language short, plain
and exact. A session applies it when the always-on instruction is in its context,
or when the human asks for controlled English.

The skill takes ASD-STE100 as its model. ASD-STE100, also called Simplified
Technical English, is a standard of controlled English. Its rules limit words and
sentence forms, so that a technical text has one reading. This skill claims no
conformance with that standard, and it ships no dictionary. Its rules are in this
skill's own words.

A script, the checker, tests the rules that it can test without a dictionary.
Hooks put the rules in front of the model in each session. "The always-on layers"
and "The checker" below describe both.

The rules aim at one result: the reader understands the text on the first read,
and cannot read it in two ways. A text is complete when it has one meaning. It need
not be the shortest text possible.

## Scope

The skill governs these texts:

- Replies to the human.
- Documents for people: READMEs, docs, ADRs, specs, changelogs, and the text of
  commit messages, pull requests and issues.
- Code comments.
- Text for other models: subagent prompts, skill files, instruction files such as
  `AGENTS.md`, and task files.

These are outside the skill, because they are not prose:

- Code, commands and tool output.
- Quoted material.
- File names and identifiers.
- Markdown formatting. House style governs it, and the rules govern the words
  inside it.
- The private reasoning of the model.

## Precedence

When rules conflict, this order decides. The highest item wins.

1. **The human's explicit request** for one output. It wins for that output only.
2. **Meaning.** No rule may cost information, a hedge or a caveat, or add a fact. First
   look for wording that keeps both the rule and the meaning. Depart from the rule
   only when no such wording exists.
3. **The reader.** The named reader follows the text without decoding it. To
   decode is to translate a code, an identifier or a private term into its
   meaning. The reader is the human, unless the text is for a model or a
   document declares another reader.
4. **This skill's rules** for words and sentences.
5. **House style:** the project style guide, document templates, commit
   conventions and the output style in use. It governs what the rules leave alone.
   Examples are formatting, what to explain, and which units and abbreviations to use.

A hedge is content. The words "may", "might" and "could" stay when the claim is
uncertain.

## Spelling

Spelling is British, with the -ise forms: "organise", "behaviour", "colour",
"centre", "cancelled", "modelling". Code, identifiers and quoted text keep their
own spelling. The checker reports an American form as `spelling`.

## Text types and limits

Each sentence is an instruction or a description.

| Type | What it is | Sentence limit |
|---|---|---|
| Instruction | A command to the reader or to another model | 20 words |
| Description | Everything else, including a note in a procedure | 25 words |

- A paragraph has 6 sentences at most. A list item, a table cell and a heading
  are not paragraphs.
- The checker reads a commit message as a description. Its subject is a short label.
- By default, the checker decides the type of each sentence. This default is its
  `auto` mode. In it, the checker reads a sentence as an instruction in two
  cases. The sentence is in an ordered list, or it starts with a command verb.
  The checker skips a leading "if", "when", "before", "after" or "once" clause
  first.

## Core rules

Each rule has one identifier. The checker uses the same identifier when it enforces
the rule. A hard finding fails the check. An advisory finding never fails it. The
checker does not test a rule at level `none`, so judge that rule by reading.

| Identifier | Level | The rule |
|---|---|---|
| `long-sentence` | hard | An instruction has 20 words at most. A description has 25 |
| `long-paragraph` | hard | A paragraph has 6 sentences at most |
| `one-idea-per-sentence` | none | A sentence has one subject and one point |
| `one-action-per-step` | none | A step names one action. Two actions share a step only when they happen at once |
| `imperative-steps` | none | A step is a command, not a passive or a "should" |
| `condition-first` | none | The condition comes first, then a comma, then the command |
| `full-words` | none | Write whole sentences, and spell out "do not" and "cannot" |
| `passive-voice` | advisory | Name the actor. Use the passive only when the actor is unknown or not important |
| `present-perfect` | advisory | Use the simple past or present, unless the link to now is the point |
| `nominalisation` | hard | Use the verb. Write "analyse", not "perform an analysis" |
| `phrasal-verb` | hard | Use one plain verb instead of a soft phrasal verb. Write "start", not "spin up" |
| `marketing-adjective` | hard | Delete the sales word, or give the measurement that supports it |
| `synonym-rotation` | hard | One word for one action, every time |
| `semicolon` | hard | No semicolon. Split the sentence |
| `dangling-conjunction` | hard | No list item ends in "and" or "or" |
| `spelling` | hard | British spelling |
| `marker` | hard | A marker has a valid verb, rules and reason |
| `coded-reference` | advisory | In text for the human, an identifier comes only after the plain statement of what it names |

The checker finds `passive-voice` and `present-perfect` by word shape, not by
grammar, so it gives false alarms. It finds `coded-reference` by pattern, and it
cannot tell whether a plain statement came first. Judge each by reading.

## Rule index

| Rule | Reference file |
|---|---|
| `plain-word`, `one-meaning`, `word-class`, `domain-terms`, `coded-reference`, `no-coined-words`, `short-terms`, `no-slang`, `synonym-rotation`, `domain-verbs`, `marketing-adjective`, `spelling` | `references/words.md` |
| `noun-cluster`, `short-form-after-full`, `hyphen-unit` | `references/noun-clusters.md` |
| `simple-tenses`, `present-perfect`, `participle-adjective`, `ing-forms`, `passive-voice`, `verb-for-action`, `nominalisation`, `phrasal-verb` | `references/verbs.md` |
| `articles`, `full-words`, `say-what-happens`, `one-idea-per-sentence`, `long-sentence`, `connect-sentences`, `vertical-list`, `dangling-conjunction` | `references/sentences.md` |
| `imperative-steps`, `one-action-per-step`, `notes-inform-only`, `condition-first`, `long-sentence` | `references/procedures.md` |
| `paragraph-topic`, `long-paragraph`, `gradual-order`, `repeat-key-terms`, `long-sentence` | `references/descriptions.md` |
| `risk-label`, `command-first`, `state-the-risk` | `references/safety.md` |
| `parentheses`, `hyphen-compound`, `semicolon`, `word-count` | `references/punctuation.md` |
| `rewrite-not-swap`, `literal-sense`, `consistent-wording`, `keep-that`, `with-one-meaning`, `clear-pronoun`, `false-friend`, `no-latin-abbreviation`, `neutral-people`, `possessive-care`, `positive-instruction` | `references/practices.md` |
| `decision-request` | `references/decision-requests.md` |

Read a reference file when the task needs it. Read `references/procedures.md` for steps,
`references/descriptions.md` for explanations, and `references/sentences.md` for lists, articles and
sentence form. Read `references/words.md` to choose a word. Read `references/noun-clusters.md` for a long
run of nouns, and `references/verbs.md` for tenses and voice. Each file restates the rules of
one section of the standard, and it names that section by its number.

Read `references/safety.md` before you write a warning. Read it also before you write a text
that proposes or reports a step that deletes, overwrites or publishes. Read
`references/punctuation.md` for hyphens, parentheses and word counts. Read `references/practices.md` when a
word swap fails or a sentence has two readings. Read it also before you write
instructions for a model. Read `references/decision-requests.md` before you ask the human to
choose between options.

## Markers

A marker is an HTML comment. Rendered Markdown hides it. Its form is:

```text
<!-- tc: VERB [RULES] because REASON -->
```

| Verb | Use | Scope |
|---|---|---|
| `exempt` | The human asked for this output in another form | The checker skips a document. The reply log scores a reply and marks it exempt |
| `depart RULE[,RULE]` | No wording keeps both the rule and the meaning | The block that holds the marker. A marker alone on its line applies to the next block |
| `off` | Text that is not yours to change, such as a quotation or released history | To the next `on`, or to the end of the file |
| `pending` | Text of a large document that the conversion has not reached | To the next `on`, or to the end of the file |
| `on` | Ends the open `off` or `pending` region | It takes no rules and no reason |

A block is a paragraph, a list item, a table row or a heading. A departure accepts
only the findings of the rules that it names. Every marker except `on` needs a
reason. A hard `marker` finding reports a marker without a needed reason, with an
unknown verb or rule, or with no region to close. Such a marker does not apply. In
a reply, only `exempt` has an effect.

## The always-on layers

The always-on layers put the rules in front of the model without a request from
the human. Each layer is a hook: a program that the harness runs at an event of
the session, such as its start. The front matter of this file declares the hooks,
and each hook runs `scripts/tc-hook`. A harness that does not run the hooks gets
none of these layers.

- **The instruction.** When a session or a delegate (a subagent) starts, a hook
  adds the text of `always-on/instruction.md` to the context of the model. That
  text repeats the scope, the precedence order and the core rules of this file.
- **The reminder.** With each message from the human, a hook adds the one-line
  text of `always-on/reminder.md`.
- **The document gate.** After the harness's own file tools write a prose file,
  a hook runs the checker on the whole file. It adds the hard findings, up to
  ten, to the result of the write. The write stays on disk. For a diagram source
  in D2 or Mermaid, the gate checks only the text in the boxes and on the
  arrows. It reports each task handle and option code there, also in a fenced
  diagram inside a prose file. The gate skips some files, such as licences,
  generated files and files in a temporary directory.
- **The question check.** Before the harness shows a question dialog to the
  human, a hook reads the question, its header, its options and their previews.
  When it finds a task handle or an option code, it refuses the call and
  returns the findings. Ask the question again in plain words.
- **The reply log.** After each turn of the model, a hook scores each text that
  the model showed the human in that turn, with the checker. A text before a
  tool call counts too. The hook appends one record for each text to a log file
  in the state directory that "The switch" names. The log stores no reply text.
- **The blocked stop.** When the texts of a turn hold 3 or more coded
  references, the reply hook holds the end of the turn and returns the
  findings. Task handles, option codes and symbols count, and a code span counts
  from its second appearance in the turn. Send the human a plain correction at
  once. The hook holds a turn at most once.

"The switch" at the end of this file turns every layer off.

## The checker

The checker is `scripts/ste-lint.py` in this skill's directory. It needs Python 3.9
or later and no other package. It checks the rules that need no dictionary. It cannot
judge word choice, so read your own text too.

```bash
python3 scripts/ste-lint.py FILE...
python3 scripts/ste-lint.py --text-type commit < message.txt
python3 scripts/ste-lint.py --json FILE
python3 scripts/ste-lint.py --markers FILE
```

Each finding is `FILE:LINE:COL RULE: MESSAGE`, and a summary follows. Exit 0 means
no unaccepted hard finding. Exit 1 means findings. Exit 2 means a usage error or a
file that is not UTF-8.

Run the checker on these texts before you send them:

- A commit message. Use `--text-type commit`.
- The text of a pull request or an issue. Pass it on standard input.
- A long code comment. Pass it on standard input. No tool scans comments.
- A prose file (`.md`, `.markdown`, `.txt`) that a shell command wrote.

After each write of a prose file, the document gate may add findings to the result
of the write. Fix each finding, or mark a justified departure, before you finish.
The gate checks only the files that the harness's own file tools write. If no gate
message came in this session, run the checker yourself on each prose file that you
write.

Nothing checks a reply before the human sees it. The reply log and the blocked
stop act after the model sends it, as "The always-on layers" states. Write each
reply by the rules as you compose it.

## Existing documents

When you edit an existing prose document, the document must follow the rules first.
Convert it as a separate change, and then make the edit. Leave these texts in
their own words:

- Licences and legal notices.
- Copies that a tool installs and replaces, such as the packages in `node_modules`.
- Quotations and released history, such as past changelog entries.
- Generated files.
- Historical records, such as finished task files.

Upstream prose that a project adapts as its own converts like any other text.
Keep its licence notice with it. Change its provenance comment from "bundled
verbatim" to "adapted", and keep the name of the upstream commit.

Put a quotation or released history inside a checked file in an `off` region.

1. **Check the document.** Run the checker on the whole document. If it is clean, or
   a departure accepts each finding, make the edit and stop here. This check
   covers only the rules that the checker tests.
2. **Convert it.** Rewrite the whole document by the rules, unless step 3 applies.
   Meaning wins over a rule. When no wording keeps both, mark a departure.
3. **Convert a large document in part.** A document is too large for one session
   in two cases. It has more than 3,000 prose words. Or it has more than 60 hard
   findings. In either case, convert the sections that the edit touches. Put
   each other section in a `pending` region. A later edit converts more.
4. **Land the conversion first, as its own change.** Under jj, run
   `jj split -m "<summary>: convert <document> to controlled English" <document>`.
   This command puts the converted document into its own parent change. Other work stays in the working
   copy on top. Under git, run `git commit -m "…" -- <document>`. A session of
   the Grove workflow ends its task with one commit. In such a session, the
   conversion is a separate commit before the commit of the task.
5. **Edit.** Make the requested edit in the next change.

Some sessions do not create commits. When such a session converts a document in
step 2 or step 3, stop after the conversion. Ask the human to land the conversion
as its own change, or to let you land it. Make the edit after the conversion lands.

## The switch

One file turns off every always-on layer: `technical-communication/off` in
`$XDG_STATE_HOME`, by default `~/.local/state`. When the file exists, the layers do
nothing. When it does not exist, they are on. The content of the file does not matter.

- To turn the layers off, create the file. To turn them on, delete it. The human can
  ask you to do either.
- Each layer acts at its next hook event. Text that a running session already holds stays
  until that session ends. When the human turns the switch off, stop applying the
  rules in that session too. The request of the human comes first.
- The skill stays installed. Its description names the two cases in which it
  loads: the always-on instruction is in context, or the human asks for
  controlled English.
- The environment variable `TECHNICAL_COMMUNICATION_STATE_DIR` sets another
  location for the whole state directory, for a test run. It is a location, not
  a second switch.
