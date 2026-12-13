# gemini-cli-removal-k222

## Goal

Remove Gemini CLI support and its dedicated machinery. Give a user with
an obsolete entry a clear route to recovery.

## Context

Use the migration rules in `harness-contract-k221`. Check the registration
and validation of harness entries, the command builder, the session home,
the trial tasks, the Lua and Rhai comparisons, and the pack checks. The
running log of `antigravity-switch-k165` explains the distinction between
a program and a service.

## Done when

- Remove the adapter, extension and private home, dedicated tests, fake
  harness, trial scripts and helpers, checks, task registrations and
  launcher pin. Remove obsolete active examples. Do not change historical
  trial reports. Test startup with the removed adapter, including an
  unused entry. Identify the setting and remedy without launching or
  silently redirecting the request.
- Keep useful shared assertions. Move the writing rules refusal and
  remedy tests to the generic command route. Preserve the isolation of
  the Rhai comparison even if an old script calls the obsolete program.
  Do not make arbitrary command names into reserved words.
- Check the active launcher and pack surfaces, including scripts, examples
  and dotfiles. Account for remaining references such as a migration
  diagnostic, a negative fixture or a vendor credential name. The root
  `check` passes without Gemini CLI installed.

## Notes

Preserve the user's data. Removing the CLI does not prohibit a Gemini
model through another harness. Preserve protection against leaked API
keys. Keep the changes to the packs here to those needed for a working
removal. The pack checks across all five follow the three new adapters.
