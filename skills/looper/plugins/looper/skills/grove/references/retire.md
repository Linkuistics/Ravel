## Retiring a finished leaf

This file tells a session how to mark finished work and abandoned work in the
task tree. Grove keeps a workstream as a tree of task files under `.grove/`. A
leaf is one task file, and one session does its work. A live leaf still waits
for its session.

A node is a directory of leaves that share a goal, and its
brief, the file `_<slug>.md`, holds the context that they share. The driver is
the `grove` program. It picks the next live leaf and launches its session.

This section covers the common case. When the work of the task is done, retire
the leaf that you just finished. Do it *before* you commit the work. Then the
rename, and everything that the close cascade below writes, go into that one
focused commit. The cascade closes each node that the retirement leaves with no
live leaf, and then each ancestor that is left with none.

To retire the leaf, run `grove-llm leaf-retire <leaf-path>`. The verb marks the
leaf done **in place**: it adds a `DONE` infix to the filename. So
`NN-<session-kind>--<slug>-k<key>.md` becomes
`NN-DONE-<session-kind>--<slug>-k<key>.md`. The infix comes right after the
position, so the kind stays where every reader looks for it. There is no `done/`
directory, and the leaf keeps its position and key in its directory. This step
is mechanical bookkeeping, and you need not ask.

**Retirement touches one filename and nothing else**. Here "retirement" is the
command `leaf-retire`. The whole procedure of this file also names provider
evidence and closes nodes, as the next sections state.

The command leaves the
body of the leaf unchanged, and that includes its `# <slug>-k<key>` header. It
also leaves every sibling and every ancestor unchanged. A review leaf that
waits beside the producer is no exception, because the verb writes nothing into
it. That review reads the committed artifact. It carries one record of how its
producer ran, and you write that line by hand, in the next step.

## Naming your provider evidence on what you finish

A producer is the leaf or node whose artifact a review leaf reviews. The review
leaf names the producer's handle on its `**Reviews:**` line. Provider evidence
is a record of the harness and model provider that ran the producer's session.
An owner's review policy can use it to give the review a different provider.

**The session that finishes a producer names its provider evidence on that producer's
reviews.** You finish your own leaf when you retire it. You finish each node that
your close cascade closes at the last of its four steps (below). For each one,
take the review leaf that you cut. Also take every live review whose
`**Reviews:**` line names that producer. Do this before the commit of the task.

1. Search `.grove/` for the whole handle, because `-k1` is also a prefix of `-k13`.
2. Ignore terminal reviews, which are done or abandoned.
3. Settle exactly one Creator line directly under `**Reviews:**`, and replace
   all earlier Creator lines, as follows.

- **A current Ravel launch with `GROVE_PROVIDER_EVIDENCE`** copies its own
  canonical JSON receipt byte for byte as `**Creator:** recorded <JSON>`. The
  caller's opt-in provenance wrapper puts the receipt in that environment
  variable of the session. The receipt records the owner's policy selection.
  It does not prove which backend ran the work. Check that the receipt meets
  these conditions:
  - schemaVersion is 1.
  - attemptId is a UUID v4.
  - provider, policyVersion and kind are each nonblank and on a single line.
  - taskId is optional.
  - No field is unknown, and no field occurs twice.
  - The receipt has at most 8192 UTF-8 bytes.

  When the caller's `parseEvidence` is available, use it. In a task session,
  check that taskId names your own mandated leaf. A node that you close still
  receives your child's receipt, not an invented node identity.
- **Invalid evidence stops for repair before committing retirement.** Never
  retain an earlier attempt, invent a provider, or fall back to legacy data.
- **Only an explicitly original installed-v22-driver launch** writes
  `**Creator:** run <run-id>`. The prompt of such a launch retains
  `harness-dispatch exit`. Its own environment also has `HARNESS_DISPATCH_RUN_ID`
  set. This is the named legacy exception, and only the original policy and
  store consume it.
- **Without current evidence or that explicit legacy launch**, remove any
  `**Creator:**` line, and write nothing in its place. Earlier lines describe an
  earlier attempt. If review policy needs the provider, the owner must declare
  it.

Take evidence only from your own environment. Do not copy it from another task,
from version history or from a store. Do not write the owner's `declared` form
yourself. Ravel has no run identity, store, record or inspect verb.

New caller-owned review policies refuse a legacy run reference, and their remedy
is a declaration by the owner. They never open that store. A missing or invalid
Creator line causes a refusal until the line is repaired or the provider is
declared. A leaf left live, or a node left open, finishes nothing and writes
nothing. The committed inline receipt pins the finishing attempt for review
retries, even if routing changes.

`task-format.md` owns the body grammar. Grove's `docs/grove-provider-evidence.md`
specifies its caller implementation and its context. The ending command or
channel that the session inherits remains the one in the launch prompt.

**If you cut a review this session, cut it before you retire.** That holds for a
review of your own leaf. It also holds for a review of a node that your
retirement will close. Write its `**Reviews:**` line at the same time, because
the `**Creator:**` line goes under it.

`references/decompose.md` calls the cut
the last act of the session. That means the last act of the work, and the
retirement, the naming of provider evidence and the commit all follow it. A
review that you cut afterwards has no creator, and one placed inside a node you
closed has reopened that node.

## Retiring the last live leaf is still an ordinary retirement

**You do not discover that a grove is finished. The driver does**, and it says
so when it launches a `finish` session. So the retirement of the last live leaf
in the tree is the same filename transition as any other. It is never a cue to
promote artifacts, to remove `.grove/` or to tear anything down. That work
belongs to the one kind chartered for it, and that kind acts on explicit human
confirmation.

## Pruning an abandoned leaf

To prune a leaf is to mark it abandoned, because a human rejected its work.

**An agent never prunes on its own.** A session that runs with no human
present and reaches this point says so. It stops instead of making the call. If
the loop stalls there, the system is working, and the stall is not a fault.

Only on explicit human confirmation, run `grove-llm leaf-prune <path>` to mark
it `ABANDONED` in place. The path can name a leaf or a node. Given a node, the
verb marks every live leaf in the subtree and leaves `DONE` leaves alone. It
refuses the grove root.

A review chain is a producer, its review leaf and, when the review found
something, an integration leaf. When you prune a reviewed producer, any review
leaf beside it stays live and next. It is also uncheckable on purpose, because
nothing was produced for it to read. A chain is a set of flat siblings, not a
node. So no enclosing directory exists that one call could prune. If the human
abandons the whole reviewed path, prune each of its live steps.

Usually there is only one live step. A review leaf exists only when a producer
already decided that a review was required. An integrate leaf exists only when
that review found something.

The finish cycle removes `.grove/`, so the mark records only *that* the path
closed. The durable *why* goes to the **set of decision records (ADRs)**, if
it clears the bar for writing a record. Before you test it against that bar,
load the `recording-decisions` skill. That *why* is what was rejected, why,
and what would reopen it. In the set of records, it is the positive fact that
the abandonment establishes. Otherwise, the mark and the commit message of the
prune are enough.

## When a leaf's place is in doubt, the sentence picks the verb

Work can surface new, or a leaf can already sit in the tree under a doubted
premise. In either case, doubt about whether it still belongs always resolves
to one of three mechanisms that the tree already has:

- **Not now, but still ours** → a **reorder**. The work is good and belongs in
  this tree, but not next. Leave the leaf live, and `leaf-insert` something
  ahead of it, or reorder by hand. Nothing is rejected, and `pick` returns the
  leaf in its turn.
- **Not ours at all** → a **GitHub issue**, not a leaf. File work that belongs
  to a different repo, owner or workstream as an issue. Then drop it, and do
  not grow it into this tree. If it already has a leaf here, file the issue
  first. Then ask the human whether to prune that leaf, as the section on
  pruning directs. The filed issue does not stand in for that confirmation.
- **Considered on its merits and rejected** → a **prune**, above.

A wrong choice among the three corrupts the tree, and each wrong choice
corrupts it in a different way:

- A reorder of a rejected leaf keeps a dead end that reads as *still coming*.
- A prune of a leaf that is not yet due abandons work that nobody rejected.
- A leaf for a concern that is not ours grows the tree with work that this
  grove will never do.

So name which of the three sentences is actually true before reaching for the
CLI.

**There is no fourth state.** A leaf whose place is in doubt gets no status
word, such as `blocked`, `deferred` or `superseded`. Each of these words already
has a place:

- `blocked` is a matter of order, and it is *live* work. The driver launches
  the `finish` session when no live leaf is left. So a `pick` that skipped a
  blocked leaf would launch the finish while work remains.
- `deferred` is a reorder or an issue.
- `superseded` differs only in *reason*. The reason is prose for the set of
  decision records, and never a filename. Before you write it there, load the
  `recording-decisions` skill.

## Closing a node: the four steps

A node is **never marked**. Its done-ness *is* the absence of a live leaf
anywhere in its subtree. So a close is work in the parent chain, not a write to
the node.

**The close asks the human nothing.** It infers done-ness, and it does
not decide it. A node represents a goal that its leaves share, and its brief is
the context that those sessions needed. Every close has the same four steps:

1. **Check** the node's brief `Done when` against what its subtree delivered.
2. If the check fails and you can name the gap, **`leaf-add`** the missing work.
   A failed check names *work*. Before you cut another leaf, apply the
   acceptance connection and the stalled-handoff response of
   `references/decompose.md`. Name the `--kind` of the leaf, because the verb
   requires one and guesses nothing. The node then holds live work, so it
   stays open. Stop the close of this node here, and do not take step 4.
3. If the check fails and you *cannot* name the gap, **escalate**: stop and say
   so. You cannot name it because the residue is a scope judgement, not work.
   That is an ordinary escalation, discretionary and always legitimate, not a
   routine gate.
4. If the check passes, finish the close with these three actions:
   - **Promote** anything still relevant from the brief upward, to the parent
     brief, a decision record or the glossary. Then it stays in the brief chain
     of future siblings. Before you write a decision record, load the
     `recording-decisions` skill. Before you write a term into the glossary,
     load the `keeping-the-glossary` skill.
   - On the node's reviews, **name your provider evidence**, as *Naming your
     provider evidence on what you finish* (above) directs. Here a node you
     close is a producer you finished, so take that section for the node's
     handle.
   - In the commit message, **report** the close by naming the node's
     `<slug>-k<key>` handle, alongside the leaf's own.

   A brief is context, not a task. So it is never marked done, and promotion is
   what a close does with it (`brief-format.md`). The human reviews the close
   after the fact, in the diff. The brief and its now-terminal leaves stay
   exactly where they are (nothing moves).

Retirement is also the moment to **reconcile the set of decision records**
with what the finished work established. Load the `recording-decisions` skill.
Its `decision-record-format.md` carries how a set is reworked and how its
citations are chased.

That may leave the next ancestor with no live leaf either. Then check again and
recurse, until a node still has a live leaf or you reach the grove root. Do it
silently, so that an unattended run crosses a whole chain of closes without
stopping.

Terminal branches stay in the tree, marked in place. They are never removed
while the grove is live. So a recursive view of `.grove/` shows the whole state,
done and abandoned alike. Examples of such a view are `find .grove` and a
tree-style file manager.

The cascade walk and the upward promotion of the brief stay prose on purpose.
Both are judgement steps: does the `Done when` hold, and what survives upward?
Neither has a stable shape of input and output that would justify a verb.
