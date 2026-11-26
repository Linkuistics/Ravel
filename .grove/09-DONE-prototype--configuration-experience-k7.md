# configuration-experience-k7

## Goal

Show the owner what the new configuration experience could look like, and
collect the owner's reaction. The owner reacts to three throwaway samples:

- A `config.lua` that routes kinds and selects skills.
- A standalone skill file, with and without metadata.
- The output of a static inspection and of an evaluated preview.

## Context

- Issue 6 asks for configuration that people readily understand, a simple
  table-oriented example and programmable selection.
- The combined survey `launcher/docs/research/harness-delivery.md` names the delivery
  modes and limitations that an inspection shows.
- The owner's `config.rhai` is the real routing to translate. Keep the
  translation outside the repository, because it is personal configuration.

## Done when

- The owner saw each sample and gave a reaction.
- The running log records each reaction in the owner's words, with what it
  means for the two designs that follow: `configuration-contract` and
  `skill-contract`.

## Notes

- The samples are mock-ups. They need not run, and polish is a defect.
- Show at least two shapes of `config.lua`: a plain table, and a function that
  decides from the context. The owner chooses between them, or asks for a
  mixture.
- Show a namespaced skill identifier and a bare Grove name in the samples. The
  design must settle both.

## Decisions (running log)

- **The owner saw the three samples.** The samples are in a scratch file
  outside the repository, because sample 1 translates the owner's
  `config.rhai`. The session showed shapes A, B and C of `config.lua`, a skill
  file with and without metadata, a static inspection and an evaluated preview.
  It asked six questions, each with a recommendation.
- **The owner accepted every recommendation.** On 2026-11-26 the owner wrote:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > I agree with your recommendations, and the inspection output is the right
  > density.
  <!-- tc: on -->

  What each answer means for the designs that follow:

  - **Shape C, the mixture** (`configuration-contract`). `config.lua` returns
    a table. A kind's value can be a function of the request and its context.
    The teaching example is a plain table, and code goes only where a value
    needs logic, such as the jj grant.
  - **Harness options go in the route** (`configuration-contract`). Options
    such as the Codex approval flags vary by harness and kind, so the route in
    `config.lua` holds them. `settings.json` keeps the bounds that the script
    cannot change.
  - **The first directory level is the namespace** (`skill-contract`). In
    `~/.config/ravel/skills`, `antony/commit-style.md` is
    `antony:commit-style`. The identifier comes from the path, and the
    metadata has no `name` field.
  - **A list of namespaces answers a bare name** (`skill-contract`,
    `configuration-contract`). `bare_names` lists the namespaces that may
    answer a bare name such as `grove-prototype`. Two matches refuse. No
    precedence applies.
  - **Both configuration files refuse** (`configuration-contract`). When
    `config.lua` and `config.rhai` both exist, Ravel refuses until the owner
    removes one. "Lua wins" would be a precedence rule between files.
  - **The inspection density is right** (`configuration-contract`). The static
    inspection and the evaluated preview keep the subjects of the mock-up.
- **A model can choose the route of a kind.** On 2026-11-26 the owner wrote:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > We need to ensure that ravel can handoff to an LLM to determine the
  > provider/model/effort to use for a given kind.
  <!-- tc: on -->

  Ravel 2.0 already has the mechanism. A configuration script calls
  `ravel::run_harness`, as the decision record
  `a-configuration-script-asks-a-model-through-a-harness-run` states. The
  planned leaves keep a harness run as a host facility. No leaf made a
  model-chosen route an explicit, tested case.

  This session therefore adds that case to the acceptance of `configuration-contract-k19` and `lua-routing-k20`.
  The owner's statement is the confirmation of that change of scope. The shape
  of the hand-off is open, and the session put it to the owner as a mock-up.
- **`sources` adds to the installed packs.** The owner asked how a personal
  skill that Ravel does not ship gets installed. The session named three
  routes: a file in `~/.config/ravel/skills/<namespace>/`, a checkout named in
  `sources`, and a package that links a source alias into the default skill
  directory. Today a `sources` array replaces the whole source set. On
  2026-11-26 the owner wrote:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > Yes, I think sources adding to the installed packs is good, with defaults:
  > false an option.
  <!-- tc: on -->

  What it means for `skill-contract`:

  - Under Lua, `sources` adds sources to the installed packs of the default
    skill directory. It no longer replaces them.
  - `"defaults": false` is the explicit way to read no installed pack.
  - A source ID equal to an installed source ID refuses, because it is a
    collision and not an override.
  - Rhai keeps the 2.0 meaning, where `sources` names the exact set. The
    release needs a migration note for the new meaning.
  - A symlink inside `~/.config/ravel/skills` is not one of the routes. The
    design decides whether that directory refuses links, under the brief's
    protected-paths condition.
- **The shape of the hand-off to a model.** The session showed a mock-up of a
  built-in helper, `ravel.decide`, with the fields `ask`, `choose`, `sees`,
  `question` and `fallback`. It showed how static inspection and the evaluated
  preview show such a kind. On 2026-11-26 the owner wrote:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > yes, I accept your recommendations.
  <!-- tc: on -->

  What it means for `configuration-contract`:

  - The deciding model chooses only from a menu of routes that the owner
    writes. An answer outside the menu is invalid.
  - `fallback` is optional. Without it, a timeout, an invalid answer or an
    exhausted budget refuses with a remedy. No route is chosen in silence.
  - The deciding model reads the caller's task on standard input. Ordinary logs
    still show no prompt body.
  - `ravel.decide` is a helper that Ravel ships, written in Lua on top of the
    harness run. It adds no host facility, so the decision record
    `a-configuration-script-asks-a-model-through-a-harness-run` stays valid. A
    hand-written function with the harness run stays possible.
  - Static inspection shows the menu, the deciding model, the fallback and the
    harness-run cost. The evaluated preview runs the model, and its effects
    line names the run.
- **No review leaf.** The deliverable is the owner's reaction, in the owner's
  own words. An adversarial review cannot challenge that reaction. The two
  designs that use it, `configuration-contract-k19` and `skill-contract-k22`,
  cut their own review chains.
