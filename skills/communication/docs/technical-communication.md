# Technical communication

`writing-in-controlled-english` is a skill for the model. It makes the model write
in controlled English. The skill is modelled on ASD-STE100. It covers the replies
you read, the documents the model writes for people, and the text the model
writes for other models.

The skill is an experiment. Your Lua configuration applies it by kind.
One file turns its hooks off. A log of scores shows how well the model follows it. You judge the result
by using it.

The decisions behind the skill are in
[the spec](specs/technical-communication.md). The skill itself is in
[`plugins/communication/craft/writing-in-controlled-english/`](../plugins/communication/craft/writing-in-controlled-english/SKILL.md).

## What it does

The skill has two parts. The first part is the rules. The second part is the
always-on layers, which put the rules in front of the model when a session applies the skill.

The rules cover sentence length, plain words, short noun groups, active verbs,
procedures, warnings, punctuation and writing habits. They also set British
spelling. Your own request always comes first. If you ask for a different form,
the model uses it.

The skill leaves code, commands, tool output, quotations, file names and
identifiers alone. Licences and released history stay as they are.

Six layers run in each session that Ravel starts with the skill applied.

| Layer | What it does |
|---|---|
| Instruction | Tells each new session and each subagent to write by the skill |
| Reminder | Marks each prompt as one that the skill covers |
| Document gate | Checks each prose file the model writes, and reports findings to the model. In a D2 or Mermaid diagram, it reports each task handle and option code in the boxes and on the arrows |
| Question check | Refuses a question dialog that holds a task handle or an option code, before you see it. The model then asks again in plain words |
| Reply log | Scores each text that the model shows you in a turn, and appends the counts to a log |
| Blocked stop | Holds the end of a turn whose texts hold 3 or more coded references. The model then sends you a plain correction at once |

You see a reply before any check can run on it. So the blocked stop cannot
hide a coded reply. It makes the model send a second, plain text instead. It
holds a turn at most once.

## Where each harness stands

When you apply the skill, Ravel sets up all six layers through seven
events. The harness must run the hooks. The table shows the delivery
that each adapter requests.

| Route | How the session receives the rules |
|---|---|
| OpenCode | A private server plugin supplies context and handles events in the parent and its delegates |
| Claude Code | Ravel appends instructions to the system prompt and supplies hooks in session settings |
| Codex | Ravel supplies developer instructions and trust records for the session hooks |
| Command | The prompt can carry the skill text. Ravel refuses to apply this skill because the command cannot carry its hooks |

Offering the skill as available lets the model read it and run the
checker itself. That choice runs no writing hooks. A program you start
without Ravel gets no layers from Ravel either.

The [offline checks](../README.md#checks) use stand-ins. A real trial
must show that the selected program runs each hook in time. In particular,
OpenCode uses an experimental callback to hold the end of a turn.

## Install

**The skill.** Install Grove with Homebrew. Grove's formula carries this
pack. The Lua examples below require a build of Ravel with Lua support.

```sh
brew tap linkuistics/taps
brew trust linkuistics/taps
brew install grove
```

Homebrew 6.0.0 and later do not trust a tap that `brew tap` adds. Grove's
formula loads its dependency `ravel` from the same tap, so trust the tap
before the first install. Ravel 2 delivers the skill, and Ravel 1.x delivers
none.

`brew upgrade` keeps the skill current. The [README](../README.md#install) of
this repository states the details.

**The layers.** Apply the skill in your Lua configuration, and route each kind
that applies it to OpenCode, Claude Code or Codex. You register nothing in a harness.

```lua
-- A kind in the kinds table. The settings entry "oc" uses the opencode adapter.
review = {
  harness = "oc", provider = "openai", model = "openai/example",
  applied = { "communication:writing-in-controlled-english" },
},
```

Replace the example model with one on your connection. Changing the
model service leaves the hooks with OpenCode. Its server must load
the plugin for that session.

Claude Code runs the hooks of an interactive session only after you accept
the workspace trust dialog. Codex needs no trust step, because Ravel declares
the trust of its own hooks.

**An earlier registration.** An earlier Grove asked you to register a hooks
plugin in each harness. Uninstall it, or a session that Ravel starts runs each
hook twice:

```sh
claude plugin uninstall technical-communication-hooks@writing-hooks
claude plugin marketplace remove writing-hooks
codex plugin remove technical-communication@writing-hooks
codex plugin marketplace remove writing-hooks
rm ~/.pi/agent/extensions/technical-communication.ts
```

Skip each command for a harness where you made no registration.

## Turn it off and on

One file is the switch. It is `technical-communication/off` in
`$XDG_STATE_HOME`, which is `~/.local/state` when the variable is not set.

```sh
# Off
mkdir -p ~/.local/state/technical-communication
touch ~/.local/state/technical-communication/off

# On
rm ~/.local/state/technical-communication/off
```

The content of the file does not matter. You can also ask the model to create
or delete it.

Each layer reads the file at its next event. Then it does nothing and writes
nothing. A running session keeps the instruction it already holds until the
session ends. The skill tells the model to stop applying the rules in that
session when you turn the switch off.

The switch does not change the selection. Ravel still delivers the
applied skill text. The switch stops the hooks, including both blocks.

## An optional line for `AGENTS.md`

The layers cannot reach a global instruction file. If you want the rules in a
harness with no layer, you can paste this line into your own global `AGENTS.md`.
This repository never writes that file.

```text
Write natural language by the writing-in-controlled-english skill, unless the file technical-communication/off exists in $XDG_STATE_HOME (default ~/.local/state).
```

The line names the off file, so the switch still works there.

## Read the reply log

The log is in the state directory, with one file for each session:

```text
~/.local/state/technical-communication/sessions/<harness>--<session>.jsonl
```

A subagent writes into its parent's file. Each line is one JSON record. A
*start* record marks each time a harness sends the instruction. A *reply* record holds
the counts for one text that the model showed you. A turn with several texts
gives several records.

The log keeps scores and counts only. It stores no reply text and no matched
fragment. A text of code alone gets a record with 0 words, because you see
it. Only an empty text writes no record.

| Field | Meaning |
|---|---|
| `harness`, `model`, `session`, `agent` | Where the reply came from. `agent` is null for the main thread |
| `v` | The version of the log. Version 2 writes one record for each text, and version 1 wrote one record for the last text of a turn |
| `seq` | The position of the text in the file |
| `since_start` | The position of the text since the last start record. A compaction resets it |
| `last` | `true` for the last text of a turn. Select these records with `words` above 0 to follow the series of version 1 |
| `after_block` | `true` for a correction that the blocked stop asked for |
| `words` | The prose words scored |
| `hard`, `advisory` | The count of findings at each level |
| `per_100` | Hard findings for each 100 words |
| `rules` | A count for each rule, at both levels |
| `exempt` | `true` when you asked for another form |
| `checker` | A short hash of the checker, so a changed rule set is visible |

Advisory findings are passive voice, compound tenses and coded references.
They match word shapes and patterns, not grammar, so `per_100` leaves them out.
The blocked stop changes the writing that the log measures. So version 2 does
not compare with version 1, also through the records with `last`.

These commands answer the questions of the experiment. They need `jq`.

```sh
LOG=~/.local/state/technical-communication/sessions

# Hard findings for each 100 words, for each harness and model
cat $LOG/*.jsonl | jq -s '[.[] | select(.kind=="reply")]
  | group_by([.harness, .model])
  | map({harness: .[0].harness, model: .[0].model, replies: length,
         hard_per_100: ((map(.hard) | add) * 100 / (map(.words) | add))})'

# Does compliance fade as a session goes on?
cat $LOG/*.jsonl | jq -s '[.[] | select(.kind=="reply")]
  | group_by(.since_start)
  | map({since_start: .[0].since_start, replies: length,
         hard_per_100: ((map(.hard) | add) * 100 / (map(.words) | add))})'

# The last text of each turn, as in version 1, without the corrections
cat $LOG/*.jsonl | jq -s '[.[] | select(.kind=="reply" and .v==2 and .last
  and (.after_block | not))] | length'

# Which rules fail most?
cat $LOG/*.jsonl | jq -s '[.[] | select(.kind=="reply") | .rules | to_entries[]]
  | group_by(.key)
  | map({rule: .[0].key, count: (map(.value) | add)})
  | sort_by(-.count)'
```

To judge a false alarm, run the checker on the reply again. The log cannot
show it to you.

## Check a text yourself

The checker needs Python 3.9 or later and nothing else. It reads files, or
standard input.

```sh
python3 plugins/communication/craft/writing-in-controlled-english/scripts/ste-lint.py README.md
echo "Run the tests before you merge." | python3 plugins/communication/craft/writing-in-controlled-english/scripts/ste-lint.py
```

The checker uses patterns, not a parser. It can raise a false alarm. When a
finding is wrong, record it as a failure (below).

## Report a failure

Log each failure that you see in use as an issue on
[`Linkuistics/Ravel`](https://github.com/Linkuistics/Ravel/issues). Say which
harness and model you used, what the model wrote, and what you expected. A later
grove reads these issues and acts on them.
