# shared-hook-delivery-k238

## Goal

Demonstrate the shared delivery cases through real launcher commands
with stand-ins for all three adapters. Repair missing behaviour before
the trial driver uses it.

## Context

Use the generated plugin tests of opencode-events-k237 and the direct
adapter tests in launcher/crates/ravel/tests. Apply the skill discovery
specification, especially "Cases of Lua delivery and inspection" and
"One correction per turn". In src/skills/turn.rs the direct adapters
currently take afterBlock from the native flag alone and Claude Code
uses the latest human entry as a boundary. A false flag after a tool
or steering during correction can lose the allowance or earlier text.
The pack-wide check remains with five-harness-packs-k226.

## Done when

- Run the shared cases on all three adapters, with the same applied and
  available skills, real writing rules and off switch, resource, duplicate
  bare names, lost-event and duplicate controls. Keep the generic command
  as a control. Exercise native declarations through the public seam.
- Check the seven payloads, context through tools, turns, compaction and
  delegation, blocks and failure cases. Include earlier text after late
  or cancelled children, steering and queued input during correction, work
  joining during a verdict, recovery and a false stop flag after a tool.
  Keep inspections, permissions, trust and cleanup consistent.
- Run launcher checks offline. Keep any demonstrated vendor limit visible
  and retain the requirement pending an owner decision.
