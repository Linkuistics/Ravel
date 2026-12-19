# book-k277

## Goal

Trace the Lua session, its skills and its failure paths through the
implementation in chapters 7–9.

## Context

The checked Rhai walkthrough follows the shared worker and runner.
The new Lua path selects skills differently. Read the current source,
the example scripts, `launcher/docs/book/excerpts.md` and the session,
worker and job contracts.

## Done when

- Locate both languages, the worker boundary, adapters, skill resolution
  and delivery, the runner and result channel. Make it possible to trace
  the chapter 3 route and find where to change it.
- Check the ten component obligations, the outcome and signal paths,
  the terminal guarantees and the stated limits against the code.
  Keep historical Rhai examples only where they explain the transition.
- Check source quotations, fake programs and the built chapters. Leave
  the book green and name figure corrections for art.

## Notes

The final draft slice covers contributor workflows and reconciles the
whole book before the next stage.

Checked the ten component obligations against the implementation.
Chapter 7 connects caller commands and owner configuration to the
single executable, its worker roles and the worker's lack of result
authority. Chapter 8 follows the worker reap, selection checks without
fallback and direct launch in the caller's context. It traces the first
complete result through completion.rs, runner observations and the final
decision in run.rs. Only the unchanged result goes to standard output.
Chapters 8 and 9 cover reap, group cleanup, cancellation, terminal
foreground and mode recovery, with the limits on each guarantee.
These are internal obligations. The runner has no supported external API.

The runner task passed 112 tests and skipped 17. The terminal recovery
task passed six runner cases and the CLI check of their observations.
All 27 complete examples passed, including six in these chapters.
The checker skipped 91 fragments. All 24 excerpts matched the source.
All 21 figures matched their sources. The art changes and the chapter 4
fragment for the final draft pass are in the node brief.

The strict STE and break checks passed for all eleven chapters, as did
the book build and release version check. Checked the Lua examples,
skill delivery and cancellation in the local HTML. All 1,353 local
links and asset references resolved. The check found no duplicate IDs
within a chapter. It rejected a missing file and an absent anchor.

Before and after SHA-256 lists matched for each run of the runner and
terminal checks together and of the book checks. Each list covered the
files in launcher/{docs,crates,scripts,target/tools,.cargo,.config}
and Cargo.toml, Cargo.lock, mise.toml, rust-toolchain.toml, Taskfile.yml,
README.md, CONTEXT.md, release.toml and target/debug/ravel in launcher.
The examples used fakes. This work did not recheck real agent versions
or hook effects, external links, GitHub or Pages rendering, native
x86-64 Linux or reader understanding. Chapter 8 gives an orientation
with checked excerpts. It does not reproduce the entire source.

## Decisions (running log)

Use the chapter 3 command route as the baseline. Convert the two-job
example and its failure cases to Lua so readers can trace the same
language and worker throughout Part III. Compare the applied and
available skills of chapter 4's checked OpenCode example where the
paths differ. Keep the Rhai transition at the shared worker boundary.

The source baseline is b71fa549 under launcher, with Cargo.toml,
Cargo.lock, crates/{ravel,keyed-launch}/Cargo.toml and the production
modules of both packages. Treat fakes, tests and specs as evidence.
Follow the orientation and exact quotation rules of contract.md and
excerpts.md. Recheck the changed chapters, their links and the book
tasks before retirement. The next draft leaf owns the stage handoff.

The source separates the lifetime of an adapter's job directory from
the lifetime of its delivery record. Include finish_job after the final
signal check, with the condition that preserves files if a group could
still use them. Distinguish the cancellation of skill resolution from
worker and job cancellation. Explain how the final decision selects a
signal when different sources hold different observations.
