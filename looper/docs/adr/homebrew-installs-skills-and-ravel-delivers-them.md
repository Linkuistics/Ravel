# Homebrew installs skills and Ravel delivers them

Homebrew installs the skill sources. Ravel delivers the selected skills to
each session. The [product release decision](../../../docs/adr/the-programs-and-skills-ship-together.md)
sets which sources ship with Grove's programs. The personal pack,
superpowers, quint-llm-kit and TestAnyware's skill have formulae of their
own. Grove's binary installs no skill and resolves no skill location.

**Homebrew installation is the whole skill setup.** Each formula links its
sources into `$(brew --prefix)/share/ravel/skills/`. The launcher reads
the [default directory](../../../launcher/docs/adr/installed-skill-sources-are-the-default.md)
according to the configuration language and settings. A separate home
isolates the settings and cache but still sees those shared sources.
Links in `~/.config/ravel/skills/` would require a step outside Homebrew
because its sandbox prevents it from writing into the user's home.

**Skill delivery belongs to the launch.** Installing the package adds no
permanent entry to a harness. Each harness that Ravel launches can read
the same captured source bytes. A harness opened directly gets no skills
from that launch. The owner rejected a second installation route through
native marketplaces because copies of the same skill differed between
harnesses in the owner's baseline.

**The launcher supplies hooks for the session.** Under Lua, Ravel supplies
the hooks of applied skills on supported harnesses. Rhai directory delivery
alone activates none. Users who registered the old writing hooks remove
those registrations during the switch. Otherwise a cached plugin can
deliver the old instructions or run a hook twice. The
[skill discovery specification](../../../launcher/docs/specs/skill-discovery.md)
owns selection and hook delivery.

**The user controls removal.** Grove's startup and upgrades leave native
entries alone. Existing installations, including the Codex snapshots of
Grove 22.8 and earlier, stay until the user removes them through the
[cleanup procedure](../specs/codex-skill-provisioning.md#existing-installations-and-active-readers).
Automatic removal would break readers whose lifetime Grove cannot
establish. An embedded core-only fallback cannot supply every kind or
external resource and would add a second source beside the keg.

Reopen this decision if Ravel cannot deliver to a harness that the owner's
policy selects.
