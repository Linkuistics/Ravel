# combined-package-k240

## Goal

Stage and verify the seven product skill sources and Looper policy
examples from one revision. Test them through the real launcher in
a disposable installation. Publish nothing.

## Context

See pack-shipping-k12, the product release decision, the launcher's
skill-discovery spec and the root check:pack-form. The Looper's
plugins/packs.json omits process and its old release uses grove-core.

## Done when

- Stage complete skills/ID/plugins/ID trees and looper/assets/ravel-policy
  with their resources, links and executable modes. Exclude untracked
  caches, authoring tools and private inputs. Verify against the revision.
- Exercise relative aliases under share/ravel/skills to the same keg's
  libexec/skill-sources, default discovery, policy imports and controls
  for a missing source, duplicate core, changed resource and broken link.
- Mark design:decomposition-design experimental in its description,
  inspection and pack README. Prove design:* includes it. Preserve the
  method pending issue 9. Correct the product and pack descriptions.

## Decisions (running log)

The launcher verifies a single executable and rejects extra archive
entries. The Looper has its own release, retry, candidate keg and tests
for a different source set. These need separate sessions. Flat siblings
share the root release contract. This first slice tests the payload
independently. Product archives, retirement of the Grove publication
path and the combined formula each have a working result to verify.
The final producer owns aggregate acceptance and cuts the review before
the rehearsal.

Use the full commit ID and its tracked blobs for the payload. This
keeps the staging and verification inputs fixed across retries, including
a local jj snapshot whose files differ from Git HEAD. Use the seven
source IDs from the product decision. The Looper pack record checks
domain kinds and omits the craft-only process source.

The checkout's .ravel caused project_untrusted in the pack check. Running
the same inspection outside the checkout isolated the cause. Put the
disposable work directory under ~/.cache so the document gate still
checks it and the test grants no project trust. The next failing check
showed the missing experimental label. Only the description changes.

The pack fixture sent the delegate start before opening the turn and
the answer after finishing it. Follow the order in the direct harness
fixture. Keep both reply records and all model and correction checks.

## Verification and handoff

On 19 December 2026 the root `mise exec -- task check` passed on
macOS. The before and after listings from `git ls-tree -r` of the full
jj snapshot matched for every tracked file, including modes and object
IDs. The launcher passed 954 tests and 550 without Rhai. The Looper
passed all 18 principal checks. All seven packs and the regression
runner passed. The grammar core emitted five Python deprecation
warnings. The visualiser passed 45 browser tests.

Repeat the focused checks with `mise exec -- task check:pack-form` and
`mise exec -- task check:release-payload` from the root. The latter uses
a disposable layout and the real development launcher. It discovered
55 skills, selected the experimental method with design:* and ran the
static policy through its sibling import and a stand-in wrapper. The
launcher reported two macOS group stop permission warnings and returned
the expected result with exit zero. See the stop reports in
launcher/docs/specs/result-job-completion.md.

Staging and verification both use the full product commit ID. From the
root, supply an absolute staging directory and the same revision that
builds the binaries.

```sh
mise exec -C launcher -- python3 -I scripts/release-payload.py stage "$revision" "$stage"
mise exec -C launcher -- python3 -I scripts/release-payload.py verify "$revision" "$extracted"
```

Stage creates libexec/skill-sources, libexec/ravel-policy and
share/ravel/skills. They must be absent at entry. Verify owns only
those subtrees. The archive checker still needs to check the rest of
the tree, including extra siblings. The installation record belongs
to the formula. A local round trip through pack_archive and
extract_exactly preserved 2,391 tracked blobs and their modes in an
independent comparison with the revision, plus seven relative aliases.
The controls caught the missing process folder, a second core alias,
a changed design resource, lost execution permission, a broken alias
and a missing policy import. A separate fixture preserved a resource
link and rejected a different revision and redirected staging path.

No target binary archive or Homebrew installation was tested here.
Product-archives-k267 takes the next step. The combined package review
belongs after the formula and recovery work in combined-package-k269.
