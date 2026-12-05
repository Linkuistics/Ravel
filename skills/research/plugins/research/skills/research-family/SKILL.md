---
name: research-family
description: The procedure that the research-a and research-b session kinds share — what a survey owes and what the pair owes each other. Use when the grove-research-a or grove-research-b skill directs you here.
harnesses: [any]
---
- **research-a** and **research-b** (both AFK) — a survey of literature and
  prior art that cites its sources and seeks breadth. The session does no
  grilling, and it does not grow the tree. The two kinds follow one
  discipline. They differ only in what the owner's policy launches for each.
  So a single survey that needs no second corpus is `research-a`.

## What the survey owes

- **A citation per failure-mode claim.** "That tool had this problem", without
  an issue link, a thread quote or a post-mortem, is mood, not evidence. Cite
  primary sources. A later ADR builds its rationale from those citations.
- **A walk-away check per system.** For each prior tool, answer this question:
  with the tool uninstalled, what is still legible? It is the cheapest
  invariant to demand, and the most revealing. It separates the architectures
  that can be borrowed from the ones that cannot.
- **An explicit note where the search found silence.** "No primary source
  found" is a finding. The absence is a confidence signal. Its record stops a
  later reader from running the same fruitless search again.

## What the pair owes each other

**Both researchers get the same brief.** The pair buys breadth. Breadth comes
from the difference between the corpora, not between the questions. Two briefs
produce two surveys that you cannot union.

**Neither researcher is adversarial.** If you frame the second researcher as
"find what the first got wrong", you discard the breadth that you paid for.
You also bias the second survey toward the frame of the first. Both
researchers seek breadth. The adversarial move belongs to `combine-research`.

**The kind decides where you write.** The two leaves of a pair share one slug,
and without this rule they would clobber each other. `research-a` writes
`docs/research/<slug>-a.md`, and `research-b` writes
`docs/research/<slug>-b.md`. A solo `research-a` still writes `-a.md`, and a
`-b` survey added later renames nothing.
