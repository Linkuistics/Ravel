# A supported harness receives skills through its own channels

Under a Lua configuration, Ravel builds one delivery record from the skill
selection of a session. The adapter of a supported harness sends that record
through the channels of its harness that outlast compaction:

- **Claude Code** receives an appended system-prompt file, one session plugin
  for each namespace and hooks through `--settings`.
- **Codex** receives a developer message and hooks with a trust record that
  Ravel computes.
- **Gemini CLI** runs in a session home that overlays the owner's `~/.gemini`.
  A generated extension there holds the context file and the hooks.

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
that compaction keeps. Each native channel above also reaches the delegates of
its harness, directly or through a hook of Ravel's own.

## The trade-off

Ravel now knows more options of each supported harness. It knows four delivery
options on Claude Code, two configuration keys on Codex and the layout of a
Gemini CLI home. A harness release that changes one of them needs a Ravel release, and
the opt-in smoke tasks find such a change. The Codex trust hash follows the
internals of Codex, so a Codex release can make Codex skip the hooks without a
message.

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

Reopen a channel when its harness offers a launch option that outlasts
compaction with less coupling. Reopen the prompt route of a generic harness
when issue 4 adds executable plugins.
