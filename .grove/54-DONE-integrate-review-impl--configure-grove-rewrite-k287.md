# configure-grove-rewrite-k287

**Integrates:** configure-grove-rewrite-k286

## Goal

Triage the findings of the review configure-grove-rewrite-k286 on the
Ravel 2.1 launch guide, and apply the real ones before release-k14.

## Context

Read the findings in the commit of configure-grove-rewrite-k286. The
artifact is the change of configure-grove-rewrite-k180. Its acceptance
criteria are in that task file. Grade each finding against the artifact
and the launcher specs, not against the review's wording.

## Done when

- Each finding has a recorded class: an unclear contract, a real issue, a
  visible trade-off or noise.
- The real issues that meet the acceptance and risk threshold have
  repairs, with verification.
- The record of intended semantics of `configuring-grove-session-launches`
  matches the skill.
- The folder's checks and the root `check` pass.

## Notes

- Some text in the skill is the owner's approved wording. Bring a change
  of that text to the owner, as the root brief's note "Asking the owner"
  directs.
- Use disposable homes and offline stand-ins for probes. Leave live
  settings and subscriptions alone.
- If a repair changes a screened skill's instructions, follow the root
  brief's note "Later edits to skills".

## Decisions (running log)

**F2 is a real issue.** Question 15 approved the current passage. The Lua
contract gives `ravel.decide` a separate way to request a harness run,
under the same budget. A preview can therefore run tools even with no
`run_harness` call in the script. I asked the owner to approve a replacement
that separates the script's access from the harness's permissions.

**The owner approved the replacement for F2.** The reply was “approved”.
No restatement came. The accepted wording follows.

> Selection runs trusted code. The script can read files but cannot write
> them directly. Lua can request a harness run through `ravel.run_harness`
> or `ravel.decide`. Rhai uses `ravel::run_harness`. The setting
> `budgets.harnessRuns` limits these runs and defaults to 0. Even during a
> Lua preview, a harness can spend usage and use its permissions to write
> files or run commands.

**F1 is a real issue.** The example supplies the four common namespaces.
A route that replaces its lists can lose the engineering skills even for
design work. The launcher constructs the bare-name map without reading
Grove's instructions. Keep those dependencies explicit in the guide and
check them in the actual delivery record. Include the communication skills
for document contracts and figures.

**F3 and F5 are real issues.** The language determines which settings Ravel
accepts even with an explicit script. Treat the script and settings as a
pair through rehearsal, switch and rollback. Give the installed reader
the names from `skill-renames-k178` and the destination of the earlier
decision-record merge, with the source and root of each file.

**F4 is a real gap in the account check.** The OpenCode trial checks the
method of the saved connection. The launcher's environment warnings alone
cannot identify it. Give the reader that check before any use, including
a decision during preview. No charge follows from that evidence alone.

**F6 is an unclear contract with a real removal risk.** The launcher
scan covers its own files. Each upgrade scenario calls `check_rhai`.
The fresh installation and root checks share a product test that starts
both Rhai examples and damages a third file to test verification. Record
those boundaries and the scenario branch in the removal instructions.
Keep all the release checks for 2.1. The later major owns removal.

**F7 is a visible trade-off.** The current relative links are inline file
links. The check resolves them in both copies and inspects declared hooks.
It cannot check headings, reference links, prose paths, the requested
model and effort or a running hook. The hook guard can find an absolute
Python even with a private PATH, but a preview still runs no selected
session. Defer broader link parsing and runtime tests to future work.

**F8 is a visible trade-off.** Clarify where to read the Rhai function
and how to check Python beside the relevant migration and dependency
steps. Leave the full language translation table in the Lua spec. A
complete port of custom logic goes beyond migrating the installed examples.

The launch guide is outside the frozen screen in the report of
2026-12-06. No screened skill changes here.

## Verification before the wording decision

The folder check passed 213 controls. The first root check failed in
`a_timeout_without_a_fallback_refuses_and_the_process_group_of_the_run_is_gone`.
The deciding stand-in had left no start marker at the one-second deadline.
Three isolated runs passed. The cause remains unconfirmed. With
`NEXTEST_TEST_THREADS=3`, the complete `mise exec -- task check` passed.
Of the 734 launcher results common to both runs, only that outcome
changed. The rerun passed 550 tests without Rhai and 954 with it
(30 and 49 skipped). All 17 Looper checks passed. Ruff and Pyright
passed on the product check. The revision, hashes of tracked regular
files and tracked symlink targets matched across both runs at
`2485597589995c231a48e28f5faf4296e64e789e`.

I staged the sources from that revision with the macOS arm64 2.1.0
executable from the producer's archive. The product verifier checked
2,400 entries before and after. SHA-256 matched for the executable,
archive and three scratch probes. No live settings or service took part.

- A design preview succeeded even without engineering. Adding it gave
  the Taskfile skill its bare name. Narrowing engineering to the two
  previously checked skills passed the old check. The new check named
  the three missing skills.
- With only `ravel.decide` in the script, static inspection left no marker.
  Preview ran no harness at the default budget. At one run the deciding
  stand-in wrote a marker in the working directory. The selected program
  never started.
- The three incompatible settings cases gave `settings_invalid` and exit 2.
  The Rhai to Lua switch and rollback worked with paired settings.
  The stand-ins returned the expected results despite signal 9 permission
  warnings during cleanup. None of their process groups remained.
- The OpenCode trial substitutes covered key and ambiguous credentials.
  The account check follows the trial's connection list. Billing remains
  unproved. Lua inspection and Rhai mandatory resolution confirmed every
  destination in the name table against the approved names. The captured
  policy guide matched the installed file.

## Verification of the approved wording

The guide, semantics record and installed guide match the approved text.
The captured guide matched the installed copy byte for byte. I repeated
the offline probes on the staged revision. The two budget settings, the
paired switch and rollback, all 18 destinations and the missing dependency
control gave the same outcomes. The archive, executable and probe hashes
matched before and after, and both payload checks verified 2,400 entries.
Neither process group named in the cleanup warnings remained.

The folder check and `NEXTEST_TEST_THREADS=3 mise exec -- task check`
passed on `492a69b3a61d4eae77baa608a6a263c392d476c0`. The tracked file
hashes, symlink targets and revision matched before and after. The 213
folder controls and the individual results of the 550, 954 and 1,361
test runs matched the preceding successful run.
