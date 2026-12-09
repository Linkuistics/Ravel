# antigravity-switch-k165

## Goal

Settle with the owner how Ravel switches its third supported harness from
Gemini CLI to Antigravity CLI. Then cut the leaves that make the switch, and
bring the root brief into line with it.

## Context

- The owner's words, on 2026-12-09, during `spine-documents-conversion-k115`:
  - "BTW: Gemini CLI has been deprecated in favour of AntiGravity CLI"
  - "This affects both what we have done in this grove, and some of the future
    tasks."
  - "We need to switch to AntiGravity CLI. You will need to install it."
  - "Remember we use mise bootstrap for our installations."
- Homebrew marks its formula `gemini-cli` as deprecated, because Google no
  longer supports it. Homebrew disables the formula on 2026-12-18, and it names
  the cask `antigravity-cli` as the replacement. The cask installs the command
  `agy`.
- `spine-documents-conversion-k115` installed `agy` 1.5.25 on the owner's
  machine. It ran `mise bootstrap packages use -g brew-cask:antigravity-cli`,
  so `~/.config/mise/config.toml` declares the cask. No account is signed in
  yet. The machine copy of Gemini CLI stays declared until this leaf decides
  its removal.
- Mise's registry lists `agy` through the aqua backend, as
  `aqua:google-antigravity/antigravity-cli`. A component can pin its own copy
  that way, as `launcher/mise.toml` pins `gemini` today.
- The work that this grove delivered for Gemini CLI:
  - The node `skill-delivery` (`.grove/11-k9/`): `gemini-cli-adapter-k27`,
    `gemini-cli-trial-task-k53` and their running logs. The probe of the
    blocks, `gemini-block-probe-k135`, added a fourth trial launch.
  - In `launcher/`: the adapter in `crates/ravel/src/` (for example
    `adapters.rs` and `skills/gemini_home.rs`), its tests, the fake harness,
    the trial scripts `scripts/gemini-cli-trial*`, and the pin in `mise.toml`.
  - The decision records and specs that name Gemini CLI, such as
    `a-supported-harness-receives-skills-through-its-own-channels`,
    `ravel-builds-the-command-line-of-a-supported-harness` and
    `docs/specs/skill-discovery.md`.
  - In `skills/`: text and tools of the writing pack and the regression screen
    that name Gemini CLI.
- The future leaves that name Gemini CLI: `gemini-cli-trial-k33`, and through
  the root brief, `book-k13` and `release-k14`.
- The root brief names Gemini CLI in "Supported harnesses", "Test seams",
  "Decomposition" (item 10) and the note "Gemini CLI".

## Done when

The running log records the owner's answer to each question below, in the
owner's words, with the evidence that the session brought.

- What can Antigravity CLI carry that the adapter needs? The question covers
  skills and each launch-time hook of an applied skill. It also covers the
  launch configuration, a run without a terminal, and the sign-in. Answer it from the vendor's official
  documentation and from `agy` itself, or commission research first.
- Does Antigravity CLI get full skill support, or prompt delivery with
  documented gaps?
- What happens to the delivered Gemini CLI adapter, its tests, its trial
  scripts and its pin? The options include removal, a period beside the new
  adapter, and prompt delivery only.
- What happens to `gemini-cli-trial-k33`: a prune, and a trial of Antigravity
  CLI in its place?
- Does the machine copy of Gemini CLI leave `~/.config/mise/config.toml`?

After the answers:

- The root brief states the switch, with the owner's confirmation.
- The tree holds the leaves that make the switch. Each names its acceptance
  step.

## Notes

- Bring a recommendation and its evidence to each question.
- The owner's direction is a switch, not a fourth harness.
- Each decision record that names Gemini CLI changes as the decision record
  format of the `recording-decisions` skill directs.
- The releases of this grove ship migration notes for installed users. A
  configuration that routes a kind to Gemini CLI needs a note.
