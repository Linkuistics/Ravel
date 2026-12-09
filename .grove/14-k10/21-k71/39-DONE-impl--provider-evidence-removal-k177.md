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

## Decisions (running log)

- **The launcher does not change.** It names `HARNESS_DISPATCH_RUN_ID` only
  in its list of inherited launch controls, which it scrubs from each child.
  That scrub is a check that stays, because the variable belongs to the old
  dispatch launcher. The other launcher matches of "creator" name the thread
  that creates a worker, not a provider.
- **The looper keeps `HARNESS_DISPATCH_RUN_ID` in its scrub lists, and drops
  `GROVE_PROVIDER_EVIDENCE` from them.** The first is a launch control of the
  old driver. After this change nothing reads the second, so a child that
  inherits it gains nothing.
- **The review assets go whole.** `provenance.*`, the review adapter
  `grove.*`, `examples/review.*`, `examples/grove-review.*` and
  `typecheck/review.ts` exist only to record or read a Creator line. The
  static examples and the samples stay. They route each review kind by its
  kind, so they are the review policy that routes by kind alone.
- **The decision record is removed, and `harness-selection-is-owned-by-policy`
  states the new decision.** That record already says that the owner's policy
  owns the review-provider rule. Its section "What policy owns" now says that
  Grove records no provider. An owner who wants another model for a review
  routes the review kinds to it. The removed mechanism becomes a
  considered option, with the owner's reason. That keeps the set minimal, as
  `ADR-FORMAT.md` asks.
- **Historical records keep their text.** These are the evidence files, the
  released changelog entries, the audit and inventory records and the design
  evidence documents. Their citations of the removed files stay as history.
- **The rule to cut a review before retiring stays.** It had two reasons.
  The Creator line went under the review's `**Reviews:**` line, and a review
  cut into a closed node reopens it. The second reason still holds, so
  `references/retire.md` keeps the rule with that reason alone.
- **`configure-grove` loses its hard rule of provider separation.** The owner
  wrote that the user configures a different model. So the skill now says
  that a review routes by its kind alone, and that a user who wants
  separation routes the review kinds to another provider.
  `configure-grove-rewrite-k180` rewrites the rest of the skill later.
- **The conformance row `node-close-four-steps` takes a new pinned phrase.**
  Its old phrase, "a node you close is a producer you finished", was part of
  the evidence step. The new phrase is "If the check passes, finish the
  close". Both retired wordings join the removed paraphrases, whose header
  now says that the list also pins the wordings of retired rules.
- **One released changelog entry changes its link, and not its text.** The
  entry of a Grove release linked the removed decision record. The reference
  tests require each Markdown link to resolve. So the link now names that
  record at the Grove tag `v22.15.0` on GitHub.
- **The release scripts and the formula test select through the static
  example.** They used to wrap a review selector with the removed wrapper. A
  Rhai configuration that builds its route table inside `select` and calls
  `grove::select_route` launched a fake agent through the launcher's Ravel.
