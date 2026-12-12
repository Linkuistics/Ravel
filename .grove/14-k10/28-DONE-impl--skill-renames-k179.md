# skill-renames-k179

## Goal

Apply the names that the owner decided in `skill-renames-k178`.

## Context

- Both tables in the running log of `skill-renames-k178` give the approved
  names. The log distinguishes current references from uses that stay.
- The corpus brief records the owner's one-time exception to the rule
  for repeating the behavioural tests.

## Done when

- Each renamed skill carries its new name in its folder and its front
  matter. The skills and records that name it carry the new name too, and so
  do the conformance manifests and the records of the regression screen.
- The pack spec and glossary describe shared skills by activity. Remove the
  `<family>-family` naming requirement. Preserve the `grove-` prefix for
  session kinds and keep the name of the common skill.
- For each screened skill, record the evidence for both checks in the
  exception or arrange its usual rerun. Keep the frozen tests and their
  identifiers intact.
- The body of `release-k14` lists each rename for its migration notes.
- The folder's checks and the root `check` pass.
- As its last act, the task cuts a `review-impl` of its changes.

## Notes

- Search for the old names, filter out false matches and apply the edits
  in bulk. Preserve the upstream credits, historical evidence and the
  user's switch file. The running log gives examples.
- Include the process pack in the check that reads the skills through
  Ravel. Check the regression runner with stand-ins. Each version needs
  to select and install the right name, even where the test identifier
  differs from the current skill name.
- Include the evidence for the exception in the scope of the review.

## Decisions (running log)

- Keep the screen's task identifiers and the namespace `writing`. For the
  simplified variant, install and select the name of the current directory.
  The original keeps the snapshot names, including the editorial procedure.
- Pin the common skill to the same commit as the eleven general skills in
  both guided variants. The previous pin, `bf071d57`, directs the model to
  load `keeping-the-glossary`. At the renamed commit the available skill is
  `maintaining-the-glossary`. Record the pin and the delivered names with
  the run. Keep earlier reports and their evidence at the names they tested.
- Keep the document slugs, design guide, hooks plugin identifiers, state
  paths, archived proposals, past trial cases and source citations at their
  original names. Change the live skill paths. Two references in the
  compatibility entry of the design catalogue direct work to the renamed
  simplification skill. Regenerate the catalogue because its input digest
  covers the entire entry, including those references.
- Use the owner's one-time exception for the four skills. The comparison
  and its limits are in `skills/scripts/regression-screen/reports/skill-renames.md`.
  The frozen runner inputs stay at their earlier names. Use the jj working
  copy's commit ID for `SCREEN_SIMPLIFIED_COMMIT` during the root check,
  because Git's `HEAD` is the parent until this task is sealed.
