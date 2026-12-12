# skill-renames-k213

**Integrates:** skill-renames-k212

## Goal

Triage the findings of the review of the skill renames. Read the findings
from the commit of `skill-renames-k212`, not from this task's body. Apply
only the corrections that meet the agreed acceptance or material-risk
threshold.

## Context

- The implementation is `skill-renames-k179`, at commit `6aced954`. Its
  parent is `51efc1c0`.
- Both tables in the running log of `skill-renames-k178` give the approved
  names. The corpus brief gives the owner's one-time exception.
- The review is inspection evidence. It ran no test, build, lint, format,
  conformance run or harness session.

## Done when

- Each finding has a disposition that its source supports, under the
  integration procedure.
- Each correction keeps the screened skills' files as they are, or it
  arranges the usual rerun of the changed skill.
- The relevant checks pass, and the report separates their results from
  claims about model behaviour.

## Notes

The findings that touch installed users can land as text for the
migration notes in the body of `release-k14`. Optional findings impose no
repair obligation. No new evaluation campaign or adversarial round is
required to triage this report.

## Decisions (running log)

**F1 concerns a real upgrade risk.** The old Codex cache can still send
the old name, and the upgrade trial in
`looper/docs/homebrew-skill-delivery-evidence.md` kept the path inside the
keg. But the marketplace entries and formula in `looper/` describe a
registration that the pack conversion removed. The writing skill declares
its hooks in its front matter. The guide in
`skills/communication/docs/technical-communication.md` tells users to remove
both plugins and the Pi link. Carry that migration and a check of an
upgrade from Grove into `release-k14`. Refreshing the cache or changing the
link would point users at files that no longer ship in the skill.

**F2 is a real limitation of the draft comparison.** The original draft
loads its own `editorial-family`. The common skill mentions
`coordinating-editorial-stages` in `task-format.md` and
`references/decompose.md`. Only the simplified variant supplies that name.
Keep the common skill identical in both variants, so that both can load
the same glossary and share the same rules. Flag the mismatch and the cost
of comparing runs with different common skills in affected reports. Keep
the digest rows by installed identifier and explain the empty cells. The
identifiers tell the reader exactly which names each variant could use.

**F3 is optional wording.** The six first headings in the review use the
earlier words. The agreed names govern the folder and front matter. A
heading such as "Doubt-Driven Development" can still name the method.
Leave the headings alone and preserve the screened text.

**F4 is a trade-off in tracing sources.** The three provenance files
index sections under current names. The design README describes the move
under the earlier names. Each of the four records in `docs/semantics/`
still gives the original Grove path. A heading cross-reference would
save a lookup, but the sources and credits remain available.

**F5 mistakes historical paths for current ones.** The communication
README describes the import from Grove at `31ec9117`. That section ends
with the removal of both plugins and the Pi extension. Substituting the
new directory would describe files that never lived there.

**F6 is a broken historical link.** The review in
`launcher/docs/skill-delivery-design-review.md` names commit `c9decf2f`.
That tree holds all three files under
`packs/writing/plugins/writing/craft/technical-communication/`.
The pack conversion in `pack-form-k28` kept the review as historical
evidence. Leave it intact. Pinning the three links together would be
useful in a later pass on historical documents.

## Verification

The graph client refused to start alongside an unverified generation.
Direct source reads and the review and snapshot commits supplied the
evidence. The new test first failed on the missing warning. The runner
and judge tests then passed with fake harnesses. Separate report fixtures
covered a renamed draft, an earlier draft and Python alone. Only the
renamed draft received the warning.

The root `task check` stopped in the launcher when the control in
`a_native_call_that_does_not_yield_stops_at_the_deadline` exceeded one
second. It passed alone. The launcher's full default suite passed with
six workers (922 tests), and all remaining root tasks passed in order.
The pack check passed and the manifest matched all 70 frozen files.
Ruff lint passed. An extra Ruff format check at 120 columns flagged the
same untouched judge summary line here and in the parent.

SHA-256 lists of tracked files outside the excluded trial material
matched before the run, after the interruption and after the remaining
checks. Only the task notes changed afterwards. No screened instruction
changed. These checks measure delivery and report generation. They give
no new evidence about model behaviour or a real package upgrade.
