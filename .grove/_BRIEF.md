# Ravel.gh-issue-6 — brief

## Goal

Make Ravel a universal entry point for sessions across model services.
A caller asks for a session kind, and the owner's Lua configuration selects
the harness, the model, the effort and the skills. The harness uses the
owner's subscription or chosen model service. Use one skill form and
the same behaviour on each supported harness, subject to the specific
release exceptions below. Linkuistics/Ravel#6 coordinates #4 and #5.

This grove also runs the first two stages of one Ravel product. The first
merged four skill packs, UniversalGrammar and UniversalGrammar-Visualiser into
the Ravel repository, beside the launcher. The second brings Grove into
`looper/` and DesignSkills into `skills/design/`, and `packs/` becomes
`skills/`.

Ship the three programs and every product skill together in Ravel 2.1.0.
Then finish the evaluation of the experimental decomposition method here
so the owner can retire both local Grove directories.

## Done when

The running logs of `plan-k1`, `review-method-k29`,
`antigravity-switch-k165`, `harness-contract-k221`, `harness-delivery-choice-k266`,
`pack-shipping-k12` and `book-owner-read-k284` record the owner's decisions.

- **Project discovery.** Under Lua, trusted directories share skills with
  their descendants. An untrusted `.ravel` anywhere on the path stops
  discovery and Ravel names it. The nearest skill wins a bare name. A
  nearer configuration can replace model selection. See the owner's direction in
  `codex-delegate-history-k260`.
- **Lua configuration.** Ravel embeds a pinned standard Lua as its primary
  configuration language, and it needs no separate Lua installation.
- **Selection.** A Lua script selects the harness route, the applied skills
  and the available skills for each kind, including an empty selection. A
  missing selected skill fails with a clear refusal.
- **Rhai.** A 2.x release reads Lua and Rhai. Rhai keeps its 2.0 behaviour
  exactly and gets no new feature. A build without the Rhai module passes the
  Lua tests.
- **Skill form.** A skill has one authoring form and one optional metadata
  form. Every skill identifier has a namespace. A conflict between
  qualified identifiers still refuses. The owner's skills live in
  `~/.config/ravel/skills`, and installed skills stay as aliases in
  `share/ravel/skills`.
- **Descriptions.** An available skill takes its description from its
  metadata, or else from its first paragraph. Inspection shows each
  description.
- **Supported harnesses.** Use OpenCode as one harness for multiple
  services. Retain direct Claude Code and Codex routes. Each owes interactive
  launches, headless model decisions, inspection and the same skills.
  Applied instructions and access to available skills and resources survive
  compaction and delegation. Each harness runs the writing rules whole,
  with handlers on all seven events. A block stops a rejected question
  before the dialog opens. A reply block keeps the turn open for one
  correction. For 2.1 the owner kept the existing routes and moved the
  [remaining direct Codex checks](https://github.com/Linkuistics/Ravel/issues/38)
  outside the release. Keep the limits visible in inspection, preview,
  the book and release notes. Keep refusing handlers an adapter cannot
  carry. Other missing capabilities stay open until they work or the
  owner changes the requirement.
- **Model choice.** Prefer subscriptions wherever possible to avoid API
  charges. Check the ChatGPT and Claude plans and Kimi K3 or later in
  OpenCode. The owner moved the [Gemini subscription trial](https://github.com/Linkuistics/Ravel/issues/36)
  and [two paid OpenRouter families](https://github.com/Linkuistics/Ravel/issues/37)
  outside this release. Keep both unproved until those trials run.
  Changing service keeps the same adapter and skill behaviour. Ravel holds
  no model credentials. Check secondary requests for unexpected billing.
  Keep a missing route visible until the owner decides how to cover it.
- **Alternatives.** After the [subscription trials](../launcher/docs/skill-discovery-design-evidence.md#subscription-results-through-17-december-2026)
  the owner chose OpenCode, kept direct Claude Code and Codex, skipped
  the Pi comparison and dropped both Antigravity CLI and Kimi Code CLI
  adapters and trials. Repeat the local timing and ordering checks and
  approved live trials when upgrading OpenCode. If its experimental
  reply callback or a subscription connection fails, compare Pi with
  a Claude extension under the same conditions before proposing a switch.
  Dropping an outstanding requirement needs the owner's agreement.
- **Remove Gemini CLI.** Remove the adapter,
  dedicated fixtures, trial machinery, project pin and machine installation.
  Explain how to migrate existing settings and scripts. Preserve shared
  Google data. This change concerns the program, so a harness can still
  use a Gemini model.
- **Other harnesses.** Every other harness receives skills through the prompt.
  Each gap has a documented explicit alternative or an actionable refusal. An
  applied skill with hooks refuses there, and the remedy is a supported
  harness route. That route can also use an API service.
- **Inspection.** Static inspection and an evaluated preview show the route,
  the selected skills, the delivery mode, the limitations and the exact prompt.
  That prompt includes the unmodified caller task. Ordinary logs show no prompt
  body by default.
- **Protected paths.** The skill directory inside `~/.config/ravel` works. No
  link or overlap exposes the configuration or a result channel.
- **First merge stage.** The launcher is in `launcher/`, and the root belongs
  to the product. RequirementsSkills, EngineeringSkills, ResearchSkills,
  WritingSkills, UniversalGrammar and UniversalGrammar-Visualiser are in the
  Ravel repository, each as one snapshot of its trunk. Their checks pass there
  through the root `check`. The stage is on `main`, and their source
  repositories are archived.
- **Second merge stage.** Grove's `main` is in `looper/`, and DesignSkills is
  in `skills/design/`, each as one snapshot. `skills/` holds every skill of
  the product, Grove's six core skills included, with each pack's tooling in
  its folder. The stage is on `main`, and Grove and DesignSkills are archived.
  The running log of `grove-move-k54` holds its terms.
- **Corpus review.** The review covers every skill under `skills/`, Grove's
  six core skills and DesignSkills included, except `decomposition-design`.
  It records their intended semantics, and the owner decides each substantive
  change of policy. It judges each skill on three axes: clear for a person,
  effective for the LLM and good for its purpose. Every cleanup gets an
  adversarial review, and a regression screen runs on four skills. The
  original material and its provenance stay available.
- **Issue 8.** The review takes on Linkuistics/Ravel#8. Its rules for
  exchanges, figures and charters move out of Grove's core skills, into a
  skill that a design leaf chooses. The skill form gains the tool event and
  the blocking that its two hook checks need.
- **Clarity reviewer.** After the review, a purpose-built kind carries the
  reviewer that judges clarity for a person.
- **Tests.** The acceptance tests run at the four agreed seams below.
  Report real trial results separately from simulations. Name failed and
  unproved cases for each route, including the exceptions below.
- **Release.** Unversioned `ravel` 2.1.0 installs `ravel`, `grove`,
  `grove-llm`, the policy examples and all seven sources from one release.
  It keeps Rhai 2.0 behaviour. Leave `ravel@2` at 2.0.0. Grove 22.15.0 is
  final. Keep its disabled formula with a reason and a route to Ravel.
  Ship tested migration and recovery instructions. Switch the links once,
  without duplicate skills. Verify Ravel before uninstalling Grove.
  Every release this work causes carries migration notes for installed users.
  Approve each publication step with the owner and agree the actual
  machine handover separately. Verify the published revision, archives,
  checksums, book, tap and installation. Link the results from #6 in
  #5 and #24. Close only issues whose acceptance criteria are met.
- **Issue 9.** Ship `design:decomposition-design` as experimental. After
  2.1.0, complete the paused human review, report under the frozen protocol
  and revise the guidance using the corpus review rules. Review the report
  and revision once each. Keep only the evidence and history the work
  requires. Verify independence from both local Grove directories and
  settle their retirement with the owner. This grove owns that work.
- **Documentation.** Ship the book that passed proof. Keep the book checks
  and update its version at release. The installed guidance, examples,
  migration and recovery steps, known limits, packaging and third-party
  notices must match the release. Keep the specs and decision records
  aligned with the delivered contract subject to the documentation
  findings in [issue 39](https://github.com/Linkuistics/Ravel/issues/39).
  A record states how the outcome relates to #4, #5 and #7.

## Decomposition

The requirements leaf `plan-k1` settled the requirements with the owner. The
planning leaf `unification-k2` cut the tree. The walk visits the entries in
this order, and each increment leaves the product working.

1. **First merge stage** (node `first-merge-stage`). The launcher moves into
   `launcher/`. Then the four packs and the two UniversalGrammar repositories
   arrive, and the stage lands on `main`. It needs nothing from the other work,
   and later leaves work on the merged packs.
2. **Harness research** (`harness-delivery`, a survey pair and its combiner).
   It answers the first research question for the prototype and the skill
   design. Two corpora pay off here, because the supported harnesses come from
   different vendors.
3. **Configuration prototype** (`configuration-experience`). The owner reacts
   to mock-ups of `config.lua`, a skill file and the inspection output. Both
   designs use that reaction.
4. **Lua routing** (node `lua-configuration`). The second research question,
   the routing design, its implementation and the parity checks. A user can
   adopt Lua for routing before any skill feature exists.
5. **Skill delivery** (node `skill-delivery`). The skill design comes first.
   Then come the skill sources and the selection with prompt delivery. One
   adapter per supported harness and the conversion of the packs follow.
6. **Grove move** (`grove-move`). The owner settled how Grove, its open work
   and DesignSkills move into Ravel.
7. **Second merge stage** (node `second-merge-stage`). Grove arrives in
   `looper/` and DesignSkills in `skills/design/`, and `packs/` becomes
   `skills/`. It comes before the review's planning, because it changes the
   corpus.
8. **Corpus review** (node `corpus-review`). The owner settled the method, and
   a planning leaf then cuts the review leaves.
9. **Harnesses** (`antigravity-switch-k165`, then `harness-parity-k218`).
   The owner chose OpenCode first in `harness-contract-k221`. The node
   covers the tools, vendor evidence, design, Gemini CLI removal,
   OpenCode adapter and pack checks. The running log of
   `opencode-trial-k229` records the owner's approvals, the results and
   the choice of three adapters. Keep the trial-only first delegate
   wait and Claude effort setting explicit in descriptions of the results.
10. **Pack shipping** (`pack-shipping-k12`). The owner chose one combined
    release, a single switch of the installed sources and completion of
    issue 9 here after release.
11. **Real trials.** `claude-code-events-k230` checks file events.
    `claude-decision-permissions-k247`, `claude-context-history-k248`,
    `claude-pending-write-k250` and `claude-turn-settlement-k249`
    cover decisions, history, compaction and the interactive terminal.
    `claude-input-timing-k251` checks steering and queuing.
    `claude-child-settlement-k252` checks late and cancelled children,
    interruption and the combined result. `codex-trial-canaries-k136`
    checks the direct Codex rollouts. The direct Codex trials below
    test the shared contract.
    `claude-settlement-verification-k253` verified the Claude
    repairs. See the limits in the
    [direct verdict](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-verdict).
    `codex-settlement-verification-k262` reproduced the gaps in
    the [Codex verdict](../launcher/docs/skill-discovery-design-evidence.md#direct-codex-verdict)
    and recorded the owner's approval to compare ACP before deciding
    how to close them. The [comparison](../launcher/docs/skill-discovery-design-evidence.md#what-the-agent-client-protocol-can-take-over)
    covers `codex-acp-trial-k263`, `opencode-acp-trial-k264` and
    `claude-acp-trial-k265`. In `harness-delivery-choice-k266` the
    owner chose to ship the skills first and retain native delivery.
    The book and release use these direct trials and the separate
    OpenCode results. Per-request billing on ChatGPT and Claude remains
    unproved. Mini 2.5.1 covers resume and in-place clear only in the
    offline tests.
12. **Package and rehearse.** `combined-package-k240` stages and checks
    the seven sources and policy examples. `product-archives-k267` builds
    and smokes all targets from one revision. `retire-grove-publication-k268`
    retires the separate cut. `combined-package-k269` prepares both tap
    entries, checks recovery without another cut, verifies a private fresh
    installation and commissions the review of the complete candidate.
    All targets must preserve the three programs, launcher assets, sources,
    links, modes, policy imports, licences and notices from that revision.
    `package-upgrade-k241` records the [tested upgrade and recovery
    steps](../launcher/docs/package-upgrade.md) for the book, launch
    configuration skill and release. Repeat the launcher's
    `release:upgrade` on the final artifacts before publication.
13. **Book and release.** Proof `book-k283` completed the editorial stages
    of `book-k13`. The owner moved the reader checks and documentation
    improvements out of the release path in `book-owner-read-k284`.
    `configure-grove-rewrite-k180` brings the installed launch configuration
    skill up to date. Repeat the common skill screen in
    `looper-release-screen-k270`. After the review and screen,
    `release-k14` prepares and checks the migration notes.
    `release-candidate-k288` checks the complete private candidate.
    `publish-ravel-k289` owns the approved release, final tagged
    rehearsal, live verification and issue dispositions.
14. **Decomposition evaluation** (`decomposition-evaluation-k242`).
    Continue the review at the saved pause, report, revise and settle
    retirement. These sessions alone share the private evidence and
    the rules for the blind review.

A node holds an increment whose leaves share a subgoal, a joint completion
condition and context that the other leaves do not need. The research pair,
the prototype and the tail leaves serve several increments, so they stay flat
at the root. The design leaves cut their own review chains. The corpus review
waits for its method and for the second merge stage before its leaves exist.

The owner kept these increments in one grove except for the documentation
work in issue 39. Any further split needs the owner's confirmation.

## Pointers

- Requirements statement: Linkuistics/Ravel#6, with #4 and #5. The running log
  of `plan-k1` holds each decision beside the owner's words.
- The running log of `antigravity-switch-k165` records the owner's change
  to the supported set, the model choices and the tests. The earlier
  `skill-delivery` work records the first implementation.
- Corpus review method: the running log of `review-method-k29`. Its clarity
  reviewer draws on `launcher/docs/documentation-lessons.md` and
  Linkuistics/Ravel#8. The reader's instructions are in
  `skills/communication/plugins/communication/skills/grove-clarity-review/reader.md`.
- The [product release decision](../docs/adr/the-programs-and-skills-ship-together.md)
  states which programs and sources ship together and why.
- The launcher changes rework these decision records:
  - `the-configuration-script-uses-lua`, which was
    `configuration-script-uses-rhai`
  - `the-configuration-script-selects-skills`, which was
    `skill-preparation-precedes-evaluation`
  - `skill-sources-are-local-directories`
  - `installed-skill-sources-are-the-default`
- It adds the decision records `a-skill-has-one-form` and
  `every-skill-identifier-has-a-namespace`.
- Before any major release, read the decision record
  `a-caller-transition-publishes-a-versioned-formula-first`.
- Specs: `launcher/docs/specs/configuration-evaluation.md`,
  `launcher/docs/specs/lua-configuration.md`,
  `launcher/docs/specs/rhai-configuration.md` and
  `launcher/docs/specs/skill-discovery.md`.
- Configuration terms in play: **Configuration script**, **Configuration worker**,
  **Original prompt** and **Prepared prompt**.
- Skill terms in play: **Skill source**, **Default skill directory**, **Skill
  identifier**, **Applied skill**, **Available skill** and **Supported
  harness**.
- Product terms in play: **Launcher** and **Looper**.
- Related issues: Linkuistics/Ravel#7 holds the language review of Grove's
  core and DesignSkills, which the corpus review now covers.
  This grove finishes [issue 9](https://github.com/Linkuistics/Ravel/issues/9)
  after release. Linkuistics/Ravel#10 holds the later unification.
  Linkuistics/Ravel#24 holds
  the whole merge, and Linkuistics/Ravel#21 separated the skill repositories.
  Both came from Grove, as grove#28 and grove#25. Linkuistics/Ravel#34 holds a
  later classification of the skill folders by an ontology of software
  development.

## Test seams

The owner agreed these four seams in `plan-k1` and agreed to their use again
in `antigravity-switch-k165`. Apply them to the routes chosen in
`harness-contract-k221`.

- **The command-line seam, as today.** Tests run the real `ravel` commands
  against a sandbox home, with fake harness programs on a private `PATH`. Fakes
  stand in for Claude Code, Codex and OpenCode. Another accepts only a
  prompt. Each fake records its arguments, environment, input and the
  files that it can read. Ordinary checks use no real account or model
  service.
- **Real harness trials.** Opt-in Taskfile tasks run a trial set on each
  supported harness, in a sandbox home, with the owner's sign-in and
  approval for usage. Compare the ChatGPT, Claude Agent and Kimi Code
  connections in OpenCode. Record the version,
  model and service. Observe actual skill use through compaction and in
  a delegate, each hook and both blocks. Separate evidence that the model
  received instructions from what it did with them.
- **The comparison of the owner's configuration.** A Taskfile task on the
  owner's machine runs the real `config.rhai` and its Lua translation through
  the command-line seam. It covers every configured kind and an unknown kind,
  and it writes its results outside the repository.
- **A build without Rhai.** A check builds Ravel without its Rhai module and
  runs the Lua tests at the command-line seam.

Three existing checks continue. They are the engine unit tests, the checks of
each merged component, and a release smoke without a separate Lua
installation.

**Installed package.** The owner agreed in `pack-shipping-k12` to extend
the release checks through real Homebrew in a private prefix. Exercise
a fresh install, Ravel alone and Ravel with Grove, including recovery
from an interrupted switch. A private home by itself still sees the
shared links. At the command line use the installed programs, disposable
homes and fake harnesses. Check all seven sources, policy imports, Rhai,
Lua, single hook delivery and survival of unrelated sources. Keep the
real harness evidence separate.

### Agent Client Protocol comparison

The owner wants to know what work the Agent Client Protocol (ACP)
can take over from Ravel. Compare each program with its existing
route against the [Lua trials](../launcher/docs/specs/skill-discovery.md#lua-harness-trials).
Keep the same writing rules, fixture inputs and program versions
where possible. Identify any change of engine, interface, model or
permissions. Use isolated local responders without accounts or keys.
Get separate approval for subscription use or private request tracing.

Exercise real ACP sessions with the existing checks. Start with the
cases that could rule out replacement. For each row record measured
results, documented limits and unproved effects separately in the
launcher's skill discovery evidence. Include versions, negotiated
capabilities, repeatable commands and a failing control for each
claim. Use shared trial code where it works. Keep trial dependencies
out of the installed product.

Distinguish what the client sees from what reaches the model and
what the client can prevent before it happens. Compare standard ACP,
adapter extensions and any remaining native hooks. Identify the
specific Ravel code each route could retire and the client, interface,
state and upgrade work it would add. Keep existing routes and release
criteria in force. The comparison authorises no migration.

### Direct Claude Code trial conditions

Together the direct Claude Code trials must prove the full writing rules,
all seven events and both blocks. Compare the earlier evidence with
`harness-contract-k221`, the cases in `harness-contract-k232` and the
[Lua trial table](../launcher/docs/specs/skill-discovery.md#lua-harness-trials).
Reuse evidence that applies. Record the program version, model and
outcomes in the launcher's skill discovery evidence. Separate sender
receipt, model behaviour, effective settings and account usage.
Report missing observations as unproved. Repair failures and repeat
the affected checks. Keep gaps live unless the owner changes the contract.

The owner's approval in `claude-code-events-k230` covers the **whole**
direct Claude Code trial on the existing Claude subscription with
Sonnet, including two decisions, compaction, delegates and private
request tracing. Use isolated homes and no API keys. Keep reports and
raw traces private outside the repository. The file trial used one of
ten launches and the only additional targeted retry. The decision
trial used two launches. The history and resume trials used two more.
The pending write control and automatic summary used two launches.
The interactive question and two settled turns used one launch.
The input timing trial used one launch. The owner approved one
extra Sonnet launch with private tracing for the repair on 17 December.
The repeat used that extra launch. The child settlement trial used the
last original launch on 17 December. On 18 December the owner
approved five more launches for claude-settlement-verification-k253
on Claude Code 2.1.322 with Sonnet, background delegates, a concurrent
ordinary session and private tracing only in disposable test homes.
The three child repeats, the concurrent control and the send now
check used all five. On 19 December the owner approved two more
under the same conditions for the opening check and compaction.
The opening check and automatic summary used both. No launch remains.
Count each launch against that shared limit and update
the remainder here. Obtain fresh approval before exceeding it.

The owner accepted offline checks for cancellation without a
wake and input admitted before the first verdict on direct
Claude Code 2.1.322. Report both live orders as unproved.
Retain the behaviour rules and repeat the live checks on upgrade
or when the program offers a way to trigger either order.
The [trial contract](../launcher/docs/specs/skill-discovery.md#lua-harness-trials)
and the running log of `claude-settlement-verification-k253`
record the scope. This decision applies only to direct Claude Code.

### Direct Codex trial conditions

For full support the direct Codex trials must demonstrate the whole writing
skill, all seven events and both blocks. Apply `harness-contract-k221`,
the cases in `harness-contract-k232` and the
[Lua trial table](../launcher/docs/specs/skill-discovery.md#lua-harness-trials).

Reuse applicable observations. Compare launch and preview. Match each
request to its agent and stage. Separate local input, sender evidence,
model behaviour, effective model and effort, service and account usage.
Check secondary requests. Record unobserved facts as unproved.

Use opt-in launcher tasks with isolated homes and no API keys. Ask
before spending subscription usage or tracing private requests.
The one four-launch approval in `codex-trial-canaries-k136` covers
only that trial. Keep raw evidence private outside the repository.

Pair each check with a failing offline control in the launcher's
`check`. Record versions and redacted outcomes in the launcher's
skill discovery evidence. Repair Ravel failures and repeat affected
checks with approval. Every remaining failure needs an established
external cause. Keep gaps live even then and bring them to the owner
before changing any standard.

Together the history trials must show one copy of each event result
in the right agent's outgoing history, from the first eligible
request through tools and later turns. Check startup, prompts and
writes in `codex-context-history-k256`. Check compaction, clear,
resume, fork mapping and parent access in `codex-continuations-k259`.
Check two isolated delegates, including a role, their events and
access in `codex-delegate-history-k260`. Require unaided reads after
compaction, denied neighbours and writes, and only applied hooks.
Check a summary with a write result still due in
`codex-pending-write-k261`. Require no replay or invented prompt.

The file, decision, history and turn trials precede the child trial.
The child trial records the combined verdict before packaging.
Its subscription launch and targeted retry used the full approval.
The owner moved the [remaining checks](../launcher/docs/skill-discovery-design-evidence.md#what-would-change-the-direct-codex-verdict)
to [issue 38](https://github.com/Linkuistics/Ravel/issues/38) after 2.1.
They cover parent completion, input during a check, correction, the
question dialog, pending writes and delegate recovery and access.
They do not block packaging. Do not count them as passes.

## Out of scope

- Both reader checks from part 4 of the
  [book contract](../launcher/docs/book/contract.md), the corrections they
  uncover and the other documentation improvements belong to a separate
  grove after release. The owner approved the transfer to
  [issue 39](https://github.com/Linkuistics/Ravel/issues/39) in
  `book-owner-read-k284`. Neither read has a verdict.
- The removal of Rhai. A later major removes it, together with the
  unification of Linkuistics/Ravel#10.
- The unification of the launcher and Grove into one `ravel` program, with
  `.ravel` task trees, in Linkuistics/Ravel#10.
- A second pass of the decomposition trials. Report unmet criteria as
  unmet. The revision can ship in a later update.
- Skill coordination through grammars, in the manner of UniversalGrammar. The
  owner named it as a later step on 2026-11-29. On 2026-12-09 the owner noted
  that the order and the content rules of a decision request match the
  Universal Refinement Grammar. The owner meant that grammar for this use, and
  `looper-decisions-k100` records the remark.
- The merge of Ravel-Strategies, after its workstream finishes.
- Implementing hooks on generic command routes. Pi is a candidate for
  comparison if OpenCode falls short. It needs its own design before
  adoption. A generic hook bridge is out of scope. OpenCode has its own
  adapter even when it calls an API service.
  Also the executable plugins for interface features that #4 names. Issue 4
  stays open for those.
- Replacing an installed skill by its qualified identifier. Project skills
  may shadow it by bare name.
- PersonalSkills. It keeps its own repository and formula, and the corpus
  review leaves it out.
- Research into a separate stage of communication: a second session that
  observes the working session and rewrites its output for the reader.
  Linkuistics/Ravel#27 holds it for a separate workstream. On 2026-12-04 the
  owner moved it there, so that this grove finishes first.

## Notes

- **Asking the owner.** For a spec or a decision record, ask for the
  choice and the owner's own sentence together. Send one plain message
  outside any dialog with options. Record the sentence beside the answer.
  If the owner agrees without restating the decision, quote the reply
  exactly. Say that no restatement came. Keep the accepted summary beside
  the reply. See `asking-a-person-to-decide`.
- **Later edits to skills.** The owner calls `grove` the common skill.
  If a leaf changes a screened skill's instructions, cut a task to rerun
  that part of the screen. Amend the summary in
  `skills/scripts/regression-screen/reports/2026-12-06.md`. Keep the
  frozen identifiers. The exception in `skill-renames-k178` covered only
  the names approved there.
- **Open workstreams.** No merge goes into or from a repository with an open
  workstream until that workstream finishes. Today that covers
  Ravel-Strategies. The Grove workstream closed on 2026-11-29, and
  this grove now owns its remaining work under Linkuistics/Ravel#9.
- **Product layout.** Ravel names the product, and no component has privilege
  over the others. The launcher lives in `launcher/`, and Grove's programs in
  `looper/`. `skills/` holds every skill, with one folder for each skill
  source. The UniversalGrammar repositories live in `universal-grammar/core/`
  and `universal-grammar/visualiser/`. The layout is an intermediate stage,
  and the record `the-product-components-are-peers` states it.
- **Tools.** Every tool comes from mise, and no task relies on a globally
  installed program. Each component declares its tools in its own
  `mise.toml`, and the skill folders share `skills/mise.toml`. The root
  `check` runs the check of each component in that component's directory.
  A tool lives at the lowest level that holds every skill that uses it, and
  never inside one of those skills.
- **The Visualiser.** Its work is abandoned. On 2026-11-26 one operation
  forgot its `gh-issue-1` workspace, and four operations abandoned its
  unmerged changes. Its snapshot brings today's files only, so its private
  history stays private. The deletion of its local checkout removes the
  abandoned changes.
- **The archived sources.** The six repositories of the first merge stage
  are archived, and each README points to its place in Ravel. The pack
  conversion removed the five plugin manifests that named a source repository.
  The writing pack sends failure reports to Ravel's issues. The four pack
  READMEs point to `skills/<name>/`.
- **The Grove and DesignSkills archives.** Grove and DesignSkills are
  archived, and each README points to its place in Ravel. Grove's 16 open
  issues moved to Linkuistics/Ravel as #11 to #26, and the old links
  redirect. Keep the main Grove checkout and its dependent review workspace
  as private inputs through review and reporting. Removing the Homebrew
  installation is a separate operation.
- **The Grove freeze.** Grove's repository takes no commit after the
  snapshot. A Grove fix before Ravel ships Grove needs the owner's approval
  for a brief unarchive, and the fix also goes into `looper/`.
- **The blind review of issue 9.** Never reveal trial identities, results,
  scores or verdicts before the owner has committed every blind judgement.
  Outside `decomposition-evaluation-k242`, leave the private trial material
  alone. Inside it, the operator has only the frozen procedure and
  pass/fail checks. Do not inspect packages, `review/sealed/`, `runs/`
  or the burden record before the protocol permits access. The map
  opens only at the walkthrough step after the live ratings are committed.
  Keep raw evidence out of Ravel, releases and pushes.
- **Modular configuration.** The later removal of Rhai removes the Rhai module
  and its tests. Apart from that, it changes only the one place that registers
  the language.
- **Fixtures.** Never publish the owner's configuration or secrets as test
  fixtures.
- **The owner's Lua translation.** `lua-configuration-k8` wrote it to
  `~/.config/ravel/lua/config.lua`, with the owner's agreement, and
  `task rhai:parity` compares it with `config.rhai`. The owner switches to Lua
  by moving it to `~/.config/ravel/config.lua` and removing `config.rhai`.
  While both default entries exist, each launch refuses as `config_conflict`.
- **Machine setup.** On 2026-12-13 the owner approved complete removal of
  Gemini CLI, including its mise bootstrap declaration. Retain the
  Antigravity CLI cask and shared data. The launcher pins the programs
  used in trials separately. The owner cancelled the pending Gemini CLI
  trial. No real result exists for it.
- **Research to commission.** Two questions need answers before the design.
  First, how far can one generic prompt delivery reach across harnesses, and
  what can one launch configure on each supported harness? Second, which Lua
  runtime and bindings should Ravel embed? Issue 6 names Lua 5.4 and `mlua` as
  candidates, not choices. That research covers limits, native calls and worker
  termination, and it does not assume that an embedded runtime is a sandbox.
- **Design questions.** The design settles how the owner's own skills get
  their namespace, and how a bare name in a Grove prompt resolves. It settles
  the metadata syntax and how a skill declares a hook. It settles the rule when
  `config.lua` and `config.rhai` both exist, and the protection of the
  configuration directory. It settles how applied and available skills reach a
  session, with prompt size, compaction, delegation and stable content for
  continuations. Its spec proposes the inspection commands, and the owner
  agrees them there.
- **Installed sources.** At 2.1.0 replace `grove-core` with `looper` and
  `writing` with `communication`. Add `process`. Retain `design`,
  `engineering`, `requirements` and `research`. Each alias in
  `share/ravel/skills` points into that release. Keep the policy examples
  together under `$(brew --prefix ravel)/libexec/ravel-policy`. Preserve
  active readers and their original ending commands through reap.
