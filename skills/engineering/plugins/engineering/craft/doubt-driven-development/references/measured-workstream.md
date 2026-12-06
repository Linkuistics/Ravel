# The measured workstream: where the body's figures come from

The rules in `SKILL.md` cite counts from **one** workstream. It is the Grove
campaign of formal modelling that `Linkuistics/grove` records in
[`docs/review-yield.md`](https://github.com/Linkuistics/grove/blob/main/docs/review-yield.md)
and [`docs/candidate-lessons.md`](https://github.com/Linkuistics/grove/blob/main/docs/candidate-lessons.md).
Read this file when you want to know how hard a figure leans, or whether it
transfers. Nothing here changes what you do. The body carries the rules.

**One Grove task tree, one subject matter, one operator**, in a repository
whose whole purpose was rigour about evidence. **The rates are rates there.**
What transfers is the structure that they expose, not the numbers.

## Two channels, two instruments

- **Tree-level (`T`):** nine chains. Each chain is a review session, a
  `review-*` leaf, and the session that acted on its findings, an
  `integrate-review-*` leaf. This channel is derived. It extracts every heading,
  top-level list item and table row from the eighteen review and integration
  bodies, by their Markdown block structure. The counting rule was set before
  any count. The extraction reads a pinned revision, and it asserts coverage
  in both directions.
- **In-session (`I`):** the fresh-context reviewer that a producer spawns.
  Only that producer's own body records it. Those bodies are outside the
  derived set of eighteen. So this channel is counted by hand, from the
  four-way classification of each session.

The two are never summed into one curve. A comparison across them is a
comparison across instruments.

## What each channel found

| Count | Tree-level | In-session |
|---|---:|---:|
| readers | 9 chains | 3 in-session reviewers |
| findings raised | 45 | 24 |
| real issue / actionable | 43 | 17 |
| contract stated unclearly | 2 | 3 |
| trade-off accepted | 0 | 1 |
| noise | 0 | 3 |

**Nothing at tree level was graded a trade-off or noise. In session, 4 of 24
(17%) were.** State the contrast in those terms, *survived verification*
against *trade-off or noise*, and not as `valid` against `non-actionable`.
Under the skill's own four-way precedence, *something other than actionable*
covers a contract misread too. That is **7 of 24**, not 4.

**Why the asymmetry is structural, and not a compliment to the reviewers.** In
five of the nine chains, the reviewer had written the task body of the
integrating session. So its charter *was* the finding list, and `Done when`
was the same list restated as obligations.

Counter-evidence exists, and it is partial. Four late integrations state that
they verified against the artifacts rather than the summary of the review. One
of them found that the defect was **worse** than the review knew. An invariant
of a Quint specification was true by construction, so no mutation could have
moved it. One in-session reviewer **falsified** a finding that an integration
had raised itself. Both downgrades for an unclear contract are real gradings.

Nine chains cannot separate the structural reading from reviewers who were
simply right every time. That is why the response is the cheap structural one,
and not a claim about anyone's accuracy.

## The three in-session reviewers and the five declines

At that time, Grove allowed each producer leaf one fresh-context reviewer of
its own. This section calls it the allowance. Grove no longer has it: an
adversarial review is now a separate `review-*` leaf.

All three sessions that spent the allowance were **changed** by it, and not
one got a second opinion back:

- One reviewer broke a decision that its session had already landed. That
  forced a reversal across nine artifacts.
- One swept all **63** invariants of a library against the candidate's module.
  It found two violated, and nobody was looking for one of them.
- One made its session withdraw a sentence that it had already written.

Five sessions considered the allowance and declined, for four distinct
reasons:

- Executable tests were the stronger evidence.
- A later leaf already had a charter to contest the verdict.
- A fresh read could not discharge the doubt.
- The harness forbade the spawn.

Only the last is a constraint rather than a judgement. It hit two sessions,
and in both the session **cut a scheduled review leaf instead**. One of them
called that the stronger instrument.

## The relay, and both of its weakenings

The result that people quote most is three readers of one artifact. Each
reader found what the previous two had not.

It is **one node**. The loop had just selected that node for review a third
time, because it was the hardest. So this is selection rather than sampling.
And the three readers were **aimed**. The charter of the second reader carried
the specific doubt of the first. The work list of the third reader *was* the
findings of the second.

A chain of three *unaimed* readers never ran there. So the result is no
evidence that fresh contexts compound. The two findings that nobody aimed at
came out of a **sweep that the third reader ran to verify a finding**. That
sweep is an instrument, not a reader.

## Why the finding count cannot be read as decay

The findings per review, in the order of the runs, are **6, 6, 7, 6, 6, 3, 4,
2, 5**. The first five have a mean of **6.2**, and the last four have a mean
of **3.5**. Four reasons show that this is not decay:

1. **The gap is inside the noise.** Take Poisson variation at this mean,
   *before any confound*. Against it, the difference of 2.7 findings is about
   **1.8 standard deviations (1.8σ)**. To reach **3σ on that effect**, each group would need roughly
   twelve chains. That is about **25 chains of matched subject size**. The 25
   is a target for that specific effect at that specific confidence. It is
   not a general threshold of sample size.
2. **The subjects are not matched, and not at random either.** The first five
   reviews read artifacts that were the first of their kind. The last four
   read incremental decisions on an artifact that had already had two to five
   reviews.
3. **The rate of review rose while the yield fell.** 42% of `design` leaves
   earned a review, against 13% of `prototype` leaves. So the loop also reviewed work
   that it valued less, and every review at the margin still found something.
4. **The unit is elastic.** One finding can hold one correction or several.
   The sub-corrections per finding run from **1.0 to 3.3**, and no count
   captures the consequence. Two whole reversals of a
   verdict count the same as a corrected count of transitions.
