# grove-combine-research: intended semantics

This record states what the skill `grove-combine-research` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is a session of the `combine-research` kind. A review compares each cleanup
of the skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The record states the rules of the text after the application
`research-changes-k88`. That text comes from the original, the snapshot that
the section "Sources" names. The cleanup of `research-skills-k86` added an
opening, two headings and explanations of Grove's names, and it changed no
rule. The owner then decided the cleanup's proposals in the sitting
`research-decisions-k87`, and the application applied the approved ones. The
section "Changes that the owner approved" lists them. The section "Names that
changed" gives the original name of each name that the cleanup changed.

## Sources

- **The original text.** The snapshot commit `2136d0de` on `main` holds it,
  at `packs/research/plugins/research/skills/grove-combine-research/SKILL.md`.
  That commit holds the trunk of the ResearchSkills repository at commit
  `67cb6c856d93d8102e3dbc2d29519fd39cfb365d`, unchanged.
- **Grove.** The skill came from
  `plugins/grove/skills/grove-combine-research/` in Grove commit
  `6eb881035a8eea1f4bb91ca1394dcbe7ddf1ec2e`. The pack's `README.md` names
  that commit, and it says that the move to the pack changed the opening
  paragraph of each kind skill.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `research-skills-k86`
  converted the text by the writing rules, in its own commit, and cleaned it
  up.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill
  in `skills/looper`. It does not load `surveying-literature-and-prior-art`. The surveys that it
  merges follow that skill, whose record is `surveying-literature-and-prior-art.md`.

## Purpose and when the skill applies

The skill makes a `combine-research` session merge the coverage of two
surveys into one research document. The session flags every disagreement
between the surveys. It also makes the one adversarial check that neither
survey can make on itself. The description in the front matter says the
same in plain words. It says that the session merges everything that the two
surveys cover. It also says that the session counts an agreement as weak
evidence unless the two surveys reached it through different primary
sources.

A session applies the skill when the launch prompt names it, or when it runs
a `combine-research` session in a Grove working tree. The original said "a
grove mandate" for the launch prompt.

## What the skill makes the agent do

- The session loads the `grove` skill. It uses the bare name `grove`, or the
  namespace under which the skill is actually installed. It assumes no
  namespace.
- When it cannot find or read the `grove` skill, it follows the launch
  prompt's rule for a missing kind skill.
- It takes everything that the kind does not own from Grove's common skill:
  the constraints, the bootstrap, and the execute, decompose, retire and
  commit procedures.
- It normally runs without a human. The original says "AFK".
- It writes the union of the two surveys' coverage to
  `docs/research/<slug>.md`. The original calls that path "unadorned": it has
  no `-a` or `-b` suffix.
- It lists every disagreement between the two surveys in the combined
  document, with the evidence that each survey gives.
- It carries the adversarial move. For each claim on which the surveys agree,
  it asks whether they reached the claim through different primary sources.
- It treats agreement without independent primary sources as a red flag, not
  as a confirmation. When both surveys cite the same blog post, or neither
  cites anything, that agreement is worth less than a disagreement.
- It records the answer beside each agreed claim in the combined document. It
  names the sources that each survey gives for the claim, and it says how far
  they are independent of each other.

## What the skill forbids

- The session does not merge the surveys in a purely confirmatory way. The
  original states this through its reason: such a merge raises confidence
  where it should lower it.
- The skill gives the adversarial move to this kind, not to either survey.
  The `surveying-literature-and-prior-art` skill states the matching rule for the two
  researchers.

## What the skill leaves the agent free to do

- The skill sets no form for the combined document, beyond the list of
  disagreements and the record beside each agreed claim. It does not say
  whether the record is a section of its own or a note at each claim.
- It sets no labels for how far the sources are independent.
- It does not say how the session settles a disagreement. It asks only that
  the session lists it with the evidence of each survey.
- Like every Grove session, the session may stop and ask a person. The
  original mark "AFK" does not forbid that. Grove's glossary in
  `looper/CONTEXT.md` says that the mark predicts the usual path and does not
  give or withhold permission.

## Reasons that the skill gives

- Neither survey can challenge itself, so the combining kind makes the
  adversarial check.
- Two vendors trained on overlapping corpora can agree on something false. A
  purely confirmatory merge then raises confidence exactly where it should
  lower it. The original calls the result "a correlated error laundered as
  corroboration".

## Changes that the owner approved

The owner approved two changes on 6 December 2026. The running log of
`research-decisions-k87` holds each decision in the owner's words.

1. The session lists every disagreement in the combined document, with the
   evidence that each survey gives. The original said only "flag every
   disagreement". The session also records, beside each agreed claim, the
   sources that each survey gives and how far they are independent. The
   original asked the question and did not say that the session keeps the
   answer.
2. The description in the front matter says what the session does, in plain
   words. The original used "union", "the adversarial move" and "a grove
   mandate".

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| "the shared spine" | "the common skill: the skill of every kind loads it first" | The paragraph on the `grove` skill |
| "(AFK)" | "normally runs without a human. Like every Grove session, it may still stop and ask a person" | "What the session writes" |
| "union two surveys' coverage into" | "merges what the two surveys cover into one document" | "What the session writes" |
| "the unadorned `docs/research/<slug>.md`" | "`docs/research/<slug>.md` ... the path of the two surveys without their suffixes `-a` and `-b`" | "What the session writes" |
| "This kind, not either producer, carries the adversarial move" | "This session challenges the claims of the two surveys, and neither research session does" | "Why this session challenges the surveys" |
| "Two vendors trained on overlapping corpora" | "Models from two vendors, trained on overlapping data" | The same section |
| "a purely confirmatory combine" | "a merge that takes every agreement as confirmation" | The same section |
| "a correlated error laundered as corroboration" | "A shared error then passes for independent confirmation" | The same section |
| "Agreement without independent primary sourcing is a red flag" | "Agreement without independent primary sources is a warning sign" | The same section |

The cleanup kept the names that Grove's core uses in its commands, such as
"leaf", "kind" and "grove". Its opening explains each of them. The new
explanation of `<slug>`, the name that the leaves of the pair share, comes
from the `surveying-literature-and-prior-art` skill. The cleanup also moved the sentence "What
follows belongs to `combine-research`" after the explanation of the `grove`
skill. It still comes before the kind's own rules.

## Open points

The owner's decisions closed the two open points of the cleanup: where the
checks go, and the description. No open point remains.

## Pinned wording

The folder's conformance manifest, `plugins/research/conformance/rules.tsv`,
owns three rules of this skill. They are
`agreement-without-independent-primary-sourcing-is-a-red-flag`,
`combine-records-the-sources-of-each-agreement` and
`combine-writes-the-union`. The application added the row
`combine-records-the-sources-of-each-agreement`. No row pins a phrase, so no
reworded statement changed a row.
