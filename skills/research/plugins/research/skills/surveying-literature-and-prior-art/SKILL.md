---
name: surveying-literature-and-prior-art
description: The procedure that the research-a and research-b session kinds share. It states what each survey must contain, how the two surveys of a pair relate, and which file each kind writes. Use when the grove-research-a or grove-research-b skill directs you here.
harnesses: [any]
---

# The shared procedure of a research survey

This skill holds the procedure that two Grove session kinds share:
**research-a** and **research-b**. A session of either kind surveys the
literature and the prior art on one question. Its survey cites its sources,
and it looks for breadth. This skill states what each survey must contain,
how the two surveys of a pair relate, and which file each kind writes.

Grove keeps a workstream, a grove, as a tree of task files. A leaf is one task
file, and one session does its whole work. A kind is the type of session that
a leaf runs, and each kind has its own skill. Two leaves of the kinds
`research-a` and `research-b` form a pair when they survey the same question.

## What the two kinds do

Both kinds normally run without a human. Like every Grove session, a session
of either kind may still stop and ask a person, as the `grove` skill allows.
A research session does not interview a human. It does not create leaves for
new work that it finds. When its question proves too big for one session, it
decomposes its own leaf, as Grove's common skill directs. Every part adds to
the one file that its kind writes.

The two kinds follow one discipline. They differ only in what the owner's
configuration starts for each kind, such as the harness and the model. So a
single survey that needs no second body of knowledge is a `research-a` leaf.

## What each survey must contain

- **A citation for each claim about how a tool fails.** A claim such as "that
  tool had this problem" needs a link to an issue, a quotation from a
  discussion thread or a post-mortem. Without one, the claim is an impression,
  not evidence. Cite primary sources. A later architecture decision record
  (ADR) builds its reasons from those citations.
- **A check of what stays readable without each tool.** For each earlier tool
  that the survey covers, answer this question: with the tool uninstalled,
  what is still readable? Readability without the tool is the cheapest
  property to require, and it reveals the most. It separates the designs that
  can be borrowed from the designs that cannot.
- **A note for each case where the search found no primary source.** "No
  primary source found" is a finding. Name the places that the search looked
  in and the terms that it used. For each place, also name a known item that
  the same search method found there. Those items show that the search could
  find a match. The absence tells a reader how much confidence a claim
  deserves. With the places and the terms, the note also stops a later reader
  from running the same fruitless search again.

## How the two surveys of a pair relate

**Both researchers get the same task text.** A pair exists to widen the
search. The width comes from the difference between the knowledge that the
two researchers bring, not from different questions. Two different task texts
produce two surveys that the combining session cannot merge into one.

**Neither researcher looks for the other's errors.** Suppose that the second
researcher's task is "find what the first got wrong". That task loses the
breadth that the pair pays for. It also pulls the second survey toward the way
that the first survey framed the question. Both researchers look for breadth.
The challenge of the surveys' claims belongs to the session that combines
them, of the kind `combine-research`.

**Each researcher builds its survey from its own search.** Do not open the
other survey's file, even when it is already in the working tree. This rule
also holds for a `-b` survey that a later leaf adds after the `-a` survey
exists. A survey that starts from the other survey takes on its frame and its
sources. The pair then loses its breadth.

**The kind decides the file that you write.** The two leaves of a pair have
the same name, which the paths below show as `<slug>`. Without this rule, each
survey would overwrite the other's file. A `research-a` session writes
`docs/research/<slug>-a.md`, and a `research-b` session writes
`docs/research/<slug>-b.md`. A `research-a` leaf without a pair still writes
the `-a.md` file, and a `-b` survey added later renames no file.
