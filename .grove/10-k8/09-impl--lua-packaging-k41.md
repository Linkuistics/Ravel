# lua-packaging-k41

## Goal

Ship the Lua runtime in the installation and in the release archives. That
covers the third-party notices, the Linux link and the Lua examples.

## Context

- `lua-isolation-k40` split this work from its own leaf, because one session
  could not hold the isolation and the packaging together.
- The shared spec `launcher/docs/specs/configuration-evaluation.md`, section
  *Installed layout and delivery*. The Lua spec
  `launcher/docs/specs/lua-configuration.md`, section *Runtime and bindings*.
- `launcher/docs/research/lua-runtime-a.md`, sections on vendoring and on
  licence notices.
- `launcher/about.toml`, `launcher/scripts/notices.sh` and
  `launcher/scripts/release-common.sh` hold the notice and release settings.

## Done when

- The third-party notices include Lua, `mlua`, `mlua-sys` and `lua-src`. A
  check finds the line "Lua.org, PUC-Rio" in the generated file.
- Ravel supplies its own `getrandom` for the GNU/Linux targets, as *Runtime
  and bindings* states. The Linux release builds link at the glibc 2.17
  floor.
- The installation ships `static.lua`, `sample.lua` and `llm.lua` beside the
  Rhai examples. The release manifest names them.
- The release scripts take the example files from the examples directory, so
  they name no language.

## Notes

- `llm.lua` needs `ravel.decide`, which `lua-decision-k38` delivered.
- The release smoke on the target userlands belongs to
  `configuration-parity-k21`.
