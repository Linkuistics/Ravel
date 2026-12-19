# book-k13 — brief

## Goal

Revise the Ravel book for the delivered contract. It covers Lua configuration,
the one skill form, skill selection, delivery and the adapters. It also covers
inspection and the migration from Rhai.

## Context

- The book's document contract, `launcher/docs/book/contract.md`.
- The specs `configuration-evaluation` and `skill-discovery`, and the decision
  records that this grove reworked.
- The running log of `pack-shipping-k12`, the candidate in
  `combined-package-k269` and the rehearsal in `package-upgrade-k241`.
- The contract from `harness-contract-k221` and the launcher's real
  trial evidence for the routes retained in the root brief.
- The hooks of the skill form, with the event `question`, the blocks and the
  fields `texts` and `afterBlock`. `hook-form-adapters-k81` implemented them,
  and the spec `skill-discovery` states them.

## Done when

- The book covers the delivered contract and passes proof. For 2.1 the
  owner separated publication from the test of reader understanding.
  See the decision in `book-owner-read-k284`.
- Chapter 4 teaches a Lua configuration script. Rhai appears as the 2.x
  transition and its removal in a later major.
- Teach fresh installation and the tested move from Ravel alone or
  Ravel with Grove. Retain `grove`, `grove-llm` and `.grove/`. Explain
  how to move imports, names, mandatory files and hooks, check the
  combined installation and recover an interrupted switch. Show what
  the disabled Grove entry means. Explain the experimental skill
  included by `design:*`. Keep the release chapter on one Ravel cut.
- Show how to replace a Gemini CLI entry with a tested OpenCode route.
  Include sign-in, arguments, billing and the check before launch. Explain
  the skill behaviour on retained routes. Cover the subscription paths,
  Kimi K3 or later, and OpenRouter separately. Keep
  examples within what the trials established. Explain the
  [direct Codex limits](../../launcher/docs/skill-discovery-design-evidence.md#what-would-change-the-direct-codex-verdict)
  and how to see relevant warnings before launch. Distinguish carrying a
  hook from observing its effect.
- The examples, excerpts and figures that the book's checks cover pass.

## Decomposition

These stages share one subgoal, a book that teaches the combined 2.1
product. They need the same human structure brief, chapter anchors,
example and excerpt conventions, figure sources and reader checkpoints.
These belong here because the launch skill and release tasks have
different readers and checks. Proof `book-k283` completed the editorial
stages and checked all eleven chapters. The owner moved both reads and
the findings below to [issue 39](https://github.com/Linkuistics/Ravel/issues/39)
for a separate grove after publication. The document contract still
requires both reads. Neither read has a verdict.

The old draft still taught Rhai throughout eleven chapters. The first
acceptance run also exposed stale quotations and a changed refusal.

The installation and first Lua session can be checked independently.
Keep the other reader tasks as flat siblings here. Together they form
one draft stage. Only its final whole-book check hands the book to
copy-edit. Each later stage reads the entire book.

## Pointers

- [Structure and document contract](../../launcher/docs/book/contract.md).
  The owner approved the 2.1 revision with “I agree”. Keep all eleven
  chapters in order. Get agreement before any further structure change.
- [Upgrade and recovery rehearsal](../../launcher/docs/package-upgrade.md).
  The release owner repeats it on the final artifacts. The automatic
  cut does not pause for this separate check before the push.
- Use the specifications for [Lua](../../launcher/docs/specs/lua-configuration.md)
  and [Rhai](../../launcher/docs/specs/rhai-configuration.md) alongside
  the two shared specifications above. The Rhai examples in chapters 7–8
  exercise the shared protocol and transition. Check Lua delivery separately.
- In `launcher/`, use the pinned tools for `task docs:book:build`,
  `docs:examples`, `docs:excerpts`, `docs:figures` and the strict chapter
  checks in `docs:ste` and `docs:breaks`. Keep the release-managed version
  line in chapter 3. Check it with `bash scripts/release-book-version.sh ready`.

## Outside the book

Check these findings from the editorial stages against the released
version. Paths in this list start in `launcher/`.

- The contract keeps "Ravel supports no separate component" at about
  lines 74, 215 and 418. The book now says "Ravel supports no use of
  its runner outside the Ravel CLI". Two passages of
  the contract say "which harness, model and effort". They are under
  "Say who does what" and in the figure needs. The notice names the provider. A contract change needs
  the owner.
- The CLI help in `crates/ravel/src/cli.rs` names a `run` verb in the
  `--prompt` help at line 133. The help of `skills resolve` (line 86)
  and `inspect-config` (line 57) omits statuses 124, 5 and the
  cancellation statuses, which the book gives.
- `docs/specs/release-channels.md:303` keeps the 2.0.0 sentence about
  the 1.1.0 keg. `docs/specs/session-execution.md:130` says that
  `task check` checks the book-tool integrity, but it runs only the
  Bun check.
- Three rows of `docs/specs/configuration-evaluation.md` differ from
  the code: the stages of `config_import_failed` and
  `route_unsupported`, and the failure of `uuid_v4`.
- Draft `book-k278` reported differences between the OpenCode prompt
  argument and `docs/specs/lua-configuration.md`. Check the actual
  preview for `delivery.readRoots` and the routing notice for
  `hooks.canBlock` against `docs/specs/skill-discovery.md`.
- Copy-edit `book-k281` reported “previewing” and “upgrading” in
  `README.md` in the wider prose check.
- Proof could inspect the local book and Markdown. Verify the rendering
  on GitHub and the published version on Pages once they are available.
