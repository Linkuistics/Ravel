# codex-decision-permissions-k255

## Goal

Check direct Codex decisions through Ravel under restricted permissions.

## Context

The existing trial starts sessions through the app-server. It cannot
establish the permissions of a headless decision. Read the
[decision tool policy](../launcher/docs/specs/lua-configuration.md#tools-in-a-decision)
and the direct Codex conditions in the root brief.

## Done when

- Use separate decisions for a permitted fixture read and a denied
  write. Pass a restrictive profile through `ask.args`. Check trust
  before project code runs. Check the exact question and arguments,
  the directory grants, no automatic approvals and no session skills.
- Check extraction of one valid answer and the outcome on denial.
  Compare effective settings, service and account evidence for both.
- Exercise faults offline and record the approved real observations,
  including any extra requests and unproved facts.
