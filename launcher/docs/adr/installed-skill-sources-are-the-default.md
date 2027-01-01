# Installed skill sources are the default

Ravel reads the skill sources in the default skill directory of its
installation with no settings. The installation record names that directory,
and Ravel's Homebrew formula writes the record. The
[skill discovery specification](../specs/skill-discovery.md#default-skill-directory)
owns the record, the entries, the roots and the acceptance.

The two configuration languages differ in how configured sources combine with
the installed ones:

- **Under Lua**, the settings object `skills` has version 2. Its `sources`
  add to the installed sources, and `"defaults": false` reads no installed
  source. A configured source whose ID repeats an installed one is a namespace
  conflict, not an override.
- **Under Rhai**, the settings object `skills` has version 1, with the meaning
  of Ravel 2.0.0. Explicit `sources` replace the default, and `"sources": []`
  turns it off.

Each language reads one version, and the other version refuses. So no settings
key changes its meaning with the language of the script.

The owner decided that `brew install` and `brew upgrade` are the whole skill
setup. Homebrew's sandbox denies writes into `HOME`, so no setting or link there
can satisfy that decision. A formula can still link its sources into the
Homebrew prefix. Ravel therefore reads one directory that its installation
names.

The owner chose addition for Lua on 2026-11-26:

<!-- tc: off because the owner's words are quoted verbatim -->
> Yes, I think sources adding to the installed packs is good, with defaults:
> false an option.
<!-- tc: on -->

## Consequences

- A package installation changes the sources of every `HOME` that uses the
  default. A separate `HOME` isolates the settings and the cache, not the
  default sources.
- Ravel knows no package manager. The record names a path, and each packaging
  writes its own.
- An upgrade removes the links of a formula during its installation. A Rhai
  launch in that interval delivers the remaining sources unless a mandatory
  file needs a missing source. A Lua launch refuses a selection that names
  an absent namespace. See [changes under running sessions](../specs/skill-discovery.md#changes-under-running-sessions).
- Ravel names two roots, `skills` and `craft`, for each default source. The
  users of a package with another layout name its source in their settings.
- An owner who moves from Rhai to Lua changes the version, and checks each
  configured source that repeated an installed one.
- Ravel still fetches, installs and updates no source, as
  [skill sources are local directories](skill-sources-are-local-directories.md)
  records.

## Considered options

- **Settings that name each source.** The owner rejected it, because each user
  would have to write them after `brew install`. Reopen if the main
  installation route has no shared prefix that packages can write.
- **Links that packages write in `~/.config/ravel/skills/`.** The design
  rejected them, because Homebrew's sandbox cannot write in `HOME`. That
  directory now holds the owner's own skills, and Ravel follows no link at its
  top two levels.
- **A prefix that Ravel derives from its executable path.** The design rejected
  it. Homebrew puts the Cellar inside its repository when that directory
  exists, so a keg does not always lie below the prefix. Reopen if a supported
  packaging cannot write the record.
- **A call of `brew --prefix`, the variable `HOMEBREW_PREFIX` or a compiled list
  of prefixes.** The design rejected them. The call costs a process and depends
  on `PATH`. Many launch environments do not set the variable. A list misses
  each custom prefix.
- **Under Lua, configured sources that replace the installed ones.** The owner
  rejected it on 2026-11-26. An owner who adds one personal source would have
  to list every installed source again. `"defaults": false` gives the
  replacement explicitly.
- **One `skills` version whose meaning depends on the language.** The design
  rejected it. A settings file would then mean one thing to Rhai and another to
  Lua, with nothing in the file to show it.
- **The whole source as one root.** The design rejected it, because the agent
  would list every tree of a source, such as conformance fixtures and
  examples. Reopen if a package needs other roots, with a descriptor beside its
  entry as the first candidate.
- **A list of required default sources.** The design rejected it for now. It
  would make the upgrade interval refuse, but each user would have to write
  it. Reopen if a source that an upgrade removes for a moment causes measured
  harm.
