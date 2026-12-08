# Selecting models for Grove work

This file guides the choice of a harness, a model and an effort for each kind
of Grove work. The section "Choose model and effort together" of the skill
sends the agent here.

Evaluate a **harness, model and effort combination**, not a model name in
isolation. Record the date, the supported model ID, the effort spelling and
the tool access. Also record the context needs and the pricing or subscription
constraints that matter to the user.

## Build the evidence

Consult current official model and harness documentation for availability and
supported settings. Also search the general web for independent evaluations
and first-hand task results. Open the original reports. Repeated summaries of
one vendor chart are one source, not corroboration.

For each useful comparison, record its task type, harness, effort, sample size
and grading method. Also record its quality, latency and cost basis. Separate
API list-price cost from subscription usage. A pipeline's "Standard" or "Max"
label may combine several effort settings. Do not turn it into a single CLI
flag. Aggregate leaderboards and saturated toy tasks supply weak evidence for a
difficult decision that is specific to one repository.

Compare cost and time **per accepted task**. Include retries, reviews and human
repairs, and the downstream rework across the task tree that the choice
causes. Acceptance of an upstream artifact does not establish that its errors
have been discovered. Per-token price alone does not establish which model is
cheaper. Higher effort is not guaranteed to improve results. Report missing
comparative evidence, especially for new releases and for work that is not
coding.

## Read the task contract

Use the obligations of the installed skill to tell these kinds of work apart:

- Discovery, ambiguous requirements and architectural trade-offs.
- Bounded execution with settled acceptance criteria.
- Adversarial review that must discover an unstated defect.
- Integration that must reject false findings, and also repair real ones.
- Research grounded in sources, and the reconciliation of conflicting
  evidence.
- Prose editing, technical drafting and consistency checks of a whole
  document.
- Deterministic release mechanics, and judgement about what must survive them.

These are features of the work, not set tiers of models. For example, a short
repair of concurrent code may require more judgement than a large mechanical
migration.
The `proof` kind of the writing pack may need stronger reasoning than the
sentence-level edits of its `copy-edit` kind.

**Higher abstraction, a higher cost of error or both justify more effort.**
Consider coupled constraints, uncertainty, downstream dependencies,
reversibility and the strength of available checks. Requirements, design and
planning often warrant higher effort, because a mistake can shape many later
tasks. Do not cap recommendations at high. Include supported higher settings
where the reasoning demands or the consequences justify them. Additional effort
does not replace human clarification, evidence or deterministic verification.

Treat effort as a control that is specific to each model. Evidence that max is
wasteful for one model or task does not justify a lower setting of another
model for abstract work. Keep an existing allocation for demanding tasks,
unless task-specific reasoning or a comparable evaluation supports a change.
State when a new recommendation is an inference rather than a measured
improvement.

Every review requires a different model provider from its producer. This
requirement does not make agreement independent evidence when both sides use
the same source. Identify review relationships from the task contracts.
`review-X` examines the artifact that `X` produced, including the integrations
before it that changed the artifact. Inspect custom review contracts too.

Editorial stages that edit the artifact, such as `copy-edit`, are not automatically review sessions
merely because they read it. Keep any diversity requirements that their own
contracts specify for them.

## A table by kind, and selection per launch

Use defaults by task kind as the first estimate. Tailor the choice of one
checkout, or the route of one kind, to the specific task and its briefs.
Consider its uncertainty, the strength of its verification, the consequences
of a miss and its degree of abstraction. Also consider its downstream
dependencies and its observed failures. Unknown risk or missing context is not
evidence for a lower allocation. Keep the user's explicit choices of model and
effort.

If an explicit review choice conflicts with provider separation, report the
conflict and do not apply it. Resolve an eligible choice within the authorised
scope. An explicit override does not waive provider separation.

For a policy that consults a table by kind, check each pairing of producer and
review under every selection that the policy offers. This proves a prospective
pairing only. A change to a table does not change the identity of a past
producer.

A provider change can affect pending reviews. Check each of them against the
finishing receipt that its `**Creator:**` line carries, or against the human's
account. Resolve unknown provenance before you activate a pairing that
conflicts or that no one can check.

A policy that enforces the pairing at launch needs, as context, the creator of
the reviewed artifact and the actual model provider of that creator.
`assets/ravel-policy/examples/grove-review.rhai` reads both, as
[policy.md](policy.md) describes. A policy of the user's own must exclude that
provider before it chooses, and it must refuse when it cannot. Identify the
underlying model provider, not its gateway or the executable that hosts it.
Missing provenance requires resolution, not an assumption based on the current
default producer.

A policy can also select per task. Its `select` receives the prompt and the
task file. It may hand the prompt to a deciding agent that it launches and
reaps. No such policy ships.

The prompt is a mandate to carry the task out. So
the policy's owner must keep a deciding agent from executing the task, and
from changing the tree. The owner controls what the agent is told, which tools
it has and whether it can write. Do not invent a Grove hook or a task-file
field for selection.

A learned selector needs outcomes from comparable tasks, and an approved menu
of pairs of model and effort. Treat its option probability as a classification
signal, until held-out outcomes show calibration for successful task
completion. Before you let it change launches, compare it with the standing defaults
by task kind. Also compare it with a simple baseline of rules.

Ravel substitutes nothing for a refused selection. A policy can fall back to
its own table on insufficient context, an unavailable model or a failed
selection. Such a policy must say so in its `reason`. A fallback must satisfy
the same constraint on the review's provider. If no fallback does, refuse with
an actionable remedy. Availability or cost does not relax the rule.
