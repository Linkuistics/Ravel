# External pack contract

This specification settles how a skill pack outside Grove's repository joins
Grove's methodology. ResearchSkills is the first such pack, and its move proves
the contract. Each later pack move reads this specification before
repository-moves-k5 plans its work.

`external-pack-contract-k155` wrote the decisions. `external-pack-contract-k163`
reviewed them, and `external-pack-contract-k164` applied the review's findings.
`external-pack-proof-k162` added the [proven facts](#proven-facts) after the
research move.

Grove owns this specification, because Grove owns core, the conformance runner
and the rules for references between packs. The
[Grove delivery design](codex-skill-provisioning.md) owns how a session receives
skills on each route. The [owner delivery design](owner-skill-delivery.md) owns
the owner's source set, the pins and the cutover on the owner's machine.
Ravel's skill-discovery specification owns source capture and the loading rules
of its preamble.

## Problem

Grove's methodology ships as one plugin in one repository. The spine, every
kind skill and every family file are under `skills/looper/plugins/looper/skills/`. Several
mechanisms assume that one location:

- The conformance runner reads one skills root. It expects the spine at
  `<root>/grove`. It resolves a reference only in the referring skill or in
  the spine.
- A research kind reaches its family file as a resource of the spine.
- `task-format.md` counts every kind. A test compares that count with the
  directories of one plugin.
- The marketplace lists plugin roots inside Grove. The manual installer links
  skills from Grove's checkout only.
- The trial runner builds each source path from the prepared Grove checkout.

The root brief moves the research kinds, the editorial kinds and others into
repositories of their own. Each move must keep one owner for each rule. It must
keep each required edge reachable on each delivery route, and it must keep
conformance checkable. Without one contract, each move would answer these
questions again, and the answers could differ.

## Solution

A pack is a repository that ships methodology skills in Grove's plugin layout.
Core is the pack in Grove's repository, and an external pack is any other. The
contract has six parts:

1. **Layout.** Each pack keeps its skills in `plugins/<plugin>/skills/`. That
   plugin directory is the Ravel source directory and the Claude Code plugin
   root.
2. **Family skills.** A family whose kinds all ship in one external pack keeps
   its file in a family skill's `SKILL.md`. Each member loads it by name. A
   family whose kinds ship in several packs keeps its file in the spine.
3. **References.** Pack text names another skill by its bare name, in a
   directed load. It never writes a plugin namespace.
4. **Conformance.** Each pack keeps the manifest of the rules that its own files
   own. Grove's runner checks a pack alone and checks the aggregate of core with
   the supplied packs.
5. **Distribution.** Grove's record names the commit of each pack. Grove's
   formula carries the pack's source directory at that commit, and Ravel
   delivers it.
6. **Identity.** A checkout of a pack is accepted by the `resourceDigest` of its
   source directory.

The [visual views](../design/external-pack-contract/README.md) show the layout,
the edges between skills and the conformance runs.

## Terms

- **Pack**: a repository whose plugin directories ship methodology skills or
  craft skills.
- **Core**: the pack in Grove's repository. Its plugin `grove` holds the spine,
  `configuring-grove-session-launches`, the core kind skills and the family files of core's
  families.
- **External pack**: a pack in another repository. ResearchSkills is the first.
- **Source directory**: the plugin directory `plugins/<plugin>/` inside a
  checkout of a pack. Ravel captures it as a `local` source, and Grove's keg
  holds a copy of it.
- **Kind directory**: `skills/` in a source directory. It holds kind skills and
  any family skill of the pack.
- **Craft directory**: `craft/` in a source directory. It holds standalone craft
  skills, such as `designing-code-structure-and-interfaces`.
- **General folder**: a pack whose craft directory the conformance runner
  reads. The communication, process and engineering folders are the general
  folders. Each skill of their craft directories is a general skill, by the
  record [skills are layered by subject](../../../docs/adr/skills-are-layered-by-subject.md).
- **Family skill**: the skill that carries the family file of a family whose
  kinds all ship in one external pack. Its name describes the activity that the member kinds share.
- **External resource**: a supporting resource that a pack's text names and
  that another pack's skill holds, such as the spine's `references/review.md`.
- **Directed load**: the sentence form "Load the `<name>` skill". It names a
  skill that the reading session must load.
- **Aggregate**: core together with one or more external packs, each at an exact
  revision.

When grove-research-removal-k158 lands the move, the skills glossary gains
**Pack**, **Source directory** and **Directed load**. The grove glossary gains
**Family skill**, as [Rule placement](#rule-placement) states.

## Decisions

### Layout

ResearchSkills keeps the layout of Grove's own plugins:

```text
ResearchSkills/                     repository root, outside the source
├── LICENSE                         Apache-2.0
├── README.md                       source directory, roots, kinds, provenance
├── Taskfile.yml                    the pack's checks
├── .gitignore                      ignores .cache/
└── plugins/
    └── research/                   source directory and plugin root
        ├── .claude-plugin/
        │   └── plugin.json         manifest name "research"
        ├── conformance/
        │   └── rules.tsv           the rules that this pack's files own
        └── skills/                 kind directory, the only Ravel root
            ├── grove-research-a/SKILL.md
            ├── grove-research-b/SKILL.md
            ├── grove-combine-research/SKILL.md
            └── surveying-literature-and-prior-art/SKILL.md
```

These facts bind the layout:

- The repository is `~/Development/AgenticOrchestration/ResearchSkills`, with
  colocated Git and Jujutsu. Its public remote is
  `https://github.com/Linkuistics/ResearchSkills`.
- The source directory is `plugins/research`. It is also the Claude Code plugin
  root.
- The manifest is `plugins/research/.claude-plugin/plugin.json`. Its `name` is
  `research`, so the native namespace is `research:`. A moved kind is
  `research:grove-research-a` under a native Claude Code installation.
- The Ravel roots are `["skills"]`. ResearchSkills has no craft skills, so it
  has no craft directory.
- A later pack with craft skills adds `craft/` beside `skills/`. Its manifest
  lists `"skills": ["./craft/"]`, and its Ravel roots are `["skills", "craft"]`.
  Claude Code scans `skills/` by default and adds each listed directory.
- The repository root holds what the pack does not deliver: the licence text,
  the README, the Taskfile and tool configuration.
- Nothing writes build output or a cache inside the source directory. The
  pack's checks write their cache to `.cache/` at the repository root, which
  Git ignores.
- Each relative symlink stays inside the source directory. Ravel refuses an
  absolute or escaping link.
- No Git attribute changes the bytes of a checkout, such as a filter or an
  end-of-line conversion.

Core already has this shape. `skills/looper/plugins/looper/` in the Ravel
repository is its source directory, with the root `skills`. One shape gives one form of Ravel record,
one form of marketplace entry and one form of runner input.

The source directory is a subdirectory for three reasons:

- Ravel captures the whole source directory except `.git` and `.jj`, whatever
  an ignore file says. A repository-root source would put the README, the
  Taskfile and any cache into each capture. Its `resourceDigest` would then
  change with edits that deliver nothing.
- The keg holds a copy of the source directory alone. The trial runner names a
  source by its `plugin` path. Both work for an external pack without a
  change.
- One repository can ship a second plugin. WritingSkills and PersonalSkills
  each need one for their native residue, as the
  [owner delivery design](owner-skill-delivery.md#native-residue) states.

The design rejected these alternatives:

- **The repository root as the source directory.** It allows the simpler
  `github` marketplace source. It also captures tooling and caches, and an
  edit of the README changes the identity of the pack.
- **`kinds/` instead of `skills/`.** It needs a manifest path, and it differs
  from core for no gain.
- **The plugin name `grove-research`.** It reads as the name of a kind skill.
  The name `research` equals the Ravel source ID of the owner design, so one
  token names the pack on both routes.

The plugins reference states no rule for two installed plugins with one
manifest name. A user who also installs another plugin named `research` can
meet that conflict.

#### Names in a skill folder

This section is the spec of the skill folders, by the record
[project data has one naming grammar](../../../docs/adr/project-data-has-one-naming-grammar.md).
In the Ravel repository, each skill source lives at
`skills/<source-id>/plugins/<source-id>/`. The roots `skills` and `craft`
hold one directory for each skill.

Each token that the project chooses uses lower-case ASCII letters, digits and
single hyphens. A file adds its extension. The chosen tokens are the source
ID, the skill name, each folder name and the stem of each file name.
CamelCase appears only in a name for people to read, such as
`CommunicationSkills`, and no file or folder takes such a name.

A person or a tool finds a fixed name by a name that never changes. These are
the fixed names of a skill folder:

- `SKILL.md`, `README.md` and `PROVENANCE.md`.
- `LICENSE` and the directory `LICENSES`. A notice in `LICENSES` has a chosen
  stem and the fixed suffix `.LICENSE`.
- `Taskfile.yml`, `mise.toml`, `Cargo.toml` and `Cargo.lock`.
- `conformance/rules.tsv` and `conformance/removed-paraphrases.tsv`.

A tool reads these names from this list, and it never infers them. An author
who adds a fixed name keeps the spelling of an outside tool or convention,
such as `Taskfile.yml`. A fixed name that the project sets is upper case,
such as `PROVENANCE.md`.

No format file has an upper-case name. The rule move took five format files
out of Grove's common skill, and each took the lower-case name that its new
skill gives it. The document contract format and the figure format became
`document-contract-format.md` of `writing-documents` and `figure-format.md`
of `drawing-figures`. The decision record, spec and glossary formats became
`decision-record-format.md` of `recording-decisions`, `spec-format.md` of
`writing-specs` and `glossary-format.md` of `maintaining-the-glossary`.

A task tree is not a skill folder. The record
[a task name has exactly one spelling](../adr/task-names-are-canonical.md)
is its spec, and this list changes nothing in it.

### The family procedure

The research pair shares the procedure in
`plugins/research/skills/surveying-literature-and-prior-art/SKILL.md`.
Its front matter names the activity that both kinds perform.

```yaml
---
name: surveying-literature-and-prior-art
description: The procedure that the research-a and research-b session kinds share. It states what each survey must contain, how the two surveys of a pair relate, and which file each kind writes. Use when the grove-research-a or grove-research-b skill directs you here.
harnesses: [any]
---
```

These rules bind every family skill:

- Name a family skill for the activity that it lets the agent do. Reserve
  the `grove-` prefix for session kinds. The common skill stays `grove`.
  A skill named `grove-<name>` is a kind by definition, so a prefixed name
  would add a kind with no charter that a leaf could launch.
- A family skill sets no `disable-model-invocation`. On Claude Code that key
  stops the model from loading the skill, which would block the member's
  directed load.
- The family skill is the only copy of the family file. No member holds a copy
  or a link.

`research-a` and `research-b` load the family skill after the spine.
`combine-research` does not load it, because it does not load
`references/research.md` today. Its own `SKILL.md` carries its rules. The move
changes no charter of any kind.

The family file becomes a skill, and not a resource inside a skill, for this
reason. A load by name works the same way under a native namespace and under
directory delivery. It also gives the agent the directory of the loaded skill.

A resource needs a directory that the agent can find on every route. Claude
Code substitutes `${CLAUDE_PLUGIN_ROOT}` in the text of a plugin skill, so a
native plugin can name a file that its skills share. Directory delivery
substitutes nothing, and neither did the removed manual installer. On those
routes, the agent finds a skill's directory only by loading that skill.

The design rejected these alternatives:

- **The file inside one member's skill.** The other member would have to load
  that member's `SKILL.md` to find the directory, and that file states the
  wrong identity.
- **A file outside every skill, reached by `../` or by
  `${CLAUDE_PLUGIN_ROOT}`.** Ravel permits a `../` path inside one source, but
  the symlink install of the removed manual installer resolved it only by its
  physical path. Only a native plugin
  substitutes the variable. Each form would need a second rule for the other
  routes.
- **A symlink in each member.** A checkout with `core.symlinks=false` writes a
  link as a regular file that holds the target.
- **A family skill whose `SKILL.md` points at `references/research.md`.** It
  adds a read and gains nothing.
- **The file in the spine.** The root brief moves the research family out of
  core.

### References between skills

These rules bind the text of every pack:

1. A pack names another skill by its bare name, in a directed load: "Load the
   `<name>` skill". The runner reads that form as an edge.
2. Pack text never writes a plugin-qualified alias, for core or for its own
   pack. After the directed loads, the text states the namespace rule in the
   words of the mandate.
3. A skill-relative path names a supporting resource. It resolves in the
   referring file's own skill first. Where that skill has no such file, the
   path resolves in a skill that the same file loads. Try the loaded skills in
   the order of the loads. The skill in which the path resolves owns the
   resource. A supporting file of a skill also uses the loads of that skill's
   `SKILL.md`, after its own. A session reads such a file only after that
   `SKILL.md`, so those loads are in force.
4. The path of a supporting resource stays inside the skill that it resolves
   in. It never climbs out with `../`, except in one form. A sibling path,
   `../<skill>/<path>.md`, names a file of another skill of the same pack. A
   pack is one skill source, and Ravel keeps a `../` reference inside a source
   working. The path resolves only in a skill of its own pack, in the same
   root as the referring skill. `skills/` and `craft/` are separate roots, so
   on disk a sibling path from a craft skill reaches only another craft skill.
   Any other path with a leading `../` fails, in both modes.
5. A directed load that crosses a pack boundary has one more sentence. It sends
   the session to the launch prompt's rule for a missing kind skill.

The runner reads a directed load by these rules:

- The phrase is the words "load the", one code span that holds the skill name,
  and the word "skill", in that order.
- The first letter can be either case, so "Then load the `surveying-literature-and-prior-art`
  skill" is a directed load.
- Emphasis markers do not change the match. The phrase can wrap across a line
  break inside one paragraph.
- An HTML comment, a fenced code block or a block quote holds no directed load.
  An example or a quotation of the phrase is not an edge.

A link from a skill to a document outside its source directory is a repository
link. No delivery route makes it readable, and the runner does not check it.
Normative text never depends on such a link.

A pack move changes the namespace of a skill, which is why the mandate removed
its fixed alias. An alias in pack text would be wrong after a later move, a
rename or an installation under another name. Under directory delivery a
qualified name is still only a name request, so the alias gains nothing there.

The kinds that stay in core open with the bare-name text. Those openings are
the `combine-research` opening below, changed only in the kind's name.
`review-planning` and `integrate-review-planning` keep their family read after
the load sentence. Core's citations of craft skills also use bare names. The
kinds that leave core in a later move still write the alias `grove:grove` in
their openings, because they are older than this rule. Each of them takes the
bare-name opening in its own move.

Conformance reads no alias.
`crates/grove/tests/plugin_fallback.rs` classifies each `<word>:<word>` token
in core's markdown. It accepts `grove:grove` only in the opening of a kind that
has not moved yet.

Rule 3 keeps the meaning of core's text. Each core kind loads the `grove`
skill and then names a spine resource, such as `references/review.md`. Under
rule 3, that path resolves in the spine, as it does today. A kind that moves to
another pack still loads `grove` and names the spine resource. A moved
`review-design` names `references/review.md`, which is then an external
resource of its pack.

Rule 5 follows from the reworked
[dependency decision](../adr/a-skill-states-what-binds-without-its-dependencies.md).
Inside one pack, the loaded skill ships with the loading skill and cannot be
absent. Across packs, an installation can omit the other pack. The launch
prompt already defines the outcome of missing guidance for the kind skill. The
sentence extends that outcome to the skills that the kind loads.

The moved kinds change only their opening imperative. `research-a` and
`research-b` open as follows. Each keeps its own last paragraph, which names
its half:

```markdown
**Load the `grove` skill now.** Then load the `surveying-literature-and-prior-art` skill. These
are bare skill names. If your harness requires a plugin namespace, use the
namespace under which each skill is actually installed. Do not assume one. If
you cannot find or read a skill named here, follow the launch prompt's rule for
a missing kind skill.

`research-a` and `research-b` are one family with one procedure, and the
`surveying-literature-and-prior-art` skill is it: the goal, what the survey owes, what the pair
owes each other, and which output path each half writes. This skill states none
of it a second time. Everything else — the constraints, the bootstrap, and the
execute, decompose, retire and commit procedures — is the spine's.
```

`combine-research` opens as follows. The rest of its body stays:

```markdown
**Load the `grove` skill now.** It is the shared spine and holds everything
this kind does not own: the constraints, the bootstrap, and the execute,
decompose, retire and commit procedures. `grove` is the bare skill name. If your
harness requires a plugin namespace, use the namespace under which `grove` is
actually installed. Do not assume one. If you cannot find or read the `grove`
skill, follow the launch prompt's rule for a missing kind skill. What follows is
`combine-research`'s, and is stated nowhere else.
```

### Rule placement

This session reworks three decision records:

- [Every normative rule has one owner](../adr/corpus-rules-have-one-owner.md).
  Rule 2 now files a family's rule in the family file of the pack that ships
  every kind of the family. In core that file is in the spine's `references/`.
  In an external pack it is the pack's family skill. When the family's kinds
  ship in several packs, the file is in the spine's `references/`. An edge to a
  family skill is a directed load by name.
- [A skill states what binds when its dependencies are absent](../adr/a-skill-states-what-binds-without-its-dependencies.md).
  A directed load is a required dependency, not a citation. Across packs, the
  pack declares that dependency to each route, and the loading text states the
  outcome of its absence.
- [A behavioural rule is covered by asserting its delivery](../adr/behavioural-coverage-asserts-delivery.md).
  The composed loaded path follows directed loads across the supplied packs.

The new rule is true before the move and after it. Before the move, the
research kinds ship in core, so their family file is in the spine.

The review and integration families will ship in several packs. Core keeps
`review-planning` and `integrate-review-planning`. Later moves put the other
members in RequirementsSkills, DesignSkills and EngineeringSkills. Their family
files, `references/review.md` and `references/integrate-review.md`, therefore
stay in the spine. The spine is the one skill that every member loads already,
so the branch adds no dependency.

Such a family has these consequences:

- Its rows stay in core's manifest. Their load sets `static(review-*)` and
  `static(integrate-review-*)` bind the matching kinds of the run. Core alone
  checks core's members, and the aggregate checks each supplied member.
- A change of its procedure is a change of core, and a pack cannot check those
  rows alone. The placement record accepts that cost for such a family.
- A member in another pack reaches the file as an
  [external resource](#what-a-pack-checks-alone).

A move changes the moved files, their rows in the manifests and every reference
to them in one change. It copies no family procedure and changes no charter.

grove-research-removal-k158 makes these changes, because they describe the
moved state:

- **The spine's family-file list.** The spine's `SKILL.md` lists the family
  files that the spine carries: `review.md`, `integrate-review.md` and
  `editorial.md`. It drops `research.md`. It names no family skill, because a
  rule of one family has the class `none` in the condition register. The list
  states no count of its files, so a later move changes only the list.
- **The fatness rule of `skills/looper/README.md`.** A rule that one family
  owns is one file. When one pack ships every kind of the family, the file is
  in that pack. In core it is a file in the spine's `references/`. In an
  external pack it is the pack's family skill. Otherwise the file is in the
  spine's `references/`. Each member's skill directs a load of the skill that
  holds it. The lists of fat and thin kinds name only core's kinds, and the
  inventory names the family files that the spine carries.
- **The glossary entry "Family reference file".** The entry states that the
  file lives in the pack that ships every kind of the family. A family whose
  kinds ship in several packs keeps its file in the spine. In core it names the
  spine's `review.md`, `integrate-review.md` and `editorial.md`. In
  ResearchSkills it names the family skill `surveying-literature-and-prior-art`. The spine's
  `SKILL.md` lists only the spine's own family files.
- **The glossary entry "Spine skill / kind skill".** It gains the family skill
  as a third species. A family skill is not a kind, because its name has no
  `grove-` prefix.
- **The `grove` plugin descriptions.** The manifest and the marketplace entry
  of the `grove` plugin drop "research" from their list of family files.

The rules that name research labels in core stay in core.
`references/execute.md` states the review allowance of each kind, and
`references/decompose.md` states when a design or planning session cuts a
research pair. Neither rule binds only the research family, so the placement
function keeps both in the spine.

### The kind table

`task-format.md` stops counting the whole set of kinds. Kinds ship in several
packs, and a kind exists if and only if its skill is installed. A count in core
would claim facts about other repositories that core's tests cannot read.

grove-research-removal-k158 makes these changes:

- The heading "The twenty-three kinds" becomes "The kinds".
- The table keeps every row and gains a last column, "pack". Core's rows name
  `grove`. The research row names `ResearchSkills`.
- The sentence that adds the rows up to "twenty-three" goes. A sentence states
  that the methodology's kinds ship in several packs, so the page keeps no
  count.
- A kind skill reaches its family's file where rule 2 of the placement record
  puts it. That is the family's pack, or the spine for a family across packs.

`the_guidance_counts_the_kind_set_correctly` becomes a check in two parts. Each
core `grove-<kind>` skill has a table row whose pack is `grove`. Each label in
such a row has a core skill. The check also keeps its sweep for a phrase that
counts the whole set, now for every cardinal.

No mechanical check covers the external rows. A pack that adds or removes a
kind must change core's table by hand. The research row names
`ResearchSkills`, and the pack's README lists its kinds. The design accepts
that gap.

A bounded check would keep kinds open. For each supplied pack that the table
names, the aggregate could compare the pack's kinds with its rows. It could
accept each kind of a pack that the table does not name. That check needs a map
from the table's pack names to the supplied source directories, and the runner
takes no such input. The design does not add that input for one row. Reopen
this decision when a session finds that a pack's kinds and its table rows
disagree.

### Conformance

#### Inputs

The runner `skills/scripts/conformance.sh` keeps its current arguments and adds
three:

| Argument | Meaning |
| --- | --- |
| `--pack <dir>` | Adds an external pack. `<dir>` is its source directory, which holds `skills/` or `craft/`, and `conformance/rules.tsv`. Repeat it for each pack |
| `--general <dir>` | Names a general folder. Repeat it for each folder. The named folders replace the default set |
| `--alone` | Checks exactly one `--pack` or `--general` folder without core. The runner then reads neither core's skills nor core's manifest |

A run that reads core supplies the general folders, because core's kinds load
their skills. Without `--general`, the shipped core comes with the shipped
communication, process and engineering folders. A core that `--skills` names
is a fixture, and it comes with the folders that `--general` names alone.
The shipped folders would mix two skill sets with it. A manifest that
`--rules` names does not make a fixture. The run still reads the shipped
core, so it supplies the shipped folders.

Without `--pack`, the runner checks the run of core: core and the general
folders. A directed load in core that none of them answers fails.

With `--pack` and without `--alone`, it checks the aggregate of the run of core and
each named pack. The runner reads a `--pack` that is a general folder of the
run once, as a general folder. So `check:packs` can name the communication
and engineering folders as members. The runner compares folders by their
physical path, so a symbolic link to a folder names that folder. A copy at
another path is a second folder, and its skills are duplicates. `--skills` and `--rules` keep their meaning
for core, and the runner refuses them with `--alone`.

The runner reads the craft directory of a general folder only. Each general
skill is an entry point, as a kind is. Its own `SKILL.md` is the first file
of its loaded path.

An optional `conformance/removed-paraphrases.tsv` beside a pack's manifest
lists the retired paraphrases of that pack's rules.

#### What a pack checks alone

A run with `--alone` checks only what the pack's own files decide:

- Each row of the pack's manifest names an owner inside the pack, and the owner
  file exists.
- Each pinned phrase of the pack's rows has its owner as its only site among
  the pack's files.
- Each behavioural row of the pack is on the loaded path of each pack kind that
  it binds. The path follows directed loads inside the pack only.
- Each skill-relative path in the pack resolves among the pack's skills, or the
  runner lists it as an external resource, as below.
- Each sibling path resolves in a skill of the pack. A sibling path is never an
  external resource, because rule 4 confines it to its own pack.
- Each directed load names a skill of the pack, or the runner lists it as an
  external edge. An external edge is not a failure in this mode.

The runner resolves a skill-relative path in the order of rule 3. It tries the
referring skill, and then each loaded skill in the order of the loads. When it
reaches a loaded skill that the pack does not ship, it stops. It then lists the
path as an external resource, with the name of that skill. An external resource
is not a failure in this mode. The aggregate resolves it.

A path that resolves in no tried skill is a missing file, and it fails. That is
the result for a pack-local resource that is absent, in a file that loads only
skills of its own pack.

A pack alone therefore passes without core's content. It needs core only for
the runner.

A general folder alone also checks the entry half of each behavioural row
that a general skill owns. The owner file is on the loaded path of that
general skill.

The run checks the Grove half only for the kinds that the folder ships. The
run lists a row as not checked when its predicate can bind
a kind of another folder. It counts such a row apart from the delivered rows.
The run still checks each kind of that row that the folder ships, and it
counts none of those checks as delivered.
Only `static({a,b})` lists its kinds. So the run checks the whole Grove half
of a row only when the row lists its kinds and the folder ships each of them.

#### What the aggregate checks

The aggregate is the union of the skills of core and of each supplied pack:

- No two packs ship skills of the same name.
- Each directed load names a skill of some supplied pack.
- Each skill-relative path resolves by the rules above, across packs. Each
  external resource of an alone run therefore resolves, or it fails here as a
  missing file.
- A loaded path holds skill-qualified files, such as `grove/SKILL.md` and
  `surveying-literature-and-prior-art/SKILL.md`. Its first file is the kind's own `SKILL.md`.
  It follows directed loads, skill-relative paths and sibling paths across
  packs. The spine is on a kind's path only because the kind loads it.
- Each row of each manifest names an owner in its own pack, and the owner file
  exists. No two manifests hold a row with one rule ID.
- Each pinned phrase has its owner as its only site among the files of all
  supplied packs. The spine's `SKILL.md` states no row's phrase.
- Each behavioural row is on the path of each kind that it binds, in any pack.
  `static(all)` binds every kind of the aggregate.
- Each behavioural row that a general skill owns is on that general skill's
  loaded path. A trigger predicate of such a row that binds no kind fails,
  because no Grove kind reaches the rule. It does not count as unbound.
- A predicate of such a row can list only kinds that no supplied pack ships,
  such as `static({requirements,design})` in the run of core. The run then
  lists the row's Grove half as not checked, as an alone run does. An
  aggregate that supplies one of those kinds checks it.
- The retired paraphrases of every pack are absent from every pack.

The runner reads directories and runs no VCS command. The task that supplies a
pack checks its revision, as [The checker without a copy](#the-checker-without-a-copy)
states.

#### Manifest changes

pack-conformance-runner-k156 and grove-research-removal-k158 make these
changes:

- A row whose owner file is absent fails. The class "pending" was an aid for
  the migration, and its count is zero. Without this rule, a row left in core
  after its owner moved would pass in silence.
- `static(23)` becomes `static(all)`. The runner drops the unused `static(22)`.
- `static({a,b})` accepts a list of kinds, separated by commas.
- The runner keeps no named set for the family of an external pack. The named
  set `research` goes with its rows. `editorial` becomes an explicit list when
  its family moves.
- The prefix sets `review-*` and `integrate-review-*` stay. Each binds the
  kinds of the run whose labels match it, in any supplied pack.
- The eight rows that the moving files own move to
  `plugins/research/conformance/rules.tsv`. The six rows of `research.md` take
  the owner `surveying-literature-and-prior-art/SKILL.md` and the load `static({research-a,research-b})`.
  The two rows of `combine-research` keep their owner and their load.

#### The checker without a copy

No pack copies Grove's runner. Since the second merge stage, the runner,
Grove's core skills and every domain pack are in the Ravel repository. The
runner is the shared tool `skills/scripts/conformance.sh`. Core is the skill
folder `skills/looper`, and each domain pack is a skill folder beside it. So a
check reads one working tree, and it needs no checkout and no network.

The reusable tasks of a pack are these:

| Task | Effect |
| --- | --- |
| `check:conformance` | Runs `../scripts/conformance.sh --pack plugins/research --alone` from the pack's folder, then the same runner with `--pack plugins/research` for the aggregate |
| `check` | Runs every check of the pack |

The root `check` of the Ravel repository runs the `check` of each skill
folder in that folder. A change of the runner or of core therefore reaches
the check of every pack at once. The root task `check:pack-form` checks the
one skill form of every pack, through a development build of Ravel. The form
has no plugin manifest, so no pack has a `check:plugin` task.

Grove checks the other direction. Grove's record `plugins/packs.json` names
the domain packs that Grove's formula carries. Each member is keyed by the
pack's source ID and holds `path`, the pack's source directory relative to
the root of the Ravel repository. A Grove task `check:packs` reads each
member. It runs the pack alone and the aggregate with core.

`scripts/check.sh` runs `task check:packs` as a principal check. A member
whose directory does not exist fails that task. The release copies each
source directory from the same tree, as
[The pack record and the release](codex-skill-provisioning.md#the-pack-record-and-the-release)
states.

The record names the five domain packs only. TestAnyware and PersonalSkills
ship craft skills in formulae of their own, and their own `task check` is
their check. The directory-only check of a source without a kind skill
therefore leaves `check:packs`. Each run of `check:packs` reads core, so the
runner supplies the three general folders to it. The process folder is not a
member, and every aggregate run of `check:packs` still checks it.

A change that breaks a pack lands in one commit, which changes core and the
pack together. The root check reads both in that commit. The separate
repositories needed expand and contract steps across two records, and one
repository needs none.

This workstream reaches `main` only in finish. Its Grove line therefore goes to
Grove's public remote as the bookmark `gh-issue-25`. Order 2 of the
[owner cutover contract](owner-skill-delivery.md#cutover-contract) publishes
the same line for the `grove-core` candidate, and the research move publishes
it earlier. The session that records a Grove commit in a pack pushes the line
through jj first. Then it publishes the pack commit. Each push moves the
bookmark forward to a descendant.

Finish rebases the line onto `main`. When `main` has moved, the rebase gives the
line new commit IDs. The remote bookmark then holds the recorded commits alone.
Finish pushes only `main` and the release tag, so the remote bookmark stays
where the last push put it. Nobody moves or removes the remote `gh-issue-25`
while a published pack commit records a commit that only that bookmark holds. A
pack moves its record to a released Grove commit with its next change, by the
expand and contract steps above.

#### Controls that must fail

`conformance.test.sh` proves each control with a fixture external pack, not
with the real research pack. Each control must be seen to fail:

| Control | Mode | Expected failure |
| --- | --- | --- |
| A pack skill that loads only skills of its own pack names a resource that the pack does not ship | Alone and aggregate | A missing file |
| A pack skill loads `grove` and names a resource that core does not ship | Aggregate | A missing file. The same pack alone lists an external resource |
| A family member no longer loads its family skill | Alone and aggregate | The family's rows are off that member's path |
| A pack kind no longer loads `grove` | Aggregate | The core rows of `static(all)` are off that kind's path |
| A directed load names a skill that no supplied pack ships | Aggregate | An unresolved load. The same pack alone lists an external edge |
| The fixture's fenced example of a directed load loses its fence | Aggregate | An unresolved load |
| A pack file states a pinned phrase of core | Aggregate | Two owners |
| A core file states a pinned phrase of the pack | Aggregate | Two owners |
| Two packs ship skills of one name | Aggregate | A duplicate skill |
| Two manifests hold one rule ID | Aggregate | A duplicate row |
| A manifest row names an absent owner, or an owner in another pack | Alone and aggregate | An unshipped owner |
| A Grove kind no longer loads a general skill that a row binds it to | Run of core | The row is off that kind's path |
| A general skill's `SKILL.md` no longer reaches the owner of its row | General folder alone | The owner is off the general skill's loaded path |
| A kind of the folder no longer loads the general skill of a row whose Grove half is not checked | General folder alone | The row is off that kind's path |
| A run of core lacks one of its general folders | Run of core | An unresolved load |
| A general row's trigger predicate binds no kind | Run of core | A general row that binds no kind. The same folder alone lists its Grove half as not checked |
| A general row lists only a kind that no folder of the run ships | Run of core | No failure. The run lists the row's Grove half as not checked |
| A sibling path from a general skill names a kind skill of its folder | General folder alone | A missing file |

The general controls use fixture general folders. The spine loads general
skills of the communication, process and engineering folders, so each core
fixture also gets a fixture folder with copies of them. They are
`communicating-clearly`, `asking-a-person-to-decide`, `drawing-figures` and
`writing-documents` from the communication folder. They are also
`recording-decisions`, `writing-specs` and `maintaining-the-glossary` from the
process folder. From the engineering folder, they are
`maintaining-a-taskfile`, `checking-a-repository-wide-claim`,
`taking-a-measurement` and `supervising-delegated-work`.

The folder also holds `writing-in-controlled-english`, because
`asking-a-person-to-decide` names its file on decision requests. The
folder's manifest takes the rows of those skills from the three manifests
that can bind a kind of the fixture.

Two clean readings rule out a runner that always fails. The fixture aggregate
passes, and the run of core over the shipped skills passes.

The fixture pack also proves the edge form and the external resource. These
facts hold in its clean readings:

- One member opens with the research kinds' exact text, so "Then load the
  `surveying-literature-and-prior-art` skill" gives an edge.
- One member loads `grove` and names `references/review.md`, a resource of
  core. Alone, the run lists that path as an external resource and passes. The
  aggregate resolves it in the spine.
- A fenced example names a skill that no supplied pack ships, and it gives no
  edge.

These rules bind every fixture of `conformance.test.sh`:

- A fixture ships the owner of each row in each manifest that its run reads. It
  copies all of core, or it reads a manifest of only the rows whose owners it
  ships. The current fixtures copy the spine and some kinds, and they read
  core's whole manifest. pack-conformance-runner-k156 changes them before an
  absent owner fails.
- Each control first reads its fixture clean. Then it makes its one mutation.
- A clean reading asserts the exit status 0. A dirty reading asserts a nonzero
  exit status and the intended diagnostic. A runner that prints the diagnostic
  and exits 0 therefore fails the control.
- The current behavioural cases stay, on the changed fixtures.

### Provenance and licences

- **Licence.** ResearchSkills uses Apache-2.0, the licence of Grove. The moved
  text is Grove's, and the author keeps one licence for it. The repository root
  holds the full `LICENSE`. The plugin manifest sets `"license": "Apache-2.0"`,
  so the delivered source directory names its licence.
- **`LICENSES/`.** ResearchSkills has none. The moved files hold no passage
  adapted from a third party. A later adapted passage adds `LICENSES/` inside
  its own skill, as `grove-impl` does in EngineeringSkills.
- **History.** The moved files keep no Git history in the pack. Grove keeps
  their whole history, across their earlier paths under `content/`. A filtered
  copy would rewrite every commit ID and carry commits that describe unrelated
  Grove work. The pack's first commit and its README name the Grove commit and
  the four source paths.

### Distribution

`homebrew-delivery-design-k216` replaced native distribution with Homebrew
installation and Ravel delivery. The
[delivery decision](../adr/homebrew-installs-skills-and-ravel-delivers-them.md)
states why. A pack reaches a session by this route:

- **Grove's record.** `plugins/packs.json` names the pack's public URL, its
  source directory and the commit that `check:packs` accepts. For research:

  ```json
  {
    "research": {
      "url": "https://github.com/Linkuistics/ResearchSkills.git",
      "path": "plugins/research",
      "sha": "<published ResearchSkills commit>"
    }
  }
  ```

- **Grove's formula.** Grove's archive holds a copy of the source directory at
  that commit in `share/ravel/skills/research/`. The formula moves it into
  `libexec/skill-sources/research/` and creates a relative directory symlink
  at the archive's former path. Homebrew links that entry into
  Ravel's default skill directory, `$(brew --prefix)/share/ravel/skills/`.
  [The keg layout](codex-skill-provisioning.md#the-keg-layout) states the
  layout.
- **Ravel.** Ravel 2.0.0 reads the source from its default skill directory,
  with no settings. An explicit record can name the same path:

  ```json
  { "id": "research", "type": "local", "path": "/opt/homebrew/share/ravel/skills/research", "roots": ["skills"] }
  ```

  The pack adds no mandatory file. Grove's mandate names the kind skill, and
  the kind skill loads the rest.
- **The dependency on core.** Grove's keg carries core beside each pack, so a
  kind's directed load of `grove` resolves through the `grove-core` source
  beside it. A pack manifest's `dependencies` no longer reaches any route.
- **The manifest.** The research manifest keeps `name`, `description`,
  `author`, `repository`, `license`, `dependencies` and `keywords`, with no
  `version`. No route installs it. `claude plugin validate` still checks it,
  and a later provider can read it.
- **The hook adapters.** A pack with hooks ships them inside its source
  directory. Grove's keg holds the marketplace files that name them, as
  [Hook adapters](codex-skill-provisioning.md#hook-adapters) states. The
  research pack has no hooks.

No remote marketplace lists a pack, and no installer links a pack's skills.
Grove's `.claude-plugin/marketplace.json` lists the packs until finish moves
`main`, and then lists none, as
[The retired marketplace](codex-skill-provisioning.md#the-retired-marketplace)
states.

The research move used native distribution. The rest of this section records
that route as the move proved it. No later work uses it.

- **The Claude Code marketplace.** Until homebrew-skill-delivery-k215, Grove's
  `.claude-plugin/marketplace.json` lists the plugin with this entry:

  ```json
  {
    "name": "research",
    "source": {
      "source": "git-subdir",
      "url": "https://github.com/Linkuistics/ResearchSkills.git",
      "path": "plugins/research",
      "sha": "<published ResearchSkills commit>"
    },
    "description": "Grove's research kinds: the research-a and research-b survey pair, their shared procedure, and the combine step."
  }
  ```

  A `git-subdir` source names one subdirectory of another repository. A
  `github` source takes no path, so it cannot name `plugins/research`. The
  entry name equals the manifest name, as the marketplace documentation
  directs.
  The `sha` gives native users the commit that Grove's aggregate check
  accepted.
- **The dependency on core.** The research manifest declares
  `"dependencies": ["grove"]`. A bare name resolves in the marketplace that
  lists the plugin, and an installation also installs a missing dependency. A
  native user therefore receives the spine with the research kinds. A user who
  takes core from Ravel and research natively also receives a native spine.
- **The manual installer.** `plugins/install.sh` gains `--pack <plugin-dir>`,
  which can repeat. It scans a named plugin directory as it scans a bundled
  plugin, with the same eligibility and the same workspace guard. Link
  reconciliation covers each plugin that the run scans. A run without
  `--pack plugins/research` leaves the research links unchanged. The pack ships
  no installer. Its README gave the command
  `<grove checkout>/plugins/install.sh --pack <research checkout>/plugins/research`.
  `manual-installer-removal-k236` removed the installer and its `--pack`
  option.
- **The Codex marketplace.** The research pack needs none, because it has no
  hooks.

The marketplace that the owner's Claude Code follows tracks Grove's `main`.
The owner's registration stays frozen from cutover order 6 until purge, so no
listing change reaches it.

### Checkout boundary

In any checkout of ResearchSkills, the source directory is `plugins/research`
and the roots are `["skills"]`. The path does not depend on the tool that made
the checkout.

A checkout or a keg source is accepted by its `resourceDigest`, as
[The keg layout](codex-skill-provisioning.md#the-keg-layout) states. A keg
source has the digest of a clean plain checkout of the same commit. `ravel skills resolve --json` gives it for a clean checkout of the
accepted commit. The digest covers `plugins/research` only. An edit of the
README, the Taskfile or the licence text therefore leaves it unchanged, and an
edit inside the source directory changes it.

Each accepted checkout also records the Git tree ID of the source directory,
from `git rev-parse <commit>:plugins/research`. The tree ID identifies the
committed files. The digest identifies the captured files. An equal tree ID
never admits a different digest.

### Proof shape

A source record of a trial case keeps `id`, `plugin` and `roots`. It gains an
optional `external` object:

```json
{
  "id": "research",
  "plugin": "plugins/research",
  "roots": ["skills"],
  "external": {
    "repository": "https://github.com/Linkuistics/ResearchSkills.git",
    "commit": "<40 hexadecimal digits>"
  }
}
```

With `external`, `plugin` names the source directory inside that repository's
checkout. The runner makes a plain Git checkout of `commit` under the trial's
`sources/`, with the isolated Git configuration of the research recipes. It
refuses before any launch when the commit is unknown, when `HEAD` differs or
when the checkout is not clean. `moveAway` works on an external source.

The record of each run names these facts for an external source:

- The repository and the commit.
- The checkout path.
- The Git tree ID of the source directory.
- The `resourceDigest` of the source.

A run option `--working-copy <id>=<dir>` replaces the checkout of one source
with a working copy. The record then names the working copy's path, its Jujutsu
change and commit, and whether the working-copy change is empty. One case
therefore serves the checkout proof and the working-copy proof.

## Test seams

- **The runner.** `conformance.test.sh` proves each
  [control](#controls-that-must-fail) with a fixture pack, and the run of core
  over the shipped skills keeps its result.
- **The pack.** `task check` passes from a clean checkout of the published
  ResearchSkills commit, with its committed public `GROVE_REPOSITORY`.
- **Grove.** `bash scripts/check.sh` passes, with `task check:packs` over each
  member of Grove's record. It checks each pack alone and in the aggregate
  with core.
- **Installation.** The archive manifest, `task release:smoke` and
  `task release:formula:test` show each pack in the keg at its recorded
  commit, with its executable bits. The
  [delivery specification](codex-skill-provisioning.md#test-seams) owns these
  seams.
- **The kind table.** The renamed test passes, and a deliberate count of the
  whole set fails it.
- **Directory delivery.** research-directory-trials-k160 runs the research
  cases in both harnesses, from a plain checkout and from the working copy.

## Proven facts

external-pack-proof-k162 recorded these facts after the research move. Later
pack moves read them before the work of repository-moves-k5. The
[Research pack audit](../common-loading-acceptance-record.md#research-pack-audit)
holds the verdict of each criterion of external-research-pack-k4 and the
check runs of this section.

### Subjects

| Fact | Value |
| --- | --- |
| The published ResearchSkills commit | `1c18a90945a0b2ac4086bfe6f2ba90066fcf4bcc`, the public `main` of `https://github.com/Linkuistics/ResearchSkills.git`. It records the removal commit. Its parent `dc3a4812db3b0dbfef42c8cd6a0aa291e43dd545` is the first pack commit, and Grove's marketplace pins it. Both commits are on the public remote |
| The tree ID and `resourceDigest` of `plugins/research` at that commit | Tree `79dc2a530cd2d30cd088073423437bb18d61b401`, the same at both pack commits. `resourceDigest` `7fb3d473f66feafb49afd8846fd94cf3e1fb7b01c584d4ad5f0e54814a8b3fdb`, from a clean checkout and from the working copy |
| The Grove commit with no research files | `57414e00cd876a9c0e1f8021786384ba7e368580`, the removal commit of grove-research-removal-k158. Its `skills/looper/plugins/looper` has the `resourceDigest` `ea34f8afb116560d853f7fdf6caf2c8becaff40a3b196c2e5d7af3843a374f91` |
| The Grove commit in ResearchSkills' `GROVE_COMMIT`, and the remote bookmark that holds it | `57414e00cd876a9c0e1f8021786384ba7e368580`. Grove's public remote holds it under the bookmark `gh-issue-25`, which is at its descendant `2328c7f0d45a` |
| The Ravel 2.0 build of the trials and of the check | The line `skill-directory-delivery` at the output commit `71f70fcd3f92`, build commit `d324668b86ca`. The build identity is `a4f55d04b2d19a9948f2bcdcb3f305ee20ae80fae7f9011ec878f117d98e6519`. The `bin/ravel` SHA-256 is `26b487afb957c233848e8e360e29c73539a33ba89fc3444b26ad13a2eb4bf0a3`, the value of `scripts/harness-trials/builds.json`. The build reports the version string 1.1.0, so its digest identifies it |
| The native spelling observed in Claude Code | `research:grove-research-a` for the kind, `research:research-family` for the family skill and `grove:grove` for the spine. Claude Code 2.1.318 listed each research skill as `research:<name>` and no bare `grove-research-a` |
| The trial records of both harnesses | [Research directory trials](../common-loading-acceptance-record.md#research-directory-trials), in Claude Code and Codex, from a plain checkout and from the working copy. [Research native namespace](../common-loading-acceptance-record.md#research-native-namespace), in Claude Code |
| The reusable tooling | [Reusable pack tooling](#reusable-pack-tooling) |
| Each difference between this contract and the proven state | [Differences from the decisions](#differences-from-the-decisions) |

### The proven boundaries

- **Layout.** The pack's tracked files are `.gitignore`, `LICENSE`,
  `README.md`, `Taskfile.yml` and six files under `plugins/research`: the
  manifest, `conformance/rules.tsv` and the four `SKILL.md` files of
  [Layout](#layout). The checks wrote only `.cache/`, which Git ignores, and
  each checkout was clean after its run.
- **Checkout boundary.** In any checkout of ResearchSkills, the source
  directory is `plugins/research` and the Ravel roots are `["skills"]`. The
  plain Git checkouts of the trial runner and of external-pack-proof-k162,
  and the jj working copy, gave the same `resourceDigest`. An edit outside `plugins/research` left the tree ID
  unchanged: the second pack commit changed only the Taskfile and the README.
- **Resource references.** The kinds name `grove` and `research-family` by
  bare names. The pack alone lists 3 external edges, the loads of `grove`,
  and 0 external resources. In both harnesses the agent read the spine, the
  kind skill and `research-family` before it acted. A delegate read
  `grove-research-a` from the retained research directory in each harness.
- **Conformance boundary.** The pack alone checks 14 loaded paths, 0
  single-source rows and 8 rows with no pinned wording. Core alone at the
  removal commit checks 116 single-source rows, 2424 loaded paths and 64
  unpinned rows. The aggregate checks 116, 2783 and 72, the counts of core
  before the move.
- **Refusals.** A moved checkout and a missing root each refused as
  `skill_source_missing` before any harness launched, and the restored
  resolution resolved. A launch without a network resolved the same
  directories.

### Reusable pack tooling

| Tool | Where | Use |
| --- | --- | --- |
| The conformance runner | `skills/scripts/conformance.sh --pack <source directory> [--alone]` in a Grove checkout | `--alone` checks one pack. Without it, the run checks core with each named pack. `--pack` repeats |
| The pack's tasks | `grove:checkout`, `check:conformance`, `check:plugin` and `check` in ResearchSkills' `Taskfile.yml`, with the variables `GROVE_REPOSITORY` and `GROVE_COMMIT` | A later pack copies these tasks and changes the source directory |
| Grove's pack tasks | `check:packs`, which runs `scripts/check-packs.sh`, and its controls `scripts/check-packs.test.sh`. `check:skills` and `scripts/check.sh` run both | The script reads each `git-subdir` entry of the marketplace and checks it alone and in the aggregate. `--marketplace` and `--cache` let a test supply fixtures |
| The plugin manifest | `plugins/research/.claude-plugin/plugin.json`: `name`, `description`, `author`, `repository`, `license` `Apache-2.0`, `dependencies` `["grove"]` and `keywords`, with no `version` | `claude plugin validate` passes it with two warnings, no `version` and no icon |
| The marketplace entry | The `git-subdir` entry of [Distribution](#distribution) in `.claude-plugin/marketplace.json`, with `sha` `dc3a4812db3b` | `/plugin install research@linkuistics` also installed `grove` as a dependency |
| The trial-runner fields | In `scripts/harness_trial.py`: a source's `external` object with `repository` and `commit`, the run option `--working-copy <id>=<dir>` (`WORKING_COPY` of `trial:claude` and `trial:codex`), `moveAway`, `moveRoot`, the Claude Code field `nativePlugins`, and the check fields `requires` and `absent` | [The runner](../common-loading-acceptance-record.md#the-runner) owns each field. The cases `research-discovery`, `research-delegate`, `research-source-missing`, `research-root-missing` and `research-native-namespace` are the models for a later pack |

### Differences from the decisions

Each difference below adds to a decision or limits it. None of them changes a
decision of this contract.

- **Two more runner fields.** [Proof shape](#proof-shape) names `external` and
  `--working-copy`. The proof also needed `moveRoot`, which moves one root of
  a source for the missing-root refusal. It also needed `nativePlugins`, which
  installs plugins from the marketplace for the native proof. The runner
  also refuses a commit with no directory at `plugin`, and a continuation case
  refuses an external source.
- **The installer refused a shared skill name.** `install.sh --pack` refused a
  skill name that two scanned plugins shipped, before any link changed. The
  workspace guard covered each pack's checkout, two levels above the plugin
  directory. `manual-installer-removal-k236` removed the installer.
- **The kind table feeds the label tests.** No check compares a pack's kinds
  with its rows in the table, as [The kind table](#the-kind-table) accepts.
  Grove's tests take the labels of the external rows for the environment
  scrub and the label round trips. A malformed label in the research row
  therefore fails a test.
- **A local marketplace loads core in place.** In the native proof, the
  marketplace came from a Grove checkout. Claude Code loaded `grove` from that
  checkout and `research` from its cache, through the `git-subdir` source. A
  marketplace from GitHub puts both in the cache. The owner's marketplace
  follows `main`, which does not list `research` before finish.
- **The marketplace pins the first pack commit.** Grove pins `dc3a4812db3b`,
  as [The checker without a copy](#the-checker-without-a-copy) directs, and
  the public `main` is `1c18a90945a0`. Both commits have the tree
  `79dc2a530cd2`, so a native user and a directory user receive the same
  bytes. The installed version string is `dc3a4812db3b-07869d54`.
- **The delegate read had a name.** The Claude Code parent named both research
  skills in its delegate prompt. The run proves reachability from a delegate,
  not discovery by a delegate. Codex encrypts that prompt.

### Evidence before repository-moves-k5

repository-moves-k5 requires this evidence. Each item names its commit or
build:

| Evidence | Commit or build | Record |
| --- | --- | --- |
| A published ResearchSkills commit whose checks pass from a clean checkout, with the public `GROVE_REPOSITORY` and no override | `1c18a90945a0`, with `GROVE_COMMIT` `57414e00cd87` under the remote bookmark `gh-issue-25` | The [audit](../common-loading-acceptance-record.md#research-pack-audit) |
| A Grove commit with no research files, on which core and aggregate conformance and `bash scripts/check.sh` pass with the Ravel 2.0 build | `57414e00cd87`, and the line head `f26e93064c73` | grove-research-removal-k158 and the [audit](../common-loading-acceptance-record.md#research-pack-audit) |
| Directory delivery in Claude Code and Codex from a plain checkout and from the working copy, with a delegate read and both refusals | Runner `8a93002fe9f1`, Grove build `57414e00cd87`, Ravel `a4f55d04b2d1…` | [Research directory trials](../common-loading-acceptance-record.md#research-directory-trials) |
| A native Claude Code record under the plugin's namespace | Marketplace `57414e00cd87`, `research` `dc3a4812db3b`, Ravel `a4f55d04b2d1…` | [Research native namespace](../common-loading-acceptance-record.md#research-native-namespace) |
| This contract with its proven facts and its reusable tooling | The commit that adds this section | [Reusable pack tooling](#reusable-pack-tooling) |

## Pack membership

The sibling specification [pack membership](pack-membership.md) settles the
membership questions of the remaining moves. It keeps the ADR and spec formats
in the spine. It gives the always-on hooks to WritingSkills. It states where
Grove's assets of moving craft skills go. It also states how Grove's tests and
trial cases treat a moving kind, and which proofs each move owes. It changes no
decision of this contract, and each of its decisions names the move that
applies it.

## Out of scope

- **The other pack moves.** repository-moves-k5 plans them from this contract
  and its proven facts.
- **A marketplace for the packs.** skill-marketplace-decision-k201 removed
  native distribution. homebrew-skill-delivery-k215 delivers Homebrew
  installation in its place.
- **Checks of other craft skills.** The methodology's conformance covers the
  kind directories and the craft directories of the three general folders.
  The craft skills of any other pack keep the checks of their own folder or
  repository.
- **The editorial family.** This contract kept it in the spine. Its move to
  WritingSkills follows `docs/specs/pack-membership.md`.
- **A kind registry.** Neither executable reads a pack to admit a kind. The
  conformance checks read content only.
- **Simpler review and integration.** That work is
  [issue #27](https://github.com/Linkuistics/grove/issues/27).
