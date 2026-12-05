# grove-combine-research: intended semantics

This record states what the skill `grove-combine-research` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is a session of the `combine-research` kind. A review compares each cleanup
of the skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The rules in this record are the rules of the original text, the snapshot
that the section "Sources" names. The cleanup of `research-skills-k86` added
an opening, two headings and explanations of Grove's names. It replaced some
words with more explicit words. The section "Names that changed" lists each
of them. The cleanup intends no change of rule. Its review, `review-impl` on
the same handle, checks that claim against the snapshot.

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
- **Changes before this cleanup.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `research-skills-k86`
  converted the text by the writing rules, in its own commit.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill
  in `skills/looper`. It does not load `research-family`. The surveys that it
  merges follow that skill, whose record is `research-family.md`.

## Purpose and when the skill applies

The skill makes a `combine-research` session merge the coverage of two
surveys into one research document. The session flags every disagreement
between the surveys. It also makes the one adversarial check that neither
survey can make on itself. The description in the front matter says the
same.

A session applies the skill when a Grove mandate names it, or when it runs a
`combine-research` session in a Grove working tree.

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
- It flags every disagreement between the two surveys.
- It carries the adversarial move. For each claim on which the surveys agree,
  it asks whether they reached the claim through different primary sources.
- It treats agreement without independent primary sources as a red flag, not
  as a confirmation. When both surveys cite the same blog post, or neither
  cites anything, that agreement is worth less than a disagreement.

## What the skill forbids

- The session does not merge the surveys in a purely confirmatory way. The
  original states this through its reason: such a merge raises confidence
  where it should lower it.
- The skill gives the adversarial move to this kind, not to either survey.
  The `research-family` skill states the matching rule for the two
  researchers.

## What the skill leaves the agent free to do

- The skill sets no form for the combined document.
- It does not say where the session records a disagreement, or the answer to
  its question about independent sources. The section "Open points" names
  this gap.
- It does not say how the session settles a disagreement. It asks only for a
  flag.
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
from the `research-family` skill. The cleanup also moved the sentence "What
follows belongs to `combine-research`" after the explanation of the `grove`
skill. It still comes before the kind's own rules.

## Open points

- **Where the checks go.** The skill makes the session ask, for each agreed
  claim, whether the sources are independent. It does not say that the
  session records the answer, or where it flags a disagreement. Each combined
  document in this repository records both, each in a section of its own.
  Examples are `launcher/docs/research/harness-delivery.md` and
  `looper/docs/research/specification-capture.md`. Proposal 5 of
  `proposals.md` writes that practice into the skill.
- **The description.** The description in the front matter uses "union",
  "the adversarial move" and "a grove mandate". Proposal 1 gives a plain
  description.

## Pinned wording

The folder's conformance manifest, `plugins/research/conformance/rules.tsv`,
owns two rules of this skill. They are
`agreement-without-independent-primary-sourcing-is-a-red-flag` and
`combine-writes-the-union`. No row pins a phrase, so the cleanup changed no
row.
