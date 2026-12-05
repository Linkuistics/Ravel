# research-family: intended semantics

This record states what the skill `research-family` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `research-a` kind or of the `research-b` kind. Each of the two
kind skills loads this skill after the `grove` skill. A review compares each
cleanup of the skill with this record. A change that would make the record
false is substantive, and the owner decides it.

The rules in this record are the rules of the original text, the snapshot
that the section "Sources" names. The cleanup of `research-skills-k86` added
a heading, an opening and explanations of Grove's names. It replaced some
words with more explicit words. The section "Names that changed" lists each
of them. The cleanup intends no change of rule. Its review,
`review-impl` on the same handle, checks that claim against the snapshot.

## Sources

- **The original text.** The snapshot commit `2136d0de` on `main` holds it,
  at `packs/research/plugins/research/skills/research-family/SKILL.md`. That
  commit holds the trunk of the ResearchSkills repository at commit
  `67cb6c856d93d8102e3dbc2d29519fd39cfb365d`, unchanged.
- **Grove.** The skill came from
  `plugins/grove/skills/grove/references/research.md` in Grove commit
  `6eb881035a8eea1f4bb91ca1394dcbe7ddf1ec2e`. The pack's `README.md` names
  that commit. The move to the pack added the front matter, and it changed
  no other text.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before this cleanup.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `research-skills-k86`
  converted the text by the writing rules, in its own commit.
- **Dependencies.** The skill loads no other skill. The two kind skills,
  `grove-research-a` and `grove-research-b`, load it, and they load the
  `grove` skill before it. The skill names the kind `combine-research`,
  whose skill is in the same folder.

## Purpose and when the skill applies

The skill holds the procedure that the two research kinds share. A session of
either kind surveys the literature and the prior art on one question. The
survey cites its sources, and it seeks breadth.

A session applies the skill when the skill `grove-research-a` or
`grove-research-b` directs it here. The description in the front matter says
the same.

## What the skill makes the agent do

- The session normally runs without a human. The original says "AFK".
- Each claim that a tool had a problem, a failure-mode claim, carries a
  citation: an issue link, a quotation from a thread or a post-mortem. The
  citations are primary sources. The original gives the reason: a later
  decision record (ADR) builds its rationale from them.
- For each earlier tool that the survey covers, the survey answers one
  question: with the tool uninstalled, what is still legible? The original
  calls this the walk-away check, and it requires one for each system.
- Where a search found no primary source, the survey says so explicitly. The
  original treats "No primary source found" as a finding.
- A `research-a` session writes its survey to `docs/research/<slug>-a.md`. A
  `research-b` session writes its survey to `docs/research/<slug>-b.md`.
  `<slug>` is the name that the two leaves of a pair share.
- A `research-a` leaf without a pair also writes the `-a.md` file.

## What the skill forbids

- The session does not interview a human. The original says "No grilling".
- The session does not grow the task tree. The original says "no tree
  growth". It does not say how this rule meets the rule of Grove's common
  skill for a leaf that proves too big. The section "Open points" names that gap.
- The two researchers do not get different task texts. The original says
  "Both researchers get the same brief."
- Neither researcher is adversarial. The second is not framed as "find what
  the first got wrong". Both seek breadth.

## What the skill leaves the agent free to do

- The skill sets no form for the survey beyond its three contents and its
  path. It sets no limit on the number of sources or tools.
- It says nothing about whether a researcher reads the other survey's file.
- It leaves the choice between one survey and a pair to the session that
  creates the leaves. A single survey that needs no second corpus is a
  `research-a` leaf.
- Like every Grove session, the session may stop and ask a person. The
  original mark "AFK" does not forbid that. Grove's glossary in
  `looper/CONTEXT.md` says that the mark predicts the usual path and does not
  give or withhold permission.

## Reasons that the skill gives

- The two kinds have one discipline. They differ only in what the owner's
  policy starts for each kind. So a single survey is a `research-a` leaf.
- A citation separates evidence from "mood", and an ADR later uses it.
- The walk-away check is the cheapest property to demand, and the most
  revealing. It separates the designs that can be borrowed from the designs
  that cannot.
- A recorded silence is a confidence signal. It stops a later reader from
  running the same fruitless search.
- The pair buys breadth. Breadth comes from the difference between the
  corpora, not between the questions. Two briefs give two surveys that cannot
  be merged.
- An adversarial second researcher discards the breadth that the pair pays
  for. It is biased toward the first survey's frame. The adversarial move
  belongs to `combine-research`.
- The two leaves of a pair share one slug. Without a path for each kind, the
  two surveys would overwrite each other. Because a single survey also writes
  `-a.md`, a `-b` survey added later renames nothing.

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| No heading | "The shared procedure of a research survey" | The heading of the file |
| "(both AFK)" | "normally run without a human. Like every Grove session, a session of either kind may still stop and ask a person" | "What the two kinds do" |
| "No grilling" | "does not interview a human" | "What the two kinds do" |
| "no tree growth" | "does not add leaves to the task tree" | "What the two kinds do" |
| "the owner's policy" | "the owner's configuration" | "What the two kinds do" |
| "second corpus", "the corpora" | "second body of knowledge", "the knowledge that the two researchers bring" | "What the two kinds do", and the same task text |
| "What the survey owes" | "What each survey must contain" | A heading |
| "A citation per failure-mode claim" | "A citation for each claim about how a tool fails" | The first content |
| "mood" | "an impression" | The first content |
| "what an ADR's rationale is later built from" | "A later architecture decision record (ADR) builds its reasons from" | The first content |
| "A walk-away check per system", "legible" | "A check of what stays readable without each tool", "readable" | The second content |
| "the cheapest invariant to demand" | "the cheapest property to require" | The second content |
| "architectures" | "designs" | The second content |
| "where the search found silence" | "where the search found nothing" | The third content |
| "a confidence signal" | "tells a reader how much confidence a claim deserves" | The third content |
| "What the pair owes each other" | "How the two surveys of a pair relate" | A heading |
| "the same brief", "two briefs" | "the same task text", "two different task texts" | The pair |
| "surveys you cannot union" | "surveys that the combining session cannot merge into one" | The pair |
| "Neither researcher is adversarial" | "Neither researcher looks for the other's errors" | The pair |
| "the adversarial move" | "the challenge of the surveys' claims" | The pair |
| "the first survey's frame" | "the way that the first survey framed the question" | The pair |
| "share one slug" | "have the same name, which the paths below show as `<slug>`" | The output path |
| "clobber each other" | "overwrite the other's file" | The output path |
| "A solo `research-a`" | "A `research-a` leaf without a pair" | The output path |

The cleanup kept the names that Grove's core uses in its commands, such as
"leaf", "kind" and "grove". Its opening explains each of them. It kept the
placeholder `<slug>`, because the paths use it.

## Open points

- **The rule against tree growth.** Grove's common skill tells a session to
  decompose a leaf that proves too big for one session. This skill forbids a
  research session to grow the tree. Neither text says which rule wins.
  Proposal 2 of `proposals.md` puts the two readings to the owner.
- **A researcher's view of the other survey.** The rules on breadth rest on
  two independent surveys. But no rule tells a `research-b` session to leave
  the `-a.md` file unread. A `research-a` session usually runs first, so its
  file is often in the working tree. Proposal 3 adds that rule.
- **A `-b` survey added later.** The skill says that a later `-b` survey
  renames nothing. Grove's `references/decompose.md` creates a pair in one
  call, because a `-b` leaf created after the `-a` session would inherit its
  frame. Proposal 3 covers a later `-b` survey too.
- **The record of a silence.** The reason for the note is that a later reader
  skips the same search. A note without the place and the terms of the search
  cannot show that the search was the same. Proposal 4 asks for them.
- **The base of `docs/research/`.** The path does not say what it is relative
  to. In this repository, surveys live under a component, such as
  `launcher/docs/research/`. The paths of Grove's common skill, such as
  `docs/adr/`, have the same gap. So the review of Grove's core owns the
  point, and this cleanup makes no proposal.

## Pinned wording

The folder's conformance manifest, `plugins/research/conformance/rules.tsv`,
owns six rules of this skill. They are `both-researchers-get-one-brief`,
`citation-per-failure-mode-claim`, `research-output-path-per-kind`,
`researchers-are-not-adversarial`, `silence-is-a-finding` and
`walk-away-check-per-system`. No row pins a phrase, so the cleanup changed no
row.
