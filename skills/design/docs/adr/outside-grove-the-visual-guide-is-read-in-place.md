# Outside Grove, the visual guide is read in place

`grove-design` owns the generic visual design guide in its
`references/visual-design-discussion.md`. The guide covers the choice of
question, abstraction and notation, the meaning checks, the browser
presentation and the stable links.

A reader outside a Grove session reaches
that file through **`visual-design-discussion`**. That skill is a
model-invoked skill in the `grove` plugin, and it is not a kind. Its body sends
the reader to `../grove-design/references/visual-design-discussion.md`,
relative to its own directory, and it loads nothing else. It loads neither
`grove-design`, whose body opens by loading the spine, nor the spine and its
bootstrap. The guide's file, its owner and its place on the
loaded path of the `design` kind do not change.

**The entry is not a kind.** Its directory has no `grove-` prefix. So no leaf
can name it, no prompt spells it, and every enumeration of kinds passes over
it, as it passes over the spine. It needs no task tree and signals nothing. It
carries none of the guide's content. The guide is one file with one owner, and
the entry is only the route to it.

**The guide reads correctly from either side.** Its opening names its inputs
for each side. In Grove, the inputs are the brief chain and the spine's
procedures for framing a question and recording a decision. Outside Grove, the
inputs are the requirements and decisions that the work already records. The
guide adds its own framing: one concrete decision, a recommendation with its
trade-off, and the answer recorded when it settles.

**The path is an admitted exception, bounded by one plugin.** The house rule
cross-references other skills by name, not by path, because a skill cannot
assume an install layout. A harness loads a skill by name only when it invokes
that skill. This entry exists to avoid an invocation of `grove-design`.
Siblings in one plugin are the one layout that every shipped install route
keeps:

- The Claude Code cache holds the whole plugin directory.
- Codex provisioning links each skill into a complete plugin snapshot.
- `plugins/install.sh` links into the checkout.

A kind skill already relies on the same co-presence for its spine
([a skill states what binds when its dependencies are absent](a-skill-states-what-binds-without-its-dependencies.md)).
A path into another plugin stays forbidden. The owner of the house rule,
`authoring-conventions`, states this exception and points here. The
conformance runner checks that every sibling path that a shipped skill names
resolves in the shipped set. That check must be seen to fail.

## The trade-off

The entry costs a standing description in the context of every session. It
also costs a public name that other skills route to. It constrains
installation too: each future install route for the `grove` plugin must keep
its skills as siblings. In exchange, no kind skill changes. The loaded path of
the design kind stays as the conformance runner asserts it. The decomposition
method reaches the guide outside Grove without an invocation of a session
kind.

## Considered options

- **A bypass condition in `grove-design`.** The reader loads the kind skill by
  name and skips the spine when it wants only the guide. Rejected, because it
  still invokes the design kind's skill. The decomposition method must never
  do that outside Grove. The condition also comes before the spine load of
  every real design session. There, a misread condition costs that session its
  bootstrap. Reopen if harnesses can load one reference of a skill without its
  body. Reopen also if the method withdraws its ban on the invocation of a kind
  outside Grove.
- **Move the guide out of Grove**, for instance into `linkuistics`. Rejected,
  because Grove's design kind would then depend on another plugin for its own
  presentation discipline. Marketplace installs cannot guarantee that plugin.
  Reopen if the guide stops being part of the design kind's discipline.
- **Move the guide into the entry skill**, with `grove-design` loading it by
  name. Rejected, because ownership leaves `grove-design`. The composed loaded
  path of the conformance runner follows files in the kind skill and the spine.
  So without a new edge by name, it would no longer reach the guide's rows for
  the design kind. Reopen if a supported install route breaks the sibling path.
  Reopen also if the runner gains edges by name for another reason.
- **A copy or a symlink inside the plugin**, under the entry's own
  `references/`. Rejected, because a copy is a second owner. A symlink makes
  the Markdown sweeps see one rule at two paths. Nobody has verified whether
  the Claude Code cache keeps it. Reopen if every install route is shown to
  keep a symlink inside the plugin. The sweeps must also treat one file under
  two names as one.
- **`grove run design`.** Rejected, because it invokes the kind, in a confined
  child that cannot hold the caller's discussion.
- **No entry**, so that the textual view contract of the decomposition method
  stands alone outside Grove. Rejected, because the view and process specs call
  for the entry, and this route is small. Reopen if real use shows that design
  work outside Grove never loads the entry, so that its standing description
  buys nothing.
