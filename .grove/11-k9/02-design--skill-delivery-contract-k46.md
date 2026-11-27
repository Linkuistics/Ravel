# skill-delivery-contract-k46

## Goal

Design how Ravel delivers the selected skills to a harness, and how inspection
shows that delivery. Extend the spec `skill-discovery`, or split a delivery
spec from it, and rework the decision records that delivery changes. The owner
agrees the delivery contract and the inspection commands.

## Context

- `skill-contract-k22` settled the skill form, the identifiers, the selection
  and the boundary. Read its running log, the reworked spec `skill-discovery`
  and the records that it cites.
- The combined survey `launcher/docs/research/harness-delivery.md`. Its
  sections `skill-contract`, the three adapter sections, `skill-selection` and
  `configuration-experience` hold the evidence for delivery.
- The owner's reactions to the inspection mock-ups, in the running log of
  `configuration-experience-k7`. The mock-up file stays outside the
  repository, because it translates the owner's configuration.
- `launcher/docs/specs/lua-configuration.md`, sections "Harness adapters" and
  "Inspection of a Lua configuration".

## Done when

The spec and the decision records settle each design question below.

- Delivery through the prompt to every harness, and native delivery on each
  supported harness. Both cover prompt size, file access and native name
  collisions. Both also cover compaction, delegation and stable content for
  continuations.
- The translation of each hook event of the skill form to each supported
  harness. That includes trust, and each event that has no native counterpart.
- The documented gap per harness, with its explicit alternative or actionable
  refusal.
- The inspection commands: static inspection and evaluated preview. Each shows
  the route, the selected skills, the delivery modes, the limitations and,
  for the preview, the exact prompt. Ordinary logs show no prompt body by
  default.
- The gap that `rhai-isolation-mixed-tests-k45` found. A Lua notice lists the
  arguments of a command route, and `ravel.prompt` marks only the prepared
  prompt. A route that delivers the original prompt copies
  `request.originalPrompt` into `args`, and the notice then holds caller
  bytes. Decide whether the original prompt needs its own marker, or what the
  notice shows instead.

## Notes

- The spec is an agreement point. Record the owner's restatement in the
  running log.
- Prefer a design that needs no change in Grove. Grove has an open workstream.
  If a Grove change is unavoidable, say so, because it causes a Grove release.
- The skill design of both slices is load-bearing, and `plan-k1` judged that
  it earns an independent challenge. Cut one `review-design` sibling as the
  last act. It reviews the whole skill design, from both slices.
- Do not cut implementation leaves. The node already holds them. If the design
  changes their slicing, cut a `planning` leaf instead.
- If this design is too large for one session, decompose it. A natural split
  is delivery first, then inspection.
