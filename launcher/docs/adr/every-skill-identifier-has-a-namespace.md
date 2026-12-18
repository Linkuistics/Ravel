# Every skill identifier has a namespace

Under a Lua configuration, every skill identifier is a namespace, a colon and
the bare name of the skill, such as `superpowers:brainstorming`. The namespace
of an installed or configured source is its source ID. In the owner skill
directory `~/.config/ravel/skills`, each real directory is one namespace.

Two skills never share an identifier. A namespace that two places give is a
conflict, and it refuses a session that names it. For a bare name the nearest
trusted project skill wins. Otherwise `bare_names` selects the namespaces
that answer and two matches refuse. The
[skill discovery specification](../specs/skill-discovery.md#namespaces-and-sources)
owns the rules.

The owner rejected a precedence rule for repeated names on 2026-11-26:

<!-- tc: off because the owner's words are quoted verbatim -->
> Namespaced identifiers is a universal design rule I follow. The fact that two
> names are the same is always IME due to lack of context or scoping. Scoping
> (namespaces) is a universal strategy.
> Overriding is a separate issue and using name-collision precedence to
> implement that is *always* a design error.
<!-- tc: on -->

The owner chose the first directory level as the namespace of the owner's own
skills, and a list of namespaces for bare names, on 2026-11-26.

On 2026-12-18 the owner made an exception for inherited project skills.

> Yes, a directory would provide shared skills to repos below it. It might also be useful to allow configuration overrides in the same manner - it would be ok if the model selection was entirely overridden by local config. Skill shadowing would be fine in the case of duplicate names.

A project can specialise a shared guide while inheriting the other guides.
Proximity settles only the bare name. An explicitly selected qualified skill
keeps its identity and any applied hooks. Project namespace numbers describe
positions in one launch and can change as directories appear or disappear.

## The trade-off

A source ID is unique by construction, and Homebrew links each source under
that ID. So an installed skill gets a namespace with no metadata and no
renaming. The cost is that a package's source ID becomes part of every
identifier of its skills, and a renamed source renames its skills.

A caller such as Grove names skills by their bare names. Ravel never reads the
caller's prompt, so the configuration lists the namespaces that answer a bare
name. Grove needs no change, because its prompts already tell the agent not to
assume a namespace. The cost is one more field in the configuration.

A conflict refuses only a session that names the namespace. One package that
installs a clashing source ID therefore stops no other session.

## Considered options

- **A general rule of precedence for repeated names.** The owner rejected it on
  2026-11-26, in the words above.
- **A table that maps each bare name to an identifier.** The configuration
  mock-ups offered it, and the owner chose the list of namespaces. A table
  needs one line per skill, and a new skill needs a new line.
- **The plugin name or the root as the namespace.** The mock-ups used names
  such as `craft:` and `grove:`. A plugin name needs a manifest, and a root
  name such as `skills` repeats across sources, so neither is unique.
- **An override of an installed skill.** No requirement asks for one. If one
  arrives, it is an explicit mechanism, never precedence between equal names.
