# The instruments that are not formalisms

This file holds the detail of the skill `choosing-design-checks-and-implementing-from-checked-models` on the
instruments that need no formal model. Read it when no formalism fits a
question. Read it also when you must check what a model or a suite reports. These
instruments find most of what a formal-modelling workstream actually finds.
Each answers a question that a checked model structurally cannot answer.

They need no modelling tool and nothing new to learn. Where the log recorded a
cost, it was minutes for a mutation round and under an hour for a sweep
`[006, 025]`.

Keys like `[003]` name entries in the log that this skill was drawn from:
[`docs/formalism-findings.md`](https://github.com/Linkuistics/grove/blob/main/docs/formalism-findings.md)
in `Linkuistics/grove`. In the log, a *task* is one unit of planned work, done
in one session. Several passages count evidence in tasks. Most of the evidence
comes from a library that keeps a tree of files on disk, and from a tool that
uses the library.

## Contents

- [Mutation controls](#mutation-controls)
- [An adversarial reader briefed to attack one judgement](#an-adversarial-reader-briefed-to-attack-one-judgement)
- [The reachability table, and its transcription protocol](#the-reachability-table-and-its-transcription-protocol)
- [Enumerate, then classify](#enumerate-then-classify)
- [An error message read as a specification](#an-error-message-read-as-a-specification)
- [Equivalence tests, while both implementations are live](#equivalence-tests-while-both-implementations-are-live)
- [An instrument that succeeds and reports nothing](#an-instrument-that-succeeds-and-reports-nothing)

## Mutation controls

**Break the implementation on purpose and watch the tests go red.** A suite is
green when every test in it passes, and red when a test fails. A suite is
least trustworthy when every test in a task passes the first time it runs. A
test never seen failing is an assertion about the author's confidence `[006]`.

One task made six deliberate breakages. Each was rebuilt and run, and each fired
exactly the tests it should. Two of them were the only proof that claims made in
*prose* were true of the code at all `[006]`. Later tasks ran four `[012]`, six
`[014]`, nine `[009]` and five `[016]`, scripted as a loop over one file. That
loop is what made six affordable where four had been the budget.

Three refinements follow, in the order they were learned:

1. **Mutate the assumption, not the happy-path structure the test author
   chose.** A stubbed lock proves the lock is *present*, not that it names the
   right inode. One inverted sort key proves ordering matters, not that all
   later keys are in the stated precedence. Ask which *independently wrong*
   implementation each control still lets through `[007]`.
2. **One control per mechanism, not per property.** *Claims its destination* is
   one sentence covering an exclusive create and a look-then-rename. The control
   for the first says nothing about the second `[009]`. And a reader counting
   from outside the module found a third `[010]`. Count mechanisms **across**
   boundaries, not within the module where the property was first stated.
3. **Mutate the repair, not only the original.** One session writes a repair
   and the test that proves it. That is exactly the condition that produces
   controls varying only the dimension their author was already thinking about
   `[008]`. A helper that nothing calls, and that has no defect, passes any test
   written against the helper `[015]`.

**A comparator with `k` keys wants `k` controls, each arriving out of order.** A
tie-break fixture that supplies entries in the order the rule prescribes is
satisfied by construction and cannot distinguish the rule from a stable sort
`[008]`.

## An adversarial reader briefed to attack one judgement

**Name the judgement to attack. Do not ask for a review.** Five of six findings
came from a brief that said *the trait deviates from the document, deliberately — that judgement is the main thing to attack* `[005]`.
The two structural findings were unreachable by either model in the repository:
the models supplied the law, and a reader supplied the comparison. A model with
no reader is worth what an unread test is.

It stays valuable even where model overlap and test density are high. A model
and a mutation control each divide the code at the boundaries of their own
modules. So each misses a mechanism that crosses a boundary. The cheapest
adversarial move is to follow one promised predicate across the next boundary,
and count the mechanisms again there `[010]`.

Run it **before the tasks that depend on the code**, not after. The repair of
two defects in the shape of a trait changed the public surface. Doing it after
the eight dependent tasks would have meant reworking all of them, not changing
one file `[005]`.

**A finding is a hypothesis.** Run its counterexample before believing it. One
review's stated mutation cost two minutes to run and was wrong, while the real
defect it pointed at was worse. An integration session that agrees with its
review by *reading* it inherits the review's mistakes, including the flattering
ones `[008]`.

The skill `challenging-decisions-during-development` describes this reader in full.

## The reachability table, and its transcription protocol

A library refuses some calls: the operation declines to act, and reports why.
Each such outcome is a **refusal**.

**Write, at design time, which of a library's refusals your own commands can
actually reach.** Do it before any argument parsing exists. Then **transcribe
the table into a suite**: every row marked reachable gets a test naming its
model witness, every row marked unreachable gets none `[019]`. A
witness is a case that the model shows can happen. That turns the
implementation's test suite into a transcription rather than an invention.

<!-- tc: depart synonym-rotation because "repair" names a change to code, a model or a control, and "correct" names a change to prose or a specification -->
**And distrust it in the same breath.** One table, four tasks that used it,
four corrected rows — by four *different* mechanisms:

| task | the row was wrong because | `[entry]` |
|---|---|---|
| 1 | the row's fixture put a finished copy of a task beside the live task. The name already at the destination and the live task's name must share a key. That is a fact about how two names compose, visible only by writing the filenames out in full | `[022]` |
| 2 | the row's own next clause said *we keep our own check in front of it* — legible by reading, and not read | `[023]` |
| 3 | the library checks its plan against a copy of the tree one rename at a time, in the order the renames take effect. So the only possible occupant has already moved away — visible only in the library's check of the plan, which runs before any step executes | `[023]` |
| 4 | a check in the tool, added two tasks earlier for an unrelated reason, refuses before anything is planned | `[024]` |

The transcription is what repeats. **What it takes to falsify a row is not.** A
task that budgets only for a fixture will re-affirm a row it should have broken
`[023]`. Two standing rules follow:

- **A reachability row in the code that uses a library is a claim about the
  *combination* of that code's preconditions with the library's planning
  functions.** So it goes stale whenever either side changes, and it cannot be
  settled once. Mark such a table *checked by X against revision Y*. Expect a
  task that adds a precondition to retire rows it was not looking at `[024]`.
- **A table over commands that name their target by key owes a row for *two
  entries share the key*.** A lookup by key answers with whichever entry the
  library's traversal of the tree reaches first. And the traversal order was one
  of the model's own recorded misses. Two layers recorded that miss before the
  first code that it could affect arrived `[022]`.

## Enumerate, then classify

Use it for any **this is gone** claim, in preference to a grep, every time.

A clean build proves the *linkage* claim, that no code still uses the removed
module, and says nothing about prose. Enumerating every module-shaped token
across the trees, and classifying each against a live set read **off disk**,
found thirty-three stale references in twelve files. Not one of them was a `use`
line `[025]`. **A pattern list is complete only as far as the list. An
enumeration is complete by construction.**

It has two limits, and both are real:

- **A path scope can never reach the files that are in no tree at all** — a root
  manifest, a dotfile. Read the summary and overview layers as a separate pass.
- **A token sweep finds names, and a stale claim need not contain one.** Two
  further stale claims sat in files the enumerator *did* cover, under wordings it
  did not match `[025]`.

**Pair it with a positive control and a cross-tree control.** A broken
instrument finds nothing anywhere, so a clean result alone proves nothing. The
skill `checking-a-repository-wide-claim` says what each control is, and how the
two turn a clean result into evidence.

**And when a predicate is tightened, grep the *test* side for filters built
against the loose one.** One test checked a set of example names against the
grammar of names. A task moved it from a lenient grammar to the canonical one,
which accepts one spelling for each name. The same file's candidate scanner and
shape explainer still matched the lenient rule. So the sweep reported the
examples clean for a class of names that it never handed to the parser. A
duplicated leniency is free while the parser is lenient, and silent in *both*
directions the moment it is not `[025]`.

## An error message read as a specification

**A library's error message is a specification of a persistent state. The code
that uses the library is the only party that can act on it after the failing
run has gone.**

Read every error variant whose message describes a persistent state of the
artifact. Ask **which of your own commands can meet that state later**.

Of nine variants in one library, three described a persistent state. One of them
had no owner at all, because the process that produced the message reported and
exited. Every later command met the damaged tree in silence `[024]`. The
contrasting case is the variant that says in as many words that the artifact is as it was found.
A retry is safe, and nothing needs to recognise anything.

The same reading applies to any store whose failures persist. Where a design
forbids removal, this is structural rather than incidental: a damaged artifact is
never tidied away.

**And check the words, not a summary of them.** One offending message was
carried verbatim through a design document and three planning documents. Each
came with a one-line summary of what was wrong with it, and the summary named the
wrong half.

Four of its six clauses were true in the vocabulary of the code that
used the library. The defect was the *operation the message names*. A summary of
a message cannot be checked clause by clause, and the message can. So put each
clause beside the glossary entry it lands on and mark it true or false `[021]`.

## Equivalence tests, while both implementations are live

While a group of commands moves from an old implementation to a new one, there
are **two live implementations of one contract**. An equivalence test between
them is one of three instruments that a refactor onto an already-checked library
needs in place of a model. The other two are transcription suites and
enumerate-then-classify sweeps `[025]`.

**The schedule is what makes the instrument work: such tests die with the old
side.** So spend the evidence *before* the old implementation is removed, not
after. That is what turns *this is a pure refactor* into a measured claim rather
than an argued one.

(No entry of the log states this rule. The log's note on how
the skill was drawn from it records the rule. The rule was first stated when the
increment of work that did the refactor closed.)

## An instrument that succeeds and reports nothing

This is the most frequent failure in the log, and it took five forms. Each time,
the instrument **succeeded** and reported nothing:

| where | what happened | `[entry]` |
|---|---|---|
| the tool | Alloy and Quint both report *found nothing* with exit code 0 | `[002, 003]` |
| the runner | a JVM too old to start Alloy printed nothing, recorded as seven holding checks and thirteen unfired witnesses | `[003]` |
| the test harness | `cargo test` stops after the first failing binary, so a mutation round silently omitted every integration test — one flag, `--no-fail-fast`, in a tool nobody would think to distrust | `[012]` |
| the harness wrapper | a caught mutation's failure line contains the word `error`, so a naive did-it-compile check reads every success as a build failure | `[014]` |
| the platform | APFS, the macOS file system, refuses to create a non-UTF-8 filename. So the branch that stops at such a name is unreachable on the host. **A skipped test reports what a passing one reports** | `[006]` |

**One defence works for every form.** A suite containing only *must-hold*
claims cannot detect that it did not run. A suite that also contains
*must-be-reached* claims detects it immediately, because every witness failing
at once is a signature no real defect produces `[003]`. Assert which fact is
true on the host rather than skipping `[006]`. Make every runner find its own
toolchain and abort on a tool-did-not-run signature rather than recording it as
a result.
