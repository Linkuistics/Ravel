# Rhai reference inventory for the Lua design review

This is the reference inventory of `configuration-contract-k36`. Its subject is
checkout revision `a4d8fb51`, the clean parent of the review change. The reviewed
design is commit `948881274e8d7dd0131382a5d91bbc30640bd3a1`; the intervening
commit records lessons and changes no implementation. Each tracked path whose
name or UTF-8 contents includes `rhai`, without case sensitivity, appears below.
This includes comments, test fixtures and evidence, rather than claiming that
each textual hit is a dependency. The review files themselves are outside the
subject revision. Generated or ignored build output and external installations
are outside this tracked-tree inventory.

The rule under review is in
[`configuration-evaluation`, the configuration languages](../../specs/configuration-evaluation.md#the-configuration-languages).
It is a requirement for the coming implementation, not a description of the
present 2.0.0 source layout. In particular, deleting the present
`src/rhai_worker/` directory would also delete host work that Lua needs.

Groups C and F identify places that the explicit removal list does not name.
The general isolation requirement still covers them. This inventory does not
promote each file into a separate design finding: the planned isolation step
can reconcile their ownership without changing the agreed architecture.

Inspected examples of the coupling include `choice.rs:16–19` and `run.rs:19`,
which import host/runner types from `rhai_worker`; `frame.rs:17` imports the
Rhai-named entry bound. The release manifest and staging loop in
`scripts/release-common.sh:38–56` name `.rhai` files. The formula test in
`scripts/templates/ravel.rb.tmpl:66–116` embeds a Rhai script. Those must move
or become language-neutral during implementation, as the contract requires.

## A. Current worker directory — split before removal

Covered: language-specific source/tests are deleted; generic host, front, runner bridge and heap code must first move out under the shared-language contract.

- `launcher/crates/ravel/src/rhai_worker/bridge.rs`
- `launcher/crates/ravel/src/rhai_worker/callbacks.rs`
- `launcher/crates/ravel/src/rhai_worker/convert.rs`
- `launcher/crates/ravel/src/rhai_worker/discovery.rs`
- `launcher/crates/ravel/src/rhai_worker/engine.rs`
- `launcher/crates/ravel/src/rhai_worker/fixtures.rs`
- `launcher/crates/ravel/src/rhai_worker/front.rs`
- `launcher/crates/ravel/src/rhai_worker/harness.rs`
- `launcher/crates/ravel/src/rhai_worker/heap.rs`
- `launcher/crates/ravel/src/rhai_worker/helpers.rs`
- `launcher/crates/ravel/src/rhai_worker/host.rs`
- `launcher/crates/ravel/src/rhai_worker/locate.rs`
- `launcher/crates/ravel/src/rhai_worker/mod.rs`
- `launcher/crates/ravel/src/rhai_worker/pointer_calls.rs`
- `launcher/crates/ravel/src/rhai_worker/reader.rs`
- `launcher/crates/ravel/src/rhai_worker/resolver.rs`
- `launcher/crates/ravel/src/rhai_worker/role.rs`
- `launcher/crates/ravel/src/rhai_worker/serve.rs`

## B. Explicit Rhai artifacts — covered by the removal list

Covered: Rhai tests, test helpers, examples, upgrade task implementation or Rhai specification.

- `launcher/crates/ravel/examples/harness-table.rhai`
- `launcher/crates/ravel/examples/llm.rhai`
- `launcher/crates/ravel/examples/sample.rhai`
- `launcher/crates/ravel/examples/static.rhai`
- `launcher/crates/ravel/tests/rhai_config.rs`
- `launcher/crates/ravel/tests/rhai_examples.rs`
- `launcher/crates/ravel/tests/rhai_harness_run.rs`
- `launcher/crates/ravel/tests/rhai_helpers.rs`
- `launcher/crates/ravel/tests/rhai_json_check.rs`
- `launcher/crates/ravel/tests/rhai_limits.rs`
- `launcher/crates/ravel/tests/rhai_llm_calls.rs`
- `launcher/crates/ravel/tests/rhai_reads.rs`
- `launcher/crates/ravel/tests/rhai_request.rs`
- `launcher/crates/ravel/tests/rhai_role.rs`
- `launcher/crates/ravel/tests/rhai_settings.rs`
- `launcher/crates/ravel/tests/support/rhai.rs`
- `launcher/docs/specs/rhai-configuration.md`
- `launcher/scripts/rhai-upgrade-proof.sh`

## C. Build/check settings — not expressly included in the removal list

Not explicit: test-group comments and the binary(rhai_request) frame filter are neither Taskfile tasks nor engine source.

Not explicit: [profile.dev.package.rhai] is separate from the dependency pin.

- `launcher/.config/nextest.toml`
- `launcher/Cargo.toml`

## D. Dependency, notice and task declarations — covered

Covered: optional dependency/lock graph, notice entry or Rhai Taskfile tasks. Keep unrelated declarations.

- `launcher/Cargo.lock`
- `launcher/Taskfile.yml`
- `launcher/about.toml`
- `launcher/crates/ravel/Cargo.toml`

## E. Other runtime source and embedded tests — governed by isolation

Covered by the broad isolation rule: replace language-specific names in shared code; move engine-specific parts into the language module. Preserve shared behavior/tests.

- `launcher/crates/ravel/src/authority.rs`
- `launcher/crates/ravel/src/choice.rs`
- `launcher/crates/ravel/src/cli.rs`
- `launcher/crates/ravel/src/config.rs`
- `launcher/crates/ravel/src/environment.rs`
- `launcher/crates/ravel/src/frame.rs`
- `launcher/crates/ravel/src/inputs.rs`
- `launcher/crates/ravel/src/limits.rs`
- `launcher/crates/ravel/src/main.rs`
- `launcher/crates/ravel/src/native_entry_tests.rs`
- `launcher/crates/ravel/src/partial_acquisition_tests.rs`
- `launcher/crates/ravel/src/run.rs`
- `launcher/crates/ravel/src/settings.rs`
- `launcher/crates/ravel/src/worker.rs`
- `launcher/crates/ravel/src/worker/native_tests.rs`
- `launcher/crates/ravel/src/worker_admission_tests.rs`

## F. Mixed/shared tests and fixtures — migrate rather than delete wholesale

Broad isolation rule applies. The removal list does not individually assign these mixed files; retain their shared acceptance coverage and replace Rhai setup where Lua needs it.

- `launcher/crates/ravel/tests/cli.rs`
- `launcher/crates/ravel/tests/config_diagnostics.rs`
- `launcher/crates/ravel/tests/equivalence/fixtures/harness-table.json`
- `launcher/crates/ravel/tests/equivalence/fixtures/sample.json`
- `launcher/crates/ravel/tests/equivalence/fixtures/static.json`
- `launcher/crates/ravel/tests/hostile.rs`
- `launcher/crates/ravel/tests/skills_bounds.rs`
- `launcher/crates/ravel/tests/skills_default.rs`
- `launcher/crates/ravel/tests/skills_launch.rs`
- `launcher/crates/ravel/tests/skills_lifetime.rs`
- `launcher/crates/ravel/tests/support/mod.rs`

## G. Build, release and documentation tooling — governed by isolation/delivery

Covered by the broad source/test/release-script rule and language-neutral example discovery. These files survive; change Rhai assumptions and embedded fixtures before later removal.

- `launcher/crates/ravel/build.rs`
- `launcher/scripts/examples-fixtures/pages/cancel.md`
- `launcher/scripts/examples-fixtures/pages/pass.md`
- `launcher/scripts/examples-fixtures/pages/shapes.md`
- `launcher/scripts/examples.sh`
- `launcher/scripts/examples.test.sh`
- `launcher/scripts/excerpts.test.sh`
- `launcher/scripts/harness-smoke.sh`
- `launcher/scripts/installed-pair-smoke.sh`
- `launcher/scripts/installed-smoke.sh`
- `launcher/scripts/native-linux/Dockerfile`
- `launcher/scripts/native-linux/measure.sh`
- `launcher/scripts/release-archives.test.sh`
- `launcher/scripts/release-build.sh`
- `launcher/scripts/release-common.sh`
- `launcher/scripts/release-formula.test.rb`
- `launcher/scripts/templates/ravel.rb.tmpl`

## H. Grove notes — ephemeral process records

No runtime coupling. The finish session removes the task tree; historical commits remain.

- `.grove/01-DONE-requirements--plan-k1.md`
- `.grove/03-DONE-review-planning--unification-k31.md`
- `.grove/09-DONE-prototype--configuration-experience-k7.md`
- `.grove/10-k8/01-DONE-research-a--lua-runtime-k18.md`
- `.grove/10-k8/02-DONE-design--configuration-contract-k19.md`
- `.grove/10-k8/03-review-design--configuration-contract-k36.md`
- `.grove/10-k8/04-impl--lua-routing-k20.md`
- `.grove/10-k8/05-impl--configuration-parity-k21.md`
- `.grove/10-k8/_lua-configuration.md`
- `.grove/11-k9/03-impl--skill-selection-k24.md`
- `.grove/16-draft--book-k13.md`
- `.grove/_BRIEF.md`

## I. Incidental text match

Not a Rhai reference: the letters occur inside embedded font/image data (rhAi). No change justified.

- `packs/writing/docs/design/technical-communication/events.svg`

## J. Documentation, design views, historical evidence and changelog

Documentation/changelog exception applies. Preserve historical evidence; reconcile live text and links when deleting the Rhai specification. Book revision is already a later leaf.

- `launcher/CHANGELOG.md`
- `launcher/CONTEXT.md`
- `launcher/README.md`
- `launcher/docs/adr/a-configuration-script-asks-a-model-through-a-harness-run.md`
- `launcher/docs/adr/configuration-evaluation-precedes-the-launch.md`
- `launcher/docs/adr/ravel-builds-the-command-line-of-a-supported-harness.md`
- `launcher/docs/adr/skill-preparation-precedes-evaluation.md`
- `launcher/docs/adr/the-configuration-script-uses-lua.md`
- `launcher/docs/adr/the-launched-child-is-a-job.md`
- `launcher/docs/book/contract.md`
- `launcher/docs/book/examples.md`
- `launcher/docs/book/figures.md`
- `launcher/docs/book/src/01-what-ravel-is-for.md`
- `launcher/docs/book/src/02-actors-and-words.md`
- `launcher/docs/book/src/03-a-complete-session.md`
- `launcher/docs/book/src/04-write-a-configuration-script.md`
- `launcher/docs/book/src/05-running-sessions.md`
- `launcher/docs/book/src/06-reference.md`
- `launcher/docs/book/src/07-the-parts-of-ravel.md`
- `launcher/docs/book/src/08-follow-a-session-through-the-code.md`
- `launcher/docs/book/src/09-jobs-signals-and-the-terminal.md`
- `launcher/docs/book/src/10-develop-ravel.md`
- `launcher/docs/book/src/11-deliver-ravel.md`
- `launcher/docs/book/src/figures/evaluation-harness.layout.json`
- `launcher/docs/book/src/figures/evaluation-harness.typ`
- `launcher/docs/book/src/figures/host-bridge.layout.json`
- `launcher/docs/book/src/figures/host-bridge.typ`
- `launcher/docs/book/src/figures/inherited-result-path.layout.json`
- `launcher/docs/book/src/figures/inherited-result-path.typ`
- `launcher/docs/book/src/figures/installed-files.layout.json`
- `launcher/docs/book/src/figures/installed-files.typ`
- `launcher/docs/book/src/figures/process-authority.layout.json`
- `launcher/docs/book/src/figures/process-authority.typ`
- `launcher/docs/book/src/figures/routing-notice.layout.json`
- `launcher/docs/book/src/figures/routing-notice.typ`
- `launcher/docs/book/src/figures/selection-cancellation.layout.json`
- `launcher/docs/book/src/figures/selection-cancellation.typ`
- `launcher/docs/book/src/figures/selection-deadline.layout.json`
- `launcher/docs/book/src/figures/selection-deadline.typ`
- `launcher/docs/book/src/figures/session-authority.layout.json`
- `launcher/docs/book/src/figures/session-authority.typ`
- `launcher/docs/book/src/figures/session-code-path.layout.json`
- `launcher/docs/book/src/figures/session-code-path.typ`
- `launcher/docs/book/src/figures/source-components.layout.json`
- `launcher/docs/book/src/figures/source-components.typ`
- `launcher/docs/book/src/figures/successful-session.layout.json`
- `launcher/docs/book/src/figures/successful-session.typ`
- `launcher/docs/book/ste.md`
- `launcher/docs/component-evidence.md`
- `launcher/docs/design/lua-configuration/README.md`
- `launcher/docs/design/lua-configuration/diagrams.json`
- `launcher/docs/design/lua-configuration/entry-discovery.mmd`
- `launcher/docs/design/lua-configuration/overview.mmd`
- `launcher/docs/design/lua-configuration/removal.mmd`
- `launcher/docs/design/rhai-configuration/README.md`
- `launcher/docs/design/rhai-configuration/diagrams.json`
- `launcher/docs/design/rhai-configuration/entry-precedence.mmd`
- `launcher/docs/design/rhai-configuration/evaluation-sequence.mmd`
- `launcher/docs/design/rhai-configuration/evaluation-states.mmd`
- `launcher/docs/design/rhai-configuration/index.html`
- `launcher/docs/design/rhai-configuration/outcomes.mmd`
- `launcher/docs/design/rhai-configuration/processes.mmd`
- `launcher/docs/design/rhai-configuration/rejected-nested-session.mmd`
- `launcher/docs/design/rhai-configuration/stopping-sequence.mmd`
- `launcher/docs/design/skill-discovery/diagrams.json`
- `launcher/docs/design/skill-discovery/frames.mmd`
- `launcher/docs/design/skill-discovery/preparation.mmd`
- `launcher/docs/documentation-lessons.md`
- `launcher/docs/evidence/develop-ravel-k308/check.log`
- `launcher/docs/evidence/develop-ravel-k308/install.log`
- `launcher/docs/evidence/develop-ravel-k308/release-formula-detail.log`
- `launcher/docs/evidence/develop-ravel-k308/release-smoke.log`
- `launcher/docs/evidence/develop-ravel-k308/smoke.log`
- `launcher/docs/evidence/owner-policy-conversion-k39/README.md`
- `launcher/docs/evidence/owner-policy-conversion-k39/verify.py`
- `launcher/docs/evidence/ravel-book-k311/README.md`
- `launcher/docs/evidence/ravel-book-k311/inputs.json`
- `launcher/docs/evidence/ravel-book-k311/links.json`
- `launcher/docs/evidence/rhai-book-cli-inventory-k125/README.md`
- `launcher/docs/evidence/rhai-book-cli-inventory-k125/checks.log`
- `launcher/docs/evidence/rhai-book-cli-inventory-k125/help.json`
- `launcher/docs/evidence/rhai-book-cli-inventory-k125/subjects-after.sha256`
- `launcher/docs/evidence/rhai-book-cli-inventory-k125/subjects.sha256`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/README.md`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/book.log`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/breaks.log`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/checks.json`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/coverage.json`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/digest-validation.json`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/examples.log`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/excerpts.log`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/inventory.json`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/reconciliation.json`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/reference-validation.json`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/source-scope.json`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/ste.log`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/subjects-after.sha256`
- `launcher/docs/evidence/rhai-book-components-inventory-k128/subjects.sha256`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/README.md`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/book-build.log`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/breaks.log`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/checks.json`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/coverage.json`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/examples.log`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/excerpts.log`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/inventory.json`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/source-scope.json`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/ste.log`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/subjects-after.sha256`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/subjects.list`
- `launcher/docs/evidence/rhai-book-configuration-inventory-k126/subjects.sha256`
- `launcher/docs/evidence/rhai-book-gates-k123/README.md`
- `launcher/docs/evidence/rhai-book-gates-k123/checks.log`
- `launcher/docs/evidence/rhai-book-gates-k123/checks.status`
- `launcher/docs/evidence/rhai-book-gates-k123/comparisons.txt`
- `launcher/docs/evidence/rhai-book-gates-k123/controls.log`
- `launcher/docs/evidence/rhai-book-gates-k123/controls.status`
- `launcher/docs/evidence/rhai-book-gates-k123/inputs-after.sha256`
- `launcher/docs/evidence/rhai-book-gates-k123/inputs-before.sha256`
- `launcher/docs/evidence/rhai-book-gates-k123/subjects-after.txt`
- `launcher/docs/evidence/rhai-book-gates-k123/subjects.txt`
- `launcher/docs/evidence/rhai-book-inventories-k135/README.md`
- `launcher/docs/evidence/rhai-book-inventories-k135/checks.log`
- `launcher/docs/evidence/rhai-book-inventories-k135/controls.log`
- `launcher/docs/evidence/rhai-book-inventories-k135/coverage.json`
- `launcher/docs/evidence/rhai-book-inventories-k135/fenced-blocks.sha256`
- `launcher/docs/evidence/rhai-book-inventories-k135/inventories.json`
- `launcher/docs/evidence/rhai-book-inventories-k135/prior-subjects.log`
- `launcher/docs/evidence/rhai-book-inventories-k135/strict-ste.log`
- `launcher/docs/evidence/rhai-book-inventories-k135/subjects-after.sha256`
- `launcher/docs/evidence/rhai-book-inventories-k135/subjects-before.sha256`
- `launcher/docs/evidence/rhai-book-inventories-k135/subjects-verification.log`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/README.md`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/book.log`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/breaks.log`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/checks.json`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/coverage.json`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/digest-validation.json`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/examples.log`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/excerpts.log`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/inventory.json`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/reconciliation.json`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/reference-validation.json`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/source-scope.json`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/ste.log`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/subjects-after.sha256`
- `launcher/docs/evidence/rhai-book-lifecycle-inventory-k127/subjects.sha256`
- `launcher/docs/evidence/rhai-book-proof-contract-k131/README.md`
- `launcher/docs/evidence/rhai-book-proof-contract-k131/references-after.sha256`
- `launcher/docs/evidence/rhai-book-proof-contract-k131/references-before.sha256`
- `launcher/docs/evidence/rhai-book-proof-k132/README.md`
- `launcher/docs/evidence/rhai-book-proof-k132/book-changes-since-k125.diff`
- `launcher/docs/evidence/rhai-book-proof-k132/checks.log`
- `launcher/docs/evidence/rhai-book-proof-k132/controls.log`
- `launcher/docs/evidence/rhai-book-proof-k132/coverage.json`
- `launcher/docs/evidence/rhai-book-proof-k132/reconciliation.json`
- `launcher/docs/evidence/rhai-book-proof-k132/setup.log`
- `launcher/docs/evidence/rhai-book-proof-k132/subjects-after.sha256`
- `launcher/docs/evidence/rhai-book-proof-k132/subjects-before.sha256`
- `launcher/docs/evidence/rhai-book-proof-k132/subjects-verification.log`
- `launcher/docs/evidence/rhai-book-proof-k136/README.md`
- `launcher/docs/evidence/rhai-book-proof-k136/baseline-reconciliation.json`
- `launcher/docs/evidence/rhai-book-proof-k136/build-final.log`
- `launcher/docs/evidence/rhai-book-proof-k136/changed-subjects.json`
- `launcher/docs/evidence/rhai-book-proof-k136/checks-final.log`
- `launcher/docs/evidence/rhai-book-proof-k136/checks.log`
- `launcher/docs/evidence/rhai-book-proof-k136/closure.md`
- `launcher/docs/evidence/rhai-book-proof-k136/controls.log`
- `launcher/docs/evidence/rhai-book-proof-k136/examples.log`
- `launcher/docs/evidence/rhai-book-proof-k136/external-reconciliation.json`
- `launcher/docs/evidence/rhai-book-proof-k136/fenced-blocks.json`
- `launcher/docs/evidence/rhai-book-proof-k136/figure-detail-surfaces.json`
- `launcher/docs/evidence/rhai-book-proof-k136/figure-observations.json`
- `launcher/docs/evidence/rhai-book-proof-k136/figure-surfaces.json`
- `launcher/docs/evidence/rhai-book-proof-k136/links.json`
- `launcher/docs/evidence/rhai-book-proof-k136/remote-surfaces.json`
- `launcher/docs/evidence/rhai-book-proof-k136/strict-checks.log`
- `launcher/docs/evidence/rhai-book-proof-k136/strict-ste-final.log`
- `launcher/docs/evidence/rhai-book-proof-k136/strict-ste.log`
- `launcher/docs/evidence/rhai-book-proof-k136/subjects-after.sha256`
- `launcher/docs/evidence/rhai-book-proof-k136/subjects-before.sha256`
- `launcher/docs/evidence/rhai-book-proof-k136/subjects-initial.sha256`
- `launcher/docs/evidence/rhai-book-proof-k136/subjects-verification.json`
- `launcher/docs/evidence/rhai-book-proof-k136/supplemental-screenshots.sha256`
- `launcher/docs/evidence/rhai-book-read2-k137/README.md`
- `launcher/docs/evidence/rhai-book-read2-k137/preparation.log`
- `launcher/docs/evidence/rhai-book-read2-k137/subjects-after.sha256`
- `launcher/docs/evidence/rhai-book-read2-k137/subjects-before.sha256`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/README.md`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/book-build.log`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/breaks.log`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/checks.json`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/coverage.json`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/digest-validation.json`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/excerpts.log`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/inventory.json`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/membership-validation.json`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/reconciliation.json`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/reference-validation.json`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/ste.log`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/subjects-after.sha256`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/subjects.sha256`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/task-list.json`
- `launcher/docs/evidence/rhai-book-workflows-inventory-k129/verify.py`
- `launcher/docs/native-entry-development-evidence.md`
- `launcher/docs/research/lua-runtime-a.md`
- `launcher/docs/runtime-evidence.md`
- `launcher/docs/skill-discovery-design-evidence.md`
- `launcher/docs/specs/configuration-evaluation.md`
- `launcher/docs/specs/lua-configuration.md`
- `launcher/docs/specs/release-channels.md`
- `launcher/docs/specs/result-job-completion.md`
- `launcher/docs/specs/session-execution.md`
- `launcher/docs/specs/skill-discovery.md`
