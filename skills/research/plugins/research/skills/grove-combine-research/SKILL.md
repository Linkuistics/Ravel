---
name: grove-combine-research
description: The skill for a Grove `combine-research` session. The session merges everything that the two surveys of a research pair cover into one document, and it flags each disagreement between them. It counts an agreement as weak evidence unless the two surveys reached it through different primary sources. Use when the launch prompt names this skill, or when running a `combine-research` session in a Grove working tree.
harnesses: [any]
---

# combine-research

A `combine-research` session merges the two surveys of a research pair into
one document. It flags each disagreement between them. It also challenges
each claim on which they agree.

**Load the `grove` skill now.** `grove` is the bare skill name. If your
harness requires a plugin namespace, use the namespace under which `grove` is
actually installed. Do not assume one. If you cannot find or read the `grove`
skill, follow the launch prompt's rule for a missing kind skill.

Grove keeps a workstream, a grove, as a tree of task files. A leaf is one task
file, and one session does its whole work. A kind is the type of session that
a leaf runs, and each kind has its own skill.

The `grove` skill is the common skill: the skill of every kind loads it first.
It holds everything that this kind does not own: the constraints, the
bootstrap, and the execute, decompose, retire and commit procedures. What
follows belongs to `combine-research`, and no other file states it.

## What the session writes

A `combine-research` session normally runs without a human. Like every Grove
session, it may still stop and ask a person, as the `grove` skill allows. It
merges what the two surveys cover into one
document, `docs/research/<slug>.md`. `<slug>` stands for the name that the
leaves of the pair share. The path is the path of the two surveys without
their suffixes `-a` and `-b`. The session lists every disagreement between
the two surveys in the combined document, with the evidence that each survey
gives.

## Why this session challenges the surveys

**This session challenges the claims of the two surveys, and neither research
session does.** That challenge is the one check that neither survey can make
on itself. Models from two vendors, trained on overlapping data, can agree on
something false. So a merge that takes every agreement as confirmation raises
confidence exactly where it should lower it. A shared error then passes for
independent confirmation.

**Agreement without independent primary sources is a warning sign, not a
confirmation.** For each claim on which the two surveys agree, ask whether
they reached it through *different* primary sources. If they cite the same
blog post, or neither cites anything, that agreement is worth less than a
disagreement. Record the answer beside each agreed claim in the combined
document. Name the sources that each survey gives for the claim, and say how
far they are independent of each other.
