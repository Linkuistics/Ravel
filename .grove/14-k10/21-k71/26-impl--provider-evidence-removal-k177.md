# provider-evidence-removal-k177

## Goal

Remove Grove's provider evidence, rule and mechanism, as the owner decided in
`looper-decisions-k100`, question 13.

## Context

- The owner's words and the session's reading, in that running log.
- The session's search found the mechanism in 70 files outside `.grove/`.
  They include `references/retire.md`, the format of a task file,
  `references/commit.md`, `references/decompose.md` and `configure-grove`.
  They also include the folder's manifest, the policy files in
  `looper/assets/ravel-policy/`, `looper/docs/grove-provider-evidence.md` and
  the decision record `a-review-carries-its-creator-reference`. Specs, the
  launcher's book, scripts and tests name it too.

## Done when

- No skill tells a session to record a receipt or a Creator line.
- Grove's policy files hold no provenance wrapper, and no review consumer
  that needs a Creator line. A review policy routes by kind alone.
- `looper/docs/grove-provider-evidence.md` is gone. The decision record
  `a-review-carries-its-creator-reference` is removed or reworked in place,
  and each citation of it agrees.
- The code names the two environment variables only where a remaining check
  needs them, and every test passes.
- The conformance rows of the removed rules leave the manifest, and their
  retired wordings join the list of removed paraphrases.
- The body of `release-k14` names the change for users of the provenance
  wrapper, for its migration notes.
- The folder's checks and the root `check` pass.
- As its last act, the task cuts a `review-impl` of its changes.

## Notes

- Historical records keep their text. Examples are evidence files, released
  changelog entries and finished task files.
- Grove's supplied review policy refuses a review without a Creator line
  today. So the skill text and the policy files change in this one task.
- The installed Grove v22.15.0 keeps the mechanism until Ravel ships the
  skills.
