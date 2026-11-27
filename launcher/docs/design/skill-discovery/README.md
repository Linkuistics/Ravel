# Skill discovery views

Run `task docs:skills`, then open <http://127.0.0.1:8778/#discussion>.
If that port is in use, run `task docs:skills PORT=8884` and open
<http://127.0.0.1:8884/#discussion>. Read each graph from its dark node,
labelled `Start here`. Read each sequence from its first message. The sources
remain editable beside the viewer.

The [skill discovery specification](../../specs/skill-discovery.md) is the
authority for these views. The topics "The skill form", "Identifiers and
sources" and "Selection under Lua" show the contract of a Lua configuration,
which no release implements yet. The later topics show the directory delivery
of Ravel 2.0.0, which a Rhai configuration keeps unchanged. The
[design evidence](../../skill-discovery-design-evidence.md) separates the
source observations of Ravel 2.0.0 from its acceptance cases.

- [The skill form → Read one root entry as a skill](index.html#diagram-skill-form) — Added how Ravel tells a file skill, a directory skill and no skill apart. It also shows where the description comes from.
- [The skill form → Declare a hook in the metadata](index.html#diagram-hooks) — Added the six portable events and the handlers `inject` and `run`.
- [Identifiers and sources → Give every skill a namespace](index.html#diagram-namespaces) — Added the three places that give a namespace, and the conflict that no place wins.
- [Identifiers and sources → Protect the configuration directory](index.html#diagram-protection) — Added what Ravel captures from `~/.config/ravel`, and the links that it never follows.
- [Selection under Lua → Resolve the selection of a kind](index.html#diagram-selection) — Added how a route's fields replace the defaults, and the checks before a launch.
- [Selection under Lua → Launch a Lua session with skills](index.html#diagram-lua-launch) — Added the order of a Lua launch, with capture after the evaluation.

The viewer loads Mermaid 12.0.0, so these views need network access. No
generated SVG files are part of these views. A rendered view proves diagram
delivery. It does not prove executable behaviour.
