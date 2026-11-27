# lua-isolation-k40

## Goal

Make the Rhai module removable, as the shared spec's *The configuration
languages* states. Ship the Lua runtime with its notices, its examples and its
GNU/Linux link.

## Context

- The first slice `lua-routing-k20` moved the shared worker code into
  `launcher/crates/ravel/src/config_worker/` and added the language registry
  in `src/languages.rs`. Shared code still names Rhai: `choice.rs`, `run.rs`,
  `main.rs`, `frame.rs`, the comments marked `(rhai)`, and the tests that mix
  both languages.
- `launcher/docs/design/lua-configuration/rhai-reference-inventory.md` lists
  every tracked file that names Rhai. Groups C and F name build and check
  settings outside the explicit removal list, and the isolation check covers
  them too.
- `launcher/docs/research/lua-runtime-a.md`, sections on vendoring and on
  licence notices.

## Done when

- The build feature `rhai`, on by default, gates the Rhai module and its
  dependency. The registry is the one place outside the Rhai module that names
  Rhai.
- A Taskfile task lists every file outside the Rhai module that names Rhai.
  Only the registry, the documentation and the changelog appear. Its positive
  control is the Rhai module itself, and the check passes.
- The Rhai tests pass unchanged with the feature on.
- The third-party notices include Lua, `mlua`, `mlua-sys` and `lua-src`. A
  check finds the line "Lua.org, PUC-Rio".
- Ravel supplies its own `getrandom` for the GNU/Linux targets, as
  *Runtime and bindings* states, and the Linux release builds link at the
  glibc 2.17 floor.
- The installation ships `static.lua`, `sample.lua` and `llm.lua` beside the
  Rhai examples, and the release manifest names them.
- The code comments and the Rhai test comments cite the sections where they
  now live, such as *The Rhai worker* in `rhai-configuration.md`.

## Notes

- `llm.lua` needs `ravel.decide`, which `lua-decision-k38` delivers first.
- Since `lua-decision-k38`, the Lua notice carries `decision`: the kind, the
  outcome and the chosen name, or `null`. A Rhai notice has no such member.
  The Lua notice still says schema version 2, and the move to version 3 is
  this leaf's work.
- `worker.rs` reports "the Rhai worker ended without a result" when the Lua
  worker dies, as the heap mutant of `lua-bounds-k39` showed. The message must
  name the worker of the evaluation's language.
- The build without Rhai and its Lua tests belong to
  `configuration-parity-k21`, which follows this leaf.
