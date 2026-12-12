# Visual design discussion

This guide is for an agent that discusses a design with a human through
diagrams. A Grove `design` session reads it as a reference of its skill. Work
outside Grove reaches it through the `discussing-designs-with-diagrams` skill.

Use a highly visual document as the default working surface for design
discussions. Lead with the diagram that makes the current question concrete.
Use prose to explain contracts, trade-offs and open questions. Label proposals
and open questions so that they look different from agreements. Do this in
captions and overview diagrams too.

Start from the requirements and the accepted decisions that the work already
records. In Grove, that record is the chain of briefs. A brief is the file
that states the goal and the context of one level of the task tree. The chain
runs from the root of the tree down to the task. Outside Grove, the record is
the one of requirements and decisions that the work keeps.

Frame each question as one concrete decision, with a recommendation and its
trade-off. Record the human's answer when it settles. In Grove, the common
skill's procedures govern both steps: how to put a question to the human, and
how to record a decision.

When the human corrects the design, update the decision record. Update the
diagram source and the prose beside it too. This presentation method does not
by itself authorise you to implement the system or to add Grove stages.

## Draw each view by the figure format

Each view in the discussion meets the figure format of the `drawing-figures`
skill, in its file `figure-format.md`. That file states how to
choose the question, level, notation and renderer, and how to keep the source
editable. It also states what a committed export records, and how a sketch in
the live exchange differs from a committed figure.

Keep one discussion document even when it mixes renderers. A renderer is the
tool that draws a diagram from its source text. The C4 model shows a software
system at four zoom levels: its context, its containers, its components and
its code. An interactive presentation of a C4 model may use its own viewer.
That viewer keeps the topic hierarchy and the stable discussion links.

## Choose a notation and a tool

The table below starts from the question that a view answers. For each
question, it names a notation and the tools that can draw it. Each of these
tools draws a diagram from a source text that people can edit:

- Structurizr and LikeC4 draw the views of a C4 model from one shared model.
- PlantUML draws UML diagrams, the standard notation of the Unified Modeling
  Language.
- D2 is a language for diagrams. TALA, ELK and Dagre are layout engines that
  place its shapes.
- Mermaid is a language for diagrams that GitHub draws in a Markdown file.

**The tool-candidate table reflects the capability snapshot's current facts
and its check date.** The snapshot is the toolchain reference of the
`writing-documents` skill. It records facts about each tool, with the date on
which someone checked them. The table reflects these facts of the snapshot:

- Structurizr's cloud service ended. Its SVG export needs a Playwright build.
- LikeC4 exports no SVG.
- PlantUML's offline C4 library is version 2.13.0.
- GitHub renders Mermaid 11.17.2. The viewer pins Mermaid 12.0.0.
- D2 bundles TALA.

| Question | Notation or view | Tool candidates |
|---|---|---|
| Where does the system fit, and what runs inside it? | C4 context, container and component views at distinct zoom levels | Structurizr or LikeC4 for views derived from a shared model |
| Which parts provide interfaces, and how are they connected? | UML component or composite-structure view, as needed | PlantUML for components and interfaces. Check that it supports the composition semantics that the view needs |
| Which events change persistent state? | Finite-state machine or UML state machine, with events, guards and effects. Nested or concurrent states when relevant | PlantUML state diagrams |
| What happens next, including decisions, loops and ownership? | Flowchart, or UML activity diagram when activity semantics help | D2 for a simple flow. PlantUML activity diagrams for richer activity notation |
| Who interacts with whom, in what order? | Sequence diagram, with explicit alternatives and asynchronous messages where needed | PlantUML, or D2 for simpler sequence views |
| What depends on, contains or connects to what? | General labelled graph with a stated legend | D2 with a suitable layout engine |

These are candidates, not a required toolchain. Mermaid remains useful when
its notation and output fit the question. Install only the tools that the
selected views need.

When the layout quality is uncertain, compare a representative rendered view.
For D2, try TALA for architecture graphs. When the flow or the size makes it
useful, compare ELK or Dagre too.

Primary references: [C4 views](https://c4model.com/diagrams),
[C4 containers](https://c4model.com/abstractions/container),
[UML overview](https://www.omg.org/uml/what-is-uml.htm),
[Structurizr DSL](https://docs.structurizr.com/dsl),
[LikeC4 views](https://likec4.dev/dsl/views/),
[PlantUML components](https://plantuml.com/component-diagram),
[states](https://plantuml.com/state-diagram),
[activities](https://plantuml.com/activity-diagram-beta) and
[sequences](https://plantuml.com/sequence-diagram),
[D2 layouts](https://d2lang.com/tour/layouts/) and
[sequences](https://d2lang.com/tour/sequence-diagrams/).

## Make each view and each change easy to find

Organise the visual document around a topic outline. Nest each diagram and
its decision notes under the module, behaviour or contract that it concerns.
Use the same topic names in the specification and in the presentation. A
growing design should remain browsable as a document, with an overview and
focused views.

A discussion can span more than one source package. Then keep an overview of
the packages or of their composition beside the focused views. Show the packages
and their connections. Label the unresolved boundaries. Distinguish source
packages from deployment containers.

Keep a prominent current-discussion panel: a panel that shows the discussion
in progress. It holds the question or decision, its status and links to the
relevant diagrams. Examples of a status are
"proposed" and "approved". Mark which diagrams changed in that update of the
discussion.

A relevant diagram is not always a changed one. Keep the links to unchanged
context, and do not mark that context as updated. When the discussion moves
on, refresh these markers. They describe the current update, and they are not
a second decision log.

A reader should know where to start. Mark the reading entry of every graph
view:

- Give the entry node a distinct `start` style: a dark fill, bold and white
  text.
- Start the label of the entry node with "Start here".
- Where the order of steps matters, number the edge labels.

A sequence diagram reads from its first message, and a state diagram reads
from its initial pseudo-state. So they need no marker. State the convention
once, in the document's introduction and in its README, so that every later
view keeps it.

The bundled viewer lets the page fill the window. So a wider window shows a
wide view without horizontal scrolling. Keep the views legible at that width.
Do not rely on the viewer's native-size option. That option shows a diagram
at its own size, and the reader then scrolls.

Give each diagram and each prose section a descriptive title and a stable
link. In conversation, refer to a view by its topic and title, and link
directly to it. Each item of a change list contains a **descriptive stable
link followed by a short sentence about the actual change**. That holds for a
change list in the document and in a report in the conversation:

```markdown
- [Interaction → Prepare choices before acting](#diagram-choices) — Added the query before deriving choices.
- [Cancellation contract](#cancellation-contract) — Clarified which pending actions cancellation discards.
```

Put relevant unchanged context in the discussion links, not in the change
list. When the contents or the titles change, keep the anchors stable. Then
the cited view or section stays identifiable.

## Present in a browser

When the design discussion starts, start or reuse a browser presentation.
Give the human its URL. Serve the visual document at a stable browser URL. Do
not wait for a separate request for diagrams or for hosting.

A `design` session normally runs with no human present. When no person takes
part in the discussion, still write the visual document and keep it beside
the spec or the decision records. Do not start a server. Name the path of
the visual document in the session's report instead of a URL.

An inline visualisation in the chat is a different delivery mechanism. Reuse
an existing viewer, or the bundled [static viewer](../assets/diagram-viewer.html):

1. Copy the viewer to a dedicated presentation directory as `index.html`.
2. Put the diagram sources in that directory.
3. Create `diagrams.json` in that directory:

   ```json
   {
     "title": "Design discussion",
     "intro": "Proposed interaction; cancellation remains open.",
     "groups": [
       { "id": "interaction", "title": "Interaction", "description": "From input to available choices." }
     ],
     "discussion": {
       "title": "Prepare choices from current state",
       "status": "Proposed",
       "summary": "Query before deriving state-dependent choices.",
       "diagramIds": ["choices"],
       "updatedDiagrams": [
         { "id": "choices", "summary": "Added the query before deriving choices." }
       ]
     },
     "diagrams": [
       {
         "id": "choices",
         "group": "interaction",
         "title": "Prepare choices before acting",
         "source": "choices.mmd",
         "caption": "The query supplies the state needed to derive options."
       }
     ]
   }
   ```

4. Serve that directory with an available static server. For example, choose
   a free port, and run `python3 -m http.server PORT --bind 127.0.0.1 --directory DIRECTORY`.
5. Give the human the current-discussion URL (`#discussion`), or the exact
   diagram URL (`#diagram-choices` in this example).

While you revise the discussion, keep the server handle and the base URL.
After a source changes, refresh the page.

The viewer refuses a manifest without a nonblank `title`, an `intro` string
and at least one diagram. Each diagram needs a unique `id`, a `title` and a
`source`. Each topic in `groups` needs a unique `id`, a `title` and a
`description`.

The bundled viewer orders the topics by `groups`. Within each topic, it keeps
the diagram order of `diagrams`. Each diagram's `group` names one topic. The
discussion's `diagramIds` lists the relevant views, including unchanged
context.

For a new manifest, use `updatedDiagrams`. Each entry has the unique `id` of
an existing diagram, and a nonblank string `summary` that describes what
changed. The viewer renders that summary as plain text after the diagram
link. When no diagram changed, use an empty array.

The viewer still supports the legacy `updatedDiagramIds` arrays. It renders
their links without summaries. When `discussion` is present, supply
`diagramIds` and exactly one of `updatedDiagrams` or `updatedDiagramIds`. A
manifest that supplies both is in error. Groups and discussion are optional,
so older flat manifests still render. Topic links use `#group-<id>`, and
diagram links use `#diagram-<id>`.

### Add a diagram that another tool exported as SVG

The example above uses Mermaid. An entry without `renderer` is the same as an
entry with `"renderer": "mermaid"`, and its `source` must end in `.mmd`. For
an SVG export from D2, PlantUML or another tool, use this diagram entry
instead:

```json
{
  "id": "choices",
  "group": "interaction",
  "title": "Prepare choices before acting",
  "renderer": "svg",
  "source": "choices.d2",
  "rendered": "choices.svg",
  "caption": "The query supplies the state needed to derive options."
}
```

For example, save this as `choices.d2`:

```d2
direction: down
State: Query current state
Choices: Derive available choices
Present: Present contents
State -> Choices: Requested snapshot
Choices -> Present
```

With D2 0.9.0, generate the export with this command:

```sh
d2 --layout=tala --theme=0 --dark-theme=200 --tala-seeds=1,2,3 choices.d2 choices.svg
```

Use the same entry shape for other renderers. Point `source` at their
editable text, and `rendered` at their SVG export. Both URLs must be on the
presentation's origin: the same scheme, host and port as the page. The URL of
the export must end in `.svg`. Export
self-contained images with readable fonts.

The viewer shows an SVG as an image, so the interactive links and the scripts
inside it do not run. The viewer provides links to the source and to the
full-size export, a fit view and a native-size option. D2's adaptive dark
theme follows the browser's colour scheme. Other exporters may need a suitable
neutral theme.

On each reload, the viewer fetches the sources and the exports again. It
shows load errors and render errors. It does not compile the source of an SVG
entry. So whenever a source, an import, a theme or a layout setting changes,
regenerate the export. Then check the served image.

Mermaid entries load the pinned Mermaid 12.0.0 from jsDelivr, so they need
network access. A document that holds only self-contained SVG entries needs
no CDN. When one renderer fails, the other diagrams and their sources stay
accessible.

Other preview tools may hold a snapshot in memory. Check whether your edits
reach the served page, or whether the tool needs a restart. Serve the
presentation directory, not the workspace root.

## Check what each diagram means and what the human sees

Check that each diagram means what the design means. For each decision node,
identify the information needed to decide. For each action, identify its
owner and its result. Trace the branches and the loops.

For example, choices that depend on state need **query → derive options →
present → choose → act**. A diagram of the action path alone loses part of
the interaction. Mark omitted or unresolved behaviour. Do not invent it in
silence.

Open the served page in a browser. Check its readability and its rendering
errors, and check that it shows the intended revision. Check that the topic
outline, the current-discussion panel and the changed markers agree with the
actual edits. Open a cited deep link in a fresh page. Check that, after
rendering, it reaches the intended diagram and identifies it. After a
meaningful edit, check the affected view.

HTTP success alone does not show that a diagram rendered. Inspect the actual
layout at a readable scale. Where the page supports them, inspect the mobile
and dark appearances too. Keep labels short, and put the explanation in
captions. When wrapping or edge crossings hide the meaning, try another
standard layout direction or engine. Keep the notation's semantics through
that change.

## Delegate the work on diagrams and the viewer

When delegation is authorised and useful, give an agent ownership of named
diagram or viewer files. Give it the accepted facts, the current proposal, the
open questions and the relevant source evidence too. Keep the design decisions
in the main conversation. Have the agent report the changed files and the
unresolved rendering issues. Check the served result before you present it as
checked. When the human changes a decision, update the instructions that you
gave the agent.
