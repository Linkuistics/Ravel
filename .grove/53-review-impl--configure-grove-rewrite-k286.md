# configure-grove-rewrite-k286

**Reviews:** configure-grove-rewrite-k180

## Goal

Try to break the Ravel 2.1 launch instructions as an operator or agent.
Work from the installed skill or its captured copy without a checkout.
Could a reader follow them faithfully and still change the wrong policy,
spend usage unexpectedly or launch without the intended skills?

## Context

Read the change for configure-grove-rewrite-k180 against its acceptance
criteria. Also read it against looper-decisions-k100 questions 15 and 16,
harness-contract-k221, the transition in package-upgrade-k241 and F3 in
combined-package-k272. Compare the skill and its references with three
sources. They are the intended semantics in
`skills/looper/docs/semantics/configuring-grove-session-launches.md`,
the installed policy assets and the launcher contracts for Lua and skill
discovery.

## Done when

- Assess whether a reader can identify the effective policy, preserve
  permissions and migrate the old examples, imports, wrapper, skill names
  and Gemini CLI route. Check how Lua and Rhai treat sources, trust,
  conflicts, inspection, evaluation and harness costs.
- Challenge the example routes and claims about subscriptions, direct
  adapters, dependencies and writing hooks. Distinguish what a preview,
  a capture and a live harness can demonstrate. Check the approved wording
  and whether the instructions are clear and effective for an agent.
- Assess what failures `skills/scripts/check-release-payload.py` can miss.
  Check the removal list in `launcher/scripts/rhai-module.paths` and the
  task markers in `launcher/Taskfile.yml`. Do they preserve the
  independent release checks and the intended isolation of Rhai?
- Report findings with concrete evidence and consequences for release.
  Place any warranted integration before release-k14.

## Notes

Use disposable homes and offline stand-ins. Leave live settings and
subscriptions alone. Review the artifacts independently and report
findings here. The integration session owns any repairs.
