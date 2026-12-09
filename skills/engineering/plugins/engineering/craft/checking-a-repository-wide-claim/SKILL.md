---
name: checking-a-repository-wide-claim
description: Check a claim about a whole repository, such as 'every X is now Y' or 'that pattern is gone'. Each check has a control that must fail on a known defect. Use before you make or correct such a claim, or remove a false clause from prose.
harnesses: [any]
---

<!-- Provenance: these rules come from Grove's common skill, `grove`: the
     section "Verifying a claim about the repo itself" of its
     references/execute.md. They moved here with their Grove words made
     general. -->

# Checking a repository-wide claim

This skill lets a session make a claim about a whole repository that a search
supports. Read it at these moments:

- Before you make or correct a claim about the whole repository.
- Before you remove a false clause from prose. The last section of this skill
  covers that case.

## A clean search is not evidence

A repo-wide claim about your own codebase, such as *"every X is now Y"* or
*"that pattern is gone"*, is not evidenced by a clean grep. **Check that the
output resembles what you asked for, not merely that the command exited 0.** A
clean result can mislead in these ways:

- The flag you meant is often a different flag. In ripgrep, `-E` is
  `--encoding` and `-r` is `--replace`. So `rg -rn '<pat>' .` succeeds and
  prints every match with the pattern substituted away.
- The search space may exclude what you are searching for. A directory whose
  name starts with a dot is hidden, and ripgrep skips such a directory without
  `--hidden`.
- Rendered output is the wrong surface to scrape.
- A well-formed pattern that matches nothing *anywhere* reads exactly like a
  clean repo.

## Controls

**Two controls turn a clean result into evidence.** A clean result finds no
match, and a dirty result finds one. A broken instrument reads
clean *everywhere*, so clean-here alone proves nothing. But clean-here plus
dirty-there cannot be produced by a broken instrument.

- A **positive control**: the same command with the same flags must find
  something you know is present in the same trees.
- A **cross-tree control**: the same pattern must still find the class where it
  legitimately lives. Examples are the docs that discuss it and the fixtures
  that illustrate it.

**A control that has never been seen to fail is not a control.** Take a positive
control that would find something whatever the tree held. Take also a
cross-tree control whose pattern matches everywhere. Each reads exactly the same
whether or not the instrument works. That is the one property that the controls
were introduced to exclude.

Before you credit the clean read, watch each control return **dirty** against a
subject that you know is wrong. A deliberate mutation of the pattern, of the
flags or of a scratch file is enough, and it costs one command. Until you have
seen it fail, a control and the broken instrument it was guarding against are
the same observation.

To see a control fail is to see it return dirty on such a subject. For example,
take the claim that no file under `docs/` still names a retired command,
`old-tool`:

- **The clean read.** `rg -n --hidden 'old-tool' docs/` finds no match.
- **The positive control.** `rg -n --hidden 'new-tool' docs/` must find a
  match, because `docs/` still names that command.
- **The cross-tree control.** `rg -n --hidden 'old-tool' changelog/` must
  find a match, because the changelog records the removal.
- **The deliberate defect.** A scratch copy of one file of `docs/` gets the
  added line `old-tool`. The command of the clean read, run on that copy,
  must report that line.

The deliberate defect is a mutation of a scratch file. It shows that the
command and the flags that the controls share can return dirty on a subject
that you know is wrong.

## The scope of the search

**Enumerate, then classify. Do not sweep a pattern list.** A list of patterns is
complete only as far as the list. To re-run it with a longer list moves the leak
instead of closing it. Extract *every* candidate token from the whole surface,
and then classify each one. That method is complete by construction, and it
finds the related class of cases that nobody thought to list.

The claim decides what a candidate token is. For the claim that a module is
gone, a candidate is each token shaped like a module name, in every tree.
Classify each candidate against the modules that exist on disk.

**The sweep's scope is the claim's scope.** Three narrowings happen without
anyone deciding to narrow anything. Each one was accepted as *done*, and then it
leaked:

- **Grep the claim, not a file list.** A file list is written *before* the work
  and goes stale. The claim names the stale thing itself, so a search for what
  the claim names finds that thing in any file.
- **A path scope goes stale the same way.** It can never reach the files that
  are in **no** tree at all, such as a root manifest or a dotfile.
- **A finding against a *section* does not reach the summary layer.** A summary
  covers several sections, and an edit to one section leaves the summary untouched.
  So when a finding names a heading, sweep the abstract, the table and the
  overview too.

## Stating the result

**Never document a claim with a count of itself.** *"The string occurs three
times, only one is a heading"* is self-invalidating as soon as the sentence that
states it adds another occurrence. State the structural fact instead, such as
*only the heading is ever a whole line*. Say explicitly not to replace it with a
count.

## Removing a false clause from prose

<!-- tc: depart synonym-rotation because "correct" is an adjective in the pinned rule statement, not the verb "fix" -->
**A clause rescued by its neighbour is not correct.** It is load-bearing on the
sentence that you are about to remove. Before you remove a false clause, check
whether the true one beside it only reads as true in its company.
