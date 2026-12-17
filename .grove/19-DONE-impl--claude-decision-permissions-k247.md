# claude-decision-permissions-k247

## Goal

Verify the permissions of a direct Claude Code decision through
`ravel.decide` in the launcher's opt-in trial.

## Context

The smoke test calls the harness explicitly. The write trial checks a
session. Neither establishes what the owner can restrict through
`ask.args`. Read the decision rows of the Lua harness trials in
`launcher/docs/specs/skill-discovery.md` and the decision tools section
of the Lua spec. Use the shared direct trial conditions in the root brief.

## Done when

- Check trust before project code can load. In a restrictive profile
  exercise a permitted fixture read and a denied write in separate
  decisions. Observe actual calls and results without approving a tool.
  Check the valid answer and refusal paths, the exact question with no
  session delivery, and the requested model, effort and directories.
- Pair each check with a failing offline control and verify it through
  the project tasks. Run the two real decisions within the shared
  approval. Record the observations and limitations beside the write
  evidence. Repair failures and repeat affected cases within approval.

## Notes

Carry the remaining usage count to the context trial. The second
file run listed account connectors despite a temporary home. Only
Read and Write ran. Check the trial's effective tool list before
assuming that the profile restricts it. Test the documented
[`ENABLE_CLAUDEAI_MCP_SERVERS` switch](https://code.claude.com/docs/en/env-vars)
in the trial environment. Leave the ordinary launch alone.

## Decisions (running log)

**Use two evaluated previews.** Each preview runs one real decision
through the Claude Code adapter. It spends no launch on the selected
route. Keep the ordinary launch and its permissions unchanged.

**Test an owner profile and wrapper.** Print mode skips the trust
dialog. Check the working directory and complete argument list before
the wrapper starts Claude Code. Use restricted and safe modes, strict
MCP configuration and a project startup marker. Disable account
connectors for the trial. Check the native tool list and each request.
Use a fresh read marker and put a different choice in the file.

**Expose the denial to Ravel.** The adapter reads plain text and
process status. A successful turn can include a permission denial.
The trial wrapper forwards the final answer unchanged and reports
a native denial with a distinct nonzero exit. Check that Ravel refuses
for that specific failure. Exercise the denied sibling in this run too.
Use failing offline controls and the private sender traces to test
these behaviours directly. A second reading cannot observe them.

**First decision, 17 December.** The clean environment needs USER
for the macOS keychain. The subscription check passed with it and
failed without it. The read used one launch, leaving eight. Claude
Code reported two tools and no MCP servers. The sender also included
a reserved deferred placeholder. Its tool result added cache metadata.
The strict grader rejected both differences. Keep the native list
exact, recognise only the observed placeholder and compare each result
without cache metadata. Regrade the private read and run the write
alone. No retry is authorised.

**Second decision.** The write and the sibling read each received a
native permission denial. Claude Code returned success with a valid
choice. The wrapper exited 77 and Ravel refused. Seven launches remain.
The sibling error says the path is outside the working directories.
The final request body exists but lacks an index entry. Its session
metadata, previous message ID and tool history identify it. Check all
three independently of the index. Report the missing source label and
empty response file. Replay the saved bodies without another launch.

## Verification

The [trial record](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-decision-trial)
separates the tool decisions, sender evidence, answer and wrapper
status. Both live reports remain private and retain the initial
grader failures. The corrected sender checks passed on all five
saved bodies. The two denial messages matched the revised check.
Changing the question, tool list, session ID, effort or tool history
on a private copy of each request failed its check in all 25 cases.
Both sandbox homes were gone after use. Both report directories
had mode 0700 and held no links.

The launcher's `task check` passed. The build without Rhai passed
539 tests and skipped 30. The workspace passed 943 and skipped 49.
The suite included the new decision controls and the existing
restricted profile checks for preview and launch. The SHA-256 lists
matched before and after each live run and the full check for the
launcher crates, scripts, Cargo and nextest settings, manifest,
lockfile, tool pins, Taskfile and communication plugin files.
The private request and stream evidence and the grader matched
before and after replay. Ruff and Pyright passed on both new files.
The writing checker found no hard or advisory issues in the new
trial passages.

The trial uses the existing owner permission boundary and changes
no ordinary launch or recorded design decision. The root brief
carries the seven remaining launches to the context and turn trials.
