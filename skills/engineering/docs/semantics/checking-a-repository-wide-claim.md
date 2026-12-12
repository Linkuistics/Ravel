# checking-a-repository-wide-claim: intended semantics

This record states what the general skill `checking-a-repository-wide-claim`
makes an agent do, what it forbids the agent, and what it leaves the agent
free to do. The agent is any session that makes or corrects a claim about a
whole repository, or removes a false clause from prose. A review compares each
later change of the skill with this record. A change that would make the
record false is substantive, and the owner decides it.

The skill is new in `engineering-skills-k188`. That task moved its rules out
of Grove's common skill, `grove`, by the design of `practices-move-k176`, as
`practices-move-k182` changed it, and the owner's decisions in
`looper-decisions-k100`. The owner named the skill when that design was
agreed on 9 December 2026. The move changed no rule. It replaced Grove's
words with words for any session, as
`docs/adr/skills-are-layered-by-subject.md` directs.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it, in
  the section "Verifying a claim about the repo itself" of
  `looper/plugins/grove/skills/grove/references/execute.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** The rules adapt no upstream text.
- **Changes before the move.** The conversion `spine-loop-conversion-k112`
  and the cleanup `spine-loop-k95` reworded the section by the writing rules.
  The cleanup added the worked example of a control that fails, and the
  definition of a candidate token. The record
  `skills/looper/docs/semantics/grove.md` gives the names that the cleanup
  changed.
- **The move.** The section became this skill's `SKILL.md`, under five
  headings.

## Purpose and when the skill applies

The skill lets a session make a claim about a whole repository that a search
supports. The session reads it before it makes or corrects such a claim, and
before it removes a false clause from prose. The description names both
occasions. The second is the earliest moment of the rule on a rescued clause,
which can apply with no claim at all.

A Grove session reaches the skill through a directed load. The register of
Grove's common skill loads it before a claim about the whole repository, and
before a session removes a false clause from prose.

## What the skill makes the agent do

- **Check that the output resembles the request,** not only that the command
  exited 0. A clean result can mislead in four ways. A flag can mean
  something else, and the search space can exclude the target. Rendered
  output is the wrong surface. A pattern that matches nothing anywhere reads
  like a clean repository.
- **Turn a clean result into evidence with two controls.** A positive control
  finds something known to be present with the same command and flags. A
  cross-tree control finds the class where it legitimately lives.
- **See each control fail first.** Before the session credits a clean read,
  it watches each control return dirty against a subject known to be wrong.
  A mutation of the pattern, the flags or a scratch file is enough.
- **Enumerate, then classify.** The session extracts every candidate token
  from the whole surface and classifies each one. It does not sweep a list of
  patterns. The claim decides what a candidate is.
- **Sweep the claim's whole scope.** The session searches for what the claim
  names, not a file list or a path scope. That reaches the files in no tree,
  such as a root manifest or a dotfile. When a finding names a section, the
  session also sweeps the abstract, the table and the overview.
- **State a structural fact, not a count of the claim itself.** The session
  says not to replace that fact with a count.
- **Check a rescued clause before it removes a false one.** The session
  checks whether the true clause beside the false one reads as true only in
  its company.

## What the skill forbids

- No clean search taken as evidence without controls.
- No control credited before the session saw it fail.
- No sweep of a pattern list in place of enumeration.
- No document that proves a claim with a count of itself.

## What the skill leaves the agent free to do

- The choice of tool, pattern and mutation for each control.
- How to enumerate the candidates of a claim.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in its
provenance comment. No Grove operation stays: the register line of
`grove/SKILL.md` directs the load at both occasions.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| "Verifying a claim about the repo itself", a section | "Checking a repository-wide claim", with five headings | the title |
| "The name of `.grove/` has a leading dot, and ripgrep skips such a directory without `--hidden`" | "A directory whose name starts with a dot is hidden, and ripgrep skips such a directory without `--hidden`" | the second way that a clean result can mislead |
| the retired command `grove-old`, and `grove-llm` in the positive control | `old-tool` and `new-tool` | the worked example |

The example names no hidden directory. A code span that starts with a dot and
holds a slash is a path that the conformance runner cannot classify, unless it
is under `.grove/`.

## Pinned wording

The engineering manifest pins six rows of this skill.

| Row | Pinned phrase | Trigger |
|---|---|---|
| `verify-repo-claims-with-controls` | "clean-here plus dirty-there cannot be produced by a broken instrument" | the register line on a claim, in `grove/SKILL.md` |
| `control-must-be-seen-to-fail` | "A control that has never been seen to fail is not a control" | making a claim, in this skill |
| `enumerate-then-classify` | "Enumerate, then classify. Do not sweep a pattern list" | making a claim, in this skill |
| `sweep-scope-is-the-claim` | "The sweep's scope is the claim's scope" | making a claim, in this skill |
| `no-self-invalidating-count` | "Never document a claim with a count of itself" | making a claim, in this skill |
| `check-the-rescued-clause` | "A clause rescued by its neighbour is not correct" | the register line on deleting prose, in `grove/SKILL.md` |

The design folder's `choosing-design-checks-and-implementing-from-checked-models` repeats the first phrase in
`references/instruments.md`. No conformance run reads that folder's `craft/`
skills, so the phrase has one owner in each run. The design folder's cleanup
replaces that copy.
