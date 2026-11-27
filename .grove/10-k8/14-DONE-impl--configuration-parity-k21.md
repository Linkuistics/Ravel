# configuration-parity-k21

## Goal

Add the three acceptance checks of Lua routing as Taskfile tasks, and run
them. They are the owner comparison, the build without Rhai and the release
smoke without a separate Lua installation.

## Context

- Root brief, "Test seams".
- The existing Taskfile tasks `release:smoke` and `test:cli`.

## Done when

- A Taskfile task for the owner's machine runs the owner's real `config.rhai`
  and its Lua translation through the command-line seam. It covers every
  configured kind and an unknown kind.
- It compares the program, the arguments, the effort, the provider, the
  Jujutsu workspace grants and the unknown-kind refusal.
- It writes its results outside the repository, and the comparison matches.
- A check builds Ravel without the Rhai module and runs the Lua tests at the
  command-line seam. It passes.
- The release smoke shows that the release binary needs no separate Lua
  installation.

## Notes

- The owner's Lua translation lives in the owner's configuration directory,
  not in the repository. Never publish it or the owner's secrets as a fixture.
- If the translation does not exist yet, write it with the owner's agreement,
  outside the repository.

## Decisions (running log)

- **The owner's translation lives in `~/.config/ravel/lua/config.lua`.** The
  owner chose the subdirectory on 2026-11-27. A `config.lua` beside
  `config.rhai` would refuse each Grove session as `config_conflict` under a
  2.x release with Lua, because Grove passes no `--config`. The comparison
  passes the translation with `--config`. Moving the file up one level later
  switches the owner to Lua.
- **Each route of the translation is a command route.** The owner's Rhai
  script builds the whole argument vector, with the prompt last and no `--`
  before it. A harness route would add `--` before the prompt, so the
  argument vectors would differ. The translation keeps the kinds, the models,
  the efforts, the jj grant, the store refusal and the refusal
  `incomplete_mapping` of an unknown kind.
- **The comparison and the build without Rhai belong to the Rhai module.**
  Both name Rhai, and both lose their purpose when a later major removes
  Rhai. So their scripts match `scripts/rhai-*`, and their Taskfile tasks
  stand in a module region.
- **The build without Rhai runs every test of the `ravel` package outside the
  Rhai module.** A first run passed 557 tests, with 47 ignored tests skipped.
  The filter `binary(/^rhai_/)` excludes the 15 Rhai test binaries, which hold
  195 tests. The runner package does not read the feature, so the check does
  not run its tests again.
- **The release smoke shows two facts on each target.** The dynamic loader of
  the target lists no Lua library for `bin/ravel`, and the list names the C
  library. On Linux, the same listing of the floor image's `rpm` names
  `liblua-5.1`, so the listing is seen to find a Lua library. The installed
  Lua case also returns `_VERSION`, which must be `Lua 5.5`. The CentOS
  userland holds Lua 5.1 and the owner's Mac holds LuaJIT, so the evaluating
  runtime is the embedded one.
- **The comparison runs each kind in four working directories.** They are no
  `.jj`, a primary workspace, a secondary workspace and an empty `.jj/repo`,
  so the records show each jj grant and the store refusal. The configured
  kinds are the union of the Rhai `switch` arms and the keys of the Lua
  `kinds` table. A probe entry reads those keys by requiring the translation
  through a link. So a kind that only one script routes is compared too.
- **A record holds only what a route decides.** It holds the exit status, the
  result, the program, the arguments that a fake saw, the provider, the model,
  the effort and each refusal. It leaves out the language, the versions, the
  digests, the timing, the reads and the reason. The owner's sandbox home
  holds no settings, so skill delivery stays off in both runs.
- **Two controls stop two broken runs from matching.** The unknown kind must
  refuse in both languages, and at least one run must launch a fake. A route
  that resolves outside the fakes fails the comparison.
- **`rhai-parity.test.sh` runs an invented pair, never the owner's files.**
  The matching pair passes. Ten mutants each change one compared field, the
  grant, the store refusal, the unknown refusal or a kind of one half, and
  each fails with the case named. The two controls and the refusals of `OUT`
  fail as well. Four scratch mutants of the comparison itself made the test
  fail: one that always matches, one without each control, and one that reads
  only the Rhai kinds.
- **The build without Rhai also probes the registry.** The default build must
  route a `config.rhai`, which is the control. The build without Rhai must
  refuse it as `config_missing`, naming only `config.lua`, and as
  `config_unreadable` with `--config`. The shared spec gives both codes. The
  build uses `target/no-rhai`, so it never replaces the default build.
- **`task check` runs the comparison test and the build without Rhai.** Both
  stand in the module region of `check`. The build without Rhai adds about
  two minutes: 445 tests passed, with 30 ignored tests skipped.
- **The comparison of the owner's configuration matched.** All 100 cases
  matched: 24 kinds and the unknown kind in four shapes. 144 runs launched a
  fake, which is 24 kinds in three shapes for each language. The results are
  in `~/.local/state/ravel/parity/`.
- **The release smoke passed on all three targets.** `bin/ravel` loads 83
  system libraries on macOS and six on each Linux floor, with no Lua library.
  On Linux, the control found `liblua-5.1.so` for `rpm`. A scratch program
  linked against Homebrew's `libluajit` made the macOS check fail with that
  library named.
- **No adversarial review is cut for this leaf.** The work is scripts, tasks
  and spec sentences, which are easy to reverse. Each check has a control
  that this session saw fail.
