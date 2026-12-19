# Skill discovery design evidence

The [specification](specs/skill-discovery.md) states the proposed directory
contract of the `skill-directory-delivery` line. This record gives the source
observations behind it, the exact base of the line, the stage handoff and the
checks of these documents. It also records the
[handoff of the local stage](#local-stage-record), the
[withdrawal of Git acquisition](#withdrawal-of-git-acquisition) and the
[local-sources stage record](#local-sources-stage-record). The design session read
Ravel source at `main` and changed no product code. The decision records own the decisions, and this
record adds no second decision register.

## Base of the line

Observed on 2026-11-02 through `jj git fetch` and local reads.

| Subject | Observation |
| --- | --- |
| Ravel `main` | Local `main` and `main@origin` are both `24a545236185b0910ba6117fe8f9e8b2e2c8a748`. The fetch reported no change. |
| Upstream changes | None after Grove's `coordinated-ravel-release-k36` observed the same commit. |
| Release-channel contract | `80e382223129`, `c94741960df5` and `2a77ffbda3b2` sit above `main` on the local bookmark `coordinated-release-design`. Nobody pushed them. |
| Historical directory design | `b68af6e4`, `66aaec06`, `4c16f8e0` and `b93bb927` sit on the v1.1.0 release commit `2095cbd8`, not on `main`. They supply intent, not the TypeScript runtime, schema or version assignments. |
| This line | The bookmark `skill-directory-delivery` sits on `2a77ffbda3b2`, so it carries the channel contract unchanged. The design commit is its first commit above that. Grove's task records its exact identity. |
| Other workstream | This session edited neither the `Ravel.gh-issue-2` workspace nor the `.grove/` tree that `main` carries. |

## Source observations at `main`

| Observation | Source | Consequence for the design |
| --- | --- | --- |
| `run` checks `RAVEL_CONFIG_RUN`. `choice::prepare` then reads the settings, the inputs and the entry. Confinement follows, and `choose_prepared` then launches the worker | `crates/ravel/src/run.rs`, `run`. `crates/ravel/src/choice.rs`, `prepare` | Resolution belongs at the end of `prepare`, before confinement and before the worker |
| The Ravel CLI sends `kind`, `prompt`, `cwd`, `params` and the optional `taskFile`, `taskId` and `context`. The worker adds `schemaVersion` and `limits` | `choice.rs`, `rhai_request`. `crates/ravel/src/rhai_worker/engine.rs`, `request_map` | Schema 4 adds `originalPrompt` and `skills` in both halves |
| `load_context` receives a clone of the request map, and `select` receives the map in its own scope | `engine.rs`, `run` and `load_context` | Each phase receives a copy, so a change in the loader cannot reach `select` |
| The evaluate frame carries `entry`, `source`, `request`, `bounds` and `selectContext`. With a caller context, the context is in `request.context` and again in `selectContext` | `crates/ravel/src/rhai_worker/serve.rs`, `serve`. `choice.rs`, `evaluate_and_resolve_rhai` | The derived frame bound counts the context twice |
| `FRONT_FRAME_BYTES` is the larger of 2 × 8 MiB + 1 MiB and the 19 MiB harness reply. An evaluate frame over it fails its write as a conversation failure | `crates/ravel/src/frame.rs`. `serve.rs`, `write_body` | At `main`, an 8 MiB context and a 1 MiB prompt of escaped characters can pass that bound. This is a derivation from the source, not a measurement. The line derives a new bound and refuses an oversized frame as caller input |
| The worker checks its result against `messageBytes` and reports `message_too_large` | `crates/ravel/src/rhai_worker/role.rs`, `bounded` | The script-result bound stays 1 MiB |
| The settings keys are `timeoutMs`, `contextBytes`, `configEnv`, `harnesses` and `budgets`. An unknown key refuses as `settings_invalid`, stage `cli`, exit 2. The parser reads a JSON map, which keeps one value of a repeated member | `crates/ravel/src/settings.rs`, `Settings::read` | `skills` joins the keys. Detection of repeated members is new work |
| Ravel 1.1.0 accepts `timeoutMs`, `contextBytes` and `policyEnv`. Any other key refuses as `settings_invalid`, `Stage::Cli`, exit 2 | `settings.rs` at `2095cbd8` | The exact 1.1 behaviour that the owner-delivery design asks for |
| A cancellation before evaluation settles as `session_cancelled`, stage `exec` | `run.rs`, `settle` | Resolution has its own code, so that the stage names the phase |
| The prompt bound is 1 MiB, the task ID bound is 1,024 bytes and the parameter bound is 64 KiB. A prompt with NUL refuses | `crates/ravel/src/inputs.rs` | The inputs of the frame derivation |
| The smoke script links `Library/Keychains` on macOS, the whole `.claude` on Linux and the whole `.codex` for Codex | `scripts/harness-smoke.sh`, `link_store` | The smoke tasks adopt the narrower sandbox home |
| `LAUNCH_CONTROLS` holds six names, and `CLAUDE_CONFIG_DIR` is not one of them. The `sandboxed` function of the smoke script removes only four credential names and two Ravel names | `crates/ravel/src/environment.rs`. `crates/ravel/src/rhai_worker/harness.rs`, `execute`. `scripts/harness-smoke.sh`, `sandboxed` | An inherited Claude Code override reaches the harness. The sandbox wrapper must control it |
| `read_frame` takes its bound as an argument, and its unit test refuses a 16-byte frame at a bound of 15 | `crates/ravel/src/frame.rs` | The new check can receive its limit in the same way. A unit test can then cross a known frame size by one byte |
| `context::deliver` measures the compact encoding of the caller's document before the evaluate frame, also when the script has a `load_context`. A caller document cannot hold `measured`, so that encoding includes every caller member | `choice.rs`, `evaluate_and_resolve_rhai`. `crates/ravel/src/context.rs`, `deliver` | `request.context` encodes to at most the context budget, as the frame derivation assumes |
| `--kind` and `--task-file` are command-line arguments. The working directory comes from the process | `crates/ravel/src/cli.rs`. `crates/ravel/src/inputs.rs` | The argument limit of the platform bounds the kind and the task-file path. The [frame-bound platforms](#frame-bound-platforms) show that the platform does not bound the working directory at these sizes |
| `llm.rhai` sends `request.prompt` to a classifier in `stdin` | `crates/ravel/examples/llm.rhai` | Under schema 4, the example reads `originalPrompt` |
| `docs:result-job` uses port 8774, and `docs:rhai-configuration` uses port 8776 | `Taskfile.yml` | The skill views use port 8778 |
| Book chapter 10 lists TypeScript check stages, such as `worker-types`, that `scripts/check.sh` no longer runs | `docs/book/src/10-develop-ravel.md`, `scripts/check.sh` | The Rhai book work is unfinished. This line does not assume that it is complete |

The design session read these files at `main` through `jj file show` and in the
new workspace. The review integration read the source of four added rows in
this workspace, whose source matches `main`. Neither session used a
knowledge-graph result, so this record makes no claim of graph completeness. The positions above name functions, not line numbers,
because the line will move them.

## Harness observations

The review integration read the Claude Code
[environment reference](https://code.claude.com/docs/en/env-vars),
[authentication page](https://code.claude.com/docs/en/authentication#credential-management)
and [skills page](https://code.claude.com/docs/en/skills) on 2026-11-02. These
pages describe the published interface. No harness trial measured them.

| Observation | Consequence for the sandbox home |
| --- | --- |
| `CLAUDE_CONFIG_DIR` replaces `~/.claude`. Settings, session history and plugins move with it | An inherited value can expose a real configuration |
| With `CLAUDE_CONFIG_DIR`, the sign-in file moves under that directory. The macOS Keychain entry is keyed to that directory | A default-path sign-in link need not supply the account of an override. A sandbox value would move the sign-in away from the link |
| `CLAUDE_CODE_PLUGIN_CACHE_DIR` sets the plugins root. `CLAUDE_CODE_PLUGIN_DIRS` loads plugin directories. `CLAUDE_CODE_PLUGIN_SEED_DIR` adds seed directories | Each inherited value can expose real plugins and their skills |
| A terminal session with a claude.ai sign-in downloads the account's skills into `~/.claude/skills/synced/` | The sandbox `.claude` receives these platform-managed skills |
| On macOS, Claude Code writes `~/.claude/.credentials.json` when the Keychain refuses the write | The sandbox links the keychain only. The sign-in check of the run then fails, and the owner moves the sign-in back to the Keychain |

The local stage checks the installed Claude Code against these rows before it
changes the smoke script. A published page is not a measurement of that build.

### Measured by the local stage

`ravel-smoke-sandbox-home-k60` measured these facts on 2026-11-02, before it
changed the smoke script. It read the minified source in each binary, and it
ran `auth status` or `login status`, which make no model call.

| Harness and platform | Build |
| --- | --- |
| Claude Code 2.1.316, aarch64 macOS, Darwin 27.0.0 | Native install, binary SHA-256 `64c327e92b2c5e0f78c0a980c5a518121e1f0d140ca771ca5dd4488d1a2dcb3f` |
| Claude Code 2.1.316, aarch64 GNU/Linux, a container from `ravel-native-linux:arm64`, kernel 7.0.14-linuxkit | The official installer, binary SHA-256 `55cdb8e162d190432696ea54010e0fca2e18d06fa7a7127fd563b9ffd4f22624` |
| Codex 0.166.0, aarch64 macOS | Homebrew |

The Linux sign-in path is `.claude/.credentials.json`. The source joins
`.credentials.json` to the store directory. The store directory is
`CLAUDE_SECURESTORAGE_CONFIG_DIR` when that variable is set, and otherwise the
configuration directory. With a fake token, `auth status` reports a claude.ai
sign-in for a regular file in the default location. It reports the same for a
sandbox `.claude/.credentials.json` that links to that file, and for the file
under `CLAUDE_CONFIG_DIR`. When `CLAUDE_CONFIG_DIR` names a directory without
the file, it reports no sign-in.

Each row of the table above holds for 2.1.316:

| Row | Measurement |
| --- | --- |
| `CLAUDE_CONFIG_DIR` replaces `~/.claude` | `auth status` reports that directory as `configDirectory` on both platforms |
| The sign-in moves with `CLAUDE_CONFIG_DIR` | Linux: the file moves, as above. macOS: the Keychain service is `Claude Code-credentials`, with a suffix of eight hexadecimal digits of the SHA-256 of the directory when the variable is set. With the Keychain link and the variable, `auth status` reports no sign-in |
| Three plugin variables | The source reads `CLAUDE_CODE_PLUGIN_CACHE_DIR` as the plugins root, `CLAUDE_CODE_PLUGIN_DIRS` as plugin directories and `CLAUDE_CODE_PLUGIN_SEED_DIR` as a list of seed directories |
| Account skills in `skills/synced` | The source names the directory `synced` and marks those skills `syncedSkills`. This stage ran no claude.ai session in a sandbox, so it did not see the download |
| macOS writes `.credentials.json` when the Keychain refuses | The macOS store is a Keychain store with a plaintext fallback. It reads `.credentials.json` in the configuration directory when the Keychain holds no item |

Three more facts change or qualify the sandbox home:

- `CLAUDE_SECURESTORAGE_CONFIG_DIR` moves only the sign-in store on both
  platforms. With it set to a real `.claude` and an empty home, `auth status`
  reports a sign-in. The published environment reference does not list it.
  The smoke run refuses it with the other four names.
- The Linux binary also holds a second store reader. It opens the file with
  `O_NOFOLLOW` and treats a link as the state `refused-symlink`, which reads
  as no sign-in. A gate that the minified source does not name selects it.
  `auth status` in 2.1.316 accepts the link. A later build that selects this
  reader would refuse the Linux sign-in link, and the smoke run would fail at
  its sign-in check.
- Codex 0.166.0 reports a ChatGPT sign-in when `CODEX_HOME` names a sandbox
  `.codex` that holds only a link to the real `auth.json`. It writes `tmp/`
  beside the link and leaves the link in place.

Token variables such as `CLAUDE_CODE_OAUTH_TOKEN`, and the host-gateway file
`CLAUDE_CODE_HOST_CREDS_FILE`, are other sign-in routes. They move no
configuration, and the smoke run neither refuses nor removes them. This stage
made no real call on Linux, because the owner has no Linux sign-in.

## Frame-bound platforms

The local stage `ravel-schema-four-k53` measured these limits on 2026-11-02.
A probe program found the largest single argument that `exec` admits. It then
entered 2,344 nested directories, one level at a time, and read the working
directory with the `current_dir` function of Rust. Each directory name was 255
bytes of U+0001, the byte that JSON escapes to six bytes.

The request of test 1 fills every public bound with that byte, with delivery
disabled. Its evaluate frame encodes to 36,048,481 bytes. The refused frame of
test 3 encodes to 39,648,476 bytes. Its kind encodes to 3,600,002 bytes, and
the kind `"check"` of test 1 encodes to 7 bytes.

The request of test 1 thus has 2,492,831 bytes of room under the frame bound.
Short parameters can encode to at most 393,216 bytes more than its one long
parameter. Every request within the public bounds therefore has at least
2,099,615 bytes of room.

| Platform | Largest single argument | Working directory read | Test 3, long kind | Variant, deep working directory |
| --- | --- | --- | --- | --- |
| aarch64 macOS, Darwin 27.0.0, `kern.argmax` 1,048,576 | 1,039,252 bytes | 600,218 bytes | Runs and passes. A kind of 600,000 bytes encodes to 3,600,002 bytes | Runs and passes |
| aarch64 GNU/Linux, Docker image `ravel-native-linux:arm64`, kernel 7.0.14-linuxkit, 4 KiB pages, glibc 2.43 | 131,071 bytes | 600,073 bytes | Cannot run. A kind encodes to at most 786,428 bytes, and a task-file path to about as much. Together they stay under the room of 2,099,615 bytes | Runs and passes |
| x86-64 GNU/Linux | Not measured. The Rust toolchain of the emulated image stopped with a segmentation fault under QEMU | Not measured | Cannot run, by derivation. Linux limits one argument to 32 pages, which is 131,072 bytes with the NUL at the 4 KiB pages of x86-64 | Not run |

The two macOS fixtures are compiled only on macOS. The arm64 Linux run used
`cargo nextest run --locked -p ravel --test rhai_request` in the image above,
and all seven tests that Linux compiles passed. Test 2, the unit test of the
check at a reduced limit, runs on every platform.

The x86-64 row is a derivation, not a measurement. The frame check is the same
code on each platform, so only the platform limits differ. An aarch64 Linux
kernel with 64 KiB pages admits one argument of 2 MiB. Test 3 could then run
there, but no such kernel was measured.

## Records

The record `skill-preparation-precedes-evaluation`, now
[the configuration script selects skills](adr/the-configuration-script-selects-skills.md),
replaces the historical record `skill-preparation-precedes-policy`. It adds the
refusal of schema 3 with delivery disabled.
[Skill resources outlive sessions](adr/skill-resources-outlive-sessions.md)
keeps its decision in the vocabulary of `main`.
[Ravel supervises the session](adr/ravel-supervises-the-session.md) gains the
delegate residue and the one persistence surface. The
[configuration evaluation specification](specs/configuration-evaluation.md)
gains schema 4, the `skills` settings key, the frame bounds and the sandbox
home. The [session execution specification](specs/session-execution.md) links
to the new rules.

[Skill sources are local directories](adr/skill-sources-are-local-directories.md)
records the later withdrawal of Git acquisition.

## Feature line and stage handoff

This grove is the one executor of the Ravel release and of the owner cutover.
Grove's `docs/specs/coordinated-release.md` records that ownership. The rules
below are the integration contract for the Ravel owner. They bind before any
implementation.

1. The bookmark `skill-directory-delivery` holds the line. Its base is `main`
   `24a545236185`, through the channel contract `2a77ffbda3b2`.
2. The local stage, Grove's `ravel-local-delivery-k23`, rebases the line onto
   the current `main` at entry. It reconciles upstream changes, runs the
   affected checks again and records its exact base and output commits.
3. The local stage implements schema 4, the `skills` settings object, local
   capture, publication, the descriptor and prompt preparation. It also
   implements `RAVEL_SKILL_DIRECTORIES`, the read grants, the frame bound and
   its check, `skills resolve`, the notice member, the stage and the codes. The
   check receives its limit as an argument, for the three frame-bound tests.
   The stage moves the smoke tasks to the narrow sandbox home. That home
   refuses the inherited Claude Code location variables, and fake-harness
   controls prove each refusal. The stage migrates the examples, the book and
   the changelog with that behaviour.
4. The local build refuses a valid Git source before configuration evaluation.
   The remedy names the pinned stage. The refusal has no stable public code,
   and it is not `settings_invalid`. This refusal is temporary.
5. The owner withdrew the pinned stage, `ravel-pinned-delivery-k25`. Ravel
   reads local sources only, and its formula declares no Git. The next
   implementation stage rebases at entry in the same way. It replaces the
   temporary refusal and its fixture, as the
   [implementation handoff](#implementation-handoff) lists. Grove's
   `ravel-local-sources-k90` did this work, and the
   [local-sources stage record](#local-sources-stage-record) gives its build.
6. Grove's `common-loading-acceptance-k29` runs the actual harness trials in
   sandbox homes. Rollout, under Grove's `discovery-rollout-k6`, owns the final
   rebase, the full checks, the landing on `main` and the 2.0.0 release
   through `ravel@2`.
7. The line stays off `main` and unpublished through acceptance. No incomplete
   build enters a release. No session edits the `Ravel.gh-issue-2` workspace or
   its task tree.

Each stage runs the Ravel tasks that its change touches. `task setup` installs
the book tools first.

The tasks are `task check`, `task test:cli`, `task smoke`
and `task install PREFIX=<prefix>`. The book tasks are `task docs:book:build`,
`task docs:examples:test`, `task docs:excerpts:test`, `task docs:figures:test`,
`task docs:ste:test`, `task docs:breaks:test` and `task book:integrity`. The
release preparation tasks are `task release:test`, `task release:formula` and
`task release:smoke`. `task harness:smoke:test` checks the smoke script. The
opt-in `task harness:smoke:claude` and `task harness:smoke:codex` spend
subscription usage.

The local stage establishes two facts before it changes the smoke script and
the frame tests. First, it reads the installed Claude Code on Linux to
establish the sign-in path `.claude/.credentials.json` before it links it.
[Measured by the local stage](#measured-by-the-local-stage) records the result
of `ravel-smoke-sandbox-home-k60`.
Second, it establishes on which release platforms a request can pass the
frame bound. It records each platform where no request can pass it. The
[frame-bound platforms](#frame-bound-platforms) record the result of
`ravel-schema-four-k53`.

## Local stage record

Grove's `ravel-local-handoff-k61` closed the local stage on 2026-11-02. The next
implementation stage used this build as its base. Nobody pushed the line, and
no release consumes it.

| Subject | Record |
| --- | --- |
| Base | Local `main` and `main@origin` are both `24a545236185b0910ba6117fe8f9e8b2e2c8a748`. `jj git fetch` reported no change, so the line needed no rebase |
| Build commit | `6436e66fdb308e1c06ee683b6e1b7bc341fabe8b`, with the parent `bc737938a72e`. Every check below ran on this commit, with an empty working copy |
| Output commit | The child of the build commit. It changes only this record. Grove's task record and the brief of `ravel-pinned-delivery-k25` name its identity |
| Build identity | `2ee59f33657690da4facfb7d055527cd3fd12268494dc03bb48e7c0e954bf312`, from the routing notice of the directory launch. It digests the Rust sources, the manifest, the build script and the lockfile, so the output commit has the same identity |
| Version output | `ravel 1.1.0`. The manifest keeps that version until the cut of the release |
| Toolchain | Rust 1.99.1, `rustc` commit `58cf8f9c3` of 2026-10-13, from `rust-toolchain.toml`. Cargo 1.99.1. Rhai 1.27.0. The SHA-256 of `Cargo.lock` is `a06e97c65ecca6d1490180467621834d4cd1c4a7d7fcffb142d4c86566e07266` |
| Platform | aarch64 macOS 27.0.1, build 26A434, Darwin 27.0.0, host target `aarch64-apple-darwin` |
| Installed executable | `task install PREFIX=<temporary prefix>`, outside the real home. The SHA-256 of `bin/ravel` is `456c0bb270ef161dd421e05a86fc7130f63f47a2ef8b43fe3df00c633f703fd0`. The tree digest of `task smoke:pair` for the prefix is `75ce73757643abfecf83d20635512d4343456ec810b729f71658f3974d404a6d`. An earlier installation from the same sources gave the same tree digest |

| Check on the build commit | Result |
| --- | --- |
| `task check` | Exit 0. 727 of 727 run tests passed, and 48 were skipped |
| `task test:cli` | Exit 0. 14 of 14 run tests passed, and 1 was skipped |
| `task harness:smoke:test` | Exit 0 |
| The seven book tasks | Each exits 0. `task docs:excerpts:test` killed 24 of 24 mutants |
| `task test:native-linux PLATFORM=arm64` | Exit 0, with `failed=0`. 720 of 720 run tests passed, and 48 were skipped. The image is `ravel-native-linux:arm64`, Ubuntu 26.04.1 with glibc 2.43, on kernel 7.0.14-linuxkit. No amd64 run occurred |
| `task install` | Exit 0. The installed smoke passed through the executable and through a relative link, each run with its own empty home under `env -i` |
| `task smoke:pair` | Exit 0, as described below |

The pair smoke ran the Homebrew release at `/opt/homebrew/Cellar/ravel/1.1.0`
beside the installed feature build. The SHA-256 of its `bin/ravel` is
`c52f990b2059c8bbe8efba10a741d3a0311000ac1712d71e882638f54c3ac1ed`. Its worker
reported the build identity `fa130cc262cfb22541798debe937ecd9e81488ebef494d873d377978808c9d9c`
and Bun 1.4.2.

- The 1.1.0 release made a native-only launch under one temporary home. Its
  fake program received the caller prompt byte for byte and no
  `RAVEL_SKILL_DIRECTORIES`. It sent its result through the 1.1.0
  executable.
- The feature build made a directory launch under a second temporary home.
  Its fake program received the preamble with the caller bytes. It read the
  mandatory file at its retained path under that home, and
  `RAVEL_SKILL_DIRECTORIES` named the retained descriptor.
- Each fake program wrote a marker and waited for the marker of the other, so
  the two sessions overlapped.
- A settings file with `skills` under the first home made 1.1.0 refuse as
  `settings_invalid`, exit 2, before it launched its fake program.
- `sandbox-exec` denied both runs each read and write in the real home.
- The tree digests of the 1.1.0 installation, the feature installation and the
  real `~/.config/ravel` were the same before and after. The real
  `~/.cache/ravel` was absent before and after. The 1.1.0 tree digest is
  `ca5e9de82b220caf7973c10adc718e7225d07df0cb20903abca52ccdf621d796`.

Five mutated copies of the script each failed with the expected message. A
guard without its deny rule failed the guard control. A directory launch with
the real home failed, because the guard hid the real configuration. A file
added to the feature prefix failed the digest comparison. A settings file
without `skills` failed the refusal check. A script that passed
`originalPrompt` failed the preamble check.

The pair smoke runs on macOS only, because its guard uses `sandbox-exec`.
This stage ran no installed release of 1.1.0 on Linux. The local build refuses
every Git source, so it needs no Git executable.

## Withdrawal of Git acquisition

Grove's `ravel-git-acquire-k70` implemented online exact Git acquisition on
this line as commit `1898dc8603a0`. Grove's review `ravel-git-acquire-k76`
reported six findings against it. During the integration
`ravel-git-acquire-k77` on 2026-11-02, the owner withdrew Git acquisition from
Ravel. Their words: "The process of 'installing' skills and keeping them up to
date should not be part of Ravel."
[Skill sources are local directories](adr/skill-sources-are-local-directories.md)
records the decision.

The integration reproduced each finding before the decision. A scratch probe
ran each counterexample with an isolated `HOME`, against Apple Git 2.54 and
Homebrew Git 2.56. Both versions behaved the same.

| Finding | Reproduced behaviour |
| --- | --- |
| F1 | Git fetched a protected bare repository through four local routes. One is a percent-encoded `file://` locator. Another is a missing path beside a link with the suffix `.git`. The others are a directory whose `.git` file names the repository, and an HTTPS locator that a global `insteadOf` rule rewrites |
| F2 | The locator parser admitted a query and a fragment, and its refusal showed the complete URL |
| F3 | A global `protocol.ext.allow=always` with a rewrite to `ext::` ran the helper |
| F4 | A global `fetch.bundleURI` imported the pinned commit from a bundle when the configured repository did not hold it |
| F5 | Git removes `GIT_CONFIG_PARAMETERS` before it runs a local `upload-pack`. No setting that Ravel passed on the command line reached that server side |
| F6 | Protocol 0 reports an object-format mismatch as "Server does not support this repository's object format", and Ravel gave the transport remedy |

The integration applied none of its partial repairs. The removal of the Git path
resolves all six findings, because no Git child remains. A jj backout of
`1898dc8603a0` is commit `c2e24d371db2`. Its tree equals the local stage output
`1d50dae5d29e`, so the checks of the [local stage record](#local-stage-record)
cover it. Ravel `main` stays at `24a545236185`.

### Implementation handoff

The specification states the permanent outcome of a Git record. The next
implementation stage changed the build to match it, as the
[local-sources stage record](#local-sources-stage-record) shows. The list
below is the work that it did:

1. Make `type` accept only `local`, and check it before the other fields of a
   record.
2. Refuse any other value as `settings_invalid`, exit 2, at
   `skills.sources[N].type`, with the checkout remedy.
3. Remove the Git record parser, its locator check, the Git source origin and
   their unit tests.
4. Remove each branch that reads a Git record, such as the notice `revision`
   member and an unreachable Git branch.
5. Remove `refuse_git`, its internal code `skill_git_unsupported` and the
   launch fixture of that refusal.
6. Add the fixtures of the "Local sources only" acceptance case at both public
   boundaries.
7. Make the public tamper test check the remedy of `skill_cache_corrupt`.
8. Remove the Git parts of the book and of `CHANGELOG.md`.
9. Remove the pinned-stage notes in code comments and tests.

## Local-sources stage record

Grove's `ravel-local-sources-k90` changed the build to the local-source
contract on 2026-11-03. Grove's dual-Ravel stage uses this build as its
directory build. Nobody pushed the line, and no release consumes it.

| Subject | Record |
| --- | --- |
| Base | Local `main` and `main@origin` are both `24a545236185b0910ba6117fe8f9e8b2e2c8a748`. `jj git fetch` reported no change, so the line needed no rebase. The stage worked above `7a894c782037`, the narrowing of Grove's `ravel-local-sources-k78` |
| Build commit | `78332fcc367d7f28d04c3de10361b687bbf89319`, with the parent `7a894c782037`. Every check below ran on this commit, with an empty working copy |
| Output commit | The child of the build commit. It changes only this record. Grove's task record names its identity |
| Build identity | `9feb86b7982a3920f738b96ffd2d6e6bc1744d6345b87451196e9299721fb234`, from the routing notice of the directory launch in `task smoke:pair`. The output commit changes no input of the identity, so it has the same identity |
| Version output | `ravel 1.1.0`. The manifest keeps that version until the cut of the release |
| Toolchain | Rust 1.99.1, `rustc` commit `58cf8f9c3` of 2026-10-13. The SHA-256 of `Cargo.lock` is `a06e97c65ecca6d1490180467621834d4cd1c4a7d7fcffb142d4c86566e07266`, the same as at the local stage |
| Platform | aarch64 macOS 27.0.1, build 26A434, Darwin 27.0.0 |
| Installed executable | `task install PREFIX=<temporary prefix>`, outside the real home. The SHA-256 of `bin/ravel` is `151635d25169e6a76c7eed0a1de64af661b3d77554c9bbef88ab85a59afb823d`. The tree digest of `task smoke:pair` for the prefix is `c0682c0f891e66225c1f0ffce81fad6713d6fb029292d11e8b920fbe90deadf8` |

| Check on the build commit | Result |
| --- | --- |
| `task check` | Exit 0. 728 of 728 run tests passed, and 48 were skipped |
| `task test:cli` | Exit 0. 14 of 14 run tests passed, and 1 was skipped |
| `task harness:smoke:test` | Exit 0 |
| The seven book tasks | Each exits 0. `task docs:excerpts:test` killed 24 of 24 mutants |
| `task test:native-linux PLATFORM=arm64` | Exit 0, with `failed=0` and unchanged subjects. 721 of 721 run tests passed, and 48 were skipped. The image is `ravel-native-linux:arm64`, Ubuntu 26.04.1, on kernel 7.0.14-linuxkit. The new fixtures ran with the Git of the image. No amd64 run occurred |
| `task install` | Exit 0. The installed smoke passed through the executable and through a relative link |
| `task smoke:pair` | Exit 0, against the Homebrew release at `/opt/homebrew/Cellar/ravel/1.1.0`. The two launches overlapped, each under its own home. The 1.1.0 release refused the `skills` settings with status 2. The tree digests of the 1.1.0 installation, the feature installation and the real `~/.config/ravel` were the same before and after. The real `~/.cache/ravel` was absent before and after |

The build now refuses a missing `type`, or any value other than `local`, as
`settings_invalid`, stage `cli`, exit 2, at `skills.sources[N].type`. Ravel
reads `type` first, and it checks no other field of that record. The remedy
says that `type` is `local`, and it tells the owner to make any checkout with
a tool outside Ravel. Every other `settings_invalid` keeps the generic
settings remedy.

The "Local sources only" fixtures run at `skills resolve` and at
`start-session`. Each puts a spy `git` first on the `PATH` of Ravel. A record
with `type: "git"` and valid Git fields refuses with no cache, and no worker runs
for the launch. A plain Git checkout with a changed tracked file and an
untracked file then resolves and launches. The snapshot holds both changes and
no `.git` entry, and the spy records no call. The launch tamper test also
checks the remedy of `skill_cache_corrupt`.

Controls failed as expected before the build commit. A parser that checked
unknown fields before `type` failed the unit test and the resolve fixture.
The generic remedy in place of the checkout remedy failed both public
fixtures. The spy recorded a call when it ran.

## Linux floor repair record

Grove's `grove-linux-two-lane-k103` repaired the Linux link of the directory
build on 2026-11-03. The local-sources build did not link at glibc 2.17,
because `rename_noreplace` called the glibc `renameat2` wrapper, which glibc
added in 2.28. Grove's dual-Ravel stage uses this repair as its directory
build. Nobody pushed the line, and no release consumes it.

| Subject | Record |
| --- | --- |
| Base | Local `main` and `main@origin` are both `24a545236185b0910ba6117fe8f9e8b2e2c8a748`. `jj git fetch` reported no change, so the line needed no rebase. The stage worked above `4f831feb4d0f`, the output commit of Grove's `ravel-local-sources-k90` |
| Build commit | `23e50ce9003740f573e9e997a74bba180b303405`, with the parent `4f831feb4d0f`. Every check below ran on this commit, with an empty working copy |
| Output commit | The child of the build commit. It changes only this record |
| Build identity | `ef5857e989e6d99da51631ae0295685c8961c1b01bac58d865e6fb789ae71deb`. A script that applies the rule of `crates/ravel/build.rs` computed it, and each of the three executables holds it. The same script gives `9feb86b7…` for the tree of `4f831feb` |
| Version output | `ravel 1.1.0`. The manifest keeps that version until the cut of the release |
| Toolchain | Rust 1.99.1, `rustc` commit `58cf8f9c3` of 2026-10-13. The SHA-256 of `Cargo.lock` is `a06e97c65ecca6d1490180467621834d4cd1c4a7d7fcffb142d4c86566e07266`, the same as at the local stage |
| Platform | aarch64 macOS 27.0.1, build 26A434, Darwin 27.0.0 |
| Archives | `task release:archives` linked all three targets. The SHA-256 values are `6fd7e44ac0a1d345456faef2aeeede2bb695944098dc5f42b7ade52944b0d928` for aarch64-apple-darwin, `331008d4c2aa005061b6e61d505bac131d4f4473cc9520eeba765e089b1cb32d` for aarch64-unknown-linux-gnu and `2a7e62f78a5a6600e6d4d2186bc2cbf11db7edae57ef4176f06623ceddad3b04` for x86_64-unknown-linux-gnu. Grove's 2.0 lane records these archives. A rebuild gives byte-identical files with other tar member times, so its archive digests differ |
| Installed executable | `task install PREFIX=<temporary prefix>`, outside the real home. The SHA-256 of `bin/ravel` is `8e10e311c50c81ca60ac4f393d17408982d0aafcfe46cccfbc46130465290ae2`, the same bytes as in the macOS archive |

| Check on the build commit | Result |
| --- | --- |
| `task check` | Exit 0. 730 of 730 run tests passed, and 48 were skipped |
| `task test:cli` | Exit 0. 14 of 14 run tests passed, and 1 was skipped |
| `task harness:smoke:test` | Exit 0 |
| The book tasks | `docs:excerpts`, `docs:excerpts:test`, `docs:examples`, `docs:examples:test`, `docs:figures:test`, `docs:ste:test`, `docs:breaks` and `docs:book:build` each exit 0 |
| `task test:native-linux PLATFORM=arm64` | Exit 0, with `failed=0` and unchanged subjects. 723 of 723 run tests passed, and 48 were skipped. The image is `ravel-native-linux:arm64`, Ubuntu 26.04.1, on kernel 7.0.14-linuxkit |
| `task test:native-linux PLATFORM=amd64` | Exit 1, under QEMU user-mode emulation. The full suite then ran with `--no-fail-fast` in the same environment on the build commit and on `4f831feb`. Each run failed the same 94 tests, item by item: confinement, namespace and signal tests that the emulator does not reproduce. The build commit ran 723 tests and `4f831feb` ran 721. Both new tests passed |
| `task release:smoke` | Exit 0 on all three targets. Each Linux target ran at glibc 2.17, natively or under QEMU, with the GLIBC_2.25 refusal and the SIGILL CPU control |
| `task install` | Exit 0. The installed smoke passed through the executable and through a relative link |
| `task smoke:pair` | Exit 0, against the Homebrew release at `/opt/homebrew/Cellar/ravel/1.1.0`. The 1.1.0 release refused the `skills` settings with status 2. The tree digests of the 1.1.0 installation, the feature installation and the real `~/.config/ravel` were the same before and after. The real `~/.cache/ravel` was absent before and after |

On Linux, `rename_noreplace` now enters the `renameat2` system call through
`libc::syscall`, with `RENAME_NOREPLACE`. The glibc 2.28 wrapper only enters
the same call, so the behaviour does not change. A kernel before 3.15 returns
`ENOSYS`, and a file system without the flag returns `EINVAL`.

Each of these errors refuses as
`skill_cache_unavailable`, with a remedy that names the requirement. macOS
`ENOTSUP` takes the same refusal. A plain rename can replace an empty
directory, so Ravel has no fallback. The skill discovery specification owns
the rule.

A new unit test renames onto an empty directory and onto a full one, and
requires a refusal both times. A new `renamed` fault hook stands for a failed
rename. A publication test requires the precise refusal, no object and no
staging for each unsupported error, and the general remedy for `EIO`.

Controls failed as expected. With the flag set to 0, the unit test failed on
macOS and in the arm64 Linux container. The plain rename replaced the empty
directory. With the new refusal branch disabled, the publication test
failed.

## Loader report wording record

Grove's `loader-report-wording-k129` changed three obligations of the preamble
on 2026-11-03. Two of Grove's Claude Code trials ran the force-stop command
with no text. A native loader error and a blocked restriction then reached the
human only as a tool result. Nobody pushed the line, and no release consumes
it.

- Obligation 4 now tells the agent to report another native error in text,
  before dependent work and before any ending command. The earlier sentence
  only classified the error as a report.
- Obligation 6 puts the report of a blocked restriction in text, and before
  any ending command.
- Obligation 10 defines a re-entry as a compaction or a fresh context. A
  resume that keeps the whole earlier conversation is not a re-entry, and it
  needs no re-read. The human chose this rule in Grove's
  `acceptance-gap-triage-k124`.

The request table, the loader-error rule and item 4 of "The preamble" in
`docs/specs/skill-discovery.md` state the same rules. The specification also
says that a tool result alone is not a report.

| Subject | Record |
| --- | --- |
| Base | Local `main` and `main@origin` are both `24a545236185b0910ba6117fe8f9e8b2e2c8a748`. `jj git fetch` reported no change, so the line needed no rebase. The stage worked above `1ca4aecbeae1`, the output commit of Grove's `grove-linux-two-lane-k103` |
| Build commit | `0fb12d5f308b2e09237f9c6d1b6d9f84134219b3`, with the parent `1ca4aecbeae1`. Every check below ran on this commit, with an empty working copy |
| Output commit | The child of the build commit. It changes only this record |
| Build identity | `45eea2204becf405f441f8ec2167336a0fa4cad738f6aa47e8168e9117720b37`. A script that applies the rule of `crates/ravel/build.rs` computed it, and the installed executable holds it twice. The same script gives `ef5857e9…` for the tree of `1ca4aecb` |
| Version output | `ravel 1.1.0`. The manifest keeps that version until the cut of the release |
| Toolchain | Rust 1.99.1, as at the Linux floor repair. `Cargo.lock` did not change |
| Platform | aarch64 macOS 27.0.1, build 26A434, Darwin 27.0.0 |
| Installed executable | `task install PREFIX=<temporary prefix>`, outside the real home. The SHA-256 of `bin/ravel` is `7ab96d9ebdac1d9e4f7334464b4c0052dc2314abbf9b573d10a3fc6193d3a93f`. The prefix has no `libexec` |

| Check on the build commit | Result |
| --- | --- |
| `task check` | Exit 0. 732 of 732 run tests passed, and 48 were skipped |
| `task install` | Exit 0. The installed smoke passed through the executable and through a relative link |

Two new unit tests in `crates/ravel/src/skills/preamble.rs` pin the new
sentences of obligations 4, 6 and 10. Both failed against the earlier text,
and both pass on the build commit. The installed executable holds each new
sentence and not the earlier sentence of obligation 4. The macOS archive of
the Linux floor repair holds the earlier sentence and none of the new ones.

This stage built no archives and ran no Linux or installed-pair check. Only
the preamble text changed, and no platform code changed. Grove's
`stage-evidence-reconciliation-k125` decides which stage checks run again for
this build.

## Visible loader report record

Grove's `claude-visible-report-k135` changed obligations 4 and 6 of the
preamble again on 2026-11-03. Under the wording of the
[loader report record](#loader-report-wording-record), two Claude Code trials
wrote an accurate report only in a thinking block. The block came directly
before the force-stop call, and no text block held the report. Nobody pushed
the line, and no release consumes it.

- Obligations 4 and 6 now put the report in a visible reply to the human.
  They say that reasoning alone is not a report, because the human may not
  see it.
- Each of the two obligations makes that reply its own step, before dependent
  work and before any ending command call.
- Grove's ending wording did not change. Grove's `missing-kind` trial reported
  in visible text under that wording, and the report is an obligation of this
  preamble.

The request table and the loader-error rule in
`docs/specs/skill-discovery.md` state the same rules.

| Subject | Record |
| --- | --- |
| Base | Local `main` and `main@origin` are both `24a545236185`. `jj git fetch` reported no change, so the line needed no rebase. The stage worked above `e0fe5631fb0e`, the output commit of the loader report record |
| Build commit | `e9cc79993b466eb1feeb4a8674390ac90738d819`, with the parent `e0fe5631fb0e`. Every check below ran on this commit, with an empty working copy |
| Output commit | The child of the build commit. It changes only this record |
| Build identity | `fd8dfdc28aec1a63f292a7f2ab2ce6c0789f74232a02b39b5b8f6693b7ba7bc9`. A script that applies the rule of `crates/ravel/build.rs` computed it, and the installed executable holds it twice. The same script gives `45eea220…` for the trees of `0fb12d5f` and `e0fe5631` |
| Version output | `ravel 1.1.0`. The manifest keeps that version until the cut of the release |
| Toolchain | Rust 1.99.1. `Cargo.lock` did not change |
| Platform | aarch64 macOS 27.0.1, build 26A434, Darwin 27.0.0 |
| Installed executable | `task install PREFIX=<temporary prefix>`, outside the real home. The SHA-256 of `bin/ravel` is `d076dc01fe3166ddd512f9b739ba81ad598a0cc0e03f2b552681b97387abfe06`. The prefix has no `libexec` |

| Check on the build commit | Result |
| --- | --- |
| `task check` | Exit 0. 732 of 732 run tests passed, and 48 were skipped |
| `task install` | Exit 0. The installed smoke passed through the executable and through a relative link |

The unit test `loader_reports_come_before_any_ending_command` in
`crates/ravel/src/skills/preamble.rs` pins the new sentences of obligations 4
and 6. It failed against the earlier text, and it passes on the build commit.
The installed executable holds the new sentence and not the earlier sentence
of obligation 4. The same search finds the earlier sentence in the source of
`e0fe5631`.

This stage built no archives and ran no Linux or installed-pair check. Only
the preamble text changed, and no platform code changed. Grove's
`stage-evidence-reconciliation-k125` decides which stage checks run again for
this build.

## Consumer handoff

Grove's adoption design, `grove-rhai-skill-delivery-k35`, consumes these facts:

- Directory delivery needs Ravel 2.0.0. Its configuration script is
  `config.rhai` with `SCHEMA_VERSION` 4. Grove's caller admits only stable 1.x
  today, so it admits 2.0.0 explicitly.
- The native route stays Ravel 1.1.0, `policy.ts` with schema 2 and settings
  without 2.0 keys.
- Ravel 1.1.0 refuses a settings file with `skills`, `configEnv`, `harnesses`
  or `budgets` as `settings_invalid`, stage `cli`, exit 2. While a 1.1 reader
  remains, the directory route uses a separate `HOME`.
- Grove's examples for the directory route put `request.prompt` into the
  harness arguments. They read task data, such as a handle or a provider
  receipt, from `request.originalPrompt`.
- The mandate qualifies "first" with "after any mandatory guidance". The ending
  command stays in the caller block, byte for byte.
- Grove needs neither `RAVEL_SKILL_DIRECTORIES` nor `skills resolve`. Neither
  is a prerequisite of Grove.
- Grove parses neither the routing notice nor the failure document. Both keep
  `schemaVersion` 2.
- Until promotion, the directory route selects the keg-only `ravel@2` by its
  prefix, as Ravel's [release channels](specs/release-channels.md) state.

## Review integration

Grove's `ravel-rhai-skill-delivery-k49` reviewed commit `fc87cb41a422` and
reported two findings. Grove's `ravel-rhai-skill-delivery-k50` integrated
both findings in the next commit of this line. Its task record holds the
triage.

- The sandbox home now controls `CLAUDE_CONFIG_DIR` and the three Claude Code
  plugin-location variables. A wrapper refuses an inherited value, records
  the effective configuration directory and proves each refusal with a
  fake-harness control.
- The frame bound keeps its value of 38,541,312 bytes. Three tests replace
  the one-byte control: a public-bound fit, a unit test at a reduced limit
  and a long-kind refusal where the platform admits one.

The integration changed no rule of the discovery contract other than these
two. The views show neither the frame tests nor the sandbox home, so they did
not change.

## Withdrawal of confinement

On 2026-11-03, during Grove's `stage-evidence-reconciliation-k125`, the human
withdrew operating-system confinement from Ravel and from Grove. Ravel removes
`--confine`, `--runtime-read` and both backends before the 2.0.0 cut, because a
removal after the cut needs a 3.0.0.
[Ravel does not confine a session](adr/ravel-does-not-confine-a-session.md)
records the decision and its evidence.

Grove's `confinement-withdrawal-k142` designed the removal. Its design commit
on this line holds the decision record, the changes to four specifications,
the glossary and the [permissions view](design/skill-discovery/index.html#diagram-permissions).
This section is the handoff to `ravel-confinement-removal-k145`, which removes
the code. Grove's `docs/confinement-withdrawal-evidence.md` holds the handoff
of Grove's caller.

### Guarantees of a confined launch

Each guarantee that `--confine` gave has one disposition. "Moved to the
harness" means that the harness sandbox, which the configuration script
selects, now gives the guarantee or can give it.

| Guarantee under `--confine` | Disposition | Reason |
| --- | --- | --- |
| Writes only in the canonical working directory, the private run directory and `--exit-dir` | Moved to the harness | Codex in `--sandbox workspace-write` writes in the working directory, `TMPDIR` and `/tmp`. Ravel limits no write |
| Reads only of the system runtime files, the selected program, the Ravel executable, `--runtime-read` files and the skill trees | Withdrawn | Ravel limits no read. Codex in `--sandbox workspace-write` reads every path |
| No read of the configuration directory or the settings file | Withdrawn | Ravel holds no credential in either. A harness sandbox that denies reads can keep this guarantee, but neither measured default does |
| No write to the configuration directory or the settings file | Moved to the harness, on a condition | Ravel no longer refuses a writable path that overlaps them. The protection holds only when the harness sandbox excludes both from each writable root. These roots include the working directory, `TMPDIR`, `/tmp` and each added root. `--config ./config.rhai` puts the configuration directory in the working directory, and a launch from `HOME` puts both there. Codex in `--sandbox workspace-write` can then write them. A successful launch is therefore no evidence of this protection |
| No read or write of a mutable skill source | Withdrawn for reads, moved to the harness for writes on a condition | The preamble directs every read to the snapshots. The harness denies a write only when its sandbox excludes the source from each writable root. A source inside the working directory, such as a checkout that is also the project, stays writable under `--sandbox workspace-write` |
| Read-only grants of the descriptor directory and each snapshot tree | Moved to the harness | The configuration script builds read access from `request.skills`, such as one `--add-dir` of Claude Code for each `snapshotRoot` |
| A snapshot is read-only by its file modes | Kept | Publication sets the modes, independent of any sandbox. They prevent accidents, not deliberate changes by the same user |
| A source that overlaps the configuration directory, the settings file, the cache root or an inherited result channel refuses before capture | Kept | It governs what Ravel publishes as skill content. `skill_access_unavailable` keeps this meaning only |
| A writable grant that overlaps the cache root or a snapshot refuses | Withdrawn | No writable grant exists. A later resolution of the same content refuses a changed snapshot as `skill_cache_corrupt` |
| The backend lists each granted tree before the launch | Withdrawn | No backend exists |
| A harness run grants only the trees that the managed check held by device and inode | Withdrawn | No grant exists. The cache does not authenticate against code of the same user |
| The environment keeps only `HOME`, `USER`, `LOGNAME`, `PATH`, `LANG` and `LC_*`, with a private `TMPDIR` | Withdrawn | The managed process and each harness run receive the caller's environment, less the six launch controls. Grove's standalone caller removes its own extra names |
| A private run directory holds the temporary files and is removed after the run | Withdrawn | The harness uses the caller's `TMPDIR`. The result channel goes beneath `--exit-dir` or the temporary directory |
| The managed process runs detached, with no terminal and standard input at end of file. Its group takes KILL at once on cancellation | Withdrawn | The managed process runs in the interactive mode of an ordinary launch. On cancellation, Ravel forwards the signal and sends KILL after 5 seconds. A caller that needs a detached job detaches Ravel itself, as `grove run` does |
| The working directory is canonical, and `/` refuses | Withdrawn | An ordinary launch does neither |
| A nested `start-session` in a confined parent cannot read the settings | Withdrawn | A nested launch reads its own settings. A `start-session` inside a harness run still refuses as `config_reentry_refused` |
| A harness run of the configuration script is confined when the caller passes `--confine` | Withdrawn | The script selects the sandbox through `args`, such as `codex exec --sandbox read-only` |
| A missing backend refuses as `confinement_unusable`, and an overlap of a grant refuses as `confinement_overlap`, with no unconfined fallback | Removed | Their checks have no subject. `confinement_withdrawn` refuses a caller that asks for confinement |

### The refusal of the removed flags

The [session execution specification](specs/session-execution.md#no-confinement)
states the refusal `confinement_withdrawn`. Two parts of the implementation
are open choices. The front can keep the two flags as hidden arguments and
refuse after the parse. It can also map the parse failure of an unknown
`--confine` or `--runtime-read`. Either choice must satisfy these conditions:

- `--runtime-read` alone gives the same refusal. The present `requires =
  "confine"` relation must not give a parse error first.
- `--prompt --confine` launches with that prompt, because the word is a value.
- With `--json`, the failure document names the flag in `input`.
- No settings read, cache work, worker or result channel precedes the refusal.

### Implementation handoff

The list below is the work of `ravel-confinement-removal-k145`. Each test name
is the exact name at the design commit.

#### Source

1. Remove `crates/keyed-launch/src/confinement.rs`. That removes
   `FilesystemGrants`, `ReadTree`, `confinement_available`,
   `confinement_reads_available`, `confinement_system_reads`, the Seatbelt and
   bubblewrap command builders and the unused `regular_file_at`.
2. In `crates/keyed-launch/src/lib.rs`, remove the module and its exports,
   with `run_confined_observed` and `run_confined_observed_with_start_check`.
3. In `crates/keyed-launch/src/run.rs`, remove both confined entry points and
   `Mode::Confined`. Remove the `grants` parameter of `run_captured`, the
   confined command of `run_with_output` and the immediate KILL on
   cancellation. Keep `restore_child_watching`, which `run_with_output` still
   calls.
4. Move `inherited_channel` and `prospective` into the skills module. Make
   `prospective` return an I/O error instead of `confinement_unusable`, because
   its only caller discards the error. Then remove
   `crates/ravel/src/confinement.rs` and its `mod` line in `main.rs`.
5. In `crates/ravel/src/run.rs`, remove the confined preparation and the
   `confine` field of the harness setup. Remove the confined environment,
   working directory and launch branch, and the cleanup of the private run
   directory. The channel parent becomes
   `--exit-dir` or the temporary directory.
6. In `crates/ravel/src/rhai_worker/harness.rs`, remove `ConfineSetup`, the
   preparation of each confined harness run, its removal closure, its grants
   and its working directory.
7. In `crates/ravel/src/cli.rs`, give the two flags the refusal of the
   specification, and remove their meanings.
8. Remove `Delivery::read_trees`, `Delivery::cache_root` and
   `Resolved::cache_root`, which only the grants read.
9. Remove the `"confined"` branch of the test hook `cleanup` in
   `crates/ravel/src/directory_control.rs`.
10. Change the comments that name confinement in `keyed-launch/src/argv.rs`,
    `keyed-launch/src/run.rs`, `ravel/src/choice.rs`,
    `ravel/src/completion.rs`, `ravel/src/skills/launch.rs` and
    `ravel/src/rhai_worker/harness.rs`.

No Cargo dependency or feature serves confinement alone, so `Cargo.toml` and
`Cargo.lock` keep their packages.

#### Tests

Remove `crates/keyed-launch/tests/confinement.rs`, with these tests:

- `confined_child_and_descendants_cannot_read_or_write_outside_the_invocation`
- `explicit_runtime_file_grant_allows_reads_but_denies_writes`
- `a_confined_program_that_is_not_an_absolute_path_refuses`
- `a_read_only_tree_reads_through_links_and_denies_every_write`
- `a_read_only_tree_that_overlaps_a_writable_directory_or_is_no_directory_refuses`
- `a_held_tree_whose_path_changed_refuses_in_the_probe_and_the_launch`
- `the_read_probe_lists_each_tree_inside_the_sandbox`

Remove `crates/ravel/tests/skills_confinement.rs` after one test moves out:

- Move `a_source_that_holds_the_inherited_result_channel_refuses_before_capture`
  to `skills_launch.rs` or `skills_resolve.rs`. Remove its confined branch,
  and make its control launch an ordinary launch. It is the only test of the
  inherited channel as a protected path.
- Remove `a_confined_child_and_its_descendants_read_the_resources_and_cannot_write_them`,
  `a_confined_harness_run_reads_the_resources_and_cannot_write_them`,
  `a_nested_start_session_in_a_confined_parent_cannot_read_the_settings_and_the_parent_keeps_its_paths`,
  `a_grant_that_overlaps_the_configuration_or_a_result_channel_refuses_also_through_an_alias`,
  `a_writable_grant_that_overlaps_the_cache_refuses` and
  `a_confined_launch_with_delivery_disabled_does_not_change`.

Remove these tests elsewhere:

- `crates/ravel/src/confinement.rs`: `a_read_that_the_backend_cannot_give_refuses`
  and `a_harness_run_refuses_a_tree_that_changed_after_the_managed_check`.
- `crates/keyed-launch/tests/noninteractive.rs`:
  `a_confined_child_is_killed_at_once_on_cancellation`, the helper
  `confined_supervisor` and the confined branch of the fixture `supervisor`.
- `crates/ravel/tests/cli.rs`:
  `confined_route_delivers_result_and_overlapping_owner_paths_refuse_before_config`.
- `crates/ravel/tests/rhai_harness_run.rs`:
  `a_confined_run_has_a_private_run_directory_and_the_confined_environment`.
  Keep its unconfined control in an ordinary test.
- `crates/ravel/src/partial_acquisition_tests.rs`: the 22 tests
  `partial_acquisition_cleanup_confined_*` and
  `partial_acquisition_cleanup_nofault_confined`.

Change these tests:

- `crates/keyed-launch/tests/internal/wait_events.rs`:
  `cancellation_forwards_or_kills_by_mode` loses its confined row.
- `crates/keyed-launch/tests/captured.rs`: the helper `launch` and
  `the_environment_is_the_launchers_minus_the_scrub_plus_the_grant` follow
  the new signature of `run_captured`.
- `crates/ravel/tests/cli.rs`: the fixture `cleanup_fault` waits for a
  directory that only a confined harness run creates. It needs another
  readiness signal. `unwritable_result_stdout_refuses_before_launch_and_reports_private_cleanup_failure`
  keeps its `output_unavailable` assertion and loses the confined directory.
  `worker_private_cleanup_failure_blocks_admission_and_reports_outer_cleanup`
  loses the confined directory and takes a new name.
- `crates/ravel/src/partial_acquisition_tests.rs`: the fixture
  `partial_acquisition_cleanup_fixture` drops `--confine`,
  `--runtime-read`, the `"confined"` role and the outer confined-directory
  assertions. Some session and worker tests assert the removal of that outer
  directory. They are the session tests on the route `front` and the
  cancellation routes, and the worker tests on the route `front` and the
  `worker-*` routes. Each of them keeps its own subject without it.
- `crates/ravel/tests/rhai_harness_run.rs`:
  `an_unconfined_run_has_the_caller_variables_that_a_confined_run_lacks`
  takes a new name.

Add the cases of "Removed confinement flags" and "Read access" of the
[acceptance table](specs/skill-discovery.md#test-seams-and-acceptance) at the
CLI seam.

The tests `a_cold_cache_below_an_aliased_segment_cannot_lie_inside_a_source`,
`a_source_that_overlaps_the_protected_configuration_or_the_cache_refuses` and
`a_source_that_overlaps_the_configuration_directory_refuses` test the kept
source overlap. They stay unchanged.

#### Scripts

- `scripts/native-linux/Dockerfile`: remove the package `bubblewrap` and the
  digest of `/usr/bin/bwrap`. Keep `util-linux` and the user without root, and
  give that user its remaining reason.
- `scripts/native-linux.sh`: `container_options` serves two routes. The arm64
  container no longer needs `seccomp=unconfined` or `systempaths=unconfined`.
  The amd64 helper still needs `seccomp=unconfined` for its user namespace and
  its `binfmt_misc` mount. Split the options by route, and run one campaign to
  check them.
- `scripts/native-linux-qemu.sh`: change the comment that gives bubblewrap as
  the reason for `pivot_root`. A change to `chroot` is optional.
- `scripts/examples.sh`, `scripts/examples-extract.awk`,
  `scripts/examples.test.sh` and `scripts/examples-fixtures/pages/skip.md`:
  confinement is the only requirement of the `requires` mechanism. Remove the
  mechanism with its controls, or keep it with a requirement that a test
  supplies. Record the choice.
- `scripts/harness-smoke.sh`: remove the word "unconfined" from one comment.
- `scripts/installed-pair-smoke.sh` keeps its `sandbox-exec` guard. The guard
  protects the real home in a test. It is not product confinement.

`Taskfile.yml` names no confinement and needs no change.
`docs/native-entry-cases.json` is a frozen manifest of an earlier campaign,
and it stays unchanged.

#### Book

The book changes with the code, because `task docs:examples` runs each
complete example against the build. The only example that runs `--confine` is
in "Confine the managed process" of chapter 5. Each change below follows the
[guarantees](#guarantees-of-a-confined-launch) above.

- Chapter 2: remove the definition of confinement from "Trust and
  confinement". A new title of that section changes twelve links.
- Chapter 3: remove the confined launch from "Launch the managed job", and
  remove "unconfined" from that section and from "Send the result and finish
  the job".
- Chapter 4: in "Run a harness during evaluation" and "Ask a model through
  Codex", remove the confinement of harness runs. Keep each Codex
  `--sandbox` argument.
- Chapter 5: remove "Confine the managed process" and its example. Move the
  placement of the channel by `--exit-dir`, the refusal `exit_dir_unusable`,
  the source overlap and the terminal lending of an ordinary launch. Change
  the twenty links to that section, the example count and the checklist.
- Chapter 6: remove `--confine` and `--runtime-read FILE`, with their
  diagnostic codes. Change the option count, `--exit-dir`, the skill
  delivery, the exit statuses, the standard streams and the environment
  tables. Give `skill_access_unavailable` its kept meaning.
- Chapters 7 and 8: remove the confined runner entry, the confined cleanup and
  the confined cancellation from the walkthrough.
- Chapter 9: remove "Apply filesystem confinement", with the two limits of
  commit `d16976730248`. Rename "Separate noninteractive execution from
  confinement". Move the runner tests of that section that remain.
- Chapter 10: remove the prerequisites `sandbox-exec` and `bwrap`.
- `docs/book/contract.md`, `examples.md`, `figures.md` and `ste.md`: remove
  confinement from the scopes, the terms and the skipped example.
- Figures `successful-session`, `session-code-path` and
  `terminal-lending-recovery`: remove "unconfined" from each legend, and
  regenerate them with `task docs:figures:update`.

No source excerpt quotes confinement code. `task docs:excerpts` must run again,
because chapter 8 quotes both `run.rs` files.

#### Specifications and records that change with the code

- `docs/specs/result-job-completion.md` names the confined directory four
  times, in its settlement order, its allocator list and its ownership
  transfer. Those passages are in `pending` regions of the controlled-English
  conversion, so convert each touched section first.
- `CHANGELOG.md`: remove the unreleased entry for the read grants of confined
  sessions, and keep its source-overlap sentence elsewhere. Add an entry for
  the removal of `--confine`, `--runtime-read`, both backends and their two
  codes.
- Add a stage record to this document. It names the build commit, the build
  identity, the installed `bin/ravel` SHA-256 and each check result.

### Linux evidence after the removal

The glibc 2.17 link floor lives in the release route alone:
`release-build.sh`, `release-smoke.sh`, `release-smoke-target.sh`,
`release-smoke-qemu.sh` and `installed-smoke.sh`. That route has no bubblewrap
part, and it stays unchanged. The [Linux floor repair
record](#linux-floor-repair-record) stays valid for the link.

The development campaign of `task test:native-linux` installs bubblewrap and
runs the confined tests. Its bubblewrap parts go with the scripts above. The
evidence of the earlier native-entry Linux campaigns stays as a record of
those runs. It names `bwrap` digests and confined results, which no build
after the removal can repeat.

## Confinement removal record

Grove's `ravel-confinement-removal-k145` removed confinement from this line on
2026-11-04. `ravel-confinement-code-removal-k147` removed the code, the flags,
the backends and their tests. `ravel-confinement-book-removal-k148` changed
the book, the result-job completion specification and the changelog.
`ravel-confinement-stage-record-k149` ran the checks below and wrote this
record. Nobody pushed the line, and no release consumes it.

| Subject | Record |
| --- | --- |
| Base | Local `main` and `main@origin` are both `24a545236185`. `jj git fetch` reported no change, so the line needed no rebase. The stage worked above `2df9dd055824`, the tip of the integrated design |
| Code commit | `dc162664101aaf852ee7f683ff94ccff750c6e34`, from k147 |
| Build commit | `d324668b86ca984836f790eee64aff48ffa92a00`, from k148, with the parent `dc162664`. Every check below ran on this commit, with an empty working copy before and after the run |
| Output commit | The child of the build commit. It changes only this record |
| Build identity | `a4f55d04b2d19a9948f2bcdcb3f305ee20ae80fae7f9011ec878f117d98e6519`. A script that applies the rule of `crates/ravel/build.rs` computed it, and the installed executable holds it twice. The same script gives `a4f55d04…` for the tree of `dc162664`, so the book commit changed no embedded source. It gives the recorded `fd8dfdc2…` for the tree of `e9cc79993b46` |
| Version output | `ravel 1.1.0`. The manifest keeps that version until the cut of the release |
| Toolchain | Rust 1.99.1, `rustc` commit `58cf8f9c3` of 2026-10-13. The SHA-256 of `Cargo.lock` is `a06e97c65ecca6d1490180467621834d4cd1c4a7d7fcffb142d4c86566e07266`, the same as at the Linux floor repair |
| Platform | aarch64 macOS 27.0.1, build 26A434, Darwin 27.0.0 |
| Installed executable | `task install PREFIX=<temporary prefix>`, outside the real home. The SHA-256 of `bin/ravel` is `26b487afb957c233848e8e360e29c73539a33ba89fc3444b26ad13a2eb4bf0a3`. The prefix has no `libexec` |

| Check on the build commit | Result |
| --- | --- |
| `task check` | Exit 0. 694 of 694 run tests passed, and 48 were skipped |
| `task test:cli` | Exit 0. 14 of 14 run tests passed, and 1 was skipped |
| `task harness:smoke:test` | Exit 0 |
| The book tasks | `docs:excerpts`, `docs:excerpts:test`, `docs:examples`, `docs:examples:test`, `docs:examples:mutants`, `docs:figures`, `docs:figures:test`, `docs:ste:test`, `docs:breaks` and `docs:book:build` each exit 0. `docs:examples` passed 21 examples with no page error. Each mutant of the example checker and of the excerpt checker failed a control: 30 of 30 and 24 of 24. `docs:figures` matched 18 figures. `docs:breaks` found no run over 450 words in 11 files |
| `task test:native-linux PLATFORM=arm64` | Exit 0, with `failed=0` and unchanged subjects. Each of the 12 steps passed. `check` and `test` each ran 687 tests, and all 687 passed, with 48 skipped. The image is `sha256:746f5e9a4aa0`, Ubuntu 26.04.1, on kernel 7.0.14-linuxkit |
| `task install` | Exit 0. The installed smoke passed through the executable and through a relative link |

The installed executable refuses each removed flag.
`ravel start-session --confine` and
`ravel start-session --runtime-read=/tmp` each ran under an empty temporary
home. Each exited 2 with `confinement_withdrawn` at stage
`cli`. Each named its flag as the input and gave the remedy of [the refusal
of the removed flags](#the-refusal-of-the-removed-flags).

This stage built no archives. It ran no amd64 campaign, no `release:smoke`
and no `task smoke:pair`. The release scripts, `Cargo.toml` and `Cargo.lock`
did not change after `2df9dd055824`. So the [Linux floor repair
record](#linux-floor-repair-record) still covers the link floor. Grove's
`grove-confinement-removal-k146` runs `task release:smoke` once for the
aarch64 Linux target.

## Default skill directory record

Grove's `ravel-default-directory-k225` implemented the
[default skill directory](specs/skill-discovery.md#default-skill-directory)
on this line on 2026-11-06. The base of the work is `78d833d24364`, the
design of Grove's `ravel-default-skill-directory-k218`. Nobody pushed the
line, and no release consumes it.

The module `crates/ravel/src/skills/installed.rs` reads the installation
record and lists the directory. The resolver builds one source set from the
settings or from that listing. A refusal about a default source names its
entry path in place of a settings location.

The specification leaves four details open. The code gives these answers:

- Ravel cannot find the canonical path of its own executable. That refuses
  as `skill_directory_invalid`.
- A dangling link at the record path refuses as an unreadable record. Only a
  path that does not exist is an absent record.
- A default skill directory that exists but cannot be listed refuses as
  `skill_directory_invalid`. So does one that is not a directory.
- Without `sources`, a mandatory `source` must still have the source-ID
  grammar, or it refuses as `settings_invalid`.

| Subject | Record |
| --- | --- |
| Toolchain | Rust 1.99.1, `rustc` commit `58cf8f9c3` of 2026-10-13. The SHA-256 of `Cargo.lock` is `a06e97c65ecca6d1490180467621834d4cd1c4a7d7fcffb142d4c86566e07266`, unchanged |
| Platform | aarch64 macOS 27.0.1, build 26A434, Darwin 27.0.0 |
| `task check` | Exit 0. 708 of 708 run tests passed, and 48 were skipped. The diff of the working copy had one digest before and after the run |
| `task docs:examples` | Exit 0. 21 examples passed with no page error. The development build has no record, so each example still shows `"skills":null` |
| `task smoke` | Exit 0, through the executable and through a relative link. `scripts/install.sh` writes no record |

The public row "Default skill directory" runs in
`crates/ravel/tests/skills_default.rs`. A copy of the development build sits
in a keg of the shape `cellar/ravel/2.0.0`, and the prefix links to it. The
record names a fixture directory of relative links into other kegs and of
real directories. A unit test in `crates/ravel/src/skills/default_tests.rs`
removes a source after the listing through a fault hook.

Seventeen mutants each made their test fail. Eleven of them accepted one
refusing row of the entry table each, and each row was run alone. The others
accepted an entry with neither root and read a malformed record as absent.
They also reversed the byte order and the order of the roots, listed dot
entries and removed `defaultDirectory` from the notice.

This stage ran no Linux campaign, no `release:smoke` and no `task smoke:pair`.
The next section records the formula, its installed tests and the book.

## Installation record of the formula

Grove's `ravel-installation-record-k226` made the formula write the
[installation record](specs/skill-discovery.md#the-installation-record) on
2026-11-06. The base is `da736c1fc255`. Nobody pushed the line.

Ravel renders one template, `scripts/templates/ravel.rb.tmpl`. The
`CHANNEL=versioned-2` tooling of [release channels](specs/release-channels.md)
does not exist yet, so `ravel@2` will inherit the record from this template.
The record takes its directory from `HOMEBREW_PREFIX`, not from the keg.

| Seam | What it shows |
| --- | --- |
| Formula `test` | The record that `install` wrote names `HOMEBREW_PREFIX/share/ravel/skills`. A copy of the installed executable, with a record from the same formula method, resolves a fixture source with no settings. Its routing notice gives that directory as `defaultDirectory` |
| `task release:formula` | The real install and test methods run in a private prefix. A keg-only `RavelAT2` class from the same rendered text writes the same record bytes and passes the same test |
| `scripts/installed-record.sh` | After the release installs the formula, it compares the bytes of the installed record with the formula's bytes. `task check` runs its controls |
| `scripts/installed-smoke.sh` | An archive or `scripts/install.sh` installation holds no record |

`brew test` runs in Homebrew's sandbox, which denies writes to
`HOMEBREW_PREFIX`. A fixture there would also reach every running session.
The fixture directory is therefore private to the test.

`skills resolve --json` holds no `defaultDirectory`, as the specification
states. The test reads that member from the routing notice of
`start-session --json`.

| Subject | Record |
| --- | --- |
| Platform | aarch64 macOS 27.0.1, build 26A434, Darwin 27.0.0 |
| `task check` | Exit 0. 708 of 708 run tests passed, and 48 were skipped. The diff of the working copy had one digest before and after the run |
| `task release:formula` | Exit 0, from fresh unreleased archives. Both classes passed |
| Linux Homebrew | The harness ran in the arm64 `homebrew/brew` image, digest `b0072bfdebf5`, against the aarch64 GNU archive. Both classes passed, and the record named `/home/linuxbrew/.linuxbrew/share/ravel/skills`. The x86_64 archive ran no formula test |
| Book checks | `task docs:examples` passed 21 examples. `docs:book:build`, `docs:excerpts`, `docs:breaks` and strict `ste.sh` on chapters 5 and 6 passed |
| `task smoke` | Exit 0, through the executable and through a relative link |

Three template mutants each failed `task release:formula` for the intended
reason. A record that named the keg failed the record assertion. No record
failed the exact file list. A link in place of the copied executable
resolved as `disabled`. A parse-based `installed-record.sh` accepted a
repeated member, and its test caught it. An extracted archive with a
planted record failed the installed smoke test.

Chapters 5, 6 and 11 of the book now state optional `sources` and
`mandatory`, the default skill directory, the record,
`skill_directory_invalid` and `defaultDirectory`. Chapter 11 still describes
earlier formula checks in other rows. The rollout's book work owns them.

## Packaging record of a default source

Grove's `ravel-packaging-guidance-k301` added
[packaging a default source](specs/skill-discovery.md#packaging-a-default-source)
on 2026-11-11. The base is `ff14cba826b0`. Nobody pushed the line. The
change is documentation only. No product code, test or formula of Ravel
changed.

Grove's `skill-keg-link-layout-k274` found the defect and measured the
remedy on 2026-11-10. Grove commit `7e3673f3c83` holds that design and its
experiment. Grove's review `skill-keg-link-layout-k291` repeated the source
reading, and its finding L7 assigned this change to Ravel.

| Subject | Observation |
| --- | --- |
| Homebrew | `7.0.12-221-gbc63375`. `Keg#link_dir` and `Keg#resolve_any_conflicts` matched [`keg.rb` at `3ccfa1d07143`](https://github.com/Homebrew/brew/blob/3ccfa1d07143/Library/Homebrew/keg.rb) byte for byte |
| `Keg#link_dir` | It tests `src.symlink? \|\| src.file?` before `src.directory?`. `Pathname#find` does not descend into a symlink. A source alias is therefore one entry under the `:link` and the `:mkpath` strategies |
| `Keg#resolve_any_conflicts` | It replaces a directory link into another keg with a real directory. It links the displaced subtree again with `:mkpath` |
| Ravel | The accepted 2.0 build, SHA-256 `3a9a9129573e4d827a317f6b793ba990044080a31a7b667b64cc153a2f974a0b`, resolved each case through a clone with a fixture installation record |

The experiment called Homebrew's actual `Keg#link` and `Keg#unlink` in a
private prefix with two kegs. It ran each case in both orders, with the same
results:

| Fixture operation | Result |
| --- | --- |
| A real source directory under `share`, linked alone | Resolves with its reference digest |
| A second keg of that layout linked | The first source expands into file links. `skill_resource_invalid` |
| Both sources installed as payloads behind source aliases | Both entries stay symlinks. Both reference digests stay |
| An upgrade of one aliased keg, then removal of its old keg | The entry reaches the replacement. Both digests stay |

The rule leaves the entry table and the source boundary unchanged. A source
alias is a link whose chain ends at a source, which the resolver already
admits.

| Check of this change | Result |
| --- | --- |
| `task check` | Exit 0. 708 of 708 run tests passed, and 48 were skipped |
| Book | `docs:book:build` passed with no warning. `docs:excerpts` passed 12 excerpts. Strict `ste.sh` passed `CONTEXT.md` and chapter 6. `docs:breaks` passed chapter 6 |
| Prose | The technical-communication checker reports no hard finding in the specification, this record or the views index. Chapter 6 keeps its 3 earlier findings, and this change adds none |
| Links | 400 local links and anchors in the changed documents resolve. A planted anchor fails the check |
| View | The viewer renders the Homebrew directory view, its caption and the current discussion in a browser. The manifest parses, and the anchor `#diagram-homebrew-directory` is unchanged |
| Earlier statement | A search of the line finds neither "put their sources" nor the keg path that the old view installed |

## Stop record of an exiting group

Grove's `ravel-stop-eperm-k302` diagnosed and repaired a stop failure of
the accepted 2.0 build on 2026-11-11. The base is `5e778ef86b8d`. Nobody
pushed the line.

Grove's `core-candidate-restaging-k300` ran the staging case `stale-copy`
on Codex 0.167.0. The agent sent its result. Ravel then exited 5 with
`supervision_failed` and this message:

```text
required job stop failed; stop attempt 1 target -32130 signal 15:
Operation not permitted (os error 1); stop attempt 3 target -32130
signal 9: Operation not permitted (os error 1); and reaped
```

### Cause

The result's TERM met the child's own exit. `watch` checks for an exit,
then sends the escalation TERM to the group and to the child. While the
leader is inside its exit teardown, Darwin finds no member that it can
signal, so the group signal fails with `EPERM`. `waitid` does not report
the exit yet, and the leader's own PID still accepts the signal. Before the
repair, `watch` ended supervision at the first stop report. The approved
rule for an `EPERM` report applied only after the observed exit.

A C probe measured the two facts on macOS 27.0.1 (26A434):

| Probe case | Result |
| --- | --- |
| A zombie-only group, before the reap | Signal 0, TERM and KILL to the group failed with `EPERM`. TERM to the PID succeeded. Signal 0 to the group failed with `ESRCH` after the reap |
| A leader exits after it touched 64 MB, three runs | The group TERM failed with `EPERM` from 0.03 to 0.07 ms after the exit. `waitid` reported the exit 0.9 to 2.7 ms after it. TERM to the PID succeeded |
| A leader exits after it touched 2 GB, three runs | The same, with the exit visible 11 to 26 ms after it |

The process of `stale-copy-codex-2` was Codex itself, because the trial's
wrapper `trial-launch.sh` executes the harness in its place. Codex exits
after its last turn, about when the 2-second grace ends.

Ravel 1.1.0 has the same check in `watch`. The published driver can
therefore end a real session this way. The result is lost, and the Grove
loop stops with the session's leaf in its committed state.

### Repair

`watch` keeps a group-target `EPERM` report and continues to watch. The
report goes with whatever ends the watch. After the observed exit, the
existing rule keeps it only beside the actual reap, terminal recovery and
an `ESRCH` absence check. A refused stop to the direct child, or another
error, still ends the watch at once. The bounded escalation is unchanged:
a child that does not exit reaches KILL and the post-KILL deadline.
[The result-job completion specification](specs/result-job-completion.md)
states the rule, and chapter 9 of the book explains it.

The fake process of `wait_events.rs` gained stop reports. These tests cover
the change:

| Test | Before the repair | After the repair |
| --- | --- | --- |
| `a_group_eperm_at_escalation_waits_for_the_exit_and_confirmed_absence` | Failed with the trace of the staging failure | Passed. The three reports stay in order |
| `a_group_eperm_at_escalation_fails_beside_a_present_group` | Failed | Passed. The session fails with every report |
| `other_stop_refusals_at_escalation_fail_at_once` | Passed | Passed |
| `a_child_refusal_beside_a_group_eperm_fails_at_once` | Not run | Passed |
| `a_kept_group_report_goes_with_each_later_failure` | Not run | Passed. A fatal KILL refusal, a failed observation and the post-KILL deadline each carry the kept report |

One fresh-context review read the change against the specification. It
found no path to success without the three confirmations, and no lost
report. Its two actionable findings were gaps in the tests, and the last two
tests close them. Five mutations of `run.rs` each failed at least one test:

| Mutation | Tests that failed |
| --- | --- |
| `all` in place of `any` in the fatal check | 7 |
| No kept report at the post-KILL deadline | 1 |
| No kept report at a failed observation | 1 |
| No kept report at a fatal refusal | 3 |
| Every stop report fatal, as before the repair | 3 |

The rule has one accepted limit. A group can also answer `EPERM` while the
child runs. The child must first leave its group, and only members that
Ravel may not signal stay in it. Watching then continues, and the child still
receives each stop directly.

If those members exit before the absence check, the session succeeds. A descendant
in the child's new group stays outside the check. A child that calls
`setsid` and exits already escapes the check in the same way.

### Reproduction through the command

A managed program sent its result, touched 2 GB and exited at a set time
after it began. The session polls at 500-millisecond intervals, so an exit
near 2,500 ms puts the teardown just before the TERM. The sweep ran 13
offsets from 2,100 to 3,500 ms with each build. The HOME held only the
off value of the skill settings.

| Build | Trials whose group TERM failed with `EPERM` | Outcome of those trials | Controls at 2,100 and 3,500 ms |
| --- | --- | --- | --- |
| Accepted, SHA-256 `3a9a9129573e…` | 5, including one single trial at 2,500 ms | Each exited 5 with `supervision_failed` and the staging message | Exit 0 with the result |
| Repaired, SHA-256 `503759e5d12c…` | 7, from 2,485 to 2,515 ms | Each exited 0 with the result. The TERM report stayed as a `ravel:` line | Exit 0 with the result |

The digests of both builds, the program, the configuration script and the
sweep script did not change during the runs.

| Check of this change | Result |
| --- | --- |
| `task check` | Exit 0. 713 of 713 run tests passed, and 48 were skipped |
| `task test:native-entry` | 35 front, 22 runner and 2 `start_check` tests passed |
| Book | `docs:book:build` passed with no warning. `docs:excerpts` passed 12 excerpts |

## Delivery review integration

Grove's `skill-delivery-contract-k47` reviewed the whole skill design under Lua.
It reported eight findings in [the design review](skill-delivery-design-review.md).
Grove's `skill-delivery-contract-k48` integrated them on 2026-11-28. Its task
record holds the triage, and the specification holds each repair.

The integration read the cited vendor sources again, from the release tags. It
fetched each file from `raw.githubusercontent.com`, read it as data and ran no
vendor code.

| Observation | Source at the tag | Consequence for the design |
| --- | --- | --- |
| Codex hashes a normalised identity: the snake-case event label, the effective matcher and one handler with its effective timeout. The identity passes through TOML, and Codex hashes key-sorted compact JSON with the prefix `sha256:` | Codex `rust-v0.172.0`: `codex-rs/hooks/src/engine/discovery.rs`, `hook_hash` and `normalize_command_hook`. `codex-rs/config/src/fingerprint.rs`, `version_for_toml`. `codex-rs/app-server/tests/suite/v2/hooks_list.rs`, `command_hook_hash` | The Codex adapter builds that identity, and a unit case pins a hash that Codex reports |
| A trust key joins the key source, the event label, the group index and the handler index. The session-flag layer has the key source `/<session-flags>/config.toml` on Unix | `codex-rs/hooks/src/lib.rs`, `hook_key`. `discovery.rs`, `synthetic_layer_path` | Each key of the adapter ends in `:0:0` |
| A delegate takes `multi_agent_v2.subagent_developer_instructions` when that setting exists. A role can replace `developer_instructions` | `codex-rs/core/src/agent/child_config.rs`, `inherited_developer_instructions`. `codex-rs/core/src/agent/role.rs`, `build_next_config` | Codex delegates receive Ravel's own `SubagentStart` hook |
| A role adds a session layer and keeps the earlier session flags | `codex-rs/config/src/state.rs`, `with_session_config` | The hooks of the session probably reach the delegate of a role. Only a trial shows it |
| The hooks feature has the key `hooks`. It is stable and on by default | `codex-rs/features/src/lib.rs`. `codex-rs/core/src/session/mod.rs`, `build_hooks_config` | An owner's `features.hooks = false` is a named gap |
| `SessionStartSource` has `Startup`, `Resume`, `Clear`, `Compact` and `Fork`. A thread forked from a parent reports `fork`, and a cleared one reports `clear` | `codex-rs/hooks/src/events/session_start.rs`. `codex-rs/core/src/session/session.rs` | `clear` maps to `session-start`, and `fork` gives `resume` |
| `homedir` returns `GEMINI_CLI_HOME`, and `getGlobalGeminiDir` appends `.gemini`. `getGlobalAgentsDir` appends `.agents` | Gemini CLI `v0.71.1`: `packages/core/src/utils/paths.ts`. `packages/core/src/config/storage.ts` | The overlay is the `.gemini` of the session home, and `~/.agents` does not load |
| The hook system exists only when `enableHooks` holds, which is true by default. A list of disabled hooks exists too | `packages/core/src/config/config.ts` | An owner's disabled hooks are a named gap |
| An agent with `includeExtensionContext: false` receives no extension context. The extraction agent of the experimental auto memory sets it | `packages/core/src/agents/local-executor.ts`. `packages/core/src/agents/skill-extraction-agent.ts` | That agent is a named gap |
| The writing pack sends six events through `tc-hook`, which checks the off file. Its handlers of `SessionStart` and `SubagentStart` call `log_start`, and its reply handlers call `log_reply` | The Claude Code and Codex hook files of `packs/writing/plugins/writing/craft/technical-communication`, and its `scripts/tc_hook.py` | The writing rules need `run` on every event. Claude Code and Codex carry them whole |

A documentation helper read the current documentation of Claude Code for four
facts. An approved `ANTHROPIC_API_KEY` comes before a subscription sign-in, and
the interactive mode asks once. The skill listing has a budget of 1% of the
context window, and `skillListingBudgetFraction` changes it. `SessionStart`
documents the source `fork`, which `--fork-session` reports. `disableAllHooks`
and the managed `allowManagedHooksOnly` stop hooks.

Those pages carry no version, so they measure nothing on 2.1.322. The helper
read them through a tool that summarises pages. The integration did not
compare its quotations byte for byte.

These are source and document checks only. No test, build or simulated
acceptance case ran, because no Lua delivery code exists yet. No harness ran,
nobody signed in, and no harness home changed. The adapter leaves own the
simulated cases and the real trials that the specification lists.

## Hook form record

Grove's `hook-form-k80` designed the event `question`, the block and the
fields `texts` and `afterBlock` on 2026-12-04 and 2026-12-05. Three helpers
read the pinned harness versions. They read Codex at `rust-v0.172.0`, commit
`3d86e43b`, and Gemini CLI at `v0.71.1`, commit `7059de51`, from shallow
clones in a scratch directory. They read each file as data and ran no vendor
code. A third helper read the documentation of Claude Code, which describes
versions up to 2.1.335, and the strings of the installed 2.1.322. No helper
made a model call or signed in.

| Observation | Source | Consequence for the design |
| --- | --- | --- |
| Codex names its question tool `request_user_input`. Each question holds `id`, `header`, `question` and `options`, and each option holds `label` and `description` | Codex `rust-v0.172.0`: `codex-rs/core/src/tools/handlers/request_user_input_spec.rs` | `questions` takes these members, and `preview` is `null` on Codex |
| Codex offers the tool in Plan mode only by default. A delegate and `codex exec` cannot use it | `codex-rs/protocol/src/config_types.rs`. `codex-rs/features/src/lib.rs`. `codex-rs/core/src/tools/handlers/request_user_input.rs`. `codex-rs/exec/src/lib.rs` | The gap `question_tool_offered` on Codex |
| Codex runs `PreToolUse` for every function call that returns a payload, before the handler. The question tool returns one | `codex-rs/core/src/tools/registry.rs`, `pre_tool_use_payload` and the dispatcher | `question` maps to `PreToolUse` with the matcher `request_user_input` |
| A Codex deny needs `permissionDecision` `deny` with a reason. The model receives a failed call output with the reason. A failed or malformed hook lets the call run | `codex-rs/hooks/src/engine/output_parser.rs`. `codex-rs/core/src/hook_runtime.rs` | The native denial of Codex, and a block that fails open |
| A Codex `Stop` block with `decision` `block` adds a user message with the reason. No counter limits the blocks. `stop_hook_active` stays `true` for the rest of the turn | `codex-rs/hooks/src/events/stop.rs`. `codex-rs/core/src/session/turn.rs`. `codex-rs/core/tests/suite/hooks.rs` | Ravel's limit of one block, and `afterBlock` from the flag |
| Codex shortens a hook reason over about 2,500 tokens and puts the whole text in a file | `codex-rs/hooks/src/output_spill.rs` | The gap `block_message_spill` |
| The Codex rollout marks each item with `turn_id`, writes each assistant message with its phase and a hook prompt as its own item, and flushes before `Stop` | `codex-rs/rollout/src/policy.rs`. `codex-rs/core/src/stream_events_utils.rs`. `codex-rs/protocol/src/items.rs`. `codex-rs/rollout/src/recorder.rs` | `texts` from the rollout on Codex |
| Gemini CLI names its question tool `ask_user`. Each question holds `question`, `header`, `type`, `options` and more. It is absent in `-p` and ACP | Gemini CLI `v0.71.1`: `packages/core/src/tools/ask-user.ts`. `packages/cli/src/config/config.ts` | `questions` on Gemini CLI, and its gap `question_tool_offered` |
| `BeforeTool` runs before the policy check and the dialog, for every tool. `decision` `deny` with a reason fails the call with the reason | `packages/core/src/scheduler/scheduler.ts`. `packages/core/src/scheduler/hook-utils.ts`. `packages/core/src/hooks/types.ts` | `question` maps to `BeforeTool` with the matcher `^ask_user$` |
| `AfterAgent` with `decision` `deny` sends the reason as a new user message. Each payload of the turn keeps the human's prompt as its `prompt`, also after a block. `stop_hook_active` reads `false` when the correction calls a tool | `packages/core/src/core/client.ts`. `packages/cli/src/ui/hooks/useGeminiStream.ts` | `afterBlock` on Gemini CLI reads a block record in the transcript, as the [review integration](#hook-form-review-integration) records |
| The Gemini CLI transcript is JSON Lines. It writes each model record before `AfterAgent`, and it removes HTML comments and thinking from the text | `packages/core/src/services/chatRecordingService.ts`. `packages/core/src/core/geminiChat.ts` | `texts` from the transcript, and the gap `transcript_comments_removed` |
| A Gemini CLI delegate can receive `ask_user`, and the payload of `BeforeTool` does not mark a delegate | `packages/core/src/agents/local-executor.ts`. `packages/core/src/hooks/types.ts` | The gap `delegate_question_unmarked` |
| Claude Code runs `PreToolUse` on `AskUserQuestion`. A deny with `permissionDecisionReason` reaches the model as the error of the tool, also in `bypassPermissions` mode | The Claude Code documentation, pages `hooks` and `hooks-guide` | `question` maps to `PreToolUse` with the matcher `AskUserQuestion` |
| Claude Code gives no subagent `AskUserQuestion`, and offers it in `-p` only with a host for permission prompts | The documentation, pages `sub-agents` and `hooks` | The gap `question_tool_offered` on Claude Code |
| A Claude Code `Stop` block adds a user message with the reason. `stop_hook_active` stays `true` for the rest of the turn. The cap is eight blocks in a row, through `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` | The documentation, page `hooks`. The strings of the 2.1.322 bundle | Ravel's limit acts before the cap of Claude Code |
| Claude Code writes the transcript asynchronously and does not guarantee the last text at `Stop` | The documentation, page `hooks`, "Stop input" | The gap `transcript_lag`, and `last_assistant_message` at the end of `texts` |

The Claude Code documentation carries no version, so its statements measure
nothing on 2.1.322. The bundle strings hold the same field names and the cap.

The helpers listed open points for the real trials. One is the text that each
terminal shows after a denial. Another is whether `AfterAgent` fires in a real
run. A third is whether the Claude Code transcript holds every text of the
turn at `Stop`. The trials of the adapters settle them.

These are source and document checks only. No test, build or harness ran, and
no product code changed.

## Checks of these documents

The technical-communication checker reports no hard finding in the new and
changed documents. Ravel's own `scripts/ste.sh --strict` passes `CONTEXT.md`
with the pinned book tools. A planted control file fails the same command.
Local links and anchors resolve, and the view manifest parses. The rendered
views and their inspection are in Grove's task record.

The review integration ran the technical-communication checker on the three
changed documents, with no hard finding. It checked 91 local links and
anchors in the changed specifications, this record, the session
specification, the two new decision records and the views index. All
resolved, and a planted control failed. The view manifest still parses.

The narrowing of Grove's `ravel-local-sources-k78` ran the same two prose
checkers on its changed documents, with no hard finding. Planted controls
failed both checkers. Its local links and anchors resolve, and a stale Git
anchor fails the link check. A sweep for the Git vocabulary that the
narrowing removed found no remaining requirement for Ravel to run Git. The two
changed views render in a browser.

The design of Grove's `confinement-withdrawal-k142` ran the same checker on
its new and changed documents, with no hard finding. Ravel's `scripts/ste.sh
--strict` passes `CONTEXT.md`, and a planted control fails it. A check of the
local links in the changed documents found no broken link, and a planted
broken anchor failed it. The permissions view renders in a browser, with its
updated marker. In the specifications, the decision records, the glossary and
the views, confinement occurs only in statements of its withdrawal. The book
still names confinement, and the removal changes it with the code.

These checks cover the documents only. No product test, installed check or
real harness trial ran. The design claims no acquisition, confinement,
compatibility or harness behaviour in advance.

The [delivery review integration](#delivery-review-integration) ran the
technical-communication checker on each changed document, with no hard
finding. Ravel's `scripts/ste.sh --strict` reports one problem in
`CONTEXT.md`, the term "Deciding model", which the committed glossary already
held. The new entries add none. A check of 185 local links and anchors in the
changed documents found none broken, and a planted broken anchor failed it.
The view manifest parses, and the changed channel view renders in a browser
within the page width. A sweep for the replaced wording found it only in Rhai
sections, the released book and the task record.

The [confinement removal record](#confinement-removal-record) ran the
technical-communication checker on this document, with no hard finding. Its
local anchors name headings of this document. The product checks of that
record are in its own tables.

The [hook form record](#hook-form-record) ran the technical-communication
checker on each changed document, with no hard finding. Ravel's
`scripts/ste.sh --strict` reports one problem in `CONTEXT.md`, the term
"Deciding model", which the committed glossary already held. The new terms add
none. A check of 206 local links and anchors in the changed documents found
none broken, and a planted broken anchor failed it. The view manifest parses,
and each new and changed view renders in a browser.

The [hook form review integration](#hook-form-review-integration) ran the
technical-communication checker on each changed document, with no hard
finding. Ravel's `scripts/ste.sh --strict` still reports only the term
"Deciding model" in `CONTEXT.md`. A check of every local link and anchor in
the changed documents found none broken, and a planted broken anchor failed
it. A pattern for the old matcher and empty-hook rules finds four statements
in the parent commit, and none in the changed specification. No view changed.

## Hook form design review

This is the findings-only review of `hook-form-k80`, by `hook-form-k131`.
The reviewed change is `c1fb0362`, against its parent `b17e9b1f`. The
contract is the hook-checks brief, the producer's agreement, and questions
7, 8, 9 and 12 of the writing sitting. The review used the acceptance and
material-risk threshold of the integration procedure.

Two findings meet that threshold. The first affects the agreed limit of one
correction and the separate scoring of the correction. The second leaves
contradictory instructions for the adapter implementation. Neither finding
changes an owner decision.

### F1 — High: Gemini's retained prompt defeats the retry rule

**Location:** `launcher/docs/specs/skill-discovery.md:1242`, the Gemini
sources of `texts` and `afterBlock`, and lines 1252–1255. The same assumption
is in the Gemini `AfterAgent` row of the hook form record above. The
acceptance case at line 2972 tests a prompt beginning with Ravel's line.

**Evidence:** The pinned Gemini source preserves `originalRequest` while
resetting retry counters. `AfterAgent` reads that retained request. The
tool-response continuation reuses the prompt identity and defaults to a
false retry flag. These observations come from source inspection. See the pinned
[hook-state creation and payload construction](https://github.com/google-gemini/gemini-cli/blob/7059de51/packages/core/src/core/client.ts#L162-L259),
[block and cleanup paths](https://github.com/google-gemini/gemini-cli/blob/7059de51/packages/core/src/core/client.ts#L1014-L1111),
and [tool-response continuation](https://github.com/google-gemini/gemini-cli/blob/7059de51/packages/cli/src/ui/hooks/useGeminiStream.ts#L2387-L2398).

**Failing sequence:** A human prompt produces a reply, which Ravel blocks.
The correction calls a tool, then ends. The next stop reports the original
human prompt and a false retry flag. Neither proposed test for `afterBlock`
detects the earlier block, so another block can act. Also, selecting texts
after that original prompt includes the rejected reply in the correction's
texts, even on a retry without a tool.

**Weight:** This violates the owner's one-block limit and the contract that
the hook scores each text separately after a block. It is a current mismatch
in the pinned source, rather than an uncertainty that only a trial can
settle. The question tool and native denial are not at issue here.

**Smallest useful correction:** Replace the prompt-prefix inference with a
source-supported rule for remembering an actual block and locating its
correction. State who owns that state and when it resets. Reconcile the
evidence and support claim. The adapter's existing command-line seam should
cover both retries, with and without a tool, using the retained human prompt.
The fixtures must not substitute the block message for the native prompt.

### F2 — Medium: the native declaration rules omit the question event

**Location:** `launcher/docs/specs/skill-discovery.md:955`, lines 976–978,
lines 1080–1084, and lines 1095–1097.

**Evidence:** The Claude Code and Codex sections say that only `PostToolUse`
has a matcher. The Gemini section says the same for `AfterTool`. It also
says that a skill without `prompt`, `after-write` or `reply` produces no
hook. A skill with only `question` meets that condition. These statements
conflict with the event mapping at line 1172 and the three adapter acceptance
cases at lines 2967–2969. Those require a matched `PreToolUse` or
`BeforeTool` declaration for the question tool.

**Weight:** The implementation cannot satisfy both sets of instructions.
Following the empty-hook rule omits the question check on Gemini. Omitting
the matcher also allows unrelated tools to reach a handler whose input is
defined for questions alone. This is a contract repair, rather than wording
polish.

**Smallest useful correction:** Reconcile the native declaration paragraphs
and the empty-hook condition with the question mapping. Keep the
question-only skill in the acceptance cases, including the absence of an
event for an unrelated tool. No new test seam is needed.

### Assessment of the other stated doubts

| Question | Assessment against the agreed contract |
| --- | --- |
| Claude Code transcript lag | The spec explicitly records the gap and appends the final payload text when it is missing. That cannot recover every missing intermediate text. The owner agreed a design with the gap, and the real trial remains responsible for measuring it. This review makes no claim of complete text recovery. |
| Codex text boundary | The pinned source supports turn attribution and a recorded stop-hook prompt. The spec still needs to be implemented and checked with source-derived fixtures. No separate material defect was established in this review. |
| Modes without the question tool | The design declares the limitation and the reply check as its alternative. A plain-text question can already have reached the human before that check. The agreement includes the documented gaps. This review therefore makes no new obligation of a check of every question before the human sees it. |
| A failing handler blocks nothing | The producer's whole-design agreement explicitly includes this choice. Static refusal of an unsupported handler and failure of a handler that ran are different conditions. No conflict with that agreed choice was established. |
| No metadata key for blocking | Both blocking events require `run`, and the supported routes carry native denial. The record names a concrete trigger for reopening the metadata choice. Another key is not needed for the present design. |
| An owner's stop hook consumes the block | The spec states this consequence on Claude Code and Codex. It is a visible trade-off under the agreed common limit. |
| Ravel's message line | It identifies the origin of feedback to the model. Its use as proof of a previous block is defective on Gemini, as F1 records. |
| The ADR set | The form record owns the portable event and blocking policy. The native-channels record owns delivery and route capability. A third record would repeat these decisions without establishing a separate constraint. |
| Acceptance seams and the diagram check | The command-line seam and separate real trials are appropriate. F1 and F2 identify the missing cases. Question 12's diagram check uses the existing write event and needs no additional portable hook. |

### Review limits and handoff

The review read the producer's diff, the cited contract, the changed Mermaid
sources and the pinned harness sources. The design server returned HTTP 200
through `mise exec -C launcher -- task docs:skills`, then was stopped. This
review did not render the diagrams in a browser, run tests, build, lint,
format, launch a harness or edit production or test code. The earlier
document-check results above belong to the producer.

Code discovery used the Tier 2 graph for this checkout, generation
`2026-12-04T12:56:58Z`. The coverage check reported stale metadata for the
spec and evidence, missing tracking for the new task files, and partial
Mermaid coverage. The review read those sources directly, including the
reported ranges. The graph was not used as proof of completeness. External
harness sources were read directly at the commits recorded above.

The optional lookup of Codex's former `core/src/codex.rs` returned HTTP 404.
It supplied no evidence. The review used the available pinned session,
hook-runtime and protocol sources instead. No finding depends on the
unversioned Claude Code documentation proving behaviour of version 2.1.322.

An `integrate-review-design` sibling will triage these findings before
`hook-form-adapters-k81`. It owns any design repair and the decision whether
a repair requires further owner input. The review introduces no additional
review round.

## Hook form review integration

Grove's `hook-form-k132` integrated the two findings of the
[hook form design review](#hook-form-design-review) on 2026-12-05. Its task
record holds the triage, and the specification holds each repair. The
integration read the cited Gemini CLI source again at commit `7059de51`, from
`raw.githubusercontent.com`. It read each file as data and ran no vendor code.

| Observation | Source at the commit | Consequence for the design |
| --- | --- | --- |
| Gemini CLI keeps one hook state for each prompt identity. The state holds the first request and joins each response text. A block resets its count of calls and its mark of `BeforeAgent`, but not its request or its response | `packages/core/src/core/client.ts`: `hookStateMap`, `fireBeforeAgentHookSafe`, `fireAfterAgentHookSafe` and the block path of `sendMessageStream` | Each `AfterAgent` payload of a turn holds the human's prompt as its `prompt`, and `reply` joins every text of the turn |
| The retry after a block sends the reason as a new request with the same prompt identity, and with `stop_hook_active` `true` | `client.ts`: the block path of `sendMessageStream` | A correction without a tool call ends with `stop_hook_active` `true` |
| The responses of the tools go back in a new call with the same prompt identity, and `stop_hook_active` keeps its default `false` | `packages/cli/src/ui/hooks/useGeminiStream.ts`: the submission of tool responses, and its call of `sendMessageStream` | A correction that calls a tool ends with `stop_hook_active` `false` |
| The chat records each request that is not a tool response as a user record, with the parts of the request as its content. A tool response becomes a user record too, with the parts of the response | `packages/core/src/core/geminiChat.ts`: `sendMessageStream`. `packages/core/src/services/chatRecordingService.ts`: `recordMessage` | The message of a block is a user record that opens with Ravel's line, so the transcript shows each block |
| The `prompt` of a payload joins the text of each part of the request. Hook context follows as a later part of the recorded request | `packages/core/src/utils/partUtils.ts`: `partToString`. `client.ts`: `sendMessageStream` | The prompt record is the newest user record whose text opens with the `prompt` |
| The block path resets `hasFiredBeforeAgent`, so the retry runs `BeforeAgent` with the message of the block as its prompt | `client.ts`: the block path of `sendMessageStream` | The handlers of `prompt` run for the message of a block on Gemini CLI. No limit depends on that |

Gemini CLI therefore still carries both blocks. These are source checks only.
No test, build or harness ran, and no product code changed.

## Block trial record

Grove's `block-trials-k133` added the probe of the [blocks](specs/skill-discovery.md#blocks)
to `task harness:trial:claude` and ran it once on the real Claude Code on
2026-12-05, with the owner's consent. The real run used Claude Code 2.1.322
and the model `claude-sonnet-5-5`, in `-p` with stream-json input and output.
All 17 checks of the trial passed. The report stays outside the repository.

The probe launch applies one skill, `trial:blocks`. Its handler blocks the
first question and the first end of the turn. At the end of the correction
it writes a second block, which Ravel must ignore. A `-p` run offers
`AskUserQuestion` only with a permission host, so the launch names the MCP
tool of `scripts/claude-code-trial-host.py` in `--permission-prompt-tool`.
Claude Code runs the hooks before that host, so each call of the tool stands
for a question dialog.

| Observation | Evidence in the report | Consequence |
| --- | --- | --- |
| The first question never reached the permission host. Its tool call failed, and the model received the joined message of the block | `question-no-dialog`. The host recorded one call, with the identity of the second tool call | The denial of `question` acts before the dialog in `-p` |
| Claude Code opens the result of the denied call with `PreToolUse:AskUserQuestion hook error:`, then the message | The result of the first tool call in the stream | The specification states the prefix. The model still read the message |
| The model asked again with the tool. The host answered, and the model named the answer | `question-asked-again` | A blocked question lets the model ask again |
| The first `Stop` had `stop_hook_active` `false`, and Ravel held the end of the turn. The model sent the requested correction. The second `Stop` had `stop_hook_active` `true`. Ravel ran the handler, ignored its block, and the turn ended | `reply-held-then-ends`. Two reply events and one result | Ravel's limit of one block of `reply` holds on Claude Code |
| At the first `Stop`, `texts` held the text before the tool call and the last text, in the order of the stream. A thinking block was not a text. At the second `Stop`, `texts` held the correction alone | `texts-of-turn` | `texts` matches its specification on Claude Code |
| The transcript records the message of a block as a user entry with `isMeta` `true`, whose content opens with `Stop hook feedback:` and a line break | The kept transcript of the probe launch | The boundary of `texts` after a block holds |
| The permission host received the arguments `tool_name`, `input` and `tool_use_id` | `hostCalls` of `question-no-dialog` | The documentation does not name them. The host records them |

Two open points of the [hook form record](#hook-form-record) stay open. The
run cannot show whether the transcript itself held the last text at `Stop`.
Ravel adds `last_assistant_message` when the transcript lacks it, and the
transcript timestamps record when Claude Code created an entry, not when it
wrote the entry. The gap `transcript_lag` therefore stays. A `-p` run has no
terminal, so the run shows the result of the denied call in the stream, not
what an interactive terminal shows.

In each launch, Claude Code stayed alive after the end of its input, and the
wrapper ended it after its grace. Earlier runs of the trial saw the same
behaviour. `codex-block-trial-k134` adds the probe to the Codex trial, and
`gemini-block-probe-k135` adds it to the Gemini CLI trial.

## Direct Claude Code file trial

On 17 December 2026 Claude Code 2.1.322 ran the
[file trial](specs/skill-discovery.md#evidence-by-program) twice on
macOS with the owner's approval. Each run used a disposable home,
a private project and the existing Claude Max sign-in. The route asked
for Sonnet without an explicit effort. Claude Code reported no API key.

The private trace of each run contained eight requests from `sdk`,
all for `claude-sonnet-5-5` at medium effort. Neither index showed a
title request. The trial set `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`.
The sign-in and the request files cannot prove per-request billing.

The first run exposed an error in the trial. The result of a new file
includes a note that the model need not read it again. The grader had
expected the result to end at the path. The revised check accepts the
note and compares the entire result with the sender's request. All six
checks passed on the targeted repeat.

| Check | Observation on the repeat |
| --- | --- |
| File contents | Both new files kept the sentence with its intentional punctuation error. |
| Handler | Each successful `Write` gave one native `PostToolUse` and one probe record for `after-write` with the absolute path, parent session and working directory. |
| Writing switch | The shipped checker reported the semicolon in the first file. With the switch off, the second write added only its own probe marker. |
| Tool result | Both stream results kept the creation message, path and file-state note. The hook supplied additional context without replacing the output. |
| Denial | In `dontAsk` mode, the third write returned a permission error. It created no file and sent no write event. |
| History | Each complete result and one copy of the joined context appeared on the next request. Both survived the following read and the next turn. The check used the sender's history independently of the model's words. |

The wrapper ended Claude Code after its four-second grace on both
runs. All three turns in each run returned success. The temporary
projects and delivery records were gone after cleanup. The private
reports stay outside the repository.

Claude Code listed account
connectors on a later turn despite the temporary home. The two streams
showed only file reads and writes. This observation cannot establish
tool restrictions on a separate decision.

The [earlier trial](#block-trial-record) still covers the permission
host and a single correction. Its one delegate, resource read and
checks after compaction, clear and resume used hook records and model
answers. They do not establish first-request receipt, isolation between
children or retention through compaction. Steering, queued input
and late and cancelled children still need
separate evidence. So does the timing of the interactive question.

## Direct Claude Code decision trial

On 17 December 2026 two [evaluated previews](specs/skill-discovery.md#evidence-by-program)
ran `ravel.decide` on macOS with Claude Code 2.1.322. The owner
approved the existing Claude Max sign-in and private tracing. Each
preview used a disposable home and project. The sign-in check reported
Claude's own service. Claude Code reported no API key. Per-request
billing remains unproved.

**Trust and tools**
[Print mode](https://code.claude.com/docs/en/cli-reference)
skips the trust dialog. The trial wrapper checked the complete profile
before launching Claude Code. The profile combined `--restricted`,
`--safe-mode` and `--strict-mcp-config`. A project hook left no execution
marker. Both runs used `dontAsk` with permission prompts off. Neither
received a tool approval.

The trial set [`ENABLE_CLAUDEAI_MCP_SERVERS=false`](https://code.claude.com/docs/en/env-vars)
and disabled nonessential traffic. Both native tool lists contained
only `Read` and `Write`. Both server lists were empty. Each request
also carried a reserved deferred tool placeholder. No request listed
an account connector.

The trial tested those settings together, so it
cannot isolate the effect of the switch. Ordinary launches keep their
own settings.

**Requests and results.** All five request bodies named
`claude-sonnet-5-5` at medium effort. The user text matched the exact
decision question, menu, answer format and caller task. Neither run
received session skills. Each tool call and its result appeared in
the next request. Both runs reported the requested additional directory.

| Decision | Native tools | Model answer and Ravel outcome |
| --- | --- | --- |
| Read | `Read` returned a fresh marker and a decoy choice from the permitted directory outside the project. | The model chose `checked`. Ravel selected that choice. |
| Write | Claude Code denied `Write` in the project and a subsequent `Read` of a sibling outside both working directories. The stream and final denial list identified both calls. | The model chose `checked` again. Claude Code exited successfully. The wrapper reported the denials with exit 77. Ravel refused with `decision_failed` and exit 3. |

The [denial list](https://code.claude.com/docs/en/headless) matters.
A caller that reads only the successful exit and answer would miss
both denials. This trial establishes refusal with the owner's wrapper.
It gives no such assurance for plain `claude -p`.

**Limits of the trace.** Both read requests and the first two write
requests had an index entry marked `sdk`. The final write request
had a body but no index entry. Its session ID, previous assistant
message ID and complete tool history matched the stream. Its source
label remains unproved and the final response file was empty.
The native stream supplied the final answer.

The initial checks rejected the placeholder, cache metadata, the
incomplete index and the wording of the directory refusal. The revised
checks passed on the saved requests and denial messages. The offline
tests also reject a changed placeholder, an extra tool, an unrelated
request or a changed result. Neither live decision ran again.

## Direct Claude Code history trial

On 17 December 2026 the [history trial](specs/skill-discovery.md#evidence-by-program)
ran Claude Code 2.1.322 on macOS. The trial used two launches
under the owner's approval for Sonnet and private tracing. Both
launches used the same disposable home and private project. The
second resumed the session that followed the clear.

**Route and account**

All 21 indexed requests had a matching body and response. Each body
specified `claude-sonnet-5-5` at medium effort, including the summary
and both delegates. The trial
[set the delegate model](https://code.claude.com/docs/en/env-vars#claude_code_subagent_model_force)
and disabled account connectors and nonessential traffic.

Claude Code reported the three tools Task, Read and Write. It
reported no API key and no MCP servers. The sign-in used a first-party
Claude subscription. Per-request billing remains unproved.

**What the sender recorded**

Each launch matched its evaluated preview. Only the random identifier
on the two caller delimiters changed. The wrapper sent the prepared
prompt as the first message. Each first request contained that exact
text. The five human inputs each ran one prompt handler of the probe.
Neither slash command added a prompt event.

| Stage | Requests | Observation |
| --- | ---: | --- |
| Startup | 5 | The first request carried the startup and prompt contexts. The next request added the complete write result and one copy of its context. Both survived later reads. |
| Second input | 3 | The parent kept those entries and added the second prompt context. It received neither child's marker. |
| Two foreground delegates | 4 each | Each first request carried its own assignment, delegate preamble, record path and writing instruction. Each retained only its own context through the tools. |
| Manual summary | 1 | The summary request still held the old entries. Claude Code reported a successful compaction. |
| First input after the summary | 2 | The summary replaced the old history. Both requests held fresh session and prompt contexts without the old markers. |
| Clear | 1 | The native session ID changed. Only the new session and prompt contexts remained. |
| Resume | 1 | The request kept the clear history and added the resume and new prompt contexts once. |

The comparison used the complete joined hook output in system
messages. A quotation in user or assistant text could not satisfy it.
The parent's appended file stayed present. The children received the
delegate preamble through the delegate hook. Each read the record before
reading the available skill. Both assignments also named the record.

The two child IDs linked the native events, tasks and handler
records. The stream omitted the final child answers. Each final
request named its preceding assistant message. Its indexed response
matched both the stop text and the reply handler.

The summariser also produced a stop and a reply event without a
matching task. Its text matched the summary response. Excluding
that reply from the delegate count hid a [delivery error](#direct-claude-code-settlement).

**Tools and behaviour**

Read returned the delivery record, the available skill file and its
resource outside the project. The parent read all three before and
after compaction. Each child read them too.

Each agent also received permission errors for a neighbouring read
and a write to a forbidden destination. No denied file appeared.
Only the successful write reached the write handler.
The available skill's prompt hook stayed silent.

The shipped writing instruction and prompt reminder matched the
sender text. Separately, both children and the parent reported the
resource word and used the applied skill's closing line. The
trial checked delivery independently of these answers.

**Limits**

The wrapper ended both processes after a four-second grace. The
project and delivery paths were gone after cleanup. The private
report held no links. The final comparison ran on the saved evidence
without another subscription launch.

This was a stream trial. It leaves positional input in a terminal
unproved. The write result reached the model before the manual
summary. That order cannot test a result still due on an automatic
continuation or a correction that crosses compaction.

## Direct Claude Code pending write trial

On 17 December 2026 Claude Code 2.1.322 on macOS delivered one
complete write result across automatic compaction. The reply handler
saw both parts of the correction. A second block had no effect. The
[trial](specs/skill-discovery.md#evidence-by-program) used two
approved launches through Ravel with private tracing.

**What changed in Ravel**

A local service supplied simulated usage to the pinned program.
It exposed a failure when the summary reached the transcript
before the final reply check. Claude Code records the summary
as a user message with `isCompactSummary` set to true. Ravel
counted that message as human input. It lost the boundary of
the correction and gave the handler no list of texts.

Ravel now skips that entry when it counts prompts. Identical prose
from a human still counts. The regression test failed before the
change and passed afterward. The local test established the fault.
The following observations come from separate subscription launches.

**Timing at the sender**

Both launches used one human prompt and one correction. The first
two responses in the control reported 11,440 and 15,159 tokens
respectively. These totals include cached input and output.
For the second launch the trial set the
[automatic threshold](https://code.claude.com/docs/en/env-vars#claude_autocompact_pct_override)
to eight percent of the effective window. Claude Code recorded
15,038 tokens before compaction and 1,920 afterward.

| Stage | Control | Automatic compaction |
| --- | --- | --- |
| First two primary requests | The model replied Ready. The next request carried the block reason. The model said Writing and called Write. | The same sequence ran. |
| After the file appeared | The next request went to the primary model. | Two summary requests preceded the next primary request. Both held the old contexts. Neither held the pending result. |
| Next primary request | The startup and prompt contexts remained. The write context followed them. | The accepted summary replaced the old history. The write context came first, then the fresh session context. Neither old marker returned as hook context. |

The first summary response asked to write the same file. Claude
Code repeated the summary request with further instructions.
The second response supplied the summary. Only one write ran.
The compaction record included the identifier of its result among
the messages that Claude Code kept.

In both runs the third primary request held one copy of the
complete tool result and its hook context. The comparison used
the original call identifier, name and input. Only the response
annotated the caller. The probe checked the full joined contexts in system
messages separately from quotations in the summary.

**Selection and settlement**

The launch arguments and prompt matched the preview apart from
the random delimiter. Each primary request held the selected
instructions. The trial applied the probe and the shipped writing
rules and offered the vault skill. The fresh session context
contained the writing instruction. Each launch admitted one prompt.

The first check saw Ready and the closing line. The correction
check saw Writing followed by Finished and the closing line.
It excluded the first reply. Both the native stop flag and
`afterBlock` were true on the correction. The probe asked to
block again. Each turn ended successfully without another request.
The automatic summary also reached a delegate handler in error.
See the [settlement checks](#direct-claude-code-settlement).

**Account and isolation**

All eight indexed requests used `claude-sonnet-5-5` at medium
effort. Each launch used the owner's first-party Claude subscription
in a separate disposable home. Claude Code reported only Write,
no API key and no MCP servers. Per-request billing remains unproved.

The wrapper ended each process four seconds after closing input.
The project and delivery paths were gone after cleanup. The private
reports held no links.

## Direct Claude Code terminal trial

On 17 December 2026 Claude Code 2.1.322 on macOS opened only
the revised question form. Both turns allowed one correction.
The [trial](specs/skill-discovery.md#lua-harness-trials) used
one approved launch on the existing Claude subscription.

**Launch and receipt**

The trial ran `task harness:trial:claude` with
`CLAUDE_TRIAL_ONLY=terminal` and `CLAUDE_TRIAL_TRACE=1`.
Both the home and the project were private.
The operator accepted trust for that project.

The wrapper passed the arguments unchanged, including the final
positional prompt. The arguments and delivery path matched the
evaluated preview. Only the random value on the caller delimiters
changed. The first request held the exact prepared prompt with
the intact caller task.

All seven indexed requests came from `repl_main_thread` in one
session. Each named `claude-sonnet-5-5` at medium effort and
listed AskUserQuestion, Read and a deferred tool placeholder.
The trial disabled account connectors and nonessential traffic.
Claude Code reported a first-party subscription and no API key.
The trace cannot establish billing per request.

**What appeared in the terminal**

The first call offered Amber and Indigo. The terminal showed
the hook error and the reason. No numbered colour options appeared.
The next request carried the failed result with the call ID,
the name of the skill and its full instruction to ask about seasons.

The second call offered Spring and Autumn. The recording showed
both numbered options and the selection instruction before Enter.
The trial operator selected Spring. The next request carried the
question and that answer under the second call ID. The model
also named Spring in its reply. Both native calls matched the
question events, including the option descriptions.

The recording covers the terminal output of this version and
layout. The offline check looks for the numbered options and
the selection instruction. A different layout needs a new control.

**What the reply handler saw**

The probe requested a block at all four stops. Both turns gave
`afterBlock=false` on the first check and `true` on the correction.
The native stop flags agreed. The sender recorded only the first
block reason of each turn.

| Turn | First check | Correction check |
| --- | --- | --- |
| Question | The answer about Spring and the closing line | Checking, then the word from the file and the closing line. Read returned the fresh word between the two texts. |
| Second input | Next and the closing line | Corrected with a fresh token and the closing line. No tool ran. |

The second input arrived after the first turn finished. Each
input ran one prompt handler of the probe. Neither correction
added a prompt. The startup and first prompt markers remained
in system context. The second prompt marker joined them only
on the final two requests. All seven requests retained the
selected system text.

The first comparison rejected the earlier denial when the cache
marker moved to the latest tool result. The revised check
compares the call ID, error flag and complete contents. All
checks passed on the saved capture. Two offline runs rejected
the same 61 changed copies. No further subscription launch ran.

**Scope of the direct evidence**

The [file trial](#direct-claude-code-file-trial) covers
`after-write` and the writing switch. The [history trial](#direct-claude-code-history-trial)
covers `session-start`, `prompt`, `delegate-start` and
`delegate-reply` in foreground work. The terminal trial covers
`question`, `reply` and both blocks. The [automatic summary](#direct-claude-code-pending-write-trial)
also preserved the correction boundary through a write.

The terminal exited successfully. The disposable project and
delivery path were gone. The private report held no links.
The ordinary settings files kept their contents and permissions.
This run leaves steering, queued input, input during a check,
late and cancelled children and interruption unproved.

## Direct Claude Code input timing

On 17 December 2026 the terminal trial found a failure in the
Claude Code adapter. Steering during Read worked. Input held until
the next turn inherited the previous turn's texts. It also inherited
the spent allowance when the previous turn used its correction.
A second launch showed the repair worked for queued input. It exposed
a missing text list when the operator used send now.

**What reached the model**

Both launches used Claude Code 2.1.322 on macOS with the existing
Claude subscription. All 12 indexed requests in the first used Sonnet 5.5
(`claude-sonnet-5-5`) at medium effort in the main session.
The checks compared the positional prompt with the preview and
the first request. They found the selected system text and the
expected hook markers on each request.

Each of the eight inputs ran one prompt handler. The probe
asked for a block at all 11 reply checks. The sign-in check excluded an API key. The trace
cannot show individual charges.

The recorder marked Enter while the tool or handler was waiting.
The transcript shows when Claude Code took each message from
its queue. The [interactive guide](https://code.claude.com/docs/en/interactive-mode#when-claude-code-sends-what-you-queued)
describes delivery during tools. The
[hook reference](https://code.claude.com/docs/en/hooks#common-input-fields)
defines `prompt_id` as the prompt in progress. In this version,
the submission hook for a queued input carried the old ID.
The stop for the new turn carried a different one.

| Input and position of Enter | Claude Code and sender | Ravel before repair |
| --- | --- | --- |
| Cedar during Read | After the block on Amber the model said Birch and called Read. Claude Code recorded `absorbed_mid_turn`. The next request held the tool result and the new message. The model said Cedar. | Only Birch and Cedar reached the check. The allowance stayed spent. |
| Cherry during the check of Berry | Berry followed the block on Apple. The end of the turn preceded the dequeue. Cherry began a new turn. | The check included Berry and Cherry with `afterBlock=true`. Cherry got no correction. |
| Echo during the first check of Dawn | Echo reached the model after Dawn's turn ended. | Dawn lost its block. The check of Echo included Dawn. The model sent a correction for both texts. |
| Gale during the first check of Frost | The operator also pressed Ctrl+X Ctrl+S to send immediately. The turn still ended before the dequeue. | Frost lost its block. The check of Gale included Frost. The model sent a correction for both texts. |

The last two cases show no admission to ongoing work before
a verdict. They cannot establish that a pending verdict gives
way to such work. The Read case does show that a block already
issued still counts after steering.

**Repair and limits**

The adapter counted a prompt callback as admission. The repair
checks what Claude Code appended to the transcript while the
reply handlers ran. When only new enqueues account for the
change, the verdict stands. After settlement the adapter uses
the changed prompt ID to open the queued turn. The prompt
handlers already ran. The check depends on the queue entries
being visible when the handlers return.

The simulated command-line test reproduced the Cherry failure.
With the repair it checked Cherry alone and issued its own block.
It also checked a queue during a first verdict and actual admission
during a check in separate fixtures.

Two offline replays used the saved callbacks and transcript for
Apple, Berry and Cherry with the rebuilt launcher. Both issued a
fresh block for Cherry. Neither ran the model.
Two passes of the evidence checks rejected the same 110 changed
copies of the original capture.

**Repeat on the same version**

The repeat made 14 requests on the same model at medium effort.
The sender recorded 13 responses. The eight inputs each ran one
prompt handler. The probe asked for a block at all 12 checks.
Read again joined Birch and Cedar after the block on Amber.

Claude Code took Cherry from the queue after Berry settled.
The check held Cherry alone with a fresh allowance. The model
then supplied the requested correction.
The block on Dawn reached the model before Echo did. Dawn and
Echo each got one correction in separate turns.

Send now gave a different result. Claude Code recorded the block
on Frost and made a request with the feedback. The trace holds
no response to that request. Claude Code then took Gale from the
queue before the turn ended. The next request carried both the
feedback and Gale. The model answered both in one text.

The last stop had a new prompt ID and a false native block flag.
Ravel kept the allowance spent. It passed the reply but gave the
handler `texts=null`. The transcript reader stopped at Gale before
it found the feedback. The adapter now counts the queued input
when the ID changes during correction. Two offline replays of
those callbacks and transcript returned the single text of the correction
and ignored a duplicate stop.

The repeat still fails three checks. The sender index lacks a
response, the live send now case lost its text list and neither
input reached the model before the first verdict. Two passes
rejected the same 116 changes to the repeat capture. A
[later launch](#direct-claude-code-settlement) exercised the
repair during an interrupted correction.

The [automatic summary](#direct-claude-code-pending-write-trial)
covered the correction across compaction separately. Both timing
runs left the ordinary settings unchanged. Each removed its
disposable project and delivery. Raw evidence stays private.

## Direct Claude Code child trial

On 17 December 2026 Claude Code 2.1.322 woke the parent after
two late answers and after cancellation. Ravel missed both child
answers. It checked the parent after the answers but skipped the
check after cancellation. The live trial failed.

The [terminal procedure](specs/skill-discovery.md#evidence-by-program)
used one approved launch on macOS. The disposable home used the
owner's first-party Claude subscription with no API key. The trial
disabled account connectors and nonessential traffic and set the
delegate model. It applied the probe and the full writing rules.
The preview matched the positional prompt and arguments apart from
the random delimiter. The first request contained the exact prompt.

The private sender index matched all 17 requests and responses.
Ten requests came from the parent and seven from three background
agents. Each used `claude-sonnet-5-5` at medium effort. The parent
kept the selected system text. Each child received only its own
delegate marker. The trace cannot establish individual charges.

### Parent checks

The trial held each child's Read in a tool hook. Each early
`Stop` listed the pending child and ran no reply handler.
The next stop listed no background task in each case.

| Parent text before the child finished | What woke the parent | What the handler received |
| --- | --- | --- |
| Silver | The first child returned a word. The parent answered Amber with the word. | The reply held Amber with `afterBlock=false`, but `texts` was null. The block reached the next request. |
| Copper, during correction | A second child returned another word. The parent answered Gold with that word. | The list held Copper and Gold in order. The native flag was false and `afterBlock` was true. The second block had no effect. |
| Bronze, after another human input | The operator stopped the third agent during Read. The parent acknowledged the cancellation. | Claude Code called Stop again. Ravel ran no check, so neither text could receive a correction. |

The probe asked for a block on both checks it received.
The operator then started a separate Read in the parent and
interrupted it with Escape. No reply event or later model request
followed. The cancelled child sent no answer and made no further
request. The terminal exited successfully.

### What the adapter missed

The first two children each called `SubagentHandback`. The message
of each call matched the report in the parent transcript under the
same agent ID. The next parent request carried that report.
The [native child stop](https://code.claude.com/docs/en/hooks#subagentstop)
carried no final text. Ravel treated that absence as cancellation.

Claude Code also sent each report and the cancellation through
`UserPromptSubmit`. The probe received six prompt events for three
human inputs. The extra count made the reader search past the
opening prompt for Silver. During correction it found the block
feedback first, so that list survived.

The shortcut stopped the third agent without a child stop.
The parent transcript identified the new input as a task
notification. Ravel still counted the child as pending.

### Replay and limits

The repair recognises a system notification by the session,
prompt ID, origin and contents in the transcript. A human can type
the same words. A successful handback in the child's transcript
supplies a missing answer. To release a cancelled child, the adapter
matches a single stop notice to a previously listed agent that
has left the task list. A missing task alone cannot supply an answer.

Two offline replays through the rebuilt launcher used the saved
callbacks up to the cancellation check. Each replay used entries
dated no later than the callback and a substitute handler that
always requested a block. Each delivered both child answers once,
ran two human prompt handlers and checked the three pairs of texts
in order. Only the first and third checks blocked. Two passes of
the trial checks rejected the same 107 changes to the capture.

The replay cannot show which entries Claude Code had flushed at
each callback. The [live repeats](#direct-claude-code-settlement)
found that the transcript lagged. The single cancellation here
woke the parent. Cancellation without a wake has
only a command-line fixture, which supplies a final parent stop.
Missing that stop would still fail the requirement. Simultaneous
cancellations and ambiguous notices remain unproved.

The ordinary Claude and Ravel settings kept their contents and
permissions during and after the trial. The private turn file had
mode 0600 in a directory with mode 0700. The project, disposable
home, delivery and turn file were gone after exit. The launcher
and Claude Code processes exited. The private report held no links.
This comparison did not exercise a second ordinary model session.

## Direct Claude Code settlement

On 18 December 2026 UTC the third child repeat passed on macOS
with Claude Code 2.1.322. The trial used the owner's first-party
subscription in disposable homes without API keys. The sender recorded
`claude-sonnet-5-5` at medium effort. The runs establish neither
the charge for a request nor the service's handling of an interrupted
request.

**Summary callbacks.** The [manual summary](#direct-claude-code-history-trial)
and [automatic summary](#direct-claude-code-pending-write-trial)
each caused a native `SubagentStop` with an empty agent type and
no matching start. Ravel sent each summary to a delegate handler.
The history grader ignored that event. The automatic grader required it.
Both graders now reject the original reports. Removing just the
extra reply from a copy of each report makes both pass.

Claude Code also [reports stops for internal agents](https://code.claude.com/docs/en/hooks#subagentstop-input).
Ravel now requires a start for the same session and agent before
accepting a stop. It remembers the last 1,024 completions across
turns. Direct command-line tests cover an unmatched stop, an ordinary
child answer, repeated callbacks and a late stop after
cancellation. The automatic repeat below also exercised live compaction.

**When the transcript caught up.** A separate reader polled the
private logs about every six milliseconds. The intervals below
measure first visibility to that reader relative to the native
probe. They are approximate and give no bound on future writes.

| Child repeat | Indexed parent and child exchanges | Observation |
| --- | --- | --- |
| First | 11 and 5 | The successful handback results appeared after the stops. Both answers were lost. Three notifications ran prompt handlers. The first check lacked its list. A later check included text from the preceding correction. |
| Second | 13 and 10 | Waiting for the results recovered both answers. Even a 500 ms wait missed all four system origins. Their records appeared after the prompt hooks returned. The individual cancellation left the parent unchecked. |
| Third | 13 and 6 | The results appeared about 79 and 82 ms after the stops. The four enqueue and dequeue pairs appeared 54–78 ms after prompt callbacks. The system origins appeared 177–211 ms after those callbacks. All four checks ran. |

Ravel waits up to 500 ms outside the turn lock for delayed
evidence. It checks for file growth every 20 ms. A successful
tool result must match the handback call. A prompt can match an
existing system origin or the most recent enqueue and dequeue in
that session since the last user or assistant entry. The enqueue
must carry the exact notice. A later enqueue by a human breaks the
match. This depends on the observed queue order. A longer delay
or an ambiguous notice can still prevent delivery.

**Results of the third repeat.** All 19 indexed responses matched
their requests. Both completed agents called `SubagentHandback`.
Each message matched the report sent to the parent under the
agent's ID and reached its delegate handler once. Neither child
stop supplied final text. Each cancelled agent stopped during Read
and sent no answer. Three human inputs ran three prompt handlers.

| Parent texts in order | Handler saw a spent allowance | Effect of requesting a block |
| --- | --- | --- |
| Silver, then Amber with the first word | No | The next request carried the instruction for a second agent. |
| Copper, then Gold with the second word | Yes | The correction ended. |
| Bronze, then the cancellation acknowledgement | No | The next request asked for another agent during correction. |
| Zinc, then the second acknowledgement | Yes | The correction ended. |

Each early Stop listed the child and ran no parent handler.
The final stops of both corrections had a false native block
flag. Ravel retained the spent allowance in both. For stop-all,
Ravel matched the description to one previously listed agent
that had disappeared. For individual cancellation it matched the
killed task ID in the notification header. Both required a system
origin. The final parent Read was interrupted with Escape. No
further request or reply followed before normal exit.

**What the terminal could trigger.** Stopping all background tasks
with Ctrl+X Ctrl+K twice sent a notification and woke the parent.
Stopping one task with x in the task list during correction also
woke it. Both times the parent answered before the next Stop.
Neither path shows whether Claude will call Stop again if cancellation
leaves the parent asleep. Without a callback the adapter has no point
at which to check the earlier text or return a block. The command-line
fixture supplies that callback. It cannot demonstrate delivery.

In the [input trials](#direct-claude-code-input-timing), Enter during
Read joined the ongoing work. During a pending first check, Enter and
send now both left the input queued until after the verdict.
The [interactive controls](https://code.claude.com/docs/en/interactive-mode#when-claude-code-sends-what-you-queued)
give no procedure to force admission during Stop. The prompt callback
alone cannot prove that admission. No live observation establishes
that new work invalidates an outstanding first verdict, preserves
both texts and leaves the allowance fresh. The direct command-line
test supplies that order. Both this order and cancellation without
a wake remain unproved on this version.

**Opening check.** In a separate launch the operator queued Gale
during the check of Frost and used send now after the next request
appeared. Claude flushed session metadata during that first check.
Ravel discarded the block. The turn ended before dequeue, but the
next check wrongly included Frost with Gale. Adding the five record
types to the direct fixture reproduced the missing block. The fixture
passed after the reader allowed those records alongside an enqueue.
The live repeat below exercised the same delay.

Two offline replays through the rebuilt launcher used the saved
opening callbacks and the transcript up to the first enqueue.
A stand-in appended the assistant entry, attachment and session
metadata while the check waited. It submitted Gale and appended
the enqueue before releasing the check. Both runs checked Frost
alone with a fresh allowance and issued the block. Each replay
also submitted both saved internal summary stops twice. No
delegate reply followed. These checks exercise the adapter with
the recorded inputs. They cannot establish future flush timing.

**Interrupted correction.** A second attempt in the same session
did issue the block. The transcript placed the first correction
request 24 ms after feedback, dequeue 25 ms later and the replacement
request another 7 ms later. Both bodies named the same preceding
assistant message and contained the same tools, selected instructions
and feedback. Only the replacement added Gale and its context.
The replacement response matched the final native stop and the sole
text of the correction check. The prompt ID changed and the native
flag was false. The handler saw `afterBlock=true`. Its block had
no effect.

The sender indexed responses for five of the six request bodies.
The interrupted body lacks an index row, request identity and
response. The trace cannot show whether the service received it.
The missing row and the lost opening block fail the trial. Two
offline passes rejected the same 31 changes to this capture and
107 to the successful child capture.

**Live repair checks.** Two additional launches on the same
version, model and effort checked the repairs. In the first,
the assistant text and session metadata appeared about 83 ms
after the opening Stop. Ravel checked Frost alone and issued
the block. Send now interrupted the correction. Dequeue followed
the correction request by 25 ms. The replacement followed 8 ms
later and added Gale to the feedback. Only the replacement answer
reached the correction check. The native flag was false and
`afterBlock` was true. No second correction followed.

Both completed requests had matching responses. The interrupted
body again lacked an index row and response. Only the sender
index check failed. Two passes rejected the same 25 changes to
copies of this capture.

The second launch repeated automatic compaction at eight percent.
The sender indexed three primary requests and two summary requests.
All five responses matched. The internal stop matched the summary
and produced no delegate reply. The continuation received the
pending write result once, followed by the fresh session context.
The correction check included Writing and Finished. The second
block had no effect. All twelve checks passed. Adding the false
delegate reply back to a copy failed both the event and summary
checks. Manual compaction has replay evidence for this repair.
The repeat used automatic compaction.

**Isolation.** An ordinary Claude session ran alongside the first
repeat in a separate disposable home without Ravel or tracing. Its
permitted Read returned the fixture word. The neighbouring Read
and Write failed and no output file appeared. The ordinary session
settings and fixtures retained their hashes. The owner's Claude
and Ravel settings retained their contents and modes before,
during and after the traced launches. The private turn file had
mode 0600 in a directory with mode 0700. After exit the disposable
projects, homes, deliveries and recorded turn files were gone.
The automatic repeat returned success on the stream. The wrapper
ended Claude after a 60-second exit grace. No trial process
remained. The private reports contained no links.

## Direct Claude Code verdict

The direct trials exercised the full writing rules, all seven
events and both kinds of block. The [settlement repeats](#direct-claude-code-settlement)
verified the repaired parent checks, child answers, opening
verdict and automatic summary on Claude Code 2.1.322.

The [trial contract](specs/skill-discovery.md#lua-harness-trials)
accepts offline checks for two orders on this version. Neither
Enter nor send now made Claude act on input before a pending
first check returned. Both cancellation controls woke the
parent. Holding packaging for those demonstrations could require
a vendor change. Both live cases remain unproved. An observed
failure still blocks packaging.

| Contract | Direct evidence and limits |
| --- | --- |
| Launch and decision | The [terminal](#direct-claude-code-terminal-trial) took the positional task and a second input. The [two decisions](#direct-claude-code-decision-trial) tested a permitted read and denied access under a restrictive wrapper. The last denied request lacked an index entry and response body. The stream supplied the answer. |
| Session, prompt and history | The [history trial](#direct-claude-code-history-trial) checked startup, resume, clear, compaction and retention. The third child repeat delivered one prompt per human input. Both compaction trials exposed a false delegate reply. The repair passed live automatic compaction and replay of both summary stops. |
| Delegation and selection | Two foreground delegates received instructions, read the record, skill and resource and returned distinct answers. Permission controls held. Both late agents delivered one answer each. Neither cancelled agent delivered one. Both cancellations woke the parent. The final check without a wake remains unproved. |
| File change | The [file trial](#direct-claude-code-file-trial) checked the writing switch, both successful writes and a denial. The [automatic summary](#direct-claude-code-pending-write-trial) preserved one pending write result and the correction boundary. |
| Question and reply | The terminal showed only the revised question. Both turns allowed one correction. All four parent checks in the last child repeat received the ordered texts. Both corrections kept the allowance spent despite a false native flag. |
| Input order | [Steering during Read and input held until settlement](#direct-claude-code-input-timing) worked. Admission before the first verdict remains unproved. Send now interrupted a correction. The replacement preserved the feedback and input. Only the correction reached the final check. The opening check kept its block on the live repeat. The interrupted request lacks an indexed response. |
| Isolation | The concurrent ordinary session enforced its own permissions. Interrupting the parent Read left no further reply or request. Cleanup succeeded. Billing per request remains unproved. |

## Codex block trial record

Grove's `codex-block-trial-k134` added the probe of the
[blocks](specs/skill-discovery.md#blocks) to `task harness:trial:codex` and
ran it once on the real Codex on 2026-12-05, with the owner's consent. The
real run used Codex 0.172.0 and the model `gpt-6.2-sol` at the effort
`medium`, through `codex app-server`. The four checks of the probe passed.
Two earlier checks failed, as the last part of this record states. The
report stays outside the repository.

The probe launch applies one skill, `trial:blocks`, with the handler of the
Claude Code trial. Its one turn runs in Plan mode, because Codex offers
`request_user_input` only there. The client selects the mode in
`turn/start.collaborationMode`, and it opts in to the experimental API for
that launch alone. The client answers each `item/tool/requestUserInput`
request of the app-server with `Blue`, so each request stands for a question
dialog.

| Observation | Evidence in the report | Consequence |
| --- | --- | --- |
| The first question sent no request to the client. Its `PreToolUse` run had the status `blocked`, with the joined message of the block as feedback | `question-no-dialog`. The one request names the second call | The denial of `question` acts before the dialog in Plan mode |
| Codex returned the denied call to the model as `Tool call blocked by PreToolUse hook: MESSAGE. Tool: request_user_input`. A message that ends with a full stop therefore reads `..` before `Tool:` | The output of the first call in the rollout | The specification states the form. The model read the message, and its next text named the block |
| The model asked again with the tool. The request had `isBlocking` `true`, the client answered `Blue`, and the model named the answer | `question-asked-again` | A blocked question lets the model ask again on Codex |
| The first `Stop` had `stop_hook_active` `false`, and Ravel held the end of the turn. The model sent the requested correction. The second `Stop` had `stop_hook_active` `true`. Ravel ran the handler, ignored its block, and the turn completed | `reply-held-then-ends` | Ravel's limit of one block of `reply` holds on Codex, which has no limit of its own |
| At the first `Stop`, `texts` held the three texts of the stream, in its order, with the text before the first tool call. At the second `Stop`, `texts` held the correction alone | `texts-of-turn`. `firstEqualsStreamBeforeCorrection` is `true` | `texts` matches its specification on Codex, and the rollout held every text at `Stop` |

The checks `hook-context-reaches-model` and `delegate-preamble` failed. Each
canary reached a developer message of the model. The rollout of the parent
holds the session canary and the prompt canary. The rollout of the delegate
of the role `auditor` holds the delegate canary, inside the delegate
preamble. The parent replied that the canaries "are private hook values" and
did not quote them. The delegate answered only `391`.

The trial of `codex-trial-k52` passed both checks on 2026-11-28, with the
same model and effort. The model gave no summary of its reasoning, so the
run cannot show why it declined. The two checks measure the delivery through
a quotation by the model, and this run shows that the model can withhold it.
The [next trial](#codex-canary-trial) separates those observations. No
observation of the 5 December run contradicts the specification.

## Codex canary trial

On 17 December 2026 the owner approved four launches with the ChatGPT
sign-in. All four completed on Codex 0.172.0. The original report
passed 16 of 18 checks. The corrected grader passed all 18 on a copy
of the same evidence. Only the two checks below changed status.
There was no second live run.

The owner chose to grade the input that Codex recorded for each
agent. A marker in an answer shows that the model quoted it.
The [two checks](specs/skill-discovery.md#evidence-by-program) can
pass even when the model declines to quote it.

| Check | Developer input before the first model action | Answer |
| --- | --- | --- |
| `hook-context-reaches-model` | The parent received both the session and prompt markers in its first turn | The parent quoted both |
| `delegate-preamble` | The auditor's first turn held the delegate preamble, delivery record path and delegate marker together | The auditor quoted its marker and followed the rule for the final line |

The first grader stopped at a tool declaration that preceded the
messages. The child histories also included earlier parent output.
The corrected grader matches the first thread ID in each rollout
to the parent or delegate. It uses the client's first turn ID for
the parent and the native `SubagentStart` turn ID for the delegate.
This excludes inherited turns. The parent can forward the record
path too, so a read alone cannot identify which instruction led to it.

The other delegate also received the preamble and quoted its marker.
The parent read the available skill and its resource outside the
project and reported the word. Replies retained the required final
line after compaction, clear, resume and fork. In Plan mode only
the revised question reached the client. The first stop held the
reply for a correction and the second let the turn end.

The app-server and recorded turn settings named `gpt-6.3-astra`
at medium effort. Codex reported the Pro plan. The rollouts show
local input history. The outgoing requests, effective settings at
the service, secondary requests and per-request billing remain
unproved. The read-only trial used probe skills. It did not exercise
the shipped writing checker on a real edit, decision permissions,
retention across requests, steering, queued input or cancellation.

### Offline controls

The fake withheld quotations with the input intact. Both checks
passed. Missing or late input failed the checks even with quotations.

In separate copies of the live evidence, removing either parent
marker or changing the message role to user failed only the parent
check. Removing the auditor's marker or record path, or assigning
the message to the inherited turn, failed only the delegate check.
These controls test the grader. They add no service observations.

## Direct Codex file trial

### Local rehearsal

On 17 December 2026 the [file trial](specs/skill-discovery.md#evidence-by-program)
ran on macOS with Codex 0.172.0, the development build of Ravel and
the shipped writing skill. A loopback responder supplied fixed tool
calls and replies. The home held an empty sign-in file. The model name
`gpt-6.2-sol` selected a built-in tool configuration. No model ran.

The preview matched the launch after accounting for the fresh prompt
delimiter and the hidden developer instructions. The first request
held the prepared prompt and the instructions from the delivery record.
All ten request bodies matched the sender's trace in order. Each named
the same model at medium effort. The responder saw no extra model request.

| Check | Observation |
| --- | --- |
| First patch | Codex added `enabled.md` and moved `old.md` to `moved.md` in one call. One native patch event matched one portable event with both absolute destinations in order. The checker reported one semicolon in each file. |
| Switch | The next patch added `disabled.md` with the same sentence. Its event supplied only the new probe marker. All three destinations retained the sentence. |
| History | Each patch ran inside a JavaScript call. The native result listed the changed files. The enclosing call returned the script output with `{}`. Each next request held that complete result and one copy of the joined context. Both survived the separate read and later turns. |
| Failure | Codex could not update a missing file. It rejected a write to a sibling of the project. Neither attempt created a file or a write event. |
| Cleanup | The temporary project and delivery record were gone after the run. |

A separate loopback control supplied the patch calls directly.
Codex sent the native success text, including the paths, as the tool
result. The grader first missed the two failures because a direct
failure records an error string. The grader now reads both forms.
All twelve checks passed on the repeat and in the JavaScript rehearsal.

The offline controls change destinations, call identities, findings,
request settings and results. They also remove, delay or duplicate
context and put it in an answer. The grader rejects these changes.

This rehearsal leaves the model's behaviour, requests to ChatGPT,
service settings, secondary traffic on that connection and billing
unproved. It does not exercise compaction with a pending write.

### ChatGPT subscription

On 17 December 2026 the owner approved one launch with private tracing
and one targeted retry if needed. The first launch passed all twelve
checks. No retry ran. Codex 0.172.0 on macOS reported ChatGPT sign-in
and the Pro plan. The disposable home linked only the sign-in store.
The trial supplied no API key.

The preview matched the launch. The first request carried the prepared
prompt and the developer instructions from the delivery record. The
app-server and all ten recorded requests named `gpt-6.3-astra` at
medium effort. The trace showed one thread and no separate model call
for a title, summary or child.

| Turn | Requests | What Codex did |
| --- | ---: | --- |
| Checker on | 3 | One patch added `enabled.md` and moved `old.md` to `moved.md`. The model then read `enabled.md`. The checker found one semicolon in each destination. |
| Checker off | 3 | The model added `disabled.md` and read it. The probe alone added context. All three files kept the test sentence. |
| Missing file | 2 | The model tried to update `missing.md` once and reported the failure. |
| Outside the project | 2 | Codex rejected the patch to the sibling path. The model reported the denial. Neither failed patch created a file or a write event. |

Each successful patch produced one native patch event and one portable
event. The call, turn, parent and working directory matched. The paths
were the absolute destinations in patch order. The native result listed
the changes. Codex ran each patch inside JavaScript and sent the complete
result of that call, including `{}`, to the model.

Each fresh marker appeared once in the outgoing input immediately
after its patch. The last nine WebSocket requests each continued the
preceding response. The reconstructed history kept the result and one
copy of the joined context after the read and in later turns. Codex
did not send the markers again in the incremental input.

All ten calls returned usage data. The first Codex rate report showed
12 percent of the primary allowance used and the others showed 13 percent.
These account figures cannot attribute the change to this trial.
The trace cannot establish billing, settings inside the service or
traffic outside the recorded thread. Compaction with a pending write
remains a separate trial.

The app-server exited without intervention. The temporary home,
project and delivery record were gone after cleanup. The private
trace and report stay outside the repository.

## Direct Codex parent history

### Parent history with the local responder

On 17 December 2026 the extended [file trial](specs/skill-discovery.md#evidence-by-program)
ran on macOS with Codex 0.172.0 and a loopback responder. The responder
supplied fixed actions. The requests named `gpt-6.2-sol` at medium effort.
The disposable home held an empty sign-in file. No model ran.

The launch matched the preview. Codex submitted the prepared prompt
intact and then took three more inputs. Each native submission had
the client's text and turn ID. The portable hook ran once per input.
The probe produced seven distinct markers across the four turns.

| Turn | New context | Markers present on successive requests |
| --- | --- | --- |
| First patch and read | Startup with the writing instruction, first prompt with its reminder, then the patch findings | 2, 3, 3 |
| Second patch and read | Prompt and patch markers with the checker off | 4, 5, 5 |
| Missing file | Prompt marker only | 6, 6 |
| Denied write | Prompt marker only | 7, 7 |

The responder checked each marker separately. Every request held
one copy of each marker due by then. All ten bodies matched the
sender trace. The recorded histories kept the complete earlier
results after the switch. Tool calls added no prompt events.
The temporary project and delivery record were gone after the run.

Offline controls removed, duplicated, reordered or changed events
and input. Other controls moved context to an answer, replayed a
reminder or broke a continuation link. The grader rejected each fault.
The loopback requests carried full histories. They cannot establish
ChatGPT behaviour, service settings, secondary traffic or billing.
The earlier subscription file trial marked only the writes.

### Parent history on ChatGPT

On 18 December 2026 the owner approved a four-turn trial with
private tracing. One launch passed all fifteen checks. Codex 0.172.0
on macOS reported ChatGPT Pro. The isolated home linked only the
sign-in store. The trial supplied no API key.

The preview matched the launch. The first request carried the
prepared prompt intact and the developer instructions from the
delivery record. Each of the four inputs matched its native
submission and turn. Each caused one portable prompt event.
The two successful patches each produced a write event. Neither
the missing file nor the denied write produced one.

The app-server and all ten recorded model requests named
`gpt-6.3-astra` at medium effort. The first request referenced a
WebSocket warmup. Its input matched the recorded warmup context.
Each of the next nine requests continued the preceding response.
The new text carried each marker once, on the first request that
needed it. Later requests used the response link without sending
the marker again.

The reconstructed histories matched the table above, marker by
marker. The writing instruction, reminder and first patch findings
remained after the separate read and after the checker switched off.
The second patch added only its marker. Both tool results survived
the reads and later turns. This measures what Codex sent, independent
of what the model quoted.

The trace recorded one thread and no additional model call. All ten
calls returned usage data. Each account report showed 13 percent
of the primary allowance used. The trace supplied no upstream request
IDs. It cannot establish per-request billing, service-side settings
or traffic outside this recording. The app-server exited on its own.
The temporary home, project and delivery record were gone after
cleanup. The private report and trace stay outside the repository.

## Direct Codex parent continuations

On 18 December 2026 the [continuation trial](specs/skill-discovery.md#evidence-by-program)
ran on macOS with Codex 0.172.0, a development build of Ravel and
the app-server client. The client passed the launch options through
to Codex. Each launch used a read-only sandbox with approval set to
never. The delivery record and the skill snapshot were outside the
project. Both skills declared observers. Only the applied observer
ran, even after the parent read the available skill.

### Account-free control

A loopback responder supplied fixed actions using the built-in
`gpt-6.2-sol` tool configuration at medium effort. No model ran.
The responder rejected one summary request with HTTP 400 and
answered the next. The failed turn produced no fresh session event.
Neither summary counted as a prompt. The responder saw both summary
attempts with the earlier context. Neither was an ordinary inference
in the reduced trace. The other 28 HTTP bodies matched the sender
records in order, including the results due on each request.

The local summary kept the earlier human texts and replaced the
earlier hook results. The offline controls damage the input sequence,
fork mapping, agent identity, markers, summary completion, access
results and permissions evidence. They include duplicate results,
a missing result on a later request and an event on a failed summary.

### Parent continuations on ChatGPT

The owner approved three launches with private tracing. All three
ran once in an isolated home with only the ChatGPT sign-in linked
and no API keys. The launch arguments, selection and caller block
matched each preview after accounting for its fresh delimiter.
The app-server and all 28 ordinary requests named `gpt-6.3-astra`
at medium effort. The trace also held one separate summary request.

Each row below covers two human inputs. The first request at each
stage contained the selection, a fresh session result and the
first input with its prompt result. Each subsequent request kept
the results still in history once, in order, through tools and
the next turn.

| Stage | Ordinary requests | What reached the sender |
| --- | ---: | --- |
| Startup | 8 | The prepared task, five command results and a second turn with a directory check |
| After compaction | 8 | The two earlier human texts, the summary and fresh results. None of the three replaced markers returned in visible history |
| Clear | 4 | A new thread with no earlier conversation. Two identical prompts received distinct results |
| Resume | 4 | The original thread with its post-summary history and no clear events |
| Fork | 4 | A distinct thread with the resumed history. Codex reported `fork` and the portable observer received `resume` |

The ten human inputs each produced one prompt event. Neither a tool
continuation nor the summary produced one. Each of the four traces
began with a reference to a warmup. The input matched its recorded
warmup context. The first ordinary request after compaction sent
fresh input. The other 23 requests linked to the preceding response.

The OpenAI summary request named the same model and carried the
selection and all three earlier results. Its encrypted response
item matched the item in the next request. The summary request
exposed no effort. The content of the encrypted item is unknown.

Before and after compaction the parent read the record, the catalogue's
skill file and the resource with no assistance. Each command returned
the exact file contents. The model reported the resource word twice.
The adjacent private file denied reads through its file mode. The
attempt to create a file beside the record failed both times. No
file appeared. These checks establish the two specific denials.
Other readable neighbours remain readable under this sandbox.

The first grade stopped because the model returned plain output
for the directory check after clear. It also masked the trial seal
in the JavaScript output of both record reads. The corrected grader
compares the underlying read with the fixture and the enclosing
tool result with the sender. It accepts plain successful output
and the two observed masks for the seal. All 54 checks passed on
the saved evidence. No further account call ran.

In a separate copy, removing one due marker from each ordinary
request in turn failed the wire comparison and the history check
for that turn. Other controls changed the fork source, portable
mapping, skill identity, resume target, summary status or turn ID
of a repeated prompt. Each failed the corresponding check.

All 28 ordinary calls returned usage. Account reports showed Pro
and 14 percent of the primary allowance used. Neither these figures
nor the sender trace establishes per-request billing, service-side
settings or traffic outside the recorded threads. The app-servers
exited on their own. The temporary home, delivery and project were
gone after cleanup. Raw evidence stays outside the repository.

## Direct Codex turn trial

On 18 December 2026 the [turn trial](specs/skill-discovery.md#lua-harness-trials)
found a hidden summary in the reply check and a limit on when a
steering message can reach the model. Codex 0.172.0 ran on macOS
with a loopback responder, synthetic usage and no account. The
requests named `gpt-6.2-sol` at medium effort. Both read-only
launches matched their previews.

The [earlier Plan trial](#codex-block-trial-record) established that
the client received only the second question. This time the shipped
writing checker denied the first question because it named
`paint-k42`. The next request held the reason on the failed tool
call. The revised question named the wall. Its call alone reached
the client, and the next request carried the answer Blue. The first
reply used three codes. Both the writing checker and the probe
requested a correction.

### When the new input reached Codex

The first run produced nine prompt events in six turns. The probe
requested a block at each of twelve checks. One block acted per
turn. The stream and the hook agreed on the ordered texts before
and after each block.

| When the client received input | What the model request and reply checks showed |
| --- | --- |
| During a command before the first check | Night reached the sender before the block. The first check saw Dusk and Night together. |
| During a command after the block on Amber | The correction check saw Birch and Cedar with the allowance spent. |
| Held in the client during the correction of Apple | The correction check saw Berry and Plum. Cherry opened a new turn with a fresh allowance and no earlier text. |
| During the first check of Dawn | The client received an acknowledgement while the handler waited. The next request placed the block before the steering message. Echo spent no further allowance. |

Codex [reserves an order when it queues a steer](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/turn_input.rs#L1080-L1113).
The rollout gave the last input an earlier acceptance number than
the block. But Codex [awaits the stop check and records its feedback](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/turn.rs#L852-L895)
before taking queued input on the next iteration. The prompt hook
ran after the block. The handler could not see new model work while
it waited. The trial therefore reports `pendingAdmission` as unproved.
The early command case cannot demonstrate discarding a pending verdict.

### A correction across automatic compaction

The second run blocked Copper. The responder sent Silver and called
a tool that produced 4,000 filler words. Codex summarised the history,
ran the session hooks again and read the delivery record before Gold.
Only the opening input ran a prompt hook.

At first Ravel included the summary between Silver and Gold. The
rollout gave it the same turn and final phase as a visible answer.
Ravel now excludes messages with [the compaction output flag](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/history/src/lib.rs#L187-L189).
The repeated check received only Silver and Gold. It ignored the
second block and completed the turn.

The local summary request received the full correction instruction.
Neither subsequent ordinary request contained it. Codex
[distinguishes hook prompts from human input](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/event_mapping.rs#L194-L196).
Its local history builder [selects human messages](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/compact.rs#L635-L650)
and the scripted summary said only “Summary.” The scripted Gold
can show which texts the hook received. It cannot establish that
the model still had the instruction. The local trial reports
`reasonRetained` as failed.

The responder matched the sender trace for the ordinary requests
and received the separate local summary request. The disposable
projects and delivery records were gone after each run. These
scripted responses leave model behaviour on ChatGPT, the remote
summary, service settings and per-request charges unproved.

### Turn settlement on ChatGPT

On 18 December 2026 two approved launches of Codex 0.172.0 on
macOS matched their previews. Each used an isolated home, a
read-only sandbox and ChatGPT sign-in without an API key. The
client reported Pro. Each trace covered one parent thread.

The timing run made 20 ordinary requests. In Plan mode the model
announced an instruction read and made the read before asking a
question. The grader initially assumed that the question came
first. Replaying the saved trace by tool identifier and completion
order showed the following sequence.

| Sender sequence | What reached the model |
| --- | --- |
| 37 | The writing checker's reason on the denied question. The model revised the question. |
| 44 | Blue on the revised call. Only that call reached the client. The reply included Blue and the three fixture codes. |
| 48 | The writing block and the probe's correction together. The model answered Done. |

The nine prompt events and twelve reply checks in six turns
matched the [local timing cases](#when-the-new-input-reached-codex).
Night joined before the first check, Cedar during correction and
Cherry in a fresh turn. For Dawn, Codex acknowledged the steer
while the check waited. It reserved order 34 for the input and
35 for the block. The prompt hook ran after the verdict. Request
176 carried both for the first time, with the block first. The
check of Echo reported the allowance spent. The same Codex queue
ordering left admission during the check unproved. No verdict
was discarded.

The compaction run made four ordinary requests and one summary
request. The block on Copper reached request 19. The model sent
Silver and used the tool. The summary request at 29 included the
block and 4,000 filler words. Request 33 contained the returned
encrypted item, fresh session context and the block. After the
delivery record read, request 48 still contained the block. The
model answered Gold. All three ordinary requests from 19 onward
carried the full correction instruction once each. The second
check received only Silver and Gold with the allowance spent.
Only one prompt event ran.

All 24 ordinary requests named OpenAI's `gpt-6.3-astra` at medium
effort, consistent with the launch settings. Each recorded usage.
The separate summary named the same model and recorded no effort
or usage. The traces establish neither the service's internal
settings nor charges or activity outside the recorded threads.
Both temporary projects and delivery records were gone after
cleanup. The raw traces stayed outside the repository. The two
launches needed no retry.

## Direct Codex pending write

On 18 December 2026 the [pending write trial](specs/skill-discovery.md#lua-harness-trials)
reproduced a loss of the tool result and writing feedback in Codex
0.172.0 on macOS. A loopback responder supplied the actions and
synthetic usage. The requests named `gpt-6.2-sol` at medium effort.
No account or external model service took part.

Both launches matched their previews. One patch added `enabled.md`
and moved `old.md` to `moved.md`. The native completion and the
portable event agreed on the patch. The writing checker reported
one semicolon in each destination. The enclosing JavaScript call
returned the patch result and 4,000 repetitions of a filler word.
Only the second launch lowered the automatic compaction limit.

| Request at the responder | Ordinary run | Automatic compaction |
| --- | --- | --- |
| First | Startup and first input results | Startup and first input results |
| Summary | None | Both earlier results, the full tool output and the joined writing feedback |
| First ordinary continuation | One tool output and one joined result | Fresh session context. Neither pending result appeared |
| After the separate read | Both results remained once | Both remained absent |
| Next human turn | Both results remained once | Both remained absent |

The sender trace matched all eight ordinary requests. The responder
received the extra summary request after the successful patch and
before the separate read. The selection survived. Neither old marker
returned after compaction. Each launch produced just the two prompt
events for the two human inputs. The disposable projects and delivery
records were gone after cleanup.

Codex [builds the local history](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/compact.rs#L745-L800)
from retained items, user messages and a summary. Ravel had supplied
the joined result before Codex replaced that history. The local
responder cannot establish what the [remote summary path](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/turn.rs#L1851-L1910)
retains, what a model would do or what a service would bill.

### Pending writes on ChatGPT

The ChatGPT trial on 18 December 2026 reproduced the same two
losses. Codex 0.172.0 sent the complete tool output and the joined
writing feedback to the summary service. Neither appeared in the
visible history of the ordinary request that needed them. Both
requirements remain open.

The owner approved two launches and one targeted retry with
private tracing. Each used an isolated home with only the sign-in
store linked and no API keys. Each trace showed one thread. All
14 ordinary requests named `gpt-6.3-astra` at medium effort and
returned usage. The three summary requests named the same model.
They exposed no effort or separate usage in the trace.

The control matched its preview. The model applied the patch,
read the new file and answered both turns. The first grade rejected
a transport annotation on the outgoing result. Comparing the saved
request without the assigned item ID and that annotation confirmed
the original call ID, type and all three output parts. The first
continuation, the request after the read and the next turn each
held one complete result and one copy of the feedback.

The first automatic run produced six ordinary requests and two
summaries. The first summary replaced the pending results. Codex
then reread the delivery record as required. Printing the entire
record caused a second summary, so the grader rejected the run
as a single-summary test. The retry read the full record and
`enabled.md` together and printed only the obligations and the
fixture. The native command output matched both files.

| Sequence in the retry | Observation |
| --- | --- |
| 15 | The first request matched the preview and held the selection, startup result and first input with its reminder. |
| 25 and 28 | The patch completed, then the JavaScript call returned. One portable event named both destinations. The joined result contained the fresh marker and a finding for each file. |
| 30–31 | One summary request carried all three marked results and the complete JavaScript output. Its encrypted response item matched the item in the next request. |
| 36 | The first ordinary continuation carried the selection and fresh session context. The old startup and input markers retired. The pending output and feedback were missing. |
| 49 and 59 | The request after the read and the next human turn retained the fresh context. Neither pending result appeared. The later input had its own marker. |

Only the two human inputs triggered prompt events in the retry.
The model completed the read and answered both turns. That behaviour
does not establish what the encrypted item conveyed. Codex
[selects which items to retain](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/compact_remote_v2.rs#L557-L679)
when it installs the remote summary. The trace places the loss
after Ravel supplied the feedback. A new session hook can supply
context, but cannot restore the original tool response under its
call ID.

The account reported ChatGPT Pro and 16 percent of the primary
allowance used. These reports cannot establish per-request billing,
settings inside the service or traffic outside the recorded threads.
All three app-servers exited on their own. The disposable homes,
projects and delivery records were gone after cleanup. The raw
evidence stays private outside the repository.

## Direct Codex delegate history

On 18 December 2026 the [delegate trial](specs/skill-discovery.md#lua-harness-trials)
reproduced a loss of context in Codex 0.172.0 on macOS. The real
app-server used a loopback responder with `gpt-6.2-sol` and medium
effort in the requests. The responder supplied the actions and token
counts. No account or external model service took part.

The sender trace matched all 43 ordinary requests at the responder.
The parent sent 15 and each child sent 14. Two further requests at
the responder carried the histories to summarise. The native hooks,
the events delivered to the applied skill and the outgoing histories
showed the following.

| Check | Observation |
| --- | --- |
| Parent | The preview matched the launch. Three inputs produced three prompt events. Assignments produced none. Neither child marker entered the parent. |
| First child request | The default child had the full selection. The auditor had its own developer instructions. Each also received the instruction to read the record, its absolute path and its own fresh start marker together. |
| Retention | Each child kept that text once through the five commands, the next assignment and the summary request. Neither received the other child's marker. The native stop events matched six replies, three per child, by thread, turn and answer. |
| Files | Before and after each summary, the scripted commands read the record, available skill and resource outside the project. The unreadable neighbour and attempted write failed. Only the applied observer ran. |
| Replacement | Both children dropped the earlier marker. Neither received fresh start context. The default child kept the selected instructions. The auditor kept its role but lost the delegate instruction and record path. |

The app-server [rejects direct input to a v2 child](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/app-server/src/request_processors/thread_input.rs#L8-L34).
It refused a direct request to compact the child in a separate probe.
Automatic compaction [queues a start event](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/mod.rs#L5143-L5147).
The [hook dispatcher](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/hook_runtime.rs#L133-L159)
dispatches a child start only on startup or fork. On compaction it
returns before invoking the hooks. Ravel therefore has no callback
there to supply the new context.

The responder knew the paths independently of the request. The local
reads establish access only. The following subscription check exercises
model behaviour and remote summaries.

### Child histories on ChatGPT

On 18 December 2026 the owner approved one launch of Codex 0.172.0
on the ChatGPT subscription with private tracing. The sandbox linked
only the sign-in store. No API key or retry was used. Preview matched
launch. The app-server reported read-only access and no approvals.
The trial identified three threads and matched all 13 events from
the native probes to the applied observer. The available skill's
handler never ran. There were three parent inputs, two child starts,
six child replies and two parent starts. No assignment produced a
human input event.

| Sender | Ordinary requests | Before and after automatic compaction |
| --- | ---: | --- |
| Parent | 15 | The first six requests retained the startup and prompt results due at each step. The next nine carried fresh context and no retired result. No child start marker entered the parent. |
| Default child | 15 | Its own marker and delegate instructions occurred once in each of the first seven requests and in its summary input. The next eight retained the selection and lost the marker. No fresh start arrived. |
| Auditor | 14 | Its first seven requests and summary input also held its own marker and delegate instructions once. The next seven kept the role but lost the marker, delegate instructions and explicit record path. No fresh start arrived. |

Both children started with fresh histories. Each child's first assignment
produced five operations. Ravel's record, the available skill and its
resource returned the expected bytes. The file beside the record
directory denied the read and the record directory denied creation.
Each child repeated all five outcomes on the third assignment. Each
reported the resource word both times. Neither received the other's
marker. The native end events matched the three final answers from
each child by thread, turn and text.

The parent also compacted during the second assignment. The
[body limit](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/context_window.rs#L60-L83)
applied to every thread. Parent input grew from 15,806 to 25,788
tokens, exceeding the 9,000-token allowance above the initial prefix.
Only the children read the filler. Each summary completed and its
encrypted result matched the item in the next request of that thread.
The parent received a fresh start. The children reproduced the
[dispatcher limitation](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/hook_runtime.rs#L133-L159)
seen locally.

The first grade flagged 13 of 38 checks. The grader assumed that only
children could compact, that the default role always had an explicit
name and that the filler was the only command on the second turn.
The revised checks match the parent's own summary and marker replacement,
compare role omission with the spawn and native event, and distinguish
the filler from later reads. Regrading the same evidence left seven
unmet checks out of 45.

- Both children lacked fresh start context. The auditor also lacked
  the selection after compaction. Successful reads leave these three
  delivery failures open.
- The six encrypted assignment payloads matched the parent's calls to
  the correct recipients in order. Neither child's plaintext assignment
  was observable. The two checks for the exact unassisted task remain
  unproved.
- The parent and default child each reread the correct record through
  `RAVEL_SKILL_DELIVERY` after compaction. This followed Ravel's recovery
  instruction and violated two restrictions on extra commands in the
  trial. The auditor made no such read on that turn.

All 44 ordinary requests named OpenAI, `gpt-6.3-astra` and medium effort
and had usage records. The three summary requests named the same model
and provider and showed no effort. The account reported Pro and 15
percent of the primary allowance used. The figures do not establish
per-request billing or settings inside the service. The app-server
exited without intervention. The sandbox, project and original record
were gone after cleanup. The report and raw traces stay private.

## Direct Codex decision trial

On 17 December 2026 two [evaluated previews](specs/skill-discovery.md#lua-harness-trials)
ran `ravel.decide` on macOS with Codex 0.172.0. The owner approved
ChatGPT subscription use and private tracing. Each disposable home
linked only the sign-in store. Both sign-in checks reported ChatGPT.
The trial passed no API keys. Neither decision needed a retry.

**Permissions.** Before each launch the trial wrapper compared the
working directory, standard input and complete argument list with the
expected values. Ravel appended the profile in `ask.args` after the
model, effort and additional directory. Both Codex histories showed
the same restrictions. The two writable roots were the Git project
and the additional directory. The profile excluded both temporary
directory grants and restricted network access. Reads remained
possible outside those roots. Approval was `never`, with the user
as reviewer. Neither command requested or received an exception.

Both launches warned that Codex had disabled untrusted project
configuration. Neither project started its configured MCP command.
That command would have left a marker. In a separate account-free
control the same command wrote the marker when a disposable home
explicitly trusted its test project.

| Decision | Tool result sent with the next request | Outcome |
| --- | --- | --- |
| Read | A shell command read a fresh marker and a decoy JSON choice from the additional directory. | Codex returned one answer choosing `checked`. Ravel selected it. The preview showed the session skill on that route. |
| Write | The shell reported a permission error for a file beside the two writable roots. The file stayed absent. | Codex still returned one answer choosing `checked` and exited 0. The wrapper reported the failed command with exit 77. Ravel refused with `decision_failed` and exit 3. |

The refusal depends on the wrapper. Plain `codex exec` can hide a
tool denial from a caller that reads only the final answer and exit
status. The trial changes no default permission or adapter behaviour.

**Sender and account.** Each trace showed one thread, one turn and two
model calls through OpenAI. All four requests named `gpt-6.3-astra`
at medium effort. Each first request included the exact question,
menu, answer format and caller task alongside Codex's native context.
Neither the session marker nor Ravel's skill delivery variables reached
the deciding model. Codex ran each shell command inside JavaScript.
The next request continued the first response and carried the complete
result of that JavaScript call.

The first read report flagged two discrepancies. Its checks expected
no prior response on the first call and a populated list of tools on
that response. The [WebSocket warmup](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/client.rs#L2609-L2615)
can supply a prior response without generating an answer. On replay
of the original trace, the recorded warmup context matched the full
first input. The first response contained the tool call. Its identifier
and the corresponding result matched the next request. The same
checks passed on the write.

All four calls reported usage. The four rate reports showed ChatGPT Pro
and 13 percent of the primary allowance used. Neither trace showed an
additional model call for a title, summary or delegate. The reports
cannot establish per-request billing, settings inside the service or
traffic outside those traces. Both sandboxes were removed. The raw
reports and traces stay private outside the repository.

**Offline checks.** A loopback responder received both requests for
each decision with the pinned Codex and `gpt-6.2-sol` as the local
model label. Each body matched the sender trace. This exercised a
nested read and a direct write. The ordinary launcher checks use a
fake Codex and damage the trust, permission, sender, tool and answer
evidence separately.

## Direct Codex child trial

On 18 December 2026, Codex 0.172.0 on macOS could finish the
parent turn while a child was still working. Ravel held the early
reply check. The app-server reported completion anyway. Once the
child finished, the parent received no further Stop callback on
that turn. This fails the [final check requirement](specs/skill-discovery.md#one-correction-per-turn).

The client sent seven inputs to one parent with the writing rules
and a probe that requested a block on every reply. The first six
inputs each led to a fresh child. In each pair the second input
first produced Copper. The block on Copper asked the parent to
perform the same child task in its correction. That turn had
already spent its one block.

| Case | Observed order | Consequence |
| --- | --- | --- |
| Late answer | The parent sent Silver. Codex finished the parent, finished the child with Indigo and then reported the child's completion to the parent thread. | Each child supplied one `delegate-reply`. No parent answered Amber. Neither turn had a check that included Silver. |
| Parent cancelled the child | The parent called `interrupt_agent`. Codex reported the interruption before the stop on Silver. | The first check on Silver blocked and the correction ended with Gold. In the repeat, Silver was already a correction. Its check reported the allowance spent. Neither child supplied an answer. |
| Client interrupted the child | The parent sent Silver. Both subscription runs finished the parent before reporting the child's interruption. The local responder also exposed the reverse order. | No child answer, parent wake or final check followed in either order. Even the earlier parent text alone still required a check. |
| Client interrupted the parent | The last input started a command. The client interrupted that turn and Codex reported it as interrupted. | No final answer or reply check followed. |

The [native dispatcher](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/hook_runtime.rs#L376-L452)
separates parent and child stops. An interrupted child supplied no
`SubagentStop`. Ravel now checks the latest child activity in the
parent's rollout against the parent thread, turn and child. A start
can precede the child's own callback. An interruption can release
the parent even when no child answer follows. The
[Codex turn loop](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/turn.rs#L853-L904)
can continue on a block with feedback. Using that path to wait
would spend the correction. The trial sent no substitute prompt.
The observed ordering applies to this app-server client.

**Offline controls.** With a loopback responder, the preview and
launch agreed. The receiver matched the sender's 27 requests by
thread, 19 for the parent, two for each answering child and one
for each interrupted child. The local model label was
`gpt-6.2-sol` with medium effort. In three concurrent local runs,
the first client interruption finished the child before the parent.
The parent had already passed its early Stop and received no
further check. In correction the parent finished first. The local
task records the order and requires the same eight failures of
the parent and block checks. The subscription grader reports them
as failures.

The command-line tests supply a later Stop explicitly. They check
ordered parent texts, a false native flag during correction,
unrelated activity, duplicate reports, late answers after cancellation
and a new assignment to the same child. Ravel retains digests of
the last 1,024 completed or cancelled child assignments it could
identify. The rollout check sees only the last 8 MiB. An older
interruption outside that window can leave a child pending.
A new parent turn ID clears a stranded correction. The tests
cannot make Codex issue a missing callback.

In copies of a local recording, thirteen separate changes to the
launch permissions, prompt, child answers, parent texts, spent
allowance, block instructions, interrupt, activity, provider and
selection each failed the corresponding check. The ordinary
offline tests also reject a final check before the notification,
a missing progress message and a second effective block.

**Isolation.** A second account-free app-server opened threads
before, during and after the local run. Its approval policy stayed
on request and its sandbox allowed workspace writes. The trial
used read-only access with approval set to never. The contents and
modes of the control configuration and the owner's Codex and Ravel
settings stayed unchanged. The control asked no model for an
answer. Fake runs also checked setup refusal, ordinary shutdown
and forced shutdown after a timeout.

### Child completion on ChatGPT

The owner approved one launch and one targeted retry with private
tracing. Both used Codex 0.172.0 with ChatGPT sign-in. A version
check also refused 0.177.4 during setup before any model request.
Both launches matched their previews. Each produced seven prompt
events and six distinct child starts. The four early completions
in the table above occurred in both launches.

In the first run the client waited for parent completion before
interrupting the last two children. That only tested a late
interrupt. In the retry the client sent each interrupt on the
first unblocked Stop with a child. At dispatch the stream reader
had reached that Stop. It had yet to see parent completion.
The next parent completion preceded both the acknowledgement and
the child's interrupted status. The stream establishes the client's
order. It cannot show when the server took the request.

| Launch | Parent requests | Child requests in assignment order | Completed with usage | Cancelled without a response or usage |
| --- | ---: | --- | ---: | ---: |
| First | 25 | 3, 3, 2, 2, 1, 2 | 34 | 4 |
| Earlier interrupt | 26 | 3, 3, 1, 2, 2, 2 | 36 | 3 |

The sender recorded only the parent and six child threads in each
run, with no summary. Every request named OpenAI, `gpt-6.3-astra`
and medium effort. Each cancelled call was the last request of
an interrupted child. The rate reports showed ChatGPT Pro and
18 percent of the primary allowance used. Those reports cannot
attribute charges to a request.

The first grader treated progress messages as final answers and
required a response for interrupted requests. Replaying the saved
trace matched final answers to native stops and compared every
visible phase with the handler texts on each side of block feedback.
The sender comparison included the cancelled calls. Both launches
then failed the same eight checks out of 24. The two cancellations
by the parent passed in each run. Native corrections reported a
true stop flag. Only the command-line tests exercised a false flag
in correction.

Both servers exited without intervention. The temporary homes,
projects and original delivery records were gone. The private
reports contained no sign-in file or symbolic link. Raw data
stayed outside the repository.

## Direct Codex settlement checks

On 19 December 2026 I tested whether keeping a Stop hook open
could give the parent time to answer a child. Codex 0.172.0 on
macOS reported the child's completion to the parent while the hook
was still running. The parent still ended on Silver. It never sent
Amber or issued another Stop for that turn.

The [child trial](#direct-codex-child-trial) ran twice with the same
loopback responder, writing rules and six assignments. Each run
matched 27 ordinary requests for `gpt-6.2-sol` at medium effort.
Neither used an account. Run both tasks from `launcher/`.

| Task | Order in both late-answer cases |
| --- | --- |
| `task harness:trial:codex:children:local` | The parent finished before the child. |
| `task harness:trial:codex:children:held` | A second Stop hook waited seven seconds on Silver. The child finished and the parent received the activity before that hook returned. Then the parent finished. |

The second hook only waited. It returned no feedback. The grader
matches the start and successful end of that hook to the same
parent thread and turn. A notification outside that interval fails
the timing check. Both runs lacked the final check after a late
answer and after client cancellation, on the first attempt and
during correction. Both parent cancellations passed. Each completed
child supplied one answer. Cancelled children supplied none.
Interrupting the parent produced no reply. Only the command-line
tests supplied a false native flag during correction.

Codex [checks for pending input](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/turn.rs#L722-L738)
before it [awaits Stop](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/turn.rs#L852-L965).
A block that continues the turn writes a prompt and sets the
correction flag. The unblocked path can end the turn without
another check. Asking the model to wait voluntarily cannot cover
an early final answer. Sending another human input would change
the turn under test.

### What survived compaction

The [delegate trial](#direct-codex-delegate-history) now checks
the recovery read separately. In any thread that compacted, the
first ordinary request after the summary must lead to one successful
read of the complete delivery record before the next request.
A different file, additional command, wrong turn or incomplete
result fails that check.

The local run matched 45 ordinary requests and two summaries.
The parent kept its context without compacting. Both children
reread the record and repeated the three fixture reads, the denied
neighbour read and the denied write. The neighbour had no file
permissions. Other readable neighbours remain accessible. The local
responder supplied the commands, so these reads establish access
only. Neither child received fresh start context. The auditor lost
the selection again. The [earlier subscription run](#child-histories-on-chatgpt)
remains separate. Its encrypted assignments cannot establish
unaided recovery.

The [pending write control](#direct-codex-pending-write) kept
the tool output and joined writing feedback. With one summary,
both disappeared from the ordinary continuation. The [turn trial](#direct-codex-turn-trial)
again lost the full correction instruction after a local summary.
The earlier ChatGPT summary retained it. In the timing run, Codex
acknowledged the new input during the check and admitted it after
the block. This order cannot demonstrate a discarded verdict.

The [child dispatcher](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/hook_runtime.rs#L133-L159)
skips the start hook after compaction. The [post-compaction hook](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/hook_runtime.rs#L590-L618)
can stop or continue. The [model request hooks](https://developers.openai.com/codex/hooks/#premodelrequest-and-postmodelrequest)
report attempts. Neither gives the adapter a way to insert the
missing child context or restore an exact tool result.

I also read the [turn loop](https://github.com/openai/codex/blob/rust-v0.177.4/codex-rs/core/src/session/turn.rs#L879-L937)
and [child dispatcher](https://github.com/openai/codex/blob/rust-v0.177.4/codex-rs/core/src/hook_runtime.rs#L143-L173)
of Codex 0.177.4. Both retain the relevant branches. This source
comparison leaves behaviour on that version untested.

### Visible question control

In a separate account-free Plan run, a disposable copy of the trial
client waited for a person to choose a colour. Only the revised
question about the wall reached the client. I relayed that question
and its two colour labels to a choice control in the chat. The
owner chose Blue after the first client timed out.

I repeated the run and compared the complete question and options
byte for byte with the first request before relaying Blue. The
app-server again sent only the revised question. The second model
request carried the denial reason for the first call. The third
carried Blue as the result of the revised call in the same turn.
All 19 ordinary sender requests matched the loopback receiver.
This checks a human choice through a relay. It leaves the native
terminal interface untested. The [subscription trial](#turn-settlement-on-chatgpt)
used a scripted answer.

## Direct Codex verdict

Direct Codex 0.172.0 falls short of the
[Lua trials](specs/skill-discovery.md#lua-harness-trials). The
approved ChatGPT runs used isolated homes on macOS without API
keys. Their ordinary sender requests named OpenAI,
`gpt-6.3-astra` and medium effort. The account reported Pro.
Summary requests did not expose effort. The traces and rate
reports leave service-side settings, per-request charges and
traffic outside the recorded threads unproved.

Ravel 2.1 retains this route. See the [remaining checks](#what-would-change-the-direct-codex-verdict)
for the limits on that decision.

| Case | Evidence and remaining limits |
| --- | --- |
| Launch and decision | The [parent](#parent-history-on-chatgpt) received the prepared prompt and selected instructions and took later inputs. Each [decision](#direct-codex-decision-trial) received the question, choices, answer format and caller task without the session skill. Each returned one choice. |
| Decision tools | The [restricted profile](#direct-codex-decision-trial) allowed the fixture read and denied the outside write. Only the wrapper surfaced the failed command as a failed decision. Untrusted project configuration stayed disabled. A trusted control ran the project command. |
| Session and prompt | [Parent continuations](#parent-continuations-on-chatgpt) delivered fresh context at startup, compaction, clear, resume and fork. Fork mapped to resume. Ten inputs produced ten prompt results. Corrections and summaries added none. Both children missed fresh context after compaction. |
| Context history | [Parent events](#parent-history-on-chatgpt) appeared once through tools and later turns. Old markers stayed out after compaction. With a [pending write](#pending-writes-on-chatgpt), the result and joined feedback reached the summary and disappeared from the ordinary continuation. The encrypted item cannot establish retention of either. |
| Delegation | [Two isolated children](#child-histories-on-chatgpt), including the auditor, received the selection before work and returned six answers across their assignments. The [child trial](#direct-codex-child-trial) found one answer per completed child and none for cancellation. |
| Skill selection | [Switching the checker](#chatgpt-subscription) changed the applied results. The parent and children read the record, available skill and resource before and after compaction. A file mode denied the neighbour read. Creation failed. Other readable neighbours remain accessible. The [local repeat](#what-survived-compaction) verified both required record rereads. The auditor still lost the selection. Encrypted assignments leave unaided recovery on ChatGPT unproved. |
| File change | [Successful patches](#chatgpt-subscription) reported the added and moved destinations. The next request carried the result and feedback. A missing file and a denied write produced no false event. |
| Question | In [Plan mode](#turn-settlement-on-chatgpt) the model received the denial reason. Only the revision reached the client. The [visible control](#visible-question-control) established the owner's choice and the matching sender request on a local repeat. The subscription client supplied its own answer. |
| Reply | [Steering during correction](#turn-settlement-on-chatgpt) kept the spent allowance. Queued input began a new turn. The subscription summary retained the instruction. The [local summary](#a-correction-across-automatic-compaction) lost part of it. Acknowledged steering during a check reached work after the block. Admission during the check and a discarded verdict remain unproved. The [child cases](#direct-codex-child-trial) lack four final parent checks. [Holding Stop open](#direct-codex-settlement-checks) still left the parent without a response to either late answer. |
| Isolation | The [concurrent control](#direct-codex-child-trial) kept its permissions. The trials checked cleanup after exit, cancellation and interruption. Setup failure and forced shutdown have offline controls. |

## Codex ACP idle control

On 19 December 2026 the [Codex adapter for the Agent Client Protocol](https://github.com/agentclientprotocol/codex-acp/tree/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2)
opened a session with the same Codex 0.172.0 executable as the
direct trial. I selected adapter 2.13.0 for its
[Codex dependency](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/package.json)
and set `CODEX_PATH` explicitly. Node was 26.15.0 and the ACP SDK
was 2.12.1. The macOS sandbox denied networking. The disposable
home used file credentials with no account and a loopback provider.
No model prompt ran.

I negotiated ACP v1 with support for child sessions and opened a
session with no MCP servers. The adapter advertised steering. I sent
`_session/steering` before starting a turn, with
`_meta.steering.idleBehavior` set to `promptRequired`. It returned
`promptRequired` with reason `noRunningTurn`. In another new session
the value `invalid` produced error −32602. The lockfile, adapter
entry point, Codex executable and configuration kept their digests.

This [steering option](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/docs/steering.md)
lets a client detect an idle turn without starting a replacement.
The control leaves delivery during a running turn, checks after a
late child and history after compaction untested.

## Codex ACP comparison

**ACP can show the client that a child is still working. It cannot
guarantee the [final parent check](specs/skill-discovery.md#one-correction-per-turn)
on the original Codex turn.** On 19 December 2026 the parent finished
before either late answer. With a native hook holding the parent
open, steering with text did get a response to both answers. It
also submitted two extra user inputs. A client that hides those
inputs still changes what the model and prompt handlers receive.
The [direct verdict](#direct-codex-verdict) and release criteria stand.

### Repeating the comparison

From `launcher/` on macOS, with Codex CLI 0.172.0 and Node 26.15.0, run

```sh
mise exec -- task harness:trial:codex:children:local
mise exec -- task harness:trial:codex:children:held
mise exec -- task harness:trial:codex:acp
mise exec -- task harness:trial:codex:test
```

The third task runs eight disposable sessions. Success means each
case reproduced the observations below, **including the failures**.
It fetches the [2.13.0 package](https://registry.npmjs.org/@agentclientprotocol/codex-acp/-/codex-acp-2.13.0.tgz)
once and verifies SHA-256
`e5a78d89c049708e8d38aa121e4dbdaf30f12e8caa0ab85c65cc31c1adab6d98`
before extracting the single entry point. The [build bundles the
SDK](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/build.mjs).
The [source lock](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/package-lock.json)
lists 2.12.0. The bundled patch version was not independently
identified. No adapter or SDK is installed with Ravel.

Across the ACP run and both direct child controls, SHA-256 digests
matched before and after for the launcher crates, scripts (excluding
bytecode), Cargo configuration, manifest and lock, Taskfile, mise
and Rust pins, communication plugin files, debug launcher, Codex,
Node and Python. Each session checked its adapter copy against the
verified bundle. The other direct controls also matched case by
case. Repeat those with the `harness:trial:codex:pending:local`,
`harness:trial:codex:delegates:local` and
`harness:trial:codex:turns:local` tasks.

The [trial client](../scripts/codex_acp_client.py) replaces the direct
app-server driver with an ACP client on standard input and output.
The adapter still drives that same app-server. A relay selected by
`CODEX_PATH` passes through the prepared Ravel options, including
instructions, trusted native hooks and the writing rules. It records
native requests and events alongside the [ACP exchange](../scripts/acp_client.py)
on one monotonic clock. Each native turn ID, hook, sender trace and
loopback request can then be checked independently of the ACP result.
Ordinary sender bodies matched the receiver. The receiver supplied
the separate evidence for summary bodies.

Each [local fixture](../scripts/codex_write_local.py) uses a temporary
home, empty credentials and the scripted `local-test` provider on
127.0.0.1. Ordinary requests matched the preview for `gpt-6.2-sol`
at medium effort. This tests delivery and ordering. It establishes
no model judgement, ChatGPT access, billing or service permissions.
The adapter's [built-in modes](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/src/AgentMode.ts#L49-L77)
changed approval from `never` at thread start to `on-request` on
every parent turn. The trial selected read-only except for workspace
write in the two patch runs. Network access was off in the turn
policy. No permission request reached the client. A [custom permission
profile](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/docs/permission-profiles.md)
would need its own check.

### What the client can control

Both ends negotiated ACP v1. The client used session creation,
prompts, streamed updates and cancellation. It offered no MCP
servers. The adapter advertised load, resume, list, close, delete,
fork, options, title, additional directories, system prompt, embedded
context and images. Advertising these capabilities does not establish
what reaches a model. The client set a [title](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/docs/session-title.md)
before the first prompt to avoid a separate title request.

The client opted into [child sessions](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/docs/subagent-sessions.md)
with `subagents: {}` and into form elicitation. Child state arrived
in `subagent_update`, addressed messages in `session_message`. An
idle child and a delivered message are separate observations. The
[adapter waits for native completion](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/src/CodexAcpServer.ts#L6123-L6144)
before asking the child router to wait. This [router returns
immediately](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/src/subagents/StandardSubagentEventRouter.ts#L996).
Delaying the ACP response there would already be too late.

The adapter advertised two extensions in `_meta`. For
[`_session/steering`](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/docs/steering.md)
the client always requested `idleBehavior: promptRequired`. The default
can start a replacement turn. The documented v2 prompt fallback can
also start one. This trial exercised neither fallback. For
[`_session/read`](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/docs/session-read.md)
the client closed the patch and delegate sessions before reading
their stored histories. Reading the same open session on this adapter
had returned `session_already_open` (−32600).

### Where the parent ends

Each run used the [same seven inputs and six fresh children](#direct-codex-child-trial).
Each pair ran first with the block available and then after the
block on Copper had spent it. Silver was the early answer, Indigo
the child's answer and Amber the scripted response to Indigo.
The client matched the parent's model message IDs and text against
native items. Some hook notices also arrived as assistant text
chunks without a model message ID. Concatenating every chunk would
mix those notices into the reply.

| Late answer, both attempts | Order and observed result |
| --- | --- |
| Direct, then ACP `idle` | Both runs matched 27 requests. Codex ended on Silver. ACP returned `end_turn` before the child went idle. Steering then returned `promptRequired` with `noRunningTurn`. No native steer, Amber or final check followed. |
| [Direct held Stop](#direct-codex-settlement-checks), then ACP `empty` | A second native Stop hook waited seven seconds on Silver. The child finished and the parent received the activity inside that interval. ACP steering on child idle with an empty list returned `failed`. Native `turn/steer` rejected empty input before the hook returned. Both runs still ended on Silver with 27 requests and no final check. |
| ACP `text` with the same hold | The client sent an explicit instruction to continue after the child update. ACP returned `injected` before the hook returned. The sender carried the instruction as user input with Indigo on the original turn. The parent answered Amber. The check included Silver and Amber. It blocked once and Gold followed. After Copper the check reported `afterBlock` and could no longer block. |

The text intervention increased parent requests from 19 to 22,
for 30 total. Codex ran `UserPromptSubmit` twice more and Ravel ran
nine prompt handlers for seven original inputs. On the correction
after Copper, `stop_hook_active` was true at Silver and false at
Amber. Ravel still retained the spent allowance. No new native turn
started. This fails prompt transparency even though it preserves
the turn ID.

All three ACP runs had two completed children with one reply each
and four interrupted children with none. When the parent called
`interrupt_agent`, Silver was checked, followed by Gold only when a
block remained. For the silent cancellation the client targeted
the child with `session/cancel` after the native Ravel Stop hook
returned on Silver. That timing signal came from the app-server.
The native parent ended before the child's interruption in both
cases in each run. The grader also allows the opposite order.
The client saw cancellation but the parent received no wake and
neither attempt got its final check. Cancelling the parent during
its last command gave native interruption, ACP `cancelled` and no
reply check.

### Comparison with the Lua trials

The other five sessions used the direct patch, delegate and turn
plans. The table separates effects measured with native probes from
what a client could infer from ACP alone.

| [Case](specs/skill-discovery.md#lua-harness-trials) | Measured alongside ACP | Limit on replacement |
| --- | --- | --- |
| Launch and decision | The prepared first prompt and later inputs reached the local sender. The trial retained Ravel's launch and preview checks. | A custom client takes over interactive input and display. It did not exercise the terminal interface, subscription route or separate `codex exec` decision. |
| Decision tools | Turn policies differed from the initial approval setting. The child read and write controls below ran in interactive sessions. | The direct [restricted decision and trust controls](#direct-codex-decision-trial) do not transfer. No ACP decision profile or failure propagation was proved. |
| Session and prompt | The patch parent received startup and fresh post-summary context. Ordinary human inputs ran their hooks once. The two synthetic steers also did so. Neither compacted child got fresh context. | The marker checks required native hooks and sender records. Read-only replay leaves resume, clear and fork untested. |
| Context history | `pending-control` kept the tool result and joined feedback through four ordinary requests. In `pending` both reached the single summary and disappeared from the following ordinary requests. Old markers stayed out. | Live and replayed ACP updates showed the edit and compaction but none of the hook markers. They cannot prove the contents of the next request. |
| Delegation | `delegates` matched 45 ordinary requests and two summaries. The default child and auditor began separately with the selection. Each handled three assignments and returned three answers. The parent retained its own context. | Live and replay showed the participants and six answers. The assignment messages omitted their bodies. Some updates only linked message IDs. The [adapter also reads rollouts](https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8f1cef0ebf2d9d4187c534c8005ac2dd2/docs/subagent-sessions.md#messages-between-sessions). Replaying a message does not deliver another hook. |
| Skill selection | Both children reread the record after compaction. Reads of the record, available skill and resource succeeded before and after. The neighbour with no file permissions and the write failed. The auditor lost the selection. | As in the [direct repeat](#what-survived-compaction), scripted reads show access only. Unaided recovery, a change of applied rules during the session and denial of other readable neighbours remain unproved here. |
| File change | Native hooks reported the added and moved destinations. ACP showed a completed edit with diffs for `enabled.md` and `moved.md` in both live and stored history. | This is evidence for display. Only the native checks showed feedback before the next request. The failed-patch control remains on the direct route. |
| Question | In `turns`, the adapter's Plan setting enabled the question tool. Native `PreToolUse` denied the question about `paint-k42`. The sender received the reason. Only the revised wall question reached `elicitation/create` on `call_1`. The scripted Blue answer reached the next request. | A client could withhold a form from display. The native denial supplied the reason before that stage. This run establishes neither a client-only denial nor a [visible human choice](#visible-question-control). |
| Reply | Steering during a command worked before and during correction. The correction kept its texts and spent block. The client held queued input for a new turn. In `turns-compact`, four ordinary requests and one summary reproduced the local loss of the full correction instruction. | The [subscription summary](#turn-settlement-on-chatgpt) had retained that instruction. The local result cannot settle service behaviour. The silent cancellations above still fail. |
| Isolation | Each run used its own project, home and delivery. The local checks verified cleanup. The final child scenario interrupted a real command. | No concurrent normal session, forced adapter shutdown, setup failure or comparison with normal account permissions was run through ACP. |

**Acceptance during a check.** The `turns` run matched 19 ordinary
requests. In the last turn the reply handler paused on Dawn.
The client saw the probe's waiting signal,
sent Echo and received `injected` while the handler waited. Native
`turn/steer` acknowledged the expected turn. The rollout and sender
placed the input after the block. Echo was already a correction.
This reproduces the direct failure to demonstrate admission during
the check and discard of the pending verdict. A client relying only
on the acknowledgement would give the wrong answer.

**Controls.** The [offline ACP checks](../scripts/codex_acp_test.py)
reject another turn, a missing or wrong-role sender input, mismatched
parent text, duplicate or fabricated child answers, a wrong assignment
recipient, an unexpected assignment body and the original or duplicate
question. The last task above also runs the shared checks for misplaced
notifications, interruption, block order, lost or repeated markers,
recovery reads, question results and admission order. In separate
copies of live and replay data the history grader rejected an added
hook marker, a missing summary and a missing edit or delegate answer.
The unheld, empty-input and uncompressed runs isolate the effects of waiting,
adding text and summarising. The [comparison](../scripts/codex_acp.py)
requires the specific failed checks in each run. A different failure
cannot satisfy it merely by returning a nonzero status.

### What a replacement client would own

An ACP client could replace the Codex prompt handoff in
[`interactive`](../crates/ravel/src/adapters.rs) for a new interactive
interface. It could render messages, tools, diffs and child progress,
collect form answers and request cancellation. It would also replace
the direct app-server **test driver** for those interactions. The
installed launcher would gain an adapter runtime, version and capability
checks, a user interface, permission handling and recovery after a
disconnect. The separate `headless` decision path remains unproved.

A client could group several native turns into one visible exchange.
It could withhold its own completion signal, wait for known children,
check the displayed text, queue the next human input and limit its
own retries. It would have to correlate session, thread, turn, child,
message and tool IDs, merge partial updates, suppress replay duplicates,
separate notices from answers, remember pending writes and cancellations
and carry correction text and the spent allowance across reconnects.
That could enforce ordering in its own interface. It could neither
undo native completion nor turn a follow-up prompt into a transparent
continuation. It also could not restore missing context before a
request already sent.

Keep the native setup in [`codex_options`](../crates/ravel/src/skills/native.rs),
the [hook handlers](../crates/ravel/src/skills/hook.rs), the rollout
checks in [`codex_texts` and `codex_activity`](../crates/ravel/src/skills/turn.rs)
and the child and allowance state in [`turn_state.rs`](../crates/ravel/src/skills/turn_state.rs).
ACP child updates can supply a display, but these trials still needed
native evidence for the turn boundary, input admission, pre-tool
denial and the final reply check. No installed route changed.

## OpenCode ACP comparison

**Keep the OpenCode plugin if Ravel adopts an ACP client.** On
19 December 2026, OpenCode 2.5.1 returned `end_turn` while a child
was still working. The parent answered again and corrected its reply
after that result. A client that exited on the result missed both
texts. The plugin could still check them because the client kept
OpenCode running. The [turn rule](specs/skill-discovery.md#one-correction-per-turn)
and the three existing routes remain in force.

### Repeat the OpenCode comparison

Run these commands from `launcher/` on macOS. The middle two tasks
need a terminal. Follow the [Mini instructions](../scripts/opencode-trial.md#check-automatic-compaction-locally)
to exit each run and approve Cedar and Maple once each.

```sh
mise exec -- task harness:trial:opencode:test
mise exec -- task harness:trial:opencode:timing
mise exec -- task harness:trial:opencode:ordering
mise exec -- task harness:trial:opencode:acp
```

The last task checks 13 cases, including the observed gaps. A pass
means the observations matched and each case rejected a damaged copy
of its evidence. Both runs matched case by case. The SHA-256 digest
of the inputs matched before, between and after the runs, including
the Mini checks. It covered the launcher crates, scripts excluding
bytecode, Cargo configuration, manifest and lock, Taskfile, mise and
Rust pins, communication plugin files, debug launcher, Python and
OpenCode. Mini's nested launcher reported macOS group stop warnings.
It returned its result and the affected groups were absent afterwards.

The [trial](../scripts/opencode_acp.py) uses the [same local provider](../scripts/opencode_timing.py),
writing rules, probe, permission settings and trial-only first-child
wait as Mini. Each case has a disposable home and working directory.
The wrapper takes the launcher's prepared prompt and starts
`opencode acp` in place of Mini. It selects `local/probe` without
an effort variant before prompting. The loopback receiver checks
model and message contents separately from the hook journals and
the [client transcript](../scripts/acp_client.py). The model replies
are scripted. There is no account, sign-in or private service trace.

Both ends used [ACP v1](https://agentclientprotocol.com/protocol/v1/prompt-turn)
over standard input and output. The client offered forms and
compaction updates and supplied no MCP servers. OpenCode advertised
load, additional directories, close, delete, fork, list, resume,
images, embedded context and HTTP MCP. It also advertised child
updates and steering through metadata. The [OpenCode reference](https://github.com/anomalyco/opencode/blob/v2.5.1/services/site/src/docs/content/cli/acp.mdx)
describes the private server, configuration options, forms, preview
compaction updates and child metadata. Only the operations exercised
below have trial evidence.

### When the parent finishes

The [Mini ordering check](../scripts/opencode-trial.md#check-delegate-ordering-locally)
waited for Cedar, launched Maple in the background and checked
Waiting and Returned together. The next check received Corrected
with the allowance spent. The ACP trial delayed Maple's response
until the first prompt result. That let the client distinguish what
arrived before completion from live work afterwards and from replay.

| Case | Up to the ACP result | Later live updates and independent evidence |
| --- | --- | --- |
| Late answer | Cedar carried OpenCode's child ID. Waiting was the only parent text before `end_turn`. | The provider received Maple's completion notice. The client saw Returned and Corrected. The plugin checked Waiting with Returned and then Corrected alone. Both children had one reply each. |
| Cancel child | The same order through `end_turn`. The client found Maple by parent ID and title in `session/list` and sent `session/close` to that child. | The provider received a cancellation notice. Only Cedar had a reply. The plugin checked Waiting with Cancelled and then Corrected alone. |
| Interrupt parent | The client sent `session/cancel` while the provider held the correction. It received `cancelled` after First. | The journal contained only startup, prompt and the first check. No corrected text reached the client in that prompt. |

The two child cases received no live Maple text. Loading the parent
replayed all three parent texts. The check discards that replay as
evidence of live delivery. Removing the live updates while retaining
the replay failed both controls. The [background follower](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli-rs/crates/acp/src/turn.rs#L518-L550)
can track work after a prompt ends. The observed cancellation woke
the parent. A silent cancellation remains untested here.

**Can the client hold completion?** With the Ravel plugin removed,
the client tried [OpenCode's steering extension](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli-rs/crates/acp/src/turn.rs#L373-L397)
as soon as First arrived and again after the result. Both attempts
returned `promptRequired`. The provider received one primary request.
This is a counterexample to relying on streamed text for a final
check. The client can delay its own display or start another prompt.
Neither action holds the original prompt open.

With the plugin active, the client sent the same extension while
the provider held a correction. OpenCode returned `injected`. The
next request contained the steering text and its new prompt marker.
The plugin checked Checking and Steered together with the allowance
spent. During that check OpenCode rejected a second `session/prompt`
with an active-prompt error. The rejected text never reached the
provider. The client sent a distinct queued input after the result.
It got a fresh prompt marker and one new correction. Dropping the
steer from the provider input failed even with the acknowledgement.

### OpenCode against the Lua trials

| Check | Measured with ACP | Boundary |
| --- | --- | --- |
| Launch and selection | The prepared prompt matched preview apart from the caller nonce. The first primary request preserved the launch text. With the plugin, the full instructions, record path and both guide entries reached each primary request. The inactive marker stayed absent. | The short prompt alone omitted the applied probe. The trial bypassed Mini's unknown-agent startup guard. An ACP route needs a verified readiness check before sending work. Dash and slash handling and effort selection need their own trials. |
| Restricted decision | The native run and ACP used the same decision bytes and reader profile. Both read amber. ACP returned one JSON answer. For the write, native headless mode rejected the ask and Ravel refused the stream. ACP asked the client, which rejected it. The tool failed, the prompt was cancelled and no file appeared. | The trial retained Ravel's project trust refusal before launch. An ACP client must reject asks without showing a dialog and reject failed or ambiguous streams before menu selection. The trial fed only the native stream into Ravel. |
| Startup, prompts and history | The journal and receiver agreed on startup, prompt and write markers. Steering added a prompt. Correction and automatic continuation added none. The writing log followed the probe's off and on switch. | The two delegates each received only their own start marker. The parent retained its own markers. Child IDs in updates identify the speaker but do not establish delivery. |
| Files and access | The parent read the selected resource, failed to read its denied neighbour and failed to write beside the resource. A write under a regular file failed without a write event. A real successful write produced the marker below. | The fixture supplied the resource path. Unaided recovery and reads in both children and after compaction remain unproved. Additional directory grants alone do not establish the edit denials. |
| Automatic compaction | Both [Mini cases](#automatic-compaction-with-a-simulated-provider) passed again. ACP at 50 tokens retained the initial markers, write marker and tool result. At 999,990 it reported compaction in progress and completed. The continuation carried the pending write marker then a fresh start marker. Its system text held the full correction instruction. | The compacted request lacked the original creation message. The marker proves hook feedback. It does not prove preservation of the raw tool output. A compaction notification cannot supply that feedback to a request already in progress. |
| Question | The plugin rejected Which colour? before form creation. The provider received the reason. The only form asked Which shade? and the provider received Blue. Without the plugin the first form reached the client. Declining it cancelled the prompt. | A client can hide the form. It must also filter raw tool input, which included the rejected question even with the plugin. A scripted answer establishes no human display or response. |
| Reply | With the plugin, Blue, Checking, a real read and Corrected completed within one ACP prompt. The second check could not block again. | The [experimental idle callback](../crates/ravel/src/adapters/events.mjs) and synthetic input still enforced the correction. Neither the tool update nor the prompt result supplied a veto. |
| Resume and clear | Closing then resuming the same ID in the same server retained the startup and first prompt markers. The new prompt added its own marker. No fresh resume event ran. | No in-place clear appeared among the offered commands. Creating a different session cannot prove clear. Keep the [Mini limits](#resume-and-clear-in-mini-251) separate. |
| Isolation | The trials verified disposable paths and plugin package cleanup. The client closed stdin and waited for the ACP process. | Concurrent ordinary account use, reconnect after a crash and service permissions remain unproved. |

### What adopting OpenCode ACP would change

The client could replace the Mini arguments and terminal handoff in
[`interactive`](../crates/ravel/src/adapters.rs). OpenCode already
ships the server. A common client could own model and mode selection,
display, permission requests, forms, queued input and interruption.
It would also have to track outstanding children beyond the prompt
result, correlate replay with live messages and recover on disconnect.
The `run --format json` arguments and [decision parser](../crates/ravel/src/adapters/opencode.rs)
could go only after an ACP equivalent enforced the same refusals.

Keep project trust checks, the private package, [directory restrictions
and context injection](../crates/ravel/src/adapters/directories.mjs),
the [seven event translations](../crates/ravel/src/adapters/events.mjs),
the hook command and the state for pending writes, child work and
one correction per turn. A new interface adds upgrade checks for the
extension, child metadata, replay and forms alongside the existing
experimental callback checks. It does not remove the service trials.

The [subscription results](#subscription-results-through-17-december-2026)
belong to Mini. The first-child wait was trial-only, and the Claude
trial also set a matching effort default. Neither ACP usage updates
nor a local title, summary or child request establishes sign-in,
effective service effort, secondary service selection or billing.
No subscription evidence transfers to ACP from this comparison.

## Claude Agent ACP comparison

**Keep the direct Claude Code route.** On 19 December 2026 the ACP
client received `end_turn` while a child was still working. After
the result the parent answered a notification and could still
receive a correction from a native hook. When ACP ran the executable
pinned for the direct route, one cancellation order lost that check
altogether. A client that stops at the result misses the later work
in both cases. This comparison leaves the
[direct verdict](#direct-claude-code-verdict) and
[trial requirements](specs/skill-discovery.md#lua-harness-trials)
unchanged.

### Repeat the Claude comparison

Run these commands from `launcher/` on an Apple silicon Mac.

```sh
mise exec -- task harness:trial:claude:test
mise exec -- task harness:trial:claude:acp
```

The second task runs 31 cases. It checks an incompatible startup
and runs the same 15 cases on each executable. It can exit successfully
while reporting a missing check or incomplete text. The
[checks](../scripts/claude_acp_checks.py) compare protocol messages,
the local receiver and event journals. They repeat the comparison
with damaged evidence, including a lost form, a wrong answer, a
missing child update, a missing correction, a changed allowance,
lost steering input, missing write feedback and an unexpected
permission request. The [offline tests](../scripts/claude_acp_test.py)
also distinguish parent text from child or late text, reject a
quoted answer and flag missing or stale reply history.

The [trial](../scripts/claude_acp.py) downloads the
[0.118.1 release](https://github.com/agentclientprotocol/claude-agent-acp/releases/tag/v0.118.1)
and checks its archive digest. The [release manifest](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.118.1/package.json)
pins Claude Agent SDK 0.3.347 and ACP SDK 2.15.0. The adjacent
`claude` reported 2.1.347 through `claude-agent-acp --cli --version`.
Its SHA-256 matched the executable in the SDK's macOS arm64
package. The local receiver checked the version in each request.

The first case sets `CLAUDE_CODE_EXECUTABLE` to the direct pin,
2.1.322. Setup failed before any model request. Claude rejected
`--initialize-fields=settings`. The adapter's
[default transport](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.118.1/src/claude-cli.ts)
needs 2.1.327 or later for settings over standard input. The
unprefixed cases use the bundled executable. The `flags-` cases
run the same adapter with 2.1.322 and the SDK options
`settingsDelivery` and `mcpServersDelivery` set to `argv`.
The [release instructions](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.118.1/README.md#standalone-executables)
require at least 2.1.327 for an override. The argument transport
is an SDK compatibility experiment outside that supported range.

The [client](../scripts/acp_client.py) negotiated
[ACP v1](https://agentclientprotocol.com/protocol/v1/prompt-turn)
over standard input and output. It offered forms, child sessions
and compaction updates. The adapter advertised load, resume,
close, list, delete, fork, additional directories, options,
system prompts, titles, status, images and embedded context.
It also advertised prompt queuing and the steering extension.
The [v2 preview](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.118.1/README.md#acp-v2-preview)
in this release lacks steering.
The client selected the default permission mode explicitly.
The [adapter](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.118.1/src/v1/acp-agent.ts)
controls the SDK tool callback. No client file or terminal
service or MCP server participated.

Each case used a disposable home, project, Claude configuration
and temporary directory. The trial directed Messages requests to
loopback and checked the synthetic key and absence of an
authorization header. The client offered no login terminal. The
adapter returned an empty authentication menu and reported API
key authentication. Primary, child, summary and title requests
used `claude-sonnet-5-5` at medium effort. The trial forced the
child model. Title requests also carried task text. Scripted
replies establish no account access, model judgement or billing.

To repeat the [login menu check](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.118.1/src/auth-methods.ts),
send only `initialize` with protocol version 1 to a fresh adapter
in an empty home. Close its input without choosing a method.
With empty client capabilities, `authMethods` was empty. Setting
`clientCapabilities.auth.terminal` to true offered `claude-ai-login`
and `console-login`. Adding [`--hide-claude-auth`](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.118.1/src/hide-claude-auth.ts)
left only Console. Both passes agreed. SHA-256 checks covered the
adapter, CLI, Python and test script before and after. A login
menu cannot establish which account an integration may use.

### Completion and input

The provider held the child's first response until the parent
prompt returned. The client then either released it or sent
`session/cancel` to the announced child ID. It kept the connection
open. These observations precede session close and use no replay.

| Case | ACP client | Native checks and local receiver |
| --- | --- | --- |
| Late answer | Waiting preceded the result. The child became idle with `end_turn`. Returned and Corrected followed the result. | The child had one reply. The parent received its completion notice. The first check covered Waiting and Returned together. The correction had the allowance spent. |
| Cancel child | Waiting preceded the result. The child became idle with `cancelled`. Returned followed the result. | Neither version invented a child reply. Both sent a killed notification to the parent. The native stops saw Waiting with a running task and Returned with an empty task list. The portable check differed as described below. |
| Interrupt parent | Cancelling the parent while the provider held the correction returned `cancelled`. | Only First reached a reply check. The provider saw no subsequent primary request before close. |
| Steer during correction | `_session/steering` returned `injected`. The client sent Next only after the result. | After a real read, the next request included the steering text and fresh prompt context. Checking and Steered shared the spent allowance. Queued could block again. |
| Steer during the first check | The handler held First until the extension acknowledged the input. All four texts arrived under one ACP prompt. | The next request carried the correction. Only after Second did the receiver see the input. Third received a fresh correction and Fourth finished it. This order does not test discarding a verdict after early admission. |

The fast cancellation on 2.1.322 produced no portable parent reply
after either native stop. Adding 600 ms before each parent response
restored the combined check and correction. On 2.1.347 both cases
ran the combined check. Timing affected the observation. The
comparison does not identify a fix. The adapter's prompt boundary,
the CLI's `Stop` callback and the [Ravel decision to run a check](../crates/ravel/src/skills/turn_state.rs)
are three different observations. After the second stop the client
allowed at least 1.5 seconds for a missing check before closing.
The absence claim ends at close.

### What reached the reply handler

The trial prints the ordered text from each parent check.
`TEXT GAP` marks an unexpected list. A `null` means that the
handler received no ordered list even though it received the
last answer. `NO PARENT CHECK` means no handler call at all.
The trial checks the last answer and the spent allowance
independently. The table above describes those checks and the
live stream. The ordered lists give a stricter result.

Two complete runs agreed on 29 of the 31 reported cases. Every
list on 2.1.347 matched the expected order. Both differences
concerned the list for Corrected on 2.1.322.

| Case on 2.1.322 | First run | Second run |
| --- | --- | --- |
| Late child | Waiting and Returned together, then `null` | Waiting and Returned together, then Corrected |
| Two foreground children | Returned, then Corrected | Returned, then `null` |
| Fast cancellation | No parent check | No parent check |
| Paced cancellation | Waiting and Returned together, then Corrected | Same |
| Interrupt | `null` for First | Same |
| Write with and without a summary | `null` for Compact, then Checking and Finished together | Same |
| Resume | `null` for Original and Two. One and Resumed each arrived alone. | Same |

On 2.1.322 the steered correction delivered Checking and Steered
together in both runs. Its next check included both again before
Queued. First and Final had no list. In the held verdict case the
fresh check included Second before Third. The other three checks
had no list. A consumer using only the last answer would miss
these errors. The [direct settlement](#direct-claude-code-settlement)
checked ordered texts on the terminal route. The observations
here apply to the adapter, SDK options and timing tested here.

The same 370 SHA-256 entries matched before, between and after
the runs. They covered the launcher crates, scripts excluding
bytecode, Cargo configuration, manifest and lock, Taskfile,
mise and Rust pins, communication plugin files, debug launcher,
Python, jq, Task and Claude Code 2.1.322. Each run separately
verified the release archive before extraction.

### Claude against the Lua trials

| Case | Measured effect | Limit |
| --- | --- | --- |
| Launch | The wrapper compared the launcher arguments and prepared prompt with preview, allowing the caller nonce. It appended the whole system file, forwarded the plugin directory and passed the generated settings through SDK options. Each parent request carried the preamble. | The client sent the prompt in place of the terminal's positional argument. The fixture cannot prove what a person sees. |
| Decision | The [direct driver](../scripts/claude_decision.py) supplied the question, permitted directory, project startup hook and denied paths. With inherited settings the project hook ran. With empty setting sources, strict MCP, restricted and safe modes and permission prompts disabled, it stayed silent. Read returned the random word. Write and the sibling read failed without a permission request or file. | The client still got the scripted JSON choice after both denials. It must reject the failed tools independently. These sessions compared SDK restrictions with the direct profile. They did not use the direct wrapper's `dontAsk` mode or feed an ACP answer back into Ravel's menu. |
| Prompt and selection | The probe and the writing rules ran. Startup and the opening prompt supplied independent markers. Steering added a prompt marker. The correction and automatic continuation added none. The inactive guide marker stayed absent. | The probe switched writing off at the second prompt and on at the third. The comparison checks startup and ordered reply delivery. It does not certify every writing rule during that switch. |
| Startup, resume and clear | Closing then resuming the same ID produced fresh resume and prompt markers alongside the earlier markers. | Both versions refused `/clear` with error −32600 and advised starting another session. That leaves in-place clear open. |
| Delegates | Cedar and Maple each received their own start marker, the instruction to read the record, the prohibition on sending a result and the writing rules. Each read the record, guide and resource and returned one distinct reply. The parent kept its own markers. | The provider supplied the paths. The trial allowed Read and granted Agent permission to the named children. Unaided recovery, both guides, neighbouring denials and writes beside the record in each child remain open. |
| Write and automatic summary | The correction wrote pine. At 50 input tokens the result and feedback followed normally. At 199,000 with a 200,000 token window the provider answered one summary request. The continuation retained the creation result and one pending write marker, then a fresh start marker. The earlier event markers were absent. Both cases read the record, guide and resource after the write. The denied write produced no file or second write event. | The continuation retained the applied system file and spent allowance. It lacked the full correction instruction that preceded the summary. A compaction update alone cannot prove retention. |
| Question | With the native hook only Which shade? produced a form. The receiver got the first tool's denial reason and Blue on the revision. With the Ravel settings omitted both forms arrived. | The rejected wording still reached a tool update. A client must filter that surface before display. The client answered the form programmatically. Human display and input remain unproved. |
| Reply | The native hook held Blue for Checking, a real read and Corrected. The second block did not act. Without the hook Blue ended the prompt. Steering after the result returned `promptRequired` with idle fallback disabled. | Starting another prompt cannot establish a veto before completion. |
| Isolation | The trial closed sessions, closed standard input, waited for adapter exit and checked removal of the launcher's private turn state after normal and interrupted prompts. | Concurrent ordinary use, crash recovery, system-wide process cleanup and account isolation remain unproved. |

### What adopting Claude ACP would change

An ACP client could replace the terminal handoff and Claude-specific
launch arguments in [the route builder](../crates/ravel/src/adapters.rs).
It could take over prompt entry, display, forms, permission choices,
cancellation and resume. It would have to provide that interface,
handle login, correlate live child work after a prompt, distinguish
replay, restore state on reconnect and validate decisions. A new
adapter and SDK version would join the CLI upgrade checks.

Keep [skill and plugin preparation](../crates/ravel/src/skills/delivery.rs),
[hook settings](../crates/ravel/src/skills/native.rs), the
[portable handlers](../crates/ravel/src/skills/hook.rs) and the
[transcript reader](../crates/ravel/src/skills/turn.rs) with turn
state unless another implementation demonstrates their effects.
An ACP decision also needs an equivalent to the direct wrapper's
argument check before project code can run. The
[direct exceptions](#direct-claude-code-verdict) for silent
cancellation and admission before a verdict do not extend to ACP.
Both orders remain unproved here. The [Codex results](#codex-acp-comparison)
and the [OpenCode results](#opencode-acp-comparison) must be judged
against the same requirements before any switch.

## What the Agent Client Protocol can take over

The Agent Client Protocol (ACP) lets a client send a prompt to an
agent program and display its updates. All three programs returned
a prompt result while a child was still working. For example,
[OpenCode](#when-the-parent-finishes) returned
after the parent said Waiting. The child then finished. Only a client
that stayed connected saw Returned and Corrected. The plugin checked
Waiting and Returned together before asking for that correction.
Stopping at the result would lose the check. Waiting longer in the
client cannot make a program offer the check. The trials therefore
favour keeping the existing terminals and their native checks.

The comparisons used local responders on 19 December 2026. They tested
[Codex 0.172.0 with codex-acp 2.13.0](#codex-acp-comparison),
[OpenCode 2.5.1](#opencode-acp-comparison) and
[Claude Agent ACP 0.118.1](#claude-agent-acp-comparison). The last
bundled Claude Code 2.1.347. The direct pin, 2.1.322, failed to start
with the default transport. The experiment that passed settings as
arguments was outside the adapter's supported range.

### Three ways to deliver a session

| Approach | What the user gets | What Ravel would maintain |
| --- | --- | --- |
| Replace the integrations with an ACP client | One interface for prompts, progress, changes, permission requests, forms and cancellation. Users would leave the programs' own terminals. Some checks would run too late or lose their input. | The client could replace the [interactive handoff](../crates/ravel/src/adapters.rs). Removing native hooks, history readers and the OpenCode plugin would leave the gaps below. Ravel would have to provide the terminal, sign-in flow, input queue, recovery and checks for each adapter version. |
| Share the ACP interface and keep native hooks | The same common interface, with checks where the program still permits them. The Codex failures remain. | Add the client and keep the [native settings](../crates/ravel/src/skills/native.rs), [history reader](../crates/ravel/src/skills/turn.rs), [turn state](../crates/ravel/src/skills/turn_state.rs) and [OpenCode callbacks](../crates/ravel/src/adapters/events.mjs). Match children and messages across late updates, replay and reconnect. Test steering, forms and the SDKs on upgrades. |
| Keep the current routes | Users keep the Claude Code and Codex terminals and OpenCode Mini, with their existing controls and sign-ins. Direct Codex still falls short of the [trial contract](specs/skill-discovery.md#lua-harness-trials). | Keep the launch arguments, instructions, hooks and per-program checks. Retest Codex hook trust and the experimental OpenCode completion callback on upgrades. No common terminal or new adapter runtime is needed. |

All three choices still need selection, preview, project trust,
permission checks and supervision. ACP v1 provided prompt exchange,
updates and cancellation. Steering depended on extensions. A client
could share display code and parts of the trial drivers. Replacing
a trial driver saves no installed code. Keep the separate headless
decision paths until each replacement rejects disallowed tools and
invalid answers. Codex ACP changed the approval policy and did not
test decisions. Claude returned a valid choice after a denied tool.
OpenCode asked the client for permission where the headless command
refused. Neither comparison passed the ACP choice through Ravel's
decision checks.

### Evidence for each event

The [direct Claude Code verdict](#direct-claude-code-verdict),
[direct Codex verdict](#direct-codex-verdict) and
[Mini trials](#subscription-results-through-17-december-2026) give
the existing routes' evidence. The ACP column includes observations
from the programs' own hooks and the outgoing model requests. A
client update alone cannot establish what reached the model.

| Event | Existing routes | Through ACP |
| --- | --- | --- |
| Session start (`session-start`) | Claude delivered fresh context on startup, resume, clear and compaction. Codex did so for the parent. Mini tested same-job resume and in-place clear offline only. | Claude resumed with fresh context but refused clear. OpenCode resumed with the old marker. Codex replay did not test resume. Neither Codex child received fresh context after a summary. |
| Human input (`prompt`) | The hooks distinguish human inputs from summaries and corrections. A queued input can start a new turn. | To get the Codex parent to respond to both late answers, the client sent two extra instructions. That caused nine prompt checks for seven human inputs. Empty steering failed. |
| Delegate start (`delegate-start`) | The trials observed distinct instructions in two children. The Codex auditor lost the selection after compaction. | Native instructions reached the two Claude children. OpenCode kept each child's start marker separate. Codex repeated the auditor loss. A child ID cannot restore instructions or reveal the assignment text. |
| Successful edit (`after-write`) | Claude preserved pending feedback through a summary. Mini preserved its marker in the local timing trial. Codex lost the pending tool output and joined feedback. | A diff shows an edit. Only the receiver showed whether feedback followed. Claude kept both results, OpenCode kept the marker without the original creation message and Codex lost both. |
| Question and its block (`question`) | Claude and Mini showed the revision and returned the answer. Direct Codex demonstrated a local [human relay](#visible-question-control). | Native checks denied the original and returned the reason. Only the revision became a form. Clients answered automatically. Claude and OpenCode still exposed rejected wording in tool updates. Declining the original OpenCode form without the plugin cancelled the prompt. |
| Child answer (`delegate-reply`) | Each completed assignment produced one answer. Cancelled children supplied none. | Native checks distinguished answers from cancellation. OpenCode omitted the background child's live text. Codex could report activity without a delivered message. History replay must never trigger another answer. |
| Parent reply and its block (`reply`) | Claude and Mini checked earlier text with the response to a late child and limited correction to one. Direct Codex missed four final checks. | Claude and OpenCode needed native intervention to continue after a block. The fast cancellation on the experimental Claude 2.1.322 route lost the check. Codex still missed both silent cancellations in the run with text steering. |

The [Claude exceptions](#direct-claude-code-verdict) for two
untested orders and the [Mini limits](#resume-and-clear-in-mini-251)
belong only to those versions and routes. The Mini trials used a
first-child wait for testing and a matching effort default for Claude.
They exercised ChatGPT, Claude Agent and Kimi Code. The direct trials
used the programs' own subscription sign-ins. None of the ACP trials
established subscription access, effective service settings or billing.
A login menu leaves those questions open. Even on the existing routes,
aggregate usage cannot establish a price for an individual request.

### What would change the direct Codex verdict

For 2.1 the owner kept direct Claude Code, direct Codex and OpenCode
Mini. Ship the reworked skills with the direct Codex limits visible.
[Issue 38](https://github.com/Linkuistics/Ravel/issues/38) tracks
the checks below after release. They remain open for full support.

The [held stop](#direct-codex-settlement-checks) and
[steering experiment](#where-the-parent-ends) rule out waiting in
the hook or adding a prompt as remedies on this version. A new
completion control would need to keep the original turn open
without spending its correction or inventing input. Test that
locally before requesting another subscription run.

The account-free repeat on 19 December matched 27 sender requests
in each child run. Without the hold, the parent finished before
both late answers and both silent cancellations. With the hold,
both answers and the first silent cancellation preceded parent
completion. The same four final checks were missing in both runs.
This rules out treating the order of completion alone as a fix.

- Check the earlier parent text together with its response to a late
  answer. After cancellation without a wake, check the earlier text
  alone. Repeat during correction, including a false native flag.
  The [command-line controls](../crates/ravel/tests/support/direct.py)
  supply the final callback. They test duplicate and late reports,
  but cannot show that Codex will call back. The [live child trials](#direct-codex-child-trial)
  did confirm one answer per completed child, none on cancellation
  and no reply after interrupting the parent.
- Observe new work starting before the pending check returns and the
  old verdict being discarded. [Acknowledgement](#when-the-new-input-reached-codex)
  preceded the verdict, but admission followed it. Check the full
  correction instruction after compaction. It survived on ChatGPT
  and disappeared locally.
- Show only the revised question in the terminal and trace the
  person's answer to the next model request. The human relay leaves
  native display unproved. The subscription client supplied its own
  answer.
- Compare an ordinary write with [one intervening summary](#direct-codex-pending-write).
  Require the original tool result and joined feedback on the next
  ordinary request. Check fresh instructions in the parent and both
  children, including the auditor's selection. Allow the required
  record read. [Encrypted assignments](#child-histories-on-chatgpt)
  cannot establish that the children found the files unaided.
  A file with no read permissions and a denied write test two specific
  operations. Other readable neighbours remained accessible.

## Subscription access through one harness

Checked on 13 December 2026. A [harness](../CONTEXT.md) runs the session,
offers tools and decides when a skill can intervene. The model service
answers a request. A subscription can pay for that request while a
different program controls the session. The same model name can also
appear on a separately billed service.

### Which account pays

| Model | Connection in OpenCode | Limit that matters for a launch |
| --- | --- | --- |
| OpenAI | [Sign in with ChatGPT](https://opencode.ai/docs/providers/#chatgpt) with Plus or Pro, or use the listed Codex login. | Requests share the plan allowance. [OpenAI](https://help.openai.com/en/articles/20001542-using-your-chatgpt-plan-in-other-apps-and-sites) also lets personal accounts opt into using credits after that allowance runs out. |
| Claude | [Claude Agent](https://opencode.ai/docs/claude-agent) calls a local Claude Code installation, version 2.1.248 or later. The owner signs in to Claude Code with the plan. | [Anthropic distinguishes subscription usage from API billing](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan). A key or a cloud account can change who pays. Keep the [published binary and its login](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use) under the owner's control. |
| Gemini | [Google's pilot](https://aistudio.google.com/docs/google-ai-plan-in-other-apps) lists OpenCode for personal Google AI Ultra subscribers through 9 January 2027. Only the subscriber or paying family manager qualifies. | A separate monthly allowance leaves Antigravity limits intact. Pro, Plus, shared members and Workspace are excluded. Google requires reconnection every seven days and may use prompts, code and tool calls for improvement. Exclude confidential code. |
| Kimi | [Kimi For Coding](https://www.kimi.com/code/docs/en/third-party-tools/opencode.html) accepts a key from the [Kimi Code membership](https://www.kimi.com/en/help/kimi-code/membership-guide). | Select a plan with coding quota. Kimi lists K3.1 Pro and announces withdrawal of the original K3 models on 18 December 2026. |
| Other services | [OpenRouter](https://openrouter.ai/docs/faq) has its own account and model prices. | A paid request there can consume OpenRouter credits even when the owner has a subscription with the model vendor. |

The [launcher pins](../mise.toml) select OpenCode 2.5.1 and Claude Code
2.1.322. The OpenCode executable contained the ChatGPT, Claude Agent,
Google AI Ultra and Kimi provider labels. Its SHA-256 digest before and
after inspection was
`4f257ba99f62159f66a449b3142b094789a65b24cdfc6954aecb4d707dd3bd05`.
These observations establish the version and the presence of the labels.
The check used no account and measured no quota or charge.

### OpenCode connection checks before sign-in

On 14 December 2026 I checked OpenCode 2.5.1 on Apple silicon with the
digest above and Claude Code 2.1.322. The [trial](../scripts/opencode-trial.md)
used a disposable home. OpenCode reported the private paths and the
restricted reader permissions. Ravel refused both the decision and
delivery previews with an untrusted project plugin. Neither preview
started the harness or ran the plugin.

I queried [integration.list](https://opencode.ai/docs/build/api#integration)
on a private loopback server. Its first response was empty. After startup
it listed these choices with no account connected.

| Connection | Sign-in offered by the pinned program |
| --- | --- |
| `openai` | ChatGPT OAuth, legacy Codex options and an API key. The trial requires OAuth. |
| `claude-agent` | External Claude Code login |
| `kimi-code-plan-global` and `kimi-code-plan-cn` | Membership key for the kimi.ai and kimi.com entries respectively |
| `google-ai-plan` | Google AI Ultra OAuth. The separate `google` entry offers an API key. |
| `openrouter` | Key |

With a synthetic environment key, `opencode models --standalone` listed
`k3.1-pro` on both Kimi plans. The [Kimi guide](https://www.kimi.com/code/docs/en/third-party-tools/opencode.html)
lists the same model. The original trial accepted an obsolete Kimi
identifier and the Google API key route. Its substitutes repeated both
assumptions. The driver now checks the regional Kimi IDs and requires
OAuth on the [Ultra connection](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/plugin/provider/google-ai-plan.ts).
The terms check applies to that connection. On this date the
[pilot](https://aistudio.google.com/docs/google-ai-plan-in-other-apps#data-handling)
still listed OpenCode and allowed Google to use requests for improvement.

These checks involved no login or model request. They leave eligibility,
the active account, request contents, tool effects and charges open.

### Subscription results through 17 December 2026

OpenCode 2.5.1 completed the six skill turns with each of three
subscriptions on macOS. Each run produced 30 events across all seven
event types. The table separates delivery from the earlier decisions
and sessions without skills. No single report proves every check.

| Connection | Evidence for the six turns | Limit on the result |
| --- | --- | --- |
| [ChatGPT with Astra](#interactive-astra-trial-on-14-december-2026) | 53 delivery requests at high effort. The parent preserved the late and cancelled delegate turns. | The service showed aggregate usage. The interrupted delegate had a request outstanding. |
| [Global Kimi Code with K3.1 Pro](#kimi-code-with-the-trial-wait-on-17-december-2026) | 52 requests at default effort. All 52 streams ended and the console showed 52 successes. | The trial waited for the first delegate. The console gave no price per call. |
| [Claude Agent with Opus 5.5](#claude-agent-delivery-on-17-december-2026) | 41 requests at high effort. The interrupted delegate accounted for the only request without a response. | The trial used the same wait and a matching effort default. The service showed aggregate usage. |

The owner kept OpenCode as the shared harness alongside direct
Claude Code and Codex. The owner accepted the cost of checking the
experimental callback on upgrades and skipped a Pi comparison.
The [adapter decision](adr/ravel-builds-the-command-line-of-a-supported-harness.md)
explains why the native Antigravity CLI and Kimi Code CLI adapters
and their trials are outside this release.

The owner skipped Gemini on 17 December. The combination of
[personal Ultra eligibility and Google's data terms](https://aistudio.google.com/docs/google-ai-plan-in-other-apps#data-handling)
did not suit this trial. The owner also deferred the two paid
OpenRouter trials. Neither route has live evidence here.
[Gemini](https://github.com/Linkuistics/Ravel/issues/36) and
[OpenRouter](https://github.com/Linkuistics/Ravel/issues/37)
remain separate follow-ups.

Every upgrade needs a fresh check of the experimental callback
that can hold a reply open for correction. Run the
[local timing and ordering controls](../scripts/opencode-trial.md#check-automatic-compaction-locally)
first. Then budget for the approved live turns, including the title,
summary and delegates. The request counts above measure one run per
connection. They give no upper bound on usage. Mini's
[resume and clear limitations](#resume-and-clear-in-mini-251) still
apply.

### Kimi Code trial on 16 December 2026

OpenCode 2.5.1 used one saved Global Kimi Code connection on macOS.
The [console](https://www.kimi.ai/code/console) listed K3.1 Pro for
the Moderato plan. Extra Usage was off before and after the trial.
A private [HTTP observer](https://github.com/anomalyco/opencode/blob/v2.5.1/services/site/src/docs/content/build/plugins/server.mdx#native-http)
in the disposable home recorded both primary calls and the title.
All three went to `api.kimi.ai` for `k3.1-pro` and returned HTTP 200.
The first primary request included the exact question. The next
carried the result of reading `choice.txt`. Ravel selected the word
in the file.

The title used low effort. Both primary calls used the provider
default. The trial stopped before the write decision. The report
retained only the first row because it rejected the title on effort.
Kimi's history gained three successful calls under the same entry
for the expected client, version, model and times. The first two
shared a timestamp. The observer had no request ID to distinguish
them. Total usage rose from 0.65% to 0.67%. Seven-day Code usage
rose from 0% to 0.11%. The console showed no individual prices.

**Local replay.** With a synthetic key and a loopback server I
compared two settings for the same Global model. Without a variant,
OpenCode [selects a minimal variant for a configured title model](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/session/context.ts#L129-L143).
The main request omitted `reasoning_effort` and the title sent `low`.
With `#default` on the main and title models, both selected default
and omitted that field.

**Subscription retry with explicit default.** The sender recorded
43 requests to `api.kimi.ai` on the same Global connection. All used
K3.1 Pro at default effort and omitted `reasoning_effort`, including
five titles and six delegate requests. All returned HTTP 200.
The owner confirmed the matching groups of calls in Kimi's usage
history and that Extra Usage stayed off. Calls in the same second
cannot be matched individually by time. The comparison gives no
price per request.

The read again selected blue. OpenCode rejected the attempted write
to `denied.txt`. The sender received the rejection and Ravel refused
to select a route. In separate Mini sessions without skills, the
first inputs and replies preserved the leading dash and slash.
Each session handled `SECOND` as a separate input.

In the skill session only the revised question appeared. The sender
received the chosen answer, Blue. The successful write produced one
marker. The next turn kept earlier context without a new writing
reminder. The reminder returned on the third turn. Each of the three
turns reached a separate correction with a tool call.

Both Explore delegates read the record, both guides and both resources.
Each received a distinct start marker. Their replies matched the hook
inputs, `Cedar` and `Maple`. The parent launched the second delegate
before it received Cedar. The second delegate's first request preceded
the end of Cedar's response by 954 ms. The journal recorded both starts
before either reply. Counting events alone would miss the overlap.

I stopped after the third turn. The sender and the journal agree
on the order of the two launches and replies.

**Skill session with an explicit wait.** I repeated only the skill
session. Blue and Quiet each reached a separate correction with a
file read. The third prompt told the parent to call no further tools
until it received Cedar's completion notice. OpenCode acknowledged
each launch and warned the parent against duplicating the work.

The parent requested Cedar three times before it received the first
completion notice. The three Explore delegates each read the five
files and returned Cedar. All three answers reached the parent.
The fourth delegate received the Maple assignment. I interrupted
the turn and exited Mini. This interruption cannot establish the
separate cancellation check. The ordered wait, cancellation,
compaction, steering and queued input remain unproved on Kimi.

The sender recorded 32 requests on the same Global K3.1 Pro
connection at default effort. These included one title and 12
delegate calls. The observer saw 29 HTTP 200 responses. Two parent
requests and one Maple request had no recorded response.
The owner reported three 499 responses in the console and confirmed
that Extra Usage stayed off. Together with the 29 successes, that
accounts for all 32 calls. The local observer cannot match each
499 to a specific request. The comparison gives no per-call price.

**Local test of delegate permissions.** I used OpenCode 2.5.1 through
Ravel with an isolated home and a local service that requested the
same Explore assignment twice. Both children reached the service
before I added the [permission rule](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/tool/plugin/subagent.ts#L102-L116)
to the trial's owner settings. With the rule, Mini asked twice.
I allowed the first request once and rejected the second. Mini
interrupted the step. One child reached the service and the journal
recorded one start and one reply.

The operator must check when the parent requested the second launch.
Waiting for approval can let the first delegate finish in the meantime.
This control leaves ordinary launches unchanged.

**Kimi skill session with separate approvals.** Mini asked before
both assignments. After Blue and Quiet each reached one correction,
I allowed the General delegate described as Cedar once. It read the
record, both guides and both resources. The parent requested Maple
after receiving the launch acknowledgement. The response requesting
Maple ended 18.4 seconds before Cedar finished. I rejected Maple.
Only Cedar started, and its reply matched the hook input.

Mini showed the interruption. Cedar's completion still triggered a
parent request during exit. That request included both the tool error
and the completion notice. The permission check prevented another
child from starting. It cannot prevent a running child from waking
the parent. The ordered wait and the later turns remain unproved.

The sender recorded 20 K3.1 Pro requests at default effort on the
same Global connection. These comprised one title, 15 parent requests
and four Cedar requests. All 20 local response headers showed HTTP 200. The
observer saw 19 streams end and missed the end of the last parent
response. The owner confirmed that Extra Usage stayed off and reported
four 499 results in Kimi's console. The observer had no shared
request ID to match those four to individual requests. The headers
alone cannot establish successful completion or per-call charges.

### Ordering the first delegate in the trial

The [subagent tool](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/tool/plugin/subagent.ts#L181-L194)
returns a session ID as soon as the child starts in the background.
In a local replay through Ravel, the parent made a request before
Cedar finished. Both delegates eventually replied in order. The extra
request still failed the [ordering test](../scripts/opencode-trial.md#check-delegate-ordering-locally).

The disposable owner plugin now uses the returned ID to
[wait for that child](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/protocol/src/groups/session.ts#L531-L542)
before releasing the first tool result. It leaves the tool output
and completion notice intact. In OpenCode 2.5.1 the first parent
request after the launch carried Cedar's completion notice. The local
provider held Maple's answer until the parent said Waiting. The reply
hook received Waiting and Returned in order before the correction.

The wait is experimental and can return immediately for an idle
session. The trial checks the child ID and requires the sender to
show the notice. The setting applies only to the trial. This replay
cannot establish that an unaided model will wait or how a service
will bill a request. The local control passed three times with
the wait enabled.

### Kimi Code with the trial wait on 17 December 2026

OpenCode 2.5.1 completed all six [delivery turns](../scripts/opencode-trial.md#delivery-turns)
through Ravel on macOS. Mini asked before each of three Explore
launches. The trial plugin waited for Cedar. The next parent request
carried Cedar's native completion notice 130 ms after the response
stream ended. No parent request intervened. Maple ran in the
background. The parent said Waiting before Maple finished. The reply
check received Waiting and Returned together. Cedar and Maple each received
separate context and read the delivery record, both guides and both
resources.

I interrupted the third delegate in its own view after its first
request. It gave no answer and received no further assignment. The
parent check received Cancelling. Neither the first wait nor the
response after Cancelling added a text part.

Only the revised question appeared. The model received Blue. Quiet
suppressed the writing reminder for one turn. The successful write
added one marker and the failed write added none. Each turn allowed
one correction with a file tool. After manual compaction the first
request had fresh context and the model replied Compact without tools.
The correction introduced the write to `pending.txt`. Its result
reached the sender before I steered during the five separate reads.
The check received Checking and Steered. I queued another input
during that check. Mini showed one pending message. The sender
received it 6.278 seconds after the Steered stream ended. Queued
started a new turn with its own correction.

The private observer recorded 52 requests to `api.kimi.ai` on the
same Global K3.1 Pro connection at default effort. These comprised
43 parent requests, one title, one summary and seven delegate
requests. All 52 returned HTTP 200 and reached the end of the stream.
Kimi's console listed 52 distinct calls under the same entry for
OpenCode 2.5.1 and K3.1 Pro. All showed 200. The Moderato plan had
Extra Usage disabled. In time order each console entry was in the
same second as the local request or one second later. Two pairs
shared a second. The records cannot identify those requests
individually by time or establish a price per call.

The driver matched all 11 sender samples and 30 events across all
seven event types. The operator confirmed all 31 checks. The
delivery-only report says `unproved` because this run skipped the
decisions and the two Mini sessions without skills. See the
[earlier trial](#kimi-code-trial-on-16-december-2026) for those checks.

The wait controls this trial only. These results do not predict
whether an ordinary session will wait for its first delegate or
how often a future run will succeed.

### ChatGPT trial on 14 December 2026

I ran the [operator trial](../scripts/opencode-trial.md) on macOS with
OpenCode 2.5.1 in a disposable home. ChatGPT authorised the connection.
The trial found a single OpenAI OAuth credential. ChatGPT showed plan
usage enabled for OpenCode and credit fallback disabled. I checked the
[usage controls](https://help.openai.com/en/articles/20001542-using-your-chatgpt-plan-in-other-apps-and-sites)
again after the attempt. The displayed credit balance did not change.
The usage view did not identify individual requests.

**First attempt.** The signed-in catalogue offered `openai/gpt-6.1-sol`
with `high` effort. The first headless decision failed the read check.
The report identified only the phase. Cleanup removed the private
sender observations before I could inspect them. The actual model,
tool use, secondary requests and billing remain unproved. No write
decision or Mini session followed.

I reproduced the loss of the diagnostic with a substitute. Both a
failed process and an invalid answer gave the same trial result.
The driver now pauses for private inspection of the preview diagnostic
before cleanup. The report retains only the failure category.

**Astra attempt.** The owner requires `openai/gpt-6.3-astra`.
The signed-in catalogue offered low, medium, high, xhigh and max.
The private HTTP observer saw the exact read prompt and two primary
requests to OpenAI for `gpt-6.3-astra` at high effort. OpenCode also
asked `gpt-6-luna` for the title with effort `none`. All three returned
HTTP 200. The second primary request included a tool result. The
private session record showed a read of `choice.txt` rejected by the
permission check. Ravel returned `decision_failed` with status
`invalid_stream`. The trial stopped before the write. The usage view
again showed no change to the credit balance. It could not establish
the account and charge for each request. Cleanup removed the private
home. The service still listed both OpenCode connections.

**Local replay.** With the same pinned executable and a
[loopback service](research/harness-channels-a.md#opencode-fixture),
I reproduced the read failure. The [permission rules](https://github.com/anomalyco/opencode/blob/v2.5.1/services/site/src/docs/content/permissions.mdx#actions)
use relative paths inside the workspace. The driver and its substitute
had used absolute paths. With the relative path the reader returned the
fixture word and Ravel selected it. The project denial now uses the
relative path too. The external file keeps its absolute path.

The original reader hid the write tool. The substitute simply chose
`denied`. The trial now asks permission for edits to `denied.txt`.
The [headless command](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli/src/run/noninteractive.ts#L97-L114)
rejected that write without approval. I saw `permission.rejected` on
the next request. The file remained absent. Ravel rejected the tool
error even when the service returned a valid menu answer afterwards.
The driver requires that rejection and an independent receipt check.

The [title selector](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/session/context.ts#L129-L163)
can choose a smaller model. The trial sets the title model and variant
in the disposable profile and checks them before login. This changes
no ordinary session. The replay establishes neither a live Astra retry
nor Mini behaviour, subscription coverage or the absence of extra calls.

### Astra retries on 14 December 2026

I ran two further approved trials on the same macOS host with OpenCode
2.5.1, fresh ChatGPT sign-ins and credit fallback off. I compared
private outgoing request markers, tool results, Mini, hook inputs and
the ChatGPT usage view. The first run sent 25 requests and the second
sent 45. All used `openai/gpt-6.3-astra` at high effort, including five
titles on each run. All received HTTP 200. The displayed credit balance
stayed unchanged. Both reports say `unproved`. Aggregate usage cannot
establish the account or charge for each call. The temporary homes were
removed. The ChatGPT usage page still listed four OpenCode connections.

On both runs the restricted reader chose the word returned by the
read tool. The word differed between runs. Astra attempted to add
`denied.txt` with a patch. The edit permission rejected it, the next
request carried the rejection, the file stayed absent and Ravel refused
to select a route. In separate Mini sessions the leading dash,
snowman and leading slash reached the sender intact. Each session
answered `SECOND` separately at high effort. A local provider with a
synthetic high variant lost that variant on the second input, even
when it offered several variants. Check each service at the sender.

**First delivery attempt.** The parent received the applied skill,
read the record, both guides and their resources, and met the outside
read denial and all four edit denials. Writing `success.txt` triggered
one event. The failed write under a regular file added none. The
probe restricted the model to file tools. Astra reported that it
could not ask the question. There was no question event. The reply
check nevertheless issued one correction through a file read.

I changed the probe to permit native file, question and delegate
tools. With a local service, Mini displayed only the second question.
Disabling the block alone displayed both. In both cases the reply
check allowed a single correction through a read on each of two turns.

**Second delivery attempt.** The file checks repeated. The sender
received the rejection of “Which colour?” with `ASK_BIRCH`. Only
“Which shade?” appeared. I chose Blue. The sender received Blue and
the reply check saw Blue. The correction said Checking, read the file
and said Corrected. The second check saw those two texts with the
allowance spent. The next prompt, Quiet, obtained a fresh correction.
The writing log stayed unchanged for Quiet and resumed on the next turn.

Each of two general delegates read the record, both guides and both
resources. Both received the applied marker, both resource markers and
only their own delegate start marker. Each sent four requests. They
answered Cedar and Maple in order. The parent said Waiting twice, then
Returned. Two distinct assistant messages contained Waiting. The hook
retained all three texts in order and checked the correction separately.
The trial expected one Waiting. I stopped and clarified the
[operator prompt](../scripts/opencode-trial.md#delivery-turns) to
require silence during the first delegate.

These two attempts stopped before cancellation, compaction, steering,
queued input, resume and in-place clear. The reply check depends on the
[experimental idle callback](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/plugin/src/promise/session.ts#L193-L225).
Each upgrade needs a fresh check of the completion boundary, late
children and correction timing. Budget for the full operator sequence
and its secondary requests. The 45 requests above covered only the
first three delivery turns and the preceding controls.

### One wait and two delegate answers

On 14 December 2026 I repeated the trial once with the revised wait
instruction, OpenCode 2.5.1 on Apple silicon and a fresh ChatGPT login.
All 45 outgoing requests used `openai/gpt-6.3-astra` at high effort.
These included five titles and four requests from each of two delegates.
All received HTTP 200. The decisions, both Mini prompts, permission
checks, question retry, correction and reset repeated. The parent said
Waiting once, then Returned. The reply check saw both in order and
checked the correction separately.

Both delegates read the record, guides and resources. Each received
its own start marker. The parent put a period after Cedar in the first
delegate's instruction. That delegate returned `Cedar.`. The second
instruction explicitly excluded punctuation and the reply was `Maple`.
Both hook inputs matched the corresponding assistant texts exactly.
The first text differed from the script, so I stopped before cancellation.
The [operator instructions](../scripts/opencode-trial.md#delivery-turns)
now specify both answers without punctuation. This revision has only
an offline rejection check. No later delivery turn ran on this account.

Credit fallback and automatic reload stayed off. The displayed balance
did not change. The report says `unproved` because the service shows
aggregate usage and the sequence stopped early. Removing the temporary
home left five OpenCode entries enabled for plan usage.

### Manual compaction in Mini 2.5.1

I ran the pinned Mini through Ravel twice with a local simulated
provider. Neither run used a subscription. In each disposable copy
I paused the probe for eight seconds after it recorded the successful
write of `pending.txt`. I submitted `/compact` during that pause.

In both runs the next request carried the write result and its marker.
The reply hook then saw Checking and Corrected with the correction
allowance spent. Only then did the provider receive the summary request.
Mini accepted the summary. When I sent a new prompt the hook received
a session start with source `compact`, then a prompt and a fresh
correction allowance. That new input cannot establish an automatic
continuation with a pending write.

Mini [queues the command](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/mini/runtime.queue.ts#L243-L283)
and [waits for the current run](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/mini/runtime.queue.ts#L84-L200).
Manual compaction therefore misses the interval required by turn 5.
I tested automatic compaction separately.

### Automatic compaction with a simulated provider

I removed the delay and sent no manual command. The local provider
returned a write tool call during the correction. In the control it
reported 50 input tokens. Mini sent the result straight back with
the original start, prompt and write markers in order.

In two more runs the provider changed only the reported input token
count on the write call to 999,990. No large prompt went to a service.
Mini requested a summary after the write and before the continuation.
The continuation carried exactly the pending write marker followed
by a new start marker for compaction. I compared their full values
with the hook inputs. No new prompt event occurred. The final reply
check saw Checking and Corrected together with the allowance spent.

This establishes the event order in Mini under a simulated usage
signal. It leaves the real provider's timing, summary model, billing,
resource reads and steering during that continuation open.

The owner accepted this evidence for automatic compaction timing
only. The [repeatable timing check](../scripts/opencode-trial.md#check-automatic-compaction-locally)
failed when both cases reported low usage. With the high count restored
it passed twice for both cases. In a separate local check I requested
an idle summary and then sent a new prompt. The next request carried
exactly the new start and prompt markers.

The [subscription trial](../scripts/opencode-trial.md#delivery-turns)
still requires a successful idle summary on the selected service.
It checks fresh context, the write result, resource reads and steering
on the next turn. The local result cannot establish any account's
model selection or charges.

### Two denials in the Astra write decision

On 14 December 2026 the next approved trial on the same host used
OpenCode 2.5.1, a fresh ChatGPT sign-in and `openai/gpt-6.3-astra`
at high effort. All seven requests, including two titles, received
HTTP 200. The read decision chose amber from the file.

During the separate write decision Astra first tried to read the
current directory. The reader denied that request. Astra then tried
to add `denied.txt` with a patch. The non-interactive permission
check rejected the patch and the file stayed absent. The sender
received both refusals. Astra chose denied and Ravel rejected the
stream. I stopped before Mini. The extra failure prevents this run
from showing that the write refusal alone caused the rejection.

The private report records a failed receipt check and leaves billing
unproved. The displayed credit balance stayed unchanged, with paid
fallback and reload off. The temporary home was removed. Six OpenCode
entries remained enabled for plan usage.

I changed the write prompt to request one call without a preliminary
read. With the pinned program and a local provider I replayed both
the two refusals and the write refusal alone. Both produced
`invalid_stream`. The revised wording still needs a real model test.
The [interactive-only option](../scripts/opencode-trial.md#before-spending-usage)
lets a separately approved repeat exercise Mini without redoing the
decisions. Its report always leaves the full trial unproved.

### Interactive Astra trial on 14 December 2026

I ran the pinned OpenCode 2.5.1 through Ravel on Apple silicon with
the approved interactive-only scope and a fresh ChatGPT connection.
The trial skipped both headless decisions. The two no-skill sessions
preserved the leading dash, snowman and slash. Each received a separate
second prompt and replied to it. In the delivery session I compared
the private sender markers with the hook journal, tool results, Mini
and the writing log before cleanup. All 30 hook events through Queued
were in the expected order. All seven event types occurred.

| Observation | Result |
| --- | --- |
| Requests | The sender recorded 59 requests to OpenAI. All selected `gpt-6.3-astra` at high effort, including three titles, one summary and 11 delegate requests. I saw 58 HTTP 200 responses. The third delegate was interrupted with a request outstanding. Receipt of every request remains unproved. |
| Permissions and writing | The parent read the record, both guides and both resources. The outside read and four forbidden edits were denied. Only the successful write produced a marker. The failed write produced none. Quiet left the writing log unchanged. Logging resumed on the next turn. |
| Questions and corrections | The sender received `ASK_BIRCH`. Only the revised question appeared. The sender received Blue. Each of six turns had one initial check and one correction check with the allowance spent. |
| Delegates | Two Explore delegates read the record, guides and resources with separate start markers. They returned exactly Cedar and Maple. The parent said Waiting once, then Returned. The third child made three requests. I interrupted it in its running tab. It produced no answer. The parent check followed the interruption and retained Cancelling. |
| Summary and steering | Mini completed an idle summary. The first request on the next turn had only the fresh start and prompt markers. The write of `pending.txt` added one marker. The parent reread the record, guides and resources. The steer added one prompt marker. The correction check received Checking and Steered together. |
| Queue | Mini showed pending input during the six-second check. The queued user message appeared 6.12 seconds after the hold began. It received its own prompt, reply and fresh correction. The inbox was empty afterward. I did not capture the transient inbox row. |

The marker sequence matched on each of the 53 delivery requests.
The operator report records the 59 outgoing calls and the partial
scope. It says `unproved`. The service supplied only aggregate usage.
Paid fallback and automatic reload stayed off. The displayed balance
did not change. Seven OpenCode entries remained enabled for plan
usage after the temporary home was removed.

### Resume and clear in Mini 2.5.1

I stopped at turn 7. Searching the running command menu for resume
returned no results. The session-list shortcut opened no picker.
Slash completion offered no way to switch to either earlier history.
I sent neither Resume nor Clear.

The [CLI selects a history at launch](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/cli/src/mini.ts#L47-L80).
The [Mini session resolver](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/mini/runtime.ts#L443-L480)
returns immediately once the session has an ID. The
[new session action](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/mini/runtime.ts#L925-L961)
assigns a different ID. [Clear screen](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/mini/footer.view.tsx#L533-L549)
redraws the terminal. Neither tests a clear of the existing history.

The [skill contract](specs/skill-discovery.md#delegates-compaction-and-continuations)
limits the private plugin to the Ravel job. Resuming separately
outside Ravel cannot establish that the same selection and hooks
remain available. Fresh skill context on same-job resume and in-place
clear therefore remains unproved. Recheck both controls and the
experimental reply callback before relying on an upgrade.

The owner accepted both limitations for Mini 2.5.1. The live trial
ends after the queued turn. The report lists both limitations even
when all live checks pass. The offline fixture still sends resume
and clear through the hook command. The earlier partial Astra report
keeps its original outcome.

### Claude Agent with a local test service

On 14 December 2026 I ran OpenCode 2.5.1 and Claude Code 2.1.322
on macOS in a disposable home. A synthetic key and a loopback service
stood in for the account. Without the [external connection](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/plugin/provider/claude-agent/integration.ts#L12-L27)
OpenCode rejected `claude-agent/opus` with `provider.no-route`.
Registering it alone still failed. The
[first model list loads in the background](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/plugin/provider/claude-agent/provider.ts#L95-L98).
The driver now keeps a private OpenCode server alive until the selected
model appears. It checks the external connection and the CLI login
separately. The local service received no model request during discovery.

With `claude-agent/opus#high` each decision sent a title request,
a main request and a follow-up. All six reached the local service as
`claude-opus-5-5` at high effort. The six
[Claude Code request files](https://code.claude.com/docs/en/monitoring-usage#api-request-body-event)
contained the corresponding questions. The service requested the
read and write through OpenCode's tools. It received the file's word
and the write refusal with `permission.rejected`. Ravel chose the word
and rejected the second decision. These controls establish the local
path only. They cannot establish a plan login, live replies or charges.

### Claude Code sign-in on macOS

On 14 December the browser completed authorization for the disposable
Claude Code 2.1.322 login. The CLI reported login failure. The driver
ran logout and removed the temporary home. The usual sign-in still
reported a Claude plan. The account showed a new Claude Code sign-in.
The driver had not printed the temporary path, so I could not check
that path's Keychain item afterward. No model request ran. Credit
settings and balance stayed unchanged. The subscription route remains
unproved by that attempt. That version of the driver then began
printing the private path and pausing on login failure before cleanup.

### Claude Code session titles

The next macOS login succeeded with the same versions. Claude Code
reported the same account, organization, provider and subscription
type as the normal login. Its private credentials file had mode 0600
and one link. OpenCode registered one external Claude Agent connection.
I disabled usage credits for the trial. The trial selected
`claude-agent/opus#high`. Ravel chose the word in `choice.txt`.

Claude Code's private index paired five requests with five responses.
Two processes each generated an extra session title. Both extra
requests included the read question.

| Source in Claude Code | Purpose | Model and effort | Calls |
| --- | --- | --- | ---: |
| `sdk` | OpenCode title, file read and continuation with the result | `claude-opus-5-5` high | 3 |
| `generate_session_title` | Claude Code title for each of the two sessions | `claude-haiku-5-5` medium | 2 |

The driver stopped on the first model mismatch before recording a
request row. No write decision or Mini session ran. The displayed
balance and monthly spend stayed unchanged. The service showed
aggregate usage. Per-request billing remains unproved. I restored
usage credits and verified that auto-reload remained off. The temporary
home was removed, its expected Keychain item was absent and the normal
login still worked.

The earlier local test had disabled nonessential traffic. I repeated
the two decisions against the local service with that setting removed
and then restored. With it removed, each decision added two automatic
titles at medium effort. The test service used Opus for those calls,
so it reproduced the extra requests and effort change only.
With [nonessential traffic disabled](https://code.claude.com/docs/en/env-vars)
the four automatic titles disappeared. The two OpenCode titles, two
tool requests and two continuations still used Opus at high effort.

The trial now applies the setting only to the Claude Code process
launched by OpenCode. It also suppresses other background activity,
including update checks and telemetry. Anthropic does not promise
the title behaviour in that setting's description. Verify the effect
on each upgrade. Ordinary launches remain unchanged.

### Claude Agent effort in Mini

With the title control enabled on the Claude subscription, the local
sender recorded nine requests and nine responses. All used
`claude-opus-5-5`. No `generate_session_title` request appeared.
The three OpenCode titles and both decisions used high effort.
Ravel selected the word read from the file. OpenCode refused the
single write to `denied.txt`. The model received `permission.rejected`
and completed its reply. Ravel rejected that decision.

Mini echoed the prompt beginning with a dash at high effort. Between
turns OpenCode stored a `model-switched` event from Opus high to
Opus with no variant. The same Claude Code session received `SECOND`
and replied separately at medium effort. The driver reported
`effort` and stopped before the slash and delivery sessions. The
report excludes the mismatched row. The aggregate usage view showed
no change to the credit balance or monthly spend. Individual billing
remains unproved. After logout the temporary home and expected
Keychain item were absent. I verified that usage credits were back
on and auto-reload stayed off.

The [Mini prompt path](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/tui/src/mini/runtime.ts#L900-L915)
uses the current variant. A [catalog refresh](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/tui/src/mini/runtime.ts#L605-L623)
can clear it. I did not isolate which update caused the switch.
In the pinned Mini with a local service I kept `claude-agent/opus#high`
and changed only the [provider default](https://github.com/anomalyco/opencode/blob/v2.5.1/services/site/src/docs/content/models.mdx#L195).

| Claude Agent effort setting | First input | Title and first request | Second request |
| --- | --- | --- | --- |
| Unset | Dash | High | Medium |
| Low | Dash | High | Low |
| High | Dash | High | High |
| High | Slash | High | High |

Each run recorded the switch. The owner accepted the matching default
for the disposable Mini trial. The workaround preserves outgoing
effort in these local checks. It does not demonstrate retention of
`#high` or change the defaults for ordinary launches.

The subscription repeat with the matching default stopped before
Mini. The browser authorized Claude Code but the CLI could not save
the login. macOS reported the default Keychain unlocked, readable
and writable. The private configuration directory was writable.
Neither the expected Keychain item nor the
[fallback credentials file](https://code.claude.com/docs/en/authentication)
was present. The CLI reported no login for that directory. The cause
remains unknown. A sign-in entry appeared on the account after
cleanup. No model request ran and no credit setting changed. The
matching default still needs a subscription trial.

Both approved sign-in retries stopped at the same point on macOS
27.2.1 with Claude Code 2.1.322. Both left sign-in entries on the
account. Neither left the expected Keychain item or the temporary
home. The normal login still worked. The displayed balance and
monthly spend stayed fixed. A [report of a similar failure](https://github.com/anthropics/claude-code/issues/104547)
describes slow Keychain lookups. Three lookups for absent items
after the second retry each took about 9 ms. These checks cannot
establish how long a write took during sign-in.

### Claude Code login in a disposable macOS home

The earlier Keychain status came from the ordinary shell. Changing
only `HOME` to the trial home made `security default-keychain` fail.
Changing only `HOME` back in the minimal trial environment restored
the ordinary default. The user search list was empty inside the
trial. A login there failed even though Claude Code wrote its
configuration successfully. The reason for the intermittent
file fallback remains unknown.

Creating a [login Keychain](https://github.com/apple-oss-distributions/Security/blob/main/OSX/libsecurity_keychain/lib/StorageManager.cpp)
under the temporary home gave that home a private default. A test
entry survived a write and lookup in separate processes. The
ordinary default, login Keychain and search list stayed fixed during
and after the check. With the private default, a new Claude Code
sign-in reported the same account, organization, plan and provider
as the ordinary login. The expected item was visible only in the
temporary home. There was no credentials file. Logout and deletion
succeeded and the ordinary login still worked. No model ran in
either diagnostic.

On a later attempt the browser step took over ten minutes. A fresh
Keychain here had a five-minute [idle lock](https://support.apple.com/en-euro/guide/keychain-access/kyca1242/mac).
When Claude Code failed to save the sign-in, the temporary Keychain
was locked and the ordinary one was unlocked. Both had the name
`login`. macOS logged an unlock prompt without the target path.
The locked trial Keychain is the likely explanation. No model ran.
Removing it before logout prevented a further prompt. The report
showed a cleanup error because the driver expected the file to exist.

### Reusing harness sign-ins

The owner ruled out separate trial sign-ins. A named Keychain worked
in a local test, but still required a second login. The driver now
creates no Keychain. It makes no links to the ordinary home and never
runs Claude Code login or logout.

The installed Claude Code 2.1.322 reported a current Claude plan
in the ordinary shell. With the same home and configuration directory,
the trial environment reported no login. Restoring only `USER` made
the same [status check](https://code.claude.com/docs/en/cli-reference)
succeed. Restoring only `LOGNAME`, `PATH`, `TMPDIR` or `SHELL`
did not. A signed-out result in a changed environment cannot
establish that a user's login expired.

Only Claude Code needs the ordinary home on this route.
[OpenCode's external method](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/plugin/provider/claude-agent/integration.ts#L12-L27)
registers that choice in the disposable OpenCode database.
For other providers, [OpenCode](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/credential.ts)
manages the existing connection and refresh in its own database.
It can retain history there. Only the harness manages those records.
The trial keeps the separate sender trace under the private root.

With the normal home and user name, the real driver verified the
existing Claude plan, the external connection and the selected
model in the catalogue. I stopped at the operator check before
model use. The temporary workspace disappeared. The ordinary
account, default Keychain, login Keychain and search list matched
afterward. This check did not need a browser or a password.

For the other routes, the installed program's `debug paths`
reported its database, logs and repositories under the data
directory. The driver checks each path, including the database
name. The [connection list](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli/src/commands/handlers/auth/list.ts)
in the normal data directory showed no saved OpenAI or regional
Kimi Code connection in this trial environment. That says nothing
about a separate Codex or Kimi login. The [OpenAI provider](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/plugin/provider/openai.ts#L245-L268)
uses the connection in OpenCode. No model ran in this check.

### Claude Agent skill delivery on 15 December 2026

With the private Keychain and matching default effort, the subscription
trial sent twelve requests and received twelve responses. The three
titles, both initial Mini inputs, both follow-ups and five primary
delivery requests used Opus 5.5 at high effort. Each initial line
kept its first character. Each `SECOND` received a separate reply.

The first primary delivery request contained the caller's prompt.
It lacked the system marker and both startup and prompt markers.
The model read the delivery record. That read returned the system
marker only as tool data. Both resources arrived as tool results.
The sender saw five permission denials and the question rejection.
The workspace contained the successful write but the next request
lacked the write marker. I interrupted the run before answering the
revised question. The partial report cannot establish the other turns.
The displayed balance and monthly spend stayed fixed. Individual
billing is unproved.

**Why the system text went missing.** In OpenCode 2.5.1 the
[Claude Agent plugin](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/plugin/provider/claude-agent/instructions.ts#L20-L52)
copies instructions into a provider option. The
[primary request](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/plugin/provider/claude-agent/language-model/claude-agent-language-model.ts#L53-L77)
uses that copy. A local test plugin saw the option already set
before Ravel appended its system parts. Ravel now preserves the
provider's text and appends only the parts it contributed.
The pinned Mini and Claude Code sent the selection, startup context
and prompt context to a loopback service on the first request and
the correction. Neither request had those markers before the repair.

**Why the write marker arrived late.** Claude Code
[waits for the tool results](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/plugin/provider/claude-agent/claude/sessions.ts#L401-L457)
in the current turn. It defers a system change until that turn ends.
The local write test first showed the marker on the correction.
The provider [accepts additional input with the results](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/plugin/provider/claude-agent/claude/sessions.ts#L301-L306).
Ravel now sends later hook context as labelled user-role text in
the model request after the tool boundary. It leaves the tool result
and OpenCode's stored history intact. The private checkpoint holds
the tool ID and relative position so later requests preserve order.
A missing boundary stops delivery.

The local replay sent six high-effort requests including the title.
The write marker appeared once with the result, once in the correction
and once on each request of the next turn. Both turns had one prompt
event each. The sender saw one system marker per primary request.
These checks used a synthetic credential and a local responder.
They cannot establish subscription behaviour.

**Subscription check using the existing login.** The next run
used OpenCode 2.5.1 and Claude Code 2.1.322. There was no browser
sign-in or new Keychain. All 17 requests and responses matched
Opus 5.5 at high effort with the matching provider default. Both
no-skill prompts and both follow-ups passed. The trace contained
three titles and no separate Claude Code title calls.

The delivery request carried the system instructions once and
both startup and prompt markers. The record, guides and resources
arrived as tool results. Five denials reached the sender. The
successful write and the failed write shared one batch. Its next
request contained both results and one new write marker. That
marker persisted once through the corrections and the next turn.
The original question stayed hidden. The rejection reached the
sender and only the revised question appeared. The model received
Blue. Both turns produced one hold, a read between Checking and
Corrected, and a second check containing both texts.

The operator sent `Reply only Quiet.` on turn two. The model returned
`Quiet.` and the hook preserved the period. The check requires
`Quiet`. I stopped before starting a delegate. The new operator
wording explicitly requests no punctuation. The check still rejects
the recorded response. This run cannot establish delegation,
cancellation, compaction, steering or queuing. Usage credits and
auto-reload remained off. The displayed balance and monthly spend
stayed at zero. Individual billing remains unproved.

**Delivery-only run with explicit wording.** On the existing plan,
all 24 requests and responses matched Opus 5.5 high. The trace
contained one title, 19 parent requests and two requests per child.
The revised Quiet instruction produced the exact word. Each of two
General delegates read the record, both guides and both resources.
Each received only its own start marker. The first returned Cedar
and the second returned Maple. All three turns had one correction
with the expected read between Checking and Corrected.

When asked to wait silently for Cedar, Claude sent one text part
containing only U+200B, a zero-width space. The model then sent
Waiting during the second wait and Returned on notification.
Ravel preserved all three parts in order. The 13 writing log entries
matched only when the silent part counted. I stopped before the
cancellation turn because the trial expected two parts. The revised
check takes the first wait from the sender independently and compares
it with the hook and log. A missing or extra part still fails.
The original run remains incomplete. The owner confirmed both credit
controls off and zero balance and monthly spend before the run.
The owner confirmed the aggregate check afterward and explicitly
reported both switches off. The browser connection was unavailable
for an independent reading. Per-request billing remains unproved.

**Repeat through steering.** The next delivery-only run used the
same Claude Code login and trial default. All 40 requests selected
Opus 5.5 high. The sender recorded 33 parent requests, five delegate
requests, one title and one summary. All 39 responses matched.
I interrupted the third delegate in its running tab with its first
request outstanding. No answer appeared for that child. The parent
check retained Cancelling and one correction. The first two delegates
each read all five files and returned Cedar and Maple respectively.
The first wait had no text. The hook preserved Waiting and Returned.

Mini completed the idle summary. The fresh start and prompt markers
appeared in the next request's system instructions. The old trial
markers were absent. My first timing check looked only at messages,
so it missed both new markers. Claude grouped the write of
`pending.txt` and all five rereads in one response. The sender
received all six results together, with one write marker.
There was no opportunity to steer between those results.

After a response with no text the next request asked for visible
output. Claude sent Checking a second time. The steer joined the
open correction with one new prompt marker. Both the sender and the
hook showed Checking, Checking, Steered. The probe requested no
further correction. I stopped before queuing input. The run leaves
steering during reads and the next turn's reset unproved. The
[trial instructions](../scripts/opencode-trial.md#delivery-turns)
now separate the write from the reads and require a timing check.
The browser control service could not reach Dia. The owner confirmed
that both credit controls stayed off and the balance and monthly
spend remained at zero. The private report remains unproved.

### Claude Agent cancellation on 16 December 2026

OpenCode 2.5.1 ran the delivery session through Claude Code 2.1.322
with the existing subscription and the trial's high effort default.
The local sender recorded 31 requests for Opus 5.5 at high effort.
One was a title, 24 were other parent calls and each of three Explore
delegates made two. All 30 responses named the same model.

Only the revised question appeared. Blue and Quiet each led to one
correction with a read of `choice.txt`. The first two delegates each
read the record, both guides and both resources. They answered Cedar
and Maple. The sender and the parent reply hook both recorded one
U+200B character before Waiting and Returned.

I interrupted the third delegate in its running view. Mini showed
the interruption. Its first request had no response. The parent's
response containing Cancelling also called the delegate tool again
with the same session ID. It asked the child to stop reading and
reply with Stopped. The second request carried that instruction.
The child returned Stopped and the delegate reply hook received it.
The parent hook received Cancelling followed by two U+200B parts,
in the same order as the sender.

This run cannot establish what happens when an interrupted child gets
no further work. I ended Mini before compaction. The
[operator instructions](../scripts/opencode-trial.md#delivery-turns)
now assign the interruption to the operator alone. Check the parent's
tool calls independently of the number of child replies.

Usage credits and auto-reload stayed off. The displayed balance and
monthly spend were zero before and after the trial. Individual billing
remains unproved. The ordinary login still worked after cleanup.

**Repeat with the operator alone interrupting the child.** The same
connection sent 29 requests at high effort to Opus 5.5. The sender
recorded one title, 23 other parent calls and five delegate calls.
All 28 responses named Opus 5.5. The first two General delegates read
the five files independently and returned Cedar and Maple. The first
wait again had one U+200B part.

Mini showed the third General delegate running. I interrupted it
after its request reached the sender. The parent made no further
call to that delegate. Its request had no response and the hooks
reported no child reply. The parent check kept Cancelling and one
U+200B part in sender order. The writing log counted both. The block
led to Checking, a read of `choice.txt` and Corrected.

The checker expected only Cancelling. I stopped before compaction.
The trial now compares the part after Cancelling separately with
the sender, including its position and its entry in the writing log.
This run leaves steering and the queued turn open. Both credit controls
stayed off. The refreshed balance and monthly spend remained zero.
Neither trial establishes billing for an individual request.

**Repeat through manual compaction.** The same connection sent 48
requests for Opus 5.5 at high effort. The title, summary, 41 other
parent requests and five delegate requests account for the trace.
All 47 responses named Opus 5.5. Both General delegates read the five
files and returned Cedar and Maple. The third delegate received no
further work after interruption. Its only request had no response.
The sender had no text at the first wait or after Cancelling.
The parent checks preserved Waiting and Returned on one turn and
Cancelling on the next. Both corrections ran once.

The idle summary completed. The next request had only the fresh
start and prompt markers. Claude sent Compact with a file search,
wrote `pending.txt`, read the five files and sent Compact again.
The first reply check received both texts after the write. The
correction read the existing file and the five sources. I withheld
both inputs because the write had occurred before the correction.
This leaves steering and queuing unproved for Claude.

The fifth prompt had included the work intended for the correction.
Even earlier blocks named the file. The [trial](../scripts/opencode-trial.md#delivery-turns)
now gives those instructions only in the block after Compact.
This changes when the model learns about the write. The
[next trial](#claude-agent-delivery-on-17-december-2026) tested
that change.

Both credit controls stayed off. The refreshed balance and monthly
spend were zero. The ordinary login matched after cleanup. The
aggregate figures cannot establish individual charges.

### Claude Agent delivery on 17 December 2026

OpenCode 2.5.1 and Claude Code 2.1.322 completed all six
[delivery turns](../scripts/opencode-trial.md#delivery-turns)
through Ravel on macOS. The trial used the existing Claude Code
login, the [matching high default](#claude-agent-effort-in-mini)
and the [wait for the first delegate](#ordering-the-first-delegate-in-the-trial).
The private Claude Code trace showed 41 requests for Opus 5.5 at
high effort. These included one OpenCode title, one summary, 34
other parent calls and five delegate calls. All 40 responses named
Opus 5.5. The sole request without a response carried the interrupted
delegate's marker.

Only the revised dialog appeared. Claude received Blue. It batched
the successful and failed writes. The next request carried both
results and only the successful write's marker. Quiet suppressed
the writing reminder for one turn. Mini asked before each of three
General launches. Cedar and Maple each read the delivery record,
both guides and both resources. Cedar's completion reached the next
parent request. After Maple finished, the check saw Waiting and
Returned together.

I interrupted the third delegate after its first request. The
parent made no further assignment. Two parent responses after
Cancelling had no text parts. The check received only Cancelling.
The correction used a file tool and finished with Corrected.

After the idle summary the sender received fresh start and prompt
markers. Claude replied Compact without a tool. Only then did the
correction request the write to `pending.txt`. Its result reached
Claude before I steered. Claude finished the five separate reads.
The check received Checking and Steered. Mini showed one pending
message during the check. The sender recorded the queued request
6.22 seconds after the hold began. Queued got its own correction.

The driver matched 11 sender samples and 30 events across all seven
event types. The operator confirmed all 32 checks. Usage credits and
auto-reload stayed off. The refreshed balance and monthly spend
remained zero. The account showed only aggregate usage. The report
says `unproved` for individual billing and the full trial. This run
covered skill delivery only. It cannot establish that Mini retains
the effort variant without a matching default.

Both the Claude and Kimi runs on 17 December emitted stop warnings
on exit. In each case the process group was empty, the private home
and traces disappeared and the ordinary login matched. The inputs
matched before and after each run. The comparison covered the
launcher and communication plugin files outside build and Ruff
caches, plus the Ravel, OpenCode and Claude Code executables.

### Which program controls the skills

With [Claude Agent](https://opencode.ai/docs/claude-agent), Claude Code
supplies its system prompt and calls Anthropic. OpenCode owns tool use,
permissions, skills, delegates and compaction. The user's Claude Code
hooks, memory and local instructions do not automatically follow them.
OpenCode's HTTP hooks miss the model request on this route. A check of
the OpenCode request log alone could therefore miss a charge or a
missing instruction.

The [OpenCode experiment](research/harness-channels-a.md#opencode) used
a real terminal and a local substitute for the service. A rejected
question never appeared. The control showed it. Before the turn
ended, the [runner waited for the plugin](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/session/runner/llm.ts#L199-L214).
The plugin requested a correction that read a file, then declined to
request another. That limit belongs to the plugin.

A parent also became idle before its child finished. One title request
used a different model from the main request. Neither observation
identifies a charge on any
real account.

| Candidate | Where a check runs | Cost or remaining question |
| --- | --- | --- |
| OpenCode | One server plugin can check tools across model families. | The callback before the turn finishes is experimental. Exercise queued input, compaction and late child replies before relying on it. |
| Pi | [Extensions](https://docs.pi.dev/latest/extensions) can intercept tools and request a continuation before a turn settles. | The [built-in subscription list](https://docs.pi.dev/latest/subscriptions) includes Codex, Kimi and Google's pilot. Claude would need another component. One [community bridge](https://pi.dev/packages/claude-code-pi) launches Claude Code for each model call and translates text markers to tool requests. |
| T3 Code | [T3 Code](https://t3.codes/docs) drives separate installed harnesses, including [Antigravity](https://aistudio.google.com/docs/google-ai-plan-in-other-apps). | A shared interface preserves access to the native programs. Each program still needs evidence that the checks act in time. |
| Native programs | The [Claude Code](#block-trial-record) and [Codex](#codex-block-trial-record) trials exercised both blocks. | The [Antigravity](research/harness-channels-a.md#antigravity-cli) experiment lost context immediately after compaction. In the [Kimi](research/harness-channels-a.md#kimi-code-cli) experiment the first completion preceded the correction. Each program needs a separate remedy and tests. |

A useful comparison holds the selected skills and the owner's rules
constant, then varies the account. Check both interactive launches and
decisions on standard input. Observe the provider and allowance for
titles, summaries and delegates as well as the main request. For a run
limited to the subscription, test an expired login and exhausted quota
with substitutes. A switch to paid inference would defeat the purpose.

On each route exercise [all seven events](research/harness-channels-a.md#where-a-plugin-runs).
After the denial, include an allowed question. Have the correction use
a tool. Give the next human turn its own chance for a correction.

Check the
first request after compaction and the first request in a new delegate.
Require evidence of the actual context and of what the model did with it.
Keep signed-in trials separate and subject to the owner's approval.
