# rhai-isolation-scripts-k43

## Goal

Make the smoke, release and example scripts of the launcher name no Rhai. Move
each Rhai case into the Rhai module, or make it a Lua case.

## Context

- `rhai-isolation-check-k42` added the isolation check,
  `launcher/scripts/rhai-isolation.sh`. Its header states the rules. Its
  running log states the split into this leaf and its two siblings.
- `launcher/scripts/rhai-isolation.pending` lists the files that still name
  Rhai. This leaf owns the group under the comment
  `# rhai-isolation-scripts`.
- `launcher/scripts/rhai-module.paths` lists the paths of the module. A new
  file whose path starts with `scripts/rhai-` is in the module.
- A shared script cannot call a Rhai script by name. A Taskfile task can,
  inside a `# rhai-module: begin` region.

## Done when

- No file of the group `# rhai-isolation-scripts` names Rhai, and the group is
  gone from the pending list.
- `task rhai:isolation` passes.
- Each smoke and release check keeps its coverage. A Rhai case that the 2.x
  release must still prove lives in a script of the module.
- `task check` passes, and so do the scripts' own tests:
  `docs:examples:test`, `docs:excerpts:test`, `harness:smoke:test` and
  `release:test`.

## Notes

- `installed-smoke.sh` copies the three `.rhai` examples, and it proves Rhai
  imports, context and params on an installed prefix. That proof is Rhai
  behaviour that 2.x keeps.
- `release-archives.test.sh` lists `share/ravel/examples/*.rhai` in the
  expected archive.
- `installed-pair-smoke.sh` writes a `config.rhai` for the new side of the
  pair. The old side uses `policy.ts`.
- `excerpts.test.sh` takes `examples/static.rhai` as an excerpt source, and
  `examples.test.sh` mutates Rhai pages of `scripts/examples-fixtures/pages/`.
- `native-linux/measure.sh` has a step `rhai-worker` with the filter
  `binary(/^rhai_/) | test(/rhai/)`. The campaign of that script is historical
  evidence, so read its records before you change the step.

## Decisions (running log)

- **A name pattern lets a language module add installed cases.**
  `installed-smoke.sh` runs on each release target, where a Taskfile region
  cannot reach. So it runs every `scripts/*-installed-cases.sh` beside it, for
  each front, as `bash CASES PREFIX FRONT DIR LABEL`. `release-smoke.sh` copies
  those files beside it into each Linux environment. The pattern follows the
  precedent of `example_names`, which takes every file of the examples
  directory. The summary line of the smoke names each case file that ran.
- **The shared installed cases are Lua.** The default entry is now
  `config.lua` with its `require` of `static.lua`. The case of measured reads,
  relative modules and params is now a Lua case. The explicit Lua entry, the
  retired format and the stale context stay.
- **`scripts/rhai-installed-cases.sh` keeps the Rhai proof.** It checks the
  three installed Rhai examples, the default entry `config.rhai` in a home of
  its own, and the Rhai imports, context and params. A Rhai notice has no
  `language` field, so the case does not check one, as before. A prefix
  without `llm.rhai` fails the smoke by name.
- **The archive contract splits by module.** `release-archives.test.sh` names
  the shared entries and the Lua examples, and it accepts another entry only
  as a file of the examples directory. Two mutants fail it: a checkout without
  `static.lua` and a manifest with a stray entry. The new
  `rhai-release-archives.test.sh` names the three Rhai examples, checks the
  staged bytes, and shows its control fail. `task release:test` runs it from
  a Taskfile region.
- **The harness smoke and the pair smoke use Lua.** Each real call proves the
  arguments of a harness run, which no language owns. The Rhai binding of
  `run_harness` keeps its own tests in the module. The book's recipe stays
  Rhai until the book leaf. The pair smoke passed against Ravel 1.1.0.
- **The fixture pages, the examples test and the excerpt test use Lua.** The
  refusal text of a Lua refusal equals the Rhai text, so the claimed outputs
  stayed. An empty `args` of `ravel.run_harness` needs `ravel.array()`.
- **The native Linux campaign runs one step for each worker profile.** Each
  `[profile.<language>-worker]` of `.config/nextest.toml` selects the tests of
  one worker. The Rhai profile, in a module region, keeps the old filter and
  selects the same 254 tests, and the step keeps the name `rhai-worker`. So a
  campaign record reads as before. The new `lua-worker` step selects 93 tests.
  The archived campaign evidence names no step, and the newer evidence counts
  12 steps, so the new step makes 13.
- **A stale excerpt path in the book was repaired inline.** `lua-packaging-k41`
  moved `harness-table.rhai` to `crates/ravel/tests/fixtures/`. Chapter 4 still
  cited the old path, so `docs:excerpts:test` failed. Only the path changed.
- **No adversarial review is cut for this slice.** The change is test and
  release tooling that is easy to reverse. Each new check was seen to fail on
  a mutant. `task check` passed with 812 tests, and `task rhai:isolation`
  passed with 12 files pending for the siblings. `docs:examples:test`,
  `docs:excerpts:test`, `harness:smoke:test`, `release:test`, `task smoke`
  and `task smoke:pair` passed. `task release:smoke` passed on all three
  targets, and each of its four environments ran the Rhai cases through the
  executable and through its link.
