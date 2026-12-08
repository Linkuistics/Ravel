## Resolving the mandate, and when it does not resolve

Resolve the mandate first. `grove-llm resolve <handle>` turns the stable
`<slug>-k<key>` handle of your mandate into its current file path.

**A handle that resolves to nothing, or to a terminal (`DONE` / `ABANDONED`)
leaf, is a stale or hand-edited launch — not work to redo.** Say which of the two
you got, and stop. The tree has already moved past this leaf. To do it again
would either duplicate finished work or invent work that no leaf asks for.

## Walking the brief chain

`grove-llm brief-chain <resolved-path>` enumerates the ancestor briefs. The verb
walks that leaf's **ancestor directories**, from the grove root down to the
leaf's own directory. It prints one absolute node-file path per line, in order
from the root to the leaf. The first path is the root `_BRIEF.md`, and each
ancestor's `_<slug>.md` follows. **Read the paths returned by `brief-chain`.**
It refuses malformed levels by refusing the whole tree read, and it names the
affected level and the canonical form.

If any tree verb reports malformed names or levels, report its refusal verbatim
and stop without sending an exit signal. The operator repairs the tree before a
restart. A session does not repair entries by hand, and it does not bypass the
refusal through another verb. `BRIEF-FORMAT.md` owns the node-file grammar and
the brief body's shape.
