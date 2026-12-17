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
