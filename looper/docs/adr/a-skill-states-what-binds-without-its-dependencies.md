# A skill states what binds when its dependencies are absent

A skill that cites another skill must state what binds when that skill is
absent. Grove's methodology is itself a set of skill packs now. Core's `grove`
plugin has the shared spine and the kind skills of core. An external pack can
ship other kind skills. The methodology also cites craft skills, which other
plugins ship. A citation names its skill bare, as the
[external pack contract](../specs/external-pack-contract.md) requires.

[Ravel's formula](../../../docs/adr/the-programs-and-skills-ship-together.md)
carries core and the other product packs. Other formulae carry the personal
pack and third-party craft skills. The installed formulae supply the
default sources. The owner's settings and selection determine which skills
reach a session. Any craft skill can be absent from a session.
Every citation of one must therefore stay meaningful when its target skill is
absent.

**A directed load is a required dependency, not a citation.** A `grove-<kind>`
skill directs a load of the `grove` spine. A member of a family whose kinds all
ship in one external pack also directs a load of its family skill. A Grove
skill that a rule of a general skill binds directs a load of that general
skill, by [skills are layered by
subject](../../../docs/adr/skills-are-layered-by-subject.md). This holds for
the spine and core's kinds too. The session
cannot do its work without a skill that it must load, so no fallback can state
what binds instead.

Inside one pack, the loaded skill ships with the member. It cannot be absent
while the member is present, so the member has nothing to state. Across packs,
an installation can omit the pack that holds the loaded skill. The
[external pack contract](../specs/external-pack-contract.md) then requires two
things. The pack declares the dependency to each delivery route. The loading
text sends the session to the launch prompt's rule for a missing kind skill.

Aggregate conformance proves that each such edge resolves in the supplied
packs. A skill that a member only *cites* can be absent on any route, and the
rest of this record is about that case.

**Every citation states what binds in its absence.** The question that decides
it applies to each citation and has one form. *Does the absence change what a
session writes, or only how well the session writes it?* Grove owns locally the
absence that changes **what**: grove states the rule itself, and the citation
becomes attribution. Grove defers the absence that changes **how well**, and the
deferring sentence names the grove file that holds the part that binds.

A citation that leaves this unstated is the silent dependency, whichever way
the decision went.

**A general rule is loaded, not stated locally.** Inside Grove's skills, the
question above applies only to a rule of Grove's machinery. A rule whose
subject is communication, a project record or a working practice lives in a
general skill of the communication, process or engineering folder. Grove does
not state it locally. Each Grove skill that the rule binds
directs a load of that skill instead. So the rule is a required dependency,
never a citation.

The ADR when-to-write test is one such rule. It moves to the
process folder, and each kind that writes decision records loads it there.

A citation of a craft skill moves with the general rule that it supports. The
citation of `writing-in-controlled-english` moves with the section on human-facing
communication. The citation of `designing-code-structure-and-interfaces` moves with the three rules on
test seams.

The citation of `decision-records` moved with the format of
decision records. It ended when `decision-records` merged into
`recording-decisions`. The citation of `machine-environment` moves with the
Taskfile rule to `maintaining-a-taskfile`. The receiving folder pins each
moved citation as a row of its manifest, as a pack does below.

A moved citation stays a citation. Grove's load of the receiving general
skill is required, but the craft skill that the general skill cites stays
optional. So the general skill states what binds without it, by the question
above. The absence of `machine-environment` changes how well a session
chooses its tools. It does not change what binds, because the Taskfile rule
and the documented environment of the repository and machine owner bind
without it.

**The local statement is the rule, never a summary of the skill.** Grove owns
its commit boundary, because it changes what a session *writes*. The format of
specs owns the seam-selection rules for the same reason. Neither owns the
reasoning behind its rules. A fallback that taught what the skill teaches would make the plugin
pointless and double the surface that can drift. This record is as much about
that failure as about the silent dependency.

**One statement, reached by a pointer.** The spine's `references/grove.md` holds
what binds for each craft skill that Grove's own rules cite, in one place. The trigger sentence of the
spine's `SKILL.md` sends a session that meets any citation there. A file whose
own operative rules are complete says so in its own words. No file mirrors the
gloss of the hub. A second statement of it is the duplication that
[every normative rule has one owner](corpus-rules-have-one-owner.md) exists to
prevent.

## The trade-off

A local statement of a rule that the plugin also states is a **permitted
mirror**. This repository holds that each rule has one canonical source, and a
fallback is a second source by construction. The mirror is permitted only where
absence changes what a session writes. `skills/looper/plugins/looper/conformance/rules.tsv`
records each mirror with its reason. That limit keeps the exception from
becoming the rule.

**Rejected: make the plugins of the craft skills a hard installation
dependency of the `grove` plugin.** A Codex bundle of the plugins makes them
available together. It does
not make the methodology's rules conditional on an installer. Each source
stays a separate Ravel source, and a grove tree must stay legible
with Grove deleted. A methodology that cannot state its own rules would violate that
walk-away property.

**Rejected: extend the mandate's rule for a missing skill to each skill that a
kind loads.** The rule rides the launch prompt because a missing kind skill
cannot state it. A kind skill that is present can state the outcome for the
skills that it loads. The too-late test admits to the prompt only a sentence
that the skill cannot repair after it loads. This sentence therefore belongs in
the kind skill.

**Rejected: defer everything, and state nothing locally.** This was the earlier
state, and it caused a measured defect, not a hypothetical one. The ADR
when-to-write test was only cited, so grove had no limit of its own. The corpus
held an OR-form paraphrase of the plugin's AND test for as long as nothing local
contradicted it. A cited test is no test.

A directed load of a general skill is not that state. The load is required, so the rule is present wherever the
kind runs.

The registry of `crates/grove/tests/plugin_fallback.rs` lists core's citations
and the decision for each. It asserts both halves over core's shipped skill set.
Each citation states what binds, and the list is complete. A citation added later
to core without a binding sentence therefore fails before it reaches a session.

The registry covers core alone. Each pack pins its own citations as rows of its
conformance manifest. The pack alone then checks that the owner states the
binding sentence and that no other file of the pack states it. DesignSkills
pins the citation of `designing-code-structure-and-interfaces` in `grove-design/SKILL.md` this way. No
sweep finds an unregistered citation in a pack. Reopen that gap when a pack
adds a citation of a craft skill.
