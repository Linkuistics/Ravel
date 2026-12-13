# opencode-context-k236

## Goal

Deliver a selection without applied hooks to OpenCode Mini through a
private server plugin. Keep refusing an applied handler until supported.

## Context

Use opencode-launch-k233 and the pinned callback evidence of
harness-channels-k220. Follow the skill discovery and configuration
evaluation specifications and the decisions of harness-contract-k232.

## Done when

- Exercise selection, inspection, preview and launch on both non-Kimi
  OpenRouter families. Load the generated package with a stand-in.
  Check the whole preamble, available skills, duplicate bare names and
  resources on the first request, after compaction and in two children.
- Keep record and snapshot reads separate from route directories. Escape
  pattern characters or refuse. Verify permission and plugin merges,
  read-only access, denied neighbours, trust, failed registration,
  disabled or conflicting plugins and cleanup. Establish readiness
  before dependent work. Preserve the empty selection.
- Check nested commands, explicit runs, decisions and adapted sessions
  with actual generated settings. Prove isolation of the plugin, grants
  and record. Run launcher checks offline. Leave account use to the trial.

## Decisions (running log)

Use the existing private package and marked environment layer. The
delivery record supplies the whole instructions. Only a nonempty
selection adds skill reads or a context callback. Keep the route
directories independent so a decision cannot receive those reads.
Refuse applied handlers at both checks of the selection.

Mini can carry the prepared prompt even when policy skips the plugin.
Start a skill session with a fresh, unresolved agent ID. OpenCode
2.5.1 checks the selected agent before primary work. Its prompt
callback runs before admission. Switch to the configured default
there only after registration and path checks. Refuse an argument that
would override this check. Keep the result rules of a launched job.

Keep the permission defaults before owner and project rules. Restrict
edits to the retained roots and check the actual session's read
permissions before each primary request. Verify the published bytes
against the digest from capture. Reject path patterns the pinned
matcher cannot quote. Keep calls to the model service out of these
checks. Use a stand-in at the CLI and the pinned Mini with a loopback
endpoint to test the startup sequence directly. These executable
checks can expose an ordering mistake that another source read could miss.

Reject a temporary package location inside the canonical skill cache
even when TMPDIR reaches it through a link. For a missing result, point
the owner to plugin startup and read permissions without inferring a
cause from the exit code.

OpenCode normalizes backslashes in candidate paths too. Match a
possible grant using that spelling, then check the real Unix path as
given. A sibling named with a backslash exposed an unintended allow
in the stand-in before this check.

## Verification

The adapter suite passed all 20 cases. The stand-in loaded the generated
module and dispatched four fresh contexts on each of the Qwen and
DeepSeek routes. The failure cases include a skipped or duplicate
plugin, a failed registration, a denied read, a changed record and a
replacement link. Nested jobs used distinct packages and grants.

I ran OpenCode Mini 2.5.1 in a private terminal and home with a dummy
provider on loopback. The server recorded the requests and returned
HTTP 400. The tool-enabled request carried the caller text and applied
instructions. A separate request without tools carried the caller text
alone. Removing the plugin setting produced an unknown startup agent.
Denying the record read produced a permission error. Both cases sent
zero requests. These observations matched on the final rerun. SHA-256
of the scratch driver, debug launcher and pinned OpenCode executable
matched before and after each run.

These probes check admission only. I cancelled the terminals with
SIGTERM. macOS returned EPERM on the final stop attempts. No tested
process group or package remained. No account was used. Real model
responses, compaction and delegates remain for the opt-in trial.

The launcher's offline `mise exec -- task check` passed. The build
without Rhai passed 535 tests with 30 skipped. The default workspace
passed 939 with 49 skipped. Every passing case in the first run appeared
by name in the second, including all 20 focused adapter cases. The
SHA-256 manifests of all 3,914 regular files under launcher outside
target matched before and after the check.
