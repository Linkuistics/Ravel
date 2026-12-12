# simplifying-a-repository-while-preserving-its-contracts: intended semantics

This record states what the skill `simplifying-a-repository-while-preserving-its-contracts` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is
any session that simplifies a mature repository. A review compares each
cleanup of the skill with this record. A change that would make the record
false is substantive, and the owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93`. That text comes from the original, the snapshot
that the section "Sources" names. The cleanup of `project-tools-k91`
converted the skill by the writing rules. Then it added an opening and plain
statements of the skill's names, and it replaced some words with more
explicit ones. The section "Names that changed" lists them.

Three of those word swaps changed a rule. The integration
`project-tools-k154` restored the three rules in plain words. After that
integration, the cleanup changes no rule.

The owner then approved two changes for this skill. The section "Changes
that the owner approved" states them.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it, at
  `packs/engineering/plugins/engineering/craft/simplify-project/SKILL.md`. The
  directory holds that one file. That commit holds the trunk of the
  EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from `plugins/linkuistics/skills/simplify-project/`
  in Grove commit `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's
  `README.md` names that commit.
- **Upstream.** The skill adapts no upstream text. `plugins/engineering/PROVENANCE.md`
  says that it had no section in Grove's provenance file, and it has none
  there.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file and changed no byte. Then `project-tools-k91` converted
  the file and cleaned it up, and `project-tools-k154` integrated its
  review.
- **Dependencies.** The skill names the deletion test of the skill
  `designing-code-structure-and-interfaces`, in `skills/design/`. It also names the skill
  `recording-decisions`, in `skills/process/`. It named `decision-records`
  until `design-changes-k107` merged that skill into `recording-decisions`.

## Purpose and when the skill applies

The skill makes an agent reduce what a repository must maintain now. The goal
is fewer maintenance obligations and clearer ownership, not a large negative
line count. The agent must not hide a change of behaviour inside that work.

The skill applies to a mature repository that accumulated duplicate documents,
historical plans, stale experiments or compatibility scaffolding. It applies
also to structure that no longer earns its maintenance cost. The
description in the front matter says the same in plain words. It tells the
agent to simplify a mature repository and to keep every behaviour that its
consumers rely on.

The contract that the work preserves is wider than runtime logic. It covers
commands, help text, configuration, persisted formats, installer paths,
package contents, release mechanics, embedded content and documented
integration points.

## What the skill makes the agent do

- **It writes the preservation ledger first.** Before it proposes deletions,
  it defines the allowed change. It records each surface that exists in the
  project from four groups:
  - Public commands, flags, output, errors and exit status.
  - Configuration, defaults, environment variables, persisted formats and
    supported migrations.
  - Packages, binaries, workspace membership, dependencies, installers and
    release artifacts.
  - Embedded or generated content, automation, examples and downstream
    integrations.

  For each surface, it records the consumers, whether the work preserves or
  changes it, the evidence, the destination and how it checks the claim. The
  example table has six columns, and its one row is `tool --help`.
- **It takes a baseline before it edits.** It runs the existing checks and
  captures representative public outputs. It records the failures that
  existed before the edit separately.
- **It claims equivalence only from a comparison.** A green suite after the
  change proves current correctness. Only a comparison of before and after
  supports a claim of equivalence.
- **It separates an observable change.** When simplification requires an
  observable change, the agent puts it in a separate ledger and a separate
  change. It names that change as compatibility work.
- **It maps ownership and reachability.** It inventories top-level products,
  entry points, packages, scripts, documentation, local or generated state,
  and release paths. For code reachability, it prefers structural graph tools
  or language tools. For paths, links, configuration, manifests, comments and
  non-code consumers, it uses text search. It checks downstream repositories
  and published paths where the project exposes them.
- **It takes the deletion condition from authority.** The original calls it
  the exit criterion. The agent sets it from the project's support policy and
  from an authorised contract owner.
- **It asks when the answer matters.** It asks the contract owner when the
  answer would change the outcome for a candidate. The original says "Ask
  them". The section "Open points" gives the reading.
- **It defers only for a real gap.** It uses **Defer** only where the
  authority or the evidence is genuinely unavailable.
- **It retains an implementation unless a shim covers it.** It replaces an old
  implementation with a thin compatibility shim only when the shim preserves
  its complete public interface. Otherwise, it retains the old
  implementation.
- **It gives each subject one canonical owner.** A useful default for
  documentation places each subject:
  - Orientation and installation in the root README.
  - Commands and workflows in a usage guide.
  - Settings and local state in a configuration guide.
  - Current design and binding rationale in an architecture guide or a
    focused ADR.
  - Recurring operator procedures in a release or maintenance runbook.
  - Component-specific operation beside the owning component.

  It adapts the set. It organises by reader intent and ownership.
- **It classifies each candidate with evidence.** It gives each candidate one
  of five outcomes, which the original calls dispositions:
  - **Keep:** current contract, live migration or adapter, unique binding
    rationale, operational procedure, licence or provenance.
  - **Fold:** a current fact is duplicated or fragmented. The agent selects
    one owner, and it migrates every unique fact and stable anchor.
  - **Move:** the artifact has a clear component owner. The agent reconciles
    the internal and external consumers of its path.
  - **Delete:** the artifact has no supported consumer, and its durable
    conclusions already have a home. Version control is the only reason to
    retain the narrative.
  - **Defer:** reachability, compatibility policy, ownership or legal
    provenance remains uncertain.
- **It applies two other skills.** It uses the deletion test from
  `designing-code-structure-and-interfaces` for modules and abstractions. It uses
  `recording-decisions` when it prunes ADRs.
- **It knows the typical candidates to delete.** They are completed plans,
  superseded specs, task logs, research whose durable findings were promoted,
  stale generated state, one-off experiments, unreachable packages and their
  dependency closure.
- **It retains a compatibility adapter while something crosses it.** That is
  a supported input, a persisted format or a downstream consumer.
- **It designs the target state before it deletes.** It writes down five
  things:
  - The target set of products, packages, binaries and dependencies.
  - The canonical owner of each retained fact.
  - A map from each old path and anchor to its new one.
  - The evidence for each deletion.
  - Every observable difference that the contract owner approved.
- **It prefers fewer, deeper documents and modules.** It prefers them over
  one giant document or a prettier folder tree.
- **It works in five ordered steps:**
  1. It creates or reshapes the canonical owners. It migrates into them the
     unique current facts, invariants, failure modes, provenance and stable
     anchors.
  2. It reconciles inbound references: source comments, tests, help, READMEs,
     manifests, automation, packaging, catalogues and release instructions.
  3. It moves component-owned material beside its owner. When that makes
     review clearer, it moves the material apart from any rewrite of its
     meaning.
  4. It deletes superseded artifacts. It deletes a dead executable or package
     as one complete maintenance obligation. That covers the source, the
     workspace and build entries, the dependencies, the tests, the packaging
     and the lockfile residue.
  5. It updates the changelog and any user-facing migration or deprecation
     guidance.

  The order matters. The table of mistakes calls "Deleting before
  consolidation" a mistake.
- **It keeps each slice reviewable and reversible.** The repository's own
  version control makes it reversible. The agent runs the relevant checks
  after each slice.
- **It proves the result:**
  - It runs formatting, linting, tests, builds and repository-specific
    checks again.
  - It compares the ledger's public outputs, schemas, defaults, package
    metadata, binary list, installed tree and release artifacts before and
    after.
  - It runs installers, migration paths, packaging and release dry runs in
    isolated temporary environments.
  - It searches for every name, path, slug, anchor, package and dependency
    that the work removed. That includes an old name or path that a move or a
    rename removed, and not only a deleted one. It classifies each
    intentional hit that is history only, such as a changelog entry. <!-- tc: depart synonym-rotation because the record states the difference between "removed" and "deleted" -->
  - It checks documentation links, anchors, navigation, ownership statements
    and contradictions between canonical guides.
  - It inspects the final diff and the version control status for unrelated
    files and tool-generated residue.
- **It finishes only when six conditions hold.** The contract owner approved
  every contract difference. Every deletion has evidence. Every retained fact has one
  canonical owner. Live references resolve. Supported migrations still work.
  The repository has fewer concepts to maintain.
- **It applies the seven corrections of the table "Common mistakes".** It
  includes help, paths, packaging, embedded content and operations in the
  contract. It promotes current lessons and lets version control hold the
  narrative. It establishes canonical owners and migrates unique facts before
  it deletes. It checks release, automation, documentation and downstream
  consumers. It optimises maintenance obligations and interface depth. It
  requires support-policy and consumer evidence before it deletes
  compatibility. It captures baselines and compares observable surfaces.

## What the skill forbids

- The agent does not hide a change of behaviour inside the cleanup.
- It does not treat "no runtime logic changed" as equivalence.
- It does not treat a green suite after the change as a claim of
  equivalence.
- It does not treat any search depth or deprecation duration as proof that no
  external consumer exists.
- It does not assume that the requester holds the authority over the
  contract.
- It does not use **Defer** for a question that nobody asked.
- It does not replace an implementation with a shim that loses part of the
  public interface.
- It does not create empty documentation categories.
- It never organises documents by the order in which the facts were
  discovered.
- It does not treat a compatibility adapter as stale only because it is old.
- It never tests destructive install behaviour against the operator's real
  home or live configuration.
- It does not keep historical artifacts "for context".
- It does not delete before consolidation.
- It does not take the absence of callers in the repository as proof that
  nothing uses an artifact.
- It does not optimise for line count. The count of deleted lines and files
  is a supporting metric, never the acceptance test.
- It does not run tests only after the change.

## What the skill leaves the agent free to do

- The agent decides which surfaces exist in the project, and which rows the
  ledger needs.
- It adapts the default set of documents to the project.
- It chooses the graph tools, language tools and text searches.
- It decides when to move material apart from a rewrite of its meaning, by
  whether that makes review clearer.
- It sizes each slice, within reviewable and reversible.
- It decides whether to ask the contract owner, by whether the answer would
  change an outcome.

## Reasons that the skill gives

- Version control already holds the past, so the repository need not keep a
  narrative only for history.
- A green suite after the change proves current correctness only.
- No search depth or deprecation duration proves an external consumer
  absent.
- Every link can resolve while the prose still names an owner, a package or
  an install path that no longer exists.
- Consolidation succeeds when a reader or a caller has fewer surfaces to
  learn, and the necessary behaviour and rationale stay available.
- An old compatibility adapter can still carry a supported input, a persisted
  format or a downstream consumer.

## Changes that the owner approved

The owner approved two changes on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds each decision in the
owner's words and the full text of each approved change.

- **The contract owner approves each visible difference.** The skill named
  an authorised contract owner for the condition of a deletion. It did not
  say who approves an observable difference, so an agent could take the
  request or its own judgement as the approval. Now the target state lists
  "Every observable difference that the contract owner approved". The first
  condition of completion reads "The contract owner approved every contract
  difference".
- **A plain description.** The description in the front matter now says
  what the skill does, in the words of the body. The original said
  "Contract-preserving project simplification", "surface", "reconcile every
  consumer" and "earns its maintenance cost". The new phrase "update or
  preserve every reference that a consumer uses" names the concrete action.
  The preservation ledger of the body still covers every other way that a
  consumer meets the change.

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| "the repository's **maintained present**" | "**what the repository must maintain now**" | The opening |
| "obscuring a behaviour change" | "hide a change of behaviour inside that work" | The opening |
| "remove" | "delete" | The description, "Design the target state", step 4, the supporting metric and the table of mistakes. "Prove the result" keeps "removed", because its search also covers a move or a rename |
| "verified" | "check" | The ledger |
| "exit criterion" | "the condition for deleting a surface that external consumers may use" | "Map ownership and reachability" |
| "disposition" | "outcome" | "Map ownership and reachability" and "Classify with evidence" |
| "reader intent" | "what the reader wants to do" | "Map ownership and reachability" |
| "VCS" | "version control" | The table of outcomes, the steps, "Prove the result" and the table of mistakes |
| "the narrative" | "its history" or "the history" | The row **Delete** and the table of mistakes |
| "semantic rewrite" | "rewrite of its meaning" | Step 3 |
| "Exercise installers" | "Run installers" | "Prove the result" |
| "intentional history-only hits" | "each intentional hit that is history only" | "Prove the result" |
| "Trusting no in-repo callers" | "Taking the absence of callers in the repository as proof" | The table of mistakes |
| "Running only post-change tests" | "Running tests only after the change" | The table of mistakes |

The cleanup also added these explanations:

- An opening that says what the skill makes the agent do, and when it
  applies.
- A statement of the contract and of a consumer.
- A statement of the preservation ledger and of a surface.
- A statement of a canonical owner and of a stable anchor.
- A label on the example row of the ledger.

The cleanup kept four names. Other documents of this repository use
"preservation ledger", and the design spec
`decomposition-existing-system.md` links the anchor of the heading "Map
ownership and reachability". The five outcomes Keep, Fold, Move, Delete and
Defer stay, because the agent writes them when it classifies. "Surface" and
"canonical owner" stay, because they are common words in software, and the
text now explains each one where it first appears.

## Open points

The owner's decisions closed two open points of the cleanup: who approves a
contract difference, and the old words of the description. Two points stay.

- **The reading of "Ask them".** The original says "Ask them when their
  answer would change a removal's disposition". The sentence before it names
  the requester and an authorised contract owner. The cleanup reads "them" as
  the contract owner, because the requester may lack the authority.
- **The column "Evidence required".** For **Fold** and **Move**, the column
  also gives the action. The cleanup kept the table as it is.

## Pinned wording and other documents

The folder's conformance manifest pins no phrase of this skill, and no check
of the folder reads it.

Other documents of this repository name the skill. The design skill
`decomposition-design` and its specs extend its preservation ledger, and they
apply its rule on consumers and support policy. The spec
`skills/design/docs/specs/decomposition-existing-system.md` links the anchor
`#map-ownership-and-reachability`. The research documents in
`skills/design/docs/research/` quote the text at Grove's path
`plugins/linkuistics/skills/simplify-project/SKILL.md`. Version control holds
that text.
