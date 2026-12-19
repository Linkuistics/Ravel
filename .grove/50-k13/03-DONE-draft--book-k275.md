# book-k275

## Goal

Teach a reader to move from a Gemini CLI entry to a tested OpenCode
route and to choose and deliver skills in chapter 4.

## Context

Use the root brief's trial limits, `launcher/docs/skill-discovery-design-evidence.md`,
the skill discovery spec, the adapter code and the shipped skill sources.
Check agent help for the flags and record the version and date.

## Done when

- Demonstrate the skill form, optional metadata, descriptions, resources,
  project trust, names, selection, empty and missing skills, mandatory
  files and hooks. Explain application versus availability and the
  experimental member of `design:*`.
- Show sign-in, arguments, subscription and charge limits, model choices
  and preflight checks for the routes the book brief requires. Distinguish
  direct Claude Code and Codex from OpenCode. Explain the observed
  limits on hooks, compaction and delegation on each route.
- Validate with fakes, including a decision during evaluation and the
  selected program. Preserve chapter links and run the book checks.

## Notes

Separate sign-in guidance from executable examples. Use no personal
configuration, credentials or live model calls. The unproved routes in
the root brief stay unproved. Continue the same draft stage.

On 19 December 2026 the help checks used OpenCode 2.5.1,
Claude Code 2.1.322 and Codex CLI 0.172.0 with a disposable home.
Separate fakes confirmed the direct Lua arguments. Inspection and
preview of the direct Codex route with hooks showed all five limits
in the chapter. The tests used no account or live model. They do
not establish hook effects, charges or reader comprehension.

The local book build passed. All 26 complete examples, 22 excerpts
and 21 figure comparisons passed. The checker skipped 87 fragments.
The 11 chapters passed strict STE and prose break checks. All 820
local anchor references resolved. The release version line passed.
Digests matched before and after the book checks for the book files,
crates, scripts, tool files, manifests, launcher settings for Cargo,
tool pins, launcher README and glossary, and debug executable.

ShellCheck passed on both scripts. All 43 example controls passed,
including the control that reproduced the cleanup failure. The
launcher test suite passed 954 tests and skipped 49.

## Decisions (running log)

Keep the three Rhai transition examples and their anchors. Add one Lua
review that uses a fake OpenCode for both the menu and the final job.
Use the ChatGPT model and effort from the trial. Test an empty choice,
a missing skill and an unsupported hook beside the successful delivery.
Keep sign-in instructions outside all runnable blocks. The remaining
draft leaves precede the handoff to copy-edit in book-k278.

Use the system temporary directory outside the example tree for the
skill test. Preview showed the private agent option but did not create
its plugin directory. Launch with TMPDIR inside the working directory
gave session_setup_failed. With a separate directory the fake saw
seven Mini arguments for review and five for title. Check that the
agent name matches the private configuration. Keep the live effect of
the hook separate from that check.

The example check reported success but left its sealed snapshot on
disk. Add a checker control for a read-only tree. It failed on the
unchanged checker. Restore write access only on directories inside
the disposable example at cleanup and report any cleanup failure.
