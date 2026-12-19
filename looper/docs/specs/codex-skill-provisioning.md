# Grove skill delivery

## Ownership

[The product release](../../../docs/adr/the-programs-and-skills-ship-together.md)
installs the three programs and seven skill sources. Ravel captures skills
for each launch. Grove chooses the task and names the required kind skill.
The agent reads that skill. Grove installs none itself.

## Installation and bootstrap

[Install Ravel](../../README.md#install-grove) once. A fresh Grove needs
`looper` for the spine and `requirements` for the first leaf. Domain skills
can call craft skills, including those in `process`. Keep the full product
set available. Follow [the switch procedure](../RELEASING.md#existing-installations)
for the final separate Grove installation. Preserve personal configuration,
legacy guidance and running sessions.

## The keg layout

The [launcher contract](../../../launcher/docs/specs/skill-discovery.md#packaging-a-default-source)
defines the default source layout. Both the archive and the unversioned
Ravel keg contain a real directory `libexec/skill-sources/ID` for each
[product source](../../README.md#skills). Each directory holds the tracked
contents of `skills/ID/plugins/ID` with its modes, links and resources.
Its relative alias `share/ravel/skills/ID` points to
`../../../libexec/skill-sources/ID`. Homebrew exposes the alias under
`$(brew --prefix)/share/ravel/skills`. Capture resolves it to the private
source. Compare its `resourceDigest` with the same source at that revision.
Preserve the launcher installation record, examples, notices and unrelated
sources in the shared prefix.

These facts decide the layout:

- Homebrew initially links an unshared directory as a whole. When a later keg
  needs it, `Keg#resolve_any_conflicts` removes that link and relinks the
  displaced subtree with the `:mkpath` strategy. With real source directories
  under `share`, this descends through every directory and links individual
  files back into the keg. Those file links leave the source boundary, and
  Ravel refuses the whole resolution as `skill_resource_invalid`.
- `Keg#link_dir` handles a symlink as a file, even when it names a directory.
  The formula-owned source symlink therefore stops traversal under both the
  ordinary and conflict-repair strategies. Initially Homebrew may link a parent directory as a whole.
  After a collision, each source remains one entry. The entry links through
  its keg alias to its private payload. No source file
  is expanded into a Homebrew link.
- Two formulae that ship one source ID conflict at that entry. Homebrew then
  unlinks the whole later keg, including its other sources and executables.
  During an upgrade, the earlier keg can also remain unlinked. Resolve the
  ownership conflict and link the intended keg before resuming launches.
  Never use overwrite to conceal a duplicate.
- Homebrew's cleaner sets file modes only under `bin`, `sbin` and `lib`, so a
  keg source keeps the modes of its copy. Its prune step skips `libexec`,
  which holds the payload. The alias under `share` resolves to that payload,
  so pruning preserves it too. A dangling alias is an installation defect.
- Homebrew unlinks the earlier keg before it installs the new one. It links a
  keg, and moves its `opt` link, only after the install and the cleaner. A
  link in the default directory therefore names a complete keg, or nothing
  while an upgrade installs the new keg.
- The marketplace files sit at the keg root, which Homebrew links nowhere. Two
  kegs therefore cannot conflict over one marketplace path.

The linking rules above are in Homebrew 7.0.12 at
[`3ccfa1d07143`, `Keg#resolve_any_conflicts` and `Keg#link_dir`](https://github.com/Homebrew/brew/blob/3ccfa1d07143/Library/Homebrew/keg.rb).
The [two-keg experiment](../homebrew-skill-delivery-evidence.md#directory-link-layout-experiment)
reproduces both the failure and the proposed remedy with Homebrew itself.
**Lifetime.** Ravel copies a keg source into a retained snapshot at each
launch, so a running session never reads a keg. A capture through the default
directory reads one complete keg, or it finds the source absent while an
upgrade installs the new keg. Ravel's specification states what a resolution
then delivers. A capture refuses as `skill_source_changed` while cleanup
removes the earlier keg under it. A rerun captures the new keg.

Each keg version adds at most one snapshot for each source.

The design rejected these layouts:

- **Real source directories under `share`, followed by relinking.** A manual
  relink leaves an extra installation step and can be undone by a later
  formula link. A formula hook that relinks other kegs couples independent
  installations and must discover and repair shared state. The directory
  symlink keeps that knowledge inside the source's own formula.
- **Allow file links anywhere inside the same keg in Ravel.** This changes
  the generic source boundary for a packaging defect. The formula can keep
  an intact source with the existing resolver. A `mac-check` report alone
  also leaves new installations broken. It supplies detection and recovery help.
- **`libexec/skills/<source-id>`, named by `opt` paths in the settings.**
  Homebrew links and prunes nothing there. Each user would still have to write
  the settings, so `brew install` would not be the whole setup.
- **Links in `~/.config/ravel/skills/`.** Ravel refuses a real directory inside
  its configuration directory, and Homebrew's sandbox cannot write a link in
  HOME. A step outside Homebrew would remain.

## Hook adapters

Applying `communication:writing-in-controlled-english` through Lua activates
its declared hooks. Availability alone grants no activation. See [hook
migration](../USAGE.md#usage-hook-adapters) for earlier native registrations.
The historical `writing-hooks` marketplaces belong to Grove 22.15.0. The
`personal` formula owns the separate `guardrail` registration.

## Supported routes

The owner selects delivery through Ravel's configuration and optional settings.
Grove reads neither file. Its version probe decides runtime admission, and its
PATH selection identifies the installed executable.

Use [the launcher specification](../../../launcher/docs/specs/skill-discovery.md)
for Lua selection and applied skills. Schema 2 adds configured sources to
defaults unless explicitly disabled. These routes describe Rhai compatibility.

| Route | Configuration | Settings | Skills |
| --- | --- | --- | --- |
| Directory delivery | `~/.config/ravel/config.rhai`, `SCHEMA_VERSION` 4 | No settings needed for the default skill directory; an optional `skills` object can select sources | Keg sources from the default directory or configured sources |
| Delivery disabled | The same Rhai configuration | `{"skills": {"schemaVersion": 1, "sources": []}}`, with no mandatory file | Existing native guidance, if any; Grove installs none |

Only directory delivery supplies the skills installed by Ravel.
Verify both enabled and disabled delivery against the installed Ravel 2
executable. With delivery enabled, remove native copies from the fixture;
with delivery disabled, verify the unchanged mandate independently.

### Settings and HOME

In Rhai mode Ravel reads `~/.config/ravel/config.rhai` and optional
`~/.config/ravel/settings.json`. The settings can set `timeoutMs`,
`contextBytes`, `configEnv`, `harnesses`, `budgets` and `skills` under Ravel's
public contract. A top-level `sources` key refuses as `settings_invalid`.
Use `skills.sources` to replace default discovery.

The default skill directory belongs to the Ravel installation. A separate
HOME isolates settings and harness configuration, but it does not change that
directory. Grove passes its own HOME to Ravel. A separate HOME also moves
Grove's standalone logs and HOME-based VCS configuration. `end-session` reads
no settings, so a settings change does not invalidate a live ending command.

### Prefix selection

Homebrew installs the public unversioned `ravel` package. Grove resolves it
once from absolute PATH entries, canonicalises the selected executable and
quotes that same path in the prompt's ending commands. Verification must use
the installed executable that the invocation selects.

### Caller assets

Ravel installs readable Rhai assets in `libexec/ravel-policy`, including the sample configuration and the static
example. Each asset targets
Ravel 2 and schema 4. Rhai imports modules by path; Ravel embeds no SDK module.
Grove therefore ships `examples/static.rhai` with its caller assets.

A route of `grove-static.rhai` is a closure. Rhai finds the function of a
closure only while a function of the module that made it runs. A script that
composes these routes therefore selects through `select_route` of
`grove-static.rhai`, not through the starter's own function. Otherwise the
evaluation ends with an error, and nothing launches.

<a id="runtime-parity"></a>

#### Rhai input rules

The sample reads the choice file with a 4,096-byte bound. A larger file ends
evaluation as Ravel's `source_too_large`, exit 3. A catch cannot recover a
breach of a read bound. The jj store path is also a measured read; invalid
UTF-8 refuses as `jj_store_unreadable`. Choice names and the store path use
Rhai's splitting and trimming.

The Rhai sample passes `request.prompt` to each harness. Where the sandbox of a
harness needs explicit directories, the sample adds one read grant for each
`snapshotRoot` in `request.skills`. With delivery disabled, `request.skills` is
`()`, and the sample adds no grant.

Grove's assets route by `request.kind` and read no task file or caller
context. Schema 4 leaves the request fields unchanged. No Grove asset analyses
prompt text. An owner script that analyses the task reads
`request.originalPrompt`, which holds the mandate byte for byte.

The Rhai checks launch the installed assets through public `start-session`
with fake agents. They compare routing choices, harness argument vectors,
delivered context and refusal codes, stages, statuses and remedies. Ravel provides no typechecker or inspection-only launch verb.

Neither Grove nor Ravel installs or converts the owner's configuration.
Setup guidance and formula caveats show `config.rhai` at schema 4.

## Launch and compatibility

Grove passes the ordinary mandate and exact ending commands through the public
session CLI. Ravel may add directory-discovery instructions. Ravel preserves the
caller task and endings intact. The agent discovers and loads the named skill.

The configuration of the owner must pass the intended launch prompt to the
harness. That prompt is `request.prompt`. Grove neither rewrites the
selected command nor repairs a configuration that drops the prompt.

With delivery enabled, Ravel 2.0.0 writes its preamble, a label and one
delimited block. That block holds the bytes of the mandate once, unchanged.
`request.originalPrompt` holds the same bytes, and `request.prompt` holds the
prepared text. With delivery disabled, the two fields are identical. Ravel
recognises no ending command, so each command in the mandate stays exact.

The mandate must qualify its instruction to load the kind skill "first" with
"after any mandatory guidance". Ravel's loading preamble orders mandatory reads
before caller-block actions, subject to higher-priority harness instructions.
The preamble grants configured content no other priority over the caller. A name
with "load", including a plugin-qualified name, does not select a native tool.
With native copies absent, the agent searches the supplied directories for that
name under Ravel's loading contract. Grove neither parses those directories nor
changes the launch's ending instructions.

The required target remains the bare `grove-<kind>` skill. A native namespace
comes from the plugin that actually supplies it. Moving the skill can change
that namespace without changing the kind.

The mandate does not assert that every kind belongs to the `grove` plugin.
It names one target and tells the agent to use that skill's installed
namespace where required, without inventing a qualified alias. This adds no
kind-to-plugin map or lookup to Grove. Each moved pack proves its actual native
spelling and the same bare-name request through directory delivery.

Both lifecycle and standalone callers use that same session boundary. A
standalone runtime-file argument retains its existing meaning. Grove does not
translate skill directories into that argument or expand access itself.

Compatibility covers the public session interface and Rhai caller assets.
Admit stable Ravel 2.x from 2.0.0. Refuse unsupported versions, prereleases,
malformed version output and failed probes. Advertise directory delivery only
with its own acceptance evidence.

Preserve absolute-PATH selection, canonicalisation and refusal without falling
through. The remedy identifies the installed public Ravel 2 executable and
`config.rhai` at schema 4. Grove parses no configuration script, settings
schema, routing notice, failure document or private worker protocol. Context
retains its independent contract.

Grove needs neither `RAVEL_SKILL_DIRECTORIES` nor `ravel skills resolve`. That
variable grants no authority, and Ravel replaces or removes it in each
environment that it builds. Grove's environment scrub therefore gains no name.

| Failure | Remedy |
| --- | --- |
| Missing or incompatible Ravel | Install or upgrade the public `ravel` formula and select stable Ravel 2.x from 2.0.0 on the invocation's PATH. Configure `config.rhai` at schema 4. |
| Configuration does not match the selected Ravel | Preserve Ravel's diagnostic and remedy, including `config_missing`, `unsupported_version` or `settings_invalid`. Repair the Rhai configuration or settings deliberately. Grove rewrites no configuration. |
| Missing named skill | Repair the formula installation or the configured sources. Do not substitute a native installation. |
| Unavailable configured source | Preserve Ravel's source-specific diagnostic. Restore the source or deliberately amend owner configuration. |
| Read access, capture, cache, timeout or limit failure | Preserve Ravel's precise remedy. Do not silently substitute another source or skip guidance. |
| Unsupported delegate access | Report that adapter's limitation before dependent work. Do not imply that prompt text grants filesystem access. |

Prelaunch failures yield no successful session result. Grove keeps its normal
interruption and result interpretation and leaves selected work live. Lifecycle
scaffolding performed before launch is not promised a rollback.

## Existing installations and active readers

Remove automatic native provisioning and its embedded broad snapshot from
Grove's build and startup. Startup and package upgrade leave old native links,
current-snapshot pointers, snapshots, and foreign entries untouched. They do
not adopt, repair, repoint or remove them. Existing native installations remain
usable where their contents and resource paths are still valid.

The user can keep native installations indefinitely. Cleanup, if requested, is
a manual procedure performed by the user after all affected readers and old
provisioning writers stop. Include drivers, lazy link readers, independent
harnesses and detached readers.

A lexical path shape or skill name is insufficient evidence for removal.
Inspect each link and its actual target. Account for aliases and recorded
installation provenance. Preserve uncertain or foreign entries. Only then
remove identified links in the skill directories that no reader, retained link
or retained text needs. A retained link needs every entry that its resolution
passes, including entries reached through intermediate links outside the
searched locations.

A search shows only what it reaches in the searched locations, and it cannot
prove that nothing needs an entry. The cleanup therefore keeps the legacy root,
with its current-snapshot pointer, every snapshot and its lock file. The root is
small, and the duplicate copies that cleanup addresses come from the links.

The [cleanup procedure](../USAGE.md#usage-codex-cleanup) in the
installation guidance supplies these steps, and plugin installation guidance
links to it. The procedure explains how to inspect the legacy pointer and
snapshot layout without treating that layout alone as ownership evidence. This
design introduces no automatic migration or owner-invoked cleanup command.

If both routes supply a skill, native hooks or previously injected guidance may
still run. Directory injection does not suppress them. Document their coexistence
and use isolated native roots when proving Ravel-only delivery.

An explicit native loader or path requested by the user must not be silently
replaced. Ravel's contract distinguishes a concrete loader from a name request.
Under that contract, an absent native match permits a disclosed directory
fallback for the same guidance. This fallback is not permitted when the caller
expressly restricts the load to that mechanism. A concrete path has no
substitute, and other loader failures are reported before dependent work. The
agent, not a Grove lookup protocol, exercises these rules.

Every live session keeps its original ending executable and command. Preserve
its compatible executable/worker pair and any legacy dispatcher resources until
its readers and drivers end. Installing a new version, moving a source or
cleaning native links cannot change a live launch's ending contract.

## Resources and conformance

The [external pack contract](external-pack-contract.md) owns the layout of a
pack, its references between skills, its family skills, its licences and its
conformance. This section keeps what delivery adds to that contract.

Directory delivery preserves the resource layout of each source. The agent
locates another skill through the active delivery route, and it reads that
skill's resources from that skill's directory. It assumes no sibling checkout,
native directory or Grove cache layout.

The [single-owner](../adr/corpus-rules-have-one-owner.md) and
[restatement](../adr/restatement-declares-its-class.md) decisions still govern
normative prose. Conformance checks content over the supplied packs. Neither
executable reads a pack to admit a kind. Ravel delivering readable directories
is not proof that prose references work or that an agent follows them.

The old manual installer no longer interprets `harnesses:`. Verify actual
support before claiming a harness-specific integration works.

## Packaging and rollout

### The pack record and the release

[`plugins/packs.json`](../../plugins/packs.json) is the domain conformance
record for `requirements`, `design`, `engineering`, `research` and
`communication`. The launcher's [payload builder](../../../launcher/scripts/release-payload.py)
owns the release inventory, including `looper` and `process`. Every pack
change goes through [Ravel release and recovery](../RELEASING.md).

### Historical rollout acceptance

Before the cut, a build of Ravel's feature line reported `ravel 1.1.0`, and
Grove admitted that output as 1.x. Acceptance therefore identified each Ravel
build by commit and build identity, not by its version output. Stub
executables proved the admission of `ravel 2.0.0` output before the cut. After
the cut, `grove-ravel-two-pins-k314` repeated the admission and installed
checks against the published archives, pinned by SHA-256. These are historical
subjects and do not require retaining the earlier runtime today.

### The retired marketplace

The old `linkuistics` marketplace delivered native plugins. A refresh
can leave listed installations inactive. Verify replacements before removing
a marketplace, because removal uninstalls its plugins.

## Test seams

- At the root run `task check:pack-form` and `task check:release-payload`.
  In `looper/` run `task check:packs` and `task release:test`.
- In `launcher/` run `task release:test`, `task release:smoke`,
  `task release:formula` and `task release:lifecycle:test` for the product.
  Check the archive, aliases, installation record and policy imports.
- Keep the [legacy compatibility checks](../RELEASING.md#installed-smoke-test)
  on their original inputs. Earlier [delivery evidence](../homebrew-skill-delivery-evidence.md)
  describes the earlier release only.

### Native-only hook acceptance

Use isolated harness state. Check activation and absence of duplicate
events. Preserve any separate native adapter outside the product.

### Shared default directory acceptance

Exercise fresh install, Ravel alone, and upgrade with standalone Grove in
a disposable Homebrew prefix. Test conflict refusal and recovery with a
foreign source. Verify the old and new commands, preservation of other
formulae, missing and duplicate sources, resource changes, broken aliases
and a live reader through its original ending. Unlink and relink without
rewriting another owner's source. Test rollback before allowing cleanup.
