# Ravel.gh-issue-6 — brief

## Goal

Make Ravel a universal entry point for sessions on subscription-billed
harnesses. A caller asks for a session kind, and the owner's Lua configuration
selects the harness, the model, the effort and the skills. A skill has one
form, and Ravel makes it work as identically as possible on every supported
harness. The owner's statement is Linkuistics/Ravel#6, which coordinates #4 and
#5.

This grove also runs the first two stages of one Ravel product. The first
merged four skill packs, UniversalGrammar and UniversalGrammar-Visualiser into
the Ravel repository, beside the launcher. The second brings Grove into
`looper/` and DesignSkills into `skills/design/`, and `packs/` becomes
`skills/`.

## Done when

Each condition traces to a decision in the running log of `plan-k1` or
`review-method-k29`.

- **Lua configuration.** Ravel embeds a pinned standard Lua as its primary
  configuration language, and it needs no separate Lua installation.
- **Selection.** A Lua script selects the harness route, the applied skills
  and the available skills for each kind, including an empty selection. A
  missing selected skill fails with a clear refusal.
- **Rhai.** A 2.x release reads Lua and Rhai. Rhai keeps its 2.0 behaviour
  exactly and gets no new feature. A build without the Rhai module passes the
  Lua tests.
- **Skill form.** A skill has one authoring form and one optional metadata
  form. Every skill identifier has a namespace, and no precedence rule settles
  equal names. The owner's skills live in `~/.config/ravel/skills`, and
  installed skills stay as aliases in `share/ravel/skills`.
- **Descriptions.** An available skill takes its description from its
  metadata, or else from its first paragraph. Inspection shows each
  description.
- **Supported harnesses.** Adapters that Ravel owns make skills behave as
  identically as possible on Claude Code, Codex and Gemini CLI. That includes
  each launch-time hook that the harness carries. Full skill support needs a
  harness route that carries every hook of the applied skills. Claude Code
  and Codex carry the writing rules whole. The owner narrowed this promise
  during `skill-delivery-contract-k47`.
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
- **Tests.** The acceptance tests run at the four agreed seams below. Reports
  of real harness trials stay separate from simulated tests.
- **Releases.** Each Ravel release that this work causes ships with migration
  notes for installed users. Grove v22.15.0 is the last Grove release.
- **Documentation.** The book, specs, decision records, examples, packaging and
  third-party notices match the delivered contract. A record states how the
  outcome relates to #4, #5 and #7.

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
9. **Pack shipping** (`pack-shipping`). The owner decides how Ravel ships
   Grove's programs and every skill, and the releases. The owner's direction
   is one Ravel package that ships every component.
10. **Gemini CLI trial** (`gemini-cli-trial`). The real trial waits for the
    owner to sign in to Gemini CLI. It sits after the work that does
    not use its result, and before the book and the release, which do.
11. **Book and release** (`book`, `release`). The book follows its editorial
    pipeline, and the release ships migration notes. Before them,
    `configure-grove-rewrite` brings `configuring-grove-session-launches` up to date with the
    release.

A node holds an increment whose leaves share a subgoal, a joint completion
condition and context that the other leaves do not need. The research pair,
the prototype and the tail leaves serve several increments, so they stay flat
at the root. The design leaves cut their own review chains. The corpus review
waits for its method and for the second merge stage before its leaves exist.

The owner chose this grove for every increment above. So they stay in one
grove, although each could form a separate grove. A split needs the owner's
confirmation.

## Pointers

- Requirements statement: Linkuistics/Ravel#6, with #4 and #5. The running log
  of `plan-k1` holds each decision beside the owner's words.
- Corpus review method: the running log of `review-method-k29`. Its clarity
  reviewer draws on `launcher/docs/documentation-lessons.md` and
  Linkuistics/Ravel#8. The reader's instructions are in
  `skills/communication/plugins/communication/skills/grove-clarity-review/reader.md`.
- This work reworks four decision records:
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
  Linkuistics/Ravel#9 continues the closed Grove workstream, and
  Linkuistics/Ravel#10 holds the later unification. Linkuistics/Ravel#24 holds
  the whole merge, and Linkuistics/Ravel#21 separated the skill repositories.
  Both came from Grove, as grove#28 and grove#25. Linkuistics/Ravel#34 holds a
  later classification of the skill folders by an ontology of software
  development.

## Test seams

The owner agreed these four seams in `plan-k1`.

- **The command-line seam, as today.** Tests run the real `ravel` commands
  against a sandbox home, with fake harness programs on a private `PATH`. Fakes
  stand in for Claude Code, Codex and Gemini CLI, and one fake accepts only a
  prompt. Each fake records its arguments, environment, input and the files
  that it can read. Almost all acceptance tests run here.
- **Real harness trials.** Opt-in Taskfile tasks run a trial set on each
  supported harness, in a sandbox home, with the owner's sign-in.
- **The comparison of the owner's configuration.** A Taskfile task on the
  owner's machine runs the real `config.rhai` and its Lua translation through
  the command-line seam. It covers every configured kind and an unknown kind,
  and it writes its results outside the repository.
- **A build without Rhai.** A check builds Ravel without its Rhai module and
  runs the Lua tests at the command-line seam.

Three existing checks continue. They are the engine unit tests, the checks of
each merged component, and a release smoke without a separate Lua
installation.

## Out of scope

- The removal of Rhai. A later major removes it, together with the
  unification of Linkuistics/Ravel#10.
- The unification of the launcher and Grove into one `ravel` program, with
  `.ravel` task trees, in Linkuistics/Ravel#10.
- The remaining work of the closed Grove workstream, after its first task. Its
  own grove continues it from Linkuistics/Ravel#9.
- Skill coordination through grammars, in the manner of UniversalGrammar. The
  owner named it as a later step on 2026-11-29. On 2026-12-09 the owner noted
  that the order and the content rules of a decision request match the
  Universal Refinement Grammar. The owner meant that grammar for this use, and
  `looper-decisions-k100` records the remark.
- The merge of Ravel-Strategies, after its workstream finishes.
- Hooks on generic harnesses such as Pi, beyond what prompt delivery gives.
  A generic hook bridge is out of scope too, because the owner narrowed full
  skill support instead.
  Also the executable plugins for interface features that #4 names. Issue 4
  stays open for those.
- An override of an installed skill. No requirement for one exists. If one
  arrives, it is an explicit mechanism, never a precedence rule between equal
  names.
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
  Linkuistics/Ravel#9 continues it in Ravel.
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
  redirect. The local Grove checkout stays, because it holds the closed
  workstream's evidence.
- **The Grove freeze.** Grove's repository takes no commit after the
  snapshot. A Grove fix before Ravel ships Grove needs the owner's approval
  for a brief unarchive, and the fix also goes into `looper/`.
- **The blind review of issue 9.** Linkuistics/Ravel#9 forbids anyone to show
  the owner trial results before the blind review ends. No leaf here reads
  `review/sealed/`, `runs/` or the burden record of the trial evidence.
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
- **Gemini CLI.** On 2026-11-26, the owner asked for Gemini CLI through mise.
  The machine bootstrap installs the Homebrew formula `gemini-cli`, and
  `launcher/mise.toml` pins a copy for the launcher's tasks. Its trials need
  the owner's sign-in first.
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
- **Owner decisions still open.** The owner decides how Ravel ships Grove's
  programs and every skill, in `pack-shipping-k12`. Grove v22.15.0 is the last
  Grove release.
