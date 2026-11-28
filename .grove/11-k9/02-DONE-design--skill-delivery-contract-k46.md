# skill-delivery-contract-k46

## Goal

Design how Ravel delivers the selected skills to a harness, and how inspection
shows that delivery. Extend the spec `skill-discovery`, or split a delivery
spec from it, and rework the decision records that delivery changes. The owner
agrees the delivery contract and the inspection commands.

## Context

- `skill-contract-k22` settled the skill form, the identifiers, the selection
  and the boundary. Read its running log, the reworked spec `skill-discovery`
  and the records that it cites.
- The combined survey `launcher/docs/research/harness-delivery.md`. Its
  sections `skill-contract`, the three adapter sections, `skill-selection` and
  `configuration-experience` hold the evidence for delivery.
- The owner's reactions to the inspection mock-ups, in the running log of
  `configuration-experience-k7`. The mock-up file stays outside the
  repository, because it translates the owner's configuration.
- `launcher/docs/specs/lua-configuration.md`, sections "Harness adapters" and
  "Inspection of a Lua configuration".

## Done when

The spec and the decision records settle each design question below.

- Delivery through the prompt to every harness, and native delivery on each
  supported harness. Both cover prompt size, file access and native name
  collisions. Both also cover compaction, delegation and stable content for
  continuations.
- The translation of each hook event of the skill form to each supported
  harness. That includes trust, and each event that has no native counterpart.
- The documented gap per harness, with its explicit alternative or actionable
  refusal.
- The inspection commands: static inspection and evaluated preview. Each shows
  the route, the selected skills, the delivery modes, the limitations and,
  for the preview, the exact prompt. Ordinary logs show no prompt body by
  default.
- The gap that `rhai-isolation-mixed-tests-k45` found. A Lua notice lists the
  arguments of a command route, and `ravel.prompt` marks only the prepared
  prompt. A route that delivers the original prompt copies
  `request.originalPrompt` into `args`, and the notice then holds caller
  bytes. Decide whether the original prompt needs its own marker, or what the
  notice shows instead.

## Notes

- The spec is an agreement point. Record the owner's restatement in the
  running log.
- Prefer a design that needs no change in Grove. Grove has an open workstream.
  If a Grove change is unavoidable, say so, because it causes a Grove release.
- The skill design of both slices is load-bearing, and `plan-k1` judged that
  it earns an independent challenge. Cut one `review-design` sibling as the
  last act. It reviews the whole skill design, from both slices.
- Do not cut implementation leaves. The node already holds them. If the design
  changes their slicing, cut a `planning` leaf instead.
- If this design is too large for one session, decompose it. A natural split
  is delivery first, then inspection.

## Decisions (running log)

- **One session holds the whole slice.** This session already holds the
  context of both halves, delivery and inspection. A split would make a
  second session read it all again, and the inspection design depends on
  the delivery modes. So the leaf stays whole, and it cuts the review at
  its end.
- **The working surface is four proposed views.** They are in
  `launcher/docs/design/skill-discovery/`, in the topics "Delivery under
  Lua" and "Inspection". `task docs:skills` serves them. A browser check
  rendered each view within the page width.
- **The owner settled three trade-offs on 2026-11-28.** The session asked
  each question with a recommendation and its cost:
  - **A session plugin takes the name of its namespace.** On Claude Code,
    `superpowers:brainstorming` is then the same identifier natively. A
    native plugin of the same name does not load in that session, and
    inspection lists that limitation. The owner rejected a prefixed name,
    which would show two copies to the model.
  - **A hook that the harness cannot carry refuses the session.** The
    refusal names the skill, the event and the harness. The owner chose
    this against the recommendation, which was to launch and show the gap.
    The remedy is to route the kind to a harness that carries the event.
    The other remedy is to move the skill from `applied` to `available` for
    that kind, where its hooks never run.
  - **The commands are `inspect-config` and `preview-session`.** They pair
    with `start-session` and `end-session`, and `preview-session` accepts
    exactly the options of `start-session`. The owner rejected
    `config inspect` and `config preview`, and `inspect` and `preview`.
- **The owner asked whether a launch-owned Gemini CLI home can include
  `~/.gemini`.** The owner wrote:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > could we use a launch home and link or copy ~/.gemini to include that?
  <!-- tc: on -->

  The session answered with an overlay of `~/.gemini` and asked again.
- **A Gemini CLI session runs in an overlay of `~/.gemini`.** The owner
  chose it on 2026-11-28. The session home links each entry of
  `~/.gemini`, except `extensions`. That directory is real, and it links
  each extension of the owner beside one generated Ravel extension, which
  carries the hooks. Ravel reads only the names in `~/.gemini` and writes
  nothing there. A file that Gemini CLI replaces whole stays in the session
  home, which Ravel removes when the session ends. The owner rejected a home
  with the sign-in only, and the owner's home with no hooks. A link of the
  whole `~/.gemini` would put Ravel's extension into the owner's own
  sessions, and a copy would lose the history of each session.
- **The session's own choices, which the owner's agreement covers.** These
  follow from the brief, the research or the owner's earlier decisions, and
  the session proposes them without a question:
  - One immutable delivery record holds the applied skill files, the
    catalogue, the bare-name map, the hooks and the preamble. Its directory
    is named by its digest, and it never holds its own path.
  - The text of each applied skill goes whole into a channel that outlasts
    compaction: the system-prompt file, the developer message or the
    context file. The research found that the first message loses it.
  - A harness route puts only a short preamble in the prompt, which names
    the record. A command route receives the whole preamble.
  - Three prompt markers place the parts in a command route:
    `ravel.prompt`, `ravel.original_prompt` and `ravel.preamble`. This
    answers the gap of `rhai-isolation-mixed-tests-k45`. A script that
    copies `request.originalPrompt` writes it into the notice, as `print`
    writes it to standard error, and `preview-session` warns.
  - Codex and Gemini CLI receive a catalogue, not native skills, because a
    native skill there needs a write into the harness home.
  - Each native hook runs `ravel skills hook`, one registration for each
    form event. On Gemini CLI, an `inject` handler of `session-start` or
    `delegate-start` goes into the context file of the extension.
  - Codex receives a trust record with the hash that Ravel computes. The
    bypass flag would also run untrusted hooks of the owner.
  - Claude Code delegates receive the short preamble through Ravel's own
    `SubagentStart` hook, because appended system text does not reach them
    in an interactive session.
  - `RAVEL_SKILL_DELIVERY` names the record. `skills resolve` stays Rhai
    only, and both new commands are Lua only.
  - An argument with skill text or a prompt that passes the platform limit
    refuses as `skill_limit_exceeded` before the launch.
- **No Grove change is needed.** Grove's prompts name skills by bare name and
  tell the agent not to assume a namespace. The bare-name map of the preamble
  answers them.
- **The implementation leaves keep their slicing.** `skill-selection-k24`
  builds the prompt route and the refusal of hooks on a command route. Each
  adapter leaf builds the channels of its harness, and
  `claude-code-adapter-k25` first needs `ravel skills hook`.
  `skill-sources-k23` builds `inspect-config`. No `planning` leaf is needed.
- **Only an applied skill reaches the agent whole.** After the agreement
  request, the owner wrote on 2026-11-28:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > We shouldn't force the agent to read all the skills - only unconditional skills and skill triggers should be in that file.
  <!-- tc: on -->

  The design already held this rule. The preamble holds the body of each
  applied skill. The catalogue gives each available skill as its
  identifier, description and file. The agreement request said that Codex
  and Gemini CLI get "everything", and two views said "texts". Those words
  could mean every skill body. The spec now states the rule in
  [the preamble](../../launcher/docs/specs/skill-discovery.md#the-preamble),
  and the views, captions and glossary name the parts plainly.
- **The owner agreed the delivery and inspection slice on 2026-11-28.** The
  owner's answer and restatement:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > Agreed - unconditional skills in full, everything else as triggers only
  <!-- tc: on -->

  The agreement covers the whole slice as the request stated it, with the
  rule above. The restatement names the content rule of the preamble. It
  does not restate the channels, the hooks or the inspection commands. The
  spec status line, the views and the README now say "agreed".
- **The hook view named the record through the environment.** The view
  `hook-run` and its caption still said that the hook declaration names no
  delivery record. The spec states `ravel skills hook --delivery PATH`, so
  the view and the caption now name the option `--delivery`.
- **The review of the whole skill design runs before the implementation.**
  The `review-design` sibling goes ahead of `skill-sources-k23`, because each
  implementation leaf builds on the spec that it challenges. Its body names
  both producers, `skill-contract-k22` and `skill-delivery-contract-k46`.
  This launch has no provider evidence, so its body has no `**Creator:**`
  line.
