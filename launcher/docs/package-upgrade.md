# Moving from separate Grove to Ravel 2.1.0

Ravel 2.1.0 supplies all three commands. An upgrade while Grove owns
`bin/grove` can leave **no shared `ravel` command**, even when Homebrew
has installed 2.1.0. If that happened, go to [Recovery](#recovery).
Do not follow a suggestion to overwrite links.

These instructions cover the unversioned formula after the
[combined tap change](specs/release-channels.md#combined-release-at-210).
Leave `ravel@2` at 2.0.0. The separate `grove` formula is disabled.
The checks below used a private candidate.

## Before changing links

Pause automatic upgrades and new launches. Let existing drivers and
sessions finish through their original commands. Wait for the supervisor
to reap each process. In particular, do not switch the package from
inside a session that needs it to finish. Use an independent terminal
for the handover. Save the settings, scripts, imported files, plugin
registrations, package list and link targets. Keep the old installation,
snapshots and caches until verification.

```sh
export HOMEBREW_NO_INSTALL_CLEANUP=1
prefix="$(brew --prefix)"
brew list --versions
brew list --installed-on-request
ls -l "$prefix/bin/"{ravel,grove,grove-llm} "$prefix/opt/"{ravel,grove}
ls -la "$prefix/share/ravel/skills"
```

Some paths will be absent on a first install. Check who owns each
existing path. Stop if a different package owns a required name.
[Cleanup suppression](https://docs.brew.sh/Manpage#environment) applies
to commands in this environment. Keep other package jobs paused.

- For a fresh install, run `brew install linkuistics/taps/ravel`.
- For Ravel 2.0.0 alone, run `brew upgrade ravel`.
- With separate Grove, follow the steps below first.

## With separate Grove

1. Retain unversioned Ravel in the managed package list and remove the
   Grove request. Include any Brewfile or mise package declaration.
   If Ravel came only as a dependency, run
   [`brew tab --installed-on-request ravel`](https://docs.brew.sh/Manpage)
   and check the requested list again. Keep Grove installed for recovery.
2. Remove only the old writing registrations you made, while their
   files still exist. For each harness, uninstall the plugin before
   removing its marketplace. Check any other scopes you configured.
   Leave unrelated registrations alone.

   ```sh
   claude plugin uninstall technical-communication-hooks@writing-hooks
   codex plugin remove technical-communication@writing-hooks
   claude plugin marketplace remove writing-hooks
   codex plugin marketplace remove writing-hooks
   ```

   If you linked the Pi extension, inspect
   `~/.pi/agent/extensions/technical-communication.ts`. Remove that link
   only if it points to your old writing pack. There is no replacement
   extension. Preserve the writing logs and off switch.
3. Run `brew unlink grove`. Check that the two Grove commands and its
   six skill links are free. Then run `brew upgrade ravel`. Stop on
   any error. Do not launch work while the source set is incomplete.

## Move the configuration

Use one default script in `~/.config/ravel`. With both `config.rhai`
and `config.lua` present, `inspect-config` reports `config_conflict`.
Preview and launch can report `settings_invalid` first if you already
have Lua settings. Move the unused script and its helpers to the backup.
Keep the matching `settings.json` with each script for rollback.
The installer leaves these edits to you.

- **Rhai.** Keep schema 4 in the script and version 1 in the `skills`
  object of `settings.json`. Omit `sources` to use installed sources.
  An explicit array replaces them all and an empty array disables them.
  Update both IDs and absolute paths. A mandatory file under `writing`
  now uses source `communication` and path
  `craft/writing-in-controlled-english/SKILL.md`. Directory delivery
  alone activates no hooks.
- **Imports.** Use the absolute path under
  `$(brew --prefix ravel)/libexec/ravel-policy`. Keep relative imports
  together. The provenance wrapper and review examples are gone.
  A reference to `examples/grove-review` there gives
  `config_import_failed`. Use `examples/grove-static` and route reviews
  by kind. Replace the example's placeholder wrappers and models.
- **Lua.** Use version 2 in `skills`. Sources add to installed defaults.
  Set `defaults` to `false` to select only your configured and owner
  sources. Change `grove-core` to `looper` and `writing` to
  `communication` in selections and bare-name lists. Include `process`
  for skills such as `process:recording-decisions`. Use
  `looper:configuring-grove-session-launches` for the old `configure-grove`.
  `design:*` includes the experimental `design:decomposition-design`.
  Its evaluation is incomplete.
- **Hooks.** Apply `communication:writing-in-controlled-english` on a
  supported harness route. Applying it on a plain command such as Pi
  gives `skill_hook_unsupported`. Choose a supported adapter for the
  hooks. If you only need the text, make the skill available instead.
  Remove a repeated reference in one field on `config_invalid`.
  For `skill_not_found`, inspect the installed names and correct the
  reference or restore the required source.

## Verify before removing Grove

```sh
brew test linkuistics/taps/ravel
keg="$(realpath "$(brew --prefix ravel)")"
cat "$keg/share/ravel/notices/REVISION"
for command in ravel grove grove-llm; do
  realpath "$prefix/bin/$command"
  "$prefix/bin/$command" --version
done
shared="$prefix/share/ravel/skills"
ls -la "$shared"
for source in communication design engineering looper process requirements research; do
  realpath "$shared/$source"
done
```

Compare the revision with the release. Each command must resolve to
`$keg/bin`. Both standalone and bundled Grove commands report 22.15.0.
Each product link must lead to `$keg/libexec/skill-sources/ID`. Check
for any `grove-core` or `writing` entry, even a broken link. Confirm that
separately installed sources still lead to their original owners.

Under Rhai run `ravel skills resolve --json` and try the imported route.
Under Lua run `ravel inspect-config --json` and
`ravel preview-session --kind impl --prompt probe --json` with a static
test route. Check the delivery, limitations and handlers. Use a disposable
workstream and stand-in wrappers to check that the driver can start a
session and resolve its task. The [rehearsal](#repeat-the-rehearsal)
does this without model calls.

Only after these checks succeed, and all old readers have finished,
run `brew uninstall grove` if the separate formula is installed. Repeat
the checks. Keep both source checkouts separate from package removal.

## Recovery

Keep launches paused. Run the [inventory and cleanup
precautions](#before-changing-links) first. Check the saved settings
and preserve any surviving older versions.

| Observed state | Tested action |
| --- | --- |
| Grove unlinked, Ravel still at 2.0.0 | Run `brew link grove` to restore the old sources and commands. Verify the old route. Unlink Grove again to retry. |
| 2.1.0 installed, `bin/ravel` missing, Grove still linked | Finish the preparation above, including registrations and requested status. Run `brew unlink grove`, then `brew link ravel`. Migrate and verify. An upgrade retry alone may see the current version. |
| A third party owns a required path | Keep its link intact. Resolve the conflict with its owner before retrying `brew link ravel`. The test unlinked only the disposable conflicting formula. |
| 2.1.0 linked, verification interrupted, both old versions retained | Run `brew unlink ravel`, then `brew link grove`. Restore the saved configuration. For the old route put `$(brew --cellar)/ravel/2.0.0/bin` first on a temporary PATH. To resume, restore PATH, unlink Grove and link Ravel. |

The last procedure restores the old route for that shell.
`opt/ravel` still names 2.1.0. Check absolute paths separately. If you need
the old native hooks again, restore their saved registrations against
the old Grove keg before resuming work. Remove them again before retry.
If 2.0.0 is gone, recover forward with the installed 2.1.0 keg. No step
requires installing the disabled Grove formula again.

## Repeat the rehearsal

Run from the product root on Apple silicon. Supply the absolute archive
directory from [the candidate build](../../looper/docs/RELEASING.md#prerequisites).
Retain its private repository, all three archives, checksums and both
rendered formulae. For the final tag use the matching rendered
`launcher/target/dist` in the clean tagged checkout.

```sh
mise exec -C launcher -- task release:upgrade ARCHIVES="$ARCHIVES"
```

Save these read-only inputs before the live upgrade. Set the two
environment variables to absolute paths if the originals are gone.

- `OLD_RAVEL_FORMULA` defaults to
  `$(brew --cellar)/ravel/2.0.0/.brew/ravel.rb`. The repository supplies
  the [old Grove formula](../../looper/testing/grove-22.15.0/grove.rb).
  The rehearsal checks both file digests before using them.
- `OLD_DOWNLOADS` defaults to `$(brew --cache)/downloads`. Preserve the
  complete cache names, including the URL hash and `--`, for
  `ravel-v2.0.0-aarch64-apple-darwin.tar.xz` and
  `grove-v22.15.0-aarch64-apple-darwin.tar.xz`.
  Homebrew checks their bytes against the old formulae.

The [installer](../scripts/release-fresh.sh) copies Homebrew into a new
prefix for each case. It uses a disposable tap, cache, home and temporary
directory. The upgrade cases use an empty core tap. Homebrew can download
Ruby dependencies for its tests. The [upgrade checks](../scripts/release-upgrade.py)
use a disposable Brewfile, stand-in commands and a workstream with one
live task. The wrapper resolves that task and deliberately stops the
driver without retiring it. No model or owner settings are needed.

## Candidate observations

On 19 December 2026 the rehearsal used macOS 27.2.1 arm64, Homebrew
`7.0.21-36-g9e3fd98` and private revision
`38d26d325aee302b7f535bfab6c35607cac4a977`. The macOS archive SHA-256 was
`58eb074fa272f8860b8706fc0fb38d6e4246d84d292bdd78550086c759c0612a`.
The rehearsal on 2 January 2027 used macOS 27.3 arm64 and Homebrew
`7.0.25-55-g191449d`. It reproduced the cases below with the updated
launch guide. Both runs used private builds. Repeat on the tagged archives
before publication.

| Starting state | Observation |
| --- | --- |
| Empty prefix | The disabled Grove formula named Ravel and the migration link. Ravel discovered 55 skills. The static example imported its sibling and selected the stand-in. |
| Ravel 2.0.0 requested alone | The upgrade installed both Grove commands and all seven sources. |
| Grove 22.15.0 with Ravel only as a dependency | Marking Ravel requested survived upgrade and Grove removal. Relinking Grove worked both before upgrade and after unlinking the new keg. The retained 2.0.0 launcher used the original policy. |
| Grove linked during `brew upgrade`, cleanup suppressed | The command failed at `bin/grove`. The shared `ravel` disappeared. A waiting session still returned its exact result through its original executable. Marking Ravel requested, unlinking Grove and linking Ravel recovered the installation. |
| Both requested, `brew upgrade ravel` with default cleanup | The same link error left 2.1.0 installed and removed 2.0.0. Releasing Grove's links and linking Ravel worked. |
| Another formula owned `process` | The link step failed and the other formula retained its source. Unlinking that fixture and linking Ravel succeeded. |

The upgrade checks compared the original configuration bytes before
migration and the migrated files across Grove removal. An unrelated
fixture package retained its source and content. The installed programs,
aliases, payload and revision matched the candidate. The exact shared
directory check includes broken symlinks. The interruption tests stop
between package commands. They do not simulate a crash inside Homebrew.

The [registration test](../scripts/upgrade-hooks.py) used Claude Code
2.1.322 and Codex 0.172.0 to install and remove local plugins in a
disposable home. Codex removed its plugin cache. Claude retained a
cache marked as orphaned. Neither registration remained. The old Pi
extension link was removed before its target disappeared.

The stand-ins invoked the generated startup commands and checked for
one new instruction per harness before and after Grove removal.
Preview marked both question and reply as blocking. These checks do
not establish model behaviour or hook timing. See the separate
[Claude Code results](skill-discovery-design-evidence.md#direct-claude-code-verdict),
[Codex limits](skill-discovery-design-evidence.md#direct-codex-verdict)
and [OpenCode trials](skill-discovery-design-evidence.md#subscription-results-through-17-december-2026).
The rehearsal covers no Linux Homebrew installation.

All six Homebrew formula tests passed. Each installation verified its
payload against the matching revision. The January package added the
launch guide's `config.lua` and `settings.json` examples. The fresh install
check ran the guide from the installation and from a captured source.
Homebrew warned about the custom prefix and source installation.
Some fixture sessions logged permission
errors while signalling a process group during cleanup. A process listing
after the run found none of the reported groups. All six temporary
prefixes were gone. That check cannot establish the cause of the warnings.
