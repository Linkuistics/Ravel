<!-- tc: pending because the conversion has not reached this part of the document -->

# Using Grove

Grove drives a long-running workstream as a sequence of fresh agent sessions.
The workstream lives in a `.grove/` task tree inside a **Jujutsu** working tree
that you create and own. The bare lifecycle drives jj: run it in a tree with
no `.jj/` and it stops before touching anything, naming
`jj git init --colocate` — which makes an existing Git repository jj-enabled
while keeping its history and leaving every Git tool working.
`grove run` is a separate standalone invocation which needs no project or jj.

Before starting, install Grove as described in the [README](../README.md) and
install a [launch policy](#usage-launch-policy). Grove launches no session
without one.

This guide covers the whole installed command surface — the `grove` binary you
run, and the `grove-llm` verbs a session runs over the tree — plus every journey
from scaffolding a grove to tearing one down. It says what a Grove owner does
about launch policy and leaves the policy contract to
[Ravel](https://github.com/Linkuistics/Ravel/blob/v2.0.0/docs/session-cli.md). It does **not** carry
installation ([README](../README.md)), grove's vocabulary
([CONTEXT.md](../CONTEXT.md)), or the methodology a session executes (the
skills of the `grove` plugin and the five domain packs). Each is linked where it is reached. The set this
guide is obliged to cover is written down separately, in
[the coverage inventory](specs/user-guide-coverage.md), and the
[coverage map](#usage-coverage-map) at the end says which section answers each
row of it.

Transcripts below illustrate the current command boundary, with the working tree rewritten to
`/home/you/app`, the home directory to `/home/you` and the directories holding
programs to system paths. The launches in them were selected by the sample
policy.

<!-- tc: on -->

<a id="usage-launch-policy"></a>
## Launch policy

Grove resolves the first executable `ravel` in an absolute PATH directory. It canonicalises
the path once and checks the CLI version of that Ravel. Grove admits stable Ravel 2.x from
2.0.0. The PATH of the Grove invocation selects the installation. The owner’s
`~/.config/ravel/config.rhai` selects the command, and the optional
`~/.config/ravel/settings.json` sets bounds, environment grants and skill sources.

On the [directory route](#usage-directory-route), Ravel supplies the skills that
Homebrew installs with Grove. Each launch prompt names their captured directories,
so no harness needs a native copy. Delivery can be disabled explicitly in settings.

Grove's formula installs Homebrew's `ravel` as a dependency. Otherwise, install Ravel with
`brew install linkuistics/taps/ravel`. Grove and Ravel can have different prefixes and
different versions. A missing `ravel` names that install remedy.

<a id="usage-tap-trust"></a>
**Tap trust.** Homebrew does not trust a tap when `brew tap` adds it. A fully qualified
name trusts only the formula that it names, and a dependency from a tap that is not
trusted refuses to load. Grove's formula depends on `linkuistics/taps/ravel`, so run
`brew trust linkuistics/taps` before the first install of Grove, as
[Install Grove](../README.md#install-grove) shows. Homebrew's
[Tap Trust](https://docs.brew.sh/Tap-Trust#installing-from-a-tap) page gives the rules.

The fully qualified installs of `ravel` and `personal` on this page need no trust step.
Neither formula loads another formula from the tap. Homebrew’s unversioned `ravel`
is the supported runtime. No versioned prefix is required.

An unsupported or malformed version refuses. Empty and relative PATH entries, decoys
in the working directory and Grove siblings cannot supply a fallback.

Your `config.rhai` exports `SCHEMA_VERSION` 4 and defines `select(request, context)`.
The selection uses the kind, the prompt, an optional task file and handle, and the
working directory of the caller. Write or copy the configuration yourself. Upgrades
do not edit it.

Ravel has `start-session`, `end-session RESULT` and `skills resolve`, with ordinary
help and version flags. It has no init, inspect or record command and no SDK. A Rhai
script imports another by its path. Owner settings live in
`~/.config/ravel/settings.json`.

For example, an owner’s deterministic fixture configuration is:

```rhai
export const SCHEMA_VERSION = 4;
export const VERSION = "owner-1";

fn select(request, context) {
    #{ status: "selected", program: "/bin/sh",
       args: ["/absolute/path/to/your-harness.sh", request.prompt],
       provider: "fixture", model: "none", effort: "none", reason: "owner route" }
}
```

Your real routes choose your harness, model, effort and approvals. The
[Ravel CLI contract](https://github.com/Linkuistics/Ravel/blob/v2.0.0/docs/session-cli.md)
describes bounds and environment grants. Grove’s adapter, examples and provenance
conventions are readable Rhai caller assets. [The assets guide](../assets/ravel-policy/README.md)
says how to copy the sample. Configuration imports load them. Ravel embeds no Grove
module.

The lifecycle command is:

```sh
ravel start-session --kind=KIND --prompt=MANDATE --exit-dir=LAUNCH_DIR --task-file=TASK_FILE --task-id=HANDLE
```

The values come from the one selected leaf. The exit directory is launch mechanics. Grove
captures the result separately from the managed output. Grove supplies no policy path, no
config path, no record path and no named parameter.

Scaffolding verbs and tree verbs consult no policy. An unrouted kind refuses only at its
launch. The leaf stays live, and Grove resumes it after you correct the owner's route.

<a id="usage-directory-route"></a>
### The directory route

On the directory route, Ravel 2.0.0 adds the locations of your skill sources to each
launch prompt. The agent finds and reads its skills there, so no harness needs a native
copy. Grove sends the same mandate on every route, and it reads none of the settings.
The bare `grove` lifecycle and `grove run` both support the route.

**Homebrew installs the skills.** Grove's formula installs core and the five domain packs
beside the executables, one Ravel source each:

| Source | Content | Roots |
| --- | --- | --- |
| `grove-core` | Grove's methodology: the spine, the kinds of core and `configure-grove` | `skills` |
| `requirements` | The requirements kinds, from RequirementsSkills | `skills` |
| `design` | The design kinds and the design craft skills, from DesignSkills | `skills` and `craft` |
| `engineering` | The impl and prototype kinds and the engineering craft skills, from EngineeringSkills | `skills` and `craft` |
| `research` | The research kinds, from ResearchSkills | `skills` |
| `communication` | The editorial kinds and the writing craft skills, from WritingSkills | `skills` and `craft` |

Homebrew links each source into Ravel's default skill directory,
`$(brew --prefix)/share/ravel/skills/`. Ravel 2.0.0 reads that directory when your settings
name no `sources`, also when no settings file exists. `brew install` and `brew upgrade` are therefore the whole skill setup. Grove's release takes each
pack at the commit that Grove's pack check accepted.

Other formulae of the `linkuistics/taps` tap install more sources in the same way. The
`personal` formula installs the owner's personal craft skills. The `superpowers`,
`quint-llm-kit` and `testanyware` formulae install their skills. Install a formula, and
Ravel delivers its source from the next launch. Uninstall it, and the next launch does not
receive it.

Run `ravel skills resolve` with the Ravel of the Grove invocation. It prints the preamble
that a launch adds, which lists each source and its directories. Empty output means that
delivery is off.

The always-on hooks of `technical-communication` and the `guardrail` hook are not skills,
so Ravel does not deliver them. Register them in each harness, as
[the hook adapters](#usage-hook-adapters) state.

<a id="usage-hook-adapters"></a>
**The hook adapters.** Ravel installs no hook, and Homebrew cannot write the configuration of
a harness. Grove's keg therefore holds a marketplace file for the hooks of each harness, and
one command registers it from the keg. No remote marketplace lists a hook adapter.

| Harness | Command | When |
| --- | --- | --- |
| Claude Code | `claude plugin marketplace add "$(brew --prefix)/opt/grove"`, then `claude plugin install technical-communication-hooks@writing-hooks` | Once |
| Claude Code, `guardrail` | `claude plugin marketplace add "$(brew --prefix)/opt/personal"`, then `claude plugin install guardrail@personal` | Once, after `brew install linkuistics/taps/personal` |
| Codex | `codex plugin marketplace add "$(brew --prefix)/opt/grove"`, then `codex plugin add technical-communication@writing-hooks`. Then run `codex` once and choose "Trust all and continue" at its hook review | After each installation or upgrade of Grove |
| Pi | `ln -s "$(brew --prefix)/share/ravel/skills/communication/craft/technical-communication/harnesses/pi/technical-communication.ts" ~/.pi/agent/extensions/` | Once |

Claude Code runs the plugin through the stable `opt` path, so an upgrade needs no new
registration. Codex stores the path of the versioned keg and copies the plugin. After an
upgrade and its cleanup, its registration names a removed keg, and its copy keeps the
earlier hooks. Codex
runs a hook only after you trust its bytes, so each new copy needs the review again.

A Claude Code installation enables the plugin. To keep it installed and off, run
`claude plugin disable technical-communication-hooks@writing-hooks` next. The caveats of
`brew info grove` print the same commands.

**The settings are optional.** The optional `skills` object of the settings changes the
default:

- A `mandatory` entry names a file that the agent reads before your task. No Grove skill
  must be mandatory, because the mandate names the kind skill.
- A `sources` array replaces the default sources. Ravel then reads only the local
  directories that it names, and no default skill directory.
- An empty `sources` array in this object turns delivery off:
  `{"skills": {"schemaVersion": 1, "sources": []}}`. Ravel refuses a top-level
  `sources` key as
  `settings_invalid`.

```json
{
  "skills": {
    "schemaVersion": 1,
    "sources": [
      { "id": "grove-core", "type": "local", "path": "/opt/homebrew/share/ravel/skills/grove-core", "roots": ["skills"] },
      { "id": "requirements", "type": "local", "path": "/opt/homebrew/share/ravel/skills/requirements", "roots": ["skills"] }
    ],
    "mandatory": []
  }
}
```

That example delivers core and the requirements kinds only. Each source needs its `type`,
an absolute `path` and its `roots`. A source `type` other than `local` refuses as
`settings_invalid`. Your configuration must pass `request.prompt` to the harness, as
Grove's samples do. `request.prompt` holds Ravel's preamble and then your mandate in a
delimited block. `request.originalPrompt` holds the mandate alone.

**Ravel reads local directories only.** It runs no `git` command and makes no network
request for a source. It does not fetch, install or update a source. Ravel captures the
files of each source and leaves out `.git` and `.jj`.

A separate HOME also moves Ravel's skill cache, the run logs of
`grove run` and the HOME-based configuration of your harnesses and VCS. It does not move
the default skill directory, which belongs to the Ravel installation.

If a named source or root is missing, Ravel refuses as `skill_source_missing` before any
configuration code runs. Grove reports Ravel's statement and remedy and stops. The leaf
stays live. Reinstall the formula, restore the directory or change the settings
deliberately, then rerun `grove`.

Each launch captures the current contents of its sources. A running session keeps the
snapshot it received, also when `brew upgrade` changes a source. The next launch receives
the new contents. A launch during an upgrade can miss the sources of the formula that
Homebrew is installing. Rerun it after the upgrade.

<a id="usage-directory-limits"></a>
**Known limits.** Two trials found limits of recovery after a harness loses context. The
[gap register](common-loading-acceptance-record.md#gap-register) holds the evidence.

- On Codex, the development feature `token_budget` lost the whole conversation, launch
  prompt included. The agent did not recover its guidance. A Grove session under that
  feature can therefore lose its skills.
- After the loss of the whole launch prompt, `RAVEL_SKILL_DIRECTORIES` alone did not lead
  to recovery in Claude Code or in Codex. The variable names the directories, but nothing
  in the remaining context names the variable.

Claude Code's system prompt and Codex's developer instructions survive that loss. A later
design can name the variable in those instructions. This release does not.

<a id="usage-standalone"></a>
## Running a standalone task

```sh
grove run --help
grove run release-notes --prompt-file prompt.md \
  --input changes.txt --output release-notes.md --ui auto
grove run --prompt-file prompt.md --input input.txt --output summary.md
```

Route the kind to a noninteractive command in your [launch policy](#usage-launch-policy).
The `release-notes` kind must run the headless helper that the release task stages
([Releasing](RELEASING.md#release-notes)). Grove runs `ravel start-session` in the staged
directory. Ravel selects the command and supervises it.

The invocation has no task identity and no persistent Ravel record. It receives only its own ephemeral ending context.
A refusal launches nothing and publishes nothing. The diagnostics stay in the transcript of
Grove.

This invocation can run from anywhere, including from a release task that a running grove
launched. It creates a private temporary directory and copies the inputs into it by
basename. It passes your prompt, the output instructions and the completion instructions to
the harness that your policy selects.

A run without a kind takes the kind `standalone` outside an active grove. A grove is active
when the closest ancestor of the current directory that holds `.jj/` also holds `.grove/`.
That is the tree that bare `grove` drives from the same directory. Grove finds it from the
filesystem and runs no jj command.

Inside an active grove, a run without a kind takes the kind of the next live leaf. It gains no mandate and no tree authority. An active grove with
no live leaf gives a run without a kind no kind, so Grove refuses before it launches.

The kind `standalone` requires no skill. It lets your policy select a harness, a model and
an effort for standalone work. Your policy must route `standalone` before a run without a
kind can launch outside a grove. Otherwise, Ravel refuses the selection and nothing
launches. An explicit kind keeps its own route everywhere, inside a grove too.

You can supply the prompt as a positional argument instead of `--prompt-file`. One
positional argument is always the kind, so a run without a kind takes its prompt from
`--prompt-file`. Repeat
`--input` or `--output` for multiple files. The basenames of the inputs and
outputs must all be distinct. Grove refuses symlink inputs and existing output destinations.

Grove does not confine the harness, and it asks Ravel for no confinement. The sandbox of the
harness is the only boundary. Your configuration selects that sandbox in the arguments of
the command, as it selects the harness, the model and the effort. The prompt tells the agent
to work only on the staged files, but that instruction is not a boundary. With its sandbox
off, a harness can read and write everything that your account can, the parent project
included.

The ending command of the agent writes beneath the private `control` directory, inside the
system temporary directory. So the harness sandbox must permit writes there. Codex in
`--sandbox workspace-write` writes in `TMPDIR`, and its ending command reaches Ravel.

`grove run` still accepts `--runtime-read FILE` and gives it no effect. Grove prints one
notice on stderr and sends nothing to Ravel for the flag. The harness reads each file that
your account and the harness sandbox permit.

Grove removes the loop control variables, the four repository selectors such as `GIT_DIR`,
and the multiplexer variables such as `TMUX` from the environment of the job. The harness
receives every other variable of your environment, as a lifecycle session does. The socket
of a multiplexer stays reachable at its default path, unless the harness sandbox denies it.

On the [directory route](#usage-directory-route), the agent reads the captured skills at
their absolute paths. Ravel keeps each snapshot read-only by its file modes. On a native
route, the harness loads native guidance from its own roots under HOME, as a lifecycle
session does. The prompt of a standalone run names no skill and makes no guidance required.
Grove therefore does not promise that the agent reports missing guidance. If the agent runs
the force-stop command, Grove publishes nothing.

Every invocation that launches announces its task kind and the location of its transcript
under `~/.local/state/grove/runs/`. It streams the sanitised output through its caller. It
reports completion or failure.

`--ui auto` also opens a view in an active tmux or Zellij session when one is available. If
the pane fails, Grove falls back to inline output. `--ui inline` requests just the
transcript of the caller. `--ui pane` requires a working supported mux and reports an error
otherwise.

The pane shows the transcript. Interaction and approvals belong to the noninteractive
command that your policy selects. The child receives no terminal handle and no mux handle
from its parent. The logs stay available after the pane or the temporary directory closes.

After the harness checks the outputs, it executes the exact canonical
`ravel end-session grove-continue` command in its prompt. The command takes no session ID.
It ends only its enclosing invocation. Ravel reaps the managed group before it returns the
result.

Grove checks its cancellation and for a successful Ravel status before it accepts the result.
It accepts exactly the bytes of `grove-continue` from a held unlinked stdout file. Managed output
cannot contaminate the result.

Grove publishes the outputs through the original held work-directory descriptor. It does not
overwrite a destination. A missing or unsupported result publishes nothing.

The prompt also supplies the exact `ravel end-session grove-force-stop` command. That command
fails this invocation and publishes no outputs, even when every declared output is valid. A
continue result succeeds after the cleanup, even when the managed process later exits with a
nonzero status.

<a id="usage-viewing-tree"></a>
## Viewing a tree

```console
$ grove view
$ grove view /path/to/another/worktree
```

The argument is the directory that contains `.grove`. It defaults to the
current working directory, with **no upward search**. From a subdirectory, the
viewer observes the `.grove` of that subdirectory. The viewer makes the path
absolute once.

Temporary directories without jj, and concurrent viewers, work. Viewing uses no
driver lease or launch policy. The viewer never creates, corrects, renames or
writes tree files. All selection, expansion and scrolling state disappears on
exit.

The viewer opens in the full-width **Tree** view. **Tab** switches to the
full-width **File** view of the selected item, and back. The title and the
footer name the active view and the Tab destination. The root opens
`_BRIEF.md`, a branch opens its named node brief, and a task opens its task
file.

At first, every branch is expanded. The cursor is on the current leaf, centred
in the tree. With no current leaf, the cursor is on the root.

Nine cells come first in every row, before its indentation and handle. In
order, they show the row's depth, the `>` cursor, a lifecycle
glyph and an activity glyph. The depth column is two digits wide. The root is
at depth 0, and a child of the root is at depth 1. A tree deeper than 99 widens
the column for every row. The lifecycle glyphs are `◦` LIVE, `✓` DONE,
`✗` ABANDONED and `∅` EMPTY.

DONE glyphs and item text are green, and ABANDONED glyphs and item text are red.
LIVE and EMPTY use normal text. The kind after each handle is bold. The `>`
cursor marks the selection and changes no colour. The `+` or `-` beside a
branch's name marks folding. So lifecycle, selection and expansion remain
distinct without colour.

The activity glyph `►` marks the witnessed **RUNNING** item. That glyph and the
item text are bold yellow, and the lifecycle glyph keeps its colour. So a task
can show a green `✓` beside `►` until its session ends. The glyph `»` marks the
**NEXT** eligible leaf. It is bold in the normal text colour, and the rest of
the row keeps its own style. Each glyph takes one terminal cell in every locale.

Both views keep **RUNNING** and **NEXT** summary lines above the body, even when
either item is folded or offscreen. The first cell of each summary line holds
the glyph of its row, `►` or `»`, as a legend. Idle shows `RUNNING: none (idle)` and the
ordinary Grove selection as NEXT. That selection is the first live non-finish
leaf in depth-first position order, or the sole live finish leaf when no
ordinary task remains.

For a witnessed running item in the current tree, NEXT applies that rule after
it excludes the permanent key of that item. So finish can be NEXT while the
last ordinary session still runs. Renaming, moving, retiring or decomposing the
running item preserves its marker, and the marker uses its current handle. The
children of a running branch remain eligible. Ancestors do not inherit RUNNING.

This is a forecast, not a promised launch. No eligible leaf means `NEXT: none`.
Viewing never creates a finish sentinel. Long summary slugs shorten before their
permanent keys. The location/view, tree observation, RUNNING, NEXT and footer
lines leave three bordered content rows at the minimum 60 × 10 size.

<!-- tc: depart synonym-rotation because Started names the runtime record that a launch writes -->
A missing, unreadable or changing tree makes NEXT unavailable while the RUNNING
summary continues to report independently observed runtime activity. For
example, verified idle still reads `RUNNING: none (idle)` beside
`NEXT: unavailable — tree unavailable`. An active legacy epoch record without a
supported witness makes activity unavailable. That record alone does not prove
that a session is alive. A released launch witness that passes the observer's
checks establishes idle, even if an active epoch and Started bytes remain after
the session ends.

If the running item disappears, its launch handle remains in the summary with
`item absent`. NEXT still selects from the current tree. Removing the root
shows `tree absent`, and failed or stale tree reads show `tree unavailable`.
Both show no row attachment and no NEXT. Replacing the root shows
`previous tree`. The old mandate then attaches to no new row and excludes no
reused key from NEXT.

Replacement clears old selection, folds and file positions. Edits to the brief
of the same root preserve them. Summary qualifiers and permanent keys survive
shortened slugs at 60 × 10. The exit signal alone does not clear RUNNING, which
remains until the driver reaps the session. Driver death releases the evidence
even if a child survives. An incomplete Started publication shows activity
waiting.

The root and branches count all descendant leaves, including folded ones.
Their status is LIVE if any are live, otherwise DONE if any are done, otherwise
ABANDONED, or EMPTY with no leaves. Separate totals after the handle, such as
`◦1 ✓2 ✗0`, expose mixed terminal branches. Handles come before kinds and
counts.

At narrow widths, deep indentation compresses to an ellipsis. Long slugs
shorten before their `-k<key>` suffix. Trailing kinds and counts use the
remaining space. The depth and both glyphs stay visible even at the supported
minimum of 60 × 10.

| Key | Action |
|---|---|
| Tab | Switch the full-width Tree and File views. The visible view has the label `[active]` |
| Up/Down or k/j | In the tree, select the previous or next visible row. In the file, scroll one line |
| Right or l | In the tree, expand a branch or enter its first child. In the file, scroll right |
| Left or h | In the tree, collapse a branch or select its parent. In the file, scroll left |
| Enter or Space | In the tree, fold or expand the selected root or branch |
| Home/End or gg/G | First or last visible tree row, or top or end of the file, according to the active view |
| PageDown, Ctrl-f or f | Move a page down |
| PageUp, Ctrl-b or b | Move a page up |
| Ctrl-d or d | Move half a page down |
| Ctrl-u or u | Move half a page up |
| zz, zt or zb | In the tree, scroll the cursor row to the middle, the top or the bottom of the pane. The cursor does not move |
| c | Go to the current leaf, reveal it and centre it, from either view. With no current leaf, show a notice and move nothing |
| ? | Show key help, which lists every key and the glyphs. Navigation pauses until you close help |
| Escape | Close help |
| r | Refresh immediately, and keep the selected item and the reading position |
| q or Ctrl-c | Quit from either view or from help |

In the tree, a page key moves the cursor and the view together, as in vim. So
the cursor keeps its place on the screen. At the first or the last page, the
view stops and the cursor moves on alone. In the file, the same keys scroll the
text. File view has no cursor, so `zz`, `zt` and `zb` do nothing there.

After `zz`, `zt` or `zb`, the view holds until the cursor leaves the pane or
follows the current leaf. Near
either end of the tree, the cursor row stops short of its place, so the pane
shows no blank rows. A pane with an even number of rows puts `zz` on the upper
of its two middle rows.

The keys `g` and `z` wait for a second key. Any other key cancels the wait and
then acts as usual. For example, `g` and then `j` selects the next row. While
help or the resize notice shows, no key waits.

The **current leaf** is the RUNNING item while a session runs, otherwise NEXT.
The cursor follows the current leaf only while it rests on it. When the current
leaf changes, a cursor on the old one moves to the new one. The tree reveals
and centres it. A cursor elsewhere stays where you left it. To follow again,
move the cursor onto the current leaf, or press `c`.

The viewer centres the current leaf when it opens, when the cursor follows it,
and when you press `c`. Otherwise the view scrolls only as far as it must to keep
the cursor visible. Near either end of the tree, the current leaf sits
off-centre, so the pane shows no blank rows.

Following works in both views. In the file view, the file changes to the new
current leaf, and each file keeps its reading position. While the viewer shows
WAITING or `NEXT: none`, it keeps the last current leaf that it saw. So the
cursor still follows when a new leaf becomes current. Replacing the tree clears
that memory, and the viewer then behaves as when it opens.

Files render as **formatted Markdown**: headings, emphasis, nested lists,
quotes, rules, inline code, fenced or indented code blocks and aligned tables.
Prose wraps to the full view width. Code keeps its indentation, and tables keep
their columns. Left and Right scroll those wide blocks without shifting prose.
Links show labels and destinations, images show alt text, and HTML is inert
text. Nothing opens a link, fetches an image, runs code or executes terminal
control characters.

The viewer provides no syntax highlighting. The tree and the selected bytes
refresh every 500 ms, including same-size edits. `r` refreshes immediately.
Captured names and file bytes remain readable after the viewer releases the
shared tree lock. So reading a file does not hold up tree mutations.

Resize preserves the reading location through prose reflow, and it clamps near
the end of a file. Returning to a previously selected file restores its reading
position, including horizontal scroll. These positions live only in memory.

Switching preserves tree selection, expansion and viewport, and the reading
position of each file. Hidden views keep their saved dimensions until they show
again. Returning to Tree adjusts its viewport only as needed to keep the
selection visible. If the cursor followed the current leaf or you pressed `c`
in the file view, the tree centres the cursor instead.

Switching does not force a reload or restart the refresh deadline. Automatic
observation continues in both views, in help and during the resize notice. The
footer points to key help.

Selection and expansion follow permanent keys across renumbering, renaming,
moves and retirement. Decomposing a selected task opens its new branch brief.
A moved selection reveals its new ancestors. If an item disappears, the viewer
selects its nearest surviving old ancestor and shows a notice. Replacing or
removing `.grove` clears saved item state, even if a new tree reuses its keys.
Replacing only `_BRIEF.md` is an ordinary content edit.

Duplicate permanent keys anywhere in the tree, including terminal leaves and
branches, show an error. Multiple live `finish` leaves also show an error. The
driver and `grove-llm pick` refuse the same ambiguities. Follow the
[selection correction guidance](#reading-the-tree). Viewing never allocates a
finish leaf.

Reading positions follow unchanged source lines through insertions and
deletions. This includes a return to a file that changed while you read another
item. Repeated lines use surrounding unchanged text, then proximity and source
order, to choose consistently. A removed line falls back to the nearest
surviving old line (the following line wins a tie). If no old line survives, the
position clamps. Saved reading positions survive file errors until readable
content returns.

A missing tree shows its observed path and a Missing message. A malformed or
unreadable reload shows an error. A retained previous tree is explicitly STALE.
File view shows a failure of the selected file. Correct the external problem.
The viewer retries automatically and never corrects it.

An empty document has an empty File view. Resize keeps the selected item. Below
60 columns or 10 rows, a resize message replaces the view. Navigation pauses,
and the viewer keeps its state until the view fits again. Quit and refresh
still work, including while help is open. Refresh keeps the selected item while
the views are hidden.

Startup, selection and reload use a quiet nonblocking reader. While a writer
holds the tree, the viewer shows WAITING and keeps what it showed before.
Navigation and quit remain responsive. The viewer retries the pending read
every 500 ms until contention ends. It observes other external changes and
corrections on the same deadline, with at most one pending observation.

Tree capture releases its shared guard before a separate, nonblocking runtime
read. Runtime failure does not prevent browsing. Epoch contention or changing
activity shows WAITING. Unsupported, missing or malformed evidence beside a
lease shows activity unavailable. Both suppress the current pair and clear row
activity until observation recovers. Failed tree capture also withholds NEXT
and clears old row activity.

Tree diagnostics remain separate from activity freshness, so consistent tree
updates still appear while activity changes. Legacy active drivers have no
supported activity witness and therefore show activity unavailable.
Current-tree RUNNING and exclusion-aware NEXT require the verified same-tree
relation of the observer. Numeric identity or leftover bytes alone cannot
attach a mandate to a row. All advisory guards release before rendering or
waiting for input.

A driver handoff that overlaps a runtime read can briefly print
`waiting for exclusive session epoch lock` with its operation name. Ordinary
reads finish promptly. If an observer stops while it holds that runtime guard,
the driver fails the handoff after 30 seconds. A pause after tree capture, or
while the viewer shows a captured result, holds no epoch guard.

To recover from a failed handoff, resume or stop the suspended holder, so that
its guard releases. Then restart the driver. Do not remove the control files to
bypass a waiting reader.

Run the viewer directly with interactive stdin and stdout. The viewer refuses a
pipe on either before terminal setup. Quit, Ctrl-c, SIGINT, SIGTERM and SIGHUP
restore raw mode, the alternate screen and the cursor. Signal handlers only
request an exit, and cleanup runs on the viewer thread.

Partial setup failures and input or draw errors restore the terminal before the
viewer prints an error. Unwinding panics also restore it before their panic
diagnostic. A disconnected terminal causes the viewer to exit. Cleanup output
cannot reach a closed endpoint.

<!-- tc: pending because the conversion has not reached this part of the document -->

<a id="usage-running-grove"></a>
## Running Grove: start, resume, and finish

Run Grove from anywhere inside the working tree:

```console
$ grove
grove: launching requirements through Ravel — plan-k1
ravel: starting provider anthropic, model claude-opus-5-5, effort max for kind "requirements"
```

The first line is Grove's and names the kind and the leaf's stable handle. The
second is Ravel's: the labels your policy gave the command it
selected. Ravel keeps no run record.

Bare `grove` is the lifecycle command, with no launch-policy flags.
`grove view [WORKTREE]` opens the read-only browser described below.
`grove --help` and `grove --version` stop before touching a repository:

```console
$ grove --help
Grove: hierarchical workstream tool for AI agents

Usage: grove [COMMAND]

Commands:
  run   Run one task kind in a private temporary directory, without a grove
  view  Browse a .grove task tree read-only with automatic refresh

Options:
  -h, --help     Print help
  -V, --version  Print version

$ grove --version
grove 21.13.0
```

Bare `grove` inspects the filesystem and does the appropriate next thing:

| What it finds | What it does |
|---|---|
| No `.grove/` | Creates the root brief and a first `requirements` leaf, then launches it. |
| Live leaves | Launches the first one in tree order. |
| No live leaves | Materializes a `finish` leaf and launches the teardown session. |

It then keeps going: when a session signals that its task is complete, Grove
relaunches with fresh context for the next leaf. Any other ending — you exit the
session, press Ctrl-C, or the process dies — stops the loop, and Grove says which
ending it was:

```console
grove: launching impl through Ravel — api-k7
ravel: starting provider anthropic, model claude-opus-5-5, effort high for kind "impl"
grove: session ended without a supported Grove result — status exit status: 0, elapsed 0.508s; loop stopped.
```

A session that recorded teardown in its launch directory prints
`grove: grove finished — loop complete.` instead, unless driver interruption or
a successful explicit force-stop takes precedence.

For bare `grove`, **the working directory is the only thing
that selects a workstream**. There is no tree to name and no confirmation step:
Grove scaffolds and commits against whichever working tree encloses the
directory you ran it from. That is what makes the command short, and it is worth
knowing before you run it in a repository that holds several Jujutsu workspaces —
running it in the wrong one starts a grove there, not in the one you meant.
`jj op restore` recovers it if that happens; see
[Undoing a mistake](#undoing-a-mistake) below.

To resume, run `grove` again. Grove has no progress database; it re-derives its
position from the task tree every iteration, which is what makes restart and
continuation the same thing.

None of those tree mutations consults your policy. Grove scaffolds a grove and
materializes a `finish` leaf with no policy installed, and the policy is
evaluated when the leaf launches
([launch policy](#usage-launch-policy)). The one thing Grove checks first is
that compatible Ravel is available on absolute PATH. Without it Grove stops before
touching the tree:

```console
$ grove
Error: Ravel is missing from absolute PATH directories. Install it with `brew install linkuistics/taps/ravel` and add its bin directory to PATH.
```

<!-- tc: on -->

The first leaf of a fresh grove needs the `grove-requirements` skill. That skill ships in
the RequirementsSkills pack, not in Grove's `grove` plugin. Grove's formula installs that
pack, and Ravel delivers it on the [directory route](#usage-directory-route).

<!-- tc: pending because the conversion has not reached this part of the document -->

Grove makes one commit of its own — the teardown commit at the end. It touches
only `.grove/`, leaving unrelated working-copy changes in the successor commit.
Repository failures surface normally, and `jj op restore` undoes the commit like
any other jj operation.

### If the tree is not jj-enabled

Grove refuses before creating anything and names both remedies:

```console
$ grove
Error: not a Jujutsu working tree
  looked for a `.jj` directory at and above: /home/you/app

Make the tree jj-enabled and rerun:
      jj git init --colocate     # an existing Git repository, history kept
      jj git init                # no repository here yet

Nothing was created or changed.
```

`jj git init --colocate` in an existing Git repository keeps every commit and
leaves `git` itself working; `jj git init` is for a directory with no repository
at all. Run one and rerun `grove`. Jujutsu's own binary must be on `PATH` —
Grove asks jj for facts it will not guess, and says so if it cannot run it.

<a id="usage-refused-launch"></a>
### If a launch refuses

Your policy is evaluated when a leaf launches, and nowhere earlier
([launch policy](#usage-launch-policy)). When it cannot select a command for
the kind, Ravel refuses and launches nothing. Its diagnostic
appears on the terminal the session would have had, with the remedy. Grove
then reports the exit status, stops the loop and leaves the leaf live. That
status is Ravel's: Grove itself exits `0`, as it does for any
session that ends without signalling ([stopping the loop](#stopping-the-loop)).
Here the tree holds a leaf of a kind, `spike`, that the policy does not route:

```console
$ grove
grove: launching spike through Ravel — api-k1
ravel: refused (config_refused, stage selection): the configuration script /home/you/.config/ravel/config.rhai refused the selection: ROUTES names no route for kind "spike"
  input: --kind spike
  source: /home/you/.config/ravel/config.rhai
  config code: incomplete_mapping
  remedy: add a route for this kind to ROUTES in your policy
grove: session ended without a supported Grove result — status exit status: 3, elapsed 0.510s; loop stopped.
       session kind `spike` for `api-k1` failed; if Ravel refused the launch, its diagnostic and remedy are above and the leaf is still live. Either way, rerun `grove` to continue.
```

Read the diagnostic's policy path and remedy. Edit that personal policy, here
adding `spike` to its `ROUTES` table, then rerun `grove`. Grove selects the same
live leaf and Ravel evaluates the repaired policy with its actual task and
prompt. If selection still refuses, follow the new diagnostic and rerun after
repairing it. A successful selection launches the command:

```console
$ grove
grove: launching spike through Ravel — api-k1
ravel: starting provider anthropic, model claude-opus-5-5, effort high for kind "spike"
```

The same recovery serves every refusal. Three an owner meets:

- **No policy.** The refusal is `config_missing`, and its remedy is
  writing the named policy entry, or explicitly reading and copying the
  [Grove policy assets](../assets/ravel-policy/README.md) and importing them
  from that entry. A fresh grove is scaffolded first, so its
  `requirements` leaf is waiting when you rerun.
- **A choice file that names something the policy does not offer**, or violates
  that policy's required number of arrangements. Correct `.ravel-choice` using
  the diagnostic's offered names and the owner's policy requirements.
- **A review whose task file names no creator**, under a policy that imports
  the Grove review example. A producer finished without recorded execution
  evidence leaves no caller provenance. Add your explicit
  `**Creator:** declared <provider>` beneath `**Reviews:**` in the review task,
  following the [caller provenance contract](grove-provider-evidence.md), and
  rerun `grove`.

<!-- tc: on -->

### Stopping the loop

**Ctrl-C belongs to the session, not to the loop.** While a session runs, it owns the
terminal in its own right. An interrupt that you type reaches the session. The driver stays
alive to decide whether to relaunch or stop. To end the loop from outside, send `kill` to
the `grove` process:

```console
# the shell running the loop
$ grove
grove: launching impl through Ravel — api-k7
ravel: starting provider anthropic, model claude-opus-5-5, effort high for kind "impl"
grove: interrupted by signal 15 — stopping the loop.
$ echo $?
143
```

```console
# a second shell
$ kill -TERM "$(pgrep -x grove)"
$ echo $?
0
```

**Read the status where Grove exits, not where you signal it.** `$?` after the `kill` is the
status of the *signal delivery*. It is `0` whenever the signal was sent. Only the wait status
of the `grove` process itself carries `128 + N`. A wrapper script that backgrounds Grove
reads that status with `wait "$grove_pid"`.

Grove forwards the signal to the `ravel` process. Ravel cancels and reaps the managed
group. Grove waits for Ravel and restores your terminal. Then Grove **dies of the same
signal**. A wrapper script, a `timeout` or a systemd unit reads `128 + N`, so it can tell an
interrupted grove from a finished one.

A grove that ran to a clean finish exits `0`. A grove that stopped because a session ended
without a signal also exits `0`.

<!-- tc: pending because the conversion has not reached this part of the document -->

<a id="undoing-a-mistake"></a>
### Undoing a mistake

Grove writes through Jujutsu and hand-builds no transaction of its own, so
jj's operation log is the undo:

```console
$ jj op log --limit 3
$ jj undo                    # reverse the most recent operation
$ jj op restore <operation>  # go back to a named point
```

That covers the two mistakes worth naming: a grove started in the workspace you
did not mean, and a teardown commit you want back. `jj undo` reverses the last
operation; `jj op restore` returns the whole repository to a chosen one. Grove
runs no recovery of its own and never rewrites history on your behalf.

<a id="usage-task-tree"></a>
## The task tree and its filename grammar

A small workstream might look like this:

```text
.grove/
├── _BRIEF.md
├── 01-DONE-requirements--plan-k1.md
├── 02-DONE-design--auth-k2.md
├── 03-review-design--auth-k3.md
└── 04-impl--ship-k4.md
```

A leaf is one agent-sized task. A directory is a node holding smaller tasks,
named `NN-k<key>/`, with exactly one node file `_<slug>.md`. That file names
the work in its filename and carries the brief in its body. The root requires
`_BRIEF.md`. Titles never come from file contents or directory names.
A leaf filename carries its routing and identity:

```text
NN-[DONE-|ABANDONED-]<session-kind>--<slug>-k<key>.md
```

- `NN` is the mutable position among siblings.
- `DONE` and `ABANDONED` are the two terminal outcomes, kept in place until the
  grove finishes.
- `<session-kind>` is any well-formed token — lowercase ASCII letters, digits and
  single dashes, no `--` — and is what your launch policy selects a command
  for and what names the skill a session loads. Grove holds no list of
  kinds; the ones that exist are the `grove-<kind>` skills you have installed.
  The `--` between the kind and the slug is what makes the name unambiguous.
- `<slug>` is the human-readable name.
- `k<key>` is the permanent identity. `<slug>-k<key>` is the **stable handle**,
  the way a work item is named in commit messages. A node combines the slug
  from its node file with the directory key. Handles survive renumbering; a
  title edit changes the handle, while the permanent key still resolves.

There is no witness file and no format stamp: the filenames *are* the format. A
tree whose names this grammar does not spell is refused by name, with the
offending path and the shape it should have had — Grove does not migrate an
older layout.

Every node file is a regular file. `_BRIEF.md` belongs only at the root;
`_<slug>.md` belongs only in a positioned node, and `BRIEF` is reserved.
A missing node file, two competing `_` files, or a malformed digit- or
underscore-prefixed entry refuses reads and mutations, naming the offending
level or files and the canonical form. Restore the intended file or move the
unintended one outside the tree before retrying; reads never repair the tree.
For a missing node file, first check for an interrupted decomposition: an empty
node directory and a sibling leaf with the same position and key are two halves
of one operation. Remove the empty directory to keep the leaf, or move the leaf
into it as `_<slug>.md`; do not allocate a new key or invent a second brief.

Grove picks the first live leaf in depth-first pre-order. There is no hidden
scheduler and no dependency inference from prose: ordering in a grove is
contiguity, at every level. The one exception is the driver-owned `finish` leaf,
which is skipped while any other work is live.

**Reading the tree by eye.** Because the state is entirely in the names, you can
answer "what runs next?" without running anything — the first leaf filename in
depth-first order with no outcome infix, excluding node files:

```console
$ find .grove -name '*.md' | sort
.grove/01-DONE-requirements--plan-k1.md
.grove/02-DONE-design--auth-k2.md
.grove/03-review-design--auth-k3.md
.grove/04-k4/01-impl--api-k7.md
.grove/04-k4/_ship.md
.grove/_BRIEF.md
```

`03-review-design--auth-k3.md` is next: it is the first entry carrying neither
`DONE` nor `ABANDONED`. `grove-llm pick` computes the same answer, and
[the verbs section](#usage-tree-verbs) shows it; the point of the grammar is that
you do not need it.

Review chains and research pairs are flat siblings named off a shared stem — the
`auth` producer and its `review-design` step above share one slug and differ only
by kind and key — so a listing shows the shape without any nesting. The kind
states each step's role, so the slug does not restate it. Nothing groups them: the
stem is a reading convention, not grammar. See
[Architecture: task kinds and composition](ARCHITECTURE.md#task-kind-taxonomy).

<a id="usage-session-lifecycle"></a>
## What happens in a session

Grove launches the command your policy selects for the selected leaf's kind and
hands it that leaf's stable handle as an explicit mandate. The session:

1. Resolves the mandated handle and reads the glossary, ancestor briefs, cited
   decision records, and the task file.
2. Applies the discipline named by the leaf's session kind.
3. Does and verifies the work.
4. Marks the leaf `DONE`, closes any completed parent nodes, and commits all of
   that as one focused commit naming the stable handle.
5. Publishes `grove-continue`; Ravel ends and reaps the managed group,
   and Grove relaunches for the next leaf.

Watching one leaf through, from the outside, is a launch line for it and a
launch line for the next, each followed by Ravel's own:

```console
grove: launching impl through Ravel — api-k7
ravel: starting provider anthropic, model claude-opus-5-5, effort high for kind "impl"
grove: launching review-impl through Ravel — api-k8
ravel: starting provider openai, model gpt-6.1-sol, effort high for kind "review-impl"
```

The second `grove:` line is the whole of step 5 as you see it: the session ran
the exact `ravel end-session grove-continue` command in its launch prompt, which published its opaque result; Ravel ended and reaped
that managed group and returned the exact `grove-continue` bytes, and Grove launched the
next leaf with fresh context. Between the two lines the session made
its own commit, so `jj log` shows `api-k7: …` before the relaunch.

The session does not pick its own leaf. If a new leaf is inserted ahead of the
running session's mandate, it becomes the next iteration's work rather than
preempting the session already launched.

A task that proves too large is decomposed in place into a node with its own
brief. Work that should no longer be done can be marked `ABANDONED`, but pruning
requires explicit human confirmation — Grove guides that decision and never makes
it autonomously. Both are verbs, and
[the verbs section](#usage-tree-verbs) works them.

The runtime methodology's spine is the **`grove` plugin**'s
[`skills/looper/plugins/looper/skills/grove/SKILL.md`](../../skills/looper/plugins/looper/skills/grove/SKILL.md).
That plugin and the five domain packs ship one `grove-<kind>` skill per session
kind. A launch prompt names the one skill this session's kind needs. On the
directory route, the session reads it from a source that Ravel lists. On a
native route, it loads it through its harness's own skill-loading affordance. **A kind exists iff a skill of that name
exists** — adding one is authoring a skill and routing the kind in your policy,
never editing or rebuilding a binary.

<a id="usage-skill-delivery"></a>
**Homebrew installs the skills, and Ravel delivers them.** Grove names the skill, and the
`grove` binary installs none
([decision](adr/homebrew-installs-skills-and-ravel-delivers-them.md)). Grove's formula
installs core and the five domain packs. Ravel 2.0 delivers them to every harness that your
policy can select, as [the directory route](#usage-directory-route) states.
`brew install` and `brew upgrade` are the whole skill setup.

On a native route, each harness reads a native installation that already exists. Grove's
guidance sets up none, and Grove ships no installer.

Grove checks no skill before launch. A session that cannot find its named skill reports
that. Repair the route that you chose and rerun. A change to a pack reaches you through a Grove release, as
[Releasing](RELEASING.md#a-pack-change) states. Independently authored session-kind skills
remain their author's responsibility.

<a id="usage-earlier-codex-installations"></a>
**Codex skills installed by earlier Grove releases.** Grove 21.11 to 22.8
installed Codex skills automatically at bare startup. Links in `~/.agents/skills`
and in the Codex skill directory pointed through `~/.agents/.grove/current` into
snapshots under `~/.agents/.grove/snapshots`. Later releases never adopt,
repair, repoint or remove those entries, and an upgrade leaves them too. The
links keep working while their snapshots remain, but they no longer follow Grove
upgrades.

You can keep them. To remove the links,
follow the [optional cleanup procedure](#usage-codex-cleanup). Its path or name
alone does not show that Grove wrote an entry.

<a id="usage-codex-cleanup"></a>
### Optional cleanup of earlier Codex installations

You can keep the old entries indefinitely. A harness can see an old copy of a
skill beside a new one, and the old links cause that. This procedure removes
only the links in `~/.agents/skills` that you can show the old provisioner
wrote and that nothing still needs. Grove supplies no command for it, and no
Grove release runs it.

The procedure keeps the Grove root `~/.agents/.grove`, with `current`, every
snapshot and `install.lock`. No search can show that nothing needs an entry
there. A link or a setting that you made can lead through it, also from a
location that you do not search. The Grove root is small. In one installation
of Grove 22.8, 15 snapshots used 13 MB. This procedure gives no evidence for
the removal of any entry in it.

Each startup of Grove 21.11 to 22.8 wrote this layout when `CODEX_HOME` had a value
or `~/.codex` existed. The Codex skill directory is `$CODEX_HOME/skills`, and
the default of `CODEX_HOME` is `~/.codex`. If `CODEX_HOME` was a relative path,
Grove resolved it against the directory in which Grove started. Repeat the
inventory in each such directory.

Grove resolved a relative `HOME` in the same way. Each `HOME` under which Grove
ran, such as that of a service or of `sudo`, can hold its own layout. Repeat
this procedure for each.

| Entry | What the provisioner wrote |
|---|---|
| `~/.agents/.grove/install.lock` | An empty lock file. |
| `~/.agents/.grove/snapshots/bundle-XXXXXX` | A copy of every regular file in the `plugins` tree of that Grove build. A refresh added a snapshot and kept the earlier ones. |
| `~/.agents/.grove/current` | A link to one snapshot, by absolute path. |
| `~/.agents/skills/NAME` | A link to `~/.agents/.grove/current/plugins/PLUGIN/skills/NAME`, by absolute path. The provisioner replaced an earlier entry at NAME only when it was a link to a path below `current/plugins` or `snapshots`. It also replaced a link to a skill of a Grove plugin. For each other entry, startup stopped with an error. Thus you or the removed manual installer can have made the original link. |
| Codex skill directory, `NAME` | A link of the same form, only where a link already was. The provisioner replaced only a link that pointed below `current/plugins` or `snapshots`, or to a skill of a Grove plugin. It made no new links there. Thus you, the removed manual installer or another tool made each original link. |
| A `link-XXXXXX` directory | A directory with one link named `link`. A startup that was killed before it published that link left it. It can be in each skill directory and in the Grove root. |

A skill of a Grove plugin is a path of the form `.../plugins/PLUGIN/skills/SKILL`
for a plugin of the Grove repository. The provisioner also removed links of
these forms at the names that it did not ship.

The provisioner kept no record of what it wrote. Thus the layout alone is not
evidence of ownership. The removed manual installer, another tool or you can
have made an entry of the same form.

#### 1. Stop every writer and reader

1. Stop every Grove driver and every session that it started. Include
   `grove run` tasks and sessions in detached terminals.
2. Stop every Codex session and every other harness that reads these skill
   directories.
3. Make sure that no Grove 22.8 or earlier executable can start again. Include
   Homebrew kegs, builds in old checkouts and copies elsewhere on `PATH`. Each
   startup of one writes the layout again.
4. List the remaining processes with `pgrep -fl 'grove|codex|ravel|claude|gemini'`.
   On Linux, use `pgrep -af` with the same pattern.
5. Add the name of each other harness that you use to the pattern.
6. Stop each listed process that can read a skill.

A list of open files cannot find every reader. `lsof +D ~/.agents/skills` shows
only the files that are open now. A session that read a skill can open the
resources of that skill later.

#### 2. Make an inventory

These commands only read. Run `sh` first, and run them in that shell. In zsh, a
pattern that matches nothing stops the whole loop. The commands need `realpath`,
which macOS 13 and later and Linux supply. If `~/.agents` does not exist, there
is nothing to remove. If `command -v realpath` prints nothing,
install GNU coreutils and put its `realpath` on `PATH` before you continue.

```sh
codex_skills="${CODEX_HOME:-$HOME/.codex}/skills"
for dir in ~/.agents/skills "$codex_skills"; do
  if [ -d "$dir" ]; then realpath "$dir"; else echo "$dir: no directory"; fi
done
for dir in ~/.agents/skills "$codex_skills"; do
  for entry in "$dir"/* "$dir"/.[!.]* "$dir"/..?*; do
    [ -L "$entry" ] || [ -e "$entry" ] || continue
    if [ -L "$entry" ]; then
      printf '%s -> %s\n' "$entry" "$(readlink "$entry")"
    else
      printf '%s (not a link)\n' "$entry"
    fi
  done
done
```

<!-- tc: depart synonym-rotation because launch policy is the name of the owner's policy file -->
If the two `realpath` lines are equal, the two skill directories are one
directory. Inspect and change that directory once. Repeat the inventory for each
other value of `CODEX_HOME` that you use. Look for such values in your shell
profile, your launch policy and the environments of your services. For each
`link-XXXXXX` directory, run `ls -la` on it and `readlink` on its `link`.

If the Codex skill directory does not exist, the loop says so. Then the
provisioner wrote no links there.

Then find the retained links and texts. A retained link or text is outside the
skill directories and leads through an entry of a skill directory. A reader
that follows it fails when that entry goes.

The search below visits each link in your home directory, in `~/.agents`, with
the Grove root, and in the Codex home. It also enters other file systems. It
follows the text of each link one component at a time, as the system does. It
also follows each link that it meets on the way, also outside these locations.
Thus it finds a link that reaches a skill through another link or through `..`.

Run the two blocks below in one shell, in order.

```sh
codex_skills="${CODEX_HOME:-$HOME/.codex}/skills"
agents="$(realpath ~/.agents)"
codex_home="$(realpath "${CODEX_HOME:-$HOME/.codex}" 2>/dev/null)"
codex_real="$(realpath "$codex_skills" 2>/dev/null)"
skills_real="$(realpath ~/.agents/skills 2>/dev/null)"
set -- "$(realpath ~)" "$agents"
[ -z "$codex_home" ] || set -- "$@" "$codex_home"
roots="$(printf '%s\n' "$@")"
find "$@" -type l -exec sh -c '
  a="$1" b="$2" roots="$3"
  shift 3
  for link do
    rest="$(readlink "$link"; echo .)"
    rest="${rest%?}"
    rest="${rest%?}"
    case "$rest" in /*) cur="" ;; *) cur="${link%/*}" ;; esac
    n=0
    stop() { [ ! -e "$link" ] || printf "%s unknown at %s\n" "$link" "$1"; }
    while [ -n "$rest" ]; do
      c="${rest%%/*}"
      case "$rest" in */*) rest="${rest#*/}" ;; *) rest="" ;; esac
      [ -n "$c" ] && [ "$c" != . ] || continue
      [ -d "${cur:-/}" ] || { stop "${cur:-/}"; continue 2; }
      [ -x "${cur:-/}" ] || { printf "%s unknown at %s\n" "$link" "${cur:-/}"; continue 2; }
      [ "$c" != .. ] || { cur="${cur%/*}"; continue; }
      for d in "$a" "$b"; do
        [ -n "$d" ] && [ "${cur:-/}" -ef "$d" ] && printf "%s uses %s\n" "$link" "$cur/$c"
      done
      if [ -L "$cur/$c" ]; then
        n=$((n + 1))
        [ "$n" -le 40 ] || { stop "$cur/$c"; continue 2; }
        t="$(readlink "$cur/$c"; echo .)"
        t="${t%?}"
        t="${t%?}"
        case "$t" in /*) cur="" ;; esac
        rest="$t${rest:+/$rest}"
      elif [ -e "$cur/$c" ]; then
        cur="$cur/$c"
      else
        stop "$cur/$c"
        continue 2
      fi
    done
    [ -d "${cur:-/}" ] || continue
    r="${cur:-/}"
    for d in "$a" "$b"; do
      p="${d:+$d/}"
      while [ -n "$p" ]; do
        p="${p%/*}"
        [ "$r" -ef "${p:-/}" ] && { printf "%s reaches %s\n" "$link" "$r"; break; }
      done
    done
    q="$r/"
    out=yes
    while [ -n "$out" ] && [ -n "$q" ]; do
      q="${q%/*}"
      while IFS= read -r p; do
        [ "${q:-/}" -ef "$p" ] && out=
      done <<ROOTS
$roots
ROOTS
    done
    [ -z "$out" ] || printf "%s leads out to %s\n" "$link" "$r"
  done
' sh "$skills_real" "$codex_real" "$roots" {} + | sort -u
```

Each line names a link and tells why the search shows it:

| Line | Meaning |
|---|---|
| `LINK uses ENTRY` | The path of LINK goes through ENTRY, an entry of a skill directory. The link needs ENTRY. |
| `LINK unknown at DIR` | The search cannot enter DIR, for example a directory that you cannot read. What the link needs is unknown. |
| `LINK reaches R` | LINK is an alias: R is a skill directory or a directory that contains one, such as your home directory. A reader can reach each entry of that skill directory through LINK. |
| `LINK leads out to R` | LINK leads to a directory outside the searched locations. The search does not visit the links in R. |

The search compares directories by device and inode, not by name. Thus it finds
a path in another case on a file system that ignores case. It also finds a path
through a firmlink or a bind mount. ENTRY and R keep the spelling of the link
text.

For each line that ends with `leads out to R`, search R too. After the line that
starts with `[ -z "$codex_home" ]`, add the line `set -- "$@" R`, with the path
R in quotes. Then run the block again. Repeat until the R of each such line is
in a location that you search. If you cannot search an R, keep every entry.

Some links fail for every reader now. The search shows no line for such a link
unless it goes through a skill directory before it fails. Such a link goes to a missing
path or through a file, or it is a loop. A removal cannot break it further for
a reader that sees the same paths.

A container, a virtual machine or another host can mount a skill directory or a
directory that contains one. A reader there sees other paths. That mount is an
alias, and its readers use the entries of that skill directory.

A volume that is not mounted makes its paths missing. Thus mount each volume
that can hold links or settings before you search. The search can take a long
time, and longer on a network file system.

Then find the texts that name such a path:

```sh
set -- -e .agents -e .codex -e CODEX_HOME
for p in "$agents" "$codex_home" "$codex_real"; do [ -z "$p" ] || set -- "$@" -e "$p"; done
find -L ~/.config "$agents" ${codex_home:+"$codex_home"} -path "$agents/.grove" -prune \
  -o -type f -exec grep -liF "$@" {} +
```

This search follows links, also links below its start directories. It shows each
file that names `.agents`, `.codex`, `CODEX_HOME` or one of the real paths, in
any mix of upper and lower case. A
settings file, a script or a skill that names a skill directory or a path below
it is a retained text. A file below a link of the inventory is a file of that
skill. It is a retained text only while that link stays.

A transcript or a log is a retained text while a tool can resume or replay
it. Codex keeps resumable transcripts below the Codex home. If you will not
resume a session, its transcript is not a reader.

For each line of the link search that ends with `reaches R`, add the path of its
link to the patterns with `-e`. For a link in your home directory, add the part
of its path after the home directory instead. For example, add `-e /myskills`
for `~/myskills`. That pattern also finds `$HOME/myskills`. Then run the search
for texts again. This finds a text that reaches an entry through such a link,
such as a setting of `HOME` to an alias.

Extend both searches to each other location that can hold links or settings.
Examples are a Codex home outside your home directory and project skill
directories. Give each search the real path of each such location. Add your
shell profiles to the search for texts. Also add each directory that holds your
harness settings, launch policies or scripts.

Both searches report each directory and each file that they cannot read. A link
or a text there is unknown. On macOS, a terminal without full disk access cannot
read some directories in `~/Library`. Make each such location readable and
search again. If a location stays unreadable, you cannot show that nothing needs
an entry, so keep the entries. A location that does not exist holds nothing.

The search for texts also enters the target of each link that it finds. A link
to a large tree, such as `/`, makes it search that tree too.

#### 3. Classify each entry

Give each entry of `~/.agents/skills` one of three classes. An owned and
unneeded entry is removable. An owned entry that something still needs stays.
An entry that is foreign or uncertain stays.

A link has the provisioner form when `readlink` shows exactly
`$HOME/.agents/.grove/current/plugins/PLUGIN/skills/NAME`, with your actual home
directory. NAME is the name of the link itself. The `link` in a `link-XXXXXX`
directory also has the provisioner form when NAME is any skill name.

A line of the link search keeps entries by these rules:

1. A line that ends with `uses ENTRY` keeps ENTRY. When ENTRY is a
   `link-XXXXXX` directory, it keeps that directory.
2. A line that ends with `unknown at DIR` keeps every entry. Make DIR readable
   and run the search again.
3. A line that ends with `leads out to R` keeps every entry until you search R.
4. A line that ends with `reaches R` keeps no entry by itself. Its readers can
   need entries. The last condition below covers them.

A link is removable only when all these conditions are true:

- Your own setup records, such as dotfiles and bootstrap scripts, show that
  neither you nor another tool made a link at this path. The table above shows
  why: the provisioner replaced links that you made.
- The link has the provisioner form.
- No line of the link search keeps the link.
- No retained text that the search for texts shows names the link or a path
  below it.
- You need that skill neither in that directory nor through an alias. If you do
  not know whether a reader uses an alias, you cannot show this.

A `link-XXXXXX` directory in `~/.agents/skills` is removable only when all these
conditions are true:

- `ls -A` shows only `link` in it.
- Its `link` has the provisioner form.
- The conditions for a link above are true for the directory and for its `link`.
  Some harnesses also search the directories inside a skill directory. Such a
  harness can load the skill of a staged `link`.

Keep each link in a separate Codex skill directory.
You cannot show that the provisioner made such a link. In a Codex skill
directory, the provisioner replaced only links that already existed. A directory
that was the agents skill directory under an earlier `HOME` looks the same.

If you need a skill, keep its link.

Grove's manual installer, removed in the release after 22.8, wrote only
`~/.codex/skills`, `~/.gemini/skills`, `~/.pi/agent/skills` and
`~/.pi/agent/extensions`. It ignored `CODEX_HOME`. A link in one of those
directories to a checkout of Grove can therefore be its.

These entries are always foreign or uncertain. Keep them:

- A real directory or file in a skill directory, except a `link-XXXXXX`
  directory. An example is Codex's own `.system`. Some earlier development
  builds of Grove also wrote real directories, and their provenance is
  uncertain.
- A link to a checkout or to another location outside the Grove root.
- A link directly to a snapshot. The provisioner did not write such links in a
  skill directory.
- A link with a different text form, also when its target is missing.
- Each entry of the Grove root.

#### 4. Move the removable entries

Move each removable entry into a new holding directory outside every skill
directory.

```sh
hold="$(mktemp -d "$HOME/grove-codex-cleanup.XXXXXX")" && echo "$hold"
mv ~/.agents/skills/NAME "${hold:?}/"
mv ~/.agents/skills/link-XXXXXX "${hold:?}/"
```

`mktemp` makes a new directory with a unique name, so no move can replace an
entry that was already there. If `mktemp` prints an error, stop. If `hold` is
empty, `${hold:?}` stops each command before it runs. Write down the
path that `echo` prints. In a new shell, set `hold` to that path before steps 5
and 6.

Name a link without a slash at its end. With the slash, `mv` and `rm -r`
operate on the target directory and not on the link.

#### 5. Check the result

1. Start a new session of each harness that reads these skill directories.
2. Make sure that each session loads each skill that you need.
3. If a skill is missing, move every held entry back with
   `mv "${hold:?}"/* ~/.agents/skills/`.

#### 6. Remove the holding directory

When the new sessions work, remove the holding directory with `rm -r "${hold:?}"`.
It holds only the links and `link-XXXXXX` directories that you moved. `rm -r`
removes a link and does not follow it, so the Grove root stays unchanged.

<a id="usage-tree-verbs"></a>
## The `grove-llm` verbs over the tree

`grove-llm` is the agent-facing tree interface a session drives during those
steps. Its own help text says the verbs "are [not] meant for direct human use",
and that is a statement about who *drives* them, not about who has to understand
them: reading a task tree means reading the result of these verbs, four of them
are diagnostics you may want by hand, and one is gated on your confirmation and
happens nowhere else.

What follows is what each verb does to the tree, what it prints, and whether it
commits. It is not the calling contract a session works from — that is the
`--help` text and the methodology skills, and **each verb's own `--help` is the
authority on what exists**:

```console
$ grove-llm --help          # the twelve verbs, one line each
$ grove-llm leaf-add --help # one verb's arguments and flags
$ grove-llm help leaf-add   # the same, spelled as a verb
$ grove-llm --version
grove-llm 20.1.0
```

Two facts nearly hold across the verbs below, and the three verbs that break them
are named rather than glossed over. **Only `finish-commit` commits** — every
other verb makes a working-tree change and leaves it there, for the session that
ran it to commit with its own work. And a verb's *answer* is absolute paths on
stdout, with diagnostics on stderr, so a caller can read it without parsing
prose. The exceptions:

| Verb | Commits? | On stdout |
|---|---|---|
| `kind` | No | A kind **token**, not a path — the one answer that is not a location. |
| `finish-commit` | **Yes** — deletes `.grove/` and commits that deletion | Nothing; the change id goes to stderr. |
| `record-teardown` | No | Nothing; it reports whether it recorded the teardown on stderr. |

One thing to expect if you run these inside a running session's own terminal:
`grove-llm` binds itself to the working tree that session was launched for, and
refuses another (`Error: wrong working tree for grove-llm <verb>: …`). Run them
in your own shell instead.

### Reading the tree

`pick` prints the next live leaf — the same depth-first pre-order answer the
driver computes:

```console
$ grove-llm pick
/home/you/app/.grove/01-requirements--auth-k1.md
```

Before selecting, both `pick` and the driver validate every item's permanent
key and refuse duplicates, even in DONE or ABANDONED leaves and branches.
Multiple live `finish` leaves also refuse selection. Ordinary live work comes
before `finish`, even when the finish leaf appears earlier in the tree.

To repair a duplicate key, stop the driver and inspect version history to
restore each item's original identity. Undo an accidental copy or interrupted
rename; do not renumber existing permanent keys or reuse a retired key. If the
copy represents genuinely new work, preserve its text outside `.grove`, restore
the valid tree, then use `leaf-add` to allocate a fresh key and restore that text.
For multiple live finishes, restore the single driver-owned sentinel from
history rather than inventing another identity. `grove view` reports these same
errors, retries after repair, and never changes the tree itself.

`kind` prints just that leaf's kind token, and `brief-chain` prints the
node-file chain root→leaf, one absolute path per line. Both default to `pick`'s
leaf and both take an optional explicit leaf path:

```console
$ grove-llm kind
requirements

$ grove-llm brief-chain
/home/you/app/.grove/_BRIEF.md

$ grove-llm brief-chain 04-k3/01-impl--api-k7.md
/home/you/app/.grove/_BRIEF.md
/home/you/app/.grove/04-k3/_ship.md
```

Every level must hold exactly one correctly placed node file. A missing,
competing or misplaced file refuses the whole read with exit `1`; no partial
chain is printed. On a valid tree, when nothing is live all
three print the same diagnostic on stderr, nothing on stdout, and exit `0`:

```console
$ grove-llm pick
grove app: no live leaves; this grove is done
```

`resolve` turns a reference into a path. It searches live, `DONE` and
`ABANDONED` entries alike, and accepts a permanent key (`[n]`, bare `n`, or
`[n]-slug`), a full `<slug>-k<key>` handle, or a bare slug:

```console
$ grove-llm resolve 1
/home/you/app/.grove/01-requirements--auth-k1.md

$ grove-llm resolve auth-k1
/home/you/app/.grove/01-DONE-requirements--auth-k1.md
note: referenced task is retired (DONE): /home/you/app/.grove/01-DONE-requirements--auth-k1.md
```

A node resolves to its **directory**. Read its single `_<slug>.md` node file
for the brief; `resolve ship` finds the node by that filename too:

```console
$ grove-llm resolve ship-k3
/home/you/app/.grove/04-k3
```

A bare slug that several entries share is ambiguous, and the diagnostic lists
each match's key so you can re-query by key. Not-found says so. Both still exit
`0`, because "which entry is this?" has an answer either way:

```console
$ grove-llm resolve auth
resolve: reference "auth" is ambiguous; re-query by key:
  [1] /home/you/app/.grove/01-requirements--auth-k1.md
  [2] /home/you/app/.grove/02-design--auth-k2.md
  [4] /home/you/app/.grove/05-review-design--auth-k4.md

$ grove-llm resolve nosuch
resolve: no entry matches reference "nosuch"
```

### Growing the tree

`root-init` scaffolds a brand-new grove: `.grove/`, the root `_BRIEF.md` node file,
and a first `requirements` leaf whose slug defaults to `plan`. It prints the
charter's path, then the leaf's. **Bare `grove` does this for you**, so you run
it by hand only to lay a tree down without launching a session:

```console
$ grove-llm root-init auth
/home/you/app/.grove/_BRIEF.md
/home/you/app/.grove/01-requirements--auth-k1.md
```

It refuses rather than merging into a grove that already exists:

```console
$ grove-llm root-init
Error: grove root already exists: /home/you/app/.grove
```

`leaf-add` appends work under a parent — `.` for the grove root, or a node by
key or path. `--kind` is required and **repeatable**, and one call adds one leaf
per `--kind` in the order given, as a single unit, all carrying the same slug:

```console
$ grove-llm leaf-add . ship --kind impl
/home/you/app/.grove/03-impl--ship-k3.md

$ grove-llm leaf-add . auth --kind review-design --kind integrate-review-design
/home/you/app/.grove/04-review-design--auth-k4.md
/home/you/app/.grove/05-integrate-review-design--auth-k5.md
```

The kind is what tells a shape's steps apart, which is why they share the slug.
`finish` is the driver's own and is refused here:

```console
$ grove-llm leaf-add . x --kind finish
Error: `finish` is driver-reserved and cannot be created by `leaf-add`
```

`leaf-insert` puts a new leaf at the slot an existing entry holds, shifting that
entry and every later sibling up one. It takes exactly one `--kind`. The new leaf
gets a fresh key; the shifted subtrees keep their own names and keys, and **no
file contents are rewritten** — which is why the renumber summary on stderr also
warns that position-prefixed cross-references in your prose are yours to fix:

```console
$ grove-llm leaf-insert 3 spike --kind prototype
/home/you/app/.grove/03-prototype--spike-k6.md
leaf-insert spike: renumbered 3 siblings:
  03 -> 04  (04-impl--ship-k3.md)
  04 -> 05  (05-review-design--auth-k4.md)
  05 -> 06  (06-integrate-review-design--auth-k5.md)
cross-references to review (verb does not auto-rewrite):
```

**Decomposing an oversized leaf** is `leaf-decompose`: the leaf file becomes a
node directory `NN-k<key>/` *with its key preserved*, its body moves in as
`_<slug>.md`, and a first child is grown atomically so the node is never childless.
The child inherits the decomposed leaf's kind unless `--kind` overrides it:

```console
$ grove-llm leaf-decompose 04-impl--ship-k3.md api
/home/you/app/.grove/04-k3/_ship.md
/home/you/app/.grove/04-k3/01-impl--api-k7.md
```

`04-impl--ship-k3.md` is now `04-k3/`, still `k3`, so every reference to
the handle `ship-k3` still resolves — to the directory.

### Ending work

`leaf-retire` marks a live leaf done in place by adding the `DONE` infix. The
leaf keeps its position and key, and the file's contents are untouched:

```console
$ grove-llm leaf-retire .grove/01-requirements--auth-k1.md
/home/you/app/.grove/01-DONE-requirements--auth-k1.md
leaf-retire: two steps remain:
  1. commit this session's work, including this rename
  2. run the exact ending command from your launch prompt as your last action (`ravel end-session grove-continue` for Ravel; legacy v22 sessions keep `harness-dispatch exit`)
```

It refuses a brief, an already-`DONE` leaf, and an `ABANDONED` one — there is no
second retirement of anything.

`leaf-prune` marks abandoned work `ABANDONED` in place, and **this is the one
verb gated on you**. Grove never abandons planned work on its own; a session that
reaches the question stops and asks. Given a node it marks every *live* leaf in
the subtree, leaving `DONE` ones alone, because that work really was done:

```console
$ grove-llm leaf-prune 04-k3
/home/you/app/.grove/04-k3/01-ABANDONED-impl--api-k7.md
leaf-prune: two steps remain:
  1. commit this session's work, including this rename
  2. run the exact ending command from your launch prompt as your last action (`ravel end-session grove-continue` for Ravel; legacy v22 sessions keep `harness-dispatch exit`)
```

It refuses the grove root, because abandoning a whole workstream is a
branch-delete rather than a tree mark:

```console
$ grove-llm leaf-prune .grove
Error: cannot prune the grove root (abandoning a whole grove is a branch-delete, not a tree mark)
```

Pruning only a producer leaves its review leaf live and next, deliberately
uncheckable; see [Review composition](#usage-review-composition).

**Closing a node has no verb, and that is deliberate.** A node is never marked:
its done-ness *is* the absence of a live leaf anywhere in its subtree, so `pick`
walks past a fully terminal directory without being told to. What a close costs
is judgement rather than a rename — the session that retires the last child
checks the node-file brief's `Done when` against what the subtree delivered,
`leaf-add`s any nameable gap, promotes what is still relevant up to the parent
brief or a decision record, and names the node's handle in its commit message
alongside the leaf's. You review a close after the fact, in that diff.

### Cutting a research pair

Research is the one shape cut eagerly, in a single all-or-nothing call, because
independence is the property being bought:

```console
$ grove-llm leaf-add . protocols --kind research-a --kind research-b --kind combine-research
/home/you/app/.grove/06-research-a--protocols-k8.md
/home/you/app/.grove/07-research-b--protocols-k9.md
/home/you/app/.grove/08-combine-research--protocols-k10.md
```

If `research-a` cut `research-b` at the end of its own session, `b` would inherit
`a`'s framing and corpus — destroying the independence the pair is run for; and
three separate calls would leave a live prefix indistinguishable from a
deliberately hand-cut partial pair. There is no pair verb: `leaf-add` takes an
ordered list of kinds, so the three tokens are spelled by the methodology that
owns them rather than held in the binary.

<!-- tc: on -->

The skills of these three kinds ship in the ResearchSkills pack, not in Grove's
`grove` plugin. Grove's formula installs that pack, and Ravel delivers it on the
[directory route](#usage-directory-route).

### Ending the session, and ending the grove

The exact canonical `ravel end-session grove-continue` command in the launch prompt is the
last action of a session. The session runs it after retirement and commit. Ravel discovers
the enclosing session from the inherited process context. The command takes no session ID.
Ravel ends and reaps the managed group, and it returns the opaque result of Grove.

A finish session first records teardown with `grove-llm record-teardown`. Then it executes
that same ending command. `record-teardown` checks the current epoch, and it requires the
tree to be gone. Without `GROVE_LAUNCH_DIR` it records nothing and exits 0. Outside a Ravel
session, `end-session` refuses and signals no other run.

After the reap, Grove restores the terminal and invalidates the epoch. Driver interruption
wins, including signals that arrive after the reap.

A successful Ravel status with exactly `grove-force-stop` then stops the loop without
completion. Grove exits 1 and leaves the remaining live work resumable. The force-stop
overrides teardown. It does not restore a removed tree, and it does not retire a leaf.

A teardown record otherwise finishes the loop. Without a teardown record, an
unsuccessful Ravel status stops the loop. Only an exact
`grove-continue` continues. A missing, unsupported or unreadable result stops the loop with
the leaf live. If a session returns to an interactive prompt, the supervisor can wait until
the harness ends.

Use the exact canonical `end-session grove-force-stop` command of the launch prompt to stop
the sequence explicitly. Use its continue command after ordinary retirement and commit. Use
it also after you record a completed finish teardown. Ravel returns either value unchanged.
Grove owns these instructions and meanings.

**Legacy live-driver compatibility:** Sessions that Grove 22.1.0 launched through dispatch
keep their original `harness-dispatch exit` command. They also keep their inherited exit,
admission and teardown controls. New source and skills never rewrite a running launch
prompt. Grove substitutes no new Ravel command into such a session.

`finish-commit` is the teardown, covered in [Finish](#usage-finish) below. It takes the stable
handle of the launched finish leaf. Under the tree lock, it revalidates two facts. The leaf
is really the live finish leaf, and no ordinary work appeared. Only then does it remove and
commit `.grove/`. On success it names the change that it made, on stderr:

```console
$ grove-llm finish-commit finish-k42
finish-commit finish-k42: committed as qrsuvwxy
$ ls .grove
ls: cannot access '.grove': No such file or directory
```

That commit covers the path `.grove/` alone. Anything else in your working copy stays
uncommitted and untouched. It is the **one verb here that commits**. The deletion that it
records is the only change in it.

It **does not** stand in for the human confirmation that the finish session owes you. It
enforces tree facts and VCS facts. It infers nothing about your consent. Both of its
refusals leave the tree exactly as it was. The next example is the stale-handle refusal.
[Finish](#usage-finish) below shows the live-work refusal:

```console
$ grove-llm finish-commit finish-k42
Error: `grove-llm finish-commit finish-k42`

Caused by:
    the requested finish leaf is no longer live
```

<!-- tc: pending because the conversion has not reached this part of the document -->

<a id="usage-review-composition"></a>
## Review composition and escalation

Sessions keep ordinary verification in-session and prefer bounded subagents on
the parent model. Work requiring an adversarial review or a different model
gets a separate Grove task. The routing policy is owned by
`references/execute.md` in the `grove` skill. This section covers a **review
leaf**: a whole session standing beside the producer as a file you can read.

**A review chain is built one step at a time, by the session that needs the next
one.** There is no chain verb and no chain node — each step is an ordinary
`leaf-add`, performed as the *last act* of the session before it:

```sh
# the producer's last act, if its artifact needs an adversarial read
grove-llm leaf-add <parent> <stem> --kind review-<producer>

# the review's last act, if it found something worth acting on — but
# `leaf-insert <first blocking sibling entry>` instead, if there is one
grove-llm leaf-add <parent> <stem> --kind integrate-review-<producer>
```

**The integration is placed next to its review on purpose.** An
`integrate-review-*` step consumes what the review wrote down — findings anchored
to files and line numbers — and resolves them against the working tree as it
*then* stands, so anything that edits a cited file in between moves those lines
and the drift is **silent**, leaving the integrating session guessing what the
reviewer meant. A `review-*` step re-derives by contrast: its body names the
producer's stable handle, task commits name their work item by that handle, so it
finds the producer's commit and reads that diff against the current source. It
can land anywhere, which is why only one of the two hops needs care.

`leaf-add` appends at the *end* of the directory, so use `leaf-insert` for the
integration whenever there is a blocking sibling, and target **the first sibling
entry after the review whose subtree still holds live work**. *Entry*, not leaf:
`pick` descends a node directory in place, so a later sibling node with a live
leaf anywhere beneath it blocks too, and the **node directory** is the target,
never the live leaf inside it (that inserts at the wrong level). A later `DONE`
or `ABANDONED` leaf, **a node whose subtree is wholly terminal**, and the
driver's `finish` sentinel are all stepped over, so none of them blocks — and
when nothing blocks, `leaf-add` is exactly right, because the walk finishes the
review's own directory, including the leaf just appended to it, before any later
sibling of an ancestor. There is no exception: at the moment the leaf is cut, the
blocking work has not run and no leaf's eventual file set is part of its
contract, so nothing could establish one.

A review that finds nothing creates nothing and simply retires — that empty
triage session is what the lazy shape removes. But the bigger payoff is that the
**creating session writes the new leaf's body**: it can name the exact case the
producer could not cover, which is strictly more than a constructor rendering a
goal sentence from a handle could ever supply. An **integration's** body is the
exception, and it carries the review's *handle* rather than its findings: a body
that is the finding list makes that list the integration's charter, leaving it no
structural place to reject one. The findings are read from the review's own
commit instead.

The producer finishes only to a coherent **reviewable boundary**, **retires
itself, then** commits the artifact, the new review leaf and that retirement
together under its own handle, and hands control back to Grove. Retirement comes
before the commit because the `DONE` rename belongs to this task: commit first
and the rename is either left uncommitted or swept into the next task's change.
Nothing about the producer's leaf moves, so its stable handle and bytes are
preserved by construction.

Write the relationship into the new leaf's body by hand — `**Reviews:**
<producer-handle>`, or `**Integrates:** <review-handle>`. Grove's binaries
neither write nor read those lines; they are a convention for you and for the
session that picks the step up. A caller-owned review adapter may read
`**Reviews:**` and the `**Creator:**` line directly below it.

Ravel stores no run history and exports no run identity. A review needs explicit
caller-owned execution provenance or the owner's `**Creator:** declared
<provider>` assertion. A finishing session without provenance removes a stale
reference rather than inferring the creator from today's mapping or an earlier
attempt. Reviews lacking sufficient provenance may refuse until the owner
supplies it; diversity remains the owner's policy.

Legacy `**Creator:** run <run-id>` references belong to the original dispatch
store. A legacy live session may name its own `HARNESS_DISPATCH_RUN_ID` when it
finishes a producer. A caller adapter must handle those references explicitly;
Ravel has no record/lookup/observation command. Findings and durable provenance
belong to the caller and may survive `.grove/` in its own artifacts.

Grove then launches the command your policy selects for the review kind.
Whether that command differs in harness or model from the producer's is
**your** policy's to decide: Grove passes the kind and never sees the command
that comes back, so it compares no two commands, keeps no record of how a producer ran and emits no
diversity warnings. The tree guarantees a fresh session. The sample policy
sends each review to the other provider by its arrangement, and the Grove
caller-owned review adapter checks available creator provenance at launch.

Pruning only the producer leaves its review live and next, deliberately
uncheckable. To abandon the whole reviewed path, prune each of its live steps —
usually just the one, since a review leaf exists only because a producer decided
review was required.

## Two habits for the human in the loop

Both are yours rather than the session's — a session *is* the LLM and cannot
perform either on itself. The session-facing counterparts are already in the
methodology: naming the trade-off you want input on
([`skills/looper/plugins/looper/skills/grove/references/execute.md`](../../skills/looper/plugins/looper/skills/grove/references/execute.md))
and giving a recommended answer per question
([`grove-requirements/grilling.md`](https://github.com/Linkuistics/RequirementsSkills/blob/main/plugins/requirements/skills/grove-requirements/grilling.md)
in RequirementsSkills).

**Ask the LLM "WDYT" before committing.** When a question feels close to
settled, the easy default is to nod and move on. Don't — ask what it thinks,
explicitly, including when you already hold a strong view. Two things happen.
It produces a recommendation it would otherwise suppress out of deference,
informed by the bootstrap context (glossary, briefs, decision records,
research), which is exactly the evidence base you want surfaced before you
commit. And where its recommendation diverges from yours, that divergence is
the cheapest signal available that the question still has something to teach —
interrogate it rather than dismissing it.

**Ask for pushback when the LLM agrees too easily.** Models default to
agreement under social pressure. When one agrees with your proposal without
surfacing trade-offs, push back yourself: "what would push you toward the other
option?", "what breaks if we do it this way?", or simply "pushback please". The
grilling format is built around recommended-answers-with-evidence precisely to
make pushback structural rather than personal — when the recommendation cites
primary evidence, the pushback is a debate about that evidence rather than
about whose preference wins.

<a id="usage-driver-lease"></a>
## One driver per working tree

A working tree can have only one live Grove driver. A second `grove` in the same
tree exits immediately, names the canonical working tree, and leaves the existing
driver as owner:

```console
$ grove
Error: another Grove driver already owns /home/you/app; the existing Grove driver must stop before this one can start
```

It does not queue, because two drivers would issue two mandates for the same
task. Stop the first — `kill` on its `grove` process, or let it finish — and
rerun. Different jj workspaces are independent even when they share a repository;
path aliases and symlinks to the same tree are not, which is why the refusal
names the canonical path rather than the one you typed.

Ownership is held by a kernel lock, so normal exit, a panic, and process death
all release it. Restarting after a crash is ordinary continuation.

<a id="usage-workspace-layouts"></a>
## Supported workspace layouts

Grove resolves the working tree by walking up from your current directory to the
first `.jj/` directory, and keeps its own coordination files — the driver lease,
the session epoch and per-session launch directories — in that workspace's `.jj/grove/`. Three
consequences are worth knowing.

**Every jj workspace layout works.** Native (`jj git init`), colocated
(`jj git init --colocate`, where `.git` and `.jj` sit side by side), and
secondary workspaces created with `jj workspace add` are all ordinary to Grove.
A secondary workspace borrows the default workspace's repository, and Grove asks
jj which one that is rather than guessing — one more reason its binary has to be
on `PATH`.

**Each workspace is its own grove.** The lease, the control directory and the
`.grove/` tree all belong to the workspace you ran `grove` in, so two workspaces
sharing one repository run two independent drivers over two independent
workstreams. That is the behaviour to keep in mind before running `grove` in a
repository with several workspaces checked out — see
[Running Grove](#usage-running-grove).

**The control directory must be usable.** Grove creates `.jj/grove/` on start
and refuses if it cannot, naming the directory it could not use and then, under
`Caused by:`, what the filesystem said about it:

```console
$ grove
Error: the control directory /home/you/app/.jj/grove is not usable

It must exist and be writable before anything can coordinate through it. Check the permissions on the workspace's `.jj` directory.

Caused by:
    Permission denied (os error 13)
```

Nothing is created or changed when that refusal lands. Fix the permissions on
`.jj/` and rerun. Because the control directory lives under `.jj/` rather than in
the tracked working copy, jj never snapshots it, and Grove's coordination files
never turn up in a commit.

<a id="usage-finish"></a>
## Finish

When the last live leaf is retired, Grove materializes a `finish` leaf and
launches a session that proposes one complete finish cycle:

1. Promote durable knowledge from the briefs into the repository's normal docs,
   decision records, specs, or context files where it still belongs.
2. Tear `.grove/` down with `grove-llm finish-commit <finish-handle>`, which
   deletes the tree and records the deletion in one focused commit.
3. Record the teardown with `grove-llm record-teardown`, then end the run
   with the exact `ravel end-session grove-continue` command in its launch prompt as the last action. The driver reads the
   teardown record and stops the loop cleanly.

```console
grove: launching finish through Ravel — finish-k42
ravel: starting provider anthropic, model claude-opus-5-5, effort medium for kind "finish"
grove: grove finished — loop complete.
```

This is Grove's one routine human confirmation point, because it deletes the
workstream tree. An unanswered or declined proposal leaves the finish leaf live
and the current interactive session available. The agent yields its turn while
waiting for your response. If you explicitly stop the run before teardown,
the next `grove` returns to that same leaf. If new work appears after
the finish session launched, teardown refuses and names that work, leaving the
tree untouched for the next iteration:

```console
$ grove-llm finish-commit finish-k42
Error: cannot finish while live work remains: api-k7 (/home/you/app/.grove/04-k3/01-impl--api-k7.md)
```

**Integration is yours, and it comes after step 2.** Branch or bookmark
integration and working-tree teardown remain yours; Grove never creates, merges,
or removes them. Whoever integrates should do so after teardown has committed, so
the integrated history never carries `.grove/`.

### What teardown guarantees

Step 2 is a plain deletion followed by a path-scoped `jj commit`, and **Grove
implements no transaction around it**. It does not need one: Jujutsu snapshots
the working copy before every command and its operation log is the transaction
record, so the guarantees a hand-built transaction would offer are already
yours, from the tool that owns them.

What this means for you:

- The deletion commit touches only `.grove/`. Unrelated working-copy changes are
  preserved, staying uncommitted rather than being swept into the teardown.
- Before deleting anything, Grove revalidates that the live leaf really is the
  finish leaf you named and that no ordinary work has appeared, and refuses a
  task tree Jujutsu does not track — because the operation log can only restore
  what it tracks. A `.grove` that is a symlink to a directory elsewhere is
  refused too: Grove will not delete a tree that is not its own.
- If teardown fails part way, Grove stops and names the command that puts the
  tree back: `jj restore .grove` if the deletion is what failed, `jj undo` if the
  commit is. **No Grove-authored recovery runs.** Once the tree is back, fix what
  failed and rerun the same command with the same handle. Grove will not reset,
  rebase, or rewrite history on your behalf, so nothing you did outside Grove is
  discarded to unblock it.
- `jj op log` is where you look if you are unsure what happened. It is the record
  of every operation, including the snapshot that captured the deletion.
- Once `.grove/` is gone, that workstream is over. A later `grove` in the same
  tree starts a **new** grove rather than recovering the finished one — Grove
  reads no VCS history to tell "recover" from "start again".

For why these boundaries exist, see [ARCHITECTURE.md](ARCHITECTURE.md).

<a id="usage-coverage-map"></a>
## Coverage map

Every row of [the coverage inventory](specs/user-guide-coverage.md), and the
section of this guide that answers it. It is here so completeness is checkable
row by row rather than asserted in aggregate, and
`crates/grove/tests/user_guide_coverage.rs` compares the two documents, so a row
added to the inventory and forgotten here is a test failure rather than a silence.

| Row | Covered in |
|---|---|
| G1 | [Running Grove](#usage-running-grove) |
| G2 | [Running Grove](#usage-running-grove) |
| G3 | [Running Grove](#usage-running-grove) |
| G4 | [Running Grove](#usage-running-grove) |
| G9 | [Running a standalone task](#usage-standalone) |
| G6 | [Viewing a tree](#usage-viewing-tree) |
| G5 | [Stopping the loop](#stopping-the-loop) |
| L1 | [Growing the tree](#growing-the-tree) |
| L2 | [Reading the tree](#reading-the-tree) |
| L3 | [Reading the tree](#reading-the-tree) |
| L4 | [Reading the tree](#reading-the-tree) |
| L5 | [Reading the tree](#reading-the-tree) |
| L6 | [Growing the tree](#growing-the-tree) |
| L7 | [Growing the tree](#growing-the-tree) |
| L8 | [Growing the tree](#growing-the-tree) |
| L9 | [Ending work](#ending-work) |
| L10 | [Ending work](#ending-work) |
| L11 | [Ending the session, and ending the grove](#ending-the-session-and-ending-the-grove) |
| L12 | [Ending the session, and ending the grove](#ending-the-session-and-ending-the-grove) |
| L13 | [The `grove-llm` verbs over the tree](#usage-tree-verbs) |
| J1 | [Running Grove](#usage-running-grove) |
| J2 | [If the tree is not jj-enabled](#if-the-tree-is-not-jj-enabled) |
| J3 | [Running Grove](#usage-running-grove) |
| J4 | [What happens in a session](#usage-session-lifecycle) |
| J5 | [Stopping the loop](#stopping-the-loop) |
| J6 | [The task tree and its filename grammar](#usage-task-tree) |
| J7 | [Growing the tree](#growing-the-tree) |
| J8 | [Review composition and escalation](#usage-review-composition) |
| J9 | [Cutting a research pair](#cutting-a-research-pair) |
| J10 | [Ending work](#ending-work) |
| J11 | [Ending work](#ending-work) |
| J12 | [Undoing a mistake](#undoing-a-mistake) |
| J13 | [One driver per working tree](#usage-driver-lease) |
| J14 | [Supported workspace layouts](#usage-workspace-layouts) |
| J15 | [Finish](#usage-finish) |
| J16 | [Finish](#usage-finish) |
