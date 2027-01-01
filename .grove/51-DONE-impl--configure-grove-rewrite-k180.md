# configure-grove-rewrite-k180

## Goal

Rewrite `configuring-grove-session-launches` for the release that ships the Lua configuration,
as the owner decided in `looper-decisions-k100`, questions 15 and 16.

## Context

- `skills/looper/docs/semantics/proposals.md`, section "Bring
  `configure-grove` up to date with the launcher's next release".
- The agreed specs `launcher/docs/specs/lua-configuration.md` and
  `launcher/docs/specs/skill-discovery.md`.
- The running log of `pack-shipping-k12` and the tested transition in
  `package-upgrade-k241`.

## Done when

- The skill describes that release. It names the Lua configuration as the
  main language, Rhai as still read, and the refusal `config_conflict`. It
  names the commands `ravel inspect-config` and `ravel preview-session`, and
  the paths that `pack-shipping-k12` settled.
- Exercise the installed examples under
  `$(brew --prefix ravel)/libexec/ravel-policy`. Show how to replace
  imports from the Grove installation, the obsolete review wrapper and
  explicit references to `grove-core` and `writing`. Include the
  `process` dependencies. Distinguish Lua's additive sources from Rhai's
  replacement list. Use only names that the installed release provides.
- Repair the links from `SKILL.md` and `references/policy.md` to
  `looper/docs/USAGE.md`, `looper/docs/specs/codex-skill-provisioning.md`
  and the policy README. They leave the shipped source. Check that a
  reader of the installed skill can follow the rewritten guidance without
  a checkout, including from a captured skill directory. See F3 in
  combined-package-k272.
- The sentence on harness runs takes the owner's approved text, from the
  running log of `looper-decisions-k100`, question 15.
- The routes and remedies agree with `harness-contract-k221` and the
  service trials. Prefer subscription connections. Preserve direct Claude
  Code and Codex routes. An example of a supported route must run the
  selected skills. A reference to a former Gemini CLI route explains how
  its owner migrates it.
- The record of intended semantics of `configuring-grove-session-launches` matches the skill.
- The folder's checks and the root `check` pass.
- As its last act, insert a `review-impl` of its changes before
  `release-k14`. Complete the review and any integration before publication.

## Notes

- `provider-evidence-removal-k177` runs earlier, and it removes the provider
  evidence from `configuring-grove-session-launches` too. This task starts from that text.

## Decisions (running log)

**Installed reader.** Put the route and migration instructions inside the
skill. Resolve the policy examples from the formula prefix. A captured
source has no checkout or stable path back to the installation. Exercise
the documented Lua route in the existing disposable release check and
follow links again from the delivery record. Use offline stand-ins for
both installed Rhai examples. Keep the model comparisons in the existing
reference and preserve the owner's edit and permission rules.

**Examples and verification.** Use the observed OpenCode ChatGPT route
at high effort for one static Lua kind. Keep subscription verification
separate from delivery. The installed policy README also pointed outside
the package and denied inspection. Scope its advice to the example's
language so a reader can follow it after the skill.

**Release test.** Before the rewrite the installed check reached both
Rhai stand-ins and then rejected the link to USAGE.md. Check the actual
delivery record for the bare dependencies and the OpenCode preview for
all seven writing events. A stand-in and a preview give no evidence
of model behaviour or account use.

**Root check repair.** The first root check stopped at the launcher's
isolation check. The 2.0 to 2.1 Homebrew rehearsal added in
package-upgrade-k241 tests the Rhai configuration in every scenario.
Include that test in the Rhai module file list and mark its version-specific
task for removal with the module. Keep the shared fresh installation check,
the isolation scanner and all rehearsal cases unchanged.

**Bare names and configuration data.** The Looper's plugin fallback test
found three qualified names in the Markdown. Keep prose references bare
under the external pack contract. Ship the paired Lua and JSON examples
as files in the skill so the reader and release test can copy the same
configuration without extracting code fences. Only the launcher script
needs qualified identifiers.

## Verification and handoff

The root `mise exec -- task check` passed on revision
`92792ded5cde18a03a3f486360a68db3c505566d`. Before and after the run
I compared the revision, SHA-256 of every tracked regular file, tracked
symlink targets, the candidate archive and the extracted executable.
They matched. The release check verified 2,400 payload entries twice.
The Looper skill folder passed 213 controls, also run separately. The
launcher passed 550 tests without Rhai and 954 with defaults (30 and
49 skipped). The Looper passed all 17 checks, including 1,361 tests
(27 skipped). Ruff and Pyright passed for the changed release check.

I staged the payload under a disposable prefix with the arm64 macOS
2.1.0 executable from the package-upgrade-k241 candidate. Its archive
SHA-256 was `58eb074fa272f8860b8706fc0fb38d6e4246d84d292bdd78550086c759c0612a`.
The installed check discovered 55 skills and exercised both Rhai examples.
I also copied the Lua example into a disposable home, inspected it and
previewed the route. An OpenCode stand-in loaded the generated plugin,
invoked the writing checker at startup and read the named dependencies.
The captured skill matched the installed directory. The preview listed
seven writing events and the question and reply blocks. Scratch changes
that lost process, escaped the source or omitted writing hooks failed
the check.

I exercised the replacement review wrapper with a stand-in. I checked
the refusals for two personal entries, a stale import, inspection of Rhai
and a stale Gemini CLI adapter. Some stand-in runs logged permission
errors on signal 9 during cleanup and returned the expected results.
These checks used no live policy or subscription. They do not establish
service behaviour or repeat the full Homebrew upgrade rehearsal.
