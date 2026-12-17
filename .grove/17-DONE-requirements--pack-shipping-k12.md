# pack-shipping-k12

## Goal

Settle with the owner how Ravel ships Grove's programs and every skill, and
which releases this work causes. Grove v22.15.0 is the last Grove release.

## Context

- Root brief, "Pack shipping".
- The decision record `a-caller-transition-publishes-a-versioned-formula-first`.
- The running log of `merge-terms-k15`, on the authoritative copy of each pack.
- The running log of `skill-contract-k22`, on whether Grove needs a change.
- The running log of `grove-move-k54`, question 6, with five items for this
  leaf.
- The migration in `antigravity-switch-k165` applies to the release of
  the new adapters. The launcher pins tools for tests. A user supplies
  the programs and accounts for the routes they choose.

## Done when

The running log records the owner's answer to each question below.

- Does Ravel's formula ship Grove's programs and every skill in this grove's
  release, or later?
- What happens to the `grove` formula and to its installed users?
- Which Ravel version is the release, and what do its migration notes cover for
  installed users?
- When do the installed aliases in `share/ravel/skills` point at the skill
  folders of this repository?
- Does `decomposition-design` ship with the design pack before
  Linkuistics/Ravel#9 reports?

## Notes

- Bring a recommendation and its evidence to each question.
- The owner has at least one external user, so each release ships migration
  notes.
- The owner's direction is one Ravel package that ships every component. No
  pack needs a release of its own (`merge-terms-k15`).
- Today Ravel's formula ships only the launcher. Grove's formula ships `grove`,
  `grove-llm`, Grove's Ravel policy files, the core skills and the five domain
  packs, at frozen pack commits.
- The source ID `grove-core` becomes `looper`. The migration notes cover a
  configuration that names `grove-core`.
- Include replacement of Gemini CLI in the migration scope. Keep evidence
  of real harness behaviour with the trials that follow this decision.
- Only one installed source may hold the core skills at a time. Otherwise a
  bare name such as `grove` matches two skills.
- Grove's release tasks assume that Grove owns the root of its workspace. That
  no longer holds in `looper/`.
- The unification and the removal of Rhai come later, in one major release,
  in Linkuistics/Ravel#10.

## Evidence for the release decision

**What users have now.** On 17 December 2026 I checked the installed Homebrew
formulae and links on the owner's machine. Ravel 2.0.0 installs `bin/ravel`
and names the shared skill directory in its installation record. Grove
22.15.0 depends on Ravel and supplies `bin/grove`, `bin/grove-llm` and
`libexec/ravel-policy`. The links for `design`, `engineering`, `grove-core`,
`requirements`, `research` and `writing` all point into that Grove installation.
An upgrade has to account for the existing commands and links as well as
imports from the Grove installation.

**What the revised skills need.** The [pack list](../looper/plugins/packs.json)
names five sources beside core. It uses `communication` in place of `writing`
and omits [Process](../skills/process/README.md). Despite the product README's
description of that folder as empty, it holds the skills for decision records,
specs and the glossary. The [dependency rule](../docs/adr/skills-are-layered-by-subject.md#how-a-session-reaches-a-general-skill)
makes those skills required when Grove calls for them. Copying that pack
list alongside the revised core would leave those sessions without their
instructions.

**One installed name crosses packs.** I compared the 42 skill names in
the six Grove sources of this launch with the 55 tracked skill directories
of the product. After both source renames and the original table in
`release-k14`, one old selection had no destination. The
[process pack](../skills/process/README.md#processskills) records the
merge of `design:decision-records` into `process:recording-decisions`.
With that row included, all 42 map to distinct existing destinations.
Two table entries,
`design:visual-design-discussion` and `process:keeping-the-glossary`,
concern users of intermediate checkouts. Neither came from the six
installed sources checked here.

**What must move together.** The owner settled the removal of provider
evidence in `looper-decisions-k100`, question 13. Grove 22.15.0 offers a
review policy that selects a reviewer based on who produced the work.
It requires a creator line that the revised skills no longer write. The
[new policy examples](../looper/assets/ravel-policy/README.md) route a
review by its kind alone. The configuration guide needs the installed
location of those examples before the release.

**The handover on an installed machine.** On 17 December 2026,
`brew unlink --dry-run linkuistics/taps/grove` listed both Grove commands
and exactly the six skill links above. It changed no links. The owner's
mise package list requests both packages. Another user may have Ravel
only as a dependency of Grove. [Homebrew's manual](https://docs.brew.sh/Manpage)
distinguishes unlinking from uninstalling and describes how to mark a
dependency as explicitly requested so that automatic removal spares it.
The [formula lifecycle](https://docs.brew.sh/Deprecating-Disabling-and-Removing)
allows a disabled formula to name a replacement.

**What the checks can establish.** The root `check:pack-form` passed on
17 December 2026 for 55 skills across seven sources. Its controls caught
the deliberate errors. It reads the checkout through a development build.
The root `check` passed too. The launcher ran 943 tests and 539 without
Rhai. The Looper passed its 18 principal checks. The grammar tests
reported five Python deprecation warnings. The pack check created and
removed a temporary tree under `skills/.cache/`. Comparing the entire
working tree before and after the run showed no file changes.

The [installed directory](../launcher/docs/adr/installed-skill-sources-are-the-default.md)
is shared across homes. A temporary home alone cannot isolate the links.
Grove's [formula tests](../looper/docs/RELEASING.md#prerequisites) already
exercise Homebrew in private prefixes. The
[layout experiment](../looper/docs/specs/codex-skill-provisioning.md#the-keg-layout)
explains why one duplicate can leave a whole package unlinked.

**Which tools go with a skill.** The design pack's catalogue crate and
scripts build the catalogue. The skill reads the generated resources
without invoking the crate (`decomposition-design-k59`). Preserve all
runtime resources, links and executable modes in the package. The
[product layout](../docs/adr/the-product-components-are-peers.md#the-skills-directory)
keeps authoring tools with their sources. No separate installation of
the catalogue builder is needed to use this skill.

**The review can continue from the saved record.** On 17 December 2026
I ran the old workspace's `trials:review:check-record` and then its
`review-check-record` with the original comparison digest list. Both
passed the same checks for format, sequence, time order, references and
ending. I compared SHA-256 digests before and after for the Taskfile,
the checker and its wrapper, the response record, the comparison package
manifest and its digest list. All stayed unchanged. The checks exposed
no answers. They establish the saved record's consistency. The operator
still needs the preflight for the whole package and page before resuming.

The [issue](https://github.com/Linkuistics/Ravel/issues/9) names the
operator's instructions. The current checkout has no `.grove/`. Read the
resume instructions at the bookmark in the running log, under
`.grove/22-k22/01-k592/24-ABANDONED-prototype--trial-review-k47.md`.
Use the paused record and original comparison package. Never rebuild it.
The current skill has received name and catalogue reference changes in
`skill-renames-k179`. Keep the frozen trial inputs distinct from what
ships in 2.1.0.

## Decisions (running log)

**Ship the programs and skills together in the next Ravel release.** On
17 December 2026 the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> We should ship these new skills asap, which suggests to me that we ship everything in the next ravel release, nd then remove the grove installation.
<!-- tc: on -->

The next Ravel package includes `ravel`, `grove`, `grove-llm`, Grove's
configuration examples and all seven product skill sources. The owner wants
the new skills to reach installed users promptly. The separate Grove
installation goes away. The commands and `.grove/` keep their names until
issue 10. The upgrade order must account for the files that Grove already
supplies. The question about the experimental design skill remains separate.

**Keep a disabled Grove formula that directs users to Ravel.** The alternative
was to delete the entry from the tap immediately. On 17 December 2026 the
owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> I would keep the disabled entry to keep a useful explanation
<!-- tc: on -->

Disable new Grove installations when the combined Ravel release reaches the
tap. Explain that Ravel now supplies both commands and link to the migration
instructions. Grove 22.15.0 stays the last Grove release. The disabled
entry serves people who follow old instructions. There is no separate
Grove upgrade to publish.

**Release Ravel 2.1.0.** On 17 December 2026 the owner replied:

<!-- tc: off because the owner's words are quoted verbatim -->
> i agree
<!-- tc: on -->

The owner gave no separate restatement. The accepted summary was one Ravel
2.1.0 release for the combined package. Lua configuration and skill support
add features while the launcher keeps the Rhai behaviour of 2.0. Grove
[accepts stable 2.x and refuses 3.x](../looper/docs/specs/harness-selection-and-execution.md#independent-packages).
The package changes still require migration notes. Reserve 3.0 for the
single executable and the removal of Rhai in issue 10.

The [release channels](../launcher/docs/specs/release-channels.md#release-interface)
therefore give 2.1.0 to unversioned `ravel`. Leave the transition formula
`ravel@2` at 2.0.0.

**Switch the installed sources in one step at 2.1.0.** On 17 December 2026
the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> I would switch in one step because the pain is worth the lack of potential confusion and shadowing
<!-- tc: on -->

At the upgrade, expose the seven sources from the same Ravel release as the
commands. Copy each source from `skills/ID/plugins/ID` at that release.
Keep the [installed layout](../launcher/docs/specs/skill-discovery.md#packaging-a-default-source)
with a private copy under `libexec/skill-sources/ID` and one relative link
under `share/ravel/skills/ID`. Leave the live checkout out of the link chain.
Replace `grove-core` with `looper` and `writing` with `communication`. Add
`process` and keep `design`, `engineering`, `requirements` and `research`.
Leave separately packaged sources alone. Keeping a second name for the same
skills would make bare names ambiguous. Users who name a source explicitly
must change their configuration.

Keep Grove's configuration examples together under
`$(brew --prefix ravel)/libexec/ravel-policy`. Users who import a file
from the old Grove installation must change its path. Keep the relative
imports inside the examples intact.

**Ship the design skill as experimental and bring its evaluation here.**
On 17 December 2026 the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> I want to be clear about how the live grove workstream about improving decomposition is handle in this process. I would ship it as experimental, but I'm not sure if we have incorporated it at all in this workstream, and what we need to do once this work has been finished.
<!-- tc: on -->

The [handover](https://github.com/Linkuistics/Ravel/issues/9#issuecomment-7255574981)
and the move on `main` at `50056e43cd9f` confirm that this grove brought
`decomposition-design`, its catalogue, authoring tools and documentation
into the design pack. Include the skill with that pack. A Lua selection
of `design:*` includes it. Describe it as experimental. The trials ran,
the blind review paused in its first sitting and the current guidance has
no completed evaluation. The earlier shorthand "untrialled" obscures that
distinction.

After hearing where the review stopped, the owner added:

<!-- tc: off because the owner's words are quoted verbatim -->
> I would like to include all of that work here so I can remove the grove checkout and the issue 9 workstream
<!-- tc: on -->

This grove takes the remaining work of
[issue 9](https://github.com/Linkuistics/Ravel/issues/9). Preserve the
private evidence and history independently of both Grove directories,
finish the paused blind review, report the results and revise the guidance.
The owner wants to retire the Grove checkout and avoid a separate workstream.
The original closed tree is at the local bookmark
`improve-initial-design-decomposition-skill` (`7942148a17d2`), before the
finish commit removed the tree. The review workspace's `.jj/repo` points
at the main Grove checkout. The saved responses, operator log and original
comparison directory exist on disk. This was a presence check only.

**Limit the history to what completion requires.** The owner clarified:

<!-- tc: off because the owner's words are quoted verbatim -->
> I only want to preserve history that is required to complete the work.
<!-- tc: on -->

Keep only the records, revisions and other inputs needed to resume the
review, verify and report the trials and revise the skill. Establish that
the retained material works independently of the old checkouts. There is
no requirement to carry over Grove's full history or its closed task tree.

**Release 2.1.0 first, then finish the evaluation here.** On 17 December
2026 the owner replied:

<!-- tc: off because the owner's words are quoted verbatim -->
> I agree with your ordering recomendation
<!-- tc: on -->

The owner gave no separate restatement. The accepted order is to publish
Ravel 2.1.0 with `decomposition-design` marked experimental, then finish the
blind review, report the results and revise the guidance in this grove.
Waiting for the review would delay the other skills. A later update can
deliver the revisions. Keep issue 9 open through the 2.1.0 release.

**Keep both local Grove directories through review and reporting.** The
owner replied on 17 December 2026.

<!-- tc: off because the owner's words are quoted verbatim -->
> that suits me
<!-- tc: on -->

The owner gave no separate restatement. Keep the main checkout and its
review workspace as private inputs until the review and report are complete.
Choosing a subset sooner risks losing evidence that reporting needs.
Keep only what the report and remaining work require, verify it with both
old paths unavailable, then retire the two directories. Removing the
installed Grove package at the upgrade is independent of that cleanup.

**Rehearse the upgrade before publication.** On 17 December 2026 the
owner asked for the checks again and replied to the proposal.

<!-- tc: off because the owner's words are quoted verbatim -->
> This sounds good - I agree
<!-- tc: on -->

The owner gave no separate restatement. Exercise the real Homebrew package
in a private prefix. Start fresh, from Ravel 2.0.0 alone, and from Ravel
with Grove 22.15.0. Include the case where Grove brought in Ravel as a
dependency. Interrupt the handover, recover and retry without losing
settings. Leave unrelated sources intact. Run all three installed
commands against disposable settings and stand-in harnesses. Check the
seven sources, imports, Rhai and Lua behaviour, and single hook delivery.
Keep real harness trials separate. The rehearsal uses disposable settings
and no accounts. Leave the owner's installation alone.

**Agreement on the release and the rest of the workstream.** On
17 December 2026 the owner confirmed the whole summary.

<!-- tc: off because the owner's words are quoted verbatim -->
> yes, that is as we previously discussed
<!-- tc: on -->

The owner gave no separate restatement. Publish Ravel 2.1.0 with the three
commands, examples and seven sources together. Keep Rhai. Rehearse the
single switch, including recovery. Migrate the names and imports, verify
Ravel and only then uninstall Grove. Its disabled entry explains the move.
Ship `decomposition-design` as experimental. Finish issue 9 here after
publication, keeping the two private inputs through review and reporting
and proving the necessary evidence works without them before removal.
The agreement sets the scope. The owner still controls publication and
changes to the real installation.

**Migration and handoff.** The combined package has one release owner.
The [product decision](../docs/adr/the-programs-and-skills-ship-together.md)
records why the programs and skills move together. The notes in
`release-k14` cover the package list, active sessions, old registrations,
imports, policy and skill renames, explicit and default sources, the
review wrapper, Lua and Rhai, and replacing Gemini CLI with a tested
route. Show inspection and recovery before discarding the separate
installation. Use no automatic edit of personal settings.

**Placement and review.** The package and its upgrade rehearsal are
siblings because the book needs a working installation and a tested
procedure. The evaluation needs its own brief because the frozen review
rules and private evidence apply only there. The owner's confirmation
settles the requirements. The independent checks that need a fresh
reader concern the built package, the revised configuration skill and
the two evaluation outputs. Their producers insert those reviews where
the next consumer will see the results.
