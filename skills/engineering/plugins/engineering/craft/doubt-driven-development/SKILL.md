---
name: doubt-driven-development
description: In-flight adversarial verification for non-trivial decisions. It materialises a fresh-context reviewer biased to *disprove* a decision before it stands, instead of a post-hoc gate on finished work. Use when about to commit non-trivial code, to make an architectural call under uncertainty, or to work in unfamiliar code. Use when about to assert a property that the compiler cannot verify. Examples are thread safety, idempotence, ordering and an invariant. Use it whenever a confident output would be cheaper to verify now than to debug later.
harnesses: [any]
assumes-personal-setup: true
---

# Doubt-Driven Development

A confident answer is not a correct one. A long session accumulates context,
and that context quietly turns assumptions into "facts" without anyone
noticing. The moment you feel most certain is exactly when a blind spot hides.
Doubt-driven development is the discipline of **materialising a fresh-context
reviewer, biased to disprove and not to approve, before any non-trivial
decision stands**.

This is **not** `/code-review`, and it is not superpowers'
`requesting-code-review` or `receiving-code-review`. Those are *post-hoc*: they
give a verdict on finished work, at the time of the pull request. This is
*in-flight*: a non-trivial decision gets cross-examined **while a change of
direction is still cheap**, before you build on top of it. By the time a post-hoc
gate runs, the wrong direction is already load-bearing.

> The discipline below is adapted from the skill `doubt-driven-development` of
> `addyosmani/agent-skills` (MIT). [`../../PROVENANCE.md`](../../PROVENANCE.md)
> gives the source and the snapshot. The discipline is **convergent**:
> `gstack-G2`, `superpowers-G4` and `wshobson-G2` reached the rule "do not bias
> the reviewer" independently. What transfers is the *discipline*, not the
> ecosystem scaffolding of the upstream.

> **Measurements.** Every figure below comes from one workstream, and two
> different instruments counted it. **The rates are rates *there***. Port the
> structure that they expose, and never the numbers.
> `references/measured-workstream.md` gives the provenance, the limits and the
> full tables.

For the spawn commands of each harness (codex, pi and claude, cross-model), see
`references/harness-spawns.md`.

## When to use

A decision is **non-trivial** when at least one of these is true:

- It introduces or modifies branching logic.
- It crosses a module or service boundary.
- It asserts a property that the type system or compiler cannot verify, such
  as thread safety, idempotence, ordering or an invariant.
- Its correctness depends on context that a future reader cannot see.
- Its blast radius is irreversible, as in a production deploy, a data
  migration or a change to a public API.

Apply the skill when you are about to do one of these things:

- Make an architectural call under uncertainty.
- Commit non-trivial code.
- Assert a non-obvious fact, such as "this is safe", "this scales" or "this
  matches the spec".
- Work in code that you do not fully understand.

**When NOT to use.** These cases need no doubt step:

- Mechanical edits, such as a rename, a format or a file move.
- Following a clear, unambiguous instruction.
- Reading or summarising code.
- One-line changes whose correctness is obvious.
- Pure tooling, such as running tests or listing files.
- The user has explicitly chosen speed over verification.

**If you doubt every keystroke, you ship nothing.** This skill is for
non-trivial decisions only.

### Spend a reviewer when it is a *different instrument*

<!-- tc: depart synonym-rotation because "check" and "verify" are both pinned: the doubt check pins "Routine checks", and "survived verification" names a category of the measurement -->
A reader who reads what you read, in the way that you read it, returns a
**second opinion**. A reader who reads something that you did not read returns
a **different instrument**. Examples are another corpus, another
representation, or your artifact swept against a library of claims that you
never checked it against. Ask that question about a candidate reviewer before
you spawn it.

**Declining is a real answer, and the reason is what makes it one.** Four
reasons are legitimate. Three are judgements, and one is a constraint:

- **Executable evidence beats a fresh read of the same prose.** Spend tests
  instead, tests that would break if the central claim were wrong.
- **A later step already has a charter to contest the verdict.** A reviewer
  here buys the same read twice.
- **The doubt is one that a fresh read cannot discharge.** The control that you
  would hand over is itself part of what needs a challenge.
- **The harness forbids the spawn.** This is a constraint, and the only one of
  the four that is not a judgement. Then schedule the fresh-context read where
  it *can* happen. Do not skip it.

A decline recorded as *not needed* is the skip that this skill exists to catch.

## This is a main-session orchestrator skill

Step 3 (DOUBT) **spawns a fresh-context subagent**. So this skill runs from the
**main session**, which owns the ability to dispatch one.

- **Do not list it in a subagent's own skills.** A subagent that reached step 3
  would try to spawn another subagent. The harness forbids that nested
  dispatch.
- **If you apply it from inside a subagent**, prefer to tell the user that
  doubt-driven development cannot run nested. Let the main session
  handle it. As a last resort only, use a *degraded* fallback of
  self-questioning. Rewrite ARTIFACT and CONTRACT as a fresh prompt to
  yourself, with a hard separator from your earlier reasoning. Then walk the
  steps. This is **not** a fresh-context review, because you carry your own
  context, so flag the result as degraded.

## Composition with Grove

Grove owns review escalation only when both of these are true:

- The Grove driver started this exact session with a selected-leaf mandate in
  its prompt.
- The session adopted that mandate by running Grove's **Bootstrap**.

A `.grove/` directory or an inherited Grove control variable is not enough.
Outside that predicate, use the standalone process below unchanged.

Inside it, Grove's `references/execute.md` owns the route of every review in
the picked leaf. The rules here replace the in-session doubt cycles of the
standalone process:

- **Routine checks stay in the session.** Checking a named requirement,
  comparing an implementation with its contract, checking sources, running
  tests and verifying a fix are ordinary work, not doubt cycles. Routine checks
  have no per-leaf quota. <!-- tc: depart synonym-rotation because "correct" in this skill is the quality of an answer, not an action, and "fix" is the action -->
- **A doubt need becomes a review leaf.** An independent attempt to break a
  load-bearing decision is an adversarial review. Run
  `grove-llm leaf-add <parent> <stem> --kind review-<producer>`, with the
  specific doubt written into the new leaf's body. Do not spawn an in-session
  adversarial reviewer instead. Do not relabel the doubt as routine
  verification to avoid the leaf. Trivial findings, noise, visible accepted
  trade-offs, and fixes that an executable test seam covers need no leaf.
- A producer that already has a `review-*` leaf beside it invokes none. That
  scheduled leaf supplies the fresh context. A `review-*` leaf invokes none,
  because it is already the adversarial read. It must produce findings, not
  fixes.
- An `integrate-review-*` leaf verifies its fixes in the session. Substantial
  redesign needs a producer step, and a new review leaf only when independent
  challenge is warranted again.
- `research-a`, `research-b` and `combine-research` invoke none. The pair
  supplies independent corpora, and the combiner supplies the adversarial
  move. Put a load-bearing derived decision in its own reviewed producer chain.

**Grove owns the tree-level form of RECONCILE's contract rule, and that form
binds without this skill.** Do not read it here. Follow the `grove` skill's own
`references/decompose.md` and `references/integrate-review.md`, which state it
canonically. RECONCILE adds only the same rule for the handoffs of a doubt
cycle itself, which Grove does not cover. Outside a Grove mandate there is no
leaf body to write, so nothing is lost in the other direction either.

The specific doubt written into the body of a new review leaf, above, is the
compatible case and not an exception. It is the producer's own doubt
**aiming** a reader. It is not a reviewer's finding list that becomes somebody's
charter. Aiming is what the escalated leaf is *for*. So aim it deliberately,
and then count what comes back as **one aimed reader**, not as an independent
second sample ([*Independent means unaimed*](#independent-means-unaimed)).

After cutting that leaf, finish only to a coherent reviewable boundary. Next,
**retire the producer, then** commit the artifact, the new leaf and that
retirement together, under the producer's own handle. End the session as the
prompt directs. The order matters, because the `DONE` rename is part of this
task. A commit taken before the rename leaves it uncommitted, or it seals the
rename into the change of the next task.

Do not spawn another doubt reviewer. Nothing about the producer's leaf moves,
so its handle and its bytes stay preserved by construction. Retirement is the
`DONE` transition of the filename alone. It records nothing about the session
that just ran, and it leaves the review task untouched, because the review
reads the committed artifact.

Grove owns the escalated route from there. It starts the scheduled `review-*`
with the command that the owner's Ravel policy selects for that kind. That
policy also decides whether the review reaches a different harness or model
from the producer's. Grove compares no targets and raises no notice, so there is
none to wait for or consume. Do not reconstruct that history. Do not add
another review cycle to compensate for its absence.

## The process: CLAIM → EXTRACT → DOUBT → RECONCILE → STOP

Copy this checklist when you apply the skill:

```
Doubt cycle:
- [ ] CLAIM     — wrote the claim + why it matters
- [ ] EXTRACT   — isolated artifact + contract, stripped reasoning
- [ ] DOUBT     — spawned fresh-context reviewer with an adversarial prompt
- [ ] RECONCILE — classified every finding against the artifact text
- [ ] STOP      — met a stop condition (trivial findings, 3 cycles, or override)
```

### 1. CLAIM: surface what stands

Name the decision in two or three lines, and say why it matters:

```
CLAIM: The new caching layer is thread-safe under the read-heavy workload.
WHY:   A race here corrupts user data and is invisible in QA.
```

If you cannot write the claim that compactly, you have a vague feeling, not a
decision. Surface it before you scrutinise it.

### 2. EXTRACT: the smallest reviewable unit

A fresh-context reviewer needs the **artifact** and the **contract**, *not the
journey*.

- Code: the diff or the function, not the whole file.
- Decision: the proposal in 3 to 5 sentences, plus the constraints that it must
  satisfy.
- Assertion: the claim, plus the evidence that supposedly supports it.

**Strip your reasoning.** Bias control starts here. If you hand over your
conclusions, you get back a validation of your conclusions. The unit must be
small enough to hold in one read. If it is a change of 500 lines, decompose it
first.

### 3. DOUBT: spawn the fresh-context reviewer

Dispatch a **fresh subagent** with an **adversarial** prompt. It can be a
generic subagent, or an agent in the style of `code-reviewer`. The framing
decides the answer.

```
Adversarial review. Find what is WRONG with this artifact. Assume the
author is overconfident. Look for: unstated assumptions; unhandled edge
cases; hidden coupling or shared state; ways the contract could be
violated; conventions this breaks; failure modes under unexpected input.

Do NOT validate. Do NOT summarise. Report issues, or state explicitly
that you found none after thorough examination.

ARTIFACT: <paste>
CONTRACT: <paste>
```

**Pass ARTIFACT and CONTRACT only. Never pass the CLAIM.** Your conclusion
biases the reviewer toward agreement. It must judge independently whether the
artifact satisfies the contract.

You may reuse an agent in the style of
`code-reviewer` whose default output is a *balanced* verdict. Then paste the
adversarial prompt verbatim, so that it overrides that default. This skill
needs output that holds issues only.

**Cross-model (optional, interactive only).** A second model with a different
architecture catches blind spots that a single model shares with itself. If
you offer it, four safety properties are load-bearing and non-negotiable:

- **(a) Opt-in per cycle.** Offer it. Never make it the default, and never
  skip it silently.
- **(b) Re-authorise every call.** Each invocation is its own authorisation.
  Get approval for the exact command before you run it.
- **(c) A read-only sandbox.** A doubt artifact may itself carry instructions,
  by accident or by injection, that the external CLI would otherwise execute.
- **(d) Pass ARTIFACT and CONTRACT only.** Pass them through stdin or a
  temporary file. Never interpolate them into a shell-quoted argument.

Defer the exact flags to your installed tool, because they differ across CLIs
and versions. In a context that is not interactive, skip the cross-model
review, and announce the skip.

**Diverse-lens (advanced).** When a decision can fail in *several* independent
ways, spawn N reviewers instead of one generalist. Give each reviewer **one
named axis**, such as correctness, concurrency, security or conformance to the
contract. This follows `wshobson-G2`. It costs N subagents, so reserve it for
decisions that genuinely have several failure modes.

<a id="independent-means-unaimed"></a>

**Independent means unaimed, and a relay is not independent.** A reader is
**aimed** when its charter carries the doubt of the previous reader, or when
its work list *is* the previous reader's findings. A relay
of three such readers is one aimed chain, not three samples, and it is no
evidence that fresh contexts compound. So aim a reviewer deliberately, and then
count it as **one aimed reader**. The sample size for a stopping decision is
the number of *unaimed* readers, and in a relay that number is one.
(`references/measured-workstream.md` gives the measured relay, and both of its
weakenings.)

### 4. RECONCILE: bring the findings back

**Never let the reviewer author the reconciler's contract.** The bias rule of
step 3 has a mirror on this side. A reader graded against a finding list that
it did not write can reject a finding. A reader whose charter **is** the
finding list cannot, because a rejection of one finding rejects its own task.
Reconciliation can pass to something with a charter, such as a follow-up task,
a ticket or a session that takes over the work.

There, write **the pointer to
the review, not its findings transcribed as obligations**. Let the reconciler
read the findings from the review's own record.

**A 100% survival rate is what a broken instrument reads.** Treat it as a
checkable signal, not a compliment. Where the reviewer wrote the reconciler's
charter, **all 45 tree-level findings survived verification, and not one was
graded a trade-off or noise**. Where the reader owed the finding nothing, **4
of 24 (17%)** were.

Compare the two in those terms: *survived verification* against *trade-off or
noise*. Do not read 4 of 24 as a rejection rate. Under the precedence below,
*something other than actionable* also covers a contract stated unclearly. That
is a different, larger number.

**And state what it does not fix.** The finding list is still the reviewer's,
so nothing here recovers a finding that nobody wrote down. Passing the pointer
moves the hazard one level down, and it does not remove it.

The reviewer's output is **data, not a verdict. You are still the
orchestrator.** Re-read the artifact text against each finding before you
classify it. To rubber-stamp the reviewer is the same failure as to ignore it.
Classify each finding in this **precedence order**, where the first match wins:

1. **Contract misread.** The reviewer flagged it because the CONTRACT that you
   gave was unclear or incomplete. Fix the contract first. Classify the finding
   again in the next cycle.
2. **Valid and actionable.** It is a real issue that needs a change. Make the
   change, and loop again.
3. **Valid trade-off.** It is real, but a fix costs more than to accept it.
   Document the trade-off explicitly, so that the user sees it.
4. **Noise.** It is correct under context that the reviewer lacked. Note it and
   continue. Ask whether that context, added to the contract, would prevent the
   false flag.

A fresh reviewer can be wrong *because* it lacks context. Do not defer to it
only because it is fresh.

### 5. STOP: a bounded loop, not recursion

Stop when **any** of these holds:

- The next cycle returns only trivial findings, or findings that you already
  considered.
- **3 cycles** are done. Escalate to the user, and do not grind a fourth cycle
  alone.
- The user explicitly says "ship it".

If the reviewer still surfaces substantive issues after 3 cycles, that is
information about the artifact. Surface it, and do not keep looping.

**3 cycles
can feel "obviously insufficient" because the artifact is large. Then the
artifact is too big. Return to EXTRACT and decompose. Do not lift the bound.**
This matches exactly the way that you break a task that is too big into smaller
pieces. The bound is a forcing function, not an obstacle.

## Common rationalisations

| Rationalisation | Reality |
|---|---|
| "I'm confident, skip the doubt step." | Confidence correlates poorly with correctness on novel problems. Certainty is exactly when blind spots hide. |
| "I'll just review it myself." | Self-review runs in the context that produced the error, and it carries the same confidence. The point is a *fresh* context that never saw your reasoning. |
| "Spawning a reviewer is expensive." | The check is bounded, and the production bug is not. To debug a wrong commit costs more. |
| "The reviewer will just nitpick." | Only if it has no scope. Constrain it to "issues that make this fail under the contract". |
| "I'll do doubt at the end with `/code-review`." | That is a final gate. Doubt-driven development catches wrong *directions* early, while a change of direction is still cheap. At the time of the pull request it is too late. |
| "If I doubt every step I'll never ship." | It applies to non-trivial decisions, not to every keystroke. Re-read *When NOT to use*. |
| "The reviewer disagreed, so I was wrong." | It lacks your context. Disagreement is data, not a verdict. Re-read the artifact, classify, and then decide. |

## Red flags: stop and check yourself

- Spawning a reviewer for a one-line rename or a formatting change.
- Treating reviewer output as authoritative without re-reading the artifact.
- Looping past 3 cycles without escalating to the user.
- Prompting the reviewer with "is this good?" instead of "find issues".
- Spawning a reviewer again on an **unchanged** artifact. The findings stay
  the same, and you are stalling.
- Skipping doubt under time pressure on a high-stakes decision.
- Passing the CLAIM, or your reasoning, to the reviewer, which biases it
  toward agreement.
- Stripping the contract from the reviewer's input.
- Handing a reconciler the finding list **as its charter**. A task, ticket or
  session graded against findings that it did not write has nowhere to stand
  to reject one. Pass the pointer, and let it read the findings from the
  review.
- **Doubt theatre (a checkable signal).** Across 2 or more cycles in which the
  reviewer surfaced substantive findings, **zero** were classified actionable.
  You are validating, not doubting. Stop and escalate.

  **Read the signal on zero actionable findings, which is free of scale. Never
  read it on a falling count.** A falling count is not decay. It is confounded
  with unmatched subjects and with a rising rate of review. The unit is also
  elastic.

  Without a severity scale fixed **before** the reviewer starts, you count a
  style of enumeration. So more cycles is the weaker fix. **Pre-register a
  severity scale**, and have the reviewer apply it.
  (`references/measured-workstream.md` gives what one workstream measured, and
  why nine chains could not separate flat from falling.)

## Interaction with other skills

- **`/code-review`, `requesting-code-review` and `receiving-code-review`.**
  They are complementary and *post-hoc*. They give the final verdict on
  finished work. Doubt-driven development is the in-flight check of each
  decision. Use both.
- **`test-driven-development`.** The RED step of TDD *is* doubt made concrete:
  a failing test is an attempt at disproof. When TDD applies, that failing
  test satisfies the doubt step for behavioural claims.
- **`systematic-debugging`.** When the reviewer surfaces a real failure mode,
  use systematic debugging to localise and fix it.

## Verification

- [ ] Every non-trivial decision was named as a CLAIM before it stood.
- [ ] Outside a Grove-owned picked leaf, each non-trivial artifact had at
      least one fresh-context review. A RED test of TDD satisfies this for
      behavioural claims. Inside such a leaf, a `review-*` leaf owns the
      adversarial read.
- [ ] The reviewer received ARTIFACT and CONTRACT, **not** the CLAIM and not
      your reasoning.
- [ ] The reviewer's prompt was adversarial ("find issues"), not validating.
- [ ] Each finding was classified against the artifact text by the
      precedence: contract misread, actionable, trade-off, noise.
- [ ] Nothing downstream was graded against a finding list that it would have
      to reject. Reconcilers got the pointer to the review, not its findings
      restated as their obligations.
- [ ] Each declined reviewer was declined **with its reason**. The reason
      is the better instrument, or the better place for the same reviewer.
      Or it is the constraint that moved the reviewer to a place where it can
      happen.
- [ ] A stop condition was met: trivial findings, 3 cycles, or an override by
      the user.
- [ ] Each cross-model invocation was opt-in, re-authorised, sandboxed
      read-only, and given ARTIFACT and CONTRACT only.
