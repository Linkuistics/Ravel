# A supported harness receives skills through its own channels

Under a Lua configuration, Ravel builds one delivery record from the skill
selection of a session. Each adapter must send the selection through
channels that outlast compaction and reach delegates. The
[command-line decision](ravel-builds-the-command-line-of-a-supported-harness.md)
names the required harnesses. The channels differ by program.

- **Claude Code** receives an appended system-prompt file, one session plugin
  for each namespace and hooks through `--settings`.
- **Codex** receives a developer message and hooks with a trust record that
  Ravel computes. Its delegates also receive the delegate preamble through
  a hook of Ravel's own.
- **OpenCode** uses a job-local [server plugin](https://opencode.ai/docs/build/plugins/server)
  for instructions and events. Its [context callback](../research/harness-channels-a.md#where-a-plugin-runs)
  can reach a child and restore the selection after compaction. A shared
  server would outlive the launch and risk mixing different selections.
  A [nested launch](../specs/configuration-evaluation.md#opencode-configuration-of-one-job)
  must also shed the parent's plugin. Its configuration alone can
  activate the parent's hooks.

The prompt keeps the caller's task and a short text that names the record.
A command route receives the whole delivery in the prompt, and the owner's
markers place it. The
[skill discovery specification](../specs/skill-discovery.md#delivery-under-lua)
owns the channels, the gaps and the refusals.

The owner stated the requirement in issue 6. Ravel makes one skill form work
"as identically as possible across all supported harnesses".

## Why native channels

The [harness research](../research/harness-delivery.md#where-the-fallback-fails)
found six ways in which a prompt alone fails. Compaction summarises or drops
the first message on every harness. A fresh delegate never receives it. The
platform limits the size of an argument, and no hook can travel in a prompt.
An applied skill must hold for the whole session, so it belongs in a channel
that compaction keeps.

An available skill must stay discoverable with its namespace and resources.
Its hooks stay inactive. A delegate needs the same selection before it
does any work. A trial must observe the delegate itself. A request to create
one cannot show what it received.

A single request can hide the loss of context on the next tool call.
Keep [event results](../specs/skill-discovery.md#hooks-on-each-harness)
with the history of their receiving agent. Adding a fresh copy on
every call could duplicate instructions that a native hook already kept.

Keep the native terminals and sign-ins. In the [Agent Client Protocol
trials](../skill-discovery-design-evidence.md#what-the-agent-client-protocol-can-take-over),
all three programs could return a prompt result while a child still
worked. A shared client would have to follow later updates and still
need native hooks to block a question or a reply in time.

## The trade-off

Ravel now depends on options and configuration keys specific to each
harness. A change to one of them can require a Ravel release. The opt-in
smoke and trial tasks test those dependencies. The Codex trust hash follows the
internals of Codex, so a Codex release can make Codex skip the hooks without a
message. Codex also runs each hook command through the owner's login shell,
where Claude Code runs the program with no shell. A login profile that writes
to standard output therefore corrupts the output of a Codex hook.

The delivery also differs in its details on each harness. Claude Code keeps
namespaces in plugin names, so it lists the available skills natively. Codex
receives a catalogue instead, because a native skill there needs
a write into the harness home. Inspection shows the channel of each part, and
each gap that remains.

Two choices keep the selection faithful to the owner's configuration.

- A session plugin takes the name of its namespace, so a skill identifier names
  the same skill natively. A native plugin of the same name does not load in
  that session. The owner rejected a prefixed name, which would show the model
  two copies.
- A handler that the harness of the route cannot carry refuses the session, as
  [a skill has one form](a-skill-has-one-form.md) records.

## Full skill support needs a capable harness route

A route gives **full skill support** when its adapter carries every hook of
every applied skill, and the harness runs hooks. Every supported harness
must carry the owner's writing rules whole. They use all seven events of
the form and the blocks of `question` and `reply`.

The owner chose to ship the reworked skills in 2.1 while retaining
direct Codex. Its adapter carries the handlers. In the [direct
trials](../skill-discovery-design-evidence.md#direct-codex-verdict),
some parent replies escaped the check and compaction lost context.
Refusing all skill selections would also remove working delivery.
Expose those limits before launch and keep the [remaining checks](https://github.com/Linkuistics/Ravel/issues/38)
open for full support. Never switch the selected route silently.

A command route carries
no hook. A route that cannot carry a handler refuses the session and
names a capable route. A refusal prevents a silent loss of behaviour.
The harness must still demonstrate the missing behaviour to qualify.

The model service is a separate choice. An API-billed service inherits
the skills and limits of its harness route. A
harness entry can name a wrapper program that sets the credential of the
service.

Keep the checks in the program that owns the tools. For instance,
[Claude Agent](https://opencode.ai/docs/claude-agent) lets OpenCode
control permissions, compaction and delegates while Claude Code calls
the model. Native Claude Code hooks cannot establish delivery there.
Retest each connection, including the first call after a summary.

A [trial](../specs/skill-discovery.md#lua-harness-trials) needs evidence
where the request leaves Claude Code. The OpenCode plugin can show
what it supplied. Only a read by the agent demonstrates access to a
resource outside the workspace.

This choice increases the cost of adding a harness. A real session must
demonstrate the same effects, including the correction after a block.
Testing the adapter alone shows what Ravel sent. Only a trial shows
whether the harness acted on it. Ravel still needs no hook runtime of
its own for an arbitrary command.

## Considered options

- **The prompt alone, on every harness.** The research rejected it for the six
  failures above. It stays the delivery of a harness without an adapter.
- **Native skills on Codex.** Codex loads a plugin only from the plugin
  cache of its home. Installing there would write into the owner's home.
- **`--dangerously-bypass-hook-trust` on Codex.** It would also run untrusted
  hooks of the owner and of the project.
- **A generic hook bridge for a command route.** Ravel would run the handlers
  around an arbitrary command. The owner did not require it, and each harness
  would need an event source.
- **An applied skill with hooks moved to `available` on a limited route.** The
  owner rejected it as no equivalent. The agent would read the skill only on
  demand, and no hook would run.
- **`inject` in place of a `run` handler of `session-start`.**
  The writing rules would lose their log and their off switch.

Reopen a channel when its harness offers a launch option that outlasts
compaction with less coupling. [Issue 4](https://github.com/Linkuistics/Ravel/issues/4)
explores executable UI extensions separately.
