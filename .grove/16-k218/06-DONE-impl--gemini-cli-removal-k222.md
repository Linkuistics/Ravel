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
removal. The shared pack checks follow the OpenCode adapter.

## Decisions (running log)

Use the settings reader's existing validation of every harness entry. Give
the removed adapter its own remedy there. Keep executable names and service
labels opaque, and check both an unused entry and a selected one at the CLI.

Only the removed adapter could reject a checked route while building
arguments. Make both builders return arguments directly. Retain the
missing-adapter refusal for a deciding model, and test directory argument
boundaries on both remaining adapters.

Keep the comparison's private recorder for the old executable name.
Check where that command resolves in both languages. Keep the regression
screen's detection of other agents, the ban on native manifests and the
credential filters. The pack follow-up owns the new harness mapping and
figures. Leave historical reports and the frozen regression tasks intact.

The last consumer of the project pin is gone. The owner's switch decision
covers the remaining mise installation. No tracked mise source requested it
after the edit. The dry run listed only 0.71.1 and its cache. Remove that
version only, leaving the Antigravity installation and shared data in place.

## Verification

The new CLI test first saw exit 0 on inspection with the removed adapter.
The corrected reader rejects selected and unused entries. A separate run
in a private home with invalid Lua gave the same human-readable refusal
on inspection, preview and launch. Each exited 2, named the settings file,
`harnesses.legacy.adapter` and the removed value, and gave both remedies.
No command wrote a result. The generic command test still executed a
recorder named `gemini`. Those executable checks exercise the failure
directly, so this removal needs no separate review of the same contract.

The comparison reports the program path followed by its lookup method.
The first isolation assertion expected the path alone. I checked the
synthetic records for both languages, then checked the path portion on
each workspace shape that launches the old command. The empty store
still refuses. The test summary separates both matching pairs from the
negative controls.

I scanned tracked names and contents in the launcher, skill packs and
root files, including dotfiles. The same scan found the old adapter and
trial script from the parent revision, a hidden control file, Claude in
the current sources and Gemini in earlier research. The remaining uses
fall into these groups.

- The launcher diagnostic, migration guidance and tests, the private
  command recorder, the API key filters and the pack manifest ban.
- The frozen extra-agent check and its documentation. A script can still
  start another program even without an adapter.
- Model names and evidence in the specifications, research, dated
  findings and design catalogue. The communication pack's old mapping
  and log figures, their exports and catalogue remain for
  `five-harness-packs-k226`. No screened skill instructions changed.

After the targeted uninstall the launcher environment resolved
Antigravity 1.5.30 and no Gemini executable. I updated the AI Dev
Tooling note. The read-only machine check exited 1. Declared setup,
global tools and skill formulae passed. The CCC backup check timed out.
Tracked configuration had unsaved edits and the Claude settings differed
from the skill switch receipt. I left those settings and backups alone.

The final root `NEXTEST_TEST_THREADS=4 mise exec -- task check` passed
with Gemini CLI uninstalled. The launcher ran 509 tests without Rhai
and 913 with it, with 30 and 49 skipped respectively. The comparison
passed both pairs and caught the negative controls. The Looper ran
1,361 tests with 27 skipped. The pack check covered 55 skills in seven
packs, including the command refusal and remedy. The regression checks
and both grammar components passed. No real account trial ran.

SHA-256 matched before and after for the tracked product files, including
manifests, scripts, fixtures, dotfiles and documentation. The digest
excluded the Grove task tree and reserved trial evidence. A second
machine check returned the same warnings and backup timeout.
