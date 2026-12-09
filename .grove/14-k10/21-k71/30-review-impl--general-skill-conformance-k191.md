# general-skill-conformance-k191

**Reviews:** general-skill-conformance-k184

## Goal

Try to break the conformance runner's extension to the general skills, and
the text repairs that its first reading caused. Report findings, and change
no file.

## Context

- The producer's commit, found by its handle
  `general-skill-conformance-k184`. Read its diff against the current source.
- The contract: `docs/adr/skills-are-layered-by-subject.md`, sections "How a
  session reaches a general skill" and "Checks". Also
  `looper/docs/specs/external-pack-contract.md`, sections "References between
  skills" and "Conformance".
- The producer's completion conditions, in its leaf body.
- `skills/scripts/conformance.sh`, `conformance.awk`, `conformance.test.sh`
  and `looper/scripts/check-packs.sh`.
- The changed text of `technical-communication`, `doubt-driven-development`
  and `writing-code-walkthroughs`, against their text at the producer's
  parent commit. Question 9 of `review-method-k29` defines a substantive
  change.

## Done when

- Each doubt below has a finding or a stated reason that it holds, with the
  command or the passage that shows it.
- Each finding names the file and line, the failure and the input that
  produces it.

## Notes

The specific doubts:

- The alone run of a general folder must check the Grove half only for the
  kinds that the folder ships. It must report each other Grove half as not
  checked, and it must count no such row as delivered. Find a predicate or an
  owner list for which the run checks too much or too little. Find one for
  which it counts a row twice.
- The run of core must fail a general row whose predicate binds no kind.
  Find a row of a general skill that escapes that rule. One candidate has
  several owners in different skills or different folders.
- The runner supplies the shipped general folders when core is the shipped
  core, and none for a core that `--skills` names. Find a run that reads the
  shipped core without all three folders. Find one that reads a folder
  twice, such as through a path with a symbolic link.
- The sibling path now resolves only in the referring skill's own root. Find
  a delivery route on which `skills/` and `craft/` share one directory. On
  such a route, the rule rejects a path that a session can read.
- The class `repo` now takes `AGENTS.md` and `CLAUDE.md`. Judge whether that
  extends the runner for a real kind of token, or hides a defect by a change
  of rule.
- Each of the four required controls must fail on a broken runner. Find a
  broken runner that passes a control, or a control whose clean reading
  passes for the wrong reason.
- The text repairs must keep each skill's behaviour. Judge whether the
  rewording in `doubt-driven-development` changes what an agent must do.
  Judge whether the prefix `references/` changes how a session finds a
  reference file of `technical-communication`.
- The contract, the READMEs and the records must state what the runner now
  does. Find a statement that the extension made false.
