# lua-isolation-k40

## Goal

Make the Rhai module removable in the shared Rust source, as the shared spec's
*The configuration languages* states. Put the module behind the build feature
`rhai`.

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
  dependency. The binary builds without the feature.
- Under `src/`, the registry is the one production source file outside the
  Rhai module that names Rhai. The embedded unit tests are outside this
  criterion.
- The Rhai tests pass unchanged with the feature on.
- The Lua routing notice says schema version 3.
- A failed worker report names the worker of the evaluation's language.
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

## Decisions (running log)

- **This leaf splits flat into three siblings.** The original leaf held the
  source isolation, the packaging and the isolation check across about 45
  files, too much for one focused session. This leaf keeps the isolation of
  the shared Rust source. `lua-packaging-k41` takes the notices, the Linux
  link, the Lua examples and the release manifest. `rhai-isolation-check-k42`
  takes the Taskfile check, the mixed tests, the scripts and the build
  settings. They are siblings, not a node, because they share this node's
  purpose and context.
- **The unit tests embedded under `src/` go to `rhai-isolation-check-k42`.**
  `worker_admission_tests.rs`, `partial_acquisition_tests.rs`,
  `worker/native_tests.rs`, `native_entry_tests.rs` and the test modules of
  `run.rs`, `settings.rs` and `config_worker` drive the shared supervision
  through the real Rhai worker. A move to the Lua worker changes their
  timing fixtures, such as `sleep(600)`, so it belongs with the migration of
  the mixed integration tests.
- **The registry declares the Rhai module.** `languages.rs` holds
  `#[cfg(feature = "rhai")] #[path = "rhai_worker/mod.rs"] pub mod
  rhai_worker`, so `main.rs` names no language. Each evaluated format holds
  an `Engine` record: the `arg0` of its role, the role, its evaluation
  function and the shape that the `config_missing` remedy names. `main.rs`
  finds the role through `languages::role`, `choice.rs` calls
  `entry.engine.choose`, and `authority.rs` reads `entry_shape`. A later
  removal deletes `src/rhai_worker/` and edits the one registry file.
- **The Rhai evaluation path moved into `rhai_worker/choose.rs`.** The
  Rhai refusals, the loader judge and the engine limits moved with it. The
  Rhai result judge moved from `config.rs` to `rhai_worker/judge.rs`.
  `choice.rs` keeps `caller_request` and `shared_refusal`, which handles the
  codes that a worker of any language reports. The Rhai codes and the
  shared codes are disjoint, so each refusal keeps its words.
- **Two shared items carry `#[allow(dead_code)]`.** `ScriptFailure::at` and
  `Stage::Validation` serve only Rhai today. A `cfg_attr` on the feature
  would name Rhai in shared code, so the attribute is unconditional, with
  its reason in a comment.
- **The help text and the excluded grant name no language.** The help of
  `start-session` and `end-session` and of `--config` now says "the owner's
  configuration script". The example passes `./config.lua`. The refusal
  `excluded_grant` comes before Ravel knows the entry's language, so it
  names "the configuration worker". No test pinned those strings. The book
  quotes the old help in `06-reference.md`, which the book leaf revises.
- **The supervision names the worker of its language.** `worker::Launch`
  carries `worker`, from the `Language` of the front, and `receive_for`
  takes it too. A Lua worker that dies now reports "the Lua worker ended
  without a result".
- **A Lua notice is version 3.** `Choice::notice` holds the members that
  version 3 adds: `config.language`, the form of the route with the harness
  entry and adapter of a harness route, and `decision`. The Rhai path leaves
  it `None`, so its notice keeps version 2 exactly. Two tests of
  `lua_routing` assert the new members.
- **The book's excerpt check already failed before this leaf.** Its eight
  failures in chapter 8 quote `rhai_worker/serve.rs` and other code that
  `lua-routing-k20` moved. `task check` does not run it, and the book leaf
  owns chapter 8.
- **The spec names the members of the route's form.** *Diagnostics, notices
  and results* gave the facts of version 3 but no member names. It now says
  `selection.form` is `harness` or `command`, and a harness route adds
  `selection.harness` and `selection.adapter`.
- **No adversarial review is cut for this leaf.** The refactor moves code
  without a change of behaviour, and it is easy to reverse.
  `rhai-isolation-check-k42` checks the isolation mechanically, with a
  positive control.
