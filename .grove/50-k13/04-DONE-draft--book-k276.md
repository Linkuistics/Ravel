# book-k276

## Goal

Make chapters 5 and 6 usable for a caller who needs to inspect,
preview, run and diagnose a session.

## Context

Compare the command definitions, help and output with the two first
coverage inventories in the document contract. The top-level help and
some discovery text were repaired with chapter 3. Most of the older
lookup entries and runnable examples still describe Rhai.

## Done when

- Run and explain Lua sessions with fake programs. Show inspection,
  preview, warnings before launch, limits of a preview, and how to
  interpret the actual notices, results, refusals and failures.
- Make chapter 6 independently usable for every CLI and configuration
  input and output in scope. Include skill discovery, delivery, all hook
  events, blocks, `texts`, `afterBlock`, handlers, adapter limits, paths
  and the Rhai transition. Check the lifecycle and failure inventory.
- Validate complete examples and check direct entries, including links
  from earlier chapters, against the built book. Leave all checks green.

## Notes

Retain stable reference targets. Hand figure changes to art through the
node brief. The internals and release slices continue the draft.

Checked the caller inputs and outputs against the command definitions,
help, real worker, fake programs and JSON serializers. Checked the
configuration inventory against both language contracts, settings,
adapters, skill discovery and examples. Compared the lifecycle and
failure tables with session execution and result/job completion.
Both chapters keep every original heading. Figure changes are with art.

The final launcher checks passed. The example check ran 27 complete
examples, including all eight in chapter 5, and skipped 91 fragments.
The excerpt check matched 22 excerpts. All 21 figures matched their
sources. The strict STE and break checks passed on each of the eleven
chapters. The release version check and mdBook build passed. The local
HTML check resolved 1,343 links and asset references in those chapters,
including 11 links from chapters 1–4 to chapters 5–6. Checked the
rendered command and hook entries and both configuration anchors.

Before and after SHA-256 lists agreed for all files in launcher/docs,
crates, scripts, target/tools, .cargo and .config, plus Cargo.toml,
Cargo.lock, mise.toml, rust-toolchain.toml, Taskfile.yml, README.md,
CONTEXT.md, release.toml and target/debug/ravel under launcher.
No live account or agent, external link, reader or native x86-64
Linux check was part of this run. The later draft leaves own the
internals and release chapters and the whole-book handoff.

## Decisions (running log)

Move all seven chapter 5 sessions to Lua. Add a caller check with
a fake program and an empty account variable. Compare static inspection,
preview and launch on the same inputs. Keep the chapter 6 Rhai anchors
for the transition. Give Lua its own entries and distinguish the two
notice schemas from the shared failure document. The other draft
leaves precede the stage handoff.

The Lua host call needs ravel.array() for empty args. The unmarked
table gave host_request_invalid before the fake sent INT. The marked
array reached the cancellation branch and returned 130.

Use the output of the built command where the skill specification
and the command differ. With an applied reply hook, preview reported
delivery.hooks[].blocks but no delivery.readRoots. The launch notice
reported event, native and skills without canBlock. The serializers
in preview.rs and skills/delivery.rs agree with those runs. Direct
readers to the record for paths and preview for blocks. Keep the
specification discrepancy visible for reconciliation outside the draft.

The same fake Codex launch failed with session_setup_failed when
TMPDIR was inside the project and passed with /tmp. Preview had
succeeded. Include that difference beside the lookup and example.

Keep the example label and its explanation together in a chapter 6
blockquote. Put the fenced bytes after a blank line. The STE and
break checks treated quoted fences as prose. This layout keeps the
asides distinct and the code readable in the built page.

Use separate entries for the Lua sources, metadata, selection,
delivery, events, handlers, blocks and adapter limits. Keep existing
targets for Rhai callers. State the effect of a hook separately from
the evidence that an adapter can carry it.
