# grove

<!-- tc: pending because the conversion has not reached this part of the document -->

The grove CLI and methodology. This glossary holds terms specific to this codebase; general programming concepts are excluded by design.

Definitions only. How a seam works belongs to `docs/ARCHITECTURE.md`, the
specs under `docs/specs/` and the walkthrough books under `docs/walkthroughs/`;
this glossary names those seams rather than restating them.

Every term entry carries an explicit `<a id="…"></a>` anchor on the line
**immediately preceding** its heading — the only form `book-validation` counts,
and so the only form a walkthrough book may reserve
(`docs/specs/walkthrough-books.md`, *Anchors are declared, and the declaration is
what is checked*). The scheme, for a term added later: the slug is the entry's
**first** term, lowercased, with runs of non-alphanumerics collapsed to a single
`-` and any parenthetical or `/`-alternate dropped; the heading sits one level
below its container — `###` for a term directly under `## Language`, `####` for a
term inside one of the two grouping headings. Retitle a heading freely and never
rename its anchor: a book reserves the slug, and a rename breaks that book
silently.

## Language

<!-- tc: on -->

<a id="skill-delivery"></a>
### Skill delivery / the retired sweep

Delivery is separate from the named skill. Homebrew installs the skill
sources. Ravel 2.0 injects the paths of the installed sources, and it needs no
settings. The agent discovers and reads the skill that Grove names. Neither
executable resolves a requested skill. The [delivery specification](docs/specs/codex-skill-provisioning.md)
owns the contract and its supported routes.

How the **`grove` plugin** reaches a session: Grove's Homebrew formula carries
core beside the five domain packs. Core holds the spine and the core kind
skills. Ravel reads the keg sources from its default skill directory. No
marketplace lists a pack, and no installer links a skill.

Grove's binary installs no skills. Grove 22.8 and earlier also provisioned
Codex snapshots at startup. Later releases leave that output unchanged.
`${prompt}` names the skill that this session needs ([[Guaranteed core]]).

**What this replaces, and why the arguments are kept.** The binary used to embed
its whole methodology as a `content/` tree. On every invocation, it swept that
tree into the personal global skill directory of **every installed harness**.
It swept into every one, because nothing could trace an opaque launch command
to a single harness. Four terms belonged to that one mechanism, and they
retired with it:

- *Global skill provisioning*: the sweep.
- *Embedded methodology*: the `include_dir!` tree, fixed at build time.
- *Methodology identity*: the content hash of that tree, written as the stamp
  of the directory.
- *Build pairing*: the report that compared that hash with the `grove-llm`
  that the `PATH` of a session resolved.

All four existed to make one mechanism safe. A later Codex snapshot adapter,
removed after Grove 22.8, wrote only Codex links. It did not restore that sweep
or its build-pairing probes.

**The remaining cost.** A harness session that its user opens directly gets no
skills. A source that Homebrew did not install reaches a Ravel launch only
through explicit settings
([delivery decision](docs/adr/homebrew-installs-skills-and-ravel-delivers-them.md)).
Core ships in Grove's keg beside `grove-llm`, so the spine and the helper come
from one release.

Settings that name another core source can still pair a
session with a mismatched verb. Grove states its version and names the skill,
and the session must load it. **The reopen condition is a session that cannot
reach the methodology through its installation or loading route**, as an
observation and not as a suspicion.

_Avoid_: reviving the sweep because a session missed its skill once. That is
the delivery question. A better installation route or a stronger trigger
answers it before a binary that writes into a global directory does.

_Avoid_: **serving the methodology over MCP.** It was rejected where the
registry was removed. It would not remove the delivery machinery, and it would
change only what is served. It also puts a running server between a session
and prose that the session can read from disk.

_Avoid_: a harness registry, in any form. A row in one was only ever *a place
to write files*, never a thing to run. A new harness is therefore
answered by its own route for skill installation, not by a row that Grove
carries.

_Avoid_: naming `start.md`, `retire.md` or `continue.md`. Those launcher
prompts disappeared with their lifecycle verbs. No launcher and no launcher
prose exist anywhere. `content/MANDATE.md` framed the mandate and went with it.
The driver writes the [[Guaranteed core]], in Rust, under a rule.

<!-- tc: pending because the conversion has not reached this part of the document -->

<a id="mandate-slice"></a>
### Mandate slice *(retired)*

A byte-exact projection of one span of `content/` into one session's `${prompt}`
— the grain a 100%-specific mandate was composed out of. **Nothing projects one,
and every piece of machinery that did is deleted**: the methodology reaches a
session as an installed skill it is told to load, and `${prompt}` is the
[[Guaranteed core]] ([[Skill delivery]]). The term is kept as a definition rather
than dropped because three of its arguments outlived it.
_Avoid_: reviving it. The granularity objection to pointing at a location — *a
kind's discipline is one bullet inside a nineteen-bullet section* — was that
record's own stated reopen condition, and the corpus restructure satisfied it: a
kind's discipline is now a whole [[Kind skill]] the driver names, so the session
performs no selection.
_Avoid_: reviving the inline that used to sit in the [[Guaranteed core]]. Two
corpus signal files rode it byte-exact so that a shared text could not become a
paraphrase; `prompt-names-the-kind-k18` removed
the sharing instead — the core states Grove's own signalling contract, and the
ending a kind takes is inline in that kind's `grove-<kind>` skill — so there is
nothing left for a second source to be a copy of.
_Avoid_: reading specificity as removing **every** branch. It removes a branch on
the [[Session kind]] — a fact the driver resolved before the session existed, so
shipping the `if` makes the session re-derive it — which is why the core names
one `grove-<kind>` skill rather than printing a routing table. It cannot
remove a branch on what happened *during* the session, which no driver can
resolve; withholding one of those yields an unasked question rather than a
saving.

<a id="guaranteed-core"></a>
### Guaranteed core / the too-late test

The prompt Grove composes for one selected session: an instruction to load its
[[Kind skill]] by its bare name, the resolved [[Work-item handle]], [[Stated VCS]]
and Grove version, followed by caller-owned ending instructions. The load
instruction also states the outcome when the skill cannot be found or read:
report it, leave the leaf live and run the launch's exact force-stop command.
That rule rides the prompt because the missing skill cannot state it. Grove passes it unchanged
through `ravel start-session --prompt`. The shipped Ravel 1.1 path injects
nothing; the adoption design permits directory hints around intact caller bytes.
`${prompt}` is the
retained name of the former template slot, not an expansion mechanism.

The **too-late test** admits only a sentence whose failure the skill cannot
repair after it loads: a driver-only fact, the instruction to open the skill, or
the mechanism the last action drives. Current prompts name the canonical Ravel
path's `end-session grove-continue` and `end-session grove-force-stop`, with
[[Teardown record]] before continuing a completed finish.
Original live-v22 prompts keep `harness-dispatch exit` and their original
[[Exit signal]] contract. The kind skill decides the ending appropriate to
what happened; the driver states the mechanism before the skill can speak.
Design: [[Skill delivery]] and `docs/ARCHITECTURE.md`, *How the methodology
reaches a session*.
_Avoid_: adding prose because it is important, frequent or short. Those are not
timing tests, and the core is no abridged methodology.
_Avoid_: treating Ravel as a prompt author or interpreter of Grove results.
_Avoid_: reading the 4 KiB assertion as a target budget; it is a growth alarm.

<a id="family-reference-file"></a>
### Family reference file

<!-- tc: on -->

The one file that carries the discipline that a **family** of [[Session kind]]s
shares. The file lives in the pack that ships every kind of the family. In core
it is in the spine's `references/`. In an external pack it is that pack's
[[Family skill]]. A family whose kinds ship in several packs keeps its file in
the spine's `references/`.

In the spine the files are `review.md` for the five `review-*` kinds and
`integrate-review.md` for the five `integrate-review-*` kinds. Core ships one
kind of each family, the steps of `planning`. RequirementsSkills ships
`review-requirements` and `integrate-review-requirements`, and DesignSkills
ships `review-design` and `integrate-review-design`. EngineeringSkills ships
the `review-` and `integrate-review-` kinds of `prototype` and `impl`. The
spine's `SKILL.md` lists only the spine's own family files.

In ResearchSkills the file is the family skill `research-family`, for
`research-a` and `research-b`. In WritingSkills it is the family skill
`editorial-family`, for the four stages of the publishing pipeline.

Each member's [[Kind skill]] directs a load of its family's file **by name**, in
its opening imperative. A directed load is not a selection. A spine family file
is *reachable* from every kind's [[Composed loaded path]]. Only the instruction
to its members to read it makes it a family's file.

<!-- tc: pending because the conversion has not reached this part of the document -->

One file for each family, not one for each kind. The set was recovered from the narrowed marker scopes of
the retired classification rather than invented, and
`plugin-kind-skills-k17` moved the seven single-kind ones **inline** into their
own [[Kind skill]]s, which is where a rule owned by one kind belongs
(`docs/adr/corpus-rules-have-one-owner.md`, rule 2). What is left in the spine
is exactly the case a kind skill cannot own: text that binds several kinds.
_Avoid_: the older name **kind reference file**, and the mapping it named. The
[[Guaranteed core]] used to name a per-kind file by path, through an exhaustive
match over a closed kind set in the driver; `prompt-names-the-kind-k18` deleted
the match, and `open-kind-k20` deleted the set. A kind's family is now read off
its own label, by the skill that already carries the label.
_Avoid_: counting a fourth family for the session ending. That is the
[[Guaranteed core]]'s contract plus one inline table in `grove-finish/SKILL.md` —
a rule one kind owns, not a family.
_Avoid_: one file per kind label. The reviews, the integrations, the research
halves and the editorial stages would each be near-duplicates of one text, and
duplicated prose is the drift risk one level down from the one being removed.

<!-- tc: on -->

<a id="family-skill"></a>
### Family skill

The skill that carries the [[Family reference file]] of a family whose kinds
all ship in one external pack. Its name is `<family>-family`, such as
`research-family` in ResearchSkills and `editorial-family` in WritingSkills. A
family skill is not a kind, because its name has no `grove-` prefix.
`docs/specs/external-pack-contract.md`, "The family procedure", states its
rules.

Each member's [[Kind skill]] loads it by name, after the spine. It is the only
copy of the family file.
_Avoid_: a `grove-` prefix on a family skill. The prefix would add a kind with
no charter that a leaf could launch.
_Avoid_: `disable-model-invocation` on a family skill. On Claude Code that key
stops the model from loading the skill, so the member's directed load fails.

<!-- tc: pending because the conversion has not reached this part of the document -->

<a id="loop-step-reference-file"></a>
### Loop-step reference file

The other species in the spine's `references/`: a file carrying the **universal**
procedures that one step of the loop needs, which no [[Session kind]] selects and
which the spine's `SKILL.md` conditions reach by naming it. The seam is the loop
itself — `bootstrap`, `execute`, `decompose`, `retire`, `commit` — with `grove`
(what a grove is, the durable artifacts, what binds without the cited craft
skills) and `driver` (how a session was launched and picked) either side of it.
Seven, beside the four [[Family reference file]]s. Every file here carries
procedure only, which is what keeps `SKILL.md` a page of conditions rather than
an abridged methodology.
_Avoid_: reading it as a [[Family reference file]]. A family file is reached by
a *kind*, through that kind's own skill; these are reached by the **session**,
when a condition it has just read sends it to one.
_Avoid_: expecting a `finish.md`. The `finish` kind's discipline is inline in
`grove-finish/SKILL.md`, where a rule one kind owns belongs.
_Avoid_: growing the set per rule. It is bounded at roughly ten in the directory,
because a directory a session cannot hold in mind stops being disclosure and
starts being a second corpus to search.

<a id="condition"></a>
### Condition / procedure (the `if` / `then` split)

The split the progressive-disclosure skill is cut along: the spine's `SKILL.md`
states **conditions**, and each names the [[Loop-step reference file]] — or, for
a family, the [[Family reference file]] — its **procedure** lives in. Every rule in the
methodology is a conditional. Its **condition** — *that a situation exists
calling for something other than what this session is doing* — is what a session
has to be **holding**, because it cannot look up a rule it does not know applies.
Its **body** — how to act once that is decided — is a lookup, and a lookup costs
only the reading. Keep the `if`, defer the `then`. The asymmetry is why:
withholding a procedure costs a file read the session knows to make, while
withholding a condition yields an **unasked question** — silent, and grove's
primary failure mode (a session quietly absorbing work that should have been its
own leaf). The same asymmetry chooses what rides the [[Guaranteed core]] one
channel further in, under the sharper too-late test.
**The two are also registers, and that is what governs restatement**: a rule has
one **procedure**-register file and no other, while `SKILL.md`'s relationship to
it is one of **three declared classes** — `own` (`SKILL.md` *is* the canonical
source, for a rule whose whole content is its trigger and which therefore has no
procedure left to defer), `trigger` (one sentence of ≤25 words naming the owner's
path), or `none` (nothing at all, mandatory for a rule bound to one kind or one
family), and two rows may share one sentence only when their situation **and**
their owner file are the same. Which file owns a rule is decided by **when a
session meets it** — the pair `Bound` and `Occasion`, resolved by an ordered
first-match rule — rather than by its topic
(`skills/looper/plugins/looper/conformance/rules.tsv`; ADRs *corpus-rules-have-one-owner* for
the owner function and *restatement-declares-its-class* for the three classes —
two records, because either is reversible without the other).
_Avoid_: a `trigger` that carries a test, a threshold, a branch or steps. That is
a second statement wearing a condition's clothes, and "ADRs are raised sparingly"
— a paraphrase of a three-part AND test — is how the corpus came to state that
test two incompatible ways.
_Avoid_: reading `own` as a licence to keep anything short in `SKILL.md`. It is
the degenerate case of the split, not an exemption from it: the test is that no
procedure remains, which is true of the numbered spine and the bootstrap order and
of almost nothing else.
_Avoid_: mirroring a rule whose condition binds one kind or one family. The driver
resolved the kind before the session existed and named that kind's [[Kind skill]],
which names its [[Family reference file]] in turn, so there is nothing to trigger
the session into.
_Avoid_: classifying by size, or by how often a rule is needed. Frequency is not
the test; whether the session could know to *ask* for it is.
_Avoid_: reading it as a checkable partition. It **was** one: 140 HTML-comment
unit markers recorded which prose was an `if` and which a `then`, a build gate
held them total, and a completeness invariant settled which of them each kind's
mandate carried. That record was scaffolding for the rewrite — exactly the split
a progressive-disclosure skill needs — and was deleted once it had done its work.
What is left is a discipline a reviewer holds, not a grammar a parser enforces;
`SKILL.md`'s line-budget alarms notice the shape going wrong and establish
nothing semantic.
_Avoid_: reading the retired invariant as a promise about **detection**. It
settled which rules a session was handed, and separately that the classification
was checkable — never that a session notices the situation a condition describes.
That noticing was always the session's, and it is the whole of what the delivery
change is judged on.

<a id="spine-skill"></a>
### Spine skill / kind skill / non-kind skill

The species of the methodology's skills, whose source is authoritative
for Homebrew installation and Ravel delivery
([`plugins/CONTEXT.md`](./plugins/CONTEXT.md)
owns that delivery vocabulary). The **spine** is one skill, `grove`,
carrying every rule shared across families — the numbered constraints, the
[[Loop-step reference file]] set, the format documents, and the spine's
*family* files (the five reviews and the five integrations). A
**kind skill** is `grove-<kind>`, carrying inline what that kind alone owns, and
directing a load of a family file **by name** where its family owns the rule.
The third species is the [[Family skill]] of an external pack. It is not a
kind, because its name has no `grove-` prefix. A
kind exists **iff** a skill of that name exists, so nothing enumerates them.
**Nowhere twice** is the property, and it is the same one
[[Condition]] / [[procedure]] already files: the two halves cannot both claim the
family text.
A **non-kind skill** is any other skill that a skill folder ships beside its
kinds. Its directory has no `grove-` prefix, so it is never a kind. It serves
work outside a session's lifecycle. An example is `visual-design-discussion`,
which the design pack ships beside `grove-design`, in `skills/design/`. It
reads `grove-design`'s visual guide in place from outside Grove (the design
pack's decision record
[`outside-grove-the-visual-guide-is-read-in-place`](../skills/design/docs/adr/outside-grove-the-visual-guide-is-read-in-place.md)).
_Avoid_: reading a directed load as a selection. The member's skill names one
file; the session chooses nothing, which is the property the wording micro-test
found load-bearing.
_Avoid_: a manifest of kinds anywhere — in the machinery, in the conformance
runner, or in the spine. Writing one is the signal that the openness has been
lost.
_Avoid_: a `grove-` name for a non-kind skill, or invoking a kind skill from
outside Grove to reach its reference. The prefix is what makes a directory a
kind, and a kind skill's body opens by loading the spine.

<a id="composed-loaded-path"></a>
### Composed loaded path

The [[Loaded path]] read off a *shipped skill set* instead of computed from
`crates/grove-loop/src/prompt.rs`: the closure of every skill-relative file the [[Kind skill]]'s
and the [[Spine skill]]'s `SKILL.md` reach, following what the bytes actually
name. It is what the plugin's conformance runner asserts a behavioural rule is
**present on**, for every kind that binds it — a rule stated but unreachable is
delivered nowhere, and a single-source sweep cannot see that.
_Avoid_: recomputing it from a table of edges. A path computed by a parallel
notion of what a session reads drifts from the real one and then lies, which is
the failure mode the measurement exists to avoid rather than reproduce.

<a id="loaded-path"></a>
### Loaded path

The bytes one session actually **reads** on its normal path for its kind — that
kind's [[Kind skill]], the [[Spine skill]] it is told to load, the
[[Family reference file]] its own skill names if it has one, and whatever a
condition it meets sends it to. It is the unit the corpus is measured and
budgeted in, and it is per-kind: every kind runs its own path through one skill
set.
**It has a static half and a conditional half**, and only the static half is
computable: a kind's own `grove-<kind>/SKILL.md` and the spine's `SKILL.md` are
fixed — the first by the kind's label, the second by the imperative every kind
skill opens with — while everything else is on the path because a condition
fired, the [[Family reference file]] included, since a directed load is still a
sentence a session has to read. That is also what files a rule, though **not by
narrowness alone**: only those two files are ever static, so "the narrowest file
every bound session already opens" would send every every-kind rule to the
spine's `SKILL.md`. What decides is the pair `Bound` and `Occasion` under an ordered
first-match rule (ADR *corpus-rules-have-one-owner*), where `Occasion` is a **set**
of moments so a rule that crosses steps records all of them and the earliest wins.
Reachability is an **edge**, not a loadable file: the triggering file must actually
name the owner's path, and every non-static owner must have at least one sentence
pointing at it. The graph is over **cross-file transitions only** — where the
triggering file *is* the owner, the record is an in-file condition saying which part
of an already-open file applies, and it is no edge at all. So the static half is
what a budget test walks, and the conditional half is what a `load predicate`
column has to state per rule.
_Avoid_: reading "the trigger file is reachable" as "the rule is reachable". A file
that loads while saying nothing about the rule leaves it exactly as deleted as an
unreachable file would, and a loadability-only test certifies that state.
_Avoid_: reading "the triggering file names the path" as sufficient either. A
provenance note, a worked example and a sentence about a file's own history all
carry the path, so the realising sentence must state the **situation** as well —
otherwise the conditional sentence can be deleted, the path re-added elsewhere,
and the reader is told where to go and never when.
_Avoid_: reading a rule triggered from inside its own owner as a self-edge. What is
reached is a **file**, not a rule — once one cross-file edge lands the session
there, every in-file condition is available — so the acyclicity law applies to the
cross-file graph and would otherwise condemn roughly half the inventory.
_Avoid_: treating a rule as reachable because it is in the shipped skill set.
A file no condition names is off every path, which is the failure that left two
`impl` disciplines in a file no `impl` session is routed to — deleted in effect
while sitting in the corpus.
_Avoid_: reading a `docs/` path as reachable. Only `skills/looper/plugins/looper/skills/` is
installed, so a rule relocated to `docs/` is unreachable to every session outside
this repository — deleted rather than rehomed.
_Avoid_: equating it with the size of the corpus. Most of the shipped skill set
is off every normal path, so shrinking a file no session loads
improves no session's path — the two move independently and only one of them is
what a session pays for.
_Avoid_: reading "normal" as "maximum". A [[Loop-step reference file]] is on the
path only once the condition naming it fires, so a session that meets more
conditions legitimately reads more; a budget states the ordinary case and is not
a ceiling on a session that needed a procedure.

<a id="complete-finish-cycle"></a>
### Complete finish cycle

The terminal, whole-grove sequence performed by a generated `finish` [[Leaf]]:
(1) promote durable artifacts from the briefs; (2) delete `.grove/` in a focused
commit whose message names the finish leaf's [[Work-item handle]]; (3) record the
[[Teardown record]] with `grove-llm record-teardown`, then send the [[Exit
signal]]. Only the driver creates that leaf, a
live one is reused rather than duplicated, and it is never retired — its
addition and deletion cancel from the final tree. Teardown requires explicit
human confirmation and is the loop's only routine human gate. Its mechanism is a
plain deletion and one path-scoped commit: Grove takes a commit and implements no
transaction around it, because jj snapshots the working copy before every command
and its operation log is the transaction record. Branch integration and
working-tree removal remain outside Grove.
_Avoid_: describing the finish as merging or deleting anything git-topological — that was the pre-v11 cycle.
_Avoid_: reading task-root absence as proof that a finish succeeded — at a
driver lifecycle transition it is always a fresh-tree fact, so a deletion that
committed before the driver read a [[Teardown record]] starts a *new* grove.
_Avoid_: "an interrupted finish always leaves that leaf live" — a decline leaves
it selectable, and an interruption leaves whatever the operation log holds, which
is the operator's to read with `jj op log` and restore with `jj undo`. Grove runs
no recovery of its own and classifies no interrupted attempt.
_Avoid_: reading teardown as the cycle's only ending. A `finish` session applies
the scope admission test in `grove/references/decompose.md`, like every session:
externalize work that belongs to the agreed outcome and needs another session;
record optional improvements for a later grove or the project's backlog without
adding obligations here. One that externalizes admitted work cannot tear down —
ordinary work is live, so [[Pick]] passes the
sentinel over. Its ending is then a plain **relaunch**: the loop continues into
the new leaf and the sentinel waits. Three endings, distinguished by what the
session *did* — teardown (a [[Teardown record]], stop), reopening (the [[Exit
signal]] alone, relaunch), or declining (no exit signal, stop, leaf still live).

<a id="grove-name"></a>
### Grove name

The working-tree directory's basename — never a branch, a bookmark, or a
canonical layout — resolved from the closest `.jj/` marker walking up. The name
supplies the root brief (`# <name> — brief`) and the harness session name
(`<repo-basename>: <name> grove`), which the methodology has a session derive
for itself; Grove passes no name to the launch.
_Avoid_: "the grove name equals the branch name" — grove reads no branch anywhere.
_Avoid_: describing resolution as consulting `.git` at all. Grove drives jj only
(`docs/adr/jj-is-the-only-lane.md`); a tree with no `.jj/` is refused before any
mutation, and a `.git` beside a `.jj` is jj's business, never grove's.

<a id="meta-grove"></a>
### Meta-grove

A grove whose subject *is* the grove machinery — this repo. The distinguishing
property is not the topic but the **process ancestry**: its build and test
commands run as descendants of the very session driving them, so they inherit
that session's control environment and can act on it. Read it as a
*test-environment* category, not a privilege level: a meta-grove gets no extra
authority, it merely has descendants that can spend the authority the session
already holds (`crates/grove/tests/env_hygiene.rs` exists for exactly this). Its second
distinguishing property is that it edits the very artifacts driving it, across
an install boundary: a meta-grove session runs against the *installed* `grove`
and reads the *installed* skills, so the `grove-llm` verbs and driver behaviour
it commits reach no session in the same loop. The methodology's half of that
boundary is softer since [[Skill delivery]] made the skills files rather than an
embed — a Ravel source that names the working copy captures each edit at the
next launch — but the binary's half is unchanged.
_Avoid_: "nested grove" — that is `grove` launched from inside another grove's session (two drivers, two trees). A meta-grove is one grove whose *code under test* happens to be grove.
During a live v22 cutover, cargo and test-helper guards retain both
`GROVE_SIGNAL_FILE` and standalone's `GROVE_RUN_SIGNAL_FILE` beside the new
original dispatch, current Ravel, provider-evidence and launch-directory names.
_Avoid_: treating a meta-grove as self-hosting in the strong sense — it develops
the next build's methodology while being driven by the last one's.

<a id="loop-control-channel"></a>
### Launch directory (`GROVE_LAUNCH_DIR`)

The collision-resistant per-launch directory Grove allocates in its workspace
control area. Its exact path binds the active [[Session epoch]], so an ordinary
stale descendant cannot act on a later launch. It holds Grove's [[Teardown
record]] and provides Ravel's public `--exit-dir` allocation location. Grove
reads its own record and captured stdout result after reap, then removes the
directory. Foreground lifecycle launch alone grants this ambient authority;
other spawns scrub it.

Original live-v22 sessions also use this directory for the old dispatch ending
report and [[Exit signal]] channel. Current Grove reads no private ending file.
_Avoid_: the retired `GROVE_SIGNAL_FILE` channel watched by Grove itself.
_Avoid_: inferring that missing completion means the loop has already stopped;
an interactive harness can leave the supervisors waiting at its prompt.
_Avoid_: calling this path authentication. Same-user descendants can forge or
discard environment; epoch admission prevents ordinary stale-loop behavior.
_Avoid_: treating redirected tests as proof of the inherited-authority guard;
acceptance must exercise removal of actual ambient controls.

<!-- tc: on -->
<a id="exit-signal"></a>
### Exit signal / session completion

The historical name for the session's completion publication. Current sessions
execute the exact canonical `ravel end-session grove-continue` or
`ravel end-session grove-force-stop` command from their launch prompt. Ravel
finds the enclosing session through inherited context, ends and reaps the
managed group, and returns the opaque argument. Grove supplies both
instructions and result meanings. A completed finish writes its
[[Teardown record]] before it continues. Ravel takes no session identifier or
target path.

<!-- tc: depart synonym-rotation because `start-session` in the _Avoid_ line is the name of a Ravel command, not an action word -->
Only original live-v22 launches use the empty-file signal that
`harness-dispatch exit` creates at `HARNESS_DISPATCH_EXIT_FILE`. Their
installed driver, policy and ending channel remain in force until that driver
ends.
_Avoid_: treating the old empty signal or `grove-llm complete` as a current
Ravel command. Current Ravel has only start-session/end-session.

<a id="run-ending"></a>
### Run ending / returned result

The public completion argument that Ravel returns after managed-process
cleanup. Ravel treats it as opaque, and its caller interprets it.

Grove's lifecycle accepts exactly `grove-continue` and `grove-force-stop`,
after its Ravel job is reaped and epoch admission is invalidated. Driver
interruption precedes all dispositions. A successful force-stop overrides
[[Teardown record]] and exits 1 without completion. Teardown otherwise
precedes the status and continuation checks.

Missing or unsupported results stop. Natural process exit supplies no
completion acknowledgement. Standalone currently requires continuation before
it checks outputs. Contract: `docs/specs/harness-selection-and-execution.md`.

Original live-v22 dispatch instead reports an exit-signal, harness-exit or
cancellation ending through its old report protocol. That historical
observation is neither a Ravel result nor a persistent Ravel record.
_Avoid_: assigning continue/finish/force-stop meaning inside Ravel. Grove owns
those conventions.

<a id="teardown-record"></a>
### Teardown record

Grove's record, in the [[Launch directory]], that the finish session tore the
grove down. `grove-llm record-teardown` writes it once `.grove/` is gone and
before the session's final [[Exit signal]]. The driver reads it after it reaps
the launch.

It finishes the loop unless driver interruption or a successful
explicit force-stop takes precedence. Force-stop does not restore the removed
tree.
_Avoid_: a tombstone. It is read only by the driver that launched the session,
and a replacement driver removes an abandoned one unread.

<!-- tc: pending because the conversion has not reached this part of the document -->
<a id="root-init"></a>
### root-init / fresh-grove start

The mechanical first step of bare `grove` when the provided working tree has no
`.grove/`: before launching any agent the driver creates `.grove/`, the root
`_BRIEF.md` stub and `01-requirements--plan-k1.md`, then runs the ordinary authoritative [[Pick]] and launches that requirements
leaf through [[Kind routing]]. There is no special rootless session —
every session owns a real selected leaf, and a grove begins with requirements
gathering by construction.
_Avoid_: "the bootstrap leaf is planning" — that was the pre-taxonomy answer, and it survives only by marking `planning` HITL again. The bootstrap session may still *cut* leaves (the requirements/design/planning fusion a small workstream is allowed); the label names the discipline that always applies.
_Avoid_: asking the first agent to run `grove-llm root-init`; the driver creates
the leaf it must select before the agent exists.

<a id="bootstrap"></a>
### Bootstrap

The per-session context-loading step of the grove loop: read the glossary, the ancestor [[Node file]] chain, the cited ADRs, and the task file. Read-only — no script must succeed before work begins. Not to be confused with [[root-init]] (the one-time scaffolding of a *new* grove's tree); bootstrap reads an existing tree, fresh-grove start creates one.

<a id="task-commit-boundary"></a>
### Task commit boundary / sealing

Where one session's focused commit closes. That commit covers the session's
whole task — the artifact, whatever the grow verbs wrote, the [[DONE infix]]
rename, and whatever the parent-chain close promoted or added — and names it by
the [[Work-item handle]], each closed node's alongside the leaf's. Everything in
that list is written by **Retire**, so **Retire precedes Commit** as a loop step
order, not merely as advice. The working copy is itself a commit, so **sealing**
with `jj new`, once the rename has landed, is what leaves the next session its
own empty change.
_Avoid_: reading `jj describe` as the boundary — it records the task but leaves
`@` open, so the next session's first edit is snapshotted into this task's change,
and a file both tasks touched cannot be separated afterwards by
`jj split <fileset>`.
_Avoid_: the **Commit → Retire** order any prose or diagram may still show. It is
the exact cross-task contamination sealing exists to stop.

<a id="driver-lease"></a>
### Driver lease

The exclusive, process-scoped ownership of one working tree by one bare `grove`
driver: a nonblocking advisory lock on a control file in that exact workspace's
VCS-administration area, held with the open working-tree root through the whole
loop. Kernel release on return, panic, or process death makes restart ordinary
continuation while the task tree still exists; leftover bytes and PIDs carry no
ownership. See ADR *one-live-driver-per-working-tree*.
Acquisition is the one chokepoint every tree-creating and tree-driving path
passes through.
_Avoid_: the [[Tree access lock]] — that shorter guard serializes one tree observation or mutation and must be released before foreground launch. A driver lease serializes the loop lifetime and lives on a separate control file in the VCS administration area.
_Avoid_: waiting for a contended driver lease — a second driver would issue duplicate mandates, so it is refused immediately rather than queued as an ordinary tree operation.

<a id="session-epoch"></a>
### Session epoch

The ephemeral launch-generation binding between one live [[Driver lease]], one
working-tree identity, and one collision-resistant [[Launch directory]]
path, rewritten by the driver around every spawn. An ambient `grove-llm` tree
command must match the live record before it may touch the tree, so a stale
session cannot act on the current launch; it is workflow consistency among
cooperating processes, not authentication, and it does not prevent direct file
edits, commits, or forged writes to a launch directory. See ADR
*one-live-driver-per-working-tree*.
_Avoid_: a durable **grove generation** in `.grove/` or in a [[Work-item handle]]. Epoch rotation is stronger and catches stale sessions between every launch as well as after finish plus root recreation; stable handles remain identities within one task tree.
_Avoid_: inferring authority from the existence or bytes of a control file. The live kernel locks bind the record; unlocked leftovers mean nothing.

<a id="tree-lifetime"></a>
### Tree lifetime

The identity of one task-root directory, within which [[Permanent key]]s name
items; replacing that directory begins a different lifetime even at the same
path with the same keys. See [item-status](docs/specs/item-status.md).
_Avoid_: a persisted grove generation, or the lifetime of the working-tree root.

<a id="session-witness"></a>
### Session witness

The ephemeral observation evidence that one live [[Driver lease]] successfully
launched a particular mandate and has not yet reaped it. It grants no [[Session
epoch]] admission. A private file witnesses the launch; a **directory witness**
is an exclusive advisory lock on the same open description that pins its task
root, used to establish a same-tree activity binding. See ADR
*one-live-driver-per-working-tree* and [item-status](docs/specs/item-status.md).

<a id="running"></a>
### RUNNING

The item named by the live driver's witnessed mandate, identified by its
[[Permanent key]] and [[Tree lifetime]], independently of lifecycle outcome or
cursor selection. There is at most one direct RUNNING item.

<a id="next"></a>
### NEXT

The [[Pick]] forecast over the current tree after excluding the [[RUNNING]]
item in that same [[Tree lifetime]], with finish eligibility applied to the
remaining leaves. It is at most one leaf and is not a promised future launch.

<a id="current-leaf"></a>
### Current leaf

The item that `grove view` treats as the loop's position: the [[RUNNING]] item
while a session runs, otherwise [[NEXT]]. It is usually a [[Leaf]], but a
running session that decomposes its leaf moves RUNNING, and so the current leaf,
onto the new branch.
_Avoid_: the cursor or the selection. The cursor starts on the current leaf,
and it follows the current leaf only while it rests there.

<a id="session-kind"></a>
### Session kind

The launch-and-discipline label encoded only in a [[Leaf]] `.md` filename as
`NN-[DONE-|ABANDONED-]<session-kind>--<slug>-k<key>.md`. The kind is routing
metadata, not identity: the stable [[Work-item handle]] remains `<slug>-k<key>`.
**The set is open** (*a kind is an open token*): a kind is any well-formed token
— non-empty, lowercase ASCII letters, digits and single dashes, no `--`, not a
reserved marker — and grove holds no enumeration of them. Which kinds *exist* is
which `grove-<kind>` [[Kind skill]]s are installed. The methodology's kinds ship
in several packs, so no count of the whole set is kept. Core ships the
producer `planning` with its `review-` and `integrate-review-` kind, and the
driver-reserved `finish`. RequirementsSkills
ships `requirements`, `review-requirements` and `integrate-review-requirements`.
DesignSkills ships `design`, `review-design` and `integrate-review-design`.
EngineeringSkills ships the producers `prototype` and `impl`, each with its
`review-` and `integrate-review-` kind.
ResearchSkills ships `research-a`, `research-b` and `combine-research`.
WritingSkills ships the four editorial stages (`draft`, `copy-edit`, `art`,
`proof`). Grove spells
two of those tokens and no others, at the two places it writes a leaf itself:
`requirements` for root scaffolding and `finish` for the teardown sentinel.
No tree verb asks whether a kind can launch: a kind the owner's Ravel policy
refuses is caught when its leaf launches, and the leaf stays live. A kind that
is **ill-formed** is a malformed
tree that stops tree operations, never a degradation to `impl`, while a kind
that is merely unrecognised parses and launches and fails in the session that
could not load its skill. A [[Node directory]] is kind-free by construction and
is never passed through this parser.
_Avoid_: **task kind** — the label shapes and launches a session, and no longer
lives in a `**Kind:**` task-file field.
_Avoid_: plain `research` — a vendor pair uses the independently selectable
`research-a` and `research-b` kinds.
_Avoid_: a list of kinds in the machinery, in any form — an enum, a manifest
grove reads, a default on a grow verb's `--kind`, or a constant naming a shape's
steps. The two tokens above are the whole of it, and each is licensed by grove
writing that leaf itself.

<a id="no-migration"></a>
### No migration

Grove converts no task tree. Owned names that cannot be spelled by the grammar,
and levels that cannot supply exactly one correctly placed [[Node file]], are
refused with the offending path and the canonical form. Operators rename or
restore entries, or start a fresh grove; no migration command, automatic
conversion or alternate reader grammar exists.
_Avoid_: treating a root with foreign entries and no positioned work as
completed work. With a valid root node file it is an [[Unrecognised root]];
without one it is malformed. Either refusal leaves the tree unchanged.

<a id="review-chain"></a>
### Review chain / vendor pair

Two of the three composition patterns over the [[Session kind]] set; the third
is the [[Editorial chain]]. The **review chain**
is `X` → `review-X` → `integrate-review-X`: sequential, **adversarial** (the
reviewer's job is to find fault), and each step a *different kind*, so per-kind
routing alone expresses it. The **vendor pair** is `research-a` → `research-b` →
`combine-research`: **breadth-and-confirmation**, two separately selected
survey sessions unioned by a binary combine step. Both are **flat siblings** in
their parent, **named off a shared stem** — every step carries that stem as its
whole slug, because the [[Session kind]] field is the canonical statement of a
step's role and the slug names the artifact instead of restating it.
**They are constructed in opposite ways, and the asymmetry is the design.** A
chain is **lazy**: each step is cut with `leaf-add` as the *last act* of the
session before it — a producer adds `review-<producer>` only if review is
required, a review adds `integrate-review-<producer>` only if it has findings
worth acting on, and a review that finds nothing creates nothing. The creating
session writes the new leaf's body, so it carries the specific case, finding or
datum a constructor could not have known. A pair is **eager**, one call, all or
nothing: lazy creation would let `research-b` inherit `research-a`'s framing and
corpus, destroying the independence the pair is run for.
The review chain is also the grove-scale counterpart to an **in-session doubt
cycle**: doubt is the cheap move for one narrow, unexpected decision that still
fits the current leaf, while a load-bearing artifact, repeated review cycle, or
multi-axis review belongs in the tree so a fresh session and [[Kind routing]]
choose its target. A picked Grove leaf may spend **at most one** in-session
reviewer across the whole leaf — a rule owned by a session the driver mandated
and that adopted the mandate by running [[Bootstrap]], never one that merely
found a `.grove/` directory — and a second review need is the mechanical signal
that review has become tree-sized work. The architecture's [task-kind
taxonomy](docs/ARCHITECTURE.md#task-kind-taxonomy) holds the reasoning and
`docs/specs/doubt-grove-review-mechanics.md` the ownership predicate.
_Avoid_: justifying any part of the tree scheme by what a grove-controlled
renderer would show. `grove view` observes the tree; the tree's structure must
remain legible in its files without the viewer.
_Avoid_: using many in-session doubt reviewers as a substitute for cutting a
review leaf; once review itself is substantial work, externalise it to the tree.
_Avoid_: letting the doubt skill launch a competing cross-model review after the
work has been escalated to Grove; that bypasses the review kind's routing policy.
_Avoid_: a **step token in the slug** at all — trailing (`<stem>-review`,
`<stem>-a`) or leading (`review-<stem>`). It restates the kind sitting beside it,
so it is a second and *unvalidated* source of truth for a fact grove parses and
routes on, and `leaf-add <parent> foo-review --kind impl` is a perfectly legal way
to make the two disagree. Both spellings remain legal filenames; a suffixed slug
in an existing tree stays as it is.
_Avoid_: claiming the step suffix ever kept a [[Work-item handle]] unique. A
handle is `<slug>-k<key>` and a [[Permanent key]] is unique tree-wide, so handles
were always unique; only *bare slugs* could collide, and grove enforces no slug
uniqueness anywhere. `resolve` was built for that — it lists every match with its
path, and the path carries the kind.
_Avoid_: "a chain gets a [[Node directory]] of its own" — reversed, and the three
arguments that once decided it have all lapsed again. What killed it is that the
hierarchy was not worth its navigation cost, and that a node species meaning
*these steps compose one artifact* forced every reader to carry a second sense of
node-ness. Deleting it collapses the species back to one, so **every node carries
a [[Node file]]** and no discriminator survives.
_Avoid_: an eager chain constructor (`leaf-add-chain`) or a retrofit verb
(`leaf-promote-chain`). Both are gone: the first would emit only a producer,
which is `leaf-add`, and the second existed solely to wrap a chain node around a
picked producer without changing its handle — which is why it needed a
fail-closed transaction. Escalating review is now one `leaf-add`.
_Avoid_: treating either shape as enforced — grove validates no ordering between
leaves, because a grammar is a relation *between* leaves and grove expresses
none (task-kind-taxonomy). The shared stem is a habit nothing parses, and
so are the `**Reviews:**` / `**Integrates:**` lines: they are written by hand by
the session authoring the body, and **none of Grove's binaries reads them**. The
one reader is Grove's caller-owned [[Grove adapter]], explicitly imported by
owner policy outside the binaries.
_Avoid_: expecting a chain's steps to stay contiguous. They are appended at the
parent's next free position, so one cut after unrelated work lands after it, and
a sibling `leaf-insert` can split a chain that was contiguous. Grove enforces
none of it.
_Avoid_: treating a shared stem as itself a relationship. It is a reading
convention exactly as the suffix was; what makes it worth keeping where the
suffix was not is that it *adds* the artifact's name, which nothing else in the
filename carries, rather than duplicating a parsed field.
_Avoid_: reading that as "adjacency never matters" — it is per hop, and the two
differ. A `review-*` step re-derives: its body names the producer's stable
handle, task commits name their work item by that handle, so it locates the
producer's commit and reads that diff against the current source, and nothing it
consumes had been written down for intervening work to stale. An
`integrate-review-*` step consumes citations the review already froze into prose,
against a working tree that has since moved, and the drift is **silent**. So an
integration is cut where [[Pick]] reaches it next — `leaf-insert` at **the first
sibling entry after the review whose subtree still holds live work**, an *entry*
because the walk descends a node in place, so a later sibling node with a live
descendant blocks and the **node** is the target rather than the leaf inside it.
Terminal leaves, wholly terminal nodes and the `finish` sentinel do not block,
and when nothing blocks `leaf-add` is right, because pre-order finishes the
review's own directory before any later sibling of an ancestor. It is a rule for
the session cutting the leaf, never something the tree guarantees.
_Avoid_: an exception for intervening work that "provably touches no file the
findings cite". Nothing can supply that proof at the moment the leaf is cut: the
intervening leaf has not run, and grove makes no leaf's eventual file set part of
its contract, so a goal or a pointer list is a guess wearing a check's clothes.
_Avoid_: giving either research leaf a `**Harness:**` declaration. Their
`research-a` and `research-b` session kinds are what a policy selects by.
_Avoid_: running the *researchers* adversarially — that discards the breadth the
pair was run for. The adversarial move belongs to `combine-research`, whose
discipline is that **agreement without independent primary sourcing is a red
flag, not a confirmation**. None of a pair's three leaves runs an in-session
doubt reviewer: the two producers already supply independent corpora and the
combiner already supplies the adversarial move.

<a id="editorial-chain"></a>
### Editorial chain

The third composition pattern over the [[Session kind]] set, and the one no
`review-*` kind appears in: `draft` → `copy-edit` → `art` → `proof`, the four
stages of a document's publishing pipeline. Every stage is a **producer** — it
reads the whole document as its predecessor left it and *fixes*, within one
charter — so the stage after it is not an adversarial read of it and buys it no
`review-`/`integrate-review-` pair. Like a [[Review chain]] it is cut **lazily**,
each stage's last act adding the next; unlike one its **membership is not
optional**, because which stages exist was measured
(`docs/evaluations/editorial-pipeline-pilot/`) rather than judged per document.
The stages are flat siblings under the document's own [[Node directory]], which
is where the running `## Handed forward` list of defects a later stage owns
lives.
_Avoid_: reading the laziness as a licence to skip. A stage cuts nothing only
where a live later sibling **already holds** that stage; deciding a stage would
find nothing is this session re-grading what the pilot graded.
_Avoid_: an integrate step, or any backward edge. A defect an earlier stage owns
becomes forward tree growth — a contiguous run of re-run leaves from that stage
through `proof` — because [[Pick]] cannot re-enter a retired leaf and there is no
[[Leaf]] state meaning *reopened*.
_Avoid_: a stage word in a stage's slug. Every stage leaf carries the document's
bare stem, for the reason a [[Review chain]]'s steps do.
_Avoid_: reading `art` as a licence to add files beside the page. A stage works
only in the medium the document's own contract admits.

<a id="document-contract"></a>
### Document contract

What a document in the [[Editorial chain]] declares and every stage works
against. It has three parts, the [[Structure brief]], the [[Prose contract]]
and **format and media**, plus its [[Reader checkpoint]]s. Each part is
declared by path, and the prose contract and format usually serve a whole
document set. Its shape is `document-contract-format.md` of the general skill
`writing-documents`.
_Avoid_: "spec" or "brief" for the whole. A spec is a design agreement, and a
brief is a task-tree node's context.

<a id="structure-brief"></a>
### Structure brief

The part of a [[Document contract]] the human decides, per document. It states
the reader, their outcome and their expertise per domain and representation;
the section plan, putting the model before its notation, with page purposes
and entry routes; emphasis, exclusions and the intended domain. `draft` stops
without one.
_Avoid_: reading the node's own brief as one. A node file exists automatically;
a structure brief is three citable things.

<a id="prose-contract"></a>
### Prose contract

The part of a [[Document contract]] that `copy-edit` applies, and whose
keyword, example-label, normative-aid and layout conventions `draft` writes to.
It names its base (a style guide, another prose contract, or the [[House style]])
and the exceptions the document set takes, its normative-keyword convention,
term list, code typography and example labels, and how normative text and aids
are told apart.
_Avoid_: "style guide" for the whole. A style guide can be a prose contract's
base; the contract adds the set's exceptions and conventions.

<a id="house-style"></a>
### House style

The [[Prose contract]] Grove ships. A document set takes it when its
[[Document contract]] declares no prose contract, and a declared prose contract
that names no base builds on it. Beneath a style guide named as a base, it
supplies every point the guide does not settle otherwise.
Requirements and design sessions write to the human in it. Its closed list of points covers sentences, words and the layout
of text, following Google's developer documentation style guide where it names
no other source. Its file is `references/house-style.md` of the general skill
`writing-documents`.
_Avoid_: reading its points as stage rules. A declared prose contract replaces
any of them, which no stage rule allows.
_Avoid_: "Google style" for it. A set that wants Google's whole guide names that
guide as its base.

<a id="figure-contract"></a>
### Figure contract

What every figure answers to, whoever draws it: `art` in a document, or a
view drawn in a requirements or design exchange. It covers the question and
level, scope and omissions, a reading entry, identifiable conventions, notation
teaching per declared reader, placement, and a rendered figure shipped with its
source. Its shape is `figure-format.md` of the general skill
`drawing-figures`.
_Avoid_: "diagram checklist". It binds tables and text-fence drawings as well.

<a id="exchange"></a>
### Exchange

What a `requirements` or `design` session hands the human while a decision is
open, and the human's answers: the messages, each question with its header and
options, and any view drawn for it. The human is its reader. It follows the
teaching rules that documents follow, is written in the [[House style]], and
draws its views to the [[Figure contract]]. The general skills
`communicating-clearly` and `asking-a-person-to-decide` hold its rules, and
`writing-documents` holds the teaching rules.
_Avoid_: reading these rules as bound to requirements and design sessions.
Since the looper sitting of 9 December 2026, the rules for asking bind each
exchange in which any session asks a person to decide.

<a id="reader-checkpoint"></a>
### Reader checkpoint

A read of a document by its intended reader, or a labelled stand-in, outside
the four stages. A [[Document contract]] declares it, and it runs as a
`requirements` [[Leaf]] after the document's `proof`. It records the reader's
words, the locations they report and what stayed unknown, with each class of
evidence kept apart.
_Avoid_: counting a model proxy's success, a passing check or a positive comment
as the reader understanding.

<a id="pass-series"></a>
### Pass series / pass

Work completed and then done **again**: a [[Node directory]] whose children are
its *passes*, and whose [[Node file]] declares the repetition — the step sequence,
a checkable exit condition, a cap as a number, and what happens at the cap —
before the first pass runs. Every entry is the one node species and the one
leaf species, so [[Pick]]'s existing pre-order walk visits passes in pass order
and `find .grove` shows which ran and where each stopped with grove uninstalled.
The rules a session acts on are the shipped ones and are not restated here:
`skills/looper/plugins/looper/skills/grove/references/decompose.md` for the shape and how a
series is built pass by pass, `skills/looper/plugins/looper/skills/grove/brief-format.md` for
the declarations and what each may say.
`docs/specs/pass-series.md` is the design; `docs/adr/iteration-reuses-the-existing-species.md`
is the shape and the rejected marker.
_Avoid_: calling it a **loop**. In this repository *loop* is the driver's own
cycle — one fresh session per task, driven by bare `grove`, with its
[[Launch directory]] and its [[Driver lease]] — and a second reading of one
word inside the ubiquitous language is a defect.
_Avoid_: a marker token in a name — an infix, a `-loop` slug suffix, a second
distinguished child. All three re-open a grammar that has one reading to add a
discriminator the names already carry: because every pass takes the series' bare
stem, a series that has repeated **is** sibling node directories whose node files share a slug. This is a
reading convention; independently decomposed steps can produce the same shape. The mark is redundant rather
than unread — but only once the second pass exists, which is the ADR's reopen
condition and not a detail.
_Avoid_: a `pass-2` slug. The kind says which step and the **position** says
which pass, both already parsed; a pass number in the slug is a second copy that
disagrees with the first insert. Every pass node and step leaf under a series
carries the series' bare stem, for the reason an [[Editorial chain]]'s stages do.
_Avoid_: an exit rule read off **findings per pass**. `docs/review-yield.md`
could not separate flat from falling across nine chains, and no review there came
back empty — so *stop when a pass finds nothing* would have fired zero times in
nine opportunities. An exit condition is a fact about the subject, never a trend
in what passes report.
_Avoid_: reading the cap as a bound on the **work**. It bounds the series. When
this grove's four book nodes closed, 36 further leaves were allocated under their
parent: exit relocated the correction traffic rather than ending it.
_Avoid_: reading the four declarations as something the filesystem shows. The
tree carries the *shape* — which passes ran, where each stopped. A cap edited
after pass 1 is visible nowhere at all, and a series that hit its cap leaves a
**byte-identical** tree to one that exited on its condition, so the escalating
session writes what happened into the series brief or the fact is lost.
_Avoid_: treating *declared pass* and *correction run* as a partition of Grove
repetition. It partitions this construct's. A leaf can also stay **live** across
several sessions behind a human gate, creating no entry at all; that is neither,
and a series does not represent it.
_Avoid_: confusing a pass with a **correction run**. A pass is a repetition the
series declared in advance; a correction run is one the finding session decided,
it stays inside the pass node, and it is [[Editorial chain]]'s forward-growth
rule rather than a new pass.

<a id="hitl"></a>
### HITL / AFK

Whether a [[Session kind]] resolves through live exchange with a human who
speaks for themselves (`requirements`, `prototype`, `finish`) or is driven by
the agent alone (every other kind). The generating rule: a kind is HITL when its
normal successful path requires human-originated input the session cannot supply
for itself. The mark **predicts, it does not permit**: *any* kind may stop and
ask a human, and doing so is always legitimate.
_Avoid_: an agent answering its own HITL questions — a `requirements` session
that grills itself has broken the distinction (`grilling.md`).
_Avoid_: "`planning` is HITL" — it flipped to AFK when grilling moved to
`requirements`. Planning keeps its methodological force but no longer
interrogates.
_Avoid_: attaching a *mandatory* question to a **loop step** rather than a kind —
every kind runs every step, so a question in the Retire or Commit step overrides
the mark by construction and stalls AFK kinds at a moment nothing in the tree
predicts.

<a id="confirmation-boundary"></a>
### Confirmation boundary

The rule deciding which moments in the loop stop and ask a human, applied in two
ordered tests: **(1) does the answer change what is written?** — if every answer
leaves the same bytes on disk, do not ask; **(2) if it does, is the fact the
session's to establish or the human's to decide?** — a session can establish
*what it did*, never *what is worth doing*. [[DONE infix]] and a **node close**
ask nothing; [[Pruning]] and the [[Complete finish cycle]] ask. What replaced
the node-close confirmation is a **verify-and-report** obligation the session
discharges itself: check the node's brief `Done when` against what the subtree
delivered, `leaf-add` the missing work if the check fails and the gap can be
named, escalate if it cannot, promote what survives upward, and name the closed
node in the commit message. See the architecture's [human authority and
completion](docs/ARCHITECTURE.md#confirmation-boundary).
_Avoid_: "all retirements need confirmation" — it over-reads the design in both
directions. Marking a *leaf* done was never confirmed (mechanical bookkeeping);
only the node close changed.
_Avoid_: reading the removal as a friction argument. A node is **never marked**
([[Node directory]]), so the question gated an *inference*; a confirmation that
gates a judgement-bearing write ([[Pruning]]) is untouched.
_Avoid_: re-adding a per-ancestor question as the cascade recurses — that is the
wizard anti-pattern *in-session-finish-cycle* already rejects, and it terminated
into that cycle's own confirmation, giving up to four questions about one fact.

<a id="grove-configuration"></a>
### Grove configuration *(retired)*

The personal `~/.config/grove/config.kdl` and the per-checkout `.grove.kdl`,
which gave each [[Session kind]] a command template through command
definitions, bindings, routes, parameters and profiles. **Nothing reads
either**: Grove has no launch configuration, a copy left on disk changes
nothing about a launch, and the terms that named its parts (*configuration
profile*, *command definition*, *command parameter*, *kind route*, *command
binding*, and the runner's *catalog*, *templates*, *slot* and *overlay*) went
with it. What runs for a kind is decided by the owner's Ravel policy
([[Kind routing]]).
_Avoid_: "primary harness" — harness selection is decided per launch, not for
the grove as a whole.
_Avoid_: a fallback when selection fails — a refused selection launches nothing.

<a id="kind-routing"></a>
### Kind routing

How the self-driving loop launches the [[Leaf]] selected by one authoritative
driver-side [[Pick]]. The driver reads the session kind from that leaf's
filename, composes the [[Guaranteed core]] as the prompt — which names that
kind's [[Kind skill]] and no file by path — and embeds the selected stable
handle there as the launched session's mandate, alongside the [[Stated VCS]].
It then runs `ravel start-session` in the working-tree root with the kind,
the task file, the handle and the prompt, and no [[Selection parameter]], and
the owner's policy returns the [[Selected command]]. Grove holds no table from a kind to a command and is
not a model router or proxy. The session first validates its [[Session epoch]],
then resolves that handle to its current path, rejects an unavailable or
non-live result, Bootstraps the resolved leaf, and does not pick again. A
session started outside bare `grove` has no mandate and is not a Grove loop
session.
_Avoid_: describing environment variables, a harness stamp, `--harness`, or a
leaf-level `**Harness:**` declaration as ways to choose what launches.
_Avoid_: recovering the kind from the prompt. The kind is the routing *key* and
the core is the *payload*, so every substring test is indirect and unsound: the
core names a reference file a whole family shares, and the driver's sentence
naming the selected leaf identifies only a handle whose slug is `finish`
— which `validate_slug` permits, since it reserves `BRIEF` and `DONE` and no kind
label. A policy that needs the kind reads the `kind` it was passed.

<a id="stated-vcs"></a>
### Stated VCS

The version-control fact the driver resolves *before* a session exists and
states in that session's mandate: that the working tree is jj-enabled, and the
workspace root it resolved. It rides beside the handle in [[Kind routing]]'s
prompt — not a launch parameter, not a verb, and not anything a task file
carries — and stops at identity and root: the commit-boundary commands stay out,
because they already live in the methodology's Commit step and a copy would be a
second source of truth drifting away from it.
_Avoid_: re-deriving it in-session. A harness banner is computed from `.git`
alone and reads a native jj workspace as no repository at all, and detection
carried as skill instructions is skippable — a session that never loads them
commits with git in a jj tree and bypasses the operation log.
_Avoid_: reading it as a choice among lanes. There is one, and a working tree
with no `.jj/` never reaches a mandate at all — it is refused at the gate, with
`jj git init --colocate` named as the remedy.

<a id="review-target-diversity"></a>
### Review target diversity

Whether a scheduled review uses a different harness or model from its producer
is the owner's Ravel policy to decide. Grove's optional wrapper preserves
selected-provider receipts, and its readable review example compares them with
the review's [[Creator reference]]. Grove's binaries do not recover identity
from argv, compare models or enforce diversity. A `review-*` leaf supplies a
fresh session; the owner's policy decides whether its provider differs.

<a id="selection-provider"></a>
### Selection provider

The owner's `provider` label on a [[Selected command]], identifying model origin.
Grove's optional caller-owned wrapper captures it at selection in a versioned
receipt; Ravel supplies no inspection/store API. Changing a gateway or harness
must not change that origin.
_Avoid_: reading it as verified backend identity or inferring it from a program
or model string. It is the owner's assertion.

<a id="original-creator"></a>
### Original creator

The finishing producer attempt whose selected provider evidence a review
carries, or the owner's explicit declaration where evidence is missing. A
finishing retry replaces the reference; an unfinished attempt does not. A node's
creator is the child session that closes it, whatever that child's kind.

<a id="creator-reference"></a>
### Creator reference

The line directly under `**Reviews:**`: `**Creator:** recorded <JSON>` carries
Grove's canonical provider receipt from the finishing session's own
`GROVE_PROVIDER_EVIDENCE`; `**Creator:** declared <provider>` is the owner's
assertion where selected evidence is absent. It is the only record of a past
session a task body carries. The task commit pins the inline record for review
retries. UUID attempt identity distinguishes selections without a lookup store;
the provider and artifact association remain same-user attestations.
Explicitly original installed-v22-driver sessions retain
`**Creator:** run <run-id>` from `HARNESS_DISPATCH_RUN_ID` for their original
policy alone. New consumers refuse that legacy form and access no old store.
Contract: [`docs/grove-provider-evidence.md`](docs/grove-provider-evidence.md).
_Avoid_: calling it launch metadata; nothing in it routes the review's own
session, or recomputing it from today's producer mapping.

<a id="grove-adapter"></a>
### Grove adapter

Grove's readable `assets/ravel-policy/grove.ts`, explicitly imported by owner
policy, which interprets a supplied task's `**Reviews:**` and `**Creator:**`
lines through Ravel's public measured-context host. Invalid, duplicated or
missing relationships refuse rather than guess. It ships with Grove's caller
assets under `libexec/ravel-policy`; it is not embedded in Ravel. Grove's binaries
parse neither relationship. Contract: `docs/grove-provider-evidence.md`.
_Avoid_: the retired `harness-dispatch/grove` specifier as a current import.
Original live-v22 policies alone retain their original embedded adapter.

<a id="joint-candidate"></a>
### Joint candidate *(retired)*

An entry in the old dispatch catalog: harness, model, effort, provider-origin
label and catalog ID. Current Ravel policy returns a [[Selected command]]
directly, with no catalog or candidate ID. Existing catalog-era history remains
with the old dispatch tool; current Grove/Ravel open no historical store.
_Avoid_: calling the selected argv a catalog candidate.

<a id="handoff-attempt"></a>
### Handoff attempt *(retired)*

The old dispatch store's durable execution intent written before launch. It
proved neither spawn nor task acceptance. Existing records belong to that old
tool; Ravel keeps no attempts, run identity, observations or lookup store.
Grove preserves only the selected-provider evidence it needs in caller-owned
[[Creator reference]] receipts.

<a id="delivered-context"></a>
### Delivered context

Generic data Ravel supplies to the owner's selection function: optional loaded
context and measured file sources. Ravel 1.x supplies them through its public
SDK. Ravel 2.x supplies them through the `context` argument of `select`, the
`request.taskFile` field and measured reads such as `ravel::read_text`. Grove's
adapter of each major uses those reads for task relationships and inline creator
evidence. Context is bounded by owner settings; there is no run lookup,
inspection or stored context history. Ravel's [specification](https://github.com/Linkuistics/Ravel/blob/v1.0.0/docs/specs/session-execution.md)
owns its shape; `docs/grove-provider-evidence.md` owns Grove's receipt facts.
_Avoid_: treating measured bytes as authenticated provider identity.

<a id="static-dispatch"></a>
### Static dispatch / dynamic dispatch

Two descriptions of what an owner's Ravel `select` function consults,
a distinction that exists only inside the configuration file, `policy.ts` on
1.x or `config.rhai` on 2.x. **Static** is driven by
the kind, without reference to the prompt or any content. **Dynamic** is
everything else: it consults the session's prompt (the [[Guaranteed core]]) or
the task's content, up to handing that prompt to a [[Deciding agent]] that
evaluates the task.
_Avoid_: reading either as something Ravel knows, reports or
validates. The command sees a `select` function and what it returns.
_Avoid_: mapping the pair onto a table versus a function. A table keyed by kind
is one thing a `select` may consult, and a function that computes from the kind
alone is as static as the table.

<a id="deciding-agent"></a>
### Deciding agent

The agent a [[Dynamic dispatch]] policy hands the session's prompt to, whose
evaluation of the task the policy turns into its choice of harness, model and
reasoning effort. It is its policy owner's: assumed to have the skills installed
and to run in the grove's working tree, so that it resolves what the prompt
refers to the way a session does.
_Avoid_: expecting Grove or Ravel to supply one, or to keep it from
executing the task it evaluates. Neither ships an agent policy, and what a
deciding agent is told and permitted is its owner's to state.

<a id="selected-command"></a>
### Selected command

What a Ravel `select` returns when it does not refuse: a program, its
arguments, and the owner's provider, model and effort labels for what they run.
The command validates its shape and runs it; it comes from no catalog.
_Avoid_: *candidate* and *candidate ID* for it. A [[Joint candidate]] was a
catalog entry a function named, and there is no catalog.

<a id="selection-parameter"></a>
### Selection parameter

A named string passed through Ravel's public `--param NAME=VALUE` argument to
policy as generic data. Grove supplies none; policy reads the request's `cwd`
for session location. Other callers may define their own parameters without
adding task-tree meaning to Ravel.
_Avoid_: *slot*, a position the retired command-template mechanism filled.

<a id="owner-settings"></a>
### Owner settings (`~/.config/ravel/settings.json`)

The owner's selection time bound, context budget and explicit environment
grants, read with personal policy authority. One set applies to every kind.
Both admitted majors read the same file from HOME, with different keys. Ravel
1.x grants environment names through `policyEnv`. Ravel 2.x grants them through
`configEnv`, and it adds `harnesses`, `budgets` and `skills`. Each major refuses
a key of the other, so a file that both accept holds only `timeoutMs` and
`contextBytes`. There is no record directory or store. Ravel owns this format;
Grove reads no personal launch configuration.
_Avoid_: granting completion/admission authority to selection helpers.

<a id="choice-file"></a>
### Choice file (`.ravel-choice`)

A checkout file read only when the owner's configuration reads it. On 1.x
that is the public SDK helper. On 2.x Grove's Rhai sample reads it with the same
4,096-byte bound. It chooses among options that policy offers and introduces no
program or argument.
_Avoid_: treating it as executable repository configuration or automatic trust.

<a id="sample-policy"></a>
### Sample policy

Grove's readable owner configuration for one admitted major, installed with
its caller assets: `assets/ravel-policy/sample/policy.ts` for 1.x and
`assets/ravel-policy/sample/config.rhai` for 2.x. The owner reads one and
explicitly copies it into an absent personal Ravel configuration of that major.
Grove converts no configuration from one major to the other. It carries actual command choices and checkout
arrangements; upgrades preserve owner edits. Ravel has no init verb and neither
executable installs personal policy automatically.
_Avoid_: importing a retired Ravel-embedded Grove sample. Creator-aware examples
need the complete caller directory tree to retain their relative imports.

<a id="spec"></a>
### Spec (`docs/specs/<slug>.md`)

The human-facing, team-shareable design of an *area* of the system — problem,
solution, settled decisions, agreed test seams, out-of-scope — written lazily by a
`design` task at a genuine agreement point, in a flow spanning four kinds: grill
(`requirements`) → spec (`design`) → decompose (`planning`) → execute (`impl`).
Like `docs/adr/`, `docs/specs/` is a **minimum coherent set describing the
design's current state**: slug-named, edited, merged and split in place, and
deleted once a spec describes nothing. Two rules bound the set — the
**membership test** (*would a session on an unrelated future grove need to read
this?* if not it is a [[Node directory]]'s brief and dies with `.grove/`)
and the **grain rule** (an ADR records *one decision and its trade-off*, a spec
describes *how an area works* and **cites** the ADRs in its area rather than
restating them). Shape and the seam-recording rule: `spec-format.md` of the
general skill `writing-specs`;
what a seam *is*: the `codebase-design` skill.
_Avoid_: "PRD" — grove names no product-requirements artifact. _Avoid_ a
`## Decomposition` section inside a spec: that is brief material, dead when the
grove finishes.
_Avoid_: "a planning task writes the spec" — pre-taxonomy, from when `planning`
covered grilling and design both. `design` is the producer whose deliverable is a
spec, an ADR set, or both; `planning` consumes it and cuts the leaves.

<a id="task-tree-scheme"></a>
### Task-tree scheme

<a id="node-directory"></a>
#### Node directory / node

A grove tree node is a **directory** named `NN-k<key>/` holding its numbered
children and exactly one [[Node file]], `_<slug>.md`. The root `.grove/` holds
`_BRIEF.md`; its directory name is not parsed as an entry.

A node represents work that needs more than one session. Its node file carries
that work's title in its filename and its brief in its body. A missing or second
node file is malformed and stops the reader; node files are never ordered as
children or returned as tasks.
_Avoid_: treating a node without its node file as another species, or skipping a
malformed directory and thereby hiding its whole subtree.

<a id="node-file"></a>
#### Node file

The one regular file that names a [[Node directory]]'s own work and carries its
brief: `_<slug>.md`, or `_BRIEF.md` at the root. A positioned node's file
supplies its [[Work-item handle]]'s title; the root file has no slug. Neither
filename carries a position or key.
_Avoid_: using *brief* for the filename's role — the brief is the body — or
calling the node file a leaf, which would make it a task the walk should select.

<a id="leaf"></a>
#### Leaf

A single unit of work — a file `NN-[DONE-|ABANDONED-]<session-kind>--<slug>-k<key>.md` inside a node directory, executed in one session. The only thing `pick` returns is a *live* leaf — one carrying **no outcome infix** at all. A leaf has exactly two terminal states: `DONE` (the work was done) and `ABANDONED` (the path was closed); see [[DONE infix]] and [[Pruning]].

<a id="pick"></a>
#### Pick (`grove-llm pick`)

Selection first refuses duplicate permanent keys anywhere in the tree and
multiple live finish leaves. The driver, `pick` and viewer use the loop's
shared snapshot rule; exclusion never makes an ambiguous tree valid.

The loop's dispatcher: the **first
eligible live [[Leaf]] in depth-first pre-order** over `.grove/`, read from
filenames and never from task-file contents. Eligibility has one
lifecycle exception — a driver-owned `finish` sentinel is skipped while any
non-finish leaf is live — and among non-finish leaves nothing modulates the
walk: no priority, no grouping, no set of leaves that must finish before another
is considered. Ordering in a grove is
**position order**, at every level, and it is the only ordering grove offers:
what runs next is the next live leaf the walk reaches, exactly as for a
decomposition's children. Nothing holds a [[Review chain]]'s steps together —
a step cut after unrelated work lands after that work, and a sibling
`leaf-insert` can split a chain that was adjacent, so its steps are **not**
contiguous by construction and need not run consecutively. The flat shape accepts
that cost rather than defending against it, but not uniformly: an
`integrate-review-*` step consumes `path:line` citations its review already
froze, so it is cut where this walk reaches it next — `leaf-insert` at the first
sibling entry after the review whose subtree still holds live work — while a
`review-*` step re-derives everything it needs and is placed wherever `leaf-add`
lands it. Its value is that a
human computes it **by eye** — `find .grove` shows the tree and the next session
is the first non-finish name with no outcome infix — which is what makes "the
tree is the only state" worth something rather than merely true.
_Avoid_: expecting `pick` to **schedule** — to finish a group before considering an earlier live leaf, or to skip a leaf that is merely blocked. Answering "is a group in flight?" needs either state outside the tree (constraint 1) or a rule that skips live work and ranks groups, turning the walk into a scheduler no reader of `find .grove` can predict (task-tree-scheme, *`pick` is a walk, not a scheduler*).

<a id="position"></a>
#### Position (`NN`)

The **mutable** 2-digit zero-padded per-level locator of an entry among its directory's siblings — the sort input within one directory (lexical == numeric == DFS), rewritten on insert/reorder. It is a locator, **not** an identity.
_Avoid_: using a position (or a directory path) as a durable cross-reference — it moves under renumber. Reference by the [[Permanent key]] or [[Work-item handle]] instead.
_Avoid_: reading adjacency as a structural claim, or as a fact about how chains
are built. A [[Review chain]]'s steps are adjacent only when the session cutting
the next one made them so; an append lands at the parent's *end*, behind whatever
live work already sat there, and nothing refuses an insert between them either.
_Avoid_: the converse — concluding that because nothing holds them together,
where a step lands is free. It is free for a `review-*` step and not for an
`integrate-review-*` one, whose findings are anchored to positions in files an
intervening leaf can move without erroring. See [[Review chain]].

<a id="permanent-key"></a>
#### Permanent key / stable id (`-k<key>`)

The never-rewritten identity token of a leaf or node, always the **terminal** token in a positioned filename or directory name; a node file carries no key. It is assigned once as `max key in tree + 1` (the keys in the names *are* the counter — no counter file; **every finished leaf stays in the tree, `DONE` or `ABANDONED` alike**, so the max is always visible). `grove-llm resolve [n]` / `n` finds an entity's current path by key across any renumber, move, or slug edit.
_Avoid_: "position" as identity; reusing a retired key.
_Avoid_: **deleting** a leaf to abandon it (`git rm`, or just removing the file in a jj tree) — that lowers the max and the next `leaf-add` re-issues a live key. Use [[Pruning]] (`leaf-prune`); the mark is what keeps the counter monotonic.

<a id="work-item-handle"></a>
#### Work-item handle / title (`<slug>-k<key>`)

The position-free name `<slug>-k<key>` used in task headings, commit messages
and prose. A leaf supplies both fields from its filename; a node supplies the
key from its directory and the title from its [[Node file]]'s slug. It survives
renumbering; changing the title changes the handle, while the [[Permanent key]]
still resolves the same work. The root has no handle and uses the grove name in
its brief heading. Headings repeat names for readers and never supply routing.
_Avoid_: naming a work item by its position or directory path in a commit message.
_Avoid_: citing a **real** work item in the shipped methodology at all — not even by a
correct handle. The handle resolves only inside the tree that issued it, a reader is
rarely in that tree, and it dies at the [[Complete finish cycle]]; anchor a worked
example on a durable artifact instead (task-tree-scheme §5). A *synthetic* name
illustrating the grammar is fine — there the position is the subject.
_Avoid_: citing an **index into** a work item — a review finding (`B5`), a numbered
decision, a bare key (`k29`) — by that index alone. The handle rule governs naming an
*item*, not indexing into one, so a bare index satisfies it in full and still resolves
nowhere; write the pair, `branch-review-k14 B5`. An unscoped index is **worse** than a
bare position: a position merely fails to resolve, while a number can resolve
*incorrectly* against an unrelated live series of the same shape (task-tree-scheme §5).

<a id="tree-access-lock"></a>
#### Tree access lock

The process-scoped advisory lock every task-tree reader and mutator takes on an
open descriptor for the **working-tree root** before inspecting names — shared
for readers, exclusive for mutators. The root rather than `.grove/`, because it
exists before the task tree is created and through its deletion, so root
initialization, finish allocation and deletion, and the agent tree verbs all
share one invariant. It serializes live processes but adds no crash atomicity,
and **nothing in Grove adds any** — the one operation that used to promise
process-interruption recovery, the finish teardown, hand-built a transaction the
version control system already owned, and both it and its in-tree witness are
gone. A grow verb has neither and promises neither: it unwinds on a *reported*
error, and a process killed mid-run can leave a partial shape.
_Avoid_: locking `_BRIEF.md` — it cannot serialize its own creation or
the deletion of its containing tree.
_Avoid_: locking `.grove/` itself — it cannot serialize either its own creation
or its finish deletion, and adding a second lifecycle lock creates an ordering
contract instead of one seam.

<a id="done-infix"></a>
#### DONE infix

The in-place retirement marker: the literal `DONE` placed right after the
position in a retired leaf's filename
(`NN-DONE-<session-kind>--<slug>-k<key>.md`), written by `leaf-retire`. Leaves
only — a node is never marked done (its done-ness is the absence of a live leaf
in its subtree, however those leaves finished). The retired leaf keeps its
position and key, and **its own contents remain untouched**. Its sibling mark is
`ABANDONED` ([[Pruning]]); the two are the only terminal leaf states.
_Avoid_: moving a retired leaf into a separate folder or list — retirement is in place, so the tree always shows complete state.

<a id="pruning"></a>
#### Pruning / ABANDONED infix (`leaf-prune`)

Marking a work path **decided against** — as opposed to done — with an
`ABANDONED` infix written in place by `grove-llm leaf-prune`, exactly as
`leaf-retire` writes `DONE`; `pick` skips both, and neither ever leaves the
tree. grove's metaphor names the pair: a `DONE` leaf is **harvested**, an
abandoned one is **pruned**. Deciding against a path is a normal outcome of
exploration, but it is **[[HITL]]**: an agent never prunes on its own, and it
clears both of the [[Confirmation boundary]]'s tests — the mark is a real write,
and what it asserts is the human's to decide. Given a **node** it marks every
*live* leaf in that subtree and refuses the grove root; because `.grove/` dies at
the [[Complete finish cycle]], the mark records only *that* a path was closed
and the durable *why* goes to the **ADR set**. See the architecture's [human
authority and completion](docs/ARCHITECTURE.md#pruning).
_Avoid_: reading "pruned" in git's sense (`git remote prune` = *delete*) — a pruned
leaf **stays in the tree**; that is the entire point, since the keys in the names are
the counter ([[Permanent key]]).
_Avoid_: a taxonomy of outcomes (`blocked` / `deferred` / `superseded`). `blocked` is
expressed by **ordering** and would break the finish trigger if `pick` skipped it (a
blocked leaf is *live* work); `deferred` is a reorder or a GitHub issue; `superseded`
differs only in *reason*, which is prose and belongs in the ADR, not the filename.

<a id="root-and-lifecycle-semantics"></a>
### Root and lifecycle semantics (from the retired formal contract)

These terms were fixed by `docs/specs/semantic-contract.md`, the claim catalogue
Experiment 2 wrote and model-checked. The catalogue and its models were deleted
once the campaign's lessons had been distilled into the `linkuistics` skills —
the catalogue and the `SY-` and `TT-` model columns at `delete-formal-models-k29`,
the `FN-` column `crates/grove-finish/models/` at `delete-finish-models-k30`, so
nothing this section's terms were checked against is openable. The terms stayed,
because they name states and distinctions grove's code still makes and its
diagnostics still print. What went
with the catalogue is the vocabulary that only ever described the checking
apparatus itself.

<a id="taskless-root"></a>
#### Taskless root (`Taskless`)

A present root holding only `_BRIEF.md`, with no positioned
work. It is refused with the missing work and canonical root form; the node
file's presence is not proof of a task. Initialization creates the root, its
node file and first leaf under one guard, and reported failure unwinds them.
_Avoid_: treating a taskless root as ready for finishing or repairing it from
charter contents. A process interruption can leave incomplete work that requires
an operator's recovery. An empty root is malformed and refused by the reader
before this classification, because its node file is missing.

<a id="unrecognised-root"></a>
#### Unrecognised root (`Unrecognised`)

A valid task root holding its root node file and names Grove **disclaims** —
foreign at every species — with no positioned work. It is **refused**, mutating
nothing, and the refusal names the entries it disclaimed and the grammar Grove
does read.
The node file alone cannot establish that foreign entries contain no work.
A foreign-only root lacking that file is instead malformed and refused before
classification.
_Avoid_: inferring a foreign layout's identity from names Grove disclaims. The
operator needs the accepted grammar and the offending names.
_Avoid_: confusing it with a [[Taskless root]]. A taskless root holds only its
node file; this also holds something Grove cannot account for. Both are refused,
and the refusals say different things.

<a id="lifecycle-transition"></a>
#### Lifecycle transition

In the lifecycle claims, a step that advances the grove's own lifecycle
**stage**: `initialise-root`, `allocate-finish-leaf`, and the driver's own
advance of the task tree between sessions. It is what `SY-04`'s two obligations are quantified
over.
_Avoid_: reading it as the semantic contract's §*Actions* **Lifecycle group**
(`acquire-lease`, `layout-preflight`, `validate-config`, `open-epoch`, `launch`,
`reap`, `close-epoch`, `release-lease`). The group is where the guards live and
it contains **none** of the transitions; the two sets have no member in common,
and the catalogue used one word for both until
`docs/adr/a-lifecycle-claim-says-what-it-is-over.md`. The tell is `SY-04`'s own
*so that* clause — *an invalid configuration leaves the working tree
byte-identical* — which a gate in front of `close-epoch` or `release-lease` buys
nothing, because neither writes a tree.
_Avoid_: reading a **refused** attempt as one. Nothing transitioned, and the
iteration is still free to take its one.
_Avoid_: counting a step of the finish **teardown** as one. Those belong to the
finish leaf's own session, which deletes the tree and takes one commit; the
iteration's part is allocating the sentinel and reading the [[Teardown record]]
that follows.

<a id="admitted-action"></a>
#### Admitted action

In the lifecycle claims, an action Grove itself may take — the Observation, Tree
mutation, Finish and Lifecycle groups of the semantic contract's §*Actions*, and
**exactly not** its fifth group. The five Environment actions (`crash`,
`hand-edit`, `foreign-write`, `topology-change`, `confirm`) are the world's, and
their guard column reads *none*; an operator's hands are not an exit the loop
has. The exclusion is load-bearing in both claims stated over the set: a sweep
counting a hand edit as an exit finds no dead end anywhere, and *stays blocked
until an operator acts* has nothing left to mean.
_Avoid_: counting **process death** as one. It is `crash`, so it is the world's
— which matters because the exit a driver stranded by an invalid configuration
actually takes is to die and let the kernel release its lease, and that exit is
therefore outside the set every reachability claim quantifies over.
_Avoid_: reading it as *enabled*. An action is admitted by its group, not by its
guard; a guard that fails yields a named refusal, which is still the action.

<a id="terminal-disposition"></a>
#### Terminal disposition

In the lifecycle claims, an ending from which the loop has no further admitted
action of its own. There are exactly two: a **proven successful finish** (the
exact attempt-bound commit proven and the task root absent), and a **blocked
tree**, which is terminal because no admitted action clears a block and the only
exit is an operator action, which is outside the admitted set. A malformed tree
is *not* one — it is a refusal state a hand edit reaches and a hand edit leaves.
_Avoid_: reading it as *the loop will reach one* — the claim it serves is
existential reachability, deliberately not liveness, because nothing schedules
the operator and no fairness premise is available to grant.

## Flagged ambiguities

**"grove"** is overloaded across this codebase. It can mean:
1. The **CLI tool** / Rust crate published as `grove` — invoked as bare `grove`, with no subcommands or flags.
2. The **methodology**, Grove's core skills. They are the skill source `looper`, in `skills/looper/` of the Ravel repository.
3. A single **workstream** — one named task tree at `.grove/` inside the working tree the user provides, named for that working tree's basename ([[Grove name]]), no canonical path. The `grove` command operates on this sense.
4. The **repo** `Linkuistics/grove`, which held Grove, its methodology and
   the record of the external skill packs until the Ravel repository took
   them in (see
   [repository products](docs/ARCHITECTURE.md#skills-monorepo)). So "Grove's
   README / CHANGELOG / docs" names artifacts shared with the repo's other
   bounded contexts; this glossary covers only senses 1–3, and `CONTEXT-MAP.md`
   routes the rest.

When usage is ambiguous, qualify: "grove CLI", "grove methodology", "this grove", "the grove repo".

**"leaf" and "node" mean something else one directory away.** `ordinal-fs-tree`
is a third bounded context in this repo, and its
[glossary](docs/ordinal-fs-tree/CONTEXT.md) defines a *leaf* as any regular-file
entry and a *node* as any directory of children — no session kind, no outcome
infix, no charter, no lifecycle. This glossary's [[Leaf]] and [[Node directory]]
are the grove senses and are not the library's. Its *ordinal* is this glossary's
[[Position]] and its *key* is this glossary's [[Permanent key]] — same concepts,
different words, deliberately.

The collision is why the two are separate contexts rather than one, so it is not
a defect to resolve by renaming. Qualify when a sentence could be read either
way ("a grove leaf", "a tree entry"), and never carry a definition across:
`ordinal-fs-tree` is domain-independent precisely because none of grove's
vocabulary reaches it. `CONTEXT-MAP.md` carries the full term-by-term
mapping — six rows, including the two a library error message uses that neither
glossary names — and that table is read at runtime rather than only in prose,
because grove prints the library's errors verbatim
([`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md#library-refusals)).

**"chain"** carries two unrelated senses, and one of them is already a verb name:

1. The **brief chain** — a leaf's ancestor [[Node file]]s, root→leaf, which
   [[Bootstrap]] reads and `grove-llm brief-chain` prints. A relation between a
   leaf and its *ancestors*.
2. The **[[Review chain]]** — `X` → `review-X` → `integrate-review-X`, a step
   sequence over one artifact. A relation between *sibling* leaves.

Neither is derivable from the other and both are load-bearing, so qualify every
use ("brief chain", "review chain"). Only sense 1 heads a verb name
(`brief-chain`), and sense 2 no longer names any verb at all: a review chain is
built with plain `leaf-add` calls, so there is nothing left for a bare "chain" to
head ambiguously.

**"Standalone"** carries two senses in this repository:

1. A **standalone invocation** — `grove run KIND`, one configured kind run in a
   confined child without a grove (`docs/specs/standalone-invocations.md`).
2. Work **outside any Grove tree**, as the design pack's decomposition specs
   use it: a campaign run without Grove, or a reader reaching
   `grove-design`'s visual guide through a [[Non-kind skill]].

Sense 2 never runs a kind, and sense 1 always does. In Grove's own text,
"standalone" means sense 1; write "outside Grove" for sense 2.

**`CONTEXT.md` is two artifacts sharing one file**, and whether they can be
separated is open. One is a stakeholder-shareable ubiquitous language: what a
term means now, its scope, a discriminating example. The other is a maintainer's
record of mechanisms this codebase no longer has — [[Skill delivery]],
[[Mandate slice]] and the *Root and lifecycle semantics (from the retired formal
contract)* grouping are entries whose subject is a retired mechanism rather than
a live one, and the `_Avoid_` lines that name a pre-taxonomy term are the same
material in miniature. A reader who wants the first reads past the second.

The question is whether the shareable tier can be **projected** out of this file
rather than maintained twice, since a second copy that drifts is worse than the
fusion. [`docs/research/specification-capture.md`](docs/research/specification-capture.md)
carries the current best answer, under *What may the shared glossary projection
contain?*: three tiers rather than two — current meaning, significant meaning
change, and churn-and-provenance — with the first two in the stakeholder
projection and the third linked rather than inline. It rates the outer tiers
moderate confidence and the middle one low, and leaves *reopen conditions*
unplaced, so that is a starting position rather than a settled design. This file
carries no marking today that would let a projection tell the three apart.
