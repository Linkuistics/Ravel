# pack-form-k28

## Goal

Move the four merged skill packs to the one skill form. Their hooks, such as
those of the writing rules, move into the metadata form.

## Context

- The reworked spec `launcher/docs/specs/skill-discovery.md`.
- The packs that `skill-packs-merge-k16` brought into the Ravel repository.

## Done when

- Each skill of the four packs uses the one authoring form and, where it needs
  one, the metadata form. No harness-specific manifest remains in a pack.
- The hooks of the writing rules come from the metadata form. The conversion
  keeps all six events, the off switch and the logs, so each handler is
  `run`. The hooks run on Claude Code and Codex through Ravel's adapters. A
  Gemini CLI route and a command route refuse a session that applies them,
  as the spec section "Full skill support" states.
- Each converted skill keeps its text and meaning. Readability edits belong to
  the corpus review.
- The checks of each pack pass in Ravel.
- The bare names that Grove's prompts use still resolve to the converted
  skills.

## Notes

- This conversion is mechanical. Record each case where the form cannot carry
  what a skill needs. If the case changes behaviour, stop and ask.
- DesignSkills converts in `design-skills-merge`, after its merge. Grove's own
  skills stay in their current form in this grove.
- PersonalSkills keeps its own repository, so this leaf leaves it unchanged.
- For Gemini CLI, the command-line seam shows the refusal and its remedy.
  The root leaf `gemini-cli-trial` owns the real trial, and it does not gate
  this leaf.
- `tc_hook.py` reads the native payload of each harness today. A `run`
  handler of the form receives the hook object of the form, so the writing
  pack needs a reader for that object.
