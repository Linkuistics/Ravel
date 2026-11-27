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

## Decisions (running log)

- **The `getrandom` shim lives in the Lua worker.** `lua_worker/seed.rs`
  defines `getrandom` with `#[unsafe(no_mangle)]` for
  `all(target_os = "linux", target_env = "gnu")`. It makes the system call
  directly and returns what glibc's wrapper returns. Without it, the x86_64
  link at the floor failed with `undefined symbol: getrandom`. With it, both
  Linux targets link, and `objdump -T` shows `GLIBC_2.17` as the highest
  version and no imported `getrandom`. A probe built against glibc 2.25 shows
  `getrandom` at `GLIBC_2.25` under the same read, so the instrument works.
- **The Linux build of `config_worker::executable` no longer warns.** Its
  `language` argument serves only the macOS refusal, so the Linux branch
  discards it. `lua-isolation-k40` added the argument, and the warning showed
  only in a Linux build.
- **The `lua-src` clarification names two files.** The crate's `LICENSE`
  keeps the crate author's notice. The notice block at the end of
  `lua-5.5.1/lua.h` gives the copyright of the compiled 5.5.1 source. Each text applies to `lua-src` alone in the notices.
  `mlua-sys` ships no licence file, so it keeps cargo-about's MIT template
  under its name, as before. `mlua` and `luajit-src` keep their own texts.
- **`notices.sh` refuses notices without "Lua.org, PUC-Rio" only when
  `Cargo.lock` holds `lua-src`.** The existing notice fixtures hold no Lua,
  and the line belongs only to a graph with the crate.
- **The notice test builds a second fixture from the locked `lua-src`.** It
  copies the crate's `LICENSE` and `lua.h` from the Cargo registry, so the
  production checksums must match the locked crate. A change inside the
  checksummed text must make the generator refuse and keep the previous
  output. Both mutants fail the test: a guard that never refuses, and an
  `about.toml` without the clarification.
- **The Lua examples keep the purposes of the Rhai examples, in the idiom of
  the Lua contract.** `static.lua` is the starter table of command routes to
  `my-agent-wrapper`, so it needs no settings. It omits `otherwise`, so an
  unlisted kind takes Ravel's own `kind_not_routed`. `sample.lua` wraps each
  starter route in a function that reads `.ravel-choice`, and the careful
  choice lists the starter route as its base. `llm.lua` routes each listed
  kind directly and lets `ravel.decide` route any other kind, with the
  fallback `feature`. The Rhai `llm.rhai` asks the model for every kind. The
  Lua form spends no harness run on a kind that the table lists.
- **`tests/lua_examples.rs` runs the shipped files at the command-line
  seam.** It covers every starter kind, the unlisted kind, each choice and
  refusal of `sample.lua`, and a chosen, a skipped and an unbudgeted decision
  of `llm.lua`.
- **`harness-table.rhai` moved to `crates/ravel/tests/fixtures/`.** It never
  shipped, and the examples directory now holds exactly the shipped
  examples, so the release scripts can take every file in it. Its two test
  users changed their `include_str!` paths. The evidence records under
  `docs/evidence/` keep the old path, because they record earlier revisions.
- **The release takes every file of `crates/ravel/examples/`.**
  `release-common.sh` lists the directory in `example_names`, and both
  `archive_manifest` and `stage_installation` use that list. A directory
  without a file refuses, because that is a broken checkout. The exact
  manifest still names each example when it prints. The independent
  contract in `release-archives.test.sh` keeps the explicit list of six
  examples, so an omission still fails there. A staging mutant that ships
  only the Rhai files fails that test with the three Lua files named.
- **The installed smoke runs the installed `sample.lua`.** It copies
  `sample.lua` and `static.lua` into one directory and passes the copy of
  `sample.lua` with `--config`, so it needs no default entry beside
  `config.rhai`. It checks the exact results, the careful choice and the
  language `lua`, directly and through the relative symlink. A release smoke
  at the floors then runs a Lua evaluation, which `configuration-parity-k21`
  observes on the target userlands.
- **The formula test requires the installed `static.lua`.** A link beside
  the entry admits the installed file. The test route lists
  `starter.kinds.feature` as its base and replaces the program and the
  arguments, so a missing or broken starter fails the test. The asset check
  of `release-formula.test.rb` reads the archive's examples directory.
  `task release:archives` and `task release:formula` passed for all three
  targets and both channels.
- **The spec sentence about the archives names the runtime.** *Runtime and
  bindings* said that "the archives gain no file", which the Lua examples
  made false. It now says that the runtime adds no file to the archives.
  *Installed layout and delivery* names `crates/ravel/examples/` as the
  directory that the release scripts take whole. The lesson is L101 in
  `docs/documentation-lessons.md`.
- **No adversarial review is cut for this leaf.** Each change is easy to
  reverse, and a check with a control that was seen to fail guards each one:
  the symbol read of the Linux binaries, the two notice mutants and the
  staging mutant. The book quotes the Rhai examples in chapter 4, and the
  book leaf owns that chapter.
