# grove-design: intended semantics

This record states what the skill `grove-design` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is a
session of Grove's `design` kind. Outside Grove, the agent is any session
that reads the skill's visual design guide through `discussing-designs-with-diagrams`.
A review compares each cleanup of the skill with this record. A change that
would make the record false is substantive, and the owner decides it.

The skill has three files. `SKILL.md` is the skill of the kind.
`references/visual-design-discussion.md` is the visual design guide, and this
record calls it "the guide". `assets/diagram-viewer.html` is a static page
that shows a discussion's diagrams in a browser, and this record calls it
"the viewer".

The cleanup `design-kinds-k105` converted `SKILL.md` and the guide by the
writing rules, each as its own change. It did not convert the viewer, because
the viewer is code. It then added openings and explanations, and it replaced
coined words with explicit ones. The section "Names that changed" lists them.
The cleanup changed no rule. Its proposals are in `proposals.md`, in the
section "grove-design".

The owner decided both proposals in the sitting `design-decisions-k106`.
`design-changes-k107` applied both. The description is plain, and the guide
says what a session does with its visual document when no person takes part.

## Sources

- **The original text.** The snapshot commit `0a294100` holds it, at
  `skills/design/plugins/design/skills/grove-design/`. That commit is the
  second merge stage's snapshot of DesignSkills.
- **Changes before this cleanup.** Commit `50056e43` restored the opening of
  the guide from the line of Grove's closed workstream. The opening names the
  inputs of the guide in Grove and outside Grove. Commit `349f5bf8` added the
  load of `drawing-figures` to `SKILL.md`. It also renamed two pointers of the
  guide: `FIGURE-FORMAT.md` became `figure-format.md`, and the toolchain file
  became "the toolchain reference of the `writing-documents` skill".
- **Grove.** The skill came from `plugins/grove/skills/grove-design/` in Grove
  commit `c800d311a541b02237f06b5a9b5ddba4c2993765`. The pack's `README.md`
  names that commit. The opening of the guide came from Grove commit
  `f9ac98cf500`, on the line of the closed workstream.
- **Upstream.** The skill adapts no upstream prose. Its licence notices are
  the pack's.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`. It loads the general skill `drawing-figures` of the
  communication folder. It uses the craft skill `designing-code-structure-and-interfaces` when that
  skill is available. The guide names `figure-format.md` of
  `drawing-figures`, and the toolchain reference of `writing-documents`.

## The loads

The task of this cleanup asks the record to describe the loads of the new
general skills. The rule move of the corpus review put rules into general
skills of the communication and process folders.

- `SKILL.md` loads `drawing-figures` directly, in the same way as `grove`.
  Its rules bind each view of the session.
- The common skill loads `communicating-clearly` and
  `asking-a-person-to-decide` in every session. So a `design` session reaches
  the rules for each text for a person and for each question that asks a
  person to decide. `grove-design` names neither skill.
- The common skill sends a session to `recording-decisions` before it
  considers or changes a decision record. It sends it to `writing-specs` at an
  agreement point and before it changes a spec. It sends it to
  `maintaining-the-glossary` when the meaning of a term settles. `grove-design`
  names none of them. Its cleanup says only that the common skill sends the
  session to the rules for a spec and for a decision record.
- `drawing-figures` sends a session to `writing-documents` before a renderer
  choice that turns on a dated fact. The guide names that skill's toolchain
  reference as the source of its dated facts.

## Purpose and when the skill applies

A `design` session takes settled requirements and establishes *how* to build
them. Its deliverable is a spec, a set of decision records (ADRs), or both.
When it discusses the design with a person, it leads with diagrams.

A session applies the skill when a Grove mandate names it, or when it runs a
`design` session in a Grove working tree. The description in the front matter
says the same. It also says that the session takes settled requirements,
delivers a spec, a set of decision records or both, and leads its discussions
with diagrams. The guide applies also outside Grove, through the skill
`discussing-designs-with-diagrams`.

## What the skill makes the agent do

### Load the skills

- The session loads the `grove` skill first. It uses the bare name, or the
  namespace under which the skill is actually installed. It assumes no
  namespace.
- When it cannot find or read `grove`, it follows the launch prompt's rule
  for a missing kind skill.
- It loads `drawing-figures` in the same way. Its rules bind each view of the
  session.
- It takes from the common skill everything that the kind does not own. That
  is the constraints, the bootstrap, and the procedures to do, split, retire
  and commit a task.

### Deliver the design

- The session establishes how to build what the requirements state. It
  delivers a spec, a set of decision records, or both.
- A `design` session that finds itself cutting implementation leaves has
  moved into the job of a `planning` session. It **should** create a separate
  `planning` leaf instead. The force is "should", not "must".
- When the skill `designing-code-structure-and-interfaces` is available, the session uses it for
  software interfaces, state and test seams. It fits that skill's design
  evidence into the spec or the decision records.
- Grove's artifact requirements stay binding when `designing-code-structure-and-interfaces` is
  absent.

### Lead the discussion with diagrams

- The session uses highly visual documents as the default working surface for
  design discussions.
- It chooses the question and the abstraction level first, and then the
  notation and the renderer.
- It reads the guide for the notations, the browser presentation and the
  consistency of the visual document with the decisions.
- It organises the visual document by topic. It makes the current discussion
  and the changed diagrams visible. It links the exact view that the
  discussion is about.
- A change list can be in a document or in the conversation. In it, each
  changed diagram or prose section has its descriptive stable link and a
  short sentence about its actual change. The guide defines this format.

### What the guide makes the agent do

The guide's rules hold in a `design` session and outside Grove.

- **The working surface.** The agent uses a highly visual document as the
  default surface. It leads with the diagram that makes the current question
  concrete. It explains contracts, trade-offs and open questions in prose. It
  labels proposals and open questions so that they look different from
  agreements, in captions and overview diagrams too.
- **The inputs.** The agent works from the recorded requirements and accepted
  decisions. In Grove, that record is the chain of briefs. Outside Grove, it
  is the record that the work keeps.
- **The questions.** The agent frames each question as one concrete decision,
  with a recommendation and its trade-off. It records the human's answer when
  the answer settles. In Grove, the common skill's procedures for a question
  and for a decision govern both steps.
- **A correction.** When the human corrects the design, the agent updates the
  decision record, the diagram source and the prose beside it.
- **The figure format.** Each view meets `figure-format.md` of
  `drawing-figures`. The agent keeps one discussion document even when it
  mixes renderers.
- **The tools.** The table of tool candidates reflects the dated facts of the
  toolchain reference. The agent installs only the tools that the selected
  views need. When the layout quality is uncertain, it compares a
  representative rendered view.
- **Easy to find.** The agent organises the document around a topic outline,
  and it uses the same topic names in the spec and in the presentation. It
  nests each diagram and its decision notes under their module, behaviour or
  contract. A discussion across several source packages keeps an overview of
  the packages. That overview shows their connections, labels the unresolved
  boundaries and separates source packages from deployment containers.
- **The current discussion.** The agent keeps a prominent panel with the
  question or decision, its status and links to the relevant diagrams. It
  marks which diagrams changed in that update, and it does not mark
  unchanged context as updated. It refreshes these markers when the
  discussion moves on. They are not a second decision log.
- **The reading entry.** The agent marks the entry node of every graph view
  with the `start` style. The label of that node opens with "Start here". Where
  the order of steps matters, it numbers the edge labels. A sequence diagram
  and a state diagram need no marker. The agent states the convention once,
  in the document's introduction and in its README.
- **The width.** The agent keeps the views legible at the full width of the
  window, and it does not rely on the native-size option.
- **Links.** Each diagram and each prose section has a descriptive title and a
  stable link. In conversation, the agent refers to a view by its topic and
  title and links to it. Each item of a change list is a descriptive stable
  link and a short sentence about the actual change. Unchanged context goes
  in the discussion links, not in the change list. Anchors stay stable when
  contents or titles change.
- **The browser.** When the discussion opens, the agent opens or reuses a
  browser presentation, and it gives the human its URL. It serves the visual
  document at a stable browser URL, and it does not wait for a request. It
  reuses an existing viewer or the bundled viewer. The guide gives five steps
  for the bundled viewer and an example manifest, `diagrams.json`. The agent
  keeps the server handle and the base URL while it revises, and it refreshes
  the page after a change of a source.
- **No person present.** A `design` session normally runs with no human
  present. When no person takes part in the discussion, the agent still
  writes the visual document and keeps it beside the spec or the decision
  records. It runs no server. Its report names the path of the visual
  document instead of a URL.
- **The manifest.** For a new manifest, the agent uses `updatedDiagrams`,
  with a unique existing `id` and a nonblank `summary` in each entry. It uses
  an empty array when no diagram changed. With `discussion`, it supplies
  `diagramIds` and exactly one of `updatedDiagrams` or `updatedDiagramIds`.
- **An SVG export.** For an export from D2, PlantUML or another tool, the
  agent uses the entry shape of the guide. It points `source` at the editable
  text and `rendered` at the SVG export, on the presentation's origin. It
  exports self-contained images with readable fonts. It regenerates the
  export whenever a source, an import, a theme or a layout setting changes,
  and it then checks the served image. It checks whether another preview tool
  needs a restart. It serves the presentation directory, not the workspace
  root.
- **Meaning.** For each decision node, the agent identifies the information
  needed to decide. For each action, it identifies the owner and the result.
  It traces branches and loops. It marks omitted or unresolved behaviour, and
  it does not invent it.
- **Delivery.** The agent opens the served page in a browser and checks its
  readability, its rendering errors and its revision. It checks that the
  outline, the panel and the markers agree with the edits. It opens a cited
  deep link in a fresh page. After a meaningful edit, it checks the affected
  view. It inspects the actual layout at a readable scale, with the mobile
  and dark appearances where the page supports them. It keeps labels short
  and puts the explanation in captions. It tries another standard layout
  direction or engine when wrapping or crossings hide the meaning, and it
  keeps the notation's semantics.
- **Delegation.** When delegation is authorised and useful, the agent gives a
  delegate ownership of named diagram or viewer files. It gives the delegate
  the accepted facts, the current proposal, the open questions and the source
  evidence. It keeps the design decisions in the main conversation. The
  delegate reports changed files and unresolved rendering issues. The agent
  checks the served result before it presents the result as checked. It
  updates the delegate's instructions when the human changes a decision.

### What the viewer does

The agent reuses an existing viewer, or it copies the bundled viewer to a
presentation directory as `index.html`. The skill does not forbid a change to
the copy. A delegate can own viewer files, as the delegation rule above says.
The guide describes the bundled viewer.

The viewer refuses a manifest without a nonblank `title`, an `intro`
string and at least one diagram. It refuses a diagram without a unique `id`,
a `title` and a `source`, and a topic without a unique `id`, a `title` and a
`description`. It treats an entry without `renderer` as Mermaid, and it
accepts only `mermaid` and `svg`. It loads Mermaid 12.0.0 from jsDelivr. It
fetches the sources and the exports again on each reload, and it shows load
and render errors. One renderer's failure leaves the other diagrams usable.

## What the skill forbids

- The skill forbids nothing in `SKILL.md` beyond the force of "should" on the
  `planning` leaf.
- The guide's presentation method does not by itself authorise the agent to
  implement the system or to add Grove stages.
- The agent does not mark unchanged context as updated.
- The agent does not wait for a separate request for diagrams or hosting.
- The agent does not rely on the native-size option.
- The agent does not silently invent omitted or unresolved behaviour.
- The agent does not supply both `updatedDiagrams` and `updatedDiagramIds`.
- The agent does not serve the workspace root.
- The agent keeps design decisions out of a delegate's hands.

## What the skill leaves the agent free to do

- The visual document is a default, not a requirement. The skill does not say
  when another working surface fits.
- The agent chooses the notation, the renderer and the tools. The table gives
  candidates, not a required toolchain. Mermaid stays useful when it fits.
- The agent may use an existing viewer instead of the bundled one. An
  interactive C4 presentation may use its own viewer.
- The agent chooses the static server and its port. The guide's command is an
  example.
- The agent may delegate the work on diagrams and the viewer when delegation
  is authorised and useful.
- The agent may still use the legacy `updatedDiagramIds`, which renders links
  without summaries.

## Reasons that the skill gives

- A design session that cuts implementation leaves does the job of planning.
- The agent marks a reading entry, because a reader should know which node
  to read first.
- A diagram of the action path alone loses part of the interaction. That is
  why the agent traces the information that each decision needs.
- HTTP success alone does not show that a diagram rendered. That is why the
  agent inspects the layout.
- The viewer does not compile the source of an SVG entry. That is why the
  agent regenerates the export.
- Stable anchors keep a cited view identifiable when its title changes.

## Names that changed

By lesson L132 of `launcher/docs/documentation-lessons.md`, the cleanup
replaced these words with more explicit ones:

- "The shared spine" became "the common skill", the owner's word.
- "(AFK)" became "normally runs with no human present". The sentence "Like
  every Grove session, it may still stop and ask a person" restates the
  common skill.
- "Cutting implementation leaves" became "creating the leaves that implement
  the design". "Has drifted into planning's job" became "That is the job of a
  `planning` session". "Externalise" became "create a separate".
- "ADR set" became "a set of decision records" in the body, with "ADR"
  explained once. The description said "an ADR set" until
  `design-changes-k107` applied the plain description.
- "The notation palette" became "the notations to choose from, and the tools
  that draw them".
- "The brief chain" became "the chain of briefs", with a brief explained.
- "The spine's question-framing and decision-recording procedures" became
  "the common skill's procedures: how to put a question to the human, and how
  to record a decision".
- "Delta" became "change", and "the agent's contract" became "the
  instructions that you gave the agent".
- "FSM" became "finite-state machine".
- Seven headings name their subject in familiar words. No link uses their
  anchors. In `SKILL.md`, "Visual design discussion" became "Lead the design
  discussion with diagrams". These six headings of the guide changed:
  - "Draw each view to the figure contract"
  - "Tool candidates"
  - "Make the discussion locatable"
  - "Mix rendered SVG with Mermaid"
  - "Check meaning and delivery"
  - "Delegate bounded presentation work"

The cleanup kept these terms, because no explicit word does their job or
they name a part of a command or a file:

- "Leaf", "node", "kind", "bootstrap", "handle" and "launch prompt" are the
  names that Grove's commands and files use. The skill now explains "leaf"
  and "kind", and the bootstrap as "what a session reads first".
- "Spec" and "decision record" are the names of Grove's two deliverables.
  `SKILL.md` now explains each.
- "Renderer", "C4 model", "test seam", "current-discussion panel" and
  "origin" now have a plain explanation where the file first uses them. The
  guide now introduces each tool of its table.

## Explanations that the cleanup added

These additions explain the existing text, and they add no rule:

- An opening of each file. The guide's opening names its two kinds of reader.
- The Grove terms of `SKILL.md`: a grove, a leaf, a kind and the common skill.
- What a spec and a decision record are, and what a test seam is.
- What the artifact requirements are when `designing-code-structure-and-interfaces` is absent. They
  are the rules for a spec and for a decision record. The common skill sends
  the session to them.
- The list of the guide's subjects in `SKILL.md` gained "How to check what
  each diagram means". The guide already holds that section.
- What the capability snapshot records.
- What the viewer requires of a manifest. The viewer already refuses a
  manifest without these fields, so the agent's duty does not change.

## Open points

- **"Grove stages".** The guide says that its method does not authorise the
  agent "to add Grove stages". The text does not say whether a stage is a
  task, a session or a kind. The cleanup kept the words.
- **Who authorises delegation.** The guide allows delegation "when delegation
  is authorised and useful". It does not say who authorises it.
- **The default surface.** The skill makes the visual document a default. It
  does not say when the agent may choose another surface.

## Pinned wording

The folder's conformance manifest pins seven rules of this skill. The phrases
of five of them occur in the text, and the cleanup kept each phrase word for
word:

- `visual-design-default`: "Use highly visual documents as the default
  working surface for design discussions", in `SKILL.md`.
- `design-cites-designing-code-structure-and-interfaces-with-fallback`: "Grove's artifact
  requirements remain binding when the skill is absent", in `SKILL.md`.
- `tool-candidates-are-dated`: "The tool-candidate table reflects the
  capability snapshot's current facts and its check date.", in the guide.
- `visual-design-browser-url`: "Serve the visual document at a stable browser
  URL", in the guide.
- `visual-design-information-prerequisites`: "For each decision node,
  identify the information needed to decide", in the guide.

`design-deliverable` and `design-does-not-cut-impl-leaves` pin no phrase. The
runner checks only that `SKILL.md` ships and loads for the `design` kind. No
other manifest pins a phrase of this skill.
