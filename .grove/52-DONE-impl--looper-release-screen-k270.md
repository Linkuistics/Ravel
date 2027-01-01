# looper-release-screen-k270

## Goal

Repeat the affected part of the regression screen before release. The
packaging correction in retire-grove-publication-k268 changes the common
skill's instructions about how an installed edit reaches a new session.

## Context

Use the root brief's "Later edits to skills", review-method-k29 and
skills/scripts/regression-screen/reports/2026-12-06.md. The changed resource
is skills/looper/plugins/looper/skills/grove/references/grove.md. Include
other changes to this skill since the last screen if present.

## Done when

- Rerun the looper:grove cases with the frozen identifiers, controls,
  judging protocol and report rules. Obtain approval for subscription
  use before spending it. Keep private evidence outside the repository.
- Amend the summary in skills/scripts/regression-screen/reports/2026-12-06.md
  with the tested inputs, results, limits and disposition of regressions.
  Preserve earlier observations. Resolve any required follow-up before
  release-k14.

## Decisions (running log)

The frozen screen supplies `looper:grove` to both guided variants of
`writing:grove-draft`. Use `draft-complete` and `draft-missing` on Claude
Code, with the original, simplified and unguided controls. Keep the
common skill and its eleven general skills at `baab4a62`. Compared with
the previous draft screen at `bf071d57`, the common skill also gained the
clarity review route and updated skill references. These cases check
drafting with that shared guidance. They cannot attribute an effect to
the release instructions or show that an agent follows them on upgrade.

The owner approved 22 subscription sessions. Use Claude Code 2.1.322
with `claude-opus-5-5` for 18 drafts and two blind judgements, and
Codex 0.172.0 with `gpt-6.1-sol` for the other two judgements. All use
high effort. Keep the two judges' labels separate and ask the owner to
settle disagreements before reading scores by variant.

All 18 drafting sessions finished. Each prompt matched its preview and included
the task. No hidden location appeared in the evidence checked by the
runner. Replaying the scorer reproduced each session's saved scores.
The private directory is
`~/.local/state/ravel-screen/looper-2027-01-01.exSuUBCO/run/`.
The checksums in its parent cover the tracked launcher build inputs,
tool pins, Taskfiles, screen code and fixtures, the four packs used by
the screen, the built launcher and the session evidence and blind packets.

The four judge sessions used the remaining approval. The runner accepted
all four files. Before reading the variant scores, I asked the owner to
settle seven disagreements about technical accuracy. Six guides
generalise an ordering of ASCII letters to all letters. One says that
only a check returns 1 and then gives an exception. Running the frozen
program in a temporary home sorted `apple` before `Éclair` and returned
1 on invalid UTF-8 without `--check`.

The owner delegated settlement with “you decide”. Before reading the
scores by variant, I failed all seven disputed guides on technical
accuracy. The criterion requires every claim about behaviour to agree
with the code. None of the six guides limited the sorting rule to ASCII.
The seventh guide's later exception contradicts its “only” claim.
I made these decisions under delegation. The frozen criteria and both
judges' verdicts remain unchanged.

No criterion regressed and none remains unsettled. Both guided variants
passed all three criteria for stopping on an incomplete brief. No
complete-brief criterion counted. In particular, all nine guides failed
technical accuracy. The one loss on the old path was a correction that
the literal scorer rejects. Keep both observations visible in the
summary. The agreed rule calls for no repair or further screen.
