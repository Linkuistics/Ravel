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

- The book teaches the delivered contract to the reader that its contract
  declares.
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
different readers and checks. Completion requires the whole book to
satisfy the contract through draft, copy-edit, art and proof, with the
book checks green.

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

## Handed forward

- Art — In `launcher/docs/book/src/figures/`, `successful-session.typ`
  still labels the worker as Rhai for the Lua example in chapter 3.
  Check the other worker labels against their examples, especially the
  routing notice, authority and code path figures. Check the source and
  installation diagrams against the new package. A match between SVG
  and source alone cannot establish that the labels are current.
- Art — Copy-edit `book-k279` made the chapters say “Ravel CLI” in
  place of a bare “CLI”. It also reserved “launch” for the managed
  process. In `host-bridge.typ`, the participants are “CLI reader
  thread” and “CLI runtime thread”. In `session-code-path.typ`, the
  key says “Second CLI exit/reap omitted”, but the chapter 8 text says
  “a second ravel process, ravel end-session”. In
  `evaluation-harness.typ`, the label of a harness run is “Launch in a new
  POSIX session”. Make the other figure text use the same words.
- Art — In `source-components.typ`, the key says “Skill preparation
  precedes the worker”. That is the Rhai order, but chapter 7 follows
  the Lua path, where skill preparation comes after the worker. The key
  also says “The CLI and Rhai worker are separate processes” beside a
  Lua example.
- Art — In `release-delivery.typ`, “Retain local tap work” differs
  from the chapter 11 words “Keep the local tap work”. “Write the
  receipt again” calls the evidence file a receipt, but chapter 11
  uses “receipt” for the promotion records.
- Art — For chapters 1 and 2, change the worker in `routing-notice.typ`,
  `inherited-result-path.typ` and `process-authority.typ`. The review
  now uses a Lua command route with a joined prompt argument. In
  chapter 4, reconcile `evaluation-harness.typ` with the Lua menu.
  The fake adviser answers on standard output. The final fake sends
  `short` or `full`. The old figure describes the Rhai prime test.
  The later `skill-review` example in chapter 4 uses the same fake
  OpenCode program twice. Show where the recovery rule, database
  guide and hook go. Only Mini gets the private plugin. The earlier
  decision reads the task and menu without skills.
- Art — In chapters 5 and 6, update the Rhai label in
  `selection-cancellation.typ` for the Lua call with the fake
  `cancel-selection` program. In `source-components.typ` show both
  workers as alternatives and the different times of skill capture.
  In `installed-files.typ`, include both engines, both sets of examples,
  the Grove commands and policy, bundled skill sources, links and notices.
  Take them from the installed layout in chapter 6. The shared result-path and
  routing figures need the same changes noted above for chapters 1 and 2.
- Art — In chapters 7–9, show the Lua worker in `session-authority.typ`,
  `host-bridge.typ`, `session-code-path.typ` and `selection-deadline.typ`.
  In `config.lua`, `demo` calls `ravel.run_harness`. After worker reap,
  show the skill check before program lookup. This example has no
  skills. The final program gets `short` and the prompt. In
  `outcome-precedence.typ`, place job directory cleanup after the signal
  check. Show the separate report of an original failure only when
  cancellation overrides it. Skill cancellation keeps its own refusal.
- Art — In `settled-exit-status.typ`, add the skill refusal and the
  separate skill deadline to 3 and 124. Keep cancellation and operational
  failure distinct. In `release-delivery.typ`, show the combined archives
  and one tap commit for both `ravel.rb` and the disabled `grove.rb`.
  Also show the separate manual upgrade check after smoke and before
  push for 2.1.0. Keep the three assets, tag, Pages checks and recovery
  order in chapter 11. The 2.0.0 promotion is already complete.
- Proof — Derive the five inventories again and check direct entries,
  links and figure explanations after art. Use the chapter 3 version
  check. Distinguish the private package from the release. Check the
  rendered book in each available environment. Retain the two owner
  checkpoints under part 4 of the contract outside the editorial chain.
  Record what the stand-in reader actually did separately from tests
  and earlier reads. A local build cannot check a future Pages release.
  Chapter 11 names the local rehearsal record, `launcher/docs/package-upgrade.md`.
  Its GitHub main URL returned 404 during draft. Check the remote path
  after publication before you rely on it.
- Proof — Copy-edit `book-k279` reworded these facts and could not
  check them against the source or the records:
  - Chapter 5, about line 367: “The setup copies the example's
    settings here and disables skill delivery.” The copy disables
    nothing. The settings exclude the installed sources.
  - Chapter 11, about line 791: the installation script refuses any
    entry at the retired `grove-core` and `writing` paths, not only a
    broken link.
  - Chapter 4, about line 2163: the OpenCode hook trials now name
    ChatGPT, Claude Agent and Kimi Code. Check them against the trial
    records.
  - Chapter 8, about line 1250: “Each path above ends in the same two
    functions.” `run.rs` has one production call to each of
    `Handlers::finalise` and `settle`.
  - Chapter 6, about line 2476: one stage cell is the single code span
    `load, context or selection`. The other rows use separate spans.
