# surveying-literature-and-prior-art: intended semantics

This record states what the skill `surveying-literature-and-prior-art` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `research-a` kind or of the `research-b` kind. Each of the two
kind skills loads this skill after the `grove` skill. A review compares each
cleanup of the skill with this record. A change that would make the record
false is substantive, and the owner decides it.

The record states the rules of the text after the application
`research-changes-k88`. That text comes from the original, the snapshot that
the section "Sources" names. The cleanup of `research-skills-k86` added a
heading, an opening and explanations of Grove's names, and it changed no
rule. The owner then decided the cleanup's proposals in the sitting
`research-decisions-k87`, and the application applied the approved ones. The
section "Changes that the owner approved" lists them. The section "Names that
changed" gives the original name of each name that the cleanup or the
application changed.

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
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `research-skills-k86`
  converted the text by the writing rules, in its own commit, and cleaned it
  up.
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
the same. It also names three things that the skill states. They are what
each survey must contain, how the two surveys of a pair relate, and which
file each kind writes.

## What the skill makes the agent do

- The session normally runs without a human. The original says "AFK".
- Each claim that a tool had a problem, a failure-mode claim, carries a
  citation: an issue link, a quotation from a thread or a post-mortem. The
  citations are primary sources. The original gives the reason: a later
  decision record (ADR) builds its rationale from them.
- For each earlier tool that the survey covers, the survey answers one
  question: with the tool uninstalled, what is still legible? The original
  calls this the walk-away check, and it requires one for each system.
- For each case where the search found no primary source, the survey writes
  a note. The original treats "No primary source found" as a finding. The
  note names the places that the search looked in and the terms that it
  used. For each place, it also names a known item that the same search
  method found there.
- A `research-a` session writes its survey to `docs/research/<slug>-a.md`. A
  `research-b` session writes its survey to `docs/research/<slug>-b.md`.
  `<slug>` is the name that the two leaves of a pair share.
- A `research-a` leaf without a pair also writes the `-a.md` file.
- When its question proves too big for one session, the session decomposes
  its own leaf, as Grove's common skill directs. Every part adds to the one
  file that its kind writes.
- Each researcher builds its survey from its own search.

## What the skill forbids

- The session does not interview a human. The original says "No grilling".
- The session does not create leaves for new work that it finds. The
  original says "no tree growth". The decomposition of its own leaf is not
  new work, so the rule does not forbid it.
- The two researchers do not get different task texts. The original says
  "Both researchers get the same brief."
- Neither researcher is adversarial. The second is not framed as "find what
  the first got wrong". Both seek breadth.
- A researcher does not open the other survey's file, even when the file is
  already in the working tree. The rule also holds for a `-b` survey that a
  later leaf adds after the `-a` survey exists.

## What the skill leaves the agent free to do

- The skill sets no form for the survey beyond its three contents and its
  path. It sets no limit on the number of sources or tools.
- It sets no form for the note on a missing primary source beyond its places,
  its terms and a known item for each place.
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
  running the same fruitless search. The places and the terms let that reader
  see that a new search would be the same. A known item for each place shows
  that the search could find a match.
- The pair buys breadth. Breadth comes from the difference between the
  corpora, not between the questions. Two briefs give two surveys that cannot
  be merged.
- An adversarial second researcher discards the breadth that the pair pays
  for. It is biased toward the first survey's frame. The adversarial move
  belongs to `combine-research`.
- A survey that starts from the other survey takes on its frame and its
  sources. The pair then loses its breadth.
- The two leaves of a pair share one slug. Without a path for each kind, the
  two surveys would overwrite each other. Because a single survey also writes
  `-a.md`, a `-b` survey added later renames nothing.

## Changes that the owner approved

The owner approved four changes on 6 December 2026. The running log of
`research-decisions-k87` holds each decision in the owner's words.

1. A session whose question proves too big for one session decomposes its
   own leaf. Every part adds to the one file that its kind writes. The
   original forbade "tree growth", and it did not say how that rule meets
   the decomposition of a leaf.
2. Each researcher builds its survey from its own search, and it does not
   open the other survey's file. This rule is new.
3. The note on a missing primary source names the places, the terms and a
   known item for each place. The original asked only for the note.
4. The description in the front matter says what the skill states, in plain
   words. The original said "what a survey owes and what the pair owes each
   other".

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. The application changed two of them again, with the
approved text. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| No heading | "The shared procedure of a research survey" | The heading of the file |
| "(both AFK)" | "normally run without a human. Like every Grove session, a session of either kind may still stop and ask a person" | "What the two kinds do" |
| "No grilling" | "does not interview a human" | "What the two kinds do" |
| "no tree growth" | "does not create leaves for new work that it finds" | "What the two kinds do" |
| "the owner's policy" | "the owner's configuration" | "What the two kinds do" |
| "second corpus", "the corpora" | "second body of knowledge", "the knowledge that the two researchers bring" | "What the two kinds do", and the same task text |
| "What the survey owes" | "What each survey must contain" | A heading |
| "A citation per failure-mode claim" | "A citation for each claim about how a tool fails" | The first content |
| "mood" | "an impression" | The first content |
| "what an ADR's rationale is later built from" | "A later architecture decision record (ADR) builds its reasons from" | The first content |
| "A walk-away check per system", "legible" | "A check of what stays readable without each tool", "readable" | The second content |
| "the cheapest invariant to demand" | "the cheapest property to require" | The second content |
| "architectures" | "designs" | The second content |
| "where the search found silence" | "for each case where the search found no primary source" | The third content |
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

- **A task text that carries a frame.** The rule on one search for each
  researcher keeps a researcher from the other survey's file. A later task
  that adds a second survey can still carry the first survey's framing in
  its task text. The sitting named that limit, and no rule covers it.
- **The base of `docs/research/`.** The path does not say what it is relative
  to. In this repository, surveys live under a component, such as
  `launcher/docs/research/`. The paths of Grove's common skill, such as
  `docs/adr/`, have the same gap. So the review of Grove's core owns the
  point, and this cleanup makes no proposal.

## Pinned wording

The folder's conformance manifest, `plugins/research/conformance/rules.tsv`,
owns seven rules of this skill. They are `both-researchers-get-one-brief`,
`citation-per-failure-mode-claim`,
`each-researcher-builds-from-its-own-search`,
`research-output-path-per-kind`, `researchers-are-not-adversarial`,
`silence-is-a-finding` and `walk-away-check-per-system`. The application
added the row `each-researcher-builds-from-its-own-search`. No row pins a
phrase, so no reworded statement changed a row.
