---
name: simplifying-a-repository-while-preserving-its-contracts
description: Simplify a mature repository, and keep every behaviour that its consumers rely on. Consolidate current documentation, and delete code and artifacts that are proven dead. Reduce the dependencies and directories, and update or preserve every reference that a consumer uses. Use it on a repository that accumulated duplicate docs, historical plans, stale experiments or compatibility scaffolding. Use it also for structure that costs more to maintain than it gives.
harnesses: [any]
---

# Simplify Project

This skill guides an agent that simplifies a mature repository. The agent
reduces **what the repository must maintain now**, and it does not hide a
change of behaviour inside that work. Apply it when the repository holds
duplicate documents, old plans, stale experiments or compatibility
scaffolding. Apply it also to structure that costs more to maintain than it
gives.

The goal is fewer maintenance obligations and clearer ownership, not a large
negative line count. Version control already holds the past.

The work preserves the project's contract: everything that a consumer of the
project can observe and rely on. A consumer is a user, a script, another
repository or a release process that uses the project. The contract is wider
than runtime logic. All of these are observable behaviour: commands, help
text, configuration, persisted formats, installer paths, package contents,
release mechanics, embedded content and documented integration points.

## Establish the preservation ledger

The preservation ledger is a table that defines the change that the work may
make. Write it before you propose deletions. Each row is one surface: a place
where a consumer meets the project, such as a command or a package. Record
each of these surfaces that exists in this project:

- Public commands, flags, output, errors and exit status.
- Configuration, defaults, environment variables, persisted formats and
  supported migrations.
- Packages, binaries, workspace membership, dependencies, installers and
  release artifacts.
- Embedded or generated content, automation, examples and downstream
  integrations.

For each surface, record its consumers and whether you preserve it or change
it. Record also the evidence, the destination and how you check the claim.
This example row shows the columns:

| Surface or artifact | Owner / consumers | Preserve or change | Evidence | Action / destination | Verification |
|---|---|---|---|---|---|
| `tool --help` | CLI users, docs | preserve | captured output | keep grammar | snapshot comparison |

**Before** you edit, run the existing checks and capture representative public
outputs. Record the failures that existed before the edit separately. A green
suite after the change proves current correctness. Only a comparison of before
and after supports a claim of equivalence.

If simplification requires an observable change, put it in a separate ledger
and a separate change. Name that change as compatibility work, and do not hide
it inside the cleanup.

## Map ownership and reachability

Inventory top-level products, entry points, packages, scripts, documentation,
local or generated state, and release paths. For code reachability, prefer
structural graph tools or language tools. For paths, links, configuration,
manifests, comments and non-code consumers, use text search. Check downstream
repositories and published paths where the project exposes them.

**No search depth or deprecation duration proves an external consumer absent.**
So set the condition for deleting a surface that external consumers may use.
Take it from the project's support policy and from an authorised owner of the
contract. Do not assume that the requester holds that authority.

Ask the contract owner when their answer would change the outcome for a
candidate. Use the outcome **Defer**, in the next section, only where the
authority or the evidence is genuinely unavailable. Do not use it for a
question that nobody asked.

Replace an old implementation with a thin compatibility shim only when the
shim preserves its complete public interface. Otherwise, retain the old
implementation.

Assign each subject one canonical owner: the one document or component that
holds its current facts. A useful default for documentation follows:

- Orientation and installation go in the root README.
- Commands and workflows go in a usage guide.
- Settings and local state go in a configuration guide.
- Current design and binding rationale go in an architecture guide or a
  focused ADR.
- Recurring operator procedures go in a release or maintenance runbook.
- Component-specific operation goes beside the owning component.

Adapt the set, and do not create empty categories. Organise by what the reader
wants to do and by who owns the subject. Never organise by the order in which
you discovered the facts.

## Classify with evidence

Give every candidate one of these five outcomes:

| Outcome | Evidence required |
|---|---|
| **Keep** | Current contract, live migration or adapter, unique binding rationale, operational procedure, licence or provenance. |
| **Fold** | A current fact is duplicated or fragmented. Select one owner, and migrate into it every unique fact and stable anchor. A stable anchor is a heading or link target that other documents link to. |
| **Move** | The artifact has a clear component owner. Reconcile the internal and external consumers of its path. |
| **Delete** | No supported consumer remains, and durable conclusions already have a home. The only reason to retain the artifact is its history, which version control holds. |
| **Defer** | Reachability, compatibility policy, ownership or legal provenance remains uncertain. |

Use the deletion test from `designing-code-structure-and-interfaces` for modules and abstractions. Use
`recording-decisions` when you prune ADRs.

These are typical candidates to delete:

- Completed plans and superseded specs.
- Task logs.
- Research whose durable findings were promoted.
- Stale generated state and one-off experiments.
- Unreachable packages, and their dependency closure.

A compatibility adapter is not stale only because it is old. Retain it while a
supported input, a persisted format or a downstream consumer still crosses
that seam.

## Design the target state

Before you delete anything, write down these five things:

- The target set of products, packages, binaries and dependencies.
- The canonical owner of each retained fact.
- A map from each old path and anchor to its new one.
- The evidence for each deletion.
- Every observable difference that the contract owner approved.

Prefer fewer, deeper documents and modules over one giant document or a
prettier folder tree. Consolidation succeeds when a reader or a caller has
fewer surfaces to learn, and the necessary behaviour and rationale stay
available.

## Execute in coherent slices

1. Create or reshape the canonical owners. Migrate into them the unique current
   facts, invariants, failure modes, provenance and stable anchors.
2. Reconcile inbound references. These are source comments, tests, help,
   READMEs, manifests, automation, packaging, catalogues and release
   instructions.
3. Move component-owned material beside its owner. When it makes review
   clearer, move it in a change of its own, apart from any rewrite of its
   meaning.
4. Delete superseded artifacts. Delete a dead executable or package as one
   complete maintenance obligation. That covers its source, its workspace and
   build entries, its dependencies, tests and packaging, and lockfile residue.
5. Update the changelog and any user-facing migration or deprecation guidance.

Keep each slice reviewable and reversible through the repository's own version
control. Run the relevant checks after each slice. Do not defer all feedback to the
end.

## Prove the result

- Run formatting, linting, tests, builds and repository-specific checks again.
- Compare the ledger's public outputs, schemas, defaults, package metadata,
  binary list, installed tree and release artifacts before and after.
- Run installers, migration paths, packaging and release dry runs in
  isolated temporary environments. Never test destructive install behaviour
  against the operator's real home or live configuration.
- Search for every name, path, slug, anchor, package and dependency that the
  work removed. That includes an old name or path that a move or a rename
  removed. Classify each intentional hit that is history only, such as a
  changelog entry. <!-- tc: depart synonym-rotation because "removed" is wider than "delete" here: it also covers an old name or path that a move or a rename removed -->
- Check documentation links, anchors, navigation, ownership statements and
  contradictions between canonical guides. Every link can resolve while the
  prose still names an owner, a package or an install path that no longer
  exists.
- Inspect the final diff and the version control status for unrelated files
  and tool-generated residue.

The work is complete when all of these are true:

- The contract owner approved every contract difference.
- Every deletion has evidence.
- Every retained fact has one canonical owner.
- Live references resolve.
- Supported migrations still work.
- The repository has fewer concepts to maintain.

The count of deleted lines and files is a supporting metric, never the
acceptance test.

## Common mistakes

| Mistake | Correction |
|---|---|
| Treating "no runtime logic changed" as equivalence | Include help, paths, packaging, embedded content and operations in the contract. |
| Keeping historical artifacts "for context" | Promote current lessons. Let version control hold the history. |
| Deleting before consolidation | Establish canonical owners, and migrate unique facts first. |
| Taking the absence of callers in the repository as proof | Check release, automation, documentation and downstream consumers. |
| Optimising line count | Optimise maintenance obligations and interface depth. |
| Deleting compatibility because it looks old | Require support-policy and consumer evidence. |
| Running tests only after the change | Capture baselines, and compare observable surfaces. |
