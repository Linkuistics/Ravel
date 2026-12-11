# Keeping the log that the rules come from

The routing rules in this skill could not have been written by the sessions that
learned them. Keeping the log that made them possible is a discipline in its own
right, and it is cheap. Keys like `[003]` name entries in the log that this
skill was drawn from:
[`docs/formalism-findings.md`](https://github.com/Linkuistics/grove/blob/main/docs/formalism-findings.md)
in `Linkuistics/grove`. `[synthesis]` names the closing sections of that log,
and `[c1]`–`[c5]` name the judgements in
[`docs/candidate-lessons.md`](https://github.com/Linkuistics/grove/blob/main/docs/candidate-lessons.md).
The skill's provenance block defines all three.

In the log, a *task* is one unit of planned work, done in one session. The
second campaign put two tool families, Alloy and Quint, on the same questions.
Each family wrote its own set of models.

## Why the log and the skill cannot be one artifact

**They have opposite production schedules.**

A **design** converges: decisions get settled and stop moving, and they are
written once and edited in place. A **method** accumulates. You cannot know
which formalism suits which situation until you have used several and seen at
least one fail you. So the artifact of a method can only be written at the
end, from evidence gathered throughout.

Collapsing the two fails in both directions. If you write the skill only at the
end, the evidence is gone. A session that reconstructs an earlier session's
modelling lesson from memory is exactly the failure that the log prevents. If
you write the skill continuously, you generalise from a single data point. You
encode the accidents of one design as principles.

So **every session that reaches for a formalism *or runs one* appends an entry
before it finishes. One later session turns the whole log into the skill.** The
words *or runs one* matter. A sweep, a control, a scope run and a review are
each an instrument reading. The campaign that measured this practice on itself
found that exactly those sessions are the ones that stop appending (below).

Keep the log as one Markdown file in the project's repository, beside its
design documents. If the project already has such a log, append to it. If it
has none, the first session that needs the log creates it.

## Six fields, and the last two are the ones that matter

An entry saying "Quint was helpful here" is worth nothing.

1. **Situation**: what was being decided or specified, in one or two sentences.
2. **Formalism**: which one, and *why that one was reached for*. `None` is an
   answer. Some sessions record *why nothing was reached for*. Those sessions
   stop the finished skill implying that a formalism is always at worst neutral
   `[018]`.
3. **Caught / missed**: concretely what it found, and what it demonstrably
   failed to find. The misses are as informative as the hits. They are the
   first thing that a later reader wants.
4. **Cost**: wall-clock, tooling friction, what had to be learned first.
5. **Counterfactual**: *what would have caught this earlier or more cheaply.*
   **This is the routing evidence.** "Alloy would have found this in one line"
   is what later becomes "reach for Alloy when…".
6. **Verdict**: one line. Reach for this again, for this kind of question?

**The counterfactual is the field that matters most.** An entry that says what
went wrong is an anecdote. An entry that says what would have caught it earlier
or more cheaply is a rule. Where the finished skill states a rule, some
counterfactual should actually have asked for it.

**Record misses and dead ends with the same care as successes.** A log that only
contains wins produces a skill that only knows how to succeed.

## A recording obligation with no instrument behind it decays

This is the one instruction in this file that was **measured on itself**, and the
result is not flattering. A later campaign pre-registered **eight measures**,
each to be recorded per finding, before the fix. At the end, **two were kept as
specified, one is a structural zero, and five were kept unevenly**. Nine
findings of one tool's model of the finish protocol carry no class tag and no
counterexample-usefulness score at all. That second measure was the *entire operand* of one hypothesis. So that
hypothesis is recorded as inconclusive, not decided `[synthesis]`.

Two things about **how** it decayed matter more than the count.

- **It decayed at a handoff.** One group of entries recorded the tags in a
  blockquote. The next group numbered its findings in a model README. It carried
  that prose into the entry *without the tag line*. Each session copied the
  shape of the entry before it, not the pre-registration. So the decay boundary
  sits **exactly where one session hands off to the next**. That is the boundary
  that this whole practice exists to cross `[synthesis]`.
- **Nothing detected it**, and the reason is structural, not a lapse of
  attention. The runner asserts coverage over *obligations*, not over ledger
  entries. And the reviewer of each increment of the model was checking the
  model `[synthesis]`.

So **a pre-registered measure needs an instrument that reads the ledger**.
Otherwise it records whatever the previous entry looked like. The cheap version
is a per-entry field check, in the same runner that already asserts obligation
coverage. The free version is to write each entry against the pre-registration,
not against its predecessor.

Absent either, treat any figure aggregated over the ledger as reporting a number
where it has a gap. **Say which measures were kept before you quote any of
them.** That is what let that campaign's synthesis be read at all.

### The sessions that check a model are the ones that stop appending

The same campaign shows the gap in a second place. This gap is worse than the
decay, because it is invisible from inside the log. **Its second half was
written by the sessions that built the models, and by nobody else.**

That half holds five entries. Three of them are one for each of Quint's three
models: the task tree, the finish protocol and the system lifecycle. The other
two are a building session's account of an experiment and of a cross-model
replay. The
replay checked each tool's findings against the other tool's models.

<!-- tc: depart synonym-rotation because "fix" names the resolution of a finding, "repair" names a change to code, a model or a control, and "correct" names a change to prose -->
The tasks that afterwards *scoped*, *reviewed*, *integrated* and judged those
models appended **none**. They reached the log at most as an in-place
annotation on somebody else's entry. Two of the findings that the campaign is
now most known for appear in the log in **no form at all**. One is a dead control
repaired by widening its bound. The other is a declared impossibility killed by
running the deeper attempt. Yet rules now rest on both `[c3]`.

**The cost is measurable, and it was paid.** Rebuilding what those entries would
have carried took a whole later task. That task re-opened model files one at a
time, to check what the sessions had claimed against what the models say. It
found **three citations that did not reproduce**. One of them named a flag that
had been renamed out of the source `[c1]`.

A log that only the building sessions
write is a log of what was *built*. A campaign's sharpest evidence is usually
about what was *checked*.

That measurement is why the rule at the top of this file is stated over the work
rather than over the role. An instrument reading with no entry is the finding
that gets reconstructed from recollection later, or not at all.

<!-- tc: depart synonym-rotation because "confirmed" names a hypothesis accepted without a test, not a check -->
## State the hypotheses up front, so they can be judged rather than quietly confirmed

The three hypotheses that these campaigns carried, and what happened to each:

| hypothesis | outcome |
|---|---|
| **the split is real**: structural and behavioural questions want different tools, and a practitioner can tell which they hold *before* choosing | **Supported, with the line in a different place than predicted.** Not shape-versus-operation but *how many states the property mentions* `[003]`. A later task routed correctly to *neither* before it started `[018, 021]` |
| **the model leads profitably**: writing the specification before the implementation beats writing it after | **Supported, and the strongest evidence is about coverage rather than quality.** The model's value tracked, almost exactly, the fraction of the work inside its scope `[009]` |
| **a checked model beats prose of equivalent length at the implementation site** | **Not supported**, by a deliberate pre-registered probe `[017]`. What replaced it is narrower and better supported: a model pays *upstream*, in the prose it corrects <!-- tc: depart synonym-rotation because "fix" names the resolution of a finding, "repair" names a change to code, a model or a control, and "correct" names a change to prose --> |

**Score every finding on every measure, even the ones you believe unique.** A
later campaign pre-registered a measure of how useful each counterexample was.
It was to be scored *per finding per formalism, at the moment of reading and
before any fix*. Its population is the findings that both tools reached. That
population is known only at the **replay**, many sessions later.

So the moment the score
must be taken and the moment the population is determined could not both be
satisfied. The hypothesis was recorded **inconclusive with a usable population
of zero** `[synthesis]`. Scoring everything costs nothing at the time, and it is
the only way that the scores exist when the pairing arrives.

**Pre-register the probe that tests the hypothesis that the method rests on.**
Write its arms, its measure, its prediction and its falsification condition
before any implementation runs `[017]`. That probe failed to meet two
conditions, and any repeat should meet them:

- **The measure must be written by a party that implements neither arm, from
  the claims alone.** Settling the *claims* in advance was not enough. A test is
  a claim plus an assertion, and every failure landed on assertion wording that
  the scoring arm had authored.
- **Record whether the prose an arm reads has already been through a model.**
  The probe's prose arm read model-*corrected* prose, so it compared *model +
  prose* against *prose*, which is not the hypothesis.

## The log becomes an instrument

The payoff is not only the finished skill. Late in the first campaign, a task
chose its own route, sized its own model coverage, chose two instruments and
ran a negative control. **All four were read out of the accumulated routing
table rather than invented**, and no model was involved `[021]`. No single
modelling episode could produce that evidence for the practice. It is the
point at which the log starts paying for itself, before anyone turns it into
a skill.
