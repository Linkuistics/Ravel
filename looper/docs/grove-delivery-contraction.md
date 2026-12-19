# Grove delivery after the Ravel extraction

This record covers the earlier standalone Grove installation. Preserve
its readers and original inputs. For the combined product follow [Ravel
release and recovery](RELEASING.md).


Grove archives contain `bin/grove`, `bin/grove-llm`, `LICENSE`, `README.md`
and the complete readable `assets/ravel-policy` tree installed at
`libexec/ravel-policy`. They also hold core and the five domain packs in
`share/ravel/skills/`, one Ravel source each.

The formula depends on `linkuistics/taps/ravel`. Ravel
provides its own public front, private worker, SDK, examples and runtime notices
from its own prefix and release version. No Ravel Rust library crosses the seam.
Grove launches `ravel` as an ordinary child process. One shared function of
`grove-loop` does it.

## Caller fixtures retained before package removal

| Retired suite/asset | Applicable owner and coverage | Retired behaviour |
|---|---|---|
| worker/grove and tests/grove.rs | assets/ravel-policy/grove.ts, with the ravel_asset_cases measured task/marker/context cases and the creator_lifecycle production/retirement/retry/node-close cases | Embedded module registry/version report and legacy store lookup |
| worker/examples/review, grove-review and tests/review.rs | readable generic/Grove review examples, gateway/provider/evidence/refusal tests and strict type fixtures | Run/catalog lookup and record observations |
| worker/examples/grove-static and tests/examples.rs | readable static example and all-kind literal command tests | Registered embedded Grove specifiers and worker-generated Grove declarations |
| worker/sample and tests/sample.rs | caller sample, with arrangement/modifier/default/all-kind and secondary jj grant tests | init/inspect and old installed sample location |
| tests/choice_file.rs and generic SDK/examples | Independent Ravel choice admission and generic sample/runtime tests. Grove sample choices go through the installed public SDK | Old public verb/config names |
| tests/hostile and process/worker/runtime suites | Independent Ravel runtime/admission/hostile checks and pinned target smoke. Grove command/result/authority and actual caller tests | Persistence/history/observations and obsolete worker probe identities |
| removed_surface old-front helper | Explicit installed_ravel/ravel_path shared helper. The current launch diversity/removal assertions stay | Building an unused old sibling front |

The former package and its build/typecheck/probe/install/compatibility tasks are
removed together. Compiler development dependencies belong to tools/ravel-policy.
Strict checking uses independently installed Ravel declarations. `task check`
resolves Ravel from PATH (GROVE_TEST_RAVEL overrides it) and explicitly runs the installed caller assets.

## Installed archive checks

`task release:smoke` builds fresh Grove archives, admits the public Ravel 0.1.0
archives through the digest/target/exact-layout checks documented in
[ravel-target-inputs.md](ravel-target-inputs.md), and stages the dependency in a
separate prefix. For offline inputs, invoke `scripts/release-smoke.sh --archives
DIR --ravel-archives RAVEL_DIR TARGET...`. Missing or mismatched inputs fail.

Native, floor-container and QEMU routes use the same isolated caller cases.
They check both Grove commands, every caller asset and ordinary imports through
independent Ravel. They also check lifecycle completion after reap, standalone
output publication, direct and symlinked fronts, and distinct project versions. Child
PATH contains selected system tools and Ravel, with no host Bun/Node or dispatch.

The lifecycle fixture supplies a filesystem workspace and a fake session's
teardown marker. It does not test jj commit operations or retire actual work.
Existing Rust jj/lifecycle suites own those behaviours.

QEMU header admission includes every ELF from both projects before registering
the CPU model. Existing glibc and above-CPU-floor controls remain shared with
Ravel's independent target runner. `task release:registration:test ARCHIVES=... RAVEL_ARCHIVES=...` checks real
combined ELF headers and missing/escape controls.

`task release:formula:test ARCHIVE=... RAVEL_1_1_PREFIX=... RAVEL_2_0_PREFIX=... OLD=... TAP=... RAVEL_FORMULA=... RAVEL_ARCHIVE=...`
runs Homebrew itself in a private prefix, with the TypeScript set against the
1.1 build and the Rhai set against the 2.0 build. It compares each keg
source's digest with its plain checkout. It then checks the tap states A to D
with the published Grove keg in `OLD`. Last, it runs the shared directory
seam with Ravel's formula output and the skill formulae of the tap working
copy `TAP`.
Its checksum fixtures are never publishable. The release formula test consumes
installed caller imports and executes Grove's standalone public boundary.

## Live installation boundary

The original installed 22.1.0 Grove/dispatch keg, personal policy and current
ending channel remain preserved. Cargo and direct helpers keep all old/new
authority scrubs. The [legacy transition](legacy-driver-transition.md) supplies
the tested complete-keg upgrade/unlink procedure. The [QEMU floor
route](linux-floor-qemu.md) runs the release smoke in the CentOS userlands. Final independent-delivery acceptance below meets the preparation
contract. Live application and publication remain k13's work.

Historical release notes, declared compatibility/authority fixtures, the original
live-driver contract and broader ownership prose assigned to k12 may retain old
names. Current workspace, archive, build/gate/formula and smoke consumers must
not depend on the removed source tree.

<!-- tc: off because this is dated evidence of the k49 and k51 runs, and stays as measured -->

## Verified contraction boundary — k49

The frozen default `task check` passed all 14 principal checks, 1,378 workspace
nextest cases, nine doctests and six final/all books. Explicit installed command,
resolver and result tests passed all 19 executions; every retained prior gate
identity agrees individually. Only old-package cases were retired. Native Grove
archive consumers and the real private Homebrew install/test passed with Ravel
0.1.0 separately installed. Combined four-ELF registration and missing/escape
controls passed for both Linux targets. Ravel-only target smoke passed every
route with CPU/glibc controls. Missing/tampered independent inputs were refused
before the Grove consumer invoked any archive executable.

At k49, Grove's Linux standalone run failed closed because the CentOS floor
image lacked `/usr/bin/bwrap`. k52 later supplied the real confinement
environment. The withdrawal of confinement then removed that route, as
[its record](confinement-withdrawal-evidence.md#linux-floor-evidence) states.
k49 itself established no Linux standalone pass.
All 15,780 frozen subjects matched individually, and 2,076 protected
installation/config/adjacent-checkout subjects matched k48. Complete measurement,
case comparison, negative controls and coverage limitations are in `target/k49/`.
This evidence precedes its documentation/coordination promotion.

The three tested unreleased 22.1.0 Grove archives have SHA-256:

| Target | SHA-256 |
|---|---|
| aarch64-apple-darwin | `235c80551e16966b3cb241f6be196e8636a1752f6f063e4dcda1345a71d88f8e` |
| aarch64-unknown-linux-gnu | `1b32a89fd83ce63c2681b5d8767cc6f519cc9d237c6e2c5e322b7a10821ee549` |
| x86_64-unknown-linux-gnu | `01129e94afb5e70a1dac01ebfb0c680a04a1fb6006249b3121a86c59ba8808be` |

These are k49's local rehearsal inputs, not publication artifacts. The final
rebuilt inputs appear below. The original installed driver/keg/authority, owner
policy and independent Ravel/tap checkouts remain preserved.

## Complete independent delivery acceptance

Fresh working-copy builds and frozen acceptance on 2026-10-14 meet every
grove-ravel-delivery-k6 preparation criterion. Grove 22.1.0 and public Ravel
0.1.0 run from separate prefixes on macOS arm64, native Linux arm64 and both
pinned QEMU CPU floors. The actual Homebrew install/test passes in a private
prefix. The tested archives remain unreleased; k13 must rebuild the version it
cuts and repeat tagged acceptance before publication.

| Preparation criterion | Evidence and disposition |
|---|---|
| Independent archives and formula | Each exact archive contains the two Grove fronts, LICENSE/README and complete readable caller tree. The real formula installs those assets and depends on linkuistics/taps/ravel. Grove checks Ravel's public 0.1.x CLI independently of its own version. No Ravel front/worker, shared Rust library or equal-version/Cellar assumption is shipped. |
| Package removal and retained callers | Locked Cargo metadata contains the eight intended workspace packages and no dispatch package or external Ravel source dependency. The fixture ownership table above accounts for the removed suites; tools/ravel-policy owns the pinned caller compiler. The normal gate resolves independent installed Ravel and checks its SDK, real worker, readable assets and provenance. |
| Target, manifest and formula acceptance | Fresh three-target manifests, real formula, release-pipeline/order tests, archive admission/refusals and combined four-ELF registration controls pass. Missing and modified Ravel inputs refuse before caller invocation. Native/QEMU lifecycle, standalone publication, imports and direct/symlink fronts pass without host Bun/Node. Both CPU/glibc controls and real filesystem/backend denials pass. |
| Source books and release/install instructions | All six discovered books validate final/all with zero deferred lines. Workspace/package and archive/formula prose agrees with the contracted delivery. RELEASING.md links the current native/QEMU environments and separate dependency contract. Broader glossary/design/ownership reconciliation remains k12's explicitly assigned scope. |
| Remaining names and authority | The whole tracked-text inventory is refreshed; every delivery old-name location is classified below. Observed current, positive, cross-tree and mutation controls support recipe/source-removal claims. Cargo and direct helper scrubs retain both original and new authority exclusions. |
| Original live-driver transition | Fresh complete-keg inventory equals the recorded original. The actual old-front/worker scratch upgrade/unlink rehearsal passes canonical launch, bare legacy exit, old store/reaping, original helper checks and independent nested Ravel isolation. Cleanup protections, collision/ownership refusals, recovery and post-driver cleanup remain specified in legacy-driver-transition.md. Live links and installation are unchanged; k13 applies a fresh plan and preserves it through final finish. |

The full `task check` passes all 18 principal checks, 1,378 workspace nextest
cases, nine doctests and six books. Explicit `task ravel:fixtures
ravel:commands RAVEL=/opt/homebrew/bin/ravel` passes 19 executions. Together with
the gate's nine ignored caller-asset cases, all 15 installed ignored cases pass.
The other 16 ignored identities are self-spawned subprocess roles, exercised
through their nonignored drivers rather than launched without fixture context.
All 1,393 expected unique runtime identities pass and match the preceding
handoffs individually across 1,438 executions. The 42 named installed
target/route/control outcomes likewise match individually.

The complete logs and per-item evidence are under `target/k51/`: build-all.log,
check.log, installed-commands.log, test-list.json, ignored-classification.json,
runtime-outcomes.json, runtime-comparison.json, all-target-smoke.log,
target-outcomes.json, independent-ravel.log, formula.log, target-controls.log,
registration.log, consumer-refusals.json and consumer-missing/changed.log.
archive-records.json retains every archive member's type, mode, size and link
target, with these SHA-256 pins:

| Target | Unreleased Grove archive SHA-256 |
|---|---|
| aarch64-apple-darwin | `0f3a31da5e39bd339f647ce4a073017c354b9a6d29f7c77992ffe0dde144dee2` |
| aarch64-unknown-linux-gnu | `b75e5555b4ad656261407f7d98f0b993a328db55537b6e287d620a72526314b7` |
| x86_64-unknown-linux-gnu | `a978ef6838473f891b68458229eff1cd6739fbd5126f65fc08d2cc8539a4cd31` |

### Preservation and release handoff

`measure.py`, before.json, after.json and digest-comparison.json compare 35,360
named subjects: tracked project/adjacent sources, Taskfile/book inputs, locked
compiler/Cargo dependencies, tools and Zig, all Grove/Ravel archives, floor
sources/backends/QEMU inputs, owner configuration, complete original Grove and
installed Ravel kegs, and shared legacy history. All 35,359 stable subjects
match, with no added/removed subject. The sole changed file is the shared legacy
SQLite database. A read-only immutable audit records a BookScanBuilder session
ending/relaunching at 2026-10-13 14:22:02 UTC during measurement; this session
has no ending observation. Its measured post-run digest remained stable during
that audit. The database was neither written nor restored here.
adjacent-before/after.json also match each checkout state individually.

This evidence and coordination promotion follows the frozen run; it is not
represented as part of that run's unchanged input. The gate uses preserved
Bun 1.4.2 through a temporary child PATH; the host runtime and dependencies
retain their versions. No permanent installation, policy change, publication,
new driver or teardown ran.

Ravel main remains `3916a4a1d17fef925db7e9c730bd4c23d6df3ac8`, tap main
`bd5aa37b721aaff4a72b01fb966785392812b6a8`, and default Grove main
`89f947d5`, each followed by its clean empty change. The original canonical keg
is `/opt/homebrew/Cellar/grove/22.1.0`; recorded inventory and fresh
`target/k51/original-plan/manifest.json` agree entry by entry. The scratch
preparation is evidence, not the live preservation plan. k13 must prepare a
fresh `.jj/legacy-driver-22.1.0` plan, compare it to the recorded inventory,
source its release-env.sh, apply/verify the non-overwriting original dispatch
and helper links, and record its absolute path in the root brief. Re-source
cleanup protections for every release/recovery shell and final finish. Keep
the complete canonical keg, backup, plan and links through the original
driver's last signal. Resume partial releases without a second version cut.

<!-- tc: on -->

### Source surface reconciliation

The inventory extracts every lexical token from the entire jj tracked tree,
including root files and dotfiles. It then classifies each process/router/control/CLI
candidate by file and exact line. Its full lexicon and location records are
`target/k51/lexicon-final.json` and inventory-final.json. After evidence
promotion and retirement, the inventory is refreshed again so that its source
pins name the final tree. It lists binary fixtures separately.

All retained old-name locations in the delivery surfaces have these meanings:

| Surface | Meaning |
|---|---|
| Taskfile and overview caller examples | Grove's local dispatch::ravel module/test selector or generic dispatch vocabulary. |
| Cargo guard and exact source-book ending fragments | Original live-v22 ending guidance and cleared authority. |
| Original-keg transition/rehearsal/tests | Explicit preservation, scratch original-protocol probes, ownership and refusal controls. |
| Installed/floor smoke helpers | Assert that old fronts/host runtimes are absent from child layouts/PATH. |
| release.test.sh and ravel-target-inputs.test.sh | Reject bundled old/new private payloads and mutated ELF registrations. |
| Overview resolver fragments | Reject an old-tool version string and invoke the isolated resolver fixture. |
| Other book dispatch wording | Jj or concept vocabulary, without a process-router dependency. |

`delivery-old-names.txt` records every matching delivery location, not merely a
count. In removal-controls.json, the same `rg --hidden -n` instrument reads
clean on the current manifests/Taskfile/scripts. It reads dirty against
legitimate historical CHANGELOG references and a deliberately wrong recipe,
then clean after the recipe is corrected. The positive current-task search
succeeds, and its impossible mutation fails. The whole-tree inventory keeps
broader k12 prose and historical/coordination material with named ownership.
It does not claim that all old vocabulary is gone.

Graph evidence is Tier 2 at generation `2026-10-13T14:14:53Z`, best effort.
Checked delivery and book scopes report only excluded generated/dependency
state and the QEMU arithmetic line, read directly. The session inspected or
measured these directly: the excluded Cargo guard, the untracked graph metadata
for Cargo.lock/inventory, the generated evidence and the compiler dependency
tree.

Graph call edges around Python read/open include heuristic cross-language
matches. Exact source and executable admission/refusal tests establish the
archive contract. No exhaustive conclusion relies on graph absence. CPU
evidence measures trusted automatic kernel exec under the pinned models. Raw
explicit QEMU invocation and a kernel floor remain outside that claim.
