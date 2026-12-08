# book-k13

## Goal

Revise the Ravel book for the delivered contract. It covers Lua configuration,
the one skill form, skill selection, delivery and the adapters. It also covers
inspection and the migration from Rhai.

## Context

- The book's document contract, `launcher/docs/book/contract.md`.
- The specs `configuration-evaluation` and `skill-discovery`, and the decision
  records that this grove reworked.
- The running log of `pack-shipping-k12`, on packaging and releases.
- The hooks of the skill form, with the event `question`, the blocks and the
  fields `texts` and `afterBlock`. `hook-form-adapters-k81` implemented them,
  and the spec `skill-discovery` states them.

## Done when

- The book teaches the delivered contract to the reader that its contract
  declares.
- Chapter 4 teaches a Lua configuration script. Rhai appears as the 2.x
  transition and its removal in a later major.
- The examples, excerpts and figures that the book's checks cover pass.

## Notes

- Decompose this leaf into the editorial node, as the editorial family
  directs. The later stages follow.
- A change to the book's structure is a change to its contract. The owner
  agrees it first.
