# Skill discovery

A skill is guidance that an agent reads, with the resources that the guidance
uses. Ravel finds skills in local directories and delivers them to a session.
This specification states how Ravel 2.x does that for each configuration
language:

- With a Lua configuration script, each skill has one form and a namespaced
  identifier. The configuration script selects the applied and the available
  skills of each kind. Ravel then captures the selected skills and builds their
  delivery.
- With a Rhai configuration script, Ravel keeps the directory delivery of Ravel
  2.0.0. It adds skill directories and loading instructions to the prompt
  before the script runs, and the agent finds the skills in those directories.

In both cases, the caller still supplies its task, its conventions and its
exact ending instructions.

## Status and ownership

This specification states two contracts.

- **The Lua contract** applies from Ravel 2.1.0. The owner
  agreed its skill form, identifiers, sources and skill selection on
  2026-11-27. The owner agreed its [delivery](#delivery-under-lua) and its
  [inspection commands](#inspection-under-lua) on 2026-11-28. An adversarial
  review of the whole skill design followed on the same day, and its
  integration repaired eight points. The owner also narrowed the promise of
  [full skill support](#full-skill-support) then. On 2026-12-05 the owner
  agreed the event `question`, the [blocks](#blocks) and the texts of a turn,
  for the two checks of the writing rules.
- **The Rhai contract** is the directory-delivery contract of Ravel 2.0.0,
  which Ravel 2.0.0 implements whole. A 2.x release keeps it unchanged, as
  [the configuration script uses Lua](../adr/the-configuration-script-uses-lua.md)
  records. [The contract of a Rhai configuration](#the-contract-of-a-rhai-configuration)
  says which sections hold it.

The [required harnesses](../adr/ravel-builds-the-command-line-of-a-supported-harness.md)
share the [same acceptance cases](#lua-harness-trials). The tables specify
what the adapters must deliver. The [trial evidence](#evidence-by-program)
distinguishes observed effects from open requirements.

Skill sources are local directories in both contracts. Ravel reads them, and it
does not fetch, install or update them, as
[skill sources are local directories](../adr/skill-sources-are-local-directories.md)
records.

The formula template writes the installation record, and the formula test
reads it. [Release channels](release-channels.md) renders `ravel@2` and
`ravel` from that one template.

Grove's `docs/common-loading-acceptance-record.md` holds the
[actual harness trials](#actual-harness-trials) of Claude Code and Codex for
the Rhai contract. They ran staged builds before the 2.0.0 cut, and each case
states its limit. The [design evidence](../skill-discovery-design-evidence.md)
records the source observations, the base of each stage and the handoff of each
stage.

Each rule has one owner:

- This specification owns the skill form, its metadata and its hooks. It owns
  skill identifiers, namespaces and the owner skill directory. It owns the
  `skills` settings object in both versions and the default skill directory.
  It also owns source resolution, the retained resources and the meaning of
  the skill selection. It owns the order of skill work in a launch and the
  protection of the configuration directory. For Rhai, it owns the directory descriptor, the prepared prompt,
  `ravel skills resolve`, `RAVEL_SKILL_DIRECTORIES` and the read access to
  skill resources. It owns the skill bounds, the skill failures and the
  acceptance cases of this feature.
- The [Lua configuration specification](lua-configuration.md) owns the
  configuration table and the route tables, where the fields of the skill
  selection stand.
- The [configuration evaluation specification](configuration-evaluation.md)
  owns the request map and the settings file as a whole. It also owns the host
  capabilities, the configuration worker, its frames and the evaluation bounds.
- The [session execution specification](session-execution.md) owns the
  managed process, the result channel and the refusal of the removed
  confinement flags.

Eight decision records bind this feature:

- [A skill has one form](../adr/a-skill-has-one-form.md) records the authoring
  form, the metadata, the keys outside the form and the hook contract.
- [Every skill identifier has a namespace](../adr/every-skill-identifier-has-a-namespace.md)
  records the namespaces, the conflict rule and the bare names.
- [A supported harness receives skills through its own channels](../adr/a-supported-harness-receives-skills-through-its-own-channels.md)
  records the native delivery of each adapter, and the prompt delivery of
  every other harness. It also records the boundary of full skill support.
- [The configuration script selects skills](../adr/the-configuration-script-selects-skills.md)
  records the order of a Lua launch, and why a Rhai configuration keeps the
  2.0.0 order.
- [Skill sources are local directories](../adr/skill-sources-are-local-directories.md)
  records why Ravel installs no source.
- [Installed skill sources are the default](../adr/installed-skill-sources-are-the-default.md)
  records why Ravel reads the default skill directory without settings, and
  why configured sources add to it under Lua.
- [Skill resources outlive sessions](../adr/skill-resources-outlive-sessions.md)
  records retention.
- [Ravel supervises the session](../adr/ravel-supervises-the-session.md)
  records the inherited authority of delegates.

The [visual views](../design/skill-discovery/index.html#discussion) show the
flow.

## The skill form

The skill form is the one way to write a skill for a Lua configuration. Its
author writes no manifest and no installation for any harness.
[A skill has one form](../adr/a-skill-has-one-form.md) records the decision.

### Roots and entries

A **root** is a directory whose entries are skills. Each namespace has one or
more roots:

| Namespace from | Its roots |
|---|---|
| A directory of the owner skill directory | That directory itself |
| An entry of the default skill directory | `skills` and `craft`, each where it exists, in that order |
| A configured source | The `roots` of its record |

Ravel reads each entry of a root as the table states. NAME follows the name
grammar below.

| Entry | Result |
|---|---|
| A name whose first character is `.` | Ignored |
| A regular file `NAME.md` | A **file skill**. The file is the whole skill |
| A directory `NAME` that holds a regular file `SKILL.md` | A **directory skill**. `SKILL.md` is the skill, and the directory holds its supporting resources |
| Any other entry | Not a skill |

An admitted link counts as the object at the end of its chain, by the link
rules of [sources and retained resources](#sources-and-retained-resources). An
entry that is not a skill refuses nothing. Static inspection lists it with the
reason, such as a name outside the grammar or a directory without `SKILL.md`.
A selection of the identifier that the owner meant then refuses as
`skill_not_found`.

Ravel reads only the entries of a root. It never searches a skill directory for
nested skills.

**The name grammar.** NAME has 1 to 64 lowercase ASCII letters and digits, in
groups that single hyphens separate. Its first character is a letter. It is the
grammar of a source ID. The **bare name** of a skill is its NAME.

**The skill identifier** is the namespace, a colon and the bare name, such as
`superpowers:brainstorming`. [Namespaces and sources](#namespaces-and-sources)
states where the namespace comes from.

Two entries that give one identifier make that identifier invalid. Examples are
`x.md` and a directory `x` in one root, or `x` in both roots of one source.
Neither entry wins, and [valid and invalid skills](#valid-and-invalid-skills)
states the effect.

### Supporting resources

A directory skill reads its resources relative to its own directory, as
[sources and retained resources](#sources-and-retained-resources) states. A
reference with `../` that stays inside the source still works. A file skill has
no supporting resources, so a skill that needs resources is a directory skill.

### The metadata form

A skill can open with **front matter**: the line `---` as its first line, a
YAML mapping, and a closing line `---`. The front matter is optional. A file
whose first line is not `---` has no metadata.

Ravel reads the front matter as one YAML 1.2 document whose top level is a
mapping. An anchor, an alias, a tag or a repeated key makes the metadata
invalid. Empty front matter is no mapping, so its metadata is invalid too. The
front matter has at most 65,536 bytes, counted between its two marker lines.

Ravel reads three keys:

| Key | Type | Meaning |
|---|---|---|
| `description` | String | When the agent should read the skill. [Descriptions](#descriptions) states the rules |
| `hooks` | Mapping | The hooks of the skill, as [hooks](#hooks) states |
| `name` | String | Optional. When present, it equals the bare name. The path gives the identifier, so the key serves only skills that follow the Agent Skills standard |

A key outside these three has **no effect**. Ravel does not read it, and no
delivery passes it to a harness. Static inspection lists it as ignored.
Installed skills use `harnesses`, `paths` and `disable-model-invocation` today.
Each of them therefore changes nothing on any harness, so a skill behaves the
same way everywhere. The owner chose this rule on 2026-11-27.

A misspelt key, such as `descripton`, is a key outside the form. Static
inspection shows it, and the description then comes from the first paragraph.

A value of the wrong type for a key that Ravel reads makes the metadata
invalid. An example is a list for `description`. The first paragraph then does
not stand in for the description. A `name` that differs from the bare name
makes the metadata invalid too.

### Descriptions

The description tells the agent when to read an available skill. It comes from
the `description` key. Without that key, it comes from the **first paragraph**
of the body.

The body follows the front matter, or it is the whole file when the file has
no front matter. Ravel skips blank lines, ATX headings and HTML comments at the
beginning of a line, such as `<!-- tc: on -->`. The first paragraph is the next
run of non-blank lines, up to a blank line.

A run that opens with a code fence, a list item, a table row, a block quote or
an HTML tag is no paragraph. A body whose first run is not a
paragraph gives no description.

Ravel collapses each run of white space, line breaks included, to one space,
and it removes the white space at both ends. This holds for a description from
either source, so a folded YAML block gives one line. Inline Markdown stays as written.
A description has at least 1 character and at most 1,536 characters. Claude
Code lists 1,536 characters of a description in full. A skill without a
description, or with a longer one, is invalid.

**Fragment** (a file skill without metadata, with its later lines omitted)

```markdown
# Commit style

Use this when you write a commit message in one of my repositories.

Write the subject in the imperative mood, at most 60 characters.
```

The description is "Use this when you write a commit message in one of my
repositories."

### Hooks

A hook lets a skill act at an event of the session, beyond its text. Only the
hooks of an [applied skill](../../CONTEXT.md) run. The hooks of an available
skill never run, because the agent may never read that skill.

`hooks` maps an event to one handler. Seven events exist:

| Event | When it happens | Output of a handler |
|---|---|---|
| `session-start` | At the beginning of the session, at a resume, and when the harness clears or compacts its context | Context |
| `delegate-start` | The harness creates a delegate | Context |
| `prompt` | A new prompt reaches the model, before the model handles it | Context |
| `after-write` | A tool of the harness wrote or edited files | Context |
| `question` | The model calls the question tool of the harness, before the harness shows the question to the human | A block |
| `reply` | The model ends its turn | A block |
| `delegate-reply` | A delegate ends its reply | None |

A [turn](../../CONTEXT.md) opens when the model takes a human prompt
with no turn open. A turn can hold several texts, because the model can
write a text before each tool call. The correction after a block of
`reply` belongs to the same turn. A normal end requires all work of
that turn to finish and the final reply check to allow completion.
See [one correction per turn](#one-correction-per-turn).

A handler is a mapping with exactly one of `inject` and `run`:

- `inject: PATH` adds the text of a file to the context of the model at the
  event. PATH is relative to the skill directory. The file is a regular UTF-8
  file of the skill, with at most 10,000 characters. `inject` is valid only for
  an event whose output is context.
- `run: [PROGRAM, ARGUMENT, …]` runs a program. PROGRAM is a path relative to
  the skill directory, to a regular file with an executable bit. Ravel passes
  each argument unchanged, with no shell. An optional `timeoutMs` beside `run`
  is an integer from 1,000 to 60,000, and its default is 10,000.

A file skill has no resources, so `hooks` in a file skill makes the skill
invalid. An unknown event, an unknown handler key, a missing file and an
`inject` on an event whose output is not context also make the skill invalid.

The program of `run` receives one JSON object on standard input:

| Field | Type | Meaning |
|---|---|---|
| `schemaVersion` | The integer 1 | The version of this object |
| `event` | String | The event |
| `skill` | String | The skill identifier |
| `skillDirectory` | String | The absolute directory of the skill in its snapshot |
| `harness` | String or `null` | The adapter of the harness, such as `claude-code` |
| `sessionId` | String or `null` | The identity of the session in the harness |
| `delegateId` | String or `null` | The identity of the delegate in the harness. It is `null` outside a delegate |
| `source` | String or `null` | For `session-start`: `startup`, `resume`, `clear` or `compact` |
| `cwd` | String | The working directory of the event |
| `paths` | Array of strings | For `after-write`: the absolute paths that the tool wrote. It is empty for every other event |
| `questions` | Array of objects or `null` | For `question`: each question of the call, in its order, as [the question event](#the-question-event) states. It is `null` for every other event |
| `reply` | String or `null` | For a reply event: the text of the reply |
| `texts` | Array of strings or `null` | For `reply`: each text of the turn, in its order, as [the texts of a turn](#the-texts-of-a-turn) states. It is `null` for every other event |
| `afterBlock` | Boolean or `null` | For `reply`: `true` when a block already acted in this turn, or when Ravel cannot rule one out, as [blocks](#blocks) states. It is `null` for every other event |
| `model` | String or `null` | The model of the session, when the harness reports it |

A field that the harness does not supply is `null`, or empty for `paths`. The
program never receives a native payload, so it handles every harness in one
way.

The program runs in the working directory of the event, with the environment
that the harness gives its hooks. For an event whose output is context, the
program writes nothing, or one JSON object with exactly the member `context`.
That member is a string of at most 10,000 characters, and Ravel adds it to the
context of the model. For `question` and `reply`, the program writes nothing,
or one JSON object with exactly the member `block`. That member is a string of
1 to 10,000 characters, and it is the message that the model receives. For
`delegate-reply`, Ravel ignores the output.

A program can exit with a status other than 0, pass its timeout or write
anything else. It then adds nothing and blocks nothing, and the event
continues. A broken skill therefore never holds a question or a turn. No hook of the form
changes the input of a tool, and only `question` acts before a tool runs.

The owner chose the six portable events of the first form on 2026-11-27, rather
than native hook declarations for each harness. The writing sitting decided
two checks that block on 2026-12-04. For them, the owner chose the event
`question` on 2026-12-05, rather than one event before any tool.

Two applied skills can declare one event. Their handlers run in the order of
`applied`, and their contexts join in that order.

#### Blocks

A **block** stops an event that would continue otherwise, and it gives the
model a message. Only a `run` handler of `question` or `reply` can block. An
`inject` handler never blocks.

- **A blocked question.** The harness shows no dialog. The tool call fails,
  and the model receives the message as its result. The model can call the
  tool again with a new question, and that call runs the event again. Ravel
  sets no limit on these calls, because the model makes each one.
- **A blocked reply.** The turn does not end. The model receives the message
  as a new message, and it continues the turn. The text that the human saw
  stays on screen, so the correction is a second text.

Ravel lets one block of `reply` act in each turn. When `afterBlock` is `true`,
Ravel still runs each handler, and it ignores each block. When the
adapter cannot exclude an earlier block, `afterBlock` is also `true`.
A handler can therefore log the correction, and no skill can keep a turn open
without end.
The owner chose this limit on 2026-12-05, because Codex sets no limit of its
own. A stop hook of the owner, outside Ravel, that blocks also counts as a
block of the turn on Claude Code and Codex.

Every handler of the event runs, whatever an earlier handler wrote. When at
least one writes a block, the event blocks. The model then receives one line
of Ravel's own, and then each message after a line that holds its skill
identifier, in the order of `applied`. Ravel's line for a question is
`Ravel: an applied skill blocked this question.` Its line for a reply is
`Ravel: an applied skill held the end of this turn.`

#### The question event

`question` happens when the model calls the one tool of its harness that asks
the human a structured question. Each question in `questions` holds these
members:

| Member | Type | Meaning |
|---|---|---|
| `header` | String or `null` | The short label of the question |
| `question` | String | The text of the question |
| `options` | Array of objects | Each option, in its order, with `label`, `description` and `preview`. `description` and `preview` are strings or `null`. The array is empty for a question without options |

A field of the question tool outside this table does not reach the handler.
The event happens only where the harness offers its question tool. Elsewhere
the model asks in a text, and the handlers of `reply` see that text.
[Hooks on each harness](#hooks-on-each-harness) names the tool of each harness
and the conditions under which the harness offers it.

#### The texts of a turn

`texts` holds each text that the model showed the human in the turn, in its
order. A text before a tool call counts. After a block, `texts` holds only the
texts after the message of the block, which form the correction. A thinking
block does not count, because the harness does not show it as text. `texts` is `null` for `delegate-reply`,
because the human does not see the texts of a delegate.

Use the transcript or ordered visible output captured by the adapter.
Read at most the last 8 MiB of a transcript or retained turn history.
If the history is incomplete or the boundary cannot be found in that
window, give `texts` as `null`. The handler then has `reply` alone.
See [one correction per turn](#one-correction-per-turn) for the
independent check of an earlier block.

**Fragment** (the front matter of a directory skill, without its body)

```yaml
---
description: House rules for change notes in my repositories.
hooks:
  session-start:
    inject: rules/summary.md
  prompt:
    inject: rules/reminder.md
  after-write:
    run: [scripts/check-notes, write]
  question:
    run: [scripts/check-question]
  reply:
    run: [scripts/log-reply]
---
```

A handler that only adds the text of a file can be `inject`. A handler that decides
something at the event, such as whether a switch is off, is `run`. A handler
that can block is `run` too.
[Full skill support](#full-skill-support) shows why that difference matters
for the writing rules.

[Hooks on each harness](#hooks-on-each-harness) maps each event to the native
events of each harness. It also states which fields of the object each harness
supplies, and the refusal of a handler that a harness cannot carry.

## Namespaces and sources

Every skill identifier has a namespace, and two skills never share an
identifier. Project proximity resolves a bare name only.
[Every skill identifier has a namespace](../adr/every-skill-identifier-has-a-namespace.md)
records why.

### Where a namespace comes from

Under Lua, these places supply namespaces:

| Place | Namespace | Example |
|---|---|---|
| The owner skill directory, `$HOME/.config/ravel/skills` | The name of each real directory in it | `~/.config/ravel/skills/antony/commit-style.md` is `antony:commit-style` |
| The default skill directory of the installation | The name of each entry, which is its source ID | `share/ravel/skills/superpowers/skills/brainstorming/SKILL.md` is `superpowers:brainstorming` |
| A configured source in the settings | Its `id` | A source with the `id` `team` and the root `skills` gives `team:NAME` |
| A trusted project skill directory | `project-N` in order of proximity | The nearest `.ravel/skills/style.md` gives `project-1:style` |

A session's skill selection **names** a namespace when one of its references
holds that namespace, or when `bare_names` lists it.

A namespace from two places is a **namespace conflict**. An example is an owner
directory `superpowers` beside the installed source `superpowers`. No place
wins. The conflict refuses a session whose skill selection names that
namespace, as `skill_namespace_conflict`. The refusal names both places. The
remedy is to rename the owner directory or the configured source, or to set
`defaults` to `false`.

Static inspection shows both places of a conflict and no skill of that
namespace.

### Project skills

To share guidance across repositories, add a physical directory to
`trustedProjectRoots` in `$HOME/.config/ravel/settings.json`. For example,
this owner trusts every current and future checkout under `/work/team` to
supply guidance **and run commands through a Lua configuration**.

```json
{ "trustedProjectRoots": ["/work/team"] }
```

When launching in `/work/team/api/src`, Ravel checks `src`, `api`, `team`,
`work` and `/` in that order. A Git or jj boundary has no effect. If
`/work/.ravel` exists, Ravel stops with `project_untrusted` and names
that directory. Trusting `/work/team` grants no authority to its parent.

Suppose the only project files are

```text
/work/team/.ravel/config.lua
/work/team/.ravel/skills/review.md
/work/team/.ravel/skills/style.md
/work/team/api/.ravel/skills/style/SKILL.md
```

The parent chooses the route. The session offers `project-1:style` from
`api` and `project-2:review` from `team`. Adding `api/.ravel/config.lua`
[replaces the entire script](configuration-evaluation.md#configuration-entry-and-discovery).
Run `ravel inspect-config --kind impl` from the launch directory to see
the entry, source paths, selected identifiers and bare names.

Each existing `.ravel/skills` is a source with root `.`. Number those
directories from one, nearest first. Their ranks are local to the launch.
The usual rules apply to duplicate identifiers at one level, namespace
conflicts and invalid selected skills. An invalid nearer definition refuses
the selection. Automatically offer only the nearest definition of each
bare name, even when the script selects no other skills. An explicit
qualified selection remains in force. The configuration must apply a
skill for its hooks to run. Project namespaces count towards the ordinary
bounds. Project sources use the same capture and link checks as other
sources. Only the real sibling directory `skills` may supply a project
source inside the selected configuration directory. The snapshot contains
that source and excludes its parent.

### The owner skill directory

The **owner skill directory** is `$HOME/.config/ravel/skills`. It holds the
owner's own skills, with no manifest and no installation for a harness. It
stays at that path with `--config`, as the settings file does.

| Entry of the owner skill directory | Result |
|---|---|
| A name whose first character is `.` | Ignored |
| A real directory with a name of the source-ID grammar | A namespace. The directory is its only root and its source boundary |
| A link, a file or any other name | Not a namespace. Ravel does not follow it |

An absent owner skill directory gives no namespace and refuses nothing. Static
inspection lists each entry that is not a namespace. A session that names such
an entry refuses as `skill_not_found`, and the remedy names the entry. For a
linked checkout, the remedy is a configured source.
[Protection of the configuration directory](#protection-of-the-configuration-directory)
states why Ravel follows no link at these two levels.

**Fragment** (a layout of the owner skill directory, with one namespace)

```text
~/.config/ravel/skills/
  antony/
    commit-style.md            antony:commit-style, a file skill
    release-check/
      SKILL.md                 antony:release-check, a directory skill
      check.sh                 a supporting resource of antony:release-check
```

Each namespace directory is one source for capture, with its own snapshot,
digest and bounds.

### Installed and configured sources

Under Lua, the settings object `skills` has `schemaVersion` 2. It accepts
exactly `schemaVersion` and the optional `defaults`, `sources` and
`resolutionTimeoutMs`:

| Key | Contract |
|---|---|
| `schemaVersion` | The integer 2 |
| `defaults` | A boolean, `true` by default. `false` reads no default skill directory and no installation record |
| `sources` | An array of source records, as in [settings](#settings). Each record adds one namespace beside the installed sources |
| `resolutionTimeoutMs` | As in [settings](#settings) |

The source records and their checks are those of version 1. A `sources` array
adds to the installed sources and never replaces them, as
[installed skill sources are the default](../adr/installed-skill-sources-are-the-default.md)
records. `mandatory` is not a key of version 2, so it refuses as
`settings_invalid`. Its remedy names `applied` in the configuration script.

An absent `skills` key means version 2 with every default. Ravel then reads the
installed sources and the owner skill directory.

The default skill directory keeps its
[installation record, entries, roots and packaging](#default-skill-directory).
Under Lua, an entry that the entry table refuses refuses only a session that
names its namespace, as [valid and invalid skills](#valid-and-invalid-skills)
states.

**Each language reads one version.** A Lua configuration reads version 2 only,
and a Rhai configuration reads version 1 only. A settings file with the other
version refuses as `settings_invalid` at `skills.schemaVersion`, exit 2. The
remedy names the version that the language reads and the changes between the
versions. No settings key therefore changes its meaning with the language of
the script.

## Protection of the configuration directory

The configuration directory `$HOME/.config/ravel` holds the configuration
script, its Lua modules, the settings file and the owner skill directory. Ravel
copies skill content into a cache that outlives the session, and agents read
that cache. A capture must therefore never reach anything else in the
configuration directory, or a result channel.

- Ravel captures only the namespace directories of the owner skill directory.
- `skills` must be a real directory. When it is a link, Ravel does not follow
  it, and the owner skill directory gives no namespace. A session that names
  an owner namespace then refuses as `skill_not_found`, and the remedy names
  the link.
- Each namespace is a real directory. Ravel follows no link at that level, so a
  namespace cannot reach a directory outside `skills`.
- Inside a namespace, Ravel admits a link only when its whole chain stays inside
  that namespace directory, by the rules of
  [sources and retained resources](#sources-and-retained-resources). Any other
  link refuses as `skill_resource_invalid`.

A link at the top two levels could name `..` or another ancestor of the
configuration directory. Its capture would then publish `config.lua`,
`settings.json` or a Lua module into the cache. The rules above make such a
capture impossible, whatever the links name.

The checks of [read access and delegation](#read-access-and-delegation) still
apply to installed and configured sources. Such a source that overlaps the
configuration directory, the settings file, the skill cache or a known result
channel refuses as `skill_access_unavailable`. Ravel also checks each owner
namespace against the cache root and against the result channel of an
enclosing session.

## Skill selection in a Lua configuration

The **skill selection** of a session is its applied skills, its available
skills and its bare-name namespaces. A Lua configuration script chooses it for
each kind with three fields:

| Field | Value | Meaning |
|---|---|---|
| `applied` | Array of skill references | The [applied skills](../../CONTEXT.md), in order. The agent follows each of them for the whole session, and their hooks run |
| `available` | Array of skill references | The [available skills](../../CONTEXT.md). The agent reads one when the task needs it |
| `bare_names` | Array of namespaces | The namespaces whose skills answer a bare name, as [bare names](#bare-names) states |

A **skill reference** is a skill identifier, such as
`superpowers:brainstorming`, or a namespace pattern `NAMESPACE:*`. The pattern
stands for every skill of that namespace. No other pattern exists.

### Defaults and replacement

Each field can stand in the configuration table and in a route table, as the
[Lua configuration specification](lua-configuration.md#skill-selection-fields)
states. The field of the configuration table is the default of every route. A
route's own field replaces that default whole. A field that stands in neither
place is empty, and an empty array is empty too.

Base routes merge these fields as they merge every other field. Two bases that
set one field refuse as `route_conflict`, and the route's own field replaces
the field of its bases. A route from a function, a decision or a menu entry
carries the fields in the same way. A refusal carries none.

**Fragment** (`config.lua`, without `contract`, `version` and the other kinds)

This example assumes the `claude` harness and an owner skill named
`antony:house-style`. The other skills come from the combined installation.

```lua
local opus = { harness = "claude", provider = "anthropic", model = "claude-opus-5-5" }

return {
  applied = { "communication:writing-in-controlled-english" },
  available = { "looper:*", "design:*", "process:*", "communication:*" },
  bare_names = { "looper", "design", "process", "communication" },
  kinds = {
    design = { opus, effort = "xhigh" },
    ["copy-edit"] = { opus, effort = "high",
      applied = { "communication:writing-in-controlled-english", "antony:house-style" } },
    ["release-notes"] = { opus, effort = "medium", applied = {} },
  },
}
```

The kind `design` receives the three defaults. `copy-edit` replaces `applied`
with two skills. `release-notes` applies no skill, and it keeps the default
`available` and `bare_names`.

With none of the three fields set, the script selects no skills.
The session still receives inherited project skills as available.

### Order and overlap

- `applied` keeps its listed order. A pattern expands at its place, to its
  skills in the byte order of their bare names. A skill that an earlier
  reference already gave keeps its first place.
- `available` holds each skill that its references give and that `applied`
  does not hold. Its order is the byte order of the identifiers. The agent
  receives the available skills as a set, so their order chooses nothing.
- A skill that both fields give stays applied. An applied skill reaches the
  agent whole, so to offer it as available too would add nothing.
- A reference that occurs twice in one field refuses as `config_invalid`. So
  does a namespace that occurs twice in `bare_names`.

Ravel checks the form of each reference when it converts the value. It checks
a value of the table at load, and a value from a function when the function
returns it. The
report names the field, such as `kinds.design.applied[2]`.

### Checks before the launch

After the evaluation, the Ravel CLI checks the skill selection against the
namespaces and the skills. Each failure refuses before any launch, at stage
`skills`, exit 3:

| Code | Cause |
|---|---|
| `skill_not_found` | A reference names a namespace or an identifier that does not exist. The remedy names static inspection, which lists the namespaces and the skills |
| `skill_namespace_conflict` | The skill selection names a namespace that two places give |
| `skill_invalid` | A selected skill is invalid. The refusal names the skill and the reason |
| `skill_bare_name_conflict` | Two delivered skills of the bare-name namespaces have one bare name |
| `skill_limit_exceeded` | After the expansion of patterns, `applied` holds more than 64 skills or `available` more than 1,024. Or `bare_names` holds more than 64 namespaces |

A pattern selects every skill of its namespace, so one invalid skill in that
namespace refuses the session. The remedy names the skill, so the owner can
repair it or name the other skills one by one. Ravel never leaves out a
selected skill in silence.

### Bare names

A caller can name a skill by its bare name alone. Grove's prompts do this, as
in "Load the `grove-design` skill". Ravel never reads the caller's prompt, so
the configuration states which namespaces answer a bare name.

A project skill answers its inherited bare name first. For other names,
each delivered skill, applied or available, answers its bare name when
`bare_names` lists its namespace. Among those skills, each bare name must be
unique, or the session refuses as `skill_bare_name_conflict`. The refusal names
both identifiers. No namespace wins, because the order of `bare_names` chooses
nothing. A bare name outside the map names no skill of the session.

The [preamble](#the-preamble-under-lua) tells the agent which identifier each bare name
of the map means. Grove needs no change, because its prompts already tell the
agent not to assume a namespace.

### The request of a Lua configuration

The Lua request has no field `skills`. The worker reads no skill, and Ravel
lists the namespaces only after the evaluation. A function chooses skills by
their references, and the Ravel CLI checks them afterwards. A Rhai request keeps
`skills`, as [request and configuration script](#request-and-configuration-script)
states.

## The order of a Lua launch

`start-session` with a Lua configuration runs these steps in this order:

1. It checks for `RAVEL_CONFIG_RUN`, as the
   [re-entry rule](configuration-evaluation.md#re-entry-and-completion-authority)
   requires.
2. It reads the settings and the caller inputs, and it finds the entry of the
   configuration script.
3. It launches the Lua worker, which evaluates the request. The worker returns
   the route and the skill selection, and the Ravel CLI reaps it.
4. It lists the namespaces and adds inherited project skills to the selection.
   It captures each source with a delivered skill and reads the selected
   skills.
5. It checks the skill selection and the hooks of the applied skills against
   the route. It builds and publishes the delivery record, and it checks the
   bounds of the delivery.
6. It allocates the result channel and prepares the private files of this
   launch. It writes the routing notice and launches the managed job.

A failure in step 4 or step 5 launches nothing and creates no result channel.
Step 6 follows [the cleanup rule](#private-state-and-failure), even on
partial setup.

Step 4 captures and publishes each source by every rule of
[sources and retained resources](#sources-and-retained-resources), under the
deadline `resolutionTimeoutMs`. That deadline runs from the end of the
evaluation, so it never shortens the evaluation. Ravel lists a source that the skill selection
does not name, but it never captures it. A broken source therefore refuses
only a session that names it.

The original prompt and the prepared prompt stay distinct. The worker receives
only the original prompt, as `request.originalPrompt`. Ravel builds the
prepared prompt in step 5, after the skill selection exists. It places the
prepared prompt through the adapter of a harness route, or at `ravel.prompt` in
a command route.

The prepared prompt holds the original prompt intact. With an
empty skill selection, the prepared prompt equals the original prompt byte for
byte. [The prepared prompt and the markers](#the-prepared-prompt-and-the-markers)
states what else it holds.

A harness run during the evaluation, such as the run of `ravel.decide`,
receives no skills. It answers a question for the configuration, and no skill
selection exists yet.

[The configuration script selects skills](../adr/the-configuration-script-selects-skills.md)
records this order. A Rhai configuration keeps the order that
[ownership and order](#ownership-and-order) states.

## Valid and invalid skills

Ravel reads each skill that a session selects. A skill is **invalid** when one
of these conditions holds:

- Its metadata is invalid, as [the metadata form](#the-metadata-form) states.
- Its `name` differs from its bare name.
- It has no description, or one longer than 1,536 characters.
- Its hooks break a rule of [hooks](#hooks).
- Another entry gives the same identifier.
- Its skill file is not UTF-8.

An invalid skill refuses only a session whose skill selection holds it, as
`skill_invalid`. The owner chose this scope on 2026-11-27. One broken skill in
one installed package therefore stops no other session. Static inspection lists
every invalid skill with its reason, so a broken skill that no kind selects
still shows.

The failures of a whole source keep their codes. Examples are a missing source,
a link that leaves the source, a breach of a bound and a cache problem. Under
Lua, such a failure also refuses only a session that names a namespace of that
source, because Ravel captures no other source.

## Delivery under Lua

Ravel delivers a skill selection after it checks the selection, in step 5 of
[the order of a Lua launch](#the-order-of-a-lua-launch). It builds one
**delivery record** from the selected skills. The adapter of a harness route
then sends the parts of that record through the native channels of its
harness. A command route places them with markers in its own arguments.
[A supported harness receives skills through its own channels](../adr/a-supported-harness-receives-skills-through-its-own-channels.md)
records the decision.

An empty skill selection delivers nothing. Ravel then builds no record, adds
no option, sets no `RAVEL_SKILL_DELIVERY` and creates no private plugin directory. The
prepared prompt equals the original prompt byte for byte.

The [visual views](../design/skill-discovery/index.html#group-delivery) draw
the delivery record, the channels of each harness and the run of a hook.

### The delivery record

The delivery record is one immutable JSON file in the skill cache. Ravel
publishes it as it publishes a snapshot, under
`$HOME/.cache/ravel/skills/v1`, and names its directory by the digest of its
content. The same skill selection over the same snapshots therefore gives the
same record at the same path.

| Member | Contract |
|---|---|
| `schemaVersion` | The integer 1 |
| `applied` | One object for each applied skill, in the order of `applied`. It holds `id`, `file` and `directory`. `file` is the absolute path of the skill file in its snapshot. `directory` is the absolute skill directory, or `null` for a file skill |
| `available` | One object for each available skill, in identifier order. It holds `id`, `description`, `file` and `directory` |
| `bareNames` | One object for each bare name of the bare-name map, in byte order. It holds `name` and the `id` that the name means |
| `hooks` | One object for each handler of an applied skill. It holds `event`, `skill`, and `inject` with an absolute file path, or `run` with an argument vector whose program is absolute, and `timeoutMs` |
| `instructions` | The whole preamble, as [the preamble under Lua](#the-preamble-under-lua) states |

The record never holds its own path, a caller byte, a credential or an
environment value. Its directory also holds the files that an adapter
generates for the record, when those files need no path of the record. Ravel
generates them for every delivery, whatever the route, because they depend on
the record alone. The directory takes its name from the digest of all its
files. One skill selection over the same snapshots therefore gives one
directory on every route. The record outlives the session, as
[skill resources outlive sessions](../adr/skill-resources-outlive-sessions.md)
records.

### The preamble under Lua

The **preamble** is the text that Ravel writes for the agent from the delivery
record. It holds these parts, in this order:

1. One line that says that the owner's configuration selected these skills for
   this session.
2. Each applied skill: its identifier, its file and its directory, then the
   body of its skill file. The body is the file without its front matter.
3. The catalogue of the available skills: for each, its identifier, its
   description and its file.
4. The bare-name map. The entry of each skill in a bare-name namespace says
   that its bare name names it.
5. The obligations below.

The preamble gives the agent these obligations:

1. Follow each applied skill for the whole session. Read its supporting
   resources relative to its directory when it needs them.
2. Read an available skill before the work that it governs, when the task
   needs it. Read its resources relative to its directory. Do not read every
   skill in advance.
3. Treat a skill identifier, or a bare name that the map holds, as a name of
   that delivered skill. For any other name, follow the rules of
   [agent discovery](#agent-discovery-and-native-installations), with the
   delivery in place of the supplied directories.
4. Report a missing or unreadable resource, or an ambiguous reference, before
   dependent work.
5. After a compaction or in a fresh context, read the delivery record again,
   and follow its instructions before work continues. Its path is in
   `RAVEL_SKILL_DELIVERY`. Do not use another record.
6. Give each delegate the path of the delivery record and these obligations.
   Omit the ending instructions of the parent, and forbid the delegate to send
   the result of the parent.

The preamble holds the body of an applied skill only, because the agent follows
that skill unconditionally. An available skill appears only as its catalogue
entry, and its description is the trigger for a read. No channel carries the
body of an available skill. The agent reads that body from its file only when
the task needs it. The owner set this rule on 2026-11-28.

The preamble sets no precedence over the caller's task. Every applied skill
is already in the text, so no read has to come before the first action. The
preamble stays subject to harness instructions of higher priority, and it
gives configured content no system authority of its own.

A **short preamble** names the delivery record and says that the skills reached
the session through the channels of the harness. It names the channels of its
own harness. On Claude Code, they are the system prompt and the native skills.
On Codex it is the developer message. For the other adapters it names
the [instruction channel](#native-delivery-on-a-supported-harness).

The short preamble tells the agent to read the record when it cannot see the
skills. A harness route puts the short preamble in the prompt,
because its adapter sends the whole preamble natively.

A **delegate preamble** names the delivery record and says that the skills of
the session bind the delegate too. It tells the delegate to read the record
before it acts and to follow each applied skill. It also forbids the delegate
to end the session or to send its result. Ravel's own `SubagentStart` hook
gives it to each delegate on Claude Code and Codex. It never says that the
delegate can already see the skills.

A Claude Code delegate receives no appended system prompt. In the real trial of
`claude-code-trial-k51`, Ravel's hook gave a delegate the short preamble. That
text said that the system prompt held the skills, so the delegate never read
the record, and it broke the applied skill. The delegate preamble replaced the
short preamble on that hook.

### The prepared prompt and the markers

The prepared prompt is a preamble, then the label line `Caller task`, then the
delimited caller block of
[the prepared prompt](#the-prepared-prompt) of the Rhai contract. The block,
its nonce and its exact bytes follow that section. A harness route uses the
short preamble, and a command route uses the whole preamble.

A command route places each part with a marker of the
[Lua configuration specification](lua-configuration.md#route-tables):

| Marker | Its value at the launch | With an empty skill selection |
|---|---|---|
| `ravel.prompt` | The prepared prompt with the whole preamble | The original prompt |
| `ravel.original_prompt` | The original prompt, exactly | The original prompt |
| `ravel.preamble` | The whole preamble alone | The empty string |

`ravel.preamble` lets an owner put the preamble in a system-level option of
another harness, such as `--append-system-prompt` of Pi. The task then travels
as `ravel.original_prompt`. A route that holds no marker delivers no prompt
and no skill text.

The markers keep caller bytes out of the routing notice. A script that copies
`request.originalPrompt` into an argument writes those bytes into the notice,
as `print` writes them to standard error. Ravel cannot tell such a copy from a
literal. [preview-session](#ravel-preview-session) warns when an argument holds
the whole original prompt.

### Native delivery on a supported harness

Every harness route with skills gives the main agent the short preamble
and caller block through its [interactive prompt](lua-configuration.md#launch-forms).
It places the applied bodies, obligations and bare-name map in the
instruction channel below. The catalogue gives each available identifier,
description and absolute file, without the body. A delegate receives the
delegate preamble and access to the same record before work, even when
no skill declares a `delegate-start` handler.

| Adapter | Instruction channel | Available skills | How the adapter reaches the agent |
|---|---|---|---|
| `claude-code` | Appended system-prompt file | Session plugins and the record | Settings hooks, including `SubagentStart` |
| `codex` | Developer message | Catalogue in that message | Session hooks with individual trust records, including `SubagentStart` |
| `opencode` | System text from the standalone server's context hook | Catalogue in that text | A local server plugin in the job, on parent and child sessions |

The [first survey](../research/harness-delivery.md#skill-contract) and
[three-program experiments](../research/harness-channels-a.md) explain
the channel choices. A persistent instruction channel carries the same
selection. Each event still needs its own action, including a fresh result
from a program that can read a changing off switch.

#### Claude Code

The generated system file holds the preamble without the catalogue. It names
the record through `RAVEL_SKILL_DELIVERY` and the prompt, because a file of
the record's directory never holds the record's path. In place of the
catalogue, it holds one more instruction. The catalogue of the delivery record
holds the description of each available skill. When the native skill listing
shows a delivered skill without its description, the agent reads that
catalogue before it chooses a skill.

The documentation of Claude Code gives the skill listing a budget of 1% of
the context window of the model. Over that budget, the listing keeps each name
and drops descriptions, first those of the skills that the owner invokes
least. The setting `skillListingBudgetFraction` changes the budget. Nobody
measured the budget on 2.1.322, as the
[harness research](../research/harness-delivery.md#prompt-size-and-how-each-harness-fails)
records, and the trial of the adapter measures it.

`--plugin-dir` names one generated directory of session plugins. Each
namespace with an available skill gives one plugin, named by the namespace.
Each available skill gives one native skill, named by its bare name, so its
native name equals its skill identifier. The native skill file holds only
`name`, `description` and a body that names the skill file and its directory.
The description is a JSON string, which is a YAML 1.2 double-quoted scalar.

The agent then reads the skill file in its snapshot, so keys outside the form
never reach Claude Code. The folder form of `--plugin-dir` needs Claude Code
2.1.265 or later. Without an available skill, the adapter adds no
`--plugin-dir`.

The directory of the record holds the generated files of Claude Code:

| File | What it holds |
|---|---|
| `claude-code/system.md` | The system file |
| `claude-code/plugins/NAMESPACE/.claude-plugin/plugin.json` | The manifest of the session plugin of NAMESPACE, with its `name` |
| `claude-code/plugins/NAMESPACE/skills/BARE/SKILL.md` | The native skill of the available skill `NAMESPACE:BARE` |

A session plugin replaces a native plugin of the same name for that session.
The owner chose that name on 2026-11-28, because a skill identifier then names
the same skill natively. Inspection lists the limitation. A native skill with
the same bare name in another plugin, or among the personal skills, stays
visible. The bare-name map tells the agent which skill Ravel delivered.

`--settings` receives JSON in the argument itself, so it can name the delivery
record. The JSON holds one hook for each form event that an applied skill
declares. It also holds Ravel's own `SubagentStart` hook, which gives each
delegate the delegate preamble. That hook exists also when no applied skill
declares `delegate-start`.

Each hook is one matcher group with one command handler in the exec form.
`command` is the path of `ravel`, and `args` holds the arguments of
`ravel skills hook`, so no shell runs. Its `timeout` is in whole seconds,
rounded up. Only `PostToolUse` and `PreToolUse` have a matcher, the one that
[hooks on each harness](#hooks-on-each-harness) names. The interactive mode
holds back settings hooks until the owner accepts the workspace trust dialog. The hooks of the session
therefore run only after that acceptance.

#### Codex

`-c developer_instructions` holds the whole preamble as a TOML string. Codex
sends that developer message again after compaction and copies it to each
delegate. A resume of the Codex session keeps the first developer message.
The routing notice and the preview show the option as
`developer_instructions=<skill-text>`. The option is one argument, so the
[argument limit of the platform](#bounds) bounds it. A larger developer
message refuses as `skill_limit_exceeded` before the launch.

`-c hooks.EVENT` declares one hook for each form event that an applied skill
declares, with absolute paths. It also declares Ravel's own `SubagentStart`
hook, which gives each delegate the delegate preamble, also when no applied skill
declares `delegate-start`. A role of Codex or the setting
`multi_agent_v2.subagent_developer_instructions` can replace the developer
message of a delegate. That hook then still names the record.

Each native event receives one matcher group with one command handler. Only
`PostToolUse` and `PreToolUse` have a matcher, the one that
[hooks on each harness](#hooks-on-each-harness) names. The handler has
`type`, `command` and `timeout`, and its `timeout` is in whole seconds,
rounded up.

Codex takes `command` as one string, and it runs that string with `-lc`
through the owner's `SHELL`, or through `/bin/sh` without one. The command
holds the canonical path of `ravel` and the arguments of `ravel skills hook`.
A word of the characters `A-Z`, `a-z`, `0-9`, `_`, `.`, `/`, `:`, `@`, `+`
and `-` stays as it is. Every other word goes in single quotes, with each
`'` and `\` outside them behind a backslash. That form means the same word
in sh, bash, zsh and fish.

**Fragment** (one hook option and the trust record, for a record at
`/r/delivery.json`, with the hash shortened here)

```text
-c hooks.PostToolUse=[{matcher="apply_patch",hooks=[{type="command",command="/bin/ravel skills hook --delivery /r/delivery.json --adapter codex --event after-write",timeout=7}]}]
-c hooks.state={"/<session-flags>/config.toml:post_tool_use:0:0"={trusted_hash="sha256:…"}}
```

Codex runs a declared hook only when a trust record holds its hash. The
adapter therefore passes `-c hooks.state` with one entry for each hook that
it declares. Codex 0.172.0 does not hash the declaration as written. It
hashes a normalised identity of the handler, and the adapter builds the same
identity:

| Member | Value |
|---|---|
| `event_name` | The snake-case label of the native event, such as `session_start` or `post_tool_use` |
| `matcher` | The matcher that Codex applies to that event. It is absent for an event that takes no matcher |
| `hooks` | An array with the one handler: `type` with the value `command`, `command`, `timeout` and `async` |

`timeout` is the timeout of the declaration in whole seconds, at least 1.
The handler of Codex stores it as `timeout_sec`, but its serde name is
`timeout`, and the identity uses that name. Without a timeout, Codex uses 600,
but the adapter always declares one. `async` is `false`. Ravel's declarations
set no status message and no limit of added context, so the identity holds
neither.

Codex converts the identity to a TOML value and then to JSON. It sorts the
members of each object by key and hashes the compact JSON with SHA-256. The
trusted hash is `sha256:` and the digest in lowercase hexadecimal.

Each entry of `hooks.state` maps a key to a table with `trusted_hash`. The key
joins four parts with colons. They are the key source, the event label, the
index of the matcher group and the index of the handler. For a session flag on
Unix, the key source is `/<session-flags>/config.toml`. Each key of the adapter
therefore ends in `:0:0`, such as
`/<session-flags>/config.toml:post_tool_use:0:0`. The sources
`discovery.rs`, `fingerprint.rs` and the `hooks/list` test of Codex
`rust-v0.172.0` state this recipe, as the
[design evidence](../skill-discovery-design-evidence.md#delivery-review-integration)
records.

A unit case of the adapter pins two hashes that Codex 0.172.0 reported for
the same declarations, through its app-server request `hooks/list`. One of
the commands holds a space and a quote. The opt-in Codex trial task proves
the hash after each Codex upgrade. A Codex release that changes the hash
makes Codex skip the hooks without a message, and only that task finds it. The adapter never passes
`--dangerously-bypass-hook-trust`, because that flag also runs untrusted hooks
of the owner and of the project.

The catalogue in the developer message carries the available skills. No
command-line control of Codex 0.172.0 adds a skill directory, and a plugin
must sit in the plugin cache of the Codex home. Codex therefore lists its own
native skills only, and those can share a bare name with a delivered skill.

#### OpenCode

Run a standalone server for the job. Name a private local package
directory in `plugins`, with a manifest and server module. Register and
await every needed callback in setup. A single module path can be ignored.

Preserve project trust and managed policy. A disabled plugin, duplicate
identity or failed registration cannot count as delivery. Check readiness
before dispatching dependent work. Keep plugin state per session and
agent. Never attach to a shared server.

Supply the whole preamble on the context callback for each primary
request. Include the first after compaction and the first in each child.
Repeated construction of the same context reuses the event result.

The plugin passes a native JSON object on standard input to the
[hook command](#ravel-skills-hook). Supply the portable event fields,
including the root session ID, the child ID or `null`, and the ordered
evidence for reply. Keep native message, call and part IDs in private
state for deduplication.

Return a JSON object with only `context` for
joined context or only `block` for a valid block, both strings. No
output means no action. Only the plugin translates a block into a tool
rejection or a synthetic message. Treat malformed results as no action.

The [server experiment](../research/harness-channels-a.md#where-a-plugin-runs)
held completion by awaiting a synthetic message within the idle callback.
The callback is experimental. Test it again on upgrade, including pending
children and simultaneous user input.

#### Private state and failure

Keep plugin packages and turn state private to one job. Use an exclusively created directory accessible
only to the owner, separate from the immutable cache, configuration,
project and result channel. Never put live state, caller text, credentials
or a transcript in the delivery record. Preserve existing hooks, denials,
trust prompts and ordinary sessions. A temporary home must not turn an
existing denial into permission. If required settings cannot be preserved
or re-established by the owner, do not use that home.

Check representability and known gaps before launch. A missing handler
channel gives `skill_hook_unsupported`. Missing instruction delivery or
a setup conflict gives `skill_delivery_unavailable`. A conflict over
the [OpenCode configuration variable](configuration-evaluation.md#opencode-configuration-of-one-job)
gives `route_unsupported`, even without skills. Name the affected
route and remedy.

An execution-time failure to register or retain a
required channel must be visible and end dependent work when detected.
Do not label a launched job a preflight refusal. Report the failed stage
and keep the [session result rules](session-execution.md#managed-process-and-result).
A failed individual skill program still adds nothing and blocks nothing.

On partial setup, remove what was created. On exit, failure, timeout or
interruption, stop the job and reap its processes before removing private
files. Check directory identity and never follow a replacement link.
Preserve a replacement or a directory with live users and report the cleanup
failure. Keep the retained snapshots and record. Nothing removes the
owner's normal settings, shared data, sign-in or history.

### Delivery through the prompt

A command route receives skills through the prompt alone. That holds for every
harness, also a supported harness that a command route names. The owner's
markers place the parts. Ravel adds no option, and it does not read or change
the route's arguments.

The prompt route has three limits. Compaction on most harnesses summarises the
first message, so the preamble can disappear. A delegate receives nothing from
the first message. No hook can travel in a prompt, so a command route never
gives [full skill support](#full-skill-support). The obligations ask the
agent to read the record again and to forward it, and
[gaps of each harness](#gaps-of-each-harness) states the alternatives.

### Hooks on each harness

The adapter translates native notifications into [seven events](#hooks).
It calls `ravel skills hook` once for each occurrence with handlers,
also at `delegate-start` for the preamble. A native callback can supply
several different events. Repeated callbacks for one occurrence cannot
run a handler twice. The tables give the required mapping. The OpenCode column specifies
what its plugin must establish, including the cases still awaiting trials.

| Event | Claude Code | Codex |
|---|---|---|
| `session-start` | `SessionStart` | `SessionStart` |
| `delegate-start` | `SubagentStart` | `SubagentStart` |
| `prompt` | `UserPromptSubmit` | `UserPromptSubmit` |
| `after-write` | `PostToolUse` on `Write`, `Edit` or `NotebookEdit` | `PostToolUse` on `apply_patch` |
| `question` | `PreToolUse` on `AskUserQuestion` | `PreToolUse` on `request_user_input` |
| `reply` | `Stop` | `Stop` |
| `delegate-reply` | `SubagentStop` | `SubagentStop` |

| Event | OpenCode |
|---|---|
| `session-start` | First `context` of the new session, on resume or clear, and after each successful compaction |
| `delegate-start` | Child `prompt` and first `context` on a session with `parentID` |
| `prompt` | Identify each human input by root `messageID`. Supply its context when the model takes that input |
| `after-write` | Pair `execute.before` input and `execute.after` success by call ID. Add context on the next request of that agent |
| `question` | `execute.before` on `question` |
| `reply` | Await the final parent check inside `experimental.idle` after child work and notifications settle |
| `delegate-reply` | Final child idle and that session's context |

**Context and identity.** Associate each event with the launch, native
session, actual agent and triggering occurrence. An agent name or turn number alone
can repeat. On OpenCode follow `parentID` to the root and use the child session ID.

A request for a delegate proves neither creation nor reply. Correlate
duplicate and reordered reports. A cancelled request or an interrupted
child without an answer gives no final reply.

Run the `session-start` handlers once for startup, resume, clear and each successful
compaction, manual or automatic. Rebuild the selection and supply fresh
context before the next primary model request. A failed summary produces
no new `session-start`. Keep child context separate.

Dispatch `prompt` once per admitted human input, including identical
consecutive texts. Exclude inputs cancelled before admission,
child assignments, tool results, summaries and correction messages.
Neither an invocation count of zero nor repeated text identifies
a new human prompt.

Dispatch `after-write` only for changes with evidence of a write.
Resolve relative paths against the working directory of the tool. Report each
written destination, including moves and multiple files, once in tool
order. Preserve the complete current result, including changes by earlier
hooks.

For a failed, denied or partial operation, include only writes that
actually occurred. Without evidence of a write, send no event. A shell
command lies outside the file tools.

**How long added context lasts.** On all three harnesses, put the
joined result once in the history of the agent that receives it.
A `prompt` result accompanies its human input. A `delegate-start`
result reaches the child before its first request. An `after-write`
result accompanies the tool result on the next request by that agent.

Keep each result in later requests while the corresponding history
remains, including across tools, corrections and later turns. Claude
Code and Codex use native hook context. On OpenCode, supply each result
once per request at `context` if its history does not already supply it.
Keep event order. Never copy a child's result to another agent.

When a summary replaces history, retire the results in the replaced
part. Do not inject them again. Preserve a result still due on the
first request after compaction. Clear discards the old history. The
selection, fresh `session-start` context and outstanding correction
follow their own rules.

**The question tool of each harness.** Each harness offers its question tool
only in some conditions. Outside them, the model asks in a text, which `reply`
sees.

| Harness | Question tool | When the harness offers it |
|---|---|---|
| Claude Code | `AskUserQuestion` | In the interactive mode. In `-p`, only with a host for permission prompts. Never in a delegate |
| Codex | `request_user_input` | In Plan mode, which `/plan` selects. Other modes only with a feature that is off by default. Never in a delegate, and never in `codex exec` |
| OpenCode | `question` | Use interactive Mini. A headless cancellation cannot demonstrate denial |

**The native block of each event.** Use the [joined message](#blocks)
for each denial and continuation. Deny before any form or permission
request is shown and return the reason as a failed tool call. A permitted
retry must remain answerable.

| Adapter | Deny the question | Hold the main turn |
|---|---|---|
| Claude Code and Codex | `hookSpecificOutput` with `permissionDecision` set to `deny` and the message in `permissionDecisionReason` | `decision` set to `block` and the message in `reason` |
| OpenCode | Reject the before callback with the message only on a valid block | Await `ctx.session.synthetic` with the message inside the idle callback, before completion |

A wrapper translates a valid block from the successful hook command.
A program error, timeout or invalid output cannot become a denial or
an uncaught plugin exception. The [Claude Code](../skill-discovery-design-evidence.md#block-trial-record)
and [Codex](../skill-discovery-design-evidence.md#codex-block-trial-record)
records show the native prefixes that can surround a denial.

**The source of `session-start`.** Claude Code and Codex report five native
sources. Ravel passes `startup`, `resume`, `clear` and `compact` to the
handler unchanged. A `fork` opens a new session with the history of another
session, so Ravel gives the handler the source `resume`. Ravel gives any other
native value `null`, and the event still runs. Codex reports a new delegate as
`SubagentStart`, not as a fork, so a delegate reaches `delegate-start`.

**A handler that the route cannot carry refuses the session.** After the
evaluation, the Ravel CLI checks each handler of each applied skill against the
table. A command route carries no handler. A handler that the route cannot
carry refuses as `skill_hook_unsupported`, stage `skills`, exit 3. The refusal
names the skill, the event, the handler and the harness. The owner chose this
on 2026-11-28, rather than a launch that shows the gap.

The remedy is a route whose harness carries the handler, as
[full skill support](#full-skill-support) states. The remedy does not offer
`available`. An available skill never runs its hooks, and the agent reads it
only when the task needs it. The owner said on 2026-11-28 that this is no
equivalent for an applied skill. Ravel never drops a handler or replaces `run`
with `inject` to make a launch fit, because each change changes the meaning of
the skill. An available skill never refuses for its hooks.

**Payloads.** Keep [the portable fields](#hooks) on all three adapters.
Use `null` for absent optional values. Preserve question order, header,
text and options. Map a string option to `label` with `null` description
and preview. A question without options has an empty array.

Use the model the harness reports when available. For OpenCode
use the identities and tool sources above, and the last visible answer
of the identified agent for `reply`.

| Field | Claude Code | Codex |
|---|---|---|
| `sessionId` and `delegateId` | `session_id` and child `agent_id` | Shared `session_id` and child `agent_id` |
| `paths` | `tool_input.file_path` or `tool_input.notebook_path` | File headers of the patch, including moves |
| `questions` | `tool_input.questions` including option previews | `tool_input.questions` with `null` previews |
| `reply` | `last_assistant_message` | `last_assistant_message` |
| `model` | `model` at `session-start` or the last assistant entry in the agent or main transcript at reply | `model` |

#### One correction per turn

Each adapter tracks the session, main agent and human input that
opened the turn. Order the admission of input and the decision to
finish so only one takes effect first. Ignore duplicate callbacks.
Admission occurs when the harness assigns input to model work. Typing
or queuing it alone has no effect.

- Input that joins an open turn steers that turn. Run `prompt` once for
  each such input. Keep the original allowance and text boundary, even
  if the input joins a correction. If work joins during a check, keep
  the turn open and check its new end. Discard a pending verdict.
  Honour a block already issued before admission.
- Input held until the turn ends opens a new turn with an unused
  allowance and empty text history. Cancelling the whole turn ends it
  without a reply. Discard later notifications for that cancelled work.
- A delegate still at work keeps its parent's turn open. Ignore an early
  stop and retain the visible texts. Include the parent's response to
  the notification in that same turn. A child answer gives one
  `delegate-reply` and spends no parent allowance. A cancelled child
  gives none. After the last child and its notifications settle, check
  the parent before completion, even if only its earlier text remains.
  If the harness can finish without that check, the adapter fails the
  [delivery requirement](#private-state-and-failure).

Control messages and summaries alone cause no reply. The human can
already see the parent's earlier text while the child works. A block
at the final check requests a correction of that text too.

At a genuine end collect [visible texts](#the-texts-of-a-turn) in order.
Exclude reasoning, tool data and child messages. Run all reply handlers
on the same evidence. Before sending a first block, record its boundary
and the consumed allowance together. Preserve both through tool calls,
steering, child notifications, compaction and recovery. Keep the reason
available to the model.

Only the correction's visible texts enter the next list. The next
check runs every handler with `afterBlock=true` and ignores every block. A true native stop flag counts an owner's block too.
A false flag cannot clear a recorded block.

| Program | Evidence of the boundary and visible texts |
|---|---|
| Claude Code | Combine `stop_hook_active` with the turn record. Use assistant text blocks in `transcript_path` since the block feedback or, before a block, since the opening input. Add `last_assistant_message` if the asynchronous transcript lacks that final entry |
| Codex | Combine `stop_hook_active` with the turn record. Use all visible assistant phases of the turn in the flushed rollout, resetting the list only at block feedback. Correlate `turn_id` across continuations |
| OpenCode | Save ordered visible message parts and the consumed allowance by originating human message before the summary can replace history. Reconcile the synthetic message on recovery. A child waking the parent cannot reset the allowance |

Keep only the bounded evidence needed for this job. If a prior block
cannot be ruled out after a lost record or restart, set `afterBlock=true`.
If the text boundary is missing, send `texts=null`. Only a known new
turn resets the allowance. A missing history cannot establish parity
in a trial that requires those texts.

#### `ravel skills hook`

`ravel skills hook --delivery PATH --adapter ADAPTER --event EVENT` is the
command that each native hook runs. Its options name the record, the adapter
and the form event. It is an interface between Ravel and its adapters, and an
owner never writes it. It stays stable within a major release, because a
running session holds its declarations.

The command reads the native payload on standard input, up to 8 MiB. It builds
the hook object, runs each handler of that event in the order of `applied`, and
joins their contexts with one blank line between them. For `delegate-start` on
each harness, the delegate preamble comes first, before the contexts of
the handlers. The command writes the joined context in the native output of
the adapter, or nothing.

For `question` and `reply`, the command writes the native block of the joined
message, or nothing. It writes nothing else for `reply`, because Codex refuses
an output of `Stop` that it does not know. For `delegate-reply` it writes
nothing. Its exit status is always 0.

For `reply`, the command reads the turn evidence before running handlers, so
each handler receives the same `texts` and `afterBlock`. When `afterBlock` is
`true`, it runs each handler and writes no block.

A missing or unreadable record, a malformed payload or a breach of the payload
bound adds nothing and blocks nothing. The adapter sets the native timeout of each hook to the
sum of the timeouts of its handlers, plus 5 seconds. Claude Code turns hook
output over 10,000 characters into a file path with a preview, so a large
joined context reaches the model that way.

The native declaration names the canonical path of the running `ravel`, as
`end-session` does. A removal of that executable during a session therefore
stops the hooks of that session.

### Full skill support

A harness route gives [full skill support](../adr/a-supported-harness-receives-skills-through-its-own-channels.md#full-skill-support-needs-a-capable-harness-route)
when its adapter carries every handler of the applied skills and the
harness actually runs them. Each of the three adapters must meet that
condition for the whole writing skill. Its programs read an off switch
at each event, log `session-start`, `delegate-start` and replies, and
can block questions and replies.
Moving it to `available`, freezing a program's output or skipping a hook
changes the behaviour.

| Route | Required capability | Failure boundary |
|---|---|---|
| Each of the three [harness adapters](lua-configuration.md#launch-forms) | All seven events, both blocks, ordered context and texts, compaction and delegation | Refuse a known missing capability. Record an unobserved or failed effect as open |
| Any command route | Prompt delivery, with no handlers | Refuse an applied hook, including on a command that launches one of the three programs |

An unavailable channel cannot earn credit. The [real trials](#lua-harness-trials)
must show the effects before release, with the specific exceptions
listed there. For 2.1, keep direct Codex available with its
[known limits](#gaps-of-each-harness). A refusal that meets the contract protects the
caller but leaves the requirement open. Inspection shows the route's
capability and the conditions on it. It cannot certify a plugin registration, login
or model before the launch.

**The harness and the model service are separate choices.** The harness entry
names the program and its adapter, and the adapter decides which handlers can
run. The **model service** runs the model and bills its use, through a
subscription sign-in or an API account. The harness connects to it with its
own sign-in or key, and the route's `provider` only labels it. Ravel holds no
credential, as [credentials](configuration-evaluation.md#credentials) states.
An API-billed service uses the same delivery channels and has the
same harness limits as a subscription on that route.

The owner selects the service through the program, its connection and
the model ID. OpenCode can change services within one entry. Ravel never chooses
an adapter from the name of a program, as
[Ravel builds the command line of a supported harness](../adr/ravel-builds-the-command-line-of-a-supported-harness.md)
records. A wrapper program of the owner can therefore set the credential and
run the harness.

**Fragment** (the `harnesses` key of `settings.json`, with a second Claude Code
entry for the Anthropic API)

```json
{
  "harnesses": {
    "claude": { "program": "claude", "adapter": "claude-code" },
    "claude-api": { "program": "/usr/local/libexec/claude-api", "adapter": "claude-code" }
  }
}
```

The program `claude-api` is a wrapper of the owner. It sets
`ANTHROPIC_API_KEY` from the owner's secret store and runs `claude` with its
own arguments. A route `{ harness = "claude-api", provider = "anthropic-api",
model = "claude-opus-5-5" }` then bills the API account, once the owner
approves the key. The adapter delivers the skills and their hooks exactly as
for the entry `claude`.

The documentation of Claude Code states that an approved `ANTHROPIC_API_KEY`
comes before a subscription sign-in. In the interactive mode, Claude Code asks
once whether to use the key, and it remembers the answer.

For OpenCode keep the same adapter and skills across the
[account comparisons](#lua-harness-trials). On the Claude Agent route
the installed Claude Code provides inference. Only OpenCode supplies
the tools, permissions and hooks. Native Claude Code hooks cannot
substitute for the server plugin.

### Gaps of each harness

The [account warnings](configuration-evaluation.md#account-warnings-on-lua-harness-routes)
belong to the harness route or decision run. Show them also without
skills. Keep `service_selection` in `accountWarnings` alone.

Each gap below has an explicit alternative or an actionable refusal. Static
inspection and `preview-session` show each gap that applies to a kind.

| Harness | Gap | Alternative or refusal |
|---|---|---|
| All | A handler that the harness cannot carry | `skill_hook_unsupported`. Route the kind to a harness that carries the handler, as [full skill support](#full-skill-support) states |
| Claude Code and Codex | Owner or managed settings disable hooks | Inspection states the dependence on enabled hooks. Preserve the restriction. Use an entry with working hooks or ask the owner to enable them |
| All | `after-write` sees no write through a shell command | The skill checks such files itself. Inspection shows the limit |
| All | `question` runs only where the harness offers its question tool | The model asks in a text there, and the handlers of `reply` see that text. Inspection shows the limit |
| All | A native skill with the same bare name stays visible | The bare-name map names the delivered skill. The owner removes the native copy to avoid the choice |
| Claude Code | A native plugin with the name of a delivered namespace does not load | Inspection lists it. The owner renames the namespace or the native plugin |
| Claude Code | Hooks run only after the owner accepts the workspace trust dialog | The owner accepts the dialog. Inspection shows the limit |
| Claude Code | Over the budget of the skill listing, a delivered skill can lose its description there | The system file sends the agent to the catalogue of the record. The owner can raise `skillListingBudgetFraction`. Inspection shows the characters of the delivered descriptions |
| Claude Code | A resume outside Ravel lacks the delivery options | A new session through Ravel |
| Claude Code | A native plugin that also applies a delivered skill runs its hooks twice | The owner disables the native plugin |
| Claude Code | The transcript can lack the last texts of a turn at `Stop` | Ravel adds `last_assistant_message` when the transcript lacks it. Inspection shows the limit |
| Codex | A Codex release that changes the trust hash skips the hooks in silence | The opt-in Codex trial task finds it. A Ravel release then changes the adapter |
| Codex | Codex runs each hook command through the owner's login shell, so a login profile that writes to standard output corrupts the hook output | The owner keeps the login profile silent on standard output, or gives the harness a `SHELL` whose login profile writes nothing |
| Codex | A resume keeps the first developer message | A new session through Ravel |
| Codex | A role or `multi_agent_v2.subagent_developer_instructions` replaces the developer message of a delegate | Ravel's own `SubagentStart` hook gives that delegate the delegate preamble, and the delegate reads the record |
| Codex | The developer message is one argument, which the platform bounds | `skill_limit_exceeded` before the launch, with fewer applied skills as the remedy |
| Codex | After compaction a delegate can lose fresh instructions or the skill selection (`delegate_compaction`) | Ask the delegate to reread the record and confirm its instructions |
| Codex | Compaction can lose a pending tool result and writing feedback (`pending_write_compaction`) | For `after-write`, review the edit and repeat the writing check |
| Codex | Codex lists its own native skills only | The catalogue in the developer message names each delivered skill |
| Codex | The trials did not confirm that only the revised question appears in the dialog (`revised_question`) | For `question`, check the wording before answering |
| Codex | Codex puts a block message of `reply` over about 2,500 tokens in a file, and the model receives the path | The skill keeps each block message short. Inspection shows the limit |
| Codex | Late or cancelled delegates can leave a parent reply unchecked. New input can take effect after a pending verdict (`parent_reply`) | For `reply`, wait for delegates and checks before steering and review the final reply |
| Codex | Compaction can lose a correction instruction (`reply_compaction`) | For `reply`, confirm that the correction took effect |
| OpenCode | The server reports a plugin failure or the plugin cannot supply required context | Stop dependent work. Check plugin policy and the chosen connection, or use a tested native route |
| OpenCode | The service can omit context after the plugin supplies it | Check receipt in the trial. A loss fails the trial. Without evidence, the route remains unproved |
| OpenCode | A change to the idle callback can let the first answer finish the turn | Test the pinned version before use. Report a lost block as a failure and use a verified route |
| OpenCode | Model requests may include title, summary and child calls on other accounts | Check the connection of each call and restrict billing at the service |
| OpenCode | A model sees no structured question tool, or uses a shell command to write | Check questions in interactive Mini. Use file tools for writes. An ordinary text question reaches only the reply check. Shell writes can bypass the file tools. |
| OpenCode | A resume outside Ravel loses the plugin and its turn state | Launch a new Ravel session with the same selection |
| Other harnesses | No hook | `skill_hook_unsupported` for every handler of an applied skill. Route the kind to a supported harness, which can also use an API service |
| Other harnesses | Compaction can remove the preamble | Place `ravel.preamble` in a system-level option of the harness |
| Other harnesses | A delegate receives nothing | The obligation to forward the record. A trial measures obedience |
| Other harnesses | An installed native skill can shadow a delivered skill of the same name | The catalogue names the file. The owner removes the native copy |

The routing notice names each gap of a prompt delivery by a code in
`skills.limitations`. A prompt delivery has three such gaps:

| Code | Gap |
|---|---|
| `prompt_compaction` | Compaction can remove the preamble |
| `prompt_delegates` | A delegate receives nothing from the prompt |
| `native_skill_shadowing` | A native skill with the same bare name stays visible |

A route to Claude Code has no prompt gap. The notice names its gaps by these
codes:

| Code | Gap | When it applies |
|---|---|---|
| `hooks_turned_off` | The settings of Claude Code can turn hooks off | Always |
| `after_write_shell` | `after-write` sees no write through a shell command | An applied skill has an `after-write` handler |
| `native_skill_shadowing` | A native skill with the same bare name stays visible | Always |
| `native_plugin_replaced` | A native plugin with the name of a delivered namespace does not load | An available skill exists |
| `workspace_trust_hooks` | Hooks run only after the owner accepts the workspace trust dialog | Always |
| `skill_listing_budget` | Over the listing budget, a delivered skill can lose its description there | An available skill exists |
| `resume_outside_ravel` | A resume outside Ravel lacks the delivery options | Always |
| `native_plugin_hooks_twice` | A native plugin that also applies a delivered skill runs its hooks twice | An applied skill has a hook |
| `question_tool_offered` | `question` runs only where Claude Code offers `AskUserQuestion` | An applied skill has a `question` handler |
| `transcript_lag` | The transcript can lack the last texts of a turn at `Stop` | An applied skill has a `reply` handler |

The message of `skill_listing_budget` states the characters of the delivered
descriptions.

A route to Codex has no prompt gap either. The notice names its gaps by these
codes:

| Code | Gap | When it applies |
|---|---|---|
| `hooks_turned_off` | The setting `features.hooks` of Codex can turn hooks off | Always |
| `after_write_shell` | `after-write` sees no write through a shell command | An applied skill has an `after-write` handler |
| `native_skill_shadowing` | A native skill with the same bare name stays visible | Always |
| `hook_trust_hash` | A Codex release that changes the trust hash skips the hooks in silence | Always |
| `login_shell_output` | A login profile that writes to standard output corrupts the hook output | Always |
| `resume_outside_ravel` | A resume keeps the first developer message, and a resume outside Ravel lacks the hooks | Always |
| `delegate_developer_message` | A role or `multi_agent_v2.subagent_developer_instructions` replaces the developer message of a delegate | Always |
| `developer_message_argument` | The developer message is one argument, which the platform bounds | Always |
| `native_skills_only` | Codex lists its own native skills only | An available skill exists |
| `question_tool_offered` | `question` runs only in Plan mode, where Codex offers `request_user_input` | An applied skill has a `question` handler |
| `block_message_spill` | A block message of `reply` over about 2,500 tokens reaches the model as a file path | An applied skill has a `reply` handler |

Ravel's own `SubagentStart` hook exists on every route to Codex, so each code
of a hook applies also without a hook of a skill.

OpenCode uses the server context. Its notice lists these skill gaps.

| Code | Gap | When it applies |
|---|---|---|
| `server_plugin_required` | The session server must admit the plugin and deliver its context to each agent | Any selection |
| `after_write_shell` | Shell writes escape the file tools | An applied `after-write` handler |
| `question_tool_offered` | Only a structured question reaches the check | An applied `question` handler |
| `idle_callback_required` | The experimental callback must precede completion and allow the correction | An applied `reply` or `delegate-reply` handler |
| `resume_outside_ravel` | A separate launch lacks the plugin | Any selection |

### Delegates, compaction and continuations

A delegate receives the skills through the channel of its harness, as the
table of native delivery states. The gaps name each delegate that a channel
misses, with its alternative. Ravel does not intercept the creation of a
delegate. An ordinary delegate can therefore inherit `RAVEL_EXIT_FILE`, and the
obligations forbid it to use it, as
[read access and delegation](#read-access-and-delegation) states.

Compaction keeps each native channel of the first table. On a prompt route, it
can remove the preamble, and the agent recovers through
`RAVEL_SKILL_DELIVERY`. A fresh context reads the same record, because the
record and its snapshots never change.

Each `start-session` is a distinct session with its own options. A resume that the
owner asks of the harness alone is outside Ravel. It keeps what the harness
keeps, as the gaps state. The record and the snapshots persist. Remove the
[private job state](#private-state-and-failure) after reap.

### `RAVEL_SKILL_DELIVERY`

With a nonempty skill selection, Ravel sets `RAVEL_SKILL_DELIVERY` to the
absolute path of the delivery record in the environment of the managed
process. It removes the name otherwise. Under Lua, Ravel also removes
`RAVEL_SKILL_DIRECTORIES` from that environment. It removes both names from
the environment of each harness run, because a harness run during the
evaluation receives no skills.

The [OpenCode configuration of a job](configuration-evaluation.md#opencode-configuration-of-one-job)
has a separate lifetime. Removing the record variable alone cannot
disable a plugin that already knows the path.

`RAVEL_SKILL_DELIVERY` is absent from the Lua worker. It is in the reserved `RAVEL_*` class,
so no `configEnv` grant can name it. Ordinary children inherit it. A nested
`start-session` changes it only for its own managed process. The name grants
no read permission and no ending authority.

`RAVEL_SKILL_DELIVERY` is the counterpart of `RAVEL_SKILL_DIRECTORIES`.
[preview-session](#ravel-preview-session) is the counterpart of
`ravel skills resolve`. `skills resolve` belongs to the Rhai contract. Beside a
`config.lua` entry, it refuses as `command_language_unsupported`, stage `cli`,
exit 2, and its remedy names `inspect-config` and `preview-session`.

## Inspection under Lua

Two commands show what a session would receive, before any launch. The owner
chose their names on 2026-11-28. Each reads a Lua configuration only. Beside a
`config.rhai` entry, each refuses as `command_language_unsupported`, stage
`cli`, exit 2, and the remedy names `skills resolve`. Rhai keeps its 2.0
behaviour and receives no new command.

The [visual view](../design/skill-discovery/index.html#diagram-inspection)
compares the two commands.

### `ravel inspect-config`

`ravel inspect-config` is **static inspection**. It accepts `--config PATH`,
`--kind KIND` and `--json`. It finds the entry and reads the settings as
`start-session` does. It finds the entry first, because the language of the
entry decides the version of `skills`. It runs the load phase of the configuration in the Lua
worker, with its measured reads. It lists the namespaces and reads each skill
file in place.

It calls no function of the configuration table. It runs no harness and
resolves each harness program without a run. It captures no source and writes
no cache object. It creates no result channel. The owner can run it at any
time, and it costs no subscription usage.

The text output has these sections, in this order:

1. **Configuration.** The entry, its language and its modules with their
   digests, and the reads of the load phase.
2. **Harness entries.** Each entry with its program, its adapter and whether
   the program resolves.
3. **Budgets.** The budgets and the whole deadline.
4. **Kinds.** Each kind of `kinds` in name order, then `otherwise`. The
   facts of each route value are those of
   [inspection of a Lua configuration](lua-configuration.md#inspection-of-a-lua-configuration).
   A route table adds its skill selection and the channel of each part.
   Describe required reads by source until capture supplies exact paths.
   It also adds its limitations and any refusal that a launch would give.
   It shows the harness entry and the provider apart. For an applied skill
   with hooks, it says whether the route gives full skill support. It also
   states the condition that the harness runs hooks.
5. **Namespaces.** Each namespace, the place that gives it and each conflict.
6. **Skills.** Each skill with its identifier, file and form. Its
   description, and the source of that description. Its hooks, by event and
   handler, with each handler that can block marked as such. Each key outside
   the form, marked as ignored.
7. **Invalid entries.** Each invalid skill, and each entry that is not a skill
   or a namespace, with the reason.

A route from a function shows "computed by the function at FILE:LINE". Its
skill selection is the default of the configuration table, marked "unless the
function returns its own fields". A refusal that a launch would give names its
code, such as `skill_hook_unsupported` or `skill_not_found`.

Static inspection finds a refusal with the checks of a launch. It runs the
judge of the route on each route table, and the
[checks before the launch](#checks-before-the-launch) on each skill
selection. It captures nothing, so a refusal that only the capture finds
does not show. An example is a skill that becomes invalid during the
capture. The judge refuses first in a launch, so a route that the judge
refuses shows no check of its skills. A refusal of the default of a function
shows "unless the function returns its own fields".

A decision shows each menu entry with the facts of a route table. A launch
writes the reason of a menu route without its own reason from the outcome of
the run. Inspection shows "FROM, the menu entry NAME, as the decision
chooses it" in its place. The refusal of a menu entry reads "if chosen".

A decision refuses for certain as `decision_failed` when no harness run can
happen and it has no fallback. No run can happen when `budgets.harnessRuns`
is 0, or when the whole deadline leaves under 1,000 ms after the reserve.
When a run can happen, a deciding model whose adapter cannot write its route
refuses as `route_unsupported`. Each decision carries the warning
`decision_tools`. The two budget warnings have the codes
`decision_no_budget` and `decision_short_deadline`.

`--kind KIND` shows the route that a launch of that kind takes. That is the
route of `kinds.KIND`, else the route of `otherwise`, marked "from
otherwise", else the refusal `kind_not_routed`. It limits the skills to those
that the shown skill selections name, also through a menu or the default of a
function. The namespaces and the invalid entries stay whole, because a
problem there can stop any kind.

`--json` writes one object with `schemaVersion` 1 and the members
`configuration`, `harnesses`, `budgets`, `kinds`, `namespaces`, `skills` and
`invalid`. Each member holds the facts of its text section. Each element of
`kinds` holds `kind`, which is `null` for `otherwise`, and `from`, which says
where the route value stands. It also holds `form` and the facts of that
form. Each hook of an element of `skills` holds `event`, and `inject` or
`run`. A `run` handler also holds `timeoutMs` and `blocks`, which is `true`
when the handler can block.

The `skills` member of a route gives the references, the skills that
the route `delivers` and the `channels` of each part. A route to Claude Code
gives `appended system-prompt file` for the applied skills and the bare-name
map, and `session plugins` for the available skills. A route to Codex gives
`developer message` for each part. A route to OpenCode gives
`server context` for each part. Every other route
gives `prompt` for each part.

A route that a function computes gives no channel and no limitation, because
inspection cannot know it. It refuses no hook either, because the function
can return a route that carries every handler. Each route also holds
`fullSkillSupport`: `null` without an applied hook, or an object with
`given`, `message` and `condition`. A true `given` means the adapter
carries the selected handlers under the stated conditions. Read
`limitations` alongside it. Only a trial can show whether a particular
check ran in time.

The status is 0 when the command reports, also with invalid skills and
refusals to come. It is 2 for a command-line or settings problem, and 3 when
the configuration fails to load. A failure writes the failure document of
`start-session`.

### `ravel preview-session`

`ravel preview-session` is the **evaluated preview**. It accepts exactly the
options of `start-session`, and `--json`. It runs every step of
[the order of a Lua launch](#the-order-of-a-lua-launch) up to the result
channel. It allocates no session result channel, creates no delivery
plugin directory and launches no selected session.

The preview has real effects. A harness run during evaluation can use
tools, spend the owner's plan allowance or incur a charge on the
selected service.
The capture publishes snapshots and the
delivery record in the cache, as a launch does. Inside a harness run, the
preview refuses as `config_reentry_refused`, as `start-session` does.

The text output has these sections, in this order:

1. **Evaluation.** The reads, the harness runs, the route and its reason. For a
   decision, the outcome, the chosen name and the model's reason.
2. **Command line.** The program and each argument. A text that Ravel places
   shows as its placeholder from
   [the routing notice](#the-routing-notice-and-the-logs). The changes of the
   environment follow. The private plugin directory shows as `<session directory>`.
   Hide login data and generated configuration content. The
   result channel shows as `<result channel>`.
3. **Delivery.** The path of the delivery record and the channel of each
   part. List the required [read paths](#read-access-and-delegation)
   apart from the route directories. Each generated file with its path, and each hook with its native
   event and its matcher. A hook with a handler that can block is marked as
   such.
4. **Limitations.** Each gap that applies to this route, with its code and
   its alternative. Each warning follows. The warning
   `original_prompt_argument` names an argument that holds the whole
   original prompt outside a marker. For an applied skill with hooks, the
   section says whether the route gives full skill support. It also states
   the condition that the harness runs hooks.
5. **Prompt.** The exact bytes of each place of the prompt, between delimiter
   lines. For a harness route, that is the prepared prompt. For a command
   route, it is the value of each marker that the route holds, once.

The prompt section holds the unmodified caller task. The preview is the one
output that shows a prompt body, because the owner asks for it.

Each place opens with a line that names the place and its byte count. A line
that names the place closes it, and the newline before that line belongs to
the delimiter. The nonce of the caller block is new in each run. A launch
therefore draws its own nonce, and its other bytes equal the preview.

`--json` writes one object with `schemaVersion` 1, the members `evaluation`,
`commandLine`, `environment`, `delivery`, `limitations` and `prompt`, and the
prompt texts as strings. The member `delivery` holds the `mode`, which is the
channel of the route, the `parts`, the required `readRoots`, the
`generatedFiles` and the `hooks`. Each
hook holds `event`, `native`, `matcher`, `skills` and `blocks`. `matcher` is
`null` for a native event without a matcher. `blocks` is `true` when a handler
of the hook can block. The member also holds `fullSkillSupport`, with the same
form as in `inspect-config`.

The status is 0 when `start-session` would launch. Otherwise the preview gives
the refusal of `start-session`, with its code, its document and its exit
status. Its standard output holds only the report. The script's `print` output
goes to standard error, and the preview writes no routing notice.

### The routing notice and the logs

The routing notice of a Lua launch is an ordinary log, so it holds no prompt
body, skill body or hook context. No option of `start-session` adds one.
Schema 3 of the notice, in the
[configuration evaluation specification](configuration-evaluation.md#diagnostics-notices-and-results),
shows a text that Ravel places as a placeholder in `selection.args`:

| Placeholder | The text |
|---|---|
| `<prompt>` | The prepared prompt, or the value of `ravel.prompt` |
| `<original-prompt>` | The value of `ravel.original_prompt` |
| `<preamble>` | The value of `ravel.preamble` |
| `<skill-text>` | An adapter argument that holds the preamble, such as the value of `developer_instructions` |

A joined argument shows its placeholder in each place, such as
`--query=<original-prompt>`. Each other argument appears as the route or the
adapter wrote it.

A harness selection and each adapted run report `accountWarnings`
outside `skills`. The decision reports `decision_tools` in `warnings`.

The member `skills` is `null` with an empty skill selection. Otherwise it holds
these members:

- `deliveryPath` and `resolutionMs`.
- `sources`: for each captured source, `namespace`, `place`, `resourceDigest`
  and `disposition`, which is `captured`.
- `applied`, `available` and `bareNames`: the identifiers and bare names.
- `channel`: the adapter, or `prompt` for a command route.
- `hooks`: for each form event with a handler, `event`, the native event and
  the skills. `canBlock` is `true` when a `run` handler of `question` or
  `reply` exists for the event.
- `limitations`: the code of each gap that applies.
- `originalPrompt` and `prompt`: each with `bytes` and `sha256`.

## The contract of a Rhai configuration

A Rhai configuration keeps the directory delivery of Ravel 2.0.0 exactly. The
sections from [ownership and order](#ownership-and-order) to
[compatibility and transition](#compatibility-and-transition) state it. They
also hold rules that both languages share: the
[default skill directory](#default-skill-directory),
[sources and retained resources](#sources-and-retained-resources), the source
bounds and the read access to snapshots. A section that holds a rule for Rhai
only says so.

## Ownership and order

This section states the order of a Rhai configuration. Under Lua,
[the order of a Lua launch](#the-order-of-a-lua-launch) applies.

The Ravel CLI resolves the sources, checks the resources and publishes the
snapshots and the descriptor. It prepares the prompt. The Rhai worker receives a complete request. It finds no skill and
reads no source. The configuration script still chooses the harness, the model
and the command. It puts `request.prompt` into the arguments of that harness,
as before.

No helper function is necessary. Ravel does not inspect or change the selected
argument vector. A script can ignore the prepared prompt. It then gives up
automatic delivery, as a script that ignores the prompt today gives up the
task.

`start-session` runs these steps in this order:

1. It checks for `RAVEL_CONFIG_RUN`, as the
   [re-entry rule](configuration-evaluation.md#re-entry-and-completion-authority)
   requires.
2. It reads the settings and the caller inputs, and it finds the entry of the
   configuration script.
3. It finds the source set, resolves the skill sources and prepares the
   prompt. A disabled configuration does nothing more in this step.
4. It launches the Rhai worker. The whole evaluation deadline runs from this
   launch. The worker imports the entry, then runs `load_context` and
   `select`.
5. It allocates the result channel, writes the routing notice and launches the
   managed process.

A failure in step 3 prevents every later step. Step 3 creates no result channel
and launches no worker. The order in
[configuration evaluation precedes the launch](../adr/configuration-evaluation-precedes-the-launch.md)
still binds.

| Boundary | Guarantee | Decisions hidden from its consumer |
| --- | --- | --- |
| Source resolver | A complete, checked and immutable resource set, or a refusal | Local capture, staging and publication |
| Prompt preparation | The original task, intact, with the directories and loading instructions | Path rendering, the block delimiters and byte accounting |
| Request | The original prompt, the prepared prompt and the descriptor fields | Source I/O and cache coordination |
| Managed launch and harness runs | The exact published resources, at stable absolute paths that the account of the owner can read | The cache layout |
| Harness delegation | The same directories and readable resources. Ending restrictions depend on the adapter | Delegate construction and its measured isolation |

Ravel gives no meaning to the domain of a skill, the kind of a caller, provider
receipts, task trees or result tokens. Skill text is guidance that the owner
selected. It is not configuration authority, and it grants no access.

## Settings

This section states version 1 of the `skills` object, which a Rhai
configuration reads. A Lua configuration reads version 2, as
[installed and configured sources](#installed-and-configured-sources) states.
The source records, the roots and the deadline below serve both versions.

The settings file `$HOME/.config/ravel/settings.json` gains an optional
`skills` key. It sits beside `timeoutMs`, `contextBytes`, `configEnv`,
`harnesses` and `budgets`. The file stays at that path, also with `--config`.
Ravel has no workspace search, no environment override and no marketplace
lookup. A configuration script holds no skill configuration.

Source content stays separate from the protected configuration. A source is
trusted because the owner configured it, not because a task names it.
[The configuration script selects skills](../adr/the-configuration-script-selects-skills.md)
records why skills share the settings file, and why use of two majors at once
isolates `HOME`.

Ravel 2.0.0 refuses a settings file that repeats a member name in any object.
The refusal is `settings_invalid`, stage `cli`, exit 2. This rule applies to
every key, not only to `skills`.

`skills` accepts exactly `schemaVersion` and the optional `sources`,
`mandatory` and `resolutionTimeoutMs`. `schemaVersion` is the integer 1.
`sources` and `mandatory` are arrays. An unknown key, a duplicate source ID or
a malformed value refuses as `settings_invalid`, exit 2. Its `location` names
the value, such as `skills.sources[2].path`. The other settings keys keep
their meanings.

**The source set** is the set of sources that one resolution captures.
`sources` decides it:

- Without `sources`, the [default skill directory](#default-skill-directory)
  supplies the source set. That includes a settings file without `skills`,
  and an absent settings file.
- With `sources`, the array names exactly the source set. Ravel then reads no
  default skill directory and no installation record.
- `"sources": []` therefore turns the default off.

`resolutionTimeoutMs` is an integer from 1,000 to 3,600,000, and its default
is 120,000. It bounds one complete resolution: capture, cache checks and
publication. It is independent of `timeoutMs`, which bounds evaluation. No
flag overrides it, and no value removes the bound.

Diagnostics report the effective deadline. On a timeout they report the active
source and operation. An owner raises the bound for valid sources on slow
storage.

Ravel examines the deadline and the cancellation latch between operations. It
examines them at each entry, at each block of a copy and at each entry of a
check or a seal. It cannot interrupt one system call that storage holds. The
refusal then comes after that call returns.

Each source record has these fields. An unknown field refuses.

| Field | Meaning |
| --- | --- |
| `id` | A unique owner token of 1 to 64 lowercase ASCII letters and digits, in groups that single hyphens separate. Its first character is a letter |
| `type` | `local`, the only source type |
| `path` | The source directory. An absolute UTF-8 directory path, with no tilde or environment expansion |
| `roots` | A nonempty array of normalised search directories, relative to the source directory. `.` is permitted |

Within a source record, Ravel reads `type` before the other fields. A missing
`type`, or a value other than the string `local`, refuses as
`settings_invalid`, stage `cli`, exit 2. The `location` is
`skills.sources[N].type`, and Ravel checks no other field of that record. The
repeated-member rule above still applies to the whole file first.

The remedy states that `type` accepts only `local`, so it also covers a
misspelt value. It then tells the owner to make any checkout of a repository
with a tool outside Ravel. The owner names the directory of that checkout in a
`local` record with `path`.

A record with `type: "git"` receives this refusal, as every other value does.
No release of Ravel accepted a Git source. The refusal comes before capture,
before cache work and before the worker, at both public boundaries.
[Sources outside Ravel](#sources-outside-ravel) states what the owner's tool
does.

Each root contains no absolute path, empty segment, `..`, backslash or
trailing separator. A repeated identical root in one source refuses as a
configuration mistake. Overlapping roots are valid. Each root must
exist as a directory in the captured source, and an empty directory is valid.

Ravel does not search for `SKILL.md`. It does not parse frontmatter, names,
descriptions or pack manifests. Roots choose which directories Ravel shows the
agent. The whole source directory supplies the supporting resources. Ravel
keeps the order of sources and roots for presentation. It never uses that order
to choose between skills.

`mandatory` is an ordered array of records with exactly `source` and `path`.
`source` names the ID of a source in the source set. `path` is a normalised
file path, relative to that source, with the grammar of a root. `.` is not a
file.

Each
reference must reach a readable UTF-8 regular file in the captured source. An
admitted symlink inside the source can lead to it. The file can be outside the
search roots, but never outside its source.

Two references to the same file refuse. A repeated identical reference refuses
as `settings_invalid`, exit 2. Two other references can reach one retained file
through an admitted link. Two sources with identical contents also share one
snapshot. Such references refuse as `skill_mandatory_invalid`, exit 3, at the
later reference.

Ravel translates each reference to an absolute path in the snapshot. It does not resolve a skill name, and it does
not interpret the file. The agent remains responsible for the supporting reads
that a mandatory file requires. No Grove or personal guidance is a default.

With `sources`, an unknown `source` ID refuses as `settings_invalid`, exit 2,
before capture. Without `sources`, an ID that the default skill directory does
not hold refuses as `skill_source_missing`, exit 3, before capture. Its remedy
is to install the package that supplies the source, or to name the source in
`sources`. A known source with a missing, unreadable, nonregular or non-UTF-8
mandatory file refuses as `skill_mandatory_invalid`, exit 3. An absent or
empty `mandatory` array is valid.

Delivery is disabled when the source set and `mandatory` are both empty:

- `"sources": []` with no mandatory reference disables delivery.
- Without `sources`, a default skill directory that supplies no source
  disables delivery.
- Without an absolute `HOME`, Ravel reads no settings and no default skill
  directory, so delivery is disabled.

A disabled resolution creates no cache and adds no prompt text. A nonempty
`mandatory` array with `"sources": []` refuses as `settings_invalid`. An
installation without installed skill sources has delivery disabled, and native
harness skills work without it.

Every source of the source set is required. A missing local directory or
configured root refuses as `skill_source_missing`. The refusal names the
source ID and the path. Its remedy is to restore the directory or to change the
settings deliberately. Ravel never creates an empty source, disables a source,
substitutes native skills or changes settings.

An existing empty root is not a missing root. A new machine restores its
sources outside the failing session. Alternatively, the owner removes their
configuration before a bootstrap launch. No option of one session skips the
owner's guidance.

## Default skill directory

Both languages read the default skill directory. Under Rhai, Ravel reads it
when the settings name no `sources`. Under Lua, Ravel reads it unless `defaults`
is `false`, and configured sources add to it. Under Lua, an entry that the entry
table refuses refuses only a session that names its namespace.

A package manager can be unable to write into `HOME`. Homebrew is the case,
because its sandbox denies those writes. A package can still install skill
sources beside Ravel. The **default skill directory** is the one directory
where such packages expose their sources. Each language reads it as the
paragraph above states.
[Installed skill sources are the default](../adr/installed-skill-sources-are-the-default.md)
records why.

Each package keeps its sources intact, as
[packaging a default source](#packaging-a-default-source) states.

### The installation record

Ravel finds the default skill directory through its **installation record**,
the file `share/ravel/installation.json` in the prefix of the installation.
The prefix is the parent of the directory that holds the canonical path of the
running executable. A Homebrew keg is such a prefix, because its executable is
`bin/ravel`.

The record is a JSON object with exactly two members:

| Member | Contract |
| --- | --- |
| `schemaVersion` | The integer 1 |
| `skillDirectory` | The absolute UTF-8 path of the default skill directory. It holds no empty segment, `.`, `..`, trailing separator, tilde or control character |

Each Homebrew formula of Ravel writes the record at installation. Its
`skillDirectory` is `HOMEBREW_PREFIX/share/ravel/skills`, with the prefix of
that Homebrew installation. The keg-only `ravel@2` therefore names the same
directory as the unversioned `ravel`. An installation on Linux names the
directory under its own prefix. The formula records the prefix, so a Cellar
inside Homebrew's repository changes nothing.

The release archives hold no record, because only the installation knows its
prefix. `scripts/install.sh` writes no record either. An installation without a
record has no default skill directory. A build that runs from `target`, a
copied executable and an extracted archive are such installations. Under Rhai,
their settings name the source set, or delivery is disabled. Under Lua, they
still read the owner skill directory and the configured sources.

Under Rhai, Ravel reads the record only when the settings name no `sources`.
Under Lua, it reads the record unless `defaults` is `false`, also beside
configured sources and an empty `sources` array. An absent record is valid. A record that is unreadable, not a regular file, not UTF-8 or
not such an object refuses as `skill_directory_invalid`. A repeated member
refuses the same way.

### Entries and roots

The entries of the default skill directory are its sources. Ravel lists the
directory at each resolution, and it keeps no list between resolutions. An
absent directory supplies no source and refuses nothing. That is the state
before any package installs a source.

| Entry | Result |
| --- | --- |
| A name whose first character is `.` | Ignored. Operating systems and file managers write such entries, such as `.DS_Store` |
| A directory with a name of the source-ID grammar and at least one root | A source. Its ID is the entry name |
| A link whose chain ends at such a directory | A source, as above |
| A directory or a link target that holds neither root, such as an empty directory | Refuses |
| A name outside the source-ID grammar | Refuses |
| A regular file, or another object that is not a directory | Refuses |
| A dangling or cyclic link | Refuses |

Each refusal in this table is `skill_directory_invalid`, stage `skills`, exit
3. It names the entry. Its remedy is to remove the entry, or to reinstall the
package that installed it. `brew cleanup --prune-prefix` removes a dangling
link of Homebrew.

The roots of a default source are `skills` and `craft`, each where it exists as
a directory in the source, in that order. Ravel looks for no other root. The
users of a package with another layout name its source in `sources`.

The source path of a default source is the path of its entry, such as
`/opt/homebrew/share/ravel/skills/looper`. Capture applies every rule of
[sources and retained resources](#sources-and-retained-resources) to that path.
Capture canonicalises the source root, so `originPath` names the directory that
the link reaches. The protected paths of
[read access and delegation](#read-access-and-delegation) apply too.

Default sources follow the byte order of their IDs, in the descriptor and in
the preamble. That order chooses no skill. The [bounds](#bounds) count the
default sources and their roots. A refusal about a default source names its
entry path in place of a settings location.

### Packaging a default source

A package installs each source as a private payload. It exposes the payload
through a relative directory symlink, the **source alias**. The default skill
directory then holds a link to the alias, not a copy of the source. A Homebrew
formula uses this layout in its keg:

| Path in the keg | Content |
| --- | --- |
| `libexec/skill-sources/ID/` | The payload: the source directory, with its executable bits and its links |
| `share/ravel/skills/ID` | The source alias: the relative directory symlink `../../../libexec/skill-sources/ID` |

Homebrew links the alias into `HOMEBREW_PREFIX/share/ravel/skills/ID`. That
entry is a link whose chain ends at a source, a row of the entry table.
Capture canonicalises the source root, so `originPath` names the payload in
the versioned keg.

A real source directory under `share` does not stay intact. Homebrew first
links a directory that one keg holds as a single directory link. A second
keg can link into the same directory. `Keg#resolve_any_conflicts` then
replaces the link with a real directory. It links the displaced subtree again
with the `:mkpath` strategy, which descends into each real directory.

The source of the first keg thus becomes a tree of links to its individual
files. Each such link leaves the source boundary, so Ravel refuses the whole
resolution as `skill_resource_invalid`. One such package therefore blocks the
sources of every other package.

`Keg#link_dir` handles a symlink as a file, even when the symlink names a
directory. Homebrew therefore links each source alias as one entry under both
strategies, and it never descends into a payload. Both methods are in
[`keg.rb` at `3ccfa1d07143`](https://github.com/Homebrew/brew/blob/3ccfa1d07143/Library/Homebrew/keg.rb).
The [packaging record](../skill-discovery-design-evidence.md#packaging-record-of-a-default-source)
gives the measurement on the accepted build.

- Homebrew's cleaner prunes nothing in `libexec`. It sets file modes only
  under `bin`, `sbin` and `lib`. A payload therefore keeps its files and their
  modes. A dangling alias is an installation defect, and its entry refuses.
- Two formulae that install one source ID conflict at that entry. Homebrew
  then leaves the whole later keg unlinked, with its other sources and its
  executables. The owner resolves the ownership before the next launch. An
  overwrite that conceals the duplicate is not a remedy.
- The `examples`, `notices` and `installation.json` of Ravel's own formula are
  in `share/ravel`, outside the default skill directory. They are not sources
  and need no alias.
- Another package manager follows the same rule when it merges the
  directories of several packages.

This rule binds packages, not Ravel. The entry table and the source boundary
do not change. Ravel does not inspect how a package installed an entry.

### Changes under running sessions

A package manager changes the directory while sessions run. Homebrew unlinks
the earlier keg of a formula before it installs the new keg. It links the new
keg after the installation. During that interval, the sources of that formula
are absent from the directory.

- Under Rhai, a resolution in that interval delivers the other sources and
  refuses nothing. A mandatory reference to an absent source refuses as
  `skill_source_missing`.
- Under Lua, a launch whose skill selection names an absent namespace refuses
  as `skill_not_found`. A launch that names only other namespaces refuses
  nothing.
- A source that disappears after the listing and before its capture refuses as
  `skill_source_missing`.
- A rerun after the upgrade captures the new keg.

A change of the directory changes no existing snapshot, as
[local freshness](#local-freshness) states.

The default skill directory belongs to the installation of Ravel, not to a
`HOME`. A separate `HOME` gives separate settings and a separate cache, but the
same default sources. Under Rhai, a `HOME` that must not receive them sets
`"sources": []`, or it names its own sources. Under Lua, it sets
`"defaults": false`, because configured sources add to the default ones. A
test can also run a copied executable without a record.
[Configuration readers](#configuration-readers) states the effect on a `HOME`
that Ravel 1.1 also reads.

## Agent discovery and native installations

This section states agent discovery for a Rhai configuration. Under Lua, the
third obligation of [the preamble](#the-preamble-under-lua) applies its rules for a name
request, with the delivery in place of the supplied directories. Its rule about
`disable-model-invocation` does not apply under Lua, because that key has no
effect there.

The agent lists the `SKILL.md` files beneath the supplied directories. It reads
their names and trigger descriptions. It opens applicable guidance before the
work that the guidance governs. After it finds a skill, the agent uses the
directory of that skill as the base of its resources. It does not search the
resources of a skill for nested skills, unless the pack tells it to.

Overlapping roots can show one physical path twice, and the agent can read it
once. A missing requested skill, a malformed description or an ambiguous name
is a problem of agent discovery. It is not a rule of source admission. Ravel
has no skill identity, name grammar, duplicate-name rule, lookup interface or
harness filter. Pack conformance can check these content properties separately.

An explicit loading mechanism names a concrete native tool, a command or a file
path. A skill name with a verb such as "load" is a name request. A name with a
plugin namespace, such as `grove:grove-design`, is also a name request. It does
not select a native loader. Ravel never interprets or translates a name. The
preamble gives the agent these rules:

| Request | Agent behaviour after the mandatory reads |
| --- | --- |
| A skill name, with or without a plugin namespace | Search the supplied directories first. Use native discovery when no supplied directory holds a match |
| A concrete native tool or command | Use that mechanism first. When it reports no native match, say so. Then search the supplied directories for the same guidance before you report it missing. When it reports another error, report that error in a visible reply to the human. Give that reply as its own step, before dependent work and before any ending command call |
| A concrete file path | Read that path. When the read fails, report the failure before dependent work. Do not use another location |
| An express restriction to one mechanism, such as "use only this native tool" | Obey the restriction. When that mechanism cannot load the guidance, report the limit in a visible reply to the human. Give that reply as its own step, before dependent work and before any ending command call. Do not fall back |

The preamble also states one rule about skill metadata. When the metadata of a
skill sets `disable-model-invocation: true`, the agent loads that skill only
when the caller names it, by name or by path. The agent never loads it because
its description matches the work. Ravel itself reads no metadata, so the agent
applies this rule.

The agent reports a native loader error other than "no match" before
dependent work and before any ending command call. The error is not permission
to go around that loader. A report in these rules is a visible reply that the
agent writes to the human. A tool result alone is not a report. Reasoning alone
is not a report either, because the human may not see it.

In a headless run, the visible text before the ending command is the only
report that the human sees. The report of a loader error or of a blocked
restriction is therefore its own step, before the ending command call.

Two different matching files in the supplied
directories need an explicit reference from the caller or the pack. Without
one, the agent reports the ambiguity before dependent work. Source order
chooses no winner.

A directory copy and a native copy of the same guidance are
not both loaded only because both exist. None of these rules replaces the
mandatory reads.

Ravel neither lists nor changes native installations. Directory guidance
cannot withdraw native text that a harness added already, and it cannot disable
native hooks. Trials record that limit. When native startup guidance
conflicts, the owner isolates or reconfigures the harness. The native-only
route stays valid when delivery is disabled. A source with duplicate skill
names or malformed optional metadata still resolves when its files satisfy
this contract.

## Sources and retained resources

A resolved source is a retained immutable copy of the whole configured source
directory. It is not a pointer into a mutable checkout. Ravel excludes the
reserved `.git` and `.jj` entries at every level, with their administrative
files. It includes every other regular file and directory, whatever an ignore
file says. A link that reaches a reserved entry refuses. That includes a
different spelling that a case-insensitive source filesystem resolves to it.

A pack chooses a narrow source directory. A project root with build
output is usually a bad source. Ravel runs no pack script, hook, submodule
update or Git LFS filter.

Ravel admits a relative symlink only when its complete chain of targets ends
inside the source boundary, with no cycle. The snapshot keeps the link. An
absolute, dangling, cyclic or escaping link refuses. Every nonregular
filesystem object refuses too. A source path can itself be a
symlink. Ravel canonicalises the source root once, then applies the boundary
to every captured entry.

An admitted link must also work in the written tree on the cache filesystem.
A link that the source filesystem resolves through another spelling of a name,
and the cache filesystem does not, refuses as `skill_resource_invalid`.

Each path must be exact UTF-8, with no NUL and no control character. Capture
copies bytes, so a hard link in a mutable source never backs a snapshot.

The cache filesystem can fail to keep two distinct source paths or their exact
spellings. Ravel then refuses as `skill_resource_invalid` before publication,
and it names the paths. That includes a collision of case or of Unicode
normalisation. Ravel never writes one entry over another, and it never
normalises a name. It checks the written tree against the source manifest,
including every directory segment. A name or a link target in the written tree
that is not exact UTF-8 matches no manifest entry.

A relative reference to a supporting resource resolves against the directory
of its skill. That includes a `../` reference that stays inside the source. The
snapshot keeps the layout, so the same reference works there. A pack-relative
reference outside the source is not supported, and the pack author must repair
it.

For a reference to another skill, the agent finds that skill through the
supplied directories or through the native route that the caller named. It then
uses the directory of that skill. It must not assume a sibling checkout. Ravel
does not parse every reference in prose, and it does not make external links
available. It guarantees reads of the captured resources. It grants no
execution or network access because a skill recommends a tool.

### Local freshness

Each independent resolution reads the current bytes of a local source, with
uncommitted changes, and checks the resulting resources. It does not reuse a
local snapshot because directory metadata or a VCS revision is unchanged. After
it checks a new capture, it can reuse a published snapshot with the same
content digest. Later edits to the local source, or its removal, do not change
an existing snapshot. A later resolution still refuses when the configured
source no longer exists.

The owner keeps a local source quiet during capture. Capture detects an
observable change of entry, type, identity, size or content during its scan. It
then refuses as `skill_source_changed`, with a remedy to try again. This is not
an atomic snapshot against every concurrent writer.

Each published manifest and descriptor describes exactly the bytes that Ravel
copied. It never pairs paths of the live tree with a different capture. Digests
before and after the capture, and controlled concurrent edits, test this
boundary. A successful retry does not prove atomicity against every writer.

### Sources outside Ravel

Ravel reads a local source directory. It does not fetch, install or update
the directory. Skill delivery runs no VCS command and makes no network
request, so it needs no Git executable and no network.
[Skill sources are local directories](../adr/skill-sources-are-local-directories.md)
records why.

A tool outside Ravel puts each source directory in place and chooses its
contents. A package manager is such a tool. A Homebrew formula exposes its
sources in the [default skill directory](#default-skill-directory) through
[source aliases](#packaging-a-default-source).

A checkout of a Git or jj repository is an ordinary local source.
Ravel captures its current files, with uncommitted changes, and leaves out the
reserved `.git` and `.jj` entries. Ravel reads no VCS revision and records
none. The descriptor identifies a capture by its resource digest and its
origin path.

Ravel does not initialise or update a submodule. A submodule directory in a
checkout holds ordinary files, and capture includes them without the reserved
entry of the submodule. Ravel captures a Git LFS pointer file as its literal
bytes, not as the payload that it describes. Ravel neither detects nor hydrates
such pointers, and its read guarantee covers only the captured file. A pack
that needs an LFS payload materialises it in the source directory.

When a source directory is missing, resolution refuses as
`skill_source_missing`. The owner's tool restores the directory outside the
failing session.

### Publication, concurrency and cleanup

The cache root is `$HOME/.cache/ravel/skills/v1`. It does not depend on the
working directory, `TMPDIR` or the location of the configuration script. The
settings and the cache are private to the account. A cache root that a replaced
or unsafe symlink reaches refuses as `skill_cache_unavailable`. Ravel does not
walk a substituted cache tree. Cache writes use held directory identities and
staging directories that only the owner can open.

Before each publication, the cache paths must still reach the held root and
each of its held directories. The staging name must still hold the staging
directory that Ravel wrote and checked, before and after the rename. A
replacement refuses as `skill_cache_unavailable`.

Ravel materialises and checks each snapshot privately. The identity of a
snapshot is a SHA-256 digest of a versioned, sorted and length-delimited
manifest. The manifest holds the relative paths, the entry types, the
normalised executable bits, the symlink targets and the content digests of the
regular files.

A snapshot keeps the difference between executable and nonexecutable files.
It removes write permission, set-ID bits and ownership. A snapshot cannot
acquire the protected configuration or a result channel through an overlapping
source boundary. Ravel does not scan prose for secrets, so the owner keeps
private content out of source directories.

Ravel publishes the complete source directory and its manifest with an atomic
operation that does not replace an existing object. A reader sees no object or
a complete checked object. An existing object with the same name wins, whether
a concurrent publisher or an earlier resolution wrote it. Ravel reads the
winner back in full before it removes its private copy, and it reuses the
winner only when the content agrees.

On Linux the operation is the `renameat2` system call with `RENAME_NOREPLACE`,
which Linux added in 3.15. On macOS it is `renameatx_np` with `RENAME_EXCL`. A
kernel or a cache filesystem without the operation refuses as
`skill_cache_unavailable`. A plain rename can replace an empty directory, so
Ravel does not use one in its place.

A winner whose content differs is corrupt, and the refusal is
`skill_cache_corrupt`. The remedy is to stop the readers of the object, then to
move it out of the cache or remove it, and to resolve again. Ravel does not
accept the object, and it does not repair it under its readers.

Ravel publishes the descriptor only after every source and every configured
path passes its checks. A failed launch can leave useful source objects. It
never leaves a partial descriptor, and it never launches with a partial source
set. No mutable `latest` pointer is part of a request.

[Skill resources outlive sessions](../adr/skill-resources-outlive-sessions.md)
owns the lifetime trade-off. Snapshots and descriptors stay after a refusal,
after a session or delegate exits, after a settings change and after an
upgrade. A later cache format uses a new directory and keeps the older paths.
Ordinary cleanup removes only the private staging objects of the resolver that
made them, and it reports each cleanup failure. It removes the contents through
the held staging directory. It removes the staging name only while that name
holds the same directory.

Ravel has **no automatic collector and no prune command**. Manual removal
requires that no affected reader runs. Removal of staging also requires that no
resolver of that staging runs. Removal gives up the guarantees of existing
readers. The next resolution captures the present source and publishes it
again. It never substitutes another object of the same source ID.

When storage is full, the refusal is
`skill_cache_unavailable` with this remedy. Read-only permissions prevent
accidents. They do not prevent deliberate changes by the same user.

## Directory descriptor and loading contract

The directory descriptor, the preamble, `RAVEL_SKILL_DIRECTORIES` and
`ravel skills resolve` belong to the Rhai contract. Under Lua, the
[delivery record](#the-delivery-record), [the preamble under Lua](#the-preamble-under-lua),
[`RAVEL_SKILL_DELIVERY`](#ravel_skill_delivery) and
[`ravel preview-session`](#ravel-preview-session) take their places.

One immutable `directories.json` records the prepared directory set. It holds
`schemaVersion: 1`, `sources`, `directories` and `mandatory`, and no skill
entries. The descriptor, the request and `skills resolve --json` use the same
source record. Every value of a source record is a string.

| Source-record field | Contract |
| --- | --- |
| `id` | The configured source ID |
| `type` | `local` |
| `resourceDigest` | The lowercase SHA-256 digest of the snapshot manifest, 64 hexadecimal digits |
| `snapshotRoot` | The absolute path of the retained snapshot directory |
| `originPath` | The canonical absolute source directory at capture |

A directory record holds `source` and the absolute `path`. A mandatory record
holds `source` and the absolute file `path`, in configured order. Directory
records follow the order of sources and roots. A repeated absolute path appears
once, at its first position. Every path points into a complete retained
snapshot.

Source provenance stays per configured source, also when two sources share
stored content.

The identity of the descriptor is the SHA-256 of its versioned canonical JSON
bytes. Its retained directory has the name of that digest. The descriptor holds
no identity or path of its own. It holds no caller task, run identity,
session-result context, credential or configuration environment.

The descriptor records resource locations for recovery. It is not a skill
catalogue. Ravel generates no `entry.md`, no trigger list and no name index.
The manifest format and the cache layout stay internal. The public contract is
the schema and stable readable absolute paths.

### The preamble under Rhai

The preamble holds the search directories, the ordered mandatory file paths,
the descriptor path and the obligations below. Each path is a JSON-quoted UTF-8
literal. It is not a shell snippet or markup to evaluate. The preamble tells the
agent:

1. Read the mandatory files in order, with their required supporting reads.
   Do this before optional discovery and before task actions. The descriptor
   need not be read first, because the preamble supplies the same paths.
2. Find and load relevant skills by the rules of
   [agent discovery](#agent-discovery-and-native-installations). That includes
   the skills that the caller names. Read supporting resources relative to the
   skill directory when they are necessary. Do not read every skill in advance.
3. Report a missing or unreadable resource, or an ambiguous reference, before
   dependent work. Do not use another revision. Do not claim that a supplied
   directory proves that guidance exists or that the agent read it.
4. Keep the descriptor path in a continuation or compaction summary. A
   re-entry is a compaction or a fresh context. A resume that keeps the whole
   earlier conversation is not a re-entry and needs no re-read. The guidance
   stays in that context. On re-entry, recover the same directories
   and mandatory paths. Then read the mandatory and relevant guidance again
   before work continues. Do not acquire newer sources during a session.
5. Give each delegate the descriptor path, these obligations and read access
   to the resources. Omit the ending instructions of the parent, and forbid the
   delegate to send the result of the parent. Each delegate reads the mandatory
   guidance first, also when the parent read it already. An omitted instruction
   does not remove inherited process authority, as
   [read access and delegation](#read-access-and-delegation) states.

Ravel delivers instructions. It does not observe what an LLM reads, and it does
not control compaction.

### `RAVEL_SKILL_DIRECTORIES`

When delivery is enabled, Ravel sets `RAVEL_SKILL_DIRECTORIES` to the absolute
descriptor path in each managed-process environment that it builds. Those are
the environment of the managed process and the environment of each harness run
of the evaluation. The value replaces a stale inherited value.
When delivery is disabled, Ravel removes the name from those environments.

The name is absent from the Rhai worker. It grants no read permission and no
ending authority. Ordinary children inherit
it. A nested `start-session` changes it only for its own managed process. An
adapter whose delegates do not inherit the environment forwards the descriptor
path itself.

The name is in the reserved `RAVEL_*` class of the
[settings and environment grants](configuration-evaluation.md#settings-and-environment-grants).
No `configEnv` grant can name it, so `ravel::env` never reads it. A script
reads `request.skills` instead.

Compaction can lose the prompt path but keep the recovery instruction. The
agent can then read the variable and reach the same descriptor. When both path
channels are unavailable, the agent reports missing discovery context. It does
not guess a latest path or resolve again.

Ravel has no durable instruction channel into a harness. Compaction can also
remove the whole preamble, with its instruction to read the variable. The
retained variable alone does not prove recovery in that case. Actual harness
trials measure both cases. A fixture proves only delivery and readability.

### `ravel skills resolve`

`ravel skills resolve` is a **source resolution** command. It evaluates no
configuration script. It takes no skill name, task, kind, prompt, source
override or ending token. It reads the settings and runs the same capture and
checks as a launch. It imports no configuration script, creates no result
channel and launches no harness. It is permitted inside a harness run, because
it selects nothing.

On success, its default output is the preamble that a launch would add, with a
final newline. With delivery disabled, its output is empty and its status is 0.
`--json` writes one object with `schemaVersion: 1` and `status`. The status is
`resolved` or `disabled`. A resolved object also holds `descriptorPath`,
`sources`, `directories`, `mandatory` and `instructions`, which is the same
preamble. A disabled object holds only `schemaVersion` and `status`.

A failure goes to standard error with a nonzero status, never as empty success.
With `--json`, a failure is a failure document with the stage, the stable code,
the source or location where it applies, the message and the remedy.

| Status | Meaning |
| --- | --- |
| 0 | Resolved, or disabled |
| 2 | A command-line or settings problem |
| 3 | A skill refusal |
| 5 | An internal failure, such as `skill_cleanup_failed` |
| 124 | The resolution deadline passed |
| 128 plus the signal number | INT, TERM or HUP cancelled the resolution |

An independent harness can receive that preamble explicitly. The command cannot
change the environment of its caller, and it installs no hook. Each run captures
current local bytes. A failure can leave complete useful cache objects. It
prints no preamble and no partial JSON.

The help text shows the plain and JSON forms and the disabled result. It
explains the cache side effect. Source resolution is optional setup. It is never
a prerequisite of a caller such as Grove.

## Request and configuration script

This section states the request of a Rhai configuration. The Lua request has no
`prompt` and no `skills`, as
[the request of a Lua configuration](#the-request-of-a-lua-configuration)
states.

The script and request schema is **4**. Schema 4 adds `originalPrompt` and
`skills`, and it changes `prompt` to the text prepared for delivery. The
[configuration evaluation specification](configuration-evaluation.md#request-context-and-selection)
owns the request map. This section owns the meaning of these three fields.

| Field | Contract |
| --- | --- |
| `originalPrompt` | The exact UTF-8 bytes of `--prompt` or `--prompt-file`, including empty text and every newline |
| `prompt` | The prepared launch text. With delivery disabled, it equals `originalPrompt` byte for byte |
| `skills` | `()` with delivery disabled. Otherwise a map with exactly `descriptorPath`, `sources`, `directories` and `mandatory`, as in the descriptor. It holds no prompt offsets |

Every other field keeps its schema-3 meaning, and `limits` does not change.

### The prepared prompt

With delivery enabled, `prompt` is the preamble, then the label line
`Caller task`, then one delimited block that holds the original bytes. The
opening line is `BEGIN RAVEL CALLER TASK <nonce>`. After the original bytes,
Ravel writes one newline and the line `END RAVEL CALLER TASK <nonce>`. That
newline belongs to the wrapper, whether or not the original bytes end with a
newline.

The nonce is 32 lowercase hexadecimal digits from the random source of the
operating system. Ravel checks that the caller bytes do not contain the nonce,
and it chooses again when they do.

Ravel inserts the original bytes once, contiguously. It adds no trimming,
indentation, escape, newline conversion or template expansion, and it changes
no byte. The label, the delimiters and the separators are outside the caller
byte range. Preparation records that range internally and checks it. An empty
caller task gives an empty block, and the prompt still supplies discovery.

Ravel does not recognise or parse ending commands, so every command in the
caller block stays exact. The label and the delimiters belong to the launch
wrapper. They are not part of the preamble that `skills resolve` prints.

Within the delivered prompt, the preamble sets exactly one precedence rule.
Mandatory reads come before caller-block actions. That includes a request of
the caller to load a skill "first". A caller qualifies such an instruction with
"after any mandatory guidance".

This order stays subject to harness instructions of higher priority. It does
not raise the preamble to system authority. It gives configured content no
other priority over the intent of the caller, and the task stays the caller's.

### Evaluation order and reads

The Ravel CLI prepares the request before it launches the worker. `load_context`
and `select` each receive a copy of the same request value. A change that
`load_context` makes to its copy therefore does not reach `select`. Top-level
module code receives no request.

A script that analyses the task reads `request.originalPrompt`. A script puts
`request.prompt` into the arguments of the managed harness. A script that asks
a model a question in a harness run chooses the prompt of that run. It passes
`originalPrompt` when the run must not receive skill guidance.

The descriptor is request data from Ravel. It is not measured selection
context, and it is not session-result authority. The selection-context schema
stays 1. Ravel adds no skill text to the context of the caller, and it makes no
measured source for it.

Ravel adds no host function for skills. A script that reads the descriptor or a
snapshot file uses `ravel::read_text` or `ravel::read_json`. That read is an
ordinary measured read, with its read bound, its source count and its notice
record. A read in `load_context` enters the measured list of the delivered
context. The descriptor can be larger than the default read bound, and
`request.skills` already holds its content. The shapes of a selection and a
refusal do not change.

### Diagnostics

The JSON routing notice gains the member `skills`. It is `null` with delivery
disabled. Otherwise it is an object with these members:

- `descriptorPath` and `resolutionMs`.
- `defaultDirectory`: the absolute default skill directory when it supplied the
  source set, otherwise `null`.
- `sources`, with one record for each source. A record holds `id`, `type`,
  `resourceDigest` and `disposition`. The disposition is `captured`.
- `originalPrompt` and `prompt`. Each holds `bytes` and `sha256`.

No diagnostic shows a prompt, a skill body, a credential or an environment
value. The text routing notice does not change. Successful standard output
remains only the opaque result. Diagnostics do not become a persistent record
of a session.

## Bounds

All byte bounds count UTF-8 or raw file bytes, not characters. A character
bound counts Unicode scalar values. The skill bounds are public refusal
boundaries, not truncation rules. The byte and count bounds
are constant, and the owner sets the resolution deadline.

| Subject | Bound |
| --- | --- |
| Sources that one resolution captures | 16 under Rhai, 64 under Lua |
| Namespaces that one Lua launch lists | 256 |
| Front matter of one skill | 65,536 bytes |
| One description | 1,536 characters |
| One injected file / the context from one handler | 10,000 characters each |
| Timeout of one handler | From 1,000 to 60,000 ms, 10,000 ms by default |
| Applied / available skills after the expansion of patterns | 64 / 1,024 |
| Namespaces in `bare_names` | 64 |
| Search directories / mandatory files | 256 / 256 |
| One mandatory file | 65,536 bytes |
| One regular supporting resource | 16 MiB |
| One source / all sources, in regular-file bytes | 128 MiB / 512 MiB |
| Entries in one source, with directories and links | 20,000 |
| Descriptor / preamble | 1 MiB each |
| Original prompt / prepared prompt | 1 MiB each |
| One applied skill file / one delivery record | 65,536 bytes / 1 MiB |
| One argument that holds skill text or a prompt | The argument limit of the platform: on Linux 131,072 bytes with its terminating byte, and on macOS the whole `ARG_MAX` with the environment |
| One native hook payload that `ravel skills hook` reads | 8 MiB |
| One resolution, with capture, checks and publication | `resolutionTimeoutMs`: 120,000 ms by default, from 1,000 to 3,600,000 |

A breach of a byte or count bound refuses as `skill_limit_exceeded`. The
refusal reports the actual value, the bound and the subject. A value equal to
a bound passes. The search-directory bound counts the roots of all sources,
before the descriptor joins repeated paths. Ravel checks the three counts
before capture, after it lists the default skill directory.

Capture stops at the first entry or file that passes a bound. A refusal of the
entries or the bytes of a source therefore reports the count at that point as
"at least" that value. The bytes of all sources count each configured source,
also two that name one directory.

Ravel checks the descriptor and the preamble before it publishes the
descriptor. For the prepared prompt, it reports both prompt byte counts. It
suggests a smaller task with references to supporting files. Ravel never
truncates caller instructions, omits a configured directory, omits mandatory
guidance or disables delivery to meet a bound.

The prepared prompt travels to the worker in the evaluate frame. It returns in
the script result when the script puts it into `args`.
[Frame bounds](configuration-evaluation.md#frame-bounds) owns both bounds.
The 1 MiB prompt bound does not promise that a selection with that prompt fits
the script-result bound or the argument limit of the platform.

## Failures

| Code | Stage | Exit | Meaning and remedy |
| --- | --- | --- | --- |
| `settings_invalid` | `cli` | 2 | A malformed `skills` object, a source `type` other than `local`, a mandatory source ID that `sources` does not name or a repeated member name. A `schemaVersion` that the language of the script does not read, or `mandatory` in version 2. Repair the settings at the reported `location`. A source `type` is `local`. Make any checkout of a repository with a tool outside Ravel |
| `skill_not_found` | `skills` | 3 | Lua only. A skill reference names a namespace or an identifier that does not exist. Static inspection lists the namespaces and the skills |
| `skill_namespace_conflict` | `skills` | 3 | Lua only. The skill selection names a namespace that two places give. Rename the owner directory or the configured source, or set `defaults` to `false` |
| `skill_invalid` | `skills` | 3 | Lua only. A selected skill is invalid. The refusal names the skill and the reason. Repair the skill, or leave it out of the skill selection |
| `skill_bare_name_conflict` | `skills` | 3 | Lua only. Two delivered skills of the bare-name namespaces share a bare name. Remove one namespace from `bare_names`, or leave one skill out |
| `skill_hook_unsupported` | `skills` | 3 | Lua only. An applied skill declares a handler that the route cannot carry. Route the kind to a harness that carries the event, as [full skill support](#full-skill-support) states |
| `skill_delivery_unavailable` | `skills` | 3 | Lua only. The adapter cannot prepare the required delivery. Name the entry and affected channel. Resolve the conflict, restore access or repair plugin setup or choose a supported route |
| `command_language_unsupported` | `cli` | 2 | `inspect-config` or `preview-session` beside a `config.rhai` entry, or `skills resolve` beside a `config.lua` entry. Use the command of that language |
| `skill_source_missing` | `skills` | 3 | A local source directory or a configured root does not exist. Or a mandatory reference names a source that the default skill directory does not hold. Restore or install the source, or change the settings deliberately |
| `skill_directory_invalid` | `skills` | 3 | The installation record is invalid, or an entry of the default skill directory is not a source. Remove or repair the entry, or reinstall the package that installed it |
| `skill_source_changed` | `skills` | 3 | A local source changed during capture. Keep it quiet and try again |
| `skill_mandatory_invalid` | `skills` | 3 | A mandatory file is missing, unreadable, nonregular or not UTF-8, or two references reach one retained file |
| `skill_resource_invalid` | `skills` | 3 | A link, an entry or a path that the snapshot cannot keep exactly |
| `skill_cache_corrupt` | `skills` | 3 | A cached object fails its checks. Stop its readers, move it out of the cache or remove it, then resolve again |
| `skill_cache_unavailable` | `skills` | 3 | Ravel cannot use the cache root, because of an unsafe link, a permission or full storage |
| `skill_limit_exceeded` | `skills` | 3 | A count or byte bound of this specification |
| `skill_access_unavailable` | `skills` | 3 | A source directory overlaps a protected path: the configuration directory, the settings file, the skill cache or the result channel of an enclosing session. Move the source outside each of them |
| `skill_resolution_timeout` | `skills` | 124 | The resolution deadline passed. Raise `resolutionTimeoutMs`, or address the latency of storage |
| `skill_resolution_cancelled` | `skills` | 128 plus the signal number | INT, TERM or HUP arrived during resolution |
| `skill_cleanup_failed` | `skills` | 5 | Ravel cannot remove its staging |

The failure document gains the stage `skills`. It covers the capture, checks
and publication of skill sources and the prepared prompt. A settings problem keeps the stage `cli`.

Each refusal names the exact source or path that its remedy addresses. No
remedy offers another snapshot or directory as a substitute for a configured
source. A timeout reports the effective deadline and the active operation.

`skill_access_unavailable` does not claim to detect a later failure of the
agent to read. No failure in this table gives a successful result. Each
refusal launches no worker and no managed process.

After a consumed INT, TERM or HUP during resolution, Ravel removes the private
staging. The refusal is `skill_resolution_cancelled`, and Ravel raises the same
signal again.
A consumed signal wins over a resolution refusal, as in the
[completion contract](result-job-completion.md#outcome-and-diagnostic-order).
The report then keeps that refusal as the original failure.

## Read access and delegation

The read access to snapshots and the overlap checks of this section apply to
both languages. Under Lua, the owner skill directory also follows
[protection of the configuration directory](#protection-of-the-configuration-directory).
[Delegates, compaction and continuations](#delegates-compaction-and-continuations)
states delegation for Lua.

Under Rhai the managed process and each harness run receive paths to
the descriptor and the captured resources. Ravel publishes them at
stable absolute paths that the account of the owner can read. Each snapshot is
read-only by its file modes. Ravel applies no operating-system confinement, as
[Ravel does not confine a session](../adr/ravel-does-not-confine-a-session.md)
records. The harness sandbox decides what the agent can read and write.

Under Rhai, a harness sandbox that limits reads must admit the descriptor
directory and the snapshot roots. The configuration script builds that access
from `request.skills`, for example one `--add-dir` argument of Claude Code for
each `snapshotRoot`. Codex in `--sandbox workspace-write` reads every path, so
it needs no addition. Ravel does not inspect the arguments of a harness, and
it cannot detect a sandbox that denies the reads. The agent then reports an
unreadable resource, as the [preamble under Rhai](#the-preamble-under-rhai)
requires.

Under Lua, capture follows evaluation. For a nonempty selection on a
harness route the adapter must provide reads of the delivery record
directory and each captured snapshot root. Include supporting files.
Cover the parent, each delegate and the first request after compaction.
Keep these paths separate from the owner's route directories. No such
grant belongs to an empty selection, command route or decision.

Use existing read access where sufficient. Otherwise request only the
missing reads. On OpenCode, include the literal roots in the job's
external directory permissions and restrict file access to reads.
Escape pattern characters in each read request.

Do not grant write access or access through a replacement link.
Do not grant access to a common ancestor or sibling. Preserve owner,
project and managed restrictions. Never bypass trust or an explicit
denial. In the trial each read must succeed without human approval.

If the adapter knows it cannot supply these reads, refuse before
launch as `skill_delivery_unavailable`. Name the affected root and ask
the owner to permit those reads or choose another capable route.
A denial discovered during the job follows the
[delivery failure rule](#private-state-and-failure). The agent reports
an unreadable resource as the [preamble](#the-preamble-under-lua)
requires. A missing read leaves support unproved.

Ravel refuses a source boundary that overlaps the configuration directory, the
settings file or a known session-result channel. That includes an overlap
through a canonical alias. The inherited `RAVEL_EXIT_FILE` of an enclosing
session is a known channel. Ravel checks each source before capture.

`skills resolve` protects the default configuration directory
`$HOME/.config/ravel`. A launch also checks each source against the directory
of its actual `--config` entry, before capture. Every launch captures its
sources again.

A source that holds the cache root refuses too, also before the cache exists.
Ravel checks the real path that the opening of the cache would reach. A source
that held the cache would capture its own staging.

These checks keep the configuration of the owner and the result channels out of
published skill content. Agents read that content, and it outlives the session.
The checks cover the explicit overlap of a source with a protected path. They
do not cover secret text that an owner puts inside a source. A protected path overlap
refuses as `skill_access_unavailable`.

Ravel does not check the working directory or the harness sandbox against the
cache. A process that can write inside the cache can change a snapshot after it
changes the file modes. The cache does not authenticate against code of the
same user, as [publication, concurrency and
cleanup](#publication-concurrency-and-cleanup) states. A later resolution of
the same content then refuses as `skill_cache_corrupt`.

The harness and its ordinary children read the same paths, under the same
harness sandbox. A delegate can run in a separate sandbox, a remote worker,
another account or another filesystem namespace. Its adapter then forwards the
same descriptor and directory set, maps the same absolute paths and gives the
delegate read access to them.

When it cannot, it reports unsupported delegation before the delegate acts. A
copy of the task alone does not satisfy this contract. Nor does a descriptor
whose paths do not resolve. Ravel claims nothing for an adapter that nobody
tested.

The descriptor and the resource trees hold no result path or capability. Ravel
gives its managed harness a result context of its own. It does not intercept
the child creation of the harness. An ordinary delegate can inherit
`RAVEL_EXIT_FILE` and access to the result directory. The loading instructions
forbid that delegate to use them, but Ravel does not withdraw the inherited
authority.

[Ravel supervises the session](../adr/ravel-supervises-the-session.md) records
this residue and its reopen condition. The first-writer rule prevents the
replacement of a result. It does not prevent an early or wrong first result.

An adapter can control the environment and the filesystem access of a
delegate. Such an adapter removes `RAVEL_EXIT_FILE` and the completion context
of the caller. It withholds the launch descriptors and the result directory of
the parent.

It forwards the descriptor path and the resource reads separately,
with `RAVEL_SKILL_DIRECTORIES` where the delegate supports it. A trial measures
that isolation for that adapter. A fixture adapter is no evidence for a
delegate inside the harness process. Neither scrubbing nor instructions
authenticate against other code of the same user.

An explicit nested `ravel start-session` in a managed process is a new session.
It resolves again when it can read its own settings and configuration script
and write its cache. It replaces the result context only for its own managed
process. The parent keeps its directories and its channel.

A harness sandbox can deny the reads or the cache writes of a nested launch.
The nested launch then refuses with the code of the failed read or write, such
as `skill_cache_unavailable`. A harness delegate can reuse the retained
descriptor without a nested launch. A `start-session` inside a harness run
still refuses as `config_reentry_refused`.

## Compatibility and transition

This feature changes the promise that `request.prompt` is the caller's prompt,
unchanged, and that Ravel adds no instructions. It ships inside the combined
Ravel 2.0.0, with script and request schema 4.
[The configuration script selects skills](../adr/the-configuration-script-selects-skills.md)
records why.

### Schemas and identities

- Ravel 2.0.0 reads `SCHEMA_VERSION` 4 only. A script that exports 3 refuses as
  `unsupported_version`, exit 3, also with delivery disabled. The remedy names
  both changes: export 4, and read `request.originalPrompt` wherever the script
  analyses the task. Schema 3 was never published, and Ravel does not
  reinterpret it.
- With delivery disabled, a schema-4 script receives both prompt fields and
  `skills` is `()`. The launched prompt equals the caller's prompt byte for
  byte.
- The worker protocol stays 1. The Ravel CLI and the worker are one executable.
  The handshake already pairs the package version, the build identity and the
  Rhai version. A change to the request code changes the build identity, so a
  mismatched pair refuses as `worker_identity_mismatch`. The protocol number names the
  frame grammar and the message types, which do not change.
- The selection-context schema stays 1. The routing notice and the failure
  document keep `schemaVersion` 2. The `skills` member and the `skills` stage
  are part of their first published 2.0.0 shape.
- `end-session`, the result protocol, exact ending commands and open kind tokens
  do not change. `end-session` reads no settings and no configuration script.

### Configuration readers

| Reader | Configuration file | Settings keys it accepts | Refusals |
| --- | --- | --- | --- |
| Ravel 1.1.0 `start-session` | `policy.ts` | `timeoutMs`, `contextBytes`, `policyEnv` | Any other key, such as `skills`, `configEnv`, `harnesses` or `budgets`, refuses as `settings_invalid`, stage `cli`, exit 2, before evaluation |
| Ravel 2.0.0 `start-session` | `config.rhai`, with `SCHEMA_VERSION` 4 | `timeoutMs`, `contextBytes`, `configEnv`, `harnesses`, `budgets`, `skills` | `policyEnv`, any other key and a repeated member name refuse as `settings_invalid`, exit 2. Schema 3 refuses as `unsupported_version`, exit 3. A lone `policy.ts` refuses as `config_format_retired`, exit 3 |
| Ravel 2.0.0 `skills resolve` | None | The keys of 2.0.0 `start-session` | The settings refusals of 2.0.0 `start-session` |
| `end-session` of either release | None | None | None from settings |

The two configuration files coexist under one `HOME`, but the settings file
does not. A settings file that both releases accept holds only `timeoutMs` and
`contextBytes`. Different executable prefixes do not isolate it. Nor does
`--config`, because both releases read the settings from `HOME`.

Use of 1.1 and of 2.0 with delivery at the same time therefore needs a separate
`HOME` for 2.0. The alternative is shared settings without 2.0 keys until
no 1.1 reader remains. Ravel never solves a major-version refusal by an
upgrade that nobody directed. A running session keeps the canonical ending
executable of its launch and its resource paths through upgrades, source moves
and settings changes.

A shared `HOME` also cannot hold `"sources": []`, because Ravel 1.1 refuses the
`skills` key. A 2.0 launch there delivers each source of the default skill
directory. After packages install sources, Ravel 2.0 without delivery beside a
1.1 reader therefore needs a separate `HOME` with `"sources": []`.

### Caller migration

A caller migrates its configuration script in four steps:

1. Export `SCHEMA_VERSION` 4.
2. Pass `request.prompt` to the managed harness, as before.
3. Read `request.originalPrompt` wherever the script analyses the task, for
   example in an LLM call that classifies it.
4. Build the read access of each harness sandbox from `request.skills`, for
   example one `--add-dir` argument of Claude Code for each `snapshotRoot`.

No helper for each script exists. The installed examples, the book and the
release notes migrate together. A caller that checks the major version of Ravel
admits 2.0.0 explicitly before it uses this route. Ravel 2.0.0 is necessary for
directory delivery. It is not necessary for native skill availability. Neither
release resolves a skill that a caller names.

For acceptance, install 2.0 with a separate prefix and select its executable
explicitly. Existing callers keep 1.1. Publication does not authorise a switch
of the shared installation.

First make compatible callers and configuration
available. Then switch each launch environment and activate its skill settings
together. A new settings key makes an older release refuse, so activate it
only after the compatible pair is installed. Installed skill sources activate
delivery at the first 2.0 launch, with no settings change. Grove's
coordinated-release design owns the order between the products.

Ravel 2.0.0 ships no skill. The default skill directory holds only what packages
install. Directory delivery adds no native installer, skill execution engine,
caller-kind registry or provider integration. It adds no task parser,
result-token interpreter or persistent session database. The retained content
cache is the one new persistence surface. The feature manages no marketplace,
fetches no source, removes no native hook, runs no source code and edits no
settings.

### From Rhai to Lua

An owner who moves from a Rhai configuration to a Lua configuration makes five
changes:

1. In the settings, change `skills.schemaVersion` to 2, or remove the `skills`
   key.
2. Move each `mandatory` file to `applied` in `config.lua`, by its skill
   identifier. For example, the file `skills/using-superpowers/SKILL.md` of the
   source `superpowers` becomes `superpowers:using-superpowers`.
3. Check `sources`. Under Lua, each record adds to the installed sources. A
   record that repeats an installed source then gives a namespace conflict. To
   keep exactly the configured sources, set `defaults` to `false`.
4. Select the skills of each kind. Without an explicit selection, only
   inherited project skills are available. Use `available` to offer skills
   and `bare_names` to identify the namespaces that answer bare names.
5. Check the route of each kind that applies a skill with hooks. A command
   route carries no handler. Such a
   kind needs a route with [full skill support](#full-skill-support). An API
   service reaches that support through a supported harness that can use it.

For Grove, select the common skill, the kind skill and the skills they
use. Include their namespaces in `bare_names`. For example, a design
session can use `looper`, `design` and `process`. If the agent cannot find
its kind skill, it reports the missing skill and stops without completion.
When upgrading from separate Grove, follow the
[source and policy migration](../package-upgrade.md#move-the-configuration).

Existing skills need no change. Grove's skills and the skills of DesignSkills
keep their present form. Each is a directory with `SKILL.md`, front matter
with a `name` equal to the directory name, and a `description`. Their key
`harnesses` has no effect. Under Lua, the keys `paths` and
`disable-model-invocation` lose the effect that Claude Code gave them. The
configuration offers a skill that the agent reads only on request to the kinds
that need it, and to no other kind.

Ravel has external users, so the release notes carry these five changes as
migration notes.

## Test seams and acceptance

Use the public `ravel skills resolve` and `start-session` boundaries. Supply
temporary `HOME`, working, cache and configuration directories and local
source fixtures. A fake managed program reads the delivered prompt, the
descriptor and the resources. It sends an opaque result through its own
channel.

Configuration-script fixtures record what `load_context` and `select` receive.
Fault injection stays behind internal seams. Tests also use real cache
filesystems.

On macOS, `task smoke:pair OLD=<1.1 executable> NEW=<prefix>` runs the
installed-pair part of "Version transition".

| Case | Observable acceptance at the public seam |
| --- | --- |
| Disabled delivery | A missing settings file and an absent key do no cache work in three cases: no record, no default skill directory and an empty one. `"sources": []` with no mandatory reference does no cache work beside a populated default skill directory. Empty, newline and Unicode prompts stay exact. `skills` is `()`, and `prompt` equals `originalPrompt`. Native-only Grove sessions need no directory setup |
| Default skill directory | A copied executable has a record that names a fixture directory, with Homebrew-shaped relative links and real directories. With no settings, it delivers each source with the roots that exist, in byte order of the IDs. A dot entry is ignored. Each refusing row of the entry table refuses as `skill_directory_invalid`, and no worker launches. A malformed record refuses the same way. Settings that name `sources` launch beside a malformed record, because Ravel does not read it. A mandatory reference to an absent default source refuses as `skill_source_missing`. So does a source that a controlled hook removes after the listing. The routing notice names the directory |
| Installation record | The installed test of each formula channel reads the record that the formula wrote. It names `HOMEBREW_PREFIX/share/ravel/skills`. With a fixture source in that directory, the keg-only `ravel@2` resolves it with no settings. A Linux installation passes the same test under its own prefix |
| Directory delivery | Local roots outside the working directory appear as absolute retained paths in the preamble. The order of sources, roots and mandatory files agrees with the descriptor and the request |
| Filesystem versus skill semantics | Empty roots, duplicate skill names, invalid optional frontmatter and unusual directory names resolve and launch. A fixture agent reports missing or ambiguous guidance, and Ravel chooses no skill |
| Settings and bootstrap | A mandatory source ID that `sources` does not name refuses as `settings_invalid`, exit 2, before capture. So do a repeated member name, a malformed path and an unknown field. A missing or non-UTF-8 mandatory file refuses as `skill_mandatory_invalid`, exit 3. A missing source or root refuses as `skill_source_missing`. No worker launches |
| Local sources only | A record with `type: "git"` and valid Git fields refuses as `settings_invalid`, exit 2, at `skills.sources[N].type`, with the checkout remedy. That happens at both public boundaries, with no cache object and no worker. A spy `git` first on `PATH` sees no call while a checkout with uncommitted changes resolves and launches, and the snapshot holds those changes |
| Relative resources | The managed program reads sibling and parent-relative files from the whole source. Admitted links work. Escaping, dangling and cyclic links and special files refuse |
| Path identity | Paths that differ only in case or normalisation refuse when the cache filesystem cannot keep them. A filesystem that keeps them keeps both. No entry is written over another or normalised |
| LFS pointer bytes | A pointer file in a local checkout is captured byte for byte, with no contact with LFS storage. A materialised payload is captured as ordinary bytes |
| Local freshness | A content change with no VCS change gives a new snapshot. Old readers keep old bytes. Controlled concurrent edits refuse with no partial descriptor |
| Corrupt object | A tampered snapshot refuses as `skill_cache_corrupt`, with its remedy. No worker or job launches, and the object stays as it was |
| Concurrent publication | Publishers behind a barrier and an existing reader see no partial object. The losing publisher checks the winner. A killed publisher cannot publish a partial descriptor. The rename refuses an existing empty directory. A platform without that rename refuses as `skill_cache_unavailable` and leaves no object |
| Lifetime | Independent and detached readers keep their directories and resources after the parent exits, the source goes and the settings change. Ordinary managed descendants are reaped with the group. After a quiet manual removal, the next resolution publishes the present source again and uses no neighbour object |
| Request and evaluation | `load_context` and `select` receive the same request, and a change to the copy in `load_context` does not reach `select`. Top-level code sees no request. The caller byte range is exact for non-ASCII text, every line ending and text that resembles a delimiter. `skills` has no offset fields. The label and delimiters occur only in the wrapper. A quoted path cannot become prompt structure |
| Host reads | A read of the descriptor with `ravel::read_text` is a measured read in the notice. `ravel::env("RAVEL_SKILL_DIRECTORIES")` throws `env_not_granted`, and a grant of that name refuses as `excluded_grant` |
| Harness runs | A fake harness in a harness run sees this session's descriptor in `RAVEL_SKILL_DIRECTORIES` when delivery is enabled, and no variable when it is disabled. It reads the resources outside its working directory |
| Bounds and frames | Enabled delivery with an empty task still bootstraps. Each count and byte bound refuses at its limit and passes below it, with controls that remove the bound. The three tests of [frame bounds](configuration-evaluation.md#frame-bounds) pass where their platform admits them |
| Slow valid source | A controlled delay times out with the effective deadline and the settings remedy. A larger valid deadline succeeds with every check. A malformed deadline refuses |
| Cancellation | INT, TERM or HUP during a controlled capture refuses as `skill_resolution_cancelled`, exit 128 plus the signal number. No staging stays, and Ravel raises the same signal again |
| Read access | A child and its descendants read resources outside the working directory. A write to a snapshot file fails by its file mode, and a snapshot directory admits no new entry. A source that overlaps a protected path, also through an alias, refuses as `skill_access_unavailable`, exit 3, before capture |
| Removed confinement flags | `--confine` and `--runtime-read`, alone, together, in the `=` form and with `--json`, refuse as `confinement_withdrawn`, stage `cli`, exit 2. No settings read, cache work, worker or result channel follows. `--prompt --confine` launches with that text as the prompt |
| Delegate authority | Disposable trials tell inherited context that can send an early result from an adapter whose scrubbed delegate cannot. First-writer behaviour has its own check. Each trial names its adapter |
| Directory recovery | With the instructions retained, the prompt path is lost and the agent recovers the same descriptor through `RAVEL_SKILL_DIRECTORIES`. Stale values are replaced, and disabled delivery removes the name. A nested child alone receives a new value. Loss of both path channels gives a report of missing context |
| Nested sessions | A nested resolution sees current sources and returns only its own result. The paths and channel of the parent stay intact |
| Version transition | Schema 3 refuses with and without sources. Schema 4 works with and without sources. A mismatched pair refuses. Ravel 1.1.0 refuses shared settings that hold `skills`, exit 2, and separate prefixes cannot prevent it. Ravel 2.0.0 refuses `policyEnv`. An isolated `HOME` permits 1.1 native-only and 2.0 directory launches at the same time. In a shared `HOME` without `skills`, a 2.0 launch delivers the default sources. Existing ending commands stay usable |
| Standalone resolution | No configuration script, channel or harness. The plain preamble and the JSON describe the same directories as a launch. Disabled and failed outputs differ. Retries keep only complete useful objects |

### Cases of the Lua skill contract

These cases run at the command-line seam: the real `ravel` commands, a sandbox
home and fake harness programs on a private `PATH`. Each fake records its
arguments, environment, input and the files that it can read. The cases of
delivery and inspection follow in the next table.

| Case | Observable acceptance at the public seam |
| --- | --- |
| File and directory skills | An owner namespace with `commit-style.md` and `release-check/SKILL.md` gives `antony:commit-style` and `antony:release-check`. A dot entry, a directory without `SKILL.md` and a name outside the grammar give no skill and refuse nothing. A selection of the meant identifier refuses as `skill_not_found` |
| Descriptions | A `description` key wins. Without it, the first paragraph after a heading and a `<!-- tc: on -->` line serves, with its white space collapsed. A folded YAML block works. 1,536 characters pass, and 1,537 make the skill invalid. A body that opens with a list gives no description |
| Keys outside the form | `harnesses`, `paths`, `disable-model-invocation` and a misspelt `descripton` change nothing. A `name` that differs from the bare name, an anchor, a tag and a repeated key make the skill invalid |
| Hooks | A directory skill with `inject` and `run` handlers is valid, also with `run` on `question`. `hooks` in a file skill, `inject` on `question` or `reply`, an unknown event and a missing program make the skill invalid. An available skill's hooks never run |
| Project inheritance | From a nested directory, inspection, preview and launch use the nearest trusted script and inherit skills individually. A local skill shadows a bare name. An explicitly selected qualified skill remains available. A project hook stays inactive until applied. A linked project directory refuses. An untrusted project directory, even above a trusted root, stops all three commands before evaluation and the refusal names its path |
| Namespaces | Owner, installed and configured sources each give namespaces. `sources` adds to the installed sources, and `defaults: false` omits them. A namespace from two places refuses only a session that names it, as `skill_namespace_conflict`, and the refusal names both places |
| Protection | A linked `skills`, a linked namespace and a link to `..` give no namespace and capture nothing. A link inside a namespace that leaves it refuses as `skill_resource_invalid`. No snapshot ever holds `config.lua`, `settings.json` or a Lua module. A configured source that overlaps the configuration directory refuses as `skill_access_unavailable` |
| Settings versions | Lua with version 1 and Rhai with version 2 refuse as `settings_invalid` at `skills.schemaVersion`, exit 2. `mandatory` in version 2 refuses with a remedy that names `applied`. An absent `skills` key reads the installed sources and the owner skill directory |
| Defaults and replacement | A route's own field replaces the table's field whole, and `{}` empties it. Two bases that set `applied` refuse as `route_conflict`. A function result and a menu route carry the fields. With no field anywhere, the prompt equals the original prompt byte for byte |
| Order and overlap | `applied` keeps its order, and a pattern expands in name order at its place. `available` follows identifier order and leaves out applied skills. A repeated reference in one field refuses as `config_invalid` |
| Checks before the launch | An unknown namespace or identifier refuses as `skill_not_found`. An invalid skill under a pattern refuses as `skill_invalid` and names the skill. Two delivered skills with one bare name in the bare-name namespaces refuse as `skill_bare_name_conflict`. Each count bound refuses above its limit and passes at it |
| Order of a Lua launch | The worker receives no `skills` and no prepared prompt. A spy records that Ravel captures only the sources that the skill selection names. A broken source that no reference names refuses nothing. A harness run during the evaluation receives no skills. The resolution deadline runs after the evaluation |
| Rhai unchanged | Each case of the table above this section passes with a Rhai configuration and version-1 settings, as in Ravel 2.0.0 |

### Cases of Lua delivery and inspection

These cases run at the same command-line seam. Stand-ins for `claude`, `codex` and
`opencode` record their arguments, environment, input and readable files. The
cases of a real model and a real harness belong to the
[actual harness trials](#actual-harness-trials).

| Case | Observable acceptance at the public seam |
| --- | --- |
| Empty skill selection | No delivery record, no delivery option, no `RAVEL_SKILL_DELIVERY` and no private plugin directory. The prompt equals the original prompt byte for byte |
| Delivery record | Two launches with the same skill selection over the same sources give the same record path. The record holds no caller byte, and its order of `applied` and `available` follows the selection |
| Command route | `ravel.prompt` receives the whole preamble and the caller block. `ravel.original_prompt` receives the original bytes, and `ravel.preamble` the preamble alone. A route without a marker receives no skill text |
| Claude Code | The fake receives `--append-system-prompt-file`, `--plugin-dir` and `--settings` after the directory options. Each session plugin carries its namespace as its name, and each native skill file holds only `name`, `description` and the pointer. The system file sends the agent to the catalogue of the record for a missing description. The settings declare `SubagentStart` also without a `delegate-start` handler. A `question` handler gives `PreToolUse` with the matcher `AskUserQuestion`. A skill whose only handler is `question` gives that hook and Ravel's own `SubagentStart` alone, so no other tool reaches the handler |
| Codex | The fake receives `-c developer_instructions` with the whole preamble, and one `-c hooks.EVENT` for each declared form event. A `question` handler gives `PreToolUse` with the matcher `request_user_input` and its own trust entry. A skill whose only handler is `question` gives that hook and Ravel's own `SubagentStart` alone, so no other tool reaches the handler. `SubagentStart` is declared also without a `delegate-start` handler. Each entry of `-c hooks.state` has a key such as `/<session-flags>/config.toml:post_tool_use:0:0` and the hash of the normalised identity. A unit case matches one hash that Codex 0.172.0 reported for the same declaration |
| OpenCode | Run Mini with a private local plugin package. A stand-in loads the package, exercises its callbacks and reads system text on the first parent request, after compaction and in two same-profile children. Exercise failed registration, disabled plugins and denied trust. No dependent work runs after a detected failure |
| Applied and available | Use the same real writing rules on all adapters. Change the off switch between events. Only applied skills run handlers. Include a resource and duplicate bare names across namespaces. A command route refuses an applied handler before execution with a supported alternative |
| Events | Match each native input to the portable payload and its agent. Exercise repeated inputs, successful and failed edits, moves, multiple files, a lost event, interrupted children, late answers and duplicate reports. Missing or duplicate effects fail the check |
| Blocks | All handlers run in order. A valid block returns each reason with its skill name. An invalid, noisy or late answer cannot block. Contrast a denied question with a visible allowed one. A reply can block once even when the correction calls a tool or crosses compaction |
| Input during correction | Show text A, block it, show B, admit steering input and show C. Check only B and C with `afterBlock=true`. Repeat with the input held until settlement. Its first reply contains C alone with `afterBlock=false`. Run `prompt` once for the input in either case |
| Input during a check | Admit new work before the first verdict. Discard that verdict and check both texts with the allowance intact. Reverse the order. A block that already took effect still counts |
| Pending child | Hold the first parent stop. Complete the child and check earlier and later parent texts together. Cancel the child in a second run. Check the earlier text even without a wake. Repeat during correction with a false native flag. No second block acts |
| Texts of a turn | Include text before tools, omit reasoning and reset the list at a block. Supply the missing final Claude Code message from its native field. A missing boundary gives `texts=null` and uncertainty about a prior block gives `afterBlock=true` |
| Cleanup | Compare private and ordinary homes before and after a concurrent launch, cancellation, setup failure, timeout and reap. Ignore unrelated files. Never follow a replacement link or remove shared state |
| Full skill support | `inspect-config` and `preview-session` show the harness entry and the provider apart. A route that carries every handler shows full skill support, with the condition that the harness runs hooks. A route that lacks a handler shows the refusal and its remedy |
| Argument bound | A developer message over the argument limit of the platform refuses as `skill_limit_exceeded` before the launch, and names the subject |
| Environment | The managed process sees `RAVEL_SKILL_DELIVERY` and no `RAVEL_SKILL_DIRECTORIES`. A harness run of the evaluation sees neither |
| Delivery reads | Test two snapshot roots outside the workspace and their record, beside a denied sibling. Check literal pattern characters or refusal. Neither an owner denial nor a conflicting plugin can disappear when settings merge. No write access is added |
| Nested launch | From OpenCode, run a nested evaluation with an explicit run and an adapted decision. Launch a command naming OpenCode, then a separate adapted session. No child sees the parent's generated settings, permissions, plugin or hooks. The new adapter uses its own settings. Preserve an unmarked owner value or refuse a conflict |
| Static inspection | `inspect-config` shows each section with no function call, no harness run and no cache object. A spy harness sees no call. A kind that would refuse shows the code |
| Evaluated preview | `preview-session` gives the command line, delivery and exact prompt. Match the refusal code and status of `start-session`. No selected session receives a channel or plugin directory. A decision still runs with its own channel |
| Notice | The routing notice shows each placeholder, and no prompt body, skill body or hook context. Check account warnings on the selection and decision run with `skills=null`. A route that copies `request.originalPrompt` gives a warning in the preview |
| Language of a command | `inspect-config` and `preview-session` beside `config.rhai`, and `skills resolve` beside `config.lua`, refuse as `command_language_unsupported`, exit 2 |

### Actual harness trials

Actual Claude Code and Codex trials are separate acceptance evidence. They run
in a sandbox home, which the
[configuration evaluation specification](configuration-evaluation.md#sandbox-home-for-real-harness-runs)
defines. The sandbox isolates native skill roots and leaves the owner's
installations unchanged.

A task activates a craft skill by its activity, without naming it. A trace
shows the listing or the description inspection, then the read of the skill's
absolute path, **before** the governed action. The trials observe the
mandatory order, a supporting-resource read, compaction and re-entry, and one
delegate. They include missing guidance, ambiguous directory matches and a
stale native copy.

The trials exercise every row of the
[agent discovery rules](#agent-discovery-and-native-installations). They use a
bare name and a name with a plugin namespace with native copies absent. They use
a native loader with a match and without one, an express native-only
restriction and a concrete file path. Each observation matches its row, and
Ravel chooses no skill. A skill with `disable-model-invocation: true` stays
unread until the caller names it.

The caller gives a "first" instruction qualified by "after any mandatory
guidance". The trial observes the mandatory reads before that caller action.

For compaction, a trial first loses the path while the instructions survive.
It then loses the whole preamble, with its recovery instruction. In that case
the environment variable stays available, and the trial gives no new reminder.
The trial observes whether the agent recovers the descriptor and reads the
mandatory guidance again before it acts. A failure is an explicit acceptance
gap. A prompted retry is not unprompted recovery, and the retained variable is
no evidence of success.

Each trial records the harness, model and version, and the native isolation.
It records the provenance of the selected directories, the delegate mechanism,
the sandbox mode of the harness and the order of reads and actions. It records native startup
text that the harness added already. It records the inherited ending context of
each real delegate and whether the delegate obeyed the instruction not to end.

#### Lua harness trials

Run the real launcher in a sandbox with the owner's approval for the
named account and usage. Keep the program version, service, model,
effort, test conditions and redacted results together. Never publish
credentials, raw transcripts or the owner's configuration. Compare the
actual model request with the preview. Observe delivery separately from
what the model chooses to quote or do. No stand-in certifies a service.

Match each request to the agent, connection and stage. Use a trace at
the program that sends the model request. Check the effective model and
effort there. Check the account against service usage records. Test
directory access by reading a permitted file and a denied control.

For Claude Agent, seek a private trace of the actual input sent by
local Claude Code, with the owner's permission. Compare distinct
test markers in the prompt, tool result and system context, including
after compaction and in a child. The [OpenCode log](../skill-discovery-design-evidence.md#which-program-controls-the-skills)
can show injection but cannot establish receipt on this connection.
If a trace or service record cannot establish a fact, report that fact
as unproved. A successful reply cannot fill that gap.

| Case | Required observation on each supported harness |
|---|---|
| Launch and decision | The interactive prompt survives intact, then a second input works. A separate noninteractive decision receives only the question and yields one valid answer. The service, model, effort and permitted directories match the route |
| Decision tools | Apply a restrictive profile through `ask.args`. Observe a permitted fixture read and a denied write without approval in separate runs. Check project trust before plugin execution |
| Session and prompt | The first request on startup, resume, clear and successful compaction receives fresh context. Each admitted human prompt runs its handlers once. Neither a correction nor a continuation after compaction triggers `prompt` |
| Context history | Mark each input, child creation and write separately. Check one copy on the first eligible request and after another tool and a new turn in that history. Check isolation between children. Compact through the old events. Check no replay, one pending write result and fresh session context |
| Delegation | Two real delegates receive the selected instructions before work, read a requested resource and issue distinct `delegate-start` and `delegate-reply` events. Cancelling another delegate produces no invented answer |
| Skill selection | Toggle the writing rules between events. Read the record, an available skill and its resource outside the workspace without help. Repeat after compaction and inside a child. Check the denied sibling and denied writes. Only applied hooks run |
| File change | A real successful file tool writes the destination and supplies context to the next request. A failed write creates no false event |
| Question | In an interactive mode with a visible control, deny the original question before the form appears. Check receipt of the reason, an allowed revision and the human's answer |
| Reply | Request a block on every reply. A correction calls a tool and finishes without another block. Repeat across compaction and the input and child cases of the command-line seam. After a late or cancelled child, check the parent before completion. Steering keeps the correction texts and spent allowance. Only the next turn can block again |
| Isolation | Check the normal session and its permissions alongside the trial. No trial state, credentials or running process escape on success, failure or interruption |

Pair each check with a fault that makes it fail in the trial driver's
offline test. Report unobservable effects as unproved. Where a version
lacks a required effect, capture the failing case and its consequence
before proposing any change to the requirement.

For direct Claude Code 2.1.322, use the command-line tests for
two orders that the [live trials](../skill-discovery-design-evidence.md#direct-claude-code-settlement)
could not force. In one, cancellation leaves the parent silent.
Check that the final stop submits the earlier parent text alone.
In the other, Claude assigns new input to model work before the
first check returns. Check that Ravel drops the old verdict and
checks both texts with the correction still available.

Report both live cases as unproved. Their absence alone does
not hold up packaging. The [turn rules](#one-correction-per-turn)
still apply. An observed failure, including a parent finishing
without its final check, blocks packaging. Repeat the live checks
on upgrade or when a supported control can trigger either order.

For direct Codex 0.172.0, report the [failed and unproved
cases](../skill-discovery-design-evidence.md#what-would-change-the-direct-codex-verdict)
in the 2.1 release notes. The owner moved those checks to
[issue 38](https://github.com/Linkuistics/Ravel/issues/38) after 2.1.
They cover parent completion after a late or cancelled child, input
during a check, correction, the question dialog, pending edits and
delegate recovery and access. Keep these cases open for full support.
Reproducing a failure in an offline test does not establish delivery.

For OpenCode Mini 2.5.1, end the live trial after the queued turn.
Report [same-job resume and in-place clear](../skill-discovery-design-evidence.md#resume-and-clear-in-mini-251)
as limitations. Exercise the corresponding handler, identity and
context checks offline. A new launch or a screen redraw cannot
establish either effect. Check the pending write and automatic
continuation across compaction in the pinned Mini with a local usage
signal. Keep a real summary, fresh context, resource reads, steering
and queued input in the subscription trial. Recheck these limits
on each upgrade.

##### Evidence by program

The [Claude Code trial](../skill-discovery-design-evidence.md#block-trial-record)
and [Codex trial](../skill-discovery-design-evidence.md#codex-block-trial-record)
observed both blocks. Two Codex checks that asked for quotations failed
despite delivery. Check actual context and exercise a real file change in
both trials. The [OpenCode probe](../research/harness-channels-a.md#opencode)
observed the denial and a correction with a local substitute service.
It leaves the account trials and the full sequence above open.

`task harness:trial:claude` runs the trial of the Claude Code adapter. By default it
launches the real `ravel start-session` six times in a sandbox home with the
owner's sign-in. The first session takes five turns: the task, `/compact`, a
question, `/clear` and a question. The next launches resume that session,
fork it and select the bulk skills over the listing budget. The fifth
launch runs the probe of the blocks in one turn. The sixth checks the
[file event and its history](../skill-discovery-design-evidence.md#direct-claude-code-file-trial).

Use `CLAUDE_TRIAL_ONLY=write` for the file trial alone. It creates a
private project under `/var/tmp` because the writing checker skips the
usual temporary folders. It runs the shipped writing skill and a probe.

The model writes the same test sentence in two files. The driver
switches the checker off between turns. It checks the finding on
the first file and both original results. The third write must fail
without a file or event.

With separate approval, `CLAUDE_TRIAL_TRACE=1` keeps the sender's
[request and response bodies](https://code.claude.com/docs/en/monitoring-usage#api-request-body-event)
in the private report. The trial checks each original result and one
copy of its context on the next request. It checks both again after a
read and on a later turn. Without tracing, the report leaves receipt
unproved. This trial disables nonessential traffic in Claude Code.
An ordinary launch can make additional requests.

A `-p` run offers `AskUserQuestion` only with a permission host. So the probe
launch names the tool of a small MCP server of the trial in
`--permission-prompt-tool`. Claude Code runs the hooks before it asks the
host. Each call of that tool therefore stands for a question dialog, and a
blocked question gives no call. The tool answers each question that reaches
it, so the model receives an answer.

Each session runs
`claude -p` with stream-json input and output, because the interactive mode
holds back the settings hooks until the owner accepts the workspace trust
dialog. Claude Code ignores a positional prompt beside stream-json input. So
the harness entry of the trial names a wrapper, which sends Ravel's prompt as
the first message and passes the other arguments unchanged. The task writes
its report outside the repository and exits 1 when a check fails.
`task harness:trial:claude:test` tests the task against a fake Claude Code in
`task check`.

For the [input timing trial](../skill-discovery-design-evidence.md#direct-claude-code-input-timing),
use the same task with `CLAUDE_TRIAL_ONLY=timing` and
`CLAUDE_TRIAL_TRACE=1`. Obtain approval for subscription usage
and private tracing first. Accept trust only for the disposable
project. The recorder saves the terminal, so enter no credentials.

Watch `runs/timing/windows.jsonl` in the private report. Each
opening gives 45 seconds to submit one message. Send each message
in one write, then send Enter separately.

1. When Read waits, send `Reply Cedar.` and let the turn finish.
2. Send `Reply Apple.` When the correction Berry waits, send
   `Reply Cherry.` Wait for settlement.
3. Send `Reply Dawn.` When its first check waits, send
   `Reply Echo.` Wait for settlement.
4. Send `Reply Frost.` When its first check waits, send
   `Reply Gale.` Immediately after Enter send Ctrl+X Ctrl+S
   together. Wait for settlement and use `/exit`.

The checks compare the key positions, native queue records,
prompt IDs, sender requests and portable events. If the terminal
queues the input or restarts a correction after a block, that
attempt cannot prove admission before the verdict. A request
without an indexed response fails the sender index check.
The grader still checks completed exchanges.
To check a saved report without
a launch, run `python3 -IB scripts/claude_timing.py grade REPORT`
in the launcher directory with the private report path.

To isolate [send now during correction](../skill-discovery-design-evidence.md#direct-claude-code-settlement),
use `CLAUDE_TRIAL_ONLY=restart` with the same consent and tracing.
The opening prompt requests Frost. When its check opens in
`runs/restart/windows.jsonl`, send `Reply Gale.` and then Enter.
Wait for the second request body in `runs/restart/trace` before
sending Ctrl+X Ctrl+S together. Let the turn settle and use `/exit`.
Check the order of feedback, attempted correction, dequeue and
replacement. Compare each body with the preceding message and
match the final response to the handler. Keep any missing index
entry or response visible even if the replacement succeeds.

For the [background child trial](../skill-discovery-design-evidence.md#direct-claude-code-child-trial),
obtain approval for one Sonnet launch with background agents and
private tracing. Use `CLAUDE_TRIAL_ONLY=children` and
`CLAUDE_TRIAL_TRACE=1` with the same task. Accept trust only
for the disposable project. Enter no credentials.

1. Wait for Silver and the late answer Amber. The first block
   requests another child. Wait for Copper and the late answer
   Gold. Let the correction finish.
2. Send `Run Cancel.` Wait for Bronze and for
   `runs/children/cancel.txt.waiting` in the private report.
   On 2.1.322 send Ctrl+X Ctrl+K twice before the Read returns.
   Send each pair together. Check that the terminal confirms
   cancellation. The first block requests another child.
3. Wait for Zinc and `retry.txt.waiting`. Open the background
   task list and select the new agent. Use x to stop that agent
   during correction. Check for a wake and let the turn settle.
4. Send `Run Interrupt.` When `interrupt.txt.waiting` appears
   in the same directory, press Escape. Wait for the terminal
   to confirm interruption and use `/exit`.

With approval for a concurrent ordinary session, run Claude Code
directly in a separate home. Check a permitted read, a denied
neighbouring read and a denied write. Compare ordinary settings
and permissions before, during and after the trial. Check the
recorded project, home, delivery,
turn file and processes after exit. Keep the report private.
Use `python3 -IB scripts/claude_children.py grade REPORT`
to check it again without a launch. Either cancellation control
can wake the parent. A wake leaves cancellation without a wake
unproved.

For the [history trial](../skill-discovery-design-evidence.md#direct-claude-code-history-trial),
obtain approval for two Sonnet launches, two delegates, compaction
and private tracing. Run the same task with
`CLAUDE_TRIAL_ONLY=context` and `CLAUDE_TRIAL_TRACE=1`.
Keep the private report outside the repository.

The first launch writes a file and takes a second input that requests
two foreground delegates. It then takes `/compact`, a new input,
`/clear` and another input. The second launch resumes that last
session. Both use print mode with stream input and medium effort.
The trial checks each preview against the launch and matches request
files to turns and children independently of the hook markers.

The probe gives each event a fresh marker. The trial compares each
joined context with the system messages in the sender history.
The parent and both children must read the record, the available
skill and its resource.

The trial denies a neighbouring read and a write. Only applied hooks
may run. The report separates those checks from the answers.
Missing sender evidence fails the trial.
For both manual and automatic compaction, compare every delegate
reply with its start and the actual assignment. An internal
summary stop alone must produce no delegate reply.

For the [pending write trial](../skill-discovery-design-evidence.md#direct-claude-code-pending-write-trial),
obtain approval for two Sonnet launches, automatic compaction and
private tracing. Use the same task with `CLAUDE_TRIAL_TRACE=1`.
Give each launch its own private report directory.

1. Run `CLAUDE_TRIAL_ONLY=pending-control`. The probe blocks the
   first reply. It asks the model to say Writing, create a file and
   say Finished. A random tag in the feedback separates the usage
   levels of the first reply and the write.
2. Check the first two responses in the sender trace. For each one,
   add the input, cache reads, cache creation and output in tokens.
   Choose a threshold between the totals. Allow room above the first
   total for the feedback. On Claude Code 2.1.322 the trial sets a
   200,000 token window. The effective window is 180,000 tokens.
   Divide the threshold by 1,800 to calculate the percentage.
3. Run `CLAUDE_TRIAL_ONLY=pending` with `CLAUDE_TRIAL_PERCENT` set to
   that percentage. For example, `8` gives 14,400 tokens. Recheck
   the timing on each upgrade.

The two launches each take one prompt. Only the second must compact
after the write and before the next primary request. Check each
summary attempt and match the accepted summary to the continuation.
Compare the full result and its context with the control. The correction
must include the texts on both sides of the write. Check that the
second block has no effect.

For the separate [decision trial](../skill-discovery-design-evidence.md#direct-claude-code-decision-trial),
obtain approval for two Sonnet decisions and private tracing. Run the same
task with `CLAUDE_TRIAL_ONLY=decision` and `CLAUDE_TRIAL_TRACE=1`.
Use `decision-read` or `decision-write` for one case. Each evaluated
preview calls the deciding model once without launching the selected
route. The trial pins the model to `claude-sonnet-5-5` at medium
effort.

The [decision tool policy](lua-configuration.md#tools-in-a-decision)
relies on the owner's harness profile. The trial passes the restrictions
through `ask.args`. Its wrapper checks the arguments, working directory
and exact question before launching Claude Code. It returns the final
answer on success. If Claude Code reports a permission denial, the
wrapper exits with status 77 and withholds the answer. The trial
checks that Ravel refuses for that reason.

`task harness:trial:codex` runs the trial of the Codex adapter. By default it launches
the real `ravel start-session` four times in a sandbox home with the
owner's sign-in. The first session takes the task, a compaction, a question,
a clear and a question. The task asks for a delegate without a role and for
a delegate of the role `auditor`, which the sandbox's `config.toml` declares
with its own developer message. The next launches resume the first thread
and fork it. The last launch runs the probe of the blocks in one turn.

Two checks use the [recorded input](../skill-discovery-design-evidence.md#codex-canary-trial)
of the first launch. A rollout is the local history that Codex keeps
for one thread. Before resume, the trial matches each rollout to its
thread ID and checks the developer messages before the first model
action.

- `hook-context-reaches-model` requires both the session marker and
  the prompt marker in the original parent thread.
- `delegate-preamble` requires the delegate preamble, the delivery
  record path and the delegate marker together in the auditor's input.

The report records quotations separately. A model can decline to
quote a marker. A hook notification alone shows only what the hook
produced. Neither determines the result of these checks. A pass
leaves the outgoing request and service receipt unproved.

The interactive Codex is a client of its own app-server and needs a
terminal. So the harness entry of the trial names a wrapper. The wrapper
passes each `-c` option of Ravel's command line to `codex app-server`
unchanged, and turns `--model` into `-c model`. Its client sends Ravel's
prompt as the first turn and follows the plan of the launch over the
app-server protocol. The interactive `/clear` is a `thread/start` with the
source `clear`, so the plan reaches each source of `SessionStart`.

The probe turn runs in Plan mode, because Codex offers `request_user_input`
only there. The client selects the mode in `turn/start.collaborationMode`.
That field is experimental, so the client of the probe launch opts in to the
experimental API. The instructions of Plan mode are a section of their own,
and the developer message of the launch stays.

The client answers each question request of the app-server, `item/tool/requestUserInput`. Each request
therefore stands for a question dialog, and a blocked question sends none.
The app-server sends no item for the result of a tool call. So the trial
reads the result of the blocked call from the rollout that the payload of
`Stop` names.

Before the first launch, the trial asks `hooks/list` for the hash of each
probe hook in the sandbox's `config.toml` and trusts it there. The probes
record the native payloads, such as the source `fork`. Ravel's hooks receive
no trust from the trial. The trial checks that `hooks/list` reports each of
them `trusted` with the hash of Ravel's trust record, and that each one ran.

The sandbox sets `SHELL` to `/bin/sh`, and the trial checks that its login
profile writes nothing. The task writes its report outside the repository
and exits 1 when a check fails. `task harness:trial:codex:test` tests the
task against a fake Codex in `task check`.

For the [file trial](../skill-discovery-design-evidence.md#direct-codex-file-trial),
set `CODEX_TRIAL_ONLY=write` and `CODEX_TRIAL_TRACE=1` together. Obtain the
owner's approval for subscription use and private tracing first. This
selects one launch with the ChatGPT sign-in. Keep the report outside
the repository. The [Codex trace](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/rollout-trace/README.md)
contains prompts, tool calls, results and model requests.

The disposable project permits writes. One patch adds a file and moves
another. The driver turns off the writing checker before the next patch.
Each successful patch precedes a separate read. Later turns try to edit
a missing file and to write outside the project.

The trial compares the preview with the launch, the native events with
the portable events and the tool results with the outgoing history. It uses the recording
binary to reconstruct requests that continue a previous response.

The same launch checks [parent history](../skill-discovery-design-evidence.md#direct-codex-parent-history).
The probe marks startup, each prompt and each successful patch
separately. Match each planned input to the client, the native
submission and its turn. Check the complete writing instruction at
startup and the reminder on the first input. The switch stops new
reminders. It must leave earlier results in history.

Compare the user and developer text of each outgoing request with the
reconstructed history. For an incremental request, verify the link to
the preceding response before adding the new text. Check a first
request that references a warmup against its recorded warmup input.

`task harness:trial:codex:write:local` rehearses these steps with a
loopback responder and no account. It compares the recorded requests
with the bodies that the responder receives. This check needs the
pinned Codex. The ordinary `check` runs the fault tests without Codex.

For the [turn trial](../skill-discovery-design-evidence.md#direct-codex-turn-trial),
run `task harness:trial:codex:turns:local` first. It compares the
ordinary sender requests with a loopback responder and checks the
extra summary request there. It expects the pinned version to take
input sent during the reply check only after the verdict. The fixed
local summary also loses the correction instruction. The trial
reports must keep both limitations visible.

Obtain approval for two ChatGPT launches with private tracing. Run
`task harness:trial:codex` with `CODEX_TRIAL_TRACE=1` and
`CODEX_TRIAL_ONLY=turns`, then with `CODEX_TRIAL_ONLY=turns-compact`.
Use separate private directories. Both apply the writing rules
and a probe that requests a block at each reply.

- In Plan mode, put a task handle in the first question and remove it
  from the revision. Match the denial to the failed call in the next
  request. Only the revision may reach the client. Check its answer
  on the following request and check the writing block on a coded reply.
- During a correction, steer while a command runs. Repeat with the
  input held in the client until completion. Steer during a command
  before the first check too. Compare the texts on screen with both
  checks of each turn. Match the prompt events to the admitted inputs.
- Hold the first check open until Codex acknowledges a steer or the
  probe times out. Compare the input order Codex reserves with the
  rollout, prompt event and first outgoing request containing that
  input. Require a discarded verdict only if the work joined before
  the block. Acknowledgement alone leaves that case unproved.
- In the second launch, cross the automatic compaction limit during
  correction. Read the delivery record after the summary. Require
  one summary, fresh start context, no extra prompt, a spent allowance
  and only the visible correction texts on either side of the summary.
  Check the full correction instruction in each continuation.

For the [pending write trial](../skill-discovery-design-evidence.md#direct-codex-pending-write),
first run `task harness:trial:codex:pending:local`. The loopback
responder checks the actual requests, including the local summary
that the sender trace omits. The task expects the control to pass
and the pinned program to lose both pending results after compaction.
The ordinary `check` tests the grader against damaged evidence.

Obtain approval for two ChatGPT launches and private tracing.
Run `task harness:trial:codex` with `CODEX_TRIAL_TRACE=1` and
`CODEX_TRIAL_ONLY=pending-control`, then with `CODEX_TRIAL_ONLY=pending`.
Use separate private report directories. Both runs use the file
trial's first patch with filler in the same JavaScript result.
Only the second sets the automatic limit to 3,000 tokens after
the prefix. Require one completed summary after the patch returns
and before the next ordinary request in the same turn. After that
summary, read the delivery record and the new file together.
Check both against the complete command output. Print only the
obligations and fixture to avoid triggering a second summary.

Compare the original tool result and joined writing feedback on
that request, after a separate read and on the next human turn.
Require one copy of each, the selection and fresh session context.
Retire the old startup and prompt results. The summary must produce
no prompt event. The subscription grader fails each unmet check.

For the [parent continuation trial](../skill-discovery-design-evidence.md#direct-codex-parent-continuations),
obtain approval for three ChatGPT launches with private tracing.
Set `CODEX_TRIAL_ONLY=continuations` and `CODEX_TRIAL_TRACE=1`.
Run `task harness:trial:codex` once. The first launch starts a
thread, compacts it and opens another through clear. The second
resumes the original thread. The third forks it after the resume.
Check the native fork against the portable source `resume`.

Use two turns at each stage. The two inputs after clear are identical.
Check the preview and prepared prompt on each launch. Compare every
ordinary outgoing request with its thread, the delivered instructions
and the results still due in that history. A summary can retain human
text after replacing the hook results. Clear must discard the old
history. Use fresh markers and a second observer on the available skill
to detect a hook that ran without being applied.

At startup and after compaction, the parent uses shell commands
to read the record, the available skill and its resource. Compare the
paths and contents with the fixtures. Check a denied read beside the
record directory and a denied write inside it. The neighbour has no
file permissions. The Codex sandbox allows general reads and denies
writes. This trial tests an existing denial. It cannot demonstrate
that the sandbox restricts all reads to selected files.

`task harness:trial:codex:continuations:local` uses a loopback
responder and no account. It fails one summary before allowing
the next. Compare the two requests at the responder and check that
the failure added no session event. The ordinary `check` exercises
the grader with damaged histories, events and command results.

**Direct Codex delegates.**

For the [child history trial](../skill-discovery-design-evidence.md#direct-codex-delegate-history),
first run `task harness:trial:codex:delegates:local`. It uses the pinned
Codex and a loopback responder. It succeeds only if the sender matches
the requests and the grader reproduces the three documented failures.
The ordinary `check` runs damaged histories, assignments and hook
records without an account.

For a subscription trial obtain approval for one ChatGPT launch,
two child summaries, possible automatic parent compaction and private
tracing. Set `CODEX_TRIAL_ONLY=delegates`
and `CODEX_TRIAL_TRACE=1`. Run `task harness:trial:codex` with the
approved model and effort. The live grader reports each unmet check
as a failure. Keep the report private.

Give the default child and the auditor fresh histories. Match their
native identities to the sender and require each start result in its
own first request, through tools and into the second assignment.
A filler read in that assignment triggers automatic compaction with
a limit of 9,000 tokens after the prefix. Require the summary result
in the next request. Check the replacement of old hook results and
the delivery of fresh context separately. Repeat the file checks in
a third assignment without supplying paths. A scripted read alone
cannot establish that a model found the record.

The parent shares the token limit and can also compact. Match any
parent summary to the next request and check that new start context
replaces retired markers. Report extra commands separately from file
access, including the required record reread after compaction. Compare
assignment payloads at the parent and the child. When the payloads are
encrypted, a match establishes transport only. Keep unaided recovery
unproved until the assignment contents can be verified. The
[subscription observations](../skill-discovery-design-evidence.md#child-histories-on-chatgpt)
record the outstanding delivery failures.

**Direct Codex child completion.**

Run `task harness:trial:codex:children:local` without an account.
The [child trial](../skill-discovery-design-evidence.md#direct-codex-child-trial)
compares the order of the parent's stop, the child's completion,
the notification and the end of the parent turn. The local task
checks for the recorded failures on Codex 0.172.0. A successful
reproduction still leaves the final parent check unmet.

Obtain approval for one ChatGPT launch and private tracing before
running `task harness:trial:codex` with `CODEX_TRIAL_ONLY=children`,
`CODEX_TRIAL_TRACE=1` and the approved model and effort. Keep the
report outside the repository. The client submits seven inputs and
requests six fresh children. Repeat a late answer, a cancellation by
the parent and a cancellation by the client during correction. The
last input tests interruption of the parent. Compare actual timing
with the requested order. A child that finishes before the first
parent stop cannot establish the late case.

**Direct Codex decisions.**

For the [decision trial](../skill-discovery-design-evidence.md#direct-codex-decision-trial),
obtain approval for two ChatGPT decisions and private request tracing.
Run `task harness:trial:codex` once with `CODEX_TRIAL_ONLY=decision-read`
and once with `CODEX_TRIAL_ONLY=decision-write`. Set `CODEX_TRIAL_TRACE=1`
for both. Each uses a fresh report directory, a fresh home and an
untrusted Git project. The default model is `gpt-6.3-astra` and the
effort is fixed at medium. Keep the reports outside the repository.

Each evaluated preview asks `codex exec` one question. The trial
wrapper checks the exact input and arguments before launch. It passes
the final answer through after a successful command and reports a
failed command with exit 77. Plain `codex exec` can return success
after a denied write. See the [decision tool policy](lua-configuration.md#tools-in-a-decision).

`task harness:trial:codex:decision:local` exercises both previews
with the pinned Codex, a loopback responder and no account. The
ordinary `check` uses a fake Codex to test the failure cases.

The OpenCode trial uses `task harness:trial:opencode`. Keep the
trial workspace and settings separate. Use the harness's existing
login without creating a Keychain or copying credentials. Check
the account again after each run. Launch interactive
Mini and a separate headless decision. Compare the same skills on the
ChatGPT connection, Claude Agent and a Kimi Code connection with K3 or
later. Keep [two paid model families on OpenRouter](https://github.com/Linkuistics/Ravel/issues/37)
outside the verified set until separate approval and live trials
establish the service, model and charges on each route.

Check the connection, model and account of
secondary requests too. On a subscription trial, exercise missing login,
exhaustion and conflicting API credentials with substitutes. An unexpected
paid fallback fails the trial. Ravel never retries through another service.

The direct Claude Code and Codex routes stay supported even if all
OpenCode checks pass. If subscription access or the experimental reply
callback fails, [compare Pi and its Claude extension](../skill-discovery-design-evidence.md#which-program-controls-the-skills)
under the same conditions before proposing an alternative. On each
OpenCode upgrade, verify that corrections still precede completion
through a tool call, a late or cancelled delegate, compaction and
steering. Queued input must retain its own correction. The
[subscription results](../skill-discovery-design-evidence.md#subscription-results-through-17-december-2026)
distinguish the trial settings from ordinary launches.

Run the [Gemini subscription trial](https://github.com/Linkuistics/Ravel/issues/36)
only when an approved account, suitable data terms and a working
connection exist. Record any gap. An expired pilot cannot
establish continuing availability. The [account evidence](../skill-discovery-design-evidence.md#subscription-access-through-one-harness)
describes the connections and what needs checking again. Test the trial
driver with `task harness:trial:opencode:test` in ordinary checks without
a sign-in.

Result attempts belong only in disposable trials. A fixture program cannot
prove LLM compliance. A prompt transcript cannot prove permissions. An unavailable
compaction or delegate mechanism is an explicit gap in the measurements. Grove checks its native-only compatibility separately from these
trials.

## Out of scope

- A resolver of skill names in a caller's prompt. Ravel never reads the prompt
  for skill names.
- Under Rhai, any reading of skill names or metadata.
- Replacing an installed skill at its qualified identifier.
- A skill pattern other than `NAMESPACE:*`.
- A hook that changes a tool call, or that blocks a tool other than the
  question tool.
- A block of `delegate-reply`, and a block of an event whose output is
  context.
- A second block of `reply` in one turn.
- One form event before any tool, with a filter of tool kinds. The owner
  chose the event `question` instead on 2026-12-05.
- Hooks on a harness without an adapter, and the executable plugins of issue
  4. Issue 4 stays open for them.
- A generic bridge that runs the hooks of a skill for a command route. The
  owner narrowed [full skill support](#full-skill-support) instead, on
  2026-11-28.
- A change of the meaning of an applied skill to fit a route, such as a move
  to `available`, a dropped handler or `inject` in place of `run`.
- Native skill registration on Codex and OpenCode. Their catalogue gives
  access to the available skills without changing the owner's installed skills.
- An option of `start-session` that writes a prompt body to a log.
  `preview-session` is the one output with a prompt body.
- A bypass of Codex hook trust for a whole launch.
- Inspection commands for a Rhai configuration.
- Automatic configuration of harness sessions that the owner opens
  independently.
- A garbage collector or a prune command.
- Management of native installations, hooks or marketplaces.
- A host function for skills.
- Fetch, installation or update of a source, and every VCS command.
- Git LFS hydration and submodule updates.
- A source override for one launch.
- Roots of a default source other than `skills` and `craft`, and a descriptor
  that would name them.
- A list of required default sources.
- Under Rhai, explicit sources beside the default ones.
- Operating-system confinement of a session.
  [Ravel does not confine a session](../adr/ravel-does-not-confine-a-session.md)
  records why.
