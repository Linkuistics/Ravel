# book-k273

## Goal

Bring the eleven-chapter brief up to date with the owner. Give the
reader a verified path from Homebrew to a first Lua session. Repair
the failures in the book checks that prevent that work from landing.

## Context

The installation and recovery cases in `launcher/docs/package-upgrade.md`
and the first-session example in chapter 3. Compare stale excerpts with
the current worker code and the retired-format refusal with the built CLI.

## Done when

- Chapter 3 distinguishes fresh install, both upgrades, verification and
  recovery. The complete Lua example runs locally with a fake agent.
- The structure brief records the owner's answer. The CLI help, worker
  walkthrough and checked refusal agree with the current launcher at
  the points under repair. The book builds and its checks pass.
- Leave the remaining chapter work live under the same book brief.

## Notes

The installation instructions use the private candidate rehearsal.
The examples check uses a build from this checkout. Neither establishes
a public release. The version line remains under release control.

The book built with 27 complete examples, 22 excerpts and 21 figure
comparisons passing. The 76 fragments were outside the example run.
Strict checks found no violations in the chapters and no long passages.
The built chapters had 813 internal anchor references and no missing
targets among those references. The chapter checks cannot establish
the accuracy of all prose or diagrams.

## Decisions (running log)

Keep the checked `ravel-parts` example as evidence for the Rhai transition
while the structure decision is open. It exercises the shared worker
protocol, a harness run, refusal and cancellation. It cannot demonstrate
Lua skill selection, because the Rhai path prepares its directories before
evaluation. Check the two paths separately.

The current structure brief still assigns Rhai to chapters 1 and 4 and
excludes script migration and account setup. The owner has been asked
whether to keep the eleven chapters and revise their outcomes for Lua,
the combined package and the tested routes. The contract is unchanged.

The owner approved the proposal with “I agree”. The proposal was to keep
the reader, the fake-agent checks and all eleven chapters in order.
Introduce Lua in chapter 1, cover installation and recovery in 3, teach
Lua, skills, migration and sign-in in 4, cover preview and warnings in
5–6, and update internals and release in 7–11. The owner supplied no
separate restatement.
