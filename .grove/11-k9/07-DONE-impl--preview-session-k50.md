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

## Decisions (running log)

- **The preview shares the launch code up to the result channel.** It calls
  `choice::prepare` and `choice::choose_prepared`, as `start-session` does.
  It then reports, and it never reaches the result channel. So a refusal of
  steps 1 to 5 is the refusal of `start-session` by construction. The
  environment section calls the launch's own `skill_environment` and
  `scrubbed`, so it cannot drift from what a launch grants.
- **The preview refuses in the order of `start-session`.** A withdrawn flag
  refuses first, then the re-entry check, then `--exit-dir`. The language
  check follows, because it needs the entry. An entry that cannot be found
  falls through to `prepare`, so the settings and the inputs still refuse
  before it. The re-entry refusal now names the command that refused.
- **A command route records the markers that it holds.** `Command` gains
  `markers`, each marker once, in the order prompt, original prompt and
  preamble. The prompt section shows the value of each, once. A harness
  route shows its prepared prompt. Rhai routes hold none.
- **The result channel shows as `<result channel>`.** The launch sets
  `RAVEL_EXIT_FILE` through the channel, which the preview never allocates.
  The spec named only `<session home>`, and its section now names this
  placeholder too.
- **The warning `original_prompt_argument` checks the shown arguments.** The
  shown form holds a placeholder in each place that Ravel fills. An argument
  there that still holds the whole original prompt therefore holds a copy
  that the script wrote. An empty original prompt gives no warning.
- **Each prompt gap carries its text beside its code.** `PROMPT_GAPS` in
  `delivery.rs` replaces the bare codes. The notice takes the codes from it,
  and the preview takes the gap and its alternative.
- **The model's reason of a decision is not shown.** The Lua worker never
  sends the model's answer or reason out of `decide.rs`, by its own rule.
  The preview shows the outcome, the chosen name and the route's reason. A
  later change to the worker protocol can add the model's reason. The
  notice must still never hold it.
- **Full skill support and the hook condition do not appear yet.** An
  applied skill with a hook refuses on every route in this release, so no
  previewed delivery has a hook. Each adapter leaf adds those lines when it
  carries a handler.
- **The nonce of the caller block is new in each run.** The preview shows
  the exact bytes of its own evaluation. A launch draws its own nonce, and
  its other bytes equal the preview. The spec and the help now say so, and
  the tests compare a preview with a launch apart from the nonce.
- **The prompt section frames each place with two delimiter lines.** The
  BEGIN line names the place and its byte count, and the END line names the
  place. The newline before the END line belongs to the delimiter. So the
  section holds the exact bytes, also for a text without a final newline.
- **Verification.** `preview_session` holds 8 cases at the command-line
  seam. They cover the sections of a harness route, the markers of a command
  route and the empty selection. They also cover the warning, a decision with
  its harness run, the output of `print`, and the refusals with their
  re-entry case. Each spy stays unstarted, and the `--exit-dir` stays empty.
  `rhai_inspect` adds the refusal beside a Rhai entry, with `start-session`
  as its positive control. Four deliberate mutations each failed their named
  test. They removed the language check, the warning, the deduplication of
  the markers and the re-entry check. The final `task check` passed with
  877 tests, the isolation check and the build without Rhai.
- **No review leaf.** This slice implements an agreed section of the spec
  that passed its adversarial review in `skill-delivery-contract-k47`. The
  preview reuses the launch path and adds a report. It is easy to reverse.
