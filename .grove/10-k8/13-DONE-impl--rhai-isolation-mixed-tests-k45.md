# rhai-isolation-mixed-tests-k45

## Goal

Make the mixed integration tests and their support module name no Rhai. Then
finish the isolation: delete the pending list, so that the check lists only
the registry, the documentation and the changelog.

## Context

- `rhai-isolation-check-k42` added the isolation check and the pending list.
  This leaf owns the group `# rhai-isolation-mixed-tests` of
  `launcher/scripts/rhai-isolation.pending`, and the final acceptance of the
  original leaf.
- The files are `tests/cli.rs`, `tests/config_diagnostics.rs`,
  `tests/hostile.rs`, `tests/skills_bounds.rs`, `tests/skills_default.rs`,
  `tests/skills_launch.rs`, `tests/skills_lifetime.rs` and
  `tests/support/mod.rs`, under `launcher/crates/ravel/`.
- `tests/rhai_coexistence.rs` shows the pattern of a moved Rhai case: k42
  moved the conflict test of both default entries there from
  `lua_routing.rs`.

## Done when

- A Taskfile task lists every file outside the Rhai module that names Rhai.
  Only the registry, the documentation and the changelog appear, and the
  check passes.
- `scripts/rhai-isolation.pending` is gone, with its support in
  `rhai-isolation.sh` and its cases in `rhai-isolation.test.sh`. The
  positive control still fails when the module is missing from the scan.
- The shared acceptance coverage of the mixed tests remains. A Rhai case moves
  into a Rhai test, or it becomes a Lua case.
- The Rhai tests pass unchanged with the feature on, and `task check` passes.

## Notes

- `tests/support/mod.rs` declares `pub mod rhai;`, and the Rhai tests import
  `support::rhai::…`. A shared declaration names Rhai, so the Rhai tests need
  another way to reach their helpers. Keep each assertion of a Rhai test as it
  is.
- `tests/cli.rs` uses `rhai::gone`. `support::gone` is the shared form.
- The hostile tests run an endless loop to the Rhai operations bound, which
  is why `Cargo.toml` optimises the `rhai` package in a module region.
- The build without Rhai and its Lua tests belong to
  `configuration-parity-k21`, which follows this leaf.

## Decisions (running log)

- **Run every launcher command through `mise exec --`.** The session shell
  again held `RUSTUP_TOOLCHAIN=1.100.0`, as in k44, and `launcher/mise.toml`
  pins 1.99.1. The baseline of the seven mixed binaries passed on 1.99.1: 62
  tests and one skip, the ignored PTY role of `cli.rs`.
- **A Rhai test declares `support/rhai.rs` as its support module.** That file
  loads `mod.rs` as a private module, re-exports all of it and adds the Rhai
  helpers as `support::rhai`. So `tests/support/mod.rs` names no Rhai, and
  each Rhai test keeps its imports and its assertions. Only its `mod support;`
  line gains a `#[path]` attribute. rustfmt indented the helpers, and the
  lines inside their raw strings kept their columns.
- **A case that proves a shared property becomes a Lua case.** A case that
  proves a Rhai property moves unchanged into a Rhai test. Examples of Rhai
  properties are the schema versions 3 and 4, a `.rhai` fixture and the
  `config stderr:` lines of `debug`. The Lua contract has no write to
  standard error. So where a case proves both, the Lua case keeps the shared
  part, and the Rhai case moves as well.
- **`hostile.rs` moves whole to `rhai_hostile.rs`.** Each of its cases
  attacks the Rhai engine or its imports. A new Lua `hostile.rs` covers the
  shared properties among them. They are ambient startup files, runtime
  environment variables, imports beside the entry, an ambient `package.json`
  that never yields, and a diagnostic flood.
- **The Rhai upgrade proof names every `rhai_*` target again.** The proof
  fails when a `rhai_*.rs` file is missing from its list, and k42 added
  `rhai_coexistence.rs` without naming it. This leaf adds that target with its
  own new targets. It is a repair of k42's step, not a repetition.
- **Four cases move unchanged into two new Rhai files.** `rhai_diagnostics.rs`
  takes the refusal case and the stream-prefix case of `config_diagnostics`.
  No other Rhai test asserts the location `config.load_context` or the
  `config stderr:` line. `rhai_skills.rs` takes schema 3 and 4 with sources
  and the harness-table example with its `.rhai` fixture. Each moved body is
  byte-identical to its original, and the Lua cases of the same files stay.
- **A Lua case asserts the Lua form where the languages differ.** A loader
  refusal gives the location `load_context`, the field path of the table, as
  every Lua report does. No spec pins either form. The Lua recording fake
  keeps its record in `TMPDIR`, so the clean-up check counts only `ravel-`
  files, as the skills tests do.
- **A Lua wait uses the clock of `ravel.remaining`.** The cleanup-fault cases
  of `cli.rs` waited with Rhai `sleep(1)` between reads of the release file.
  The Lua body waits about 20 ms on `ravel.remaining().ms` between reads, so
  its 256 measured reads cover several seconds. A wait to the deadline or to a
  signal uses the pattern that never yields, as k44 decided.
- **The Lua worker gave `load_context` and the route functions one request
  table.** The converted case of `skills_launch` failed: a change that the
  loader made to `request.originalPrompt` and to `request.skills` reached the
  route function. The skill discovery spec requires a copy for each, in
  *Evaluation order and reads*. The repair in `lua_worker/engine.rs` builds a
  second record for the route functions. The Lua spec now states the rule.
  It is a bounded repair of `lua-routing-k20`, done inline because this
  leaf's acceptance needs the case. The case failed before the repair and
  passes after it.
- **A Lua notice shows the original prompt when a route copies it.** The Lua
  notice lists the arguments of a command route, and a Rhai notice lists
  none. Lua has a marker for the prepared prompt but none for the original
  one. So a route that delivers the original prompt puts caller bytes in the
  notice. The skill contract design owns two rules: "the original and the
  prepared prompts stay distinct" and "ordinary logs show no prompt body". So
  a note in `skill-contract-k22` hands the question there. The Lua delivery case
  compares the original prompt inside the script instead.
- **The pending list and its support are gone.** The check lists only the
  registry, the documentation and the changelog: 217 files outside the module,
  and the content of 41 module files names Rhai. Its test replaces the two
  pending cases with a mixed test that names Rhai and fails. A scratch mutant
  that removed each positive control failed that test with the named reason.
- **A shared file does not point into the Rhai module.** The first Lua
  comments named `rhai_diagnostics` and `rhai_skills`, and the check failed
  on them. The Rhai files now carry the pointer to the Lua files instead.
  L104 records the lesson.
- **The suites pass case by case.** All 62 baseline cases of the seven mixed
  binaries exist by name after the move. The upgrade proof passed with 14
  engine targets and 15 hostile classes. `task check` passed with 820 tests,
  which is the 812 of k44 plus the six Lua hostile cases and the two Rhai
  cases of `rhai_diagnostics`. The twelve existing Rhai tests changed only by
  their `#[path]` line, and `rhai_config.rs` also by one comment.
- **No adversarial review is cut for this slice.** The tests and scripts are
  easy to reverse, and each moved Rhai body is byte-identical. The one product
  change is two lines in the Lua engine, and this session saw its case fail
  before it.
