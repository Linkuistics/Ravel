<!-- maintaining-the-glossary reference file — the glossary format -->
<!-- Provenance: this file is Grove's CONTEXT-FORMAT.md, moved here from
     Grove's common skill. Its rules named no Grove part, so the move changed
     only this comment and the title. -->
<!-- adapted from mattpocock/skills@b8be62ffacb0118fa3eaa29a0923c87c8c11985c
     by Grove — MIT licensed; see LICENSES/mattpocock-skills.LICENSE.
     Deliberately NOT re-synced to upstream's later trim (which removed the
     example-dialogue, relationships, and flagged-ambiguities rules) — Grove
     kept the richer pre-trim superset. One rule below is a further deliberate
     addition past that pin, from mattpocock/skills@d574778f94cf620fcc8ce741584093bc650a61d3
     (skills/productivity/teach/GLOSSARY-FORMAT.md). *Keeping the language
     sharp* below, and the *Rules* list's "It is a glossary and nothing else"
     bullet, are from the same later pin's
     skills/engineering/domain-modeling/SKILL.md, and reached this file from
     Grove's own `grilling.md`, which bundled that skill and stated the rules a
     second time; the bullet is a paraphrase of grilling.md's sentence rather
     than a quotation of it. grilling.md now ships in the RequirementsSkills
     pack as interview.md. -->

# The glossary format — `CONTEXT.md`

`CONTEXT.md` is the project's glossary. It records the one word that the
project uses for each concept of its domain, with a short definition. This
file tells a session when to write a term into the glossary. It also says how
to test a word before it goes in, and what shape the glossary takes. The last
section covers a repository with more than one glossary.

## Record a term at once, never at the end of the session

Work that spans many sessions fails most often through terminology drift. A
later session has no memory of an earlier one. So it invents a new name for a
term, or it uses the old words with a changed meaning. `CONTEXT.md` defends
against that drift, because each session uses the words that it records. It
works only if a session writes each term down **as the term is resolved**. A
term is resolved when its word and its meaning are settled.

When a term is resolved, write it into `CONTEXT.md` at once. Never batch a
session's terms for the end. If a session resolves a term and does not write it
down, the next session resolves the term again, in a different way. That
difference is the drift itself.

## Keeping the language sharp

The glossary holds the session to its words only under one condition. The
session challenges each word as it is used, before the word goes into the
glossary. Whenever a term is in use, make these three moves:

- **Challenge a term that conflicts with the glossary**, at once. For example:
  "Your glossary defines *cancellation* as X, but you seem to mean Y. Which is
  it?"
- **Propose a precise canonical term for a fuzzy one.** A canonical term is
  the one word that the glossary records for a concept. For example: "You are
  saying *account*. Do you mean the Customer or the User? Those are different
  things."
- **Check a stated behaviour against the code.** When someone states how
  something works, check whether the code agrees. If it does not agree, state
  the contradiction. For example: "Your code cancels entire Orders, but you
  just said that partial cancellation is possible. Which is right?"

## Structure

```md
# {Context Name}

{One or two sentence description of what this context is and why it exists.}

## Language

**Order**:
{A one or two sentence description of the term}
_Avoid_: Purchase, transaction

**Invoice**:
A request for payment sent to a customer after delivery.
_Avoid_: Bill, payment request

**Customer**:
A person or organization that places orders.
_Avoid_: Client, buyer, account
```

## Rules

- **Be opinionated.** When several words exist for the same concept, choose the
  best one. List the others as aliases to avoid.
- **Flag conflicts explicitly.** If a term has more than one meaning in use,
  record it under a heading "Flagged ambiguities", with a clear resolution.
- **Keep definitions tight.** Use one or two sentences at most. Define what the
  term *is*, not what it does.
- **It is a glossary and nothing else.** It holds no implementation detail, no
  design and no scratch notes. `CONTEXT.md` is not a spec. A decision that
  needs a place to live goes in `docs/adr/` or `docs/specs/`.
- **Use the glossary's own terms inside definitions.** Once a term is in the
  glossary, prefer it everywhere, also inside other definitions. That makes
  complex terms easier to understand on a later read.
- **Show relationships.** Put the term names in bold. State the cardinality
  where it is obvious.
- **Include only the terms specific to this project's context.** The context
  is the domain that the glossary describes, such as ordering or billing.
  General programming concepts, such as timeouts, error types and utility
  patterns, do not belong. That holds even when the project uses them a lot.
  Before you add a term, ask whether it is a concept of this domain or a
  general programming concept. Only a concept of this domain belongs, even
  when other projects in the same domain use it too.
- **Group terms under subheadings** when natural groups appear. If all terms
  belong to one cohesive area, a flat list is enough.
- **Write an example dialogue.** It is a conversation between a developer and a
  domain expert. It shows how the terms work together, and it makes clear the
  boundaries between related concepts.

## Single-context and multi-context repos

**A single context (most repos):** one `CONTEXT.md` at the repo root.

**Multiple contexts:** a `CONTEXT-MAP.md` at the repo root lists the contexts,
where they live, and how they relate to each other:

```md
# Context Map

## Contexts

- [Ordering](./src/ordering/CONTEXT.md) — receives and tracks customer orders
- [Billing](./src/billing/CONTEXT.md) — generates invoices and processes payments
- [Fulfillment](./src/fulfillment/CONTEXT.md) — manages warehouse picking and shipping

## Relationships

- **Ordering → Fulfillment**: Ordering emits `OrderPlaced` events; Fulfillment consumes them to start picking
- **Fulfillment → Billing**: Fulfillment emits `ShipmentDispatched` events; Billing consumes them to generate invoices
- **Ordering ↔ Billing**: Shared types for `CustomerId` and `Money`
```

The session works out which structure applies:

- If `CONTEXT-MAP.md` exists, read it to find the contexts.
- If only a root `CONTEXT.md` exists, the repo has a single context.
- If neither exists, create a root `CONTEXT.md` when the first term is
  resolved, and not before.

When several contexts exist, infer which one the current topic relates to. If
that is unclear, ask.
