# merge-landing-k35

## Goal

Land the first merge stage on `main`. Then retire the six source repositories
and the two UniversalGrammar checkouts, on the terms of `merge-terms-k15`.

## Context

- The running log of `merge-terms-k15`, from "Each merged source repository
  ends archived" to "UniversalGrammar's personal data moves with it". There
  the owner authorised each step of this leaf.

## Warnings

- Warning: Do not push `main` before the root `check` passes. A push publishes
  the stage, and nobody can withdraw a published commit.
- Warning: Do not delete a checkout before you show that GitHub holds its
  work. A deleted checkout cannot be restored.
- Warning: Do not delete the UniversalGrammar checkout before its `inputs/`,
  `data/` and `reproductions/` are in the main checkout. They hold the owner's
  personal research data, and no repository holds a copy.
- Caution: Push each README pointer before you archive its repository. An
  archived repository refuses pushes until the owner unarchives it.

## Done when

- `main` on GitHub holds the merge stage, and the root `check` passes on it.
- The main checkout `~/Development/AgenticOrchestration/Ravel` sits on the new
  `main`. Its working copy was empty before it moved.
- UniversalGrammar's `inputs/`, `data/` and `reproductions/` are complete in
  `universal-grammar/core/` of the main checkout, and no commit holds them.
- The local checkouts `UniversalGrammar` and `UniversalGrammar-Visualiser`
  under `~/Development/AgenticOrchestration/` are gone.
- Each of the six source repositories has a README commit that points to its
  place in Ravel, and each is archived on GitHub. The six are
  RequirementsSkills, EngineeringSkills, ResearchSkills, WritingSkills,
  UniversalGrammar and UniversalGrammar-Visualiser.

## Notes

- A checkout holds nothing that GitHub lacks when its `main` equals
  `main@origin` and no other change holds work. The abandoned Visualiser
  commits and regenerable ignored files are the exceptions. The owner wants
  the abandoned commits gone.
- The Visualiser repository stays private when it is archived.
- PersonalSkills and DesignSkills are not part of this leaf. Grove and
  Ravel-Strategies receive nothing.

## Decisions (running log)

**`main` takes the workstream's history up to the stage.** The earlier
groves reached `main` as fast-forwards with their `.grove/` commits. The
published tag `v2.0.0` holds a live `.grove/` at its tip. So `main` moves
forward to the stage's last commit, with this grove's task files, and no
commit is rewritten. This leaf's own commit follows on the workstream and
reaches `main` at a later landing.

**The writing pack sends failure reports to Ravel.** Its
`docs/TECHNICAL-COMMUNICATION.md` told readers to report failures as issues
on `Linkuistics/WritingSkills`. An archived repository accepts no new issue.
The link now names `Linkuistics/Ravel`, and the change lands before the push.
A sweep found no other issue link into the six repositories, and the same
pattern found the new link.

**The plugin manifests keep their `repository` fields.** Five manifests in
the packs name their source repositories. An archived repository stays
readable, so each field still resolves. Grove's formula ships the frozen
pack commits until `pack-shipping` moves the shipping, and the pack
conversion `pack-form-k28` owns the manifests.

**The Visualiser's open issues stay in its archive.** Issues 2 to 11 of
`Linkuistics/UniversalGrammar-Visualiser` are open. The owner called the
Visualiser work abandoned in `plan-k1`, and authorised the archive in
`merge-terms-k15`. An archive keeps each issue readable, and the owner can
unarchive the repository. GitHub transfers no issue from a private
repository to a public one, so a move into Ravel would need a decision to
publish them. The other five repositories have no open issue or pull
request, and each has only a `main` branch.

**The root check passed before the push.** `mise exec -- task check` ran in
this workspace on `19d3efc3`, with exit status 0. Each of the seven
component checks ran. The working-copy commit and the tree of each component
were the same before and after the run. The working copy differed from
`19d3efc3` only in this task file.

**`main` on GitHub is `19d3efc3`.** `main` moved forward from `6991d22d`, and
`git ls-remote` reported the new commit. Each of the six places in Ravel
answered on GitHub's public page, and a missing path answered 404.

**The main checkout sits on the new `main`.** Its working copy was empty on
`6991d22d`. `jj new main` moved it, and `mise trust` recorded its five
`mise.toml` files. A fresh checkout needs the launcher's `task setup` before
its check. The first check there stopped with that message, and the second
ran after the setup. The old root `target/` stays, and the root `.gitignore`
excludes it.

**UniversalGrammar's personal data is in the main checkout.** `inputs/`,
`data/` and `reproductions/` moved by rename into `universal-grammar/core/`.
The SHA-256 list of their 4506 files was identical before and after the
move. `git check-ignore` tied each directory to its line in
`universal-grammar/core/.gitignore`, and jj tracked no file of them.

**The six README pointers are on GitHub.** Each pointer commit sits directly
on the commit that the snapshot copied. The Visualiser had no README, so its
commit creates one. The notice names the place in Ravel and links to it. The
checker of the writing pack found no hard fault in it.

**The six repositories are archived.** `gh repo view` reports each one as
archived. The Visualiser stays private, and the other five stay public.

**The two UniversalGrammar checkouts are gone.** Just before the deletion,
each checkout fetched GitHub. Its only heads were GitHub's `main` and its
empty working-copy commit, and it had one workspace and no stash. A control
found the pointer commit with the same query shape. The other ignored files
were caches and build output. The Visualiser's local bookmark `ul` named its
empty working-copy commit.

**The root check passes in the main checkout.** After the launcher's
`task setup`, `mise exec -- task check` ran all seven component checks there,
with exit status 0. The working copy stayed empty. The SHA-256 list of the
personal data was identical after the run.

**No adversarial review of this leaf.** This is the session's judgement, not
the owner's decision. The leaf changed one link in Ravel and six READMEs. Its
other steps were operations whose results the session observed directly:
the remote refs, the archive flags, the hash lists and two check runs.

**The node `first-merge-stage-k3` closes.** Each condition of its brief
holds. The launcher is in `launcher/`, and the six snapshots are in place.
The root check passes on `main`. The six repositories have their pointers
and are archived. The six local checkouts are gone, and the personal data
is in the main checkout outside every commit.

The close promotes one note to the root brief. Five plugin manifests still
name the archived repositories, and the pack conversion needs that fact.
