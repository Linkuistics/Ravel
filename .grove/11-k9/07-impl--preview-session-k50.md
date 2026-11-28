# preview-session-k50

## Goal

Add `ravel preview-session`, the evaluated preview of a Lua launch. It shows
the route, the selected skills, the delivery mode, the limitations and the
exact prompt, and it launches nothing. `skill-selection-k24` built the Lua
launch order and the prompt delivery that the preview reports.

## Context

- The spec `launcher/docs/specs/skill-discovery.md`, section "`ravel
  preview-session`". It lists five sections, in order, and the JSON members.
- The same spec, sections "The routing notice and the logs" and "Gaps of each
  harness".
- `skill-selection-k24` wrote the Lua launch order in `choice.rs` and the
  delivery in `crates/ravel/src/skills/delivery.rs`. Its running log states
  what a launch does now, and the interim delivery of a harness route.

## Done when

- `preview-session` accepts exactly the options of `start-session`, and
  `--json`. It runs every step of the order of a Lua launch up to the result
  channel. It allocates no result channel, creates no session home and
  launches nothing.
- The text output holds the sections Evaluation, Command line, Delivery,
  Limitations and Prompt. The prompt section holds the exact bytes of each
  place of the prompt, with the unmodified caller task.
- A route that copies `request.originalPrompt` into an argument gives a
  warning.
- Where `start-session` would refuse, the preview gives the same code,
  document and exit status. Inside a harness run it refuses as
  `config_reentry_refused`.
- Beside a `config.rhai` entry it refuses as `command_language_unsupported`,
  exit 2, and the remedy names `skills resolve`.
- Tests at the command-line seam show each section, the refusals, the warning
  and the absence of a result channel. A spy harness sees no managed launch.

## Notes

- The preview is the one output with a prompt body. The routing notice and
  the other logs stay free of it.
- The remedy of `skills resolve` beside a `config.lua` entry names only
  `inspect-config` until this command exists. Add `preview-session` to it,
  as the spec section "`RAVEL_SKILL_DELIVERY`" states.
- The adapters do not exist yet, so the preview shows the delivery that
  `skill-selection-k24` built. Each adapter leaf adds its own channels and
  limitations to the preview.
