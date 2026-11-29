# design-skills-merge-k11

## Goal

Bring DesignSkills into the Ravel repository as one snapshot in
`skills/design/`, on the terms of `merge-terms-k15`. Then move it to the one
skill form, as `pack-form` did for the other packs.

## Context

- The node brief `first-merge-stage-k3` and the running log of
  `merge-terms-k15`.
- The body of `pack-form-k28` states the conversion.
- The running log of `grove-move-k54` changed three terms of this leaf. The
  directory is `skills/design/`. DesignSkills joins the corpus review. The
  leaf that held this merge back was abandoned.

## Warnings

- Warning: Do not delete the DesignSkills checkout before you show that GitHub
  holds its work. A deleted checkout cannot be restored.

## Done when

- DesignSkills is in `skills/design/` as one commit that holds the files of
  its trunk. The commit message names the source repository and the commit.
- `skills/mise.toml` declares the programs that its tasks call, and the root
  `check` runs its check.
- The root `README.md` lists the design pack with its directory.
- Its skills use the one form, and its checks pass in Ravel.
- Its local checkout under `~/Development/AgenticOrchestration/` is gone.

## Notes

- The Grove workstream that wrote into DesignSkills closed on 2026-11-29. It
  abandoned `relocate-decomposition-design-k1028`, so this merge waits for
  nothing. On 2026-11-29, `main` equalled `main@origin` in DesignSkills, and
  its working copy was empty. Check both again before the deletion.
- This merge reads from DesignSkills only. `decomposition-design-k59` later
  moves the method from Grove's snapshot into this pack.
- The design pack's check still runs against a pinned Grove commit, as each
  pack's check does today. `looper-skills-k58` points the checks at this
  repository.
- The owner agreed these terms in `merge-terms-k15`, as the session's reading
  of the owner's answers for the first stage.
- Once `main` holds DesignSkills, its source repository gets a README pointer
  and goes into the GitHub archive. `second-merge-landing-k60` does that.
