# grove-planning: intended semantics

This record states what the skill `grove-planning` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `planning` kind. A review compares each cleanup of the skill
with this record. A change that would make the record false is substantive,
and the owner decides it.

The record states the rules of the snapshot text. The cleanup of
`looper-kinds-k99` converted the text by the writing rules. Then it added an
opening and explanations of Grove's names, and it removed one sentence of
design history. It changed no rule.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove-planning/SKILL.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
  Commit `f8ca3a1d` moved the file to
  `skills/looper/plugins/looper/skills/grove-planning/SKILL.md`, and it
  changed no byte.
- **Upstream.** The skill adapts the vertical-slice rules of
  `mattpocock/skills` at commit `d574778f94cf620fcc8ce741584093bc650a61d3`,
  from `skills/engineering/to-tickets/SKILL.md`, under the MIT licence. The
  provenance comment already said "adapted", and it stays word for word. The
  notice is `LICENSES/mattpocock-skills.LICENSE` in the `grove` skill.
- **Changes before the cleanup.** None. The conversion is the first commit of
  `looper-kinds-k99` for this file.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`. It sends the session to `grove/references/decompose.md` for
  the admission test, the response to stalled handoffs and the placement
  test. It names `BRIEF-FORMAT.md` for the format of a brief. It names the
  skill `decomposition-design`, and it binds without that skill.

## Purpose and when the skill applies

The skill makes a `planning` session turn a settled design into a task tree
that serves a bounded delivery. The session bounds the first useful outcome.
It finds the smallest working increments, and only then it cuts leaves.

A session applies the skill when a grove mandate names it, or when it runs a
`planning` session in a grove working tree. The kind normally runs with no
human present. It is the only kind that grows the tree from a design.

## What the skill makes the agent do

- **Load the common skill first.** The session loads `grove` by its bare
  name, or by the namespace under which it is actually installed. When it
  cannot find or read the skill, it follows the launch prompt's rule for a
  missing kind skill.
- **Bound the outcome.** The session states the useful result that the grove
  will deliver, and the acceptance that will show that it works. It matches
  that bar to the requested outcome and its material risks.
- **Keep what is binding.** Necessary safety checks and obligations that the
  human already agreed stay binding.
- **Stop when the bar is met.** When the bar is met and required work is
  settled, the session stops expanding the grove. Then the grove uses its
  normal finish procedure.
- **Keep a broader charter.** When the existing brief commits to a broader
  result, the session keeps its acceptance and its live remainder. Only the
  human's explicit agreement to a scope change ends them.
- **Search for working increments first.** Before it slices a design into
  leaves, the session searches actively for the smallest independently useful
  working increments. It orders them by dependency.
- **Give each obvious stage its own grove.** Such a stage leaves the product
  working. It delivers useful behaviour that a check can show, and its
  successor can build on it. Each such stage gets a separate grove.
- **Keep together what cannot work alone.** Changes that cannot independently
  leave the product working stay in one increment, even when their code edits
  lie in different modules.
- **Draw the boundary at product behaviour,** not at the location of the code
  or the scope of one design document.
- **Apply the search to every design,** including one from the
  `decomposition-design` skill. The search binds whether or not that skill is
  installed.
- **Cut leaves last.** Only then the session cuts the current increment into
  leaves of one session each. It ties each prerequisite to the next working
  behaviour and its finite handoff. For each prerequisite leaf, it names the
  working behaviour that the leaf completes or directly unblocks. It also
  names the present obstacle, and the finite handoff that lets the dependent
  leaf proceed.
- **Apply the placement test** of `grove/references/decompose.md` before it
  creates the leaves. Work that fits one leaf stays inline. Separate sessions
  that share the existing scope become ordered siblings. A new node needs a
  distinct subgoal, a joint completion condition and shared context.
- **Justify each node.** The session records why each proposed node earns
  another level. It assesses the reading burden from the root to each leaf.
- **Write the tree.** It writes the ordered task files, and only the node
  briefs that the placement test justifies, in the format of `BRIEF-FORMAT.md`.

## What the skill forbids

- Turning every imaginable refinement into a completion condition.
- Making a possible next increment into a leaf of this grove only because it
  is possible.
- Erasing the rest of a broader charter in silence with a smaller first
  delivery.
- Splitting into two groves a change that cannot leave the product working
  alone, such as a new schema and its only reader.
- Expressing dependency order by a new level. Dependency order alone belongs
  in sibling positions.

## What the skill leaves the agent free to do

- To judge which refinements the requested outcome and its risks need.
- To keep future improvements for a later grove or for the project's backlog.
- To judge what counts as an obvious stage, and how the design divides into
  increments.
- To choose among inline work, ordered siblings and a new node, by the
  placement test.

## Reasons that the skill gives

- The boundary is product behaviour, because a stage that leaves the product
  working is one that its successor can build on.
- A new schema and its only reader are one increment, because neither half
  works on its own.

## Readings that the cleanup settled

- **The finite handoff.** The original sentence "Tie each prerequisite to the
  next working behaviour and its finite handoff" stays. A reader could not say
  what the sentence asks the session to write. The integration
  `looper-kinds-k175` added what `grove/references/decompose.md` asks before
  the tree grows. The session names the behaviour that the leaf completes or
  directly unblocks. It also names the present obstacle, and the finite
  handoff that lets the dependent leaf proceed. The integration added no form,
  field or gate.
- **The design history.** The original said that `planning` is "the only kind
  with methodological force — the sole branch in the loop's Execute step".
  The common skill has no Execute step with branches today. It is a register
  of conditions. So the sentence names a structure that no longer exists, and
  the agent does not act on it. The cleanup removed it.
- **"Grows the tree generatively".** The original said that `planning` is the
  only kind that grows the tree generatively. The text now says that it is the
  only kind that grows the tree from a design. It writes the leaves and node
  briefs of a whole stage. Other kinds add a leaf when their own work surfaces
  one, as `grove/references/decompose.md` describes. The manifest row
  `planning-grows-generatively` pins no wording.
- **"The existing charter".** The original said "the existing charter". The
  earlier cleanups of the common skill replaced "charter" with "brief" for a
  node. The text now says "the existing brief".
- **The reading burden.** The original said "check the resulting root-to-leaf
  reading burden". The text now says "assess the reading burden". It adds that
  the burden is the briefs that a session reads on its way from the root of
  the tree to its leaf. The
  common skill's bootstrap reads the brief chain from the root to the leaf.

## Names that changed

| Original name | Name now | Where |
|---|---|---|
| "the shared spine" | "the common skill" | The load paragraph |
| "(AFK)" | "normally runs with no human present" | The paragraph on the kind |
| "the existing charter" | "the existing brief" | "Bound the first useful outcome" |
| "the admission test for further work" | "the test that admits further work" | "Bound the first useful outcome" |
| "every handoff remains green" | "every handoff leaves the checks passing" | "Find the working increments" |
| "session-sized leaves" | "leaves of one session each" | "Find the working increments" |
| "root-to-leaf reading burden" | "the reading burden", with what a session reads | "Find the working increments" |

The cleanup also added an opening paragraph that says what the session does.
It explains a grove, a leaf, a node, a brief and a kind, and it defines a
working increment before the section uses it. It kept "leaf", "node", "kind"
and "grove", the names that Grove's programs use in their commands. The load
instruction is now the second paragraph, after the opening, as in the kind
skills of the other folders.

## The rule move

The design of `core-rules-move-k164` moves no text of this skill.

## Open points

- The owner approved plain descriptions for the four kind skills of this
  folder in `looper-decisions-k100`, with the phrases that the session
  changed. `looper-changes-k101` wrote them into the front matter.

## Pinned wording

- The folder's conformance manifest pins "When that bar is met and required
  work is settled, stop expanding the grove", row
  `bounded-outcome-and-stop`. It still matches.
- `looper/crates/grove-llm/tests/composition_guidance.rs` pins "smallest
  independently useful working increments", "order them by dependency",
  "separate grove" and "cannot independently leave the product working".
  Each still matches.
- `looper/crates/grove/tests/plugin_fallback.rs` pins the binding sentence
  "the search binds whether or not that skill is installed", and the
  bare-name text from "grove is the bare skill name" to "a missing kind
  skill". Both still match.
