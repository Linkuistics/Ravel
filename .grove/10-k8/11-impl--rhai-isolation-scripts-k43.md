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
