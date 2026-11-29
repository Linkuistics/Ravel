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

## Decisions (running log)

**The snapshot is exact.** `git archive` of the DesignSkills trunk wrote the
files into `skills/design/`, in one commit that touches no other path. The
source commit is `561f3da808ecc1da291d3eeab5070c4ca1cddacd`. The Git tree of
`skills/design` is `449b1baa1eae60b9a3bb582b926d9e408f8ac056`, the tree of
that commit. A control read the tree of `skills/research`, and it gave a
different hash.

The snapshot holds the owner's email in the plugin manifest. GitHub publishes
that manifest already, so the snapshot stays unchanged.

**The conversion matches `pack-form-k28`.** The plugin manifest goes, and its
`dependencies` and `keywords` fields go with it. The task `check:plugin` goes,
because its manifest is gone. `check:pack-form` reads the craft skills now.

The front matter of each skill keeps its keys, `harnesses` included. The
corpus review decides whether they go. `GROVE_COMMIT` stays at `ca7f6c68`, because `looper-skills-k58`
points the checks of every pack at this repository.

**The README describes the form and the root check.** The layout and the
checks sections change as the engineering README changed. The sections on
installation and development still describe Grove's formula and a checkout of
the source repository. `second-merge-landing-k60` and `pack-shipping-k12` own
those sentences, as they own them in the other four READMEs.

**A pack joins `check:pack-form` through `PACKS` alone.** `pack-form-k28`
expected that a new pack needs only its name in `PACKS`. The first run with
`design` there failed: the bare name `cli-tool-design` did not name
`design:cli-tool-design`. The cause was the sandbox configuration of the
script, which named the four packs in its `available` and `bare_names` lists.
The script now builds both lists from `PACKS`. That failed run was also a
control, because it showed that the inspection reads the design skills.

**No count of packs in the shared files.** The root Taskfile, `skills/mise.toml`
and `pack-form.py` said "the four skill packs". They now name no count,
because `looper-skills-k58` adds a sixth folder.

**The root check passes.** `mise exec -- task check` at the root ran with
exit status 0. The launcher passed 507 tests without Rhai and 911 workspace
tests. Each of the five pack checks passed, and the design pack passed alone
and in the aggregate with Grove's core. `check:pack-form` passed for 36 skills
of five packs, and each of its six controls failed as required.

A further control put the design manifest back into a copy of the packs, and
the check failed on it. Both UniversalGrammar checks passed. The working-copy
commit was the same before and after the run.

**The local checkout is gone.** Just before the deletion, the session updated
the DesignSkills checkout from GitHub and tested it again. `main` equalled
`main@origin` at `561f3da8`, and the only change outside it was the empty
working copy. The
checkout had one workspace and no stash. Its ignored files were Grove
checkouts in `.cache/` and jj metadata.

The owner's Ravel configuration does not name the checkout. Then the session deleted
`~/Development/AgenticOrchestration/DesignSkills`.

**No adversarial review of this leaf.** This is the session's judgement. The
snapshot is byte-identical to its source, and the tree hash proves it. The
conversion repeats the mechanical one of `pack-form-k28`. The root check and
its controls test it, and the landing leaf runs the root check again.
