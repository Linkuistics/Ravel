# The configuration script uses Lua

Ravel 2.1 reads a configuration script in Lua or in Rhai, and Lua is the
primary language. Ravel embeds PUC Lua 5.5.1 through `mlua`, compiled into
`bin/ravel`. Rhai keeps its 2.0 behaviour exactly and gets no new feature. A
later major removes Rhai when it combines the programs, as the
[product release decision](../../../docs/adr/the-programs-and-skills-ship-together.md)
records. The [Lua configuration specification](../specs/lua-configuration.md)
states the contract, and the
[configuration evaluation specification](../specs/configuration-evaluation.md)
states the rules that both languages share.

The owner chose Lua in GitHub issue 5, "because of its popularity as an
extension and configuration language". A Lua configuration is a table that a
reader understands without Ravel, with code only where a value needs logic.
The owner chose Lua 5.5.1 on 2026-11-27. Lua.org makes no further 5.4 release,
and Lua 5.5 adds `global` declarations, which catch a misspelt name when a chunk
compiles.

One language registry is the only place outside each language's module that
names a configuration language. The owner asked for that on 2026-11-26:

<!-- tc: off because the owner's words are quoted verbatim -->
> let's make sure that the configuration mechanism is modular so that it's
> easy to remove Rhai and the code doesn't entangle.
<!-- tc: on -->

The later major removes the Rhai module and its tests. In the registry, it
turns Rhai into a retired format, as TypeScript is today. A build without the
Rhai module passes the Lua tests.

When `config.lua` and `config.rhai` both exist, Ravel refuses and opens
neither. The owner chose the refusal on 2026-11-26. "Lua wins" would be a
precedence rule between two files, and it would select the wrong script in
silence for an owner who forgot the other file.

The trade-off is a popular language against a small one that Ravel controlled.
Rhai has no file, process or environment access of its own. An embedded Lua is
not a sandbox. Its default libraries give files, processes and bytecode. A
limit inside the runtime is an ordinary error that `pcall` catches. The
[survey of Lua runtimes](../research/lua-runtime-a.md) shows each of these
escapes.

Ravel therefore opens a short list of libraries and loads text only. It
converts values with a strict converter of its own. It keeps the process
boundary of the worker. From 2.1, each 2.x release carries both languages,
their tests and their notices.

Lua 5.5 costs a `getrandom` shim at the glibc 2.17 floor, and the line is
young. Two of its listed bugs have no fix yet. Ravel's converter never reads
the length of a table, so the seeded length of a table with holes changes no
result of Ravel's.

Ravel 2.0.0 removed the TypeScript configuration script and its Bun worker in a
clean cutover. A release then carried no JavaScript runtime, and most scripts
were small route tables. A lone `policy.ts` still refuses as
`config_format_retired`, and the remedy now names `config.lua`.

The design rejected these alternatives:

- Rhai alone. Issue 5 asks for Lua, and Rhai is a language that few owners
  know.
- A clean cutover from Rhai to Lua. Owners of a `config.rhai` would have
  to translate their routing before they could use the new package.
- New features for Rhai, such as skill selection. They would double the work
  that the later major removes.
- Lua 5.4.9, LuaJIT and Luau. The specification names the reason against each
  runtime and each other binding.
- "Lua wins" when both files exist.

Reconsider the runtime when Lua 5.5 stops receiving fixes, or when a binding
other than `mlua` is maintained with the same coverage. Reconsider the removal
of Rhai only if an owner needs a Rhai feature that Lua cannot express.
