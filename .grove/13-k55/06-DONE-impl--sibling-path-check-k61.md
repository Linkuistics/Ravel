# sibling-path-check-k61

## Goal

Restore the conformance runner's check of sibling paths. The workstream's line
lost it in a rebase. The design pack's decision record
`outside-grove-the-visual-guide-is-read-in-place` requires it.

## Context

- The running log of `decomposition-design-k59`, from "The line lost two more
  edits" onwards.
- Grove commit `2482666b456`, on the closed workstream's line. Its message
  states the intended check. Its diff of `plugins/grove/conformance.test.sh`
  holds the three controls under "Assertion 3: a sibling path into another
  skill of the plugin".
- The shared runner is `skills/scripts/conformance.sh`, with
  `conformance.awk`. Its function `classify` puts every token that starts with
  `.` into the grammar class, so no sibling path is checked today.
- The launcher's spec `launcher/docs/specs/skill-discovery.md`, "Supporting
  resources": a reference with `../` that stays inside the source works.

## Done when

- The runner classifies `../<skill>/<path>.md` as a sibling path.
- A sibling path that resolves inside the same skill source reads clean.
  `visual-design-discussion` in `skills/design/` is the real case.
- A sibling path that does not resolve fails, and a path that climbs out of
  the skill source fails.
- The three controls of `2482666b456` are in `skills/scripts/conformance.test.sh`,
  adapted to the skill folders. Each control is seen to fail against the old
  runner.
- The record `outside-grove-the-visual-guide-is-read-in-place` no longer says
  that the runner does not check sibling paths.
- Every pack's check and the root `check` pass. If the new class makes another
  pack's check fail, classify each such token, and fix it or record it.

## Notes

- Read only skill and runner files from the workstream's line, never its trial
  evidence. Issue 9 forbids anyone to show the owner trial results before the
  blind review ends.
- The record also says that `authoring-conventions` does not state the
  exception. That skill is in PersonalSkills, outside this grove. Report it to
  the owner, and do not change PersonalSkills.

## Decisions (running log)

**A sibling path resolves only inside its own pack.** The runner reads one
pack as one skill source. A token `../<skill>/<path>.md` resolves when the
pack of the referring file ships `<skill>`, and `<skill>/<path>.md` is a file
of the run. A skill of another pack is a path into another source, so it
fails in both modes. An alone run therefore lists no sibling path as external.

**Any other token that starts with `../` fails as unclassifiable.** That
covers `../../PROVENANCE.md` and a `.` or `..` segment after the skill name.
The line's control expects the words "cannot classify", and that diagnostic
stays.

**The enumeration found four tokens with a leading `.` or `-`.** `.md` and
`-a.md` stay grammar fragments. The sibling path of
`visual-design-discussion` becomes the one sibling. `.grove/_BRIEF.md` is a
path of the working tree, so it moves to the tree class. The grammar class
then holds only a fragment without a slash, which its comment already
describes.

**The composed loaded path follows a sibling path.** A session reads the
sibling file, so it is an edge of the pointer graph, like a skill-relative
path.

**The clean control asserts the resolved edge.** A clean reading alone also
passes against the old runner. So the control also requires the verbose line
`ref ok` for the sibling. The old runner prints that token in the grammar
class, so the control fails there.

**The line's fourth control is not ported.** It used the row
`visual-design-editable-source`, which no manifest holds today. The brief
names the three sibling controls only. The fixture pack controls already
cover a second owner in a file of another skill.

**One control is added.** A sibling path into a skill of another pack must
fail in the aggregate, where that skill exists. The record forbids a path
into another source, and the three controls do not show it.

**Rule 4 of `external-pack-contract.md` gains the exception.** The rule says
that a path never climbs out with `../`, and the runner now admits one form.
The spec states the runner's contract, so it states the exception too.

**The controls failed against the old runner, as required.** Before the
engine changed, the five new assertions failed and the design pack's clean
reading passed. After the change, the controls read 163 passed, 0 failed.

**No other pack's check changed.** The enumeration found no other token that
the new classes reach, and each pack's conformance passed alone and in the
aggregate.

**No adversarial review of this leaf.** This is the session's judgement. The
change is one path class of a shared tool, and each of its cases has a control
that was seen to fail. A commit reverses it.

**`authoring-conventions` still lacks the exception.** That skill is in
PersonalSkills, outside this grove. The session reports the gap to the owner
and changes nothing there.

**The root check passes.** `mise exec -- task check` at the root exited 0.
The launcher passed 507 tests without Rhai and 911 workspace tests. The
Looper's nextest run passed 1,367 tests. `check:pack-form` passed for 44
skills of six packs.

The digests of the six edited runner, spec, README and
record files matched before and after the run. An earlier run started before
the last comment edits, so the session stopped it and credited nothing from it.
