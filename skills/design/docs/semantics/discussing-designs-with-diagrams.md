# discussing-designs-with-diagrams: intended semantics

This record states what the skill `discussing-designs-with-diagrams` makes an agent
do, what it forbids the agent, and what it leaves the agent free to do. The
agent is any session outside Grove that leads or illustrates a design
discussion with diagrams. A review compares each cleanup of the skill with
this record. A change that would make the record false is substantive, and
the owner decides it.

The skill is the route to a guide that `grove-design` owns. The record of
`grove-design` states the rules of that guide. This record states only the
rules of the route.

Both checkers found no hard finding in the text, so the cleanup
`design-kinds-k105` did not convert it. The cleanup added an opening that
states the purpose first, and explanations of Grove's terms. It changed no
rule.

## Sources

- **The original text.** Commit `50056e43` holds it, at
  `skills/design/plugins/design/skills/visual-design-discussion/SKILL.md`.
  That commit brought the skill back beside `grove-design`. The snapshot
  commit `0a294100` does not hold the skill. No commit changed the file
  between `50056e43` and this cleanup.
- **Grove.** The skill came from the line of Grove's closed workstream, from
  Grove commit `2482666b456`, the last version before its removal. The pack's
  `README.md` names that commit. The text names the design pack where it
  named Grove's `grove` plugin.
- **Upstream.** The skill adapts no upstream prose.
- **Dependencies.** The skill reads
  `../grove-design/references/visual-design-discussion.md`, relative to its
  own directory. The decision record
  `docs/adr/outside-grove-the-visual-guide-is-read-in-place.md` of the design
  folder states why. A conformance test in `skills/scripts/conformance.test.sh`
  checks that the sibling path resolves inside the pack.

## Purpose and when the skill applies

The skill gives work outside a Grove session the visual design guide. The
guide covers the choice of question, abstraction and notation of a diagram.
It also covers the check of what the diagram means, and the presentation at a
stable browser URL.

The description in the front matter names two cases of use. The first is to
lead or illustrate a design discussion with diagrams outside a Grove session.
The second is to choose a notation or a view for a design question with no
task tree.

## What the skill makes the agent do

- The agent reads `../grove-design/references/visual-design-discussion.md`,
  resolved relative to the skill's own directory, and follows it.
- The agent treats that file as the whole guide, with `grove-design` as its
  one owner. The guide's opening says which inputs it takes outside Grove.
- When that file is absent, the agent reports the path that it tried. It
  reports that the installation of the design pack is incomplete. The
  cleanup says that the report goes in the agent's reply, the only place a
  report can go in this case.

## What the skill forbids

- The agent loads neither `grove-design` nor the `grove` skill to reach the
  guide.
- When the file is absent, the agent does not invoke `grove-design` in its
  place.

## What the skill leaves the agent free to do

The skill leaves the agent free in everything that the guide leaves open.

## Reasons that the skill gives

- The skill is not a Grove session kind. It needs no task tree, runs no
  bootstrap and sends no signal at the end of a session.
- `grove-design` and the `grove` skill each open by loading the bootstrap of a
  Grove session. Work outside Grove does not have one.
- An absent guide means an incomplete installation of the design pack.

## Names that changed

- "Signals nothing" became "does not end with the signal that ends a Grove
  session".
- The skill now explains Grove, a kind, the bootstrap and the design pack.
- The first paragraph now states the purpose. The statement that the skill is
  not a kind follows it.

## Open points

- **A discussion with no person present.** `design-changes-k107` added a
  paragraph to the guide for that case. It opens with a `design` session,
  which normally runs with no human present. Its rule depends only on whether
  a person takes part, so it reads as binding outside Grove too. The skill
  does not say so.

## Pinned wording

The folder's conformance manifest pins no rule of this skill. The conformance
test above asserts the sibling path, and the cleanup kept it unchanged.
