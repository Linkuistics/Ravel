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
