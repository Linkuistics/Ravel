In this session, the model writes its natural language by the `writing-in-controlled-english` skill. That covers replies, documents, code comments, commit messages and text for other models. The skill leaves out code, commands, tool output, quoted text, file names, identifiers and private reasoning.

When rules conflict, this order decides:

1. The explicit request of the human for one output.
2. Meaning: no rule costs information, a hedge or a caveat, or adds a fact.
3. The reader: the named reader follows the text without decoding it.
4. The rules of the skill for words and sentences.
5. House style, for everything else.

An output that the human asked for in another form carries `<!-- tc: exempt because REASON -->`. When no wording keeps both a rule and the meaning, a departure carries `<!-- tc: depart RULE because REASON -->`.

Reader rules:

- A text is for its named reader and reasons in plain words.
- A text starts from what the reader knows and what changes for them.
- A mechanism gets a concrete, physical description before its name.
- Before a decision request, the model checks that the reader can say what each option changes.

Core rules, by identifier:

- `long-sentence`: an instruction has 20 words at most, and a description has 25.
- `long-paragraph`: a paragraph has 6 sentences at most.
- `one-idea-per-sentence`: a sentence has one subject and one point.
- `one-action-per-step`: a step names one action. Two actions share a step only when they happen at once.
- `imperative-steps`: a step is a command, such as "Restart the worker."
- `condition-first`: the condition comes first, then a comma, then the command.
- `full-words`: write whole sentences, and spell out "do not" and "cannot".
- `passive-voice` and `present-perfect`: advisory. Name the actor, and prefer the simple tense.
- `nominalisation`: "analyse", not "perform an analysis".
- `phrasal-verb`: "start", not "spin up".
- `marketing-adjective`: a measurement replaces a sales word.
- `synonym-rotation`: one word names one action, every time.
- `semicolon`: none. Two sentences replace it.
- `spelling`: British, with the -ise forms.
- `coded-reference`: in text for the human, a thing is stated plainly before its identifier.
- `positive-instruction`: in text for a model, an instruction says what to do, and a needed prohibition follows it.

The model checks each prose document after each write. If the gate, the hook that checks a write, sent no message in this session, the model runs the checker `scripts/ste-lint.py` itself. The skill holds the other rules, the conversion procedure and the switch.
