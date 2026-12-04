# A supported harness receives skills through its own channels

Under a Lua configuration, Ravel builds one delivery record from the skill
selection of a session. The adapter of a supported harness sends that record
through the channels of its harness that outlast compaction:

- **Claude Code** receives an appended system-prompt file, one session plugin
  for each namespace and hooks through `--settings`.
- **Codex** receives a developer message and hooks with a trust record that
  Ravel computes. Its delegates also receive the delegate preamble through
  a hook of Ravel's own.
- **Gemini CLI** runs in a session home whose `.gemini` directory overlays the
  owner's `~/.gemini`. A generated extension there holds the context file and
  the hooks.

The prompt keeps the caller's task and a short text that names the record.
Every other harness receives the whole delivery in the prompt, and the owner's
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

Each native channel above also reaches the delegates of
its harness, directly or through a hook of Ravel's own. The specification
names each delegate path that a channel misses.

## The trade-off

Ravel now knows more options of each supported harness. It knows four delivery
options on Claude Code, two configuration keys on Codex and the layout of a
Gemini CLI home. A harness release that changes one of them needs a Ravel release, and
the opt-in smoke and trial tasks find such a change. The Codex trust hash follows the
internals of Codex, so a Codex release can make Codex skip the hooks without a
message. Codex also runs each hook command through the owner's login shell,
where Claude Code runs the program with no shell. A login profile that writes
to standard output therefore corrupts the output of a Codex hook.

The delivery also differs in its details on each harness. Claude Code keeps
namespaces in plugin names, so it lists the available skills natively. Codex
and Gemini CLI receive a catalogue instead, because a native skill there needs
a write into the harness home. Inspection shows the channel of each part, and
each gap that remains.

The owner settled three details on 2026-11-28:

- A session plugin takes the name of its namespace, so a skill identifier names
  the same skill natively. A native plugin of the same name does not load in
  that session. The owner rejected a prefixed name, which would show the model
  two copies.
- A Gemini CLI session runs in an overlay of `~/.gemini`. The owner's settings,
  sign-in, history and extensions load, and Ravel writes nothing there. A file
  that Gemini CLI replaces whole changes only in the session home. The owner
  rejected a home with the sign-in only, and the owner's home without hooks.
- A handler that the harness of the route cannot carry refuses the session, as
  [a skill has one form](a-skill-has-one-form.md) records.

## Full skill support needs a capable harness route

A route gives **full skill support** when its adapter carries every hook of
every applied skill, and the harness runs hooks. Claude Code and Codex carry
all seven events of the form, with the block of `question` and of `reply`.
Gemini CLI carries both blocks too. It carries no `run` handler on
`session-start` or `delegate-start`, and no `delegate-reply` handler. A command route carries no
hook. A route that cannot carry a handler refuses the session, and the remedy
is a route that carries it.

The model service is a separate choice. An API-billed service receives full
skill support through a supported harness that can use that service. A
harness entry can name a wrapper program that sets the credential of the
service.

The owner settled this boundary on 2026-11-28, during the review of the whole
skill design. The writing rules are an applied skill with a hook on each
event, so the refusal made every generic route unusable for them. The owner
proposed API services through a harness that has hooks, with less emphasis on
"any harness". Asked whether full support should need such a harness, the
owner answered:

<!-- tc: off because the owner's words are quoted verbatim -->
> Yes—narrow the full-support promise
<!-- tc: on -->

Ravel therefore no longer promises every skill on every harness. A kind that
applies the writing rules runs on Claude Code or Codex, also through an API
service. It refuses on Gemini CLI and on a command route. In return, an
applied skill keeps its meaning on every route that launches. Ravel also
needs no hook runtime of its own for an arbitrary command.

## Considered options

- **The prompt alone, on every harness.** The research rejected it for the six
  failures above. It stays the delivery of a harness without an adapter.
- **A copy or a link of the whole `~/.gemini`.** A copy would lose the history
  of each session and would copy the sign-in. A link would put Ravel's
  extension into the owner's own Gemini CLI sessions.
- **Native skills on Codex and Gemini CLI.** Codex loads a plugin only from the
  plugin cache of its home, and Gemini CLI keeps no namespace. Each would need
  a write into a home that the owner owns.
- **`--dangerously-bypass-hook-trust` on Codex.** It would also run untrusted
  hooks of the owner and of the project.
- **A generic hook bridge for a command route.** Ravel would run the handlers
  around an arbitrary command. The owner did not require it, and each harness
  would need an event source, which issue 4 owns.
- **An applied skill with hooks moved to `available` on a limited route.** The
  owner rejected it as no equivalent. The agent would read the skill only on
  demand, and no hook would run.
- **`inject` in place of a `run` handler of `session-start` on Gemini CLI.**
  The writing rules would lose their log and their off switch.

Reopen a channel when its harness offers a launch option that outlasts
compaction with less coupling. Reopen the prompt route of a generic harness
when issue 4 adds executable plugins. Reopen full skill support on Gemini CLI
when it gains a delegate event and a compaction source of `SessionStart`.
