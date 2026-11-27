# Lua configuration contract views

Run `task docs:lua-configuration`, then open <http://127.0.0.1:8779/#discussion>.
If that port is in use, run `task docs:lua-configuration PORT=8883` and open <http://127.0.0.1:8883/#discussion>.
Read each graph from its dark node, labelled `Start here`.
Read the sequence from its first message. The sources remain editable beside the viewer.

The [Lua configuration specification](../../specs/lua-configuration.md) and the
[configuration evaluation specification](../../specs/configuration-evaluation.md)
are the authority for these views:

- [Languages plug into one evaluation host](index.html#diagram-overview) shows the language registry, the two workers and the harness adapters.
- [What config.lua returns](index.html#diagram-config-table) shows the configuration table and its four kinds of route value.
- [From one kind to a command line](index.html#diagram-route-resolution) shows how Ravel resolves a route value and builds the command line.
- [How a Lua value becomes JSON](index.html#diagram-conversion) shows the strict converter and its refusals.
- [One kind that a model routes](index.html#diagram-decide-sequence) shows `ravel.decide`, its fallback and its refusal.
- [Which limits a script cannot escape](index.html#diagram-bounds) separates the bounds that end the worker from Lua's own errors.
- [Which configuration file Ravel evaluates](index.html#diagram-entry-discovery) shows the refusal while both `config.lua` and `config.rhai` exist.
- [What a later major removes](index.html#diagram-removal) shows the Rhai module and the one registry entry that changes.

The viewer loads Mermaid 12.0.0, so these views need network access.
`task docs:lua-configuration` serves the viewer. No generated SVG files are part of these views.
A rendered view proves diagram delivery. It does not prove executable behaviour.
