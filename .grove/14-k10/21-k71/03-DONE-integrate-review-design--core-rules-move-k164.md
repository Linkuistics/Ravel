# core-rules-move-k164

**Integrates:** core-rules-move-k163

## Goal

Triage the findings of `core-rules-move-k163` against the owner's agreed
design, and apply the findings that meet the acceptance or material-risk
threshold. Leave the design ready for the conversion and cleanup leaves.

## Context

- Read the findings from the commit that names `core-rules-move-k163`.
  This task's body does not restate them.
- The reviewed producer is `core-rules-move-k94`, commit `90450767`.
- That producer's running log holds the owner's decisions and restatement.
  Its design artifacts are `docs/adr/skills-are-layered-by-subject.md`,
  `docs/adr/project-data-has-one-naming-grammar.md` and the reworked
  dependency and placement records under `looper/docs/adr/`.
- The brief chain and `review-method-k29`, question 10 and its follow-up,
  state the acceptance contract.

## Done when

- Each finding is verified against its source and classified as an unclear
  contract, a valid issue, a visible trade-off or noise for want of context.
- The accepted findings are applied to the design and its downstream task
  notes. The records form a coherent current design, and their citations
  agree with it.
- Any remaining work has an explicit owner. Substantial redesign follows
  the integration procedure instead of being applied without review.

## Notes

This is design integration. The later application leaf owns the production
rule move, the rename and the conformance runner changes. Keep the owner's
agreed outcome and the scope of the conversion and cleanup leaves explicit.

## Decisions (running log)

**The basis of the triage.** The findings are in commit `7e6f2dc5`. The
session checked each one against the producer's files at `90450767` and the
current source. The review changed nothing outside `.grove/`, so the two
agree.

**F1 is a valid issue, and the session changed the design.** The cited lines
hold Grove operations inside the moving files. `DOCUMENT-CONTRACT-FORMAT.md`
puts a contract's path in a leaf body or node brief, and it cuts a reader
checkpoint as a `requirements` leaf after `proof`. `SPEC-FORMAT.md` has a
`design` task write a spec. It also reads the upstream `requirements` leaf
and puts seams in a node brief.

`ADR-FORMAT.md` cites brief chains and
Grove's constraints. The figure, exchange and teaching rules name Grove kinds
as their scope. A move by whole file would delete those operations or break
the dependency direction.

- The layering record gains the section "How a moved file splits". It names
  the general guarantee, the Grove part that stays and its owner for each
  mixed rule.
- The node brief gains the map "The rule move, row by row", keyed by rule ID.
  A script checked it against the manifest: each of the 69 rows appears, and
  the ten rows that stay are named.
- The common skill's claim that it names no kind of session became exact. Its
  rules bind any kind, and it names a kind only as part of the machinery. The
  checkpoint cut needs that, because it names `requirements` and `proof`.
- This change is not a redesign. It keeps the four layers and every current
  obligation, and it moves no rule to a new layer.

**F2 is a valid issue, and the session changed the design.** *Human-facing
communication* in `SKILL.md` binds every reply, and no manifest row pins it.
The list of moving text left it out. `references/grove.md` makes it the
fallback of `technical-communication`, which conflicts with the rule that a
general rule is loaded.

- The section goes to the skill for talking with a person, with its citation
  of `technical-communication`. The common skill loads that skill in every
  session.
- The writing rules cannot receive it, because the screen would run their
  part again. That skill's role is now wider than a decision, so the sitting
  hears that when it names the skill.
- Each moved citation leaves the registry of `plugin_fallback.rs`, and the
  receiving folder pins it as a manifest row. The dependencies record says so.
  It also no longer claims that Grove owns the seam rules, which move with the
  format of specs.

**F3 is a valid issue, and the session changed the design.** In
`skills/scripts/conformance.awk`, only `grove-*` skills become kinds. A row
that binds no kind counts as unbound and gets no path check. The pack
contract defines its runs by pack kinds only.

The section "Checks" of the
layering record now defines both halves of a general row. It also says what
each run proves and what stays outside the check. A moved row that binds no
kind fails. `looper-changes` gets four controls that it must see fail.

**F4 is an unclear contract, and the session stated the contract.** The
naming record applied one grammar to every name. That grammar rejects
`_BRIEF.md`, `_<slug>.md`, the `--` separator and `.grove/`, which the record
also endorses. Its list of fixed names also left out `LICENSE`,
`Taskfile.yml`, `Cargo.toml`, `Cargo.lock` and the `.LICENSE` suffix that the
skill folders ship.

- The shared grammar now governs chosen tokens. Each family's spec states its
  structure, its reserved words and a list of fixed names.
- A name that an outside tool sets keeps its spelling. A name that the
  project sets is upper case. That is the owner's rule, made decidable by a
  list in each spec.
- The pack contract's layout section becomes the spec of skill folders. The
  `.LICENSE` suffix is listed as fixed under the owner's rule, because a
  person or a tool finds a notice by it. No file is renamed for it.

**A finding of this session: the layer test left a class undecided.** The
test said that a rule that binds outside Grove leaves Grove's skills. It also
said that every rule that is not about the two subjects stays. Rules of
general working practice satisfied both sentences. Examples are the Taskfile
rule, the checks of a claim about the repository and the provenance of a
measurement. This is an unclear contract.

- The placement record's layer test now asks both questions. Such a rule
  stays in Grove's skills, and the layering record says so.
- The owner's first principle may reach these rules. Moving them would widen
  the agreed design without the owner, so `looper-decisions` asks the owner.

**The review's other conclusions stand.** The seams of the three
communication skills, the receiving role of the charter rule and the Ravel
boundary needed no change. The judgement that only the draft stage runs again
holds. The draft stage is the only screened skill that loads the common skill.
The conditions of that judgement went into the layering record and
`looper-changes`.

**No further review chain.** The changes state the agreed design at the grain
of rules and checks. They choose no new layer and change no obligation. The
owner sees the named choices in `looper-decisions`, and `looper-changes`
proves the check by its controls.
