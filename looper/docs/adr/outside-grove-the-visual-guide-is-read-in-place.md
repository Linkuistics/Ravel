# Outside Grove, the visual guide is read in place

`grove-design` owns the generic visual design guide in its
`references/visual-design-discussion.md`: question, abstraction and notation
choice, meaning checks, browser presentation and stable links. A reader outside
a Grove session reaches that file through **`visual-design-discussion`**, a
model-invoked skill in the `grove` plugin that is not a kind. Its body sends the
reader to `../grove-design/references/visual-design-discussion.md`, relative to
its own directory, and loads nothing else. It loads neither `grove-design`, whose
body opens by loading the spine, nor the spine and its bootstrap. The guide's
file, its owner and its place on the `design` kind's loaded path are unchanged.

**The entry is not a kind.** Its directory has no `grove-` prefix, so no leaf
can name it, no prompt spells it, and every kind enumeration passes over it, as
it passes over the spine. It needs no task tree and signals nothing. It carries
none of the guide's content: the guide is one file with one owner, and the entry
is only the route to it.

**The guide reads correctly from either side.** Its opening names its Grove
inputs conditionally. In Grove they are the brief chain and the spine's
question-framing and decision-recording procedures. Outside Grove they are the
requirements and decisions the work already records, with the guide's own
framing: one concrete decision, a recommendation with its trade-off, and the
answer recorded when it settles.

**The path is an admitted exception, bounded by one plugin.** The house rule is
to cross-reference other skills by name, not path, because a skill cannot assume
an install layout. A harness loads a skill by name only by invoking it, and
invoking `grove-design` is what this entry exists to avoid. Siblings in one
plugin are the one layout every shipped install route preserves. The Claude Code
cache holds the whole plugin directory. Codex provisioning links each skill into
a complete plugin snapshot. `plugins/install.sh` links into the checkout. A kind
skill already relies on the same co-presence for its spine
([a skill states what binds when its dependencies are absent](a-skill-states-what-binds-without-its-dependencies.md)).
A path into another plugin stays forbidden. The house rule's owner,
`authoring-conventions`, states this exception and points here. The conformance
runner checks that every sibling path a shipped skill names resolves in the
shipped set, and that check must be seen to fail.

## The trade-off

The entry costs a standing description in every session's context and a public
name that other skills route to. It also constrains installation: any future
install route for the `grove` plugin must keep its skills as siblings. In
exchange, no kind skill changes, the design kind's loaded path stays as the
conformance runner asserts it, and the decomposition method reaches the guide
outside Grove without invoking a session kind.

## Considered options

- **A bypass condition in `grove-design`.** The reader loads the kind skill by
  name and skips the spine when only the guide is wanted. Rejected because it
  still invokes the design kind's skill, which the decomposition method must
  never do outside Grove. It also places a skip ahead of every real design
  session's spine load, where a misread condition costs that session its
  bootstrap. Reopen if harnesses can load one reference of a skill without its
  body, or if the method's ban on invoking a kind outside Grove is withdrawn.
- **Move the guide out of Grove**, for instance into `linkuistics`. Rejected
  because Grove's design kind would then depend on another plugin for its own
  presentation discipline, which marketplace installs cannot guarantee. Reopen
  if the guide stops being part of the design kind's discipline.
- **Move the guide into the entry skill**, with `grove-design` loading it by
  name. Rejected because ownership leaves `grove-design`, and the conformance
  runner's composed loaded path follows files in the kind skill and the spine,
  so it would no longer reach the guide's rows for the design kind without a new
  by-name edge. Reopen if a supported install route breaks the sibling path, or
  if the runner gains by-name skill edges for another reason.
- **A copy or an in-plugin symlink** under the entry's own `references/`.
  Rejected because a copy is a second owner, and a symlink shows the markdown
  sweeps one rule at two paths; whether the Claude Code cache preserves it is
  unverified. Reopen if every install route is shown to preserve an in-plugin
  symlink and the sweeps can treat one file under two names as one.
- **`grove run design`.** Rejected because it invokes the kind, in a confined
  child that cannot hold the caller's discussion.
- **No entry**, leaving the decomposition method's textual view contract to
  stand alone outside Grove. Rejected because the view and process specs call
  for the entry, and this route is small. Reopen if real use shows that design
  work outside Grove never loads the entry, so its standing description buys
  nothing.
