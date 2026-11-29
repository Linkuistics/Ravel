# skills

<!-- tc: pending because the conversion has not reached this part of the document -->

The `grove` skill plugin under `plugins/`, and the external packs that Grove's
pack record names — the language of **authoring, packaging, triggering and installing** a skill.

**Scope boundary.** A skill's own *subject matter* — jj's working-copy-as-commit,
for example — belongs to that skill and its ADRs, not here. The
explicitly scoped shared decomposition vocabulary below is the exception: it
defines the protocol shared by the design, modelling, simplification and Grove
skills. Other entries concern the corpus's packaging and operation.

## Language

### Units and packaging

**Skill**:
A directory containing `SKILL.md` — YAML frontmatter (`name`, `description`) over
a markdown body — as defined by the open Agent Skills standard, so it loads on
any conforming harness.
_Avoid_: "command" (a Claude Code slash command is a different artifact), "prompt",
"agent".

**Plugin**:
Claude Code's packaging unit — `plugins/<name>/` holding `.claude-plugin/plugin.json`
and a `skills/` directory — and a Claude Code concept only; Ravel delivers
the same [[Skill]] directories to every harness. The skill folders of the
Ravel repository hold no plugin manifest. The marketplace files of Grove's keg
name the hooks plugin `technical-communication-hooks`. Their own repositories
ship `personal`, `guardrail` and `testanyware`.

<!-- tc: on -->

**Pack**:
A repository whose plugin directories ship methodology skills or craft skills.
Core is the pack in Grove's repository, and its plugin `grove` holds the spine
and the core kind skills. An external pack is a pack in another repository,
such as RequirementsSkills. `docs/specs/external-pack-contract.md` states how an
external pack joins Grove's methodology.
_Avoid_: "plugin" for a whole pack. One pack can ship more than one [[Plugin]].

**Source directory**:
The plugin directory `plugins/<plugin>/` inside a checkout of a [[Pack]]. Ravel
captures it as a source, and a skill formula copies it into its keg. It has one or both of two skill roots:

- `skills/`: the kind skills and any family skill.
- `craft/`: the craft skills.

_Avoid_: the repository root as the source directory. Ravel would then capture
the README, the Taskfile and any cache in each capture.

**Keg source**:
The copy of one [[Source directory]] in a Homebrew keg, at
`libexec/skill-sources/<source-id>/`. The keg exposes it through a relative
directory symlink at `share/ravel/skills/<source-id>`. Homebrew links that
entry into [[Default skill directory]]. Its `resourceDigest` equals that of a clean
checkout of the same commit. `docs/specs/codex-skill-provisioning.md` states
the keg layout.

_Avoid_: the versioned path under `Cellar/`. Homebrew's cleanup erases it after
an upgrade.

**Default skill directory**:
`$(brew --prefix)/share/ravel/skills/`, where Homebrew links each installed
[[Keg source]] by its source ID. Ravel 2.0.0 reads it when the settings name no
sources, so `brew install` and `brew upgrade` are the whole skill setup.
Ravel's specification owns the contract.
_Avoid_: `~/.config/ravel/skills/`. Ravel refuses a real source inside its
configuration directory, and Homebrew cannot write in HOME.

**Skill formula**:
A Homebrew formula that installs one or more [[Keg source]]s. Grove's formula
carries core and the five domain packs. The formulae `personal`,
`superpowers`, `quint-llm-kit` and `testanyware` carry the others.
_Avoid_: "plugin installation" for it. A formula installs files, and Ravel
delivers them.

**Pack record**:
Grove's `plugins/packs.json`. For each domain [[Pack]] that Grove's formula
carries, it holds the pack's `path`, its source directory in the Ravel
repository. `task check:packs` reads it, and the release copies each pack from
it.
_Avoid_: the marketplace as the record of a pack's revision. That role ended
with native distribution.

**Hook adapter**:
A native plugin or extension that runs a skill's hooks, such as
`technical-communication-hooks`. Ravel installs no hook. A keg therefore ships
the marketplace file of each adapter, and each harness registers it from the
keg's stable path.
_Avoid_: "hooks skill". An adapter holds no skill.

<!-- tc: pending because the conversion has not reached this part of the document -->

**Marketplace**:
A catalogue file that a harness registers to reach each [[Plugin]] in it. **Its
identity is the `name` field, not its location.** Two kinds exist. A keg's
marketplace files, such as `writing-hooks` and `personal`, list the
[[Hook adapter]]s of that keg, and each harness registers them from the keg's
path. Grove's `.claude-plugin/marketplace.json` keeps the name `linkuistics`,
is retired and lists no plugin.
_Avoid_: treating the repository URL or owner as the namespace. Also avoid
naming a marketplace as the route of a skill.

### Invocation and triggering

<!-- tc: on -->

**Directed load**:
The sentence form "Load the `<name>` skill", which names a [[Skill]] that the
reading session must load. Pack text names another skill only in this form,
by its bare name. The conformance runner reads each directed load as an edge of
a kind's loaded path, across the supplied packs. An HTML comment, a fenced code
block or a block quote holds no directed load.
_Avoid_: a plugin-qualified name such as `grove:grove` in pack text. A pack move
changes the namespace, and the qualified name then addresses nothing.

**Bare skill name**:
The name of a [[Skill]] without a plugin namespace, such as `grove` or
`codebase-design`. Pack text writes "Load the `<name>` skill" for a directed
load and "the `<name>` skill" for a citation of a craft skill. Where a harness
needs a namespace, the session uses the namespace under which the skill is
actually installed.
_Avoid_: a plugin-qualified name in a load or a citation, because a later pack
move changes its plugin. Until their own moves, the kinds that leave core keep
`grove:grove` in their openings.

<!-- tc: pending because the conversion has not reached this part of the document -->

**Namespaced invocation** (`<plugin>:<skill>`):
How Claude Code addresses a [[Skill]] that arrived inside a [[Plugin]] —
`personal:using-jujutsu`, `grove:grove`. A skill directory that Ravel delivers has no
namespace, so the same skill is the bare directory name there. Two consequences.
A plugin skill is **addressed differently** from a personal skill of the same
name, which is why `grove:grove` coexisted with the `grove` the binary used to
provision into `~/.claude/skills/`. Claude Code's plugins reference states the
namespacing; it does not state a collision rule, so that consequence rested on
the namespacing plus the observed case — and the case is gone since
`delete-provisioning-k19`, which stopped any binary writing that path. And a
prompt that names a skill for a session to load names **one bare target** rather
than branching on the harness — the session adds the namespace its own harness
needs. The qualified names in this entry are examples of the native spelling;
pack text never writes one ([[Bare skill name]]).
_Avoid_: treating the two spellings as two skills, or making the caller choose
between them. A selection is the thing the naming exists to remove.

**Model-invoked** (the default):
A [[Skill]] whose `description` sits in every session's context, so the agent can
auto-fire it on a match. It spends standing **context load** — the description is
in the window every turn, needed or not.

**User-invoked** (`disable-model-invocation: true`):
A [[Skill]] reachable only by a human typing `/<name>` — never auto-fired, zero
standing context cost, spending **cognitive load** instead, since the human is the
index. The lever is for operator guidance rather than capability, which is why only
`authoring-conventions` and `guardrail`, both in PersonalSkills, pull it.
_Avoid_: "disabled skill" — it is fully functional, just hand-only.

**Description shape** (the house rule):
A one-sentence **capability** plus an explicit **"Use when …"** trigger clause, and
never a step-by-step **workflow** summary — a description that lists steps becomes a
shortcut the agent takes *instead of* reading the body. Deliberately overrides
`superpowers:writing-skills`' when-only rule, because a stated capability is
load-bearing routing signal for a reference corpus.
_Avoid_: "when-to-use only" (that is upstream's rule, not this one).

**`paths:` trigger**:
A frontmatter glob list scoping a [[Skill]] to matching files — a **Claude Code
plugin auto-activation extension beyond the Agent Skills spec**, whose only
activation channel is the `description`. Carried by the `coding-style*` skills of
EngineeringSkills, and inert wherever they arrive as a Ravel skill directory.
_Avoid_: assuming a `paths:`-triggered skill fires on a spec-only harness.

**Hook-carrying skill**:
A [[Skill]] whose frontmatter declares Claude Code `hooks:`, so activating it
installs tool-call interception for the session. Only `guardrail`, in the
`guardrail` plugin of PersonalSkills, does — a
`PreToolUse` gate that asks rather than denies. Claude Code only; the block is a
no-op elsewhere.
_Avoid_: calling an [[Always-on skill]] hook-carrying. Its hooks are not in its
frontmatter, and they run in every session.

**Always-on skill**:
A [[Skill]] whose instruction reaches every session through a [[Harness entry]],
not only when its `description` matches. It costs context on every turn, so one
switch turns all of its always-on layers off. `technical-communication`, in the
`writing` plugin of WritingSkills, is the instance: its off file is the switch.
_Avoid_: "hook-carrying skill", which names a skill whose frontmatter declares
hooks that last only while the skill is active.

**Harness entry**:
The thin file, one for each harness, that maps that harness's events onto an
[[Always-on skill]]'s shared hook script. It is a plugin `hooks/hooks.json` for
Claude Code, a hooks plugin for Codex and an extension file for Pi. It never changes
shape, because Codex trusts a hash of each entry. Changes of behaviour go into
the script. `technical-communication` has three: `hooks/hooks.json` of the Claude
Code plugin `technical-communication-hooks`, `harnesses/codex/hooks.json` and
`harnesses/pi/technical-communication.ts`. All three are in the skill directory in
WritingSkills. Gemini CLI has none, so it gets the skill only.
_Avoid_: "adapter", which names the code for one harness's payload inside the
shared script.

### Authoring

**House delta**:
The `authoring-conventions` [[Skill]] of PersonalSkills records only where this corpus decides
*differently* from `superpowers:writing-skills`, plus the few conventions it adopts
by pointer. It never restates upstream craft — the upstream skill is a dependency,
not a thing to copy.

**Progressive disclosure**:
Keeping a [[Skill]] cheap to load: body under ~500 lines, a `references/` file over
~300 lines gets a table of contents, references stay one level deep, and
cross-references name another skill rather than linking a path. **Never `@path`** —
it force-loads the target before it is needed.

**Source citation** / **`UNVERIFIED`**:
The discipline for an embedded external fact (an API, a flag, a version-specific
behaviour): prefer the authority hierarchy (official docs > official blog >
standards > third-party), link the deep anchor, and where no source is found write
the literal marker `UNVERIFIED` rather than let the prose imply confidence.

### Distribution

**Commit-SHA version** (no `version` in `plugin.json`):
The version Claude Code derives for a [[Plugin]] when neither its manifest nor its
[[Marketplace]] entry declares one: the commit SHA of the plugin's *source*. Native
distribution through the `linkuistics` marketplace used it as the cache key of each
update. That route has ended. The manifests still declare no `version`, because
a Homebrew formula carries the version, and a cut must leave the `grove-core` bytes
of a release equal to those of its candidate
([Versioning](README.md#versioning)).
_Avoid_: adding a `version` to silence `claude plugin validate --strict`.

**Manual installer** (retired):
`plugins/install.sh`, which linked eligible skill directories into the
personal skill folders of Codex, Gemini CLI and Pi, and Pi extensions into
`~/.pi/agent/extensions/`. Its `--pack <dir>` option added an external
[[Pack]]. `manual-installer-removal-k236` removed it, with its link
reconciliation, its workspace guard and its tests. Homebrew installs the skill
sources, and Ravel delivers them.
_Avoid_: naming the installer as a route. Links that it made earlier stay until
their owner removes them.

**Harness eligibility** (`harnesses:`):
The frontmatter key by which a [[Skill]] declares which harnesses can follow it.
No installer reads it now, and Ravel reads no frontmatter, so it stays as
metadata. It is a YAML flow list, either the single claim `[any]` or an explicit
allowlist of harness ids (`claude-code`, `codex`, `gemini`, `pi`). It answers one
question: *can a session on this harness follow these instructions?* `guardrail`,
now in PersonalSkills, declares `[claude-code]` because its whole mechanism is a Claude Code
[[Hook-carrying skill]] frontmatter block, and it is now the only one that does:
the `grove` plugin's twenty skills declared it while the binary owned
`~/.claude/skills/grove` and two siblings, and flipped to `[any]` at
`delete-provisioning-k19` when it stopped writing them. Frontmatter is a safe carrier because a conforming loader parses the
block into a map and reads only the keys it knows — verified by reading pi's
`core/skills.js`, and already relied on by `paths:` and `hooks:` reaching codex
today. Gemini CLI is the one target not checked directly (it is not installed
here, so nothing is symlinked there either); the standard's own extension keys
are the precedent it would be violating.
_Avoid_: reading `any` as an enumeration of today's harnesses — it is a claim
about the *skill*, that nothing in it depends on a particular harness's
affordances, so a harness added later inherits it correctly.

**Personal-setup assumption** (`assumes-personal-setup: true`):
The frontmatter key by which a [[Skill]] declares that its content names the
author's own models, subscriptions, or machine configuration — so it is correct
here and misleading for anyone else. Orthogonal to [[Harness eligibility]]. No
installer reads it now, so it stays as metadata for the reader. No skill here carries it. In PersonalSkills,
`machine-environment` carries it. In EngineeringSkills, `doubt-driven-development` carries it for
`references/harness-spawns.md`.
_Avoid_: overloading it onto a skill that merely needs a tool installed — a missing
`codebase-memory-mcp` binary is a dependency, not a private
assumption.

## Shared decomposition vocabulary

These are operational method terms shared by cooperating skills. They are
**new synthesis**, with evidence and limits in
[Decomposition design](../docs/specs/decomposition-process.md) and its
[existing-system path](../docs/specs/decomposition-existing-system.md) and
[view contract](../docs/specs/decomposition-views.md). The
`decomposition-design` skill states the rules that use them. They do not replace an application's domain vocabulary.

**Decomposition campaign**:
A bounded succession of redesign iterations with a declaration written before
any alternative exists. Its rows include goal and scope, required behaviour,
design freedom, scenarios, investment and the exit and bound; the skill's
`references/records.md` lists them all. In Grove, a campaign that declares repetition runs as a pass
series, one iteration per pass. The skill's `references/campaign.md` owns it.
_Avoid_: calling a single local interface choice a campaign; that belongs to
`codebase-design`.

**Proposer / judge / contract owner / decision owner**:
Roles, not a team size. The proposer supplies alternatives; the judge
challenges their evidence, and the proposer cannot supply the only evidence
for promotion. The contract owner decides required behaviour and alone accepts
a changed requirement. The decision owner chooses between supported options
and accepts trade-offs. None of these roles authorises deployment or
replacement.

**Behaviour verdict / design-improvement verdict**:
The two separate judgements taken at an iteration boundary, each supported,
failed or undetermined on a stated scope. Behaviour asks whether the
composition meets the declared behaviour without an unapproved difference.
Improvement asks whether a declared change or check became easier against the
named baseline, with no recurring row worse, no obligation displaced
unaccounted and investment within every ceiling. An accepted trade-off is
neither.
_Avoid_: one combined "better" verdict; "supported" read as "proved".

**Carried gap**:
Any required gap, accepted or not, that the campaign artifact keeps by stable
identity with its consequence, owner and reopen condition. The next iteration
budgets it before discretionary work. What discharges one is stated under
[[Accepted comparative gap]].

**Unmapped / no candidate**:
Valid catalogue returns. An entanglement instance that fits no
[[Entanglement kind]] is **unmapped** and is retained as a design or research
question; unmapped is not a kind. A kind with no admitted entry returns **no
candidate**. Both, like no change, are recorded results; none certifies
campaign success.
_Avoid_: inventing an entry, or a thirteenth kind, to avoid either return.

**Catalogue card / stream position**:
A card is a one-result routing read in the catalogue, addressed by a cursor
bound to the catalogue's input digest, so any entry edit renames every card.
A live campaign record keeps each cursor with its digest. Prose meant to
outlast entry edits, such as a worked example, cites a card by its stream
position and that digest instead.

**Entanglement**:
A dependency that makes changing or checking one concern require knowledge of,
or coordination with, another. Identify the shared decision, state, assumption
or protocol, the affected parties, and a trace or scenario demonstrating the
dependence: “changing or checking X requires Y because of Z.” This makes
`codebase-design`'s concern-level meaning observable. The dependence may be
intentional or forced by a requirement; identifying it does not condemn it.
_Avoid_: counting every graph edge as a defect; treating a missing decision as
an observed dependency.

**Entanglement kind**:
A catalogue class used to retrieve moves for an [[Entanglement]] instance. An
**entanglement statement** identifies the instance a campaign aims to change.
An unclassified instance remains a valid design concern.

**Catalogue entry / admission**:
A named transformation with conditional applicability, resulting contracts,
obligation accounting and scoped evidence. Its stable identity is independent
of title and retrieval category. Admission means an authorised maintainer has
found it editorially usable; it does not establish effectiveness.
The [catalogue contract](../docs/specs/decomposition-catalogue.md) owns the fields,
retrieval vocabulary and lifecycle rules.

**Trial exposure**:
Whether the catalogue entry's current substantive revision has a recorded actual
application: untested or exercised. Exercise includes failure. Neither value
states efficacy; origin, claim evidence and catalogue lifecycle are separate axes.

**Routing answer**:
An entry's accepted answers to a guide-owned entanglement question: yes, no or
either. Applicability under that tag implies an accepted answer; the converse
does not hold. A campaign's unknown answer retains both routes. The entry owns
its per-tag predicate, rationale and evidence; generated navigation projects them.

**Regroup alternative**:
A candidate combining units in the comparison baseline under a shared owner.
Distinct from an inverse that undoes the result of a proposed split. Recombining
units that do not yet exist is not an alternative to the baseline.

**Delivery facet**:
How a candidate mechanism is reached, including modification or replacement.
The candidate also identifies its unit, movement mechanism, cutover batch and
forced order where relevant. Different delivery alone does not establish a
materially different decomposition; every nominated variant consumes lifetime
comparison capacity and needs its own transition evidence.

**Comparison record / lifetime registration allowance**:
The process decision owner's single iteration record of the baseline, challenger
identities, fit evidence, scope, routing cursors, owed comparisons and remaining
allowances. R counts routing reads, F full-contract reads, and N bounds all
challenger variants ever registered in that iteration, including pending options
requalified from a previous iteration and independent
proposals and delivery variants. Only the current local baseline is exempt from
challenger N; a former reference or baseline proposed again follows challenger
registration rules despite reusable evidence. Deferral and rejection do not refund N.
Unfilled reservations hold capacity for required comparisons but supply no
evidence. Required allocations cover R/F/N, general work and judgement attempts
before family qualification; carried work precedes discretionary generation.
The catalogue contract owns the procedure; the process owns the state
and consumes comparison completeness at choice, later boundaries and exit.
Lookups update it sequentially. Plan R/F/N before generation; a material route
revision consumes new N even after selection.
Planned evidentiary generation registers before developing supported recurring
rows or a full local contract. Unexpected supported draft evidence may create
unregistered obligations beyond N, but no extra qualified columns or work authority.

**Required-comparison completeness**:
A result over the finite comparison record, separate from a candidate's behaviour
and baseline-relative improvement verdicts. Complete on declared scope means all
owed routes are assessed or evidence-discharged and no material scope challenge
remains; incomplete names the gaps. Claim-relative adequacy completion is a
separate result and does not change full-comparison incompleteness. It never
means all possible designs were searched. The owner closes grouping scope before qualification; contrast prose
alone is a comparative lead, not recursively owed work.
Known required-behaviour conflicts defeat a regroup nomination; rejecting that
nominee does not complete its grouping place. Unknown feasibility remains a gap
to investigate, not evidence of infeasibility.

**Declared goal fact / campaign exit**:
The goal fact reports supported, failed or undetermined evidence for the declared
outcome. The campaign exit separately reports met, unmet or undetermined under
the process's full stopping contract. A supported goal fact can accompany an unmet
exit when required comparison is incomplete.

**Accepted comparative gap**:
An explicitly accepted missing part of a required comparison, tied to its original
concern, shared obligation/scenario, frame, units, selected variant and consequence.
The proposal that exposed it is its trigger, not its discharge premise.
It permits a behaviour-supported,
comparison-limited selection, changes no candidate verdict and survives later
baselines. Unaccepted required gaps also remain in the campaign record when no
change is chosen. Later boundaries and the campaign exit consume them; evidence-backed
assessment or original-frame irrelevance discharges ordinary gaps. The process's
narrow paid receipt-only disposition can discharge unassessed debt with no
remaining choice, origin or protected consequence; it retains history and rechecks
on re-entry. It cannot discharge finite work or assessed material rivals. Retirement under a revised
frame retains the old incomplete outcome; it is not retrospective fulfilment.
A small gain, leaving the triggering proposal unchosen, or a cap does not discharge it.
Before acceptance, record whether completion is fundable, not fundable or
undetermined within remaining bounds; keep that evidence when acceptance is
pending or declined, separating unallocated headroom from reserved work. An unfundable campaign needs prospective owner
revision to continue. Finite search accepts an incentive not to expose a split;
the omission challenge is qualitative, not an equal-search guarantee.

**Adequacy discharge / accepted bounded comparison uncertainty**:
A paid disposition for one adequacy claim of fully assessed dominance,
origin-protection or recovery gaps whose independently supported joint
consequences preserve all non-waivable support and entail only no disadvantage
or explicitly accepted opportunity loss, without requiring prior protection.
Full comparison stays incomplete while adequacy comparison can be complete with
accepted bounded comparison uncertainty; neither possible witness absence nor
acceptance supplies evidence, clears debt/blockers or grants authority (the
[process](../docs/specs/decomposition-process.md#adequacy-uncertainty) owns stale
bounds, funding and resumption; the [origin lifecycle](../docs/specs/decomposition-origin-evidence.md)
owns later evidence and acceptance classification).
Bounded denotes supported complete consequences, not necessarily finite numeric
endpoints; any supported unlimited loss needs explicit acceptance without
waiving independent support or finite investment limits. Origin substitution
requires item-level support and checked historical mapping under that lifecycle;
current non-origin evidence needs current support without historical mapping.

**Origin evidence item / origin refinement**:
A supported proposition about a named selection decision's subject or eligible
rival, with subject/revision, row/scenario and frame/horizon, source/revision,
collection time, actual receipt time/boundary, described time/conditions,
evidence kind/method, uncertainty, dependencies, invalidators and checked
historical mapping. Several items can support a cell independently. Refinement
narrows supported information about the same origin without asserting the earlier
wider set false. The process owns joint support for origin and current claims:
scoped support, explicitly labelled judgement or named gaps, with kind and scope
retained in every derived verdict. A conditional derivation establishes no
empirical premise, and reviewer agreement supplies no statistical guarantee.

A historical defeater defeats an archived premise's justification, without
necessarily refuting it; a forward-use limit preserves historical support and
may open a separate current-use gap.
Reclassification updates what is supported now while preserving the historical
publication; correction additionally repairs an exposed error. Changed current
subjects and authorised frame retirement are different acts. The origin lifecycle
owns admission and symmetric witness/recovery recomputation.

**Origin acquisition record**:
The provenance of every sought acquisition for an origin claim, including its
protocol, collection and receipt boundaries, outputs, rejection/abandonment,
costs and links to earlier attempts. Cancellation or abandonment refunds no spent
work or registered R/F/N capacity. Missing acquisition/selection history stays
visible and blocks claims whose standard requires it; a permitted judged claim
retains that limitation without claiming statistical coverage.

Proposition choice in optional search,
required refinement and defeater audits can be directional even when admission
is symmetric; priority does not balance that search or discharge the debt.

**Acceptance coverage**:
The paid judgement of whether later admitted consequences remain within a prior
explicit acceptance for the same selected revision, claim and frame, with valid
acceptance limits and independent support. Covered losses/witnesses need no new
assent solely because uncertainty resolved. Not-covered, non-waivable-support
failure and unclassified states permit no such reliance. Coverage supplies no
evidence, new-selection assent, free judgement or continued-work authority.
Added no-loss outcomes alone establish neither coverage nor non-coverage.
Unestablished coverage stays unclassified; a recorded invalidator triggers the
same paid checks even without a receipt. Further containment policy is a trial
hypothesis under the frozen core.

**Retained selection / incumbent**:
The retained selection is the last authorised design choice, including accepted
trade-offs and comparison-limited choices, or the explicitly unvalidated starting
reference. It supplies the next local baseline and fallback after rejection;
its current support and authority are recorded separately. It is an incumbent
only with current supported verdicts, complete campaign comparison and no
selection disadvantage. An explicit preference among fully evidenced incomparable
rivals can coexist with incumbent status if no protected advantage remains
unrecovered; a failed baseline-improvement verdict cannot. The candidate
generated-evidence revision includes supported drafts; the candidate receipt
repair preserves defective actual choices separately from authorised retention.
Their authority and dependent validation are withdrawn; physical state is not
restored. The origin lifecycle supplies refinement under the frozen core.
A dominated live state with no new selection or missing acceptance supplies no
continuation; further policy is a trial hypothesis, not an authoring prerequisite.
A prior incumbent supplies evidence, not automatic rollback.
The operational base names a kept live state and need not match the design choice.
The retained-selection record can outlive its active receipt-subject role;
proposing it anew needs the episode contract, not automatic reactivation.

**Candidate preference / selection disadvantage**:
Strict dominance means an eligible rival is evidenced no worse on every fixed
recurring-burden row and better on at least one. Behaviour and dimensional
investment limits at the named decision point establish eligibility; smaller
one-off costs do not establish dominance. Equality, fully evidenced
incomparability and missing evidence remain distinct. Owner preference resolves
evidenced trade-offs without changing the rows or baseline-relative verdicts.
A selection disadvantage is supported dominance of the retained selection or
a known unmet protected-row obligation from an earlier dominance witness, whether
assessed now or historically on comparable evidence. Opportunity-loss acceptance
does not clear it; it blocks incumbency and a supported-improvement exit, while
an adequacy exit may still be met. The process owns clearance and the required
comparison of successors with material carried rival evidence; current switch
expense alone cannot erase a historical opportunity.
Contradictory pair evidence, including dominance cycles, requires correction
before it supports selection or clearance; independently supported disadvantages
remain recorded alongside unresolved comparisons.

**Protected rows / rival recovery**:
The recurring rows on which an eligible rival was strictly better at a witnessed
selection, retaining its whole evidenced values/contracts, uncertainty and
dependencies. The policy protects the union across witnesses and decisions;
that combination need not be attainable, even by choosing an original rival.
A successor must recover every protected row and face every full pair comparison.
Recovery holds throughout jointly admitted uncertainty or by justified scoped
equivalence; equal independent ranges are insufficient. Intrinsically unordered
complete evidence is known non-recovery; an uncertain ordered relation is a gap.
Current clearance preserves history and the comparator for later choices.
An initially incomparable pair creates no protected rows. Genuinely deferred
leads remain optional. Their assessment adds funded comparisons while the rival
stays material, creating an accepted incentive never to assess them; known
omissions carry reasons even at closure. Owed historical work cannot use that
exception. The process owns this candidate policy. Its selection-decision event
classifies no-selection boundaries and admits qualifying received partial row
evidence, including drafts regardless of registration. This remains candidate:
the [receipt-admission contract](../docs/specs/decomposition-process.md#receipt-policy-open)
requires substantive consequences, records qualification order and bounds paid
capture, including unclosed outcomes. The iteration lifecycle incorporates its
review; the conservative closing and paid closing-discharge revision incorporates k106/k111.
The frozen core governs origin/current evidence and conservative limits. It
permits authoring with scoped support, labelled judgement and named gaps;
unresolved acceptance or continuation supplies no permission. Further statistical
and continuation policy is a trial hypothesis, not an authoring prerequisite.

**Selection decision / dominance witness**:
An actual completed choice or explicit retention at a boundary, with a stable
campaign-local identity, selected subject, frame, comparison obligations and
authority/evidence record. A defective actual choice preserves its event and
supported origin witnesses while correction withdraws authority and dependent
validation; a false assertion of a choice creates no event. It includes a
no-change retention, but not assessment
against an initial reference, a judgement attempt, session pause or unchanged live
state alone. A due verdict can close with no selection: rejection, exploration,
observation, refusal and declined acceptance alone select no subject. A separate
authorised fallback retention is its own event; earlier witnesses persist.
Eligible dominance establishes a witness only for that selected
subject by a rival belonging to that decision's comparison obligation. Owed
historical work and corrections can establish it later at the same origin;
genuinely optional later assessment opens no retrospective audit of earlier
choices. Assessment still adds a material comparator and funded future work.
Adding an actual retention decision can add witnesses; administrative splitting
or merging preserves every existing one. The process's
[event contract](../docs/specs/decomposition-process.md#witness-event) owns the
details, including origin eligibility for carried rivals and unchanged funding
rules. Boundary-placement and optional-assessment sensitivity are accepted costs,
not evidence that either schedule is preferable. Continuation with a dominated
state live but no new selection remains unresolved, including when acceptance
was never sought. Its apparent avoidance of both the provisional pause and
accepted-retention protection is not established permission.

**Decision subject / receipt attachment**:
An active nomination, proposed retention or current authorised retained selection
against which received evidence can have a named consequence. Nomination attaches
before qualification; a reference alone does not. Registration solely to assess
receipt debt and carrying a material comparator do not nominate either for choice.
Promotion needs a paid campaign-receipt recheck. Blocking, cost or dominance alone
detaches nothing; withdrawal/rejection removes the named role. Superseded/defective
selections retain actual origins/protection, not automatic current subject roles.
Live-state counterevidence remains a challenge. The process owns this candidate
lifecycle. Carried finite/regroup/challenge work schedules assessment only; an
independently pending role remains active. Missing purpose provides no choice
authority, preserves known roles/origins and needs paid reconciliation.

**Attachment episode / qualification completion**:
The interval from first active choice role to removal of the last. Roles survive
iteration boundaries; qualification does not. Completion binds an episode,
iteration and baseline/frame after paid receipt recheck, source/fit checks,
resolved relevant gates and whole choice-family funding. Re-entry or a new
iteration/frame needs new completion. Pending challengers need new iteration N;
unchanged retained baselines need no challenger N, but still pay checks. Reuse
supported facts without invented F reads; refund no spend. Old completions remain
history. Neither attachment nor completion selects anything, and preserving a
retained role supplies no fresh authority or current incumbent claim.

**Assessment family / assessment completion**:
The paid dependency closure of a named originating or current assessment claim,
including source/fit evidence, relevant uncertainty/corrections and affected
recording/refresh or closing. The judge records why excluded debt cannot affect
that conclusion. Shared concern alone does not make an independent debt a gate;
unknown dependence does. Its ordered completion can establish an origin witness
or material comparator while other debt remains, without choice qualification,
campaign completeness or exit authority. Current choice still needs the whole
required family. Independent required assessment can finish with its existing
allocation; discretionary work cannot jump unresolved debt. The owner chooses
competing required allocations prospectively, with unfunded protection visible;
original obligation order is provenance, not a fairness guarantee. Missing purpose must
be repaired before completion. The process owns this candidate contract.

**Receipt-only discharge**:
A paid, conditional no-remaining-consequence disposition for an unassessed receipt
obligation after detachment or supported evidence removes its consequence while
the subject remains active. It establishes no independent
finite/carried-material/challenge basis, no owed actual origin or protected claim,
and no route-3 consequence for any active subject. Unknown scope/history relevant
to that obligation defeats it; a supported unrelated remainder does not. Preserve original debt and order; re-entry/new evidence rechecks applicability.
It is neither full assessment nor material-rival retirement. Withdrawal alone
leaves debt owed, and the check retains required-work priority.
The process permits a separately priced check against a fixed proposed closing
disposition. That substantive judgement publishes role changes and discharge
together; until then both are conditional. An abandoned selection's projected
role set cannot supply a fallback discharge. It cannot qualify an unfinished
choice or erase an actual origin. A conservative recording arm discharges nothing.
The proposal is fixed before the attempt: failure spends it while preserving
roles, whereas rejection before judgement preserves the attempt if the check
fails. This ordering incentive is an accepted cost, not removed by joint publication.

**Conservative no-selection close**:
A predeclared, paid recording arm that can finish the same closing attempt after
admitted changes, admission gaps or unknown coverage invalidate substantive
judgement. It preserves known facts/debt and history, suspends affected current
claims, and labels completion fundability undetermined when no checked estimate
survives, separately from unknown extent and aggregate-exit status. It supplies
no new selection/witness, qualification, discharge, complete exit or continuation
authority. Its complete bounded record includes open-role dispositions; marker
overflow, changed cost/authority or missing capacity can still leave it unclosed.
It is distinct from a substantive no-selection judgement with a paid discharge.
Failed checks or owner cancellation of a fixed proposal can also enter it;
conditional role removals do not survive. Independently bounded triage and marker
allocations can make diligent processing overflow the record and lose closure.

**Received comparison evidence**:
Evidence actually supplied to, read by or produced by campaign participants here,
including supported unregistered drafts and later-discovered omissions. Under the
candidate [receipt contract](../docs/specs/decomposition-process.md#receipt-policy-open),
route 3 needs a supported recurring row and possible eligible dominance of an
attached decision subject or an effect on an existing protected claim.
Nominations attach before qualification; proposed reference retention attaches
at declaration. Blocking cannot erase subjects; withdrawal ends a role but
preserves debt until paid disposition. Carried receipt/finite/challenge assessment does not
force new nomination in later iterations; separately pending roles persist. Promotion still can admit new
rivals. Re-entry rechecks known receipts and requires new qualification completion.
Attachment/discharge rechecks are paid planning/registration work; unknown
campaign scope can gate later attachments across concerns. Optional preference crossing alone is
insufficient; finite scope, carried membership and challenges remain independent.
Receipt, subject-attachment and discovery order are distinct from qualification
and closing order. Admission/coverage gaps gate unfinished qualification; they
are not invented rival registrations or reservations. New admitted evidence and
admission gaps invalidate substantive current closing judgement; assessment
attempts use their named dependencies. Paid optional/duplicate annotations can
preserve unchanged substantive inputs. Known debt/gaps and unknown coverage
may use the same prepriced conservative no-selection arm, with affected claims
suspended. Its full extent and cost must fit; new positive judgement needs
another funded attempt. Closing policy remains candidate after k106/k111 integration.
Planned evidentiary generation registers first; receipt grants no extra capacity.
No stored-evidence audit, private screen or draft exemption follows.

**Bounded receipt capture / unclosed boundary**:
Metered preservation/triage of received evidence within a declared extent and D
allocation, separate from protected closing/reporting and safe-response capacity.
A bounded batch envelope identifies source, order, processed extent and unknown
remainder without claiming member-by-member admission. Even that record costs
work. If capture or current closing cannot fit, the boundary remains unclosed,
with partly or wholly unrecorded extent; the last attested verdict is historical
at its cutoff; a known defective authority claim is only a historical assertion,
not an authorised selection. Unknown receipt order is an authority gap, not by
itself proof of a defective choice. No notification, completed exit, current comparison completeness
or overrun authority is guaranteed. The process owns priority and correction;
its iteration lifecycle and closing revision incorporate their reviews.
Timing, flood, shallow-search, concealment and unrecorded-extent costs remain
explicit. No receipt class alone excludes the conservative arm, but a marker is
not required to cover all possible funded triage output. Diligent processing can
therefore lose closure: that sizing incentive remains an accepted cost. It
guarantees neither honesty nor recovery. Reopening after an unclosed boundary,
including with campaign headroom, remains a separate authority question.

**Material-rival set / common row evidence**:
The process's single enumerated set for reservation and judgement: assessed
rivals with origin eligibility and relevant original obligations/scenarios,
including previously incomparable rivals and members whose eligibility/mapping
became unresolved. Retirement requires corrected ineligibility, original-scope
irrelevance or authorised frame change; funding limits and current recovery
retire nothing. Row evidence binds provenance, kind, scope, uncertainty and
validity to one declared standard applied to both sides. Prediction and observation
may be comparable; labels alone do not decide. Staleness suspends dependent current
support into a gap while preserving history and independent supported losses.

**Frozen judgement core / joint evidence**:
The process's [common evidence rule](../docs/specs/decomposition-process.md#joint-evidence)
checks scope and permitted evidence kind at each consuming claim. Scoped support
establishes its checked contract/model/finite observation only. Judged evidence
names the assessor, rationale, assumptions, disagreement and dependence; derived
verdicts retain that label and cannot satisfy a stronger proof/observation
requirement. Missing premises, mappings or material unresolved disagreement are
named gaps. Gaps never establish witness absence or clearance. Admission and
positive defeat use the same standard; a named invalidator, contradiction or
missing premise triggers paid checks with required-work priority. Preserve
publications, actual decisions and independently supported witnesses. Campaign
statistical accounting is an untested trial hypothesis, not a mandatory protocol
or a guarantee supplied by the method.

**Campaign reference / investment ceiling**:
The retained initial comparison design, or fixed migration baseline, against which
a terminal improvement claim is judged. Local iteration baselines may advance.
One-off D/P/E/X/RC investment has separate hard authorisation ceilings declared
before generation; compare cumulative spent plus remaining comparison, judgement
and route/safe-retention work within each dimension. D includes design and
comparison preparation; RC includes judgement. Each verdict binds its closing
spend snapshot; later comparison spending needs a refreshed investment
judgement/attempt. Bounded reporting/safe-retention reconciliation follows the
process's closing-accounting rule.
Unknown or straddling investment withholds work authority; acceptance cannot
waive limits, and an owner revision preserves history.
Authority for a reserved safe response or closing record after an overrun in its
own funding dimension remains an open design question; reservation alone does
not settle it.
Recurring burden, U and kept machinery remain baseline-relative rows. Affordable
nonzero transition is compatible with supported improvement; no weighted total
or future cleanup erases costs.

**Fit scope**:
An entry revision's applicability under one entanglement tag, campaign frame
and case evidence. A cached full entry can serve several tags; fit or rejection
under one tag does not establish the result under another.

**Substantive revision**:
An entry's maintainer-assigned positive integer identifying its material claims,
paired with its stable entry identity. Material changes increment it, reset trial
exposure and require admission again. A VCS revision or exported content digest
separately identifies the exact text; editorial-only changes can retain exposure
only with a recorded locator mapping and reason.
Material routing-predicate and necessary-answer changes follow the same rule.
A semantic guide-question change advances its question revision and every
dependent entry's substantive revision, resetting exposure and admission even
when an answer's wording stays the same. Route records and campaign answers
bind the question key and revision; editorial question corrections retain them
only with a reviewed unchanged-meaning rationale and source-locator mapping.

**Obligation**:
A condition a named party must establish for the composition to deliver
required behaviour. Record its statement, kind (for example assumption,
guarantee, invariant, interference, frame, protocol, progress or resource),
owner/discharger, requirement class, evidence/check and disposition across a
change. Caller duties and environment assumptions are obligations too.
_Avoid_: deleting the statement as a way to discharge it; calling a moved
obligation removed.

**Joint extent**:
The obligations that must be considered together across a stated candidate
boundary for a stated scenario or property: cross-owner assumptions and
invariants, disturbing operations, coordination and relevant interleavings.
Name their dischargers and evidence. Design-time counts are proxies, not a
proof-cost measure or an established predictor of verification savings.

**Coupled cluster**:
For a stated change, scenario or property, the set of parts that currently
must be reasoned about together because the stated contracts do not discharge
their joint obligations separately. Identify the parts and linking obligations;
report the largest observed cluster within the inspected scope. A cluster is an
observation, not a claim that no better decomposition exists.
_Avoid_: defining it as an optimal partition; equating it with a call-graph
strongly connected component without examining the contracts.

**Iteration boundary**:
The declared extent of candidate moves and the coherent point at which both
behaviour and improvement verdicts are taken. Fix it before that iteration's
moves, within the campaign's predeclared limits. An edit is not necessarily an
iteration; extending work until its results recover changes the boundary.

**Materially different alternative**:
A candidate that changes an owner, representation, algorithm or protocol so
that what a party must know or establish changes for the selected concern or a
declared comparison scenario. Record the changed obligation and its actual
discharge; owner relabelling and pure forwarding do not suffice. Merge,
replacement and leave-as-is are possible alternatives; different names or move
labels alone are not.
Before registration a sketched difference is only an unsupported nomination;
registered assessment must establish materiality. Failure consumes N without
satisfying the challenger requirement. Already supported obligation statements
are evidence under the common standard, not exempt preliminary screening.

**Independent change scenario**:
A concrete change to behaviour, policy, representation or environment used to
compare candidate change/check footprints, whose relevant content is supplied
by a non-designer before seeing the candidates. Record its source, author and
limits. Designer-authored scenarios may still help, but are not independent;
later independent challenges are labelled later challenges. Scenarios compare
designs, not reliably predict the future change stream.

**Change footprint**:
The knowledge, components and interfaces that must be inspected, changed or
checked for a stated change scenario. Distinguish predicted and observed
footprints; preserve the scenario and report component count and overall size
alongside structural comparisons. Not an operation's read/write **frame**, and
not the **context load** supplied to an agent.

**Preservation frame**:
The observation surface, authorised reference, equivalence relation and approved
exceptions for a scoped preservation claim, with its uncovered region. It
distinguishes approved design freedom from changed promises.

**Kept state / stopping state**:
A migration composition accepted to remain supported and operable if the
campaign ends there, including owned upkeep and any temporary machinery. Every
live-exposed composition needs its stopping-state record; exposure alone is not
acceptance or behaviour support.

**Operational base**:
The latest actually kept live state from which a migration step starts, with
current behaviour support and authority recorded separately. Losing support
does not restore a historical state. Recovery starts from this base plus actual
in-flight exposure; the base's existence authorises neither forward work nor
automatic rollback to the design incumbent.

**Migration comparison baseline**:
The fixed pre-migration incumbent, or explicitly unvalidated reference, against
which recurring route improvement is judged, with cumulative investment checked
against the campaign’s dimensional ceilings. Authorised frame revisions require
rejudgement; removal of the campaign's own scaffolding is not by itself a gain.

**Replacement unit**:
The bounded part whose implementation is replaced behind a stated contract.
Its oracle reach, state, consumers and coupling constrain feasibility. Unit and
cutover batch are separate choices, recorded with mechanism and forced order
in the compared candidate's identity.

**Migration owner**:
The responsibility assigned by the campaign decision owner to coordinate the
transition record. It grants none of the judge's, contract owner's or
operational cutover authority's powers by itself.

**Retirement owner**:
The named party responsible for discharging a temporary or old component's
removal conditions and accounting for retained upkeep. Removal authority and
consumer evidence follow `simplify-project`'s support-policy rule.

**Boundary table**:
An obligation-keyed projection and discovery surface for the process's single
obligation accounting. Each obligation can have zero or more typed relations;
internal and global invariants retain owners and checks without invented edges.

**Reverse coverage**:
Checking known scoped obligations and the required-behaviour coverage map for
missing represented owners or discharges. It cannot discover an assumption absent
from every record; relation sweeps and scenario replay seek those omissions.

**Derived view / declared view**:
A derived view extracts facts from named source revisions by an explicit rule.
A declared view states an owned proposal or decision. Rendering a declaration
does not make its architectural claims derived from implementation.

**View record**:
The question, scope, authority, freshness, obligation links and check results
needed before relying on a view's claims as evidence. An exploratory sketch
carries only its question and proposal status until that threshold is crossed.

**Conformance oracle**:
The judged declaration and scoped checking rules against which implementation
observations are compared. A later declaration is a candidate revision, not
retrospective evidence that the implementation conformed to the judged one.
Verdict-relevant comparison configuration needs protection too.

## Flagged ambiguities

**"skill"** used to mean two different things in this repo, and now means one.
In this context it is a member of the corpus under `plugins/*/skills/`, shipped
by Homebrew and delivered by Ravel. Grove's methodology used to *also* be
provisioned as a skill (`~/.claude/skills/grove/`, written by the `grove` binary
from an embedded `content/`) while being no part of this corpus;
`delete-provisioning-k19` deleted that path and moved the methodology into
`plugins/grove/`, so grove's skills are members like any other. The second
merge stage then moved them to the Ravel repository's `skills/looper/`. The distinction
worth keeping is the one `CONTEXT-MAP.md` draws: a `grove` skill's *contents* are
the grove context's, and its packaging is this one's.

## Example dialogue

> **Dev:** Homebrew installed the packs, so do I list them in Ravel's settings?
> **Expert:** No — Ravel 2.0 reads its *default skill directory* when the settings
> name no `sources`, and Homebrew links each keg's sources into it. `brew upgrade`
> moves them. A `sources` array would *replace* that default, not add to it.
> **Dev:** Then why didn't `guardrail` fire before that `rm -rf`?
> **Expert:** It's *user-invoked*. `disable-model-invocation: true` keeps its
> description out of context entirely, so nothing but you typing `/guardrail`
> can reach it — no *context load*, at the price of *cognitive load*: you have to
> remember it exists.
> **Dev:** And `coding-style-rust` is model-invoked *and* carries `paths:`?
> **Expert:** On Claude Code, yes — belt and braces. But `paths:` is a plugin
> auto-activation extension the Agent Skills spec doesn't define, so on codex,
> where Ravel delivers it from a directory, the description is the only trigger.
> That's why the *description shape* rule keeps the capability clause.
> **Dev:** So could Ravel hand `guardrail` to codex, where it does nothing?
> **Expert:** No — `guardrail` lies in no Ravel source. The `personal` formula
> installs it as a native plugin, and only Claude Code registers it. Its
> *harness eligibility* `[claude-code]` stays as metadata, because no installer
> reads the key now.
