## Resolving the mandate, and when it does not resolve

Resolve the mandate first. The launch prompt names your leaf by its handle, a
stable name of the form `<slug>-k<key>`. The handle stays the same when the
leaf's file moves in the tree. `grove-llm resolve <handle>` turns the handle
into the leaf's current file path.

**A handle that resolves to nothing, or to a terminal (`DONE` / `ABANDONED`)
leaf, is a stale or hand-edited launch — not work to redo.** A terminal leaf is
one that a session already retired as done or abandoned. Say which of the two
cases you got, in a visible reply to the human. Then end the session with the
launch prompt's force-stop command, and change nothing in the tree. The tree
has already moved past this leaf. To do it again would either duplicate
finished work or invent work that no leaf asks for.

## Walking the brief chain

The brief chain is the list of briefs from the root of the tree down to your
leaf. `grove-llm brief-chain <resolved-path>` lists it. The command walks that
leaf's **ancestor directories**, from the grove root down to the leaf's own
directory. It prints one absolute path of a node file per line, in order from
the root to the leaf. The first path is the root `_BRIEF.md`, and each
ancestor's `_<slug>.md` follows. **Read the paths returned by `brief-chain`.**

It refuses malformed levels by refusing the whole tree read. When the name of
one level breaks the grammar of the tree, the command reads none of the tree.
It names the affected level and the canonical form of its name.

If any tree command reports malformed names or levels, report its refusal
verbatim. Then stop without running either ending command of the launch
prompt. The operator, the person who runs Grove, repairs the tree before a
restart. A session does not repair entries by hand, and it does not bypass the
refusal through another command. `BRIEF-FORMAT.md` owns the grammar of a node
file and the shape of a brief's body.
