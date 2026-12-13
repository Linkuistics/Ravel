# configure-grove-rewrite-k180

## Goal

Rewrite `configuring-grove-session-launches` for the release that ships the Lua configuration,
as the owner decided in `looper-decisions-k100`, questions 15 and 16.

## Context

- `skills/looper/docs/semantics/proposals.md`, section "Bring
  `configure-grove` up to date with the launcher's next release".
- The agreed specs `launcher/docs/specs/lua-configuration.md` and
  `launcher/docs/specs/skill-discovery.md`.
- The running log of `pack-shipping-k12`, for the paths of Grove's policy
  files and the shipping of the skills.

## Done when

- The skill describes that release. It names the Lua configuration as the
  main language, Rhai as still read, and the refusal `config_conflict`. It
  names the commands `ravel inspect-config` and `ravel preview-session`, and
  the paths that `pack-shipping-k12` settled.
- The sentence on harness runs takes the owner's approved text, from the
  running log of `looper-decisions-k100`, question 15.
- The routes and remedies agree with `harness-contract-k221` and the
  service trials. Prefer subscription connections. Preserve direct Claude
  Code and Codex routes. An example of a supported route must run the
  selected skills. A reference to a former Gemini CLI route explains how
  its owner migrates it.
- The record of intended semantics of `configuring-grove-session-launches` matches the skill.
- The folder's checks and the root `check` pass.
- As its last act, the task cuts a `review-impl` of its changes.

## Notes

- `provider-evidence-removal-k177` runs earlier, and it removes the provider
  evidence from `configuring-grove-session-launches` too. This task starts from that text.
