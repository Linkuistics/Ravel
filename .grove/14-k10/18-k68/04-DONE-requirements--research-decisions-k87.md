# research-decisions-k87

## Goal

Put every proposal of the research folder to the owner in one sitting. Follow
the cleanup protocol in the corpus-review brief.

## Context

- `skills/research/docs/semantics/proposals.md`, with each proposal that the
  cleanups and their reviews listed.
- The reports of the folder's reviews and integrations.

## Done when

- The owner decided each proposal: approved, changed or rejected.
- The running log records each decision in the owner's words, beside the
  proposal.

## Notes

- Group the proposals by skill. For each one, give the original text, the
  proposed text, the reason and the axis, as the cleanup wrote them.
- Ask about one decision at a time where decisions depend on each other.

## Decisions (running log)

**The full interview does not apply.** This is the session's judgement, not
the owner's decision. The five proposals do not depend on each other. The four
descriptions stay true whichever way the other four questions go. So no three
open questions have linked answers, and the installed skill's threshold for
the full interview is not met. The session still puts every proposal to the
owner, because the cleanup protocol gives the owner each decision.

**One question at a time, each with a rehearsal.** This is the session's
judgement. In the requirements sitting, on 5 December 2026, the owner approved
a rehearsal before every question. The installed skill predates that change,
so this session applies the decision as the requirements sitting did. A fresh
subagent receives the introduction, one question and the session's
skill-loading rules, and nothing else. No question depends on another's
answer, so the five rehearsals run at once.

**Each message carries what the decision needs.** This is the session's
judgement. Each message gives the original text, the proposed text, the reason
and the aim, as the cleanup wrote them. It adds the review's view and the
session's recommendation with its evidence. The dialog carries no preview,
because a preview can fail to reach the owner (lesson L133).

**The order of the questions.** This is the session's judgement. The three
proposals of `research-family` come first, then the proposal of
`grove-combine-research`. The four descriptions come last, because a
description summarises the rules that the other decisions settle.

**Three questions carry an addition by the session.** This is the session's
judgement, and each addition is the owner's to decide. Each message shows the
cleanup's text and the addition apart.

- The split of a question too big for one session gains one sentence: "Every
  part adds to the one file that its kind writes." The cleanup's own cost
  left that open.
- The note for a search that found nothing gains the known item that lesson
  L90 asks for. The added text reads: "Also name a known item that the same
  search found. That item shows that the search worked."
- The record of independence gains one sentence for partly shared sources:
  "When the two surveys share some sources and not others, name the shared
  sources." The verdicts of the combined research on harness delivery include
  such cases.

**Evidence: the five first rehearsals failed.** This is the session's
measurement, not a decision. Each reader stated the decision and the effect
of each option. Each also marked passages that a person could misread.

Two gaps were in the introduction. It named no list for "the aim that it serves",
and it did not name the research kinds or their files. Each rehearsal took 2
tool calls, between 3.2 and 5.5 minutes, and between 60,000 and 77,000
tokens.

- The readers found a case that the three labels of the record of
  independence cannot hold. It is an agreement that only one survey supports
  with a source. The combined research on harness delivery has such a verdict,
  "Single-survey for Codex, Pi and Hermes". So the session now recommends
  each survey's sources and a verdict on how far they are independent. That
  text replaces the three labels and the sentence for partly shared sources.
- A reader read "where" in the label "A note where the search found nothing"
  as a place. The session's text for that note renames the label "A note for
  each search that found nothing".
- The question on a question too big for one session now also offers the
  cleanup's split text without the session's sentence.
- A reader asked whether a second survey ever met the first survey's file.
  Two second surveys in this repository say that they did not read the first
  survey. One adds that the first file "was already on disk".

The second rehearsals test the rewritten texts in
`sitting-questions-round2.md`, a file in the session's scratchpad.

**Evidence: the five second rehearsals passed.** This is the session's
measurement, not a decision. Each reader stated the decision and the effect
of each option, with no miss and no change. Each rehearsal took 2 tool calls,
between 3.2 and 4.2 minutes, and between 61,000 and 68,000 tokens. The notes
of the readers led to small repairs in the asked texts. No rehearsal read
those repairs.

- Question 1 renames its first two options and its header. It also says that
  the parts keep the kind of the task that split.
- Question 2 drops "the risk is real" and "agree only because one copied".
  Both phrases could suggest a false fact.
- Question 3 says "the same search method", because "kind" names a type of
  session in this exchange. Its new label names "each case where the search
  found no primary source".
- Question 4 adds the four labels of the research on specification capture.
  Both of its options that add the record now state its conformance row in
  the same way.
- Question 5 now carries three repairs by the session, for losses in the
  cleanup's descriptions. They restore "literature and prior art" for
  research-b and the sense of "union" for the combining skill. They also
  replace "beside", which can read as "at the same time".

The asked texts are in `sitting-questions-final.md`, a file in the session's
scratchpad.

**Question 1: a question too big for one session splits, into one survey
file.** On 6 December 2026 the owner chose "Split, one survey file
(Recommended)". The question put four options: the split with the session's
sentence, the split as the cleanup wrote it, a partial survey, and no change.

- In `research-family`, the section "What the two kinds do" takes the text
  below. It replaces the sentence "A research session does not interview a
  human, and it does not add leaves to the task tree."

  ```text
  A research session does not interview a human. It does not create leaves for
  new work that it finds. When its question proves too big for one session, it
  decomposes its own leaf, as Grove's common skill directs. Every part adds to
  the one file that its kind writes.
  ```

- The last sentence is the session's addition. The owner chose a text that
  differs from the cleanup's, so the text gets a second review after the
  application writes it.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 2: each researcher builds its survey from its own search.** On
6 December 2026 the owner chose "Add the rule (Recommended)". The question put
two options: add the rule, and no change.

- In `research-family`, the section "How the two surveys of a pair relate"
  gains the cleanup's proposed paragraph. It follows the paragraph "Neither
  researcher looks for the other's errors".
- The application adds a row for the rule to
  `plugins/research/conformance/rules.tsv`, with the load
  `static({research-a,research-b})`.
- The text is the cleanup's, so it needs no second review.
- The question named the limit that stays. When a later task adds a second
  survey, its task text can still carry the first survey's framing.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 3: each note names its places, its terms and a known item.** On
6 December 2026 the owner chose "Places, terms, known item (Recommended)". The
question put three options: the session's text, the cleanup's text, and no
change.

- In `research-family`, the third item of "What each survey must contain"
  takes the text below.

  ```text
  - **A note for each case where the search found no primary source.** "No
    primary source found" is a finding. Name the places that the search looked
    in and the terms that it used. For each place, also name a known item that
    the same search method found there. Those items show that the search could
    find a match. The absence tells a reader how much confidence a claim
    deserves. With the places and the terms, the note also stops a later reader
    from running the same fruitless search again.
  ```

- The label, the known item and its two sentences are the session's
  additions. The text differs from the cleanup's, so it gets a second review
  after the application writes it.
- The row `silence-is-a-finding` of the conformance list pins no phrase, so
  it needs no change.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 4: the combined document records the disagreements and the sources
of each agreement.** On 6 December 2026 the owner chose "Sources and verdict
(Recommended)". The question put three options: the sources with a verdict,
the three labels as proposed, and no change.

- In `grove-combine-research`, the section "What the session writes" takes
  the cleanup's text. It replaces "The session flags every disagreement
  between the two surveys."

  ```text
  The session lists every disagreement between the two surveys in the combined
  document, with the evidence that each survey gives.
  ```

- In the section "Why this session challenges the surveys", the session's
  text follows the passage on different primary sources:

  ```text
  Record the answer beside each agreed claim in the combined document. Name the
  sources that each survey gives for the claim, and say how far they are
  independent of each other.
  ```

- The second text replaces the cleanup's three labels. It differs from the
  cleanup's text, so it gets a second review after the application writes
  it.
- The application adds a row for the record to the conformance list, with
  the load `static({combine-research})`.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 5: plain descriptions, with three repairs by the session.** On
6 December 2026 the owner chose "Plain, with my repairs (Recommended)". The
question put three options: the plain descriptions with the session's
repairs, the cleanup's descriptions as written, and no change.

- `research-family` takes the cleanup's proposed description.
- `grove-research-a`, `grove-research-b` and `grove-combine-research` take
  these descriptions:

  ```text
  grove-research-a: The skill for a Grove `research-a` session. The session surveys the literature and the prior art on one question. Its survey cites its sources and looks for breadth. A `research-b` session can make a second survey of the same question. Use when the launch prompt names this skill, or when running a `research-a` session in a Grove working tree.

  grove-research-b: The skill for a Grove `research-b` session. The session surveys the literature and the prior art on the same question as a `research-a` session, from the same task text. It writes a second survey, which cites its sources and looks for breadth. Use when the launch prompt names this skill, or when running a `research-b` session in a Grove working tree.

  grove-combine-research: The skill for a Grove `combine-research` session. The session merges everything that the two surveys of a research pair cover into one document, and it flags each disagreement between them. It counts an agreement as weak evidence unless the two surveys reached it through different primary sources. Use when the launch prompt names this skill, or when running a `combine-research` session in a Grove working tree.
  ```

- The three repaired descriptions differ from the cleanup's, so they get a
  second review after the application writes them.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Evidence: the first rehearsal of the summary failed.** This is the
session's measurement, not a decision. The reader could not tell what the
option "Change something first" leads to. It also counted "four texts" as six,
because one item held three descriptions.

The session rewrote the summary. The new text names the changed texts by
decision and says what each option leads to. It also names the two losses behind the lesson. The rehearsal took 2 tool
calls, about 3.3 minutes and about 62,000 tokens.

**Evidence: the second rehearsal of the summary passed.** This is the
session's measurement, not a decision. The reader stated the decision and the
effect of both options. Three small repairs followed, and no rehearsal read
them.

The lesson says "old phrase" instead of "coined term". The summary says
that "merges" replaced "union", and it names the third repair. The two
options use one voice. The rehearsal took 2 tool calls, about 3.9 minutes and
about 65,000 tokens.

**The shared understanding, and the close.** On 6 December 2026 the owner
chose "Agree, and close (Recommended)" for the summary. The asked summary is
in `sitting-summary.md`, a file in the session's scratchpad. The session then
wrote the close:

- The body of `research-changes-k88` gains its notes. They point to this
  running log for the approved texts, and they name the texts that differ
  from the cleanup's. Its last act cuts a `review-impl` of those texts.
- The lessons record gains L135. It asks a writer to set each old phrase
  beside its plain replacement. The writer then names what the old words
  carry and the new ones do not.
- The map of lessons in the clarity reviewer's instructions does not gain
  L135, because the agreed close adds the lesson to the record only. L131,
  L133 and L134 also wait for a mapping, as `explicit-terms-k141` reported.
- The session grew and closed no structure, so no check of the tree against
  the root brief applies. The node `research-review-k68` keeps a live leaf,
  so it does not close.
