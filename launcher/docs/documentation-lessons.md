# Lessons for documents and communication

This file records what this grove learnt about documents and communication through 2026-10-28.
Its rules apply to books, reference pages, specifications, decision records, help text and replies.
They also apply to questions, handovers, task files, briefs, commit messages and prompts for other models.
Another project can use the rules after it states its own readers, terms and evidence requirements.

Each later session adds its lessons here when they arise.
Keep the rule, its source, its evidence class and its application together.
The owner wants a skill for other groves. The skill waits until the owner names its home.

The skill will distil the feedback into reusable decisions for authors and editors.
For each finding, identify the underlying reader problem, when it occurs, the corrective action and how to check the result.
State the scope and exceptions when a rule depends on the document's purpose or the reader's task.
Keep product-specific names, commands and corrections in the supporting examples.

For example, the terminology feedback becomes “prefer familiar terms and qualify them where precision matters”.
It does not make “configuration” the right term in every product.
The JSON feedback becomes “introduce format details when the reader needs to construct or interpret the data”.
It does not remove required version fields from examples or reference entries.

Combine overlapping lessons into a short procedure when the skill takes shape.
Keep detailed evidence and examples in supporting references that need no Grove history to understand.
Check the skill on material from another project before claiming that its rules transfer successfully.

**Owner evidence** means a recorded quotation or choice. **Session evidence** means an observation, analysis or editorial decision by a session.
**Background** means evidence from the earlier book grove, rather than a finding made in this grove.
A later accepted decision replaces an incompatible earlier one.
No check in this file establishes that the pending chapter corrections are complete.

## Explain the subject to the reader

### L01. Agree the reader and the tasks before the structure

State what the reader knows, what the document teaches and what the reader can do afterwards.
Use those tasks to choose the chapter order, emphasis, exclusions and direct entry routes.
Keep the agreement in a contract that each stage can read without another checkout.

**Source:** Owner decisions dated 2026-10-16 in the book contract, retained as background.
Session `rhai-book-use-k70`, 2026-10-26, records the reader and task interpretation.
The contract calls the book a guide with a “strong pedagogical focus”.
**Ravel application:** [Contract §1](book/contract.md#1-structure-brief) names a 16-year-old engineer, prerequisites, outcomes and chapter tasks.

### L02. Teach the current subject without an unnecessary migration story

Match prerequisites and chapter placement to the agreed reader.
Separate a particular owner's configuration conversion from teaching the product.
When the owner removes a planned guide, change its remedies, release notes and dependent tasks too.

**Source:** Owner, `rhai-book-use-k27`, 2026-10-26: “a manual migration of my configuration as a one-off manual task”.
The owner also said “rest is agreed”.
This replaces `plan-k1`'s migration-guide decision of 2026-10-24.
**Ravel application:** Contract §1 keeps chapter numbers and teaches Rhai within chapter 4, with no TypeScript prerequisite or migration chapter.
`typescript-worker-cutover-k31`, `release-ravel-2-0-0-k37` and `owner-policy-conversion-k39` carry the changed destinations.

### L03. Open with the intended use and its reason

Name the real actors and the problem they need to solve.
Explain why a command exists when you introduce it.
Keep the general interface distinct from its expected use and from one caller's conventions.

**Source:** Background owner findings R1, R9, R14 and R15, `book-read-one-k70`, 2026-10-16 to 2026-10-18.
The owner asked why harness subscriptions matter and why interactive harnesses need `end-session`.
**Ravel application:** Contract §1, “The intended domain”, explains supervised harnesses, subscriptions and the generic program/result interface.
Grove's kinds and result meanings remain labelled caller conventions.
The contract permits no price or plan claim.

### L04. Introduce a technology at its first mention

Say what the technology is and which characteristics matter here.
Show a short example and offer the technology's own manual or reference for further study.
Distinguish the upstream language from restrictions and capabilities supplied by the host.

**Source:** Owner F1, `rhai-book-use-k74`, 2026-10-27: “describe its characteristics, show an example, and link to some documentation”.
**Ravel application:** Contract §1 and §2 require the Rhai introduction in chapter 1.
`rhai-book-use-k75` owns the correction. The upstream playground has no `ravel::` capabilities or Ravel limits.
Draft `rhai-book-use-k80` put the introduction in chapter 1, “The owner policy chooses a program”, and a shorter restatement in chapter 2.
Draft `rhai-book-use-k81` restates the characteristics and the three links in chapter 4, “Know the Rhai language”.

Draft `rhai-book-use-k82` introduces `sandbox-exec` and bubblewrap in chapter 5, “Confine the managed process”, because no earlier chapter names them.
Draft `rhai-book-use-k83` restates Rhai, its links and both sandbox tools in chapter 6, because a reader can enter that chapter at any entry.

### L05. Explain a term before each page needs it

Give a short local explanation even when another chapter teaches the term.
Say what the thing is, where it comes from and why it matters here.
A link can then offer more detail.

**Source:** Owner F2 and F7, `rhai-book-use-k74`, 2026-10-27.
The owner found that “'a selection' is not described/contextualised”.
**Ravel application:** Contract §2, “Explain a term before you use it” and “Terms”, replace the earlier link-only rule.
Direct chapter 6 entries also need their own context under contract §1.
Draft `rhai-book-use-k83` opens chapter 6 with the words of every page and gives each entry a short local explanation of its terms.

### L06. Name the actor, action, destination and reader of an output

Describe a write as communication when another actor reads it.
Give the stream or file, the time of the write and the information it conveys.
Distinguish human text from a structured report when their timing differs.

**Source:** Owner F2, `rhai-book-use-k74`, 2026-10-27: “we haven't said where it writes”.
The same finding asks for a diagram and a concrete example.
**Ravel application:** Contract §2, “Say who does what, where and why”, applies to the routing notice.
`rhai-book-use-k75` and `rhai-book-use-k77` own the explanation and figure.
The text notice precedes launch, and the `--json` report follows the supervision attempt.
Draft `rhai-book-use-k80` explains the notice in chapter 1, “The selection and the routing notice”, as a who, when, where, reader and why list.

Draft `rhai-book-use-k82` restates that list in chapter 5, “Read notices separately from results”, with the different times of the text and JSON forms.
Draft `rhai-book-use-k83` restates the list in chapter 6, “Standard streams”, and adds a table of the first part of each line on standard error with its writer.

### L07. Explain the mechanism behind an abstract verb

Words such as “inherits”, “finds” and “sends” need a concrete mechanism when the reader does not know it.
Show the data, the transfer between actors and the condition that changes the transfer.
Do not replace an unexplained term with another unexplained term.

**Source:** Owner F5, `rhai-book-use-k74`, 2026-10-27: “inherited how? what is the mechanism.”
**Ravel application:** Contract §2, “Show the mechanism”, requires the environment-variable path through parents and children.
The correction shows `RAVEL_EXIT_FILE`, its inheritance and its replacement for a nested session's own child.
Draft `rhai-book-use-k80` shows it in chapter 1, “How `end-session` finds its session”, with a table of processes and the paths of a real nested run.
Draft `rhai-book-use-k82` restates the mechanism in chapter 5, “Keep nested sessions separate”, with a table of both layers and a second real run.

Draft `rhai-book-use-k83` restates it in chapter 6, “`end-session RESULT`” and “`RAVEL_EXIT_FILE`”. Chapter 6 also shows the mechanism of `ravel::env` and of a host call: the worker asks the Ravel CLI over a private socket.

Owner F12, `rhai-book-use-k74`, 2026-10-28, extends the rule to process creation and its purpose.
The owner asked why Ravel launches a separate copy of itself to evaluate the configuration.
The next correction must connect that mechanism to the parent's deadline enforcement and the isolation of a script failure.
The source and the process-boundary ADR support that explanation. They also keep worker evaluation before the final managed launch.

Draft `rhai-book-use-k88` explains it in chapter 1, “The configuration script chooses a program”.
The three reasons are the deadline, host requests and the isolation of a failure.
Chapters 2 and 3 restate the reasons, and each says that the worker ends before the launch.

### L08. State the reader's goal before the capability

Give the reason why the reader might want the operation.
Then explain the means and its effect on the reader's work.
Prefer an observable change to an abstract description of instructions.

**Source:** Owner F3 and F4, `rhai-book-use-k74`, 2026-10-27.
The owner preferred “to extend or modify the prompt” and described the desired harness/model/effort choice before the means.
**Ravel application:** Contract §2, “Describe the effect in the reader's terms” and “Put the reader's goal first”.
Draft `rhai-book-use-k81` opens each section of chapter 4 with the reason why the owner may want it. “Run a harness during evaluation” opens with the owner's F4 sentence.
Draft `rhai-book-use-k83` opens each chapter 6 entry with the reader's question or goal, then gives the facts.

### L09. Follow an action through to the caller's result

Name each actor in the order that it acts.
End the explanation with what the caller receives and the conditions that permit it.
Explain an empty result, an absent result and a process exit status separately.

**Source:** Owner F6, `rhai-book-use-k74`, 2026-10-27, and background R6, R12, R13 and R16, 2026-10-17 to 2026-10-18.
F6 asks that “the result becomes the value returned as the Ravel result”.
**Ravel application:** Contract §1 and §2 follow `end-session`, group cleanup and the return from `start-session`.
The first-result rule also needs the race and shutdown explanation.
Draft `rhai-book-use-k81` gives chapter 4 order tables for an evaluation and the first example.
Other order tables follow selection context, a harness run, the Claude Code recipe and an interactive route.

Draft `rhai-book-use-k82` opens chapter 5 with chapter 1's order table and a column for the section of each row. A table after each complete example ends with what the caller receives.
Draft `rhai-book-use-k83` gives chapter 6 order tables for `start-session` and a harness run. The `end-session` and refusal entries end with what the caller receives.

### L10. Repeat explanations where they help the reader

Restate a key fact where the reader needs it.
Use previews and summaries when they help a long section.
Keep the same terms in each restatement.
Do not force readers to follow links to reconstruct a page's explanation.

**Source:** Owner F7, `rhai-book-use-k74`, 2026-10-27:

<!-- tc: off because these are the owner's quoted words -->
> Good human-centered writing doesn't use DRY at all. Repetition and restatement are important techniques.
<!-- tc: on -->

**Ravel application:** Contract §2, “Repeat and restate”, replaces the old ban on a closing restatement.
The adjacent-text rule for colour keys remains narrower. L26 records that distinction.
Chapter 5 restates the words of every page, the three meanings of “context” and the selection. A closing section, “Check your caller before real use”, summarises the chapter.

### L11. Speak to the reader in connected prose

Use “you” where it helps. Give the reason before the detail.
Connect each sentence to the idea before it.
Short sentences still need enough explanation for a first reading.

**Source:** Owner F8, `rhai-book-use-k74`, 2026-10-27: “a more conversational tone where possible”.
**Ravel application:** Contract §2, “Talk to the reader” and “Register”, permit conversational prose within the agreed STE rules.
The session interpreted that limit as no contractions, slang or jokes. That interpretation is not a separate owner quotation.

## Keep words and contracts precise

### L12. Use writing limits without removing meaning

Split a long sentence at an idea boundary. Keep its conditions, uncertainty, actor and consequence.
Rewrite the explanation when a word substitution loses the meaning.
Do not use a clean prose report as proof that the reader understands the text.

**Source:** Background owner STE decisions in `book-read-one-k70`, 2026-10-17 to 2026-10-18.
The owner later specified “only the rules” rather than the dictionary.
Session evidence: `rhai-book-use-k73` and `rhai-book-use-k74`, 2026-10-26 to 2026-10-27.
**Ravel application:** Contract §2 sets 20-word instructions, 25-word descriptions, six-sentence paragraphs, British spelling and the writing rules.
`task docs:ste -- --strict` checks only part of that contract.

### L13. Give one concept one name

Choose shared terms before editing chapters independently.
Keep code identifiers exact while explaining them in plain words.
Resolve ambiguous domain words in the glossary and record shared wording decisions where all stages can find them.

**Source:** Owner choice in `rhai-policy-k2`, 2026-10-24 to 2026-10-25, resolves `plan-k1`'s concern that “Provider” needs one meaning.
Session evidence: `rhai-book-use-k69`, 2026-10-26.
**Ravel application:** `CONTEXT.md` keeps Provider as the owner's model-origin label.
[Word decisions](book/ste.md) keep “configuration script”, “Rhai worker”, “harness run” and the full standard-stream names consistent.
Its signal-name rule preserves literal identifiers and diagnostics.

The prose checker accepts the first word of a synonym group in a file and reports each other member. New text uses the verb that the page already uses. Chapter 4 says “start” for a process, where chapter 1 says “launch”.

Draft `rhai-book-use-k89`, 2026-10-28, found the reverse case. An edit removed the first “check” from the opening of chapter 4. Then “validate” became the first word of its group, and an unchanged-looking heading with “check” became a finding.
After an edit near the top of a file, run the checker on the whole file. A finding far from the edit can come from a change of the first occurrence.
When you copy an explanation from another chapter, use the verbs of the page that receives it.

### L14. Prefer a familiar verb and a clear referent

Name the actor when a pronoun could refer to a person or a program.
Explain a result with an example value and the actor that gives it meaning.
Keep an earlier word choice as history when a later decision replaces it.

**Source:** Background R2–R7 and R12–R13, `book-read-one-k70`, 2026-10-16 to 2026-10-18.
The owner chose “The caller” and replaced “publish”, first with “submit”, then with “send”.
**Ravel application:** Contract §2 and `ste.md`, “The result”, use “send”, “receive”, “keep”, “unchanged” and “return no result to the caller”.
Technical names remain in code font. Historical specification wording does not silently become the book's wording.

### L15. Scope each guarantee to what its mechanism can establish

Name the protected actor, resource, phase and failure conditions.
Distinguish a bound on one operation from a bound on the whole evaluation.
State accepted escape paths and the evidence that the available test cannot supply.

**Source:** Session findings and integrations `rhai-policy-k4`/`k5`, `rhai-measured-reads-k52`/`k53` and `llm-calls-through-harnesses-k59`/`k61`, 2026-10-25 to 2026-10-26.
**Ravel application:** The configuration evaluation spec separates run output limits from evaluation stops, and `env` grants from deliberate credential reads.
It limits cleanup to the supervised group and distinguishes abandonable reads from a promise to stop a kernel call.

### L16. Correct summaries and tables with their detailed rule

After a correction, inspect introductions, summaries, tables, requirements, captions and alternatives for the same claim.
Read neighbouring clauses again when you remove an incorrect clause.
A correct detailed section cannot correct a contradictory summary elsewhere.

**Source:** Session evidence, `llm-calls-through-harnesses-k61`, 2026-10-26, and `rhai-book-use-k70`, `k71`, `k73`, 2026-10-26.
**Ravel application:** The design integration found false summaries during its own sweep.
The chapter drafts corrected cleanup precedence, budget-check order and settlement time.
Proof corrected chapter 4's deadline summary after chapters 5 and 6 already stated the exception.
Draft `rhai-book-use-k82` found its own new order tables in chapter 5 saying “stops” where the detailed text says that Ravel attempts the stop. The tables now say “attempts”.

Proof `rhai-book-use-k78`, 2026-10-28, found new summaries that omitted the
JSON notice's later time, evaluation harness runs before refusal and partial
output after a failed final write. Repeated figure introductions also lost
the condition that a parent can change its child's environment.
These are session findings, not new owner decisions. Check each repeated
statement against its exceptions, even when the detailed entry is correct.

Proof `rhai-book-use-k87`, 2026-10-28, found another summary with the same refusal ambiguity in chapter 3.
Chapter 6 also called the environment helper's base variables the worker's variables, although the Rhai worker has an empty environment.
Check summaries against the current mechanism after a terminology change. A familiar old description can retain the wrong recipient.

### L17. Separate a new contract from delivered behaviour

Say which release a document describes and which implementation steps remain.
Give each temporary mismatch an owner and a check at its delivery boundary.
Preserve dated measurements when a current requirement changes.

**Source:** Session evidence, `rust-2024-toolchain-k7`, 2026-10-25, and `rhai-book-use-k27`, `k70`, `k71`, `k73`, 2026-10-26.
**Ravel application:** The book describes 2.0.0 while the checkout still supports the old format.
Cutover owns retired-format refusal, delivery owns the notice path, and release owns the version placeholder.
Past Rust 1.85.0 measurements retain their original version.

### L18. Keep decisions, specifications, teaching and evidence distinct

Put the design reason in a decision record and the interface rules in the specification.
Teach the behaviour in the book without requiring either document for comprehension.
Keep campaign receipts, personal handoffs and detailed measurement logs outside the teaching text.

**Source:** Contract §1, “Relation to other documents”, background agreement of 2026-10-16.
Session evidence: `rhai-policy-k2`, `llm-calls-through-harnesses-k58`/`k59`, 2026-10-25 to 2026-10-26.
**Ravel application:** The replacement harness-call ADR owns the sign-in/process-cost trade-off.
The spec owns request and result shapes. The book explains both in its own words.
The README is an entry into the book.

## Make examples and references trustworthy

### L19. Derive complete coverage from the subject

Enumerate the actual inputs, fields, codes, operations and outcomes before comparing a reference with them.
Classify every unmatched item. Distinguish an assigned future test from an executed result.
Repeat the inventory after the implementation changes.

**Source:** Session evidence, `rhai-policy-increments-k6`, 2026-10-25, and `rhai-book-use-k71`/`k73`, 2026-10-26.
**Ravel application:** Contract §1 requires source-derived CLI, configuration, lifecycle, component and contributor inventories.
Chapter 6's inventory included quoted source tokens and classified internal controls separately.
Parts III and IV must derive the final task inventory after delivery removal.

### L20. Check version-dependent instructions against their source

Read the project's pins and the installed program's help before documenting an API or argument.
Record the version, date and exact successful arguments.
Distinguish fake argument tests from a real program run.

**Source:** Session evidence, `rhai-harness-smoke-k66`, `rhai-example-policies-k25` and `rhai-book-use-k27`, 2026-10-26.
**Ravel application:** Chapter 4's recipes use the measured Claude Code and Codex vectors.
Complete examples use fakes. Opt-in smoke tasks establish the separate real-call result.
The contract requires dated agent facts and a recheck when a choice depends on their version.

### L21. Make the visible complete example the executable input

Run the commands and files that the reader sees.
Compare output, exit status and newline claims exactly where they are stable.
State partial diagnostic claims and the one path substitution explicitly.
Label fragments with what they omit.

**Source:** [Example convention](book/examples.md), retained background, revised by `rhai-book-use-k71` on 2026-10-26.
**Ravel application:** `task docs:examples` extracts the Markdown and runs the real CLI with fake programs.
Missing labels, unknown requirements and timeouts fail. Skips remain skips.
`<scratch>` substitution alone cannot prove that a path is correct.

When the text explains a diagnostic line by line, the example claims those lines. Chapter 4 claims the whole standard error of two refusals and a parse failure, which launch no program. A changed character in one of those lines failed the check.

### L22. Isolate examples and live reader exercises from the agent's session

Use a private home, temporary directory and program path with a cleared environment.
Give the reader an independent shell and state which build it runs.
Keep completion authority and personal settings out of that shell.

**Source:** Session evidence, `rhai-book-use-k27` and `rhai-book-use-k74`, 2026-10-26.
**Ravel application:** The examples create their own settings directories.
Read 1's shell runs through `env -i` outside the repository.
The agent's shell contains Grove's `RAVEL_EXIT_FILE`, so it cannot safely stand in for that reader shell.

Check that a successful example also leaves its private directory removable.

**Session evidence** from `book-k275`, 2026-12-19. Preview succeeded with
the temporary directory inside the project. Launch refused that location
when it needed a private plugin. With a separate directory, the example
passed but the checker left a read-only snapshot on disk.
The [OpenCode example](book/src/04-write-a-configuration-script.md#test-the-decision-and-the-review)
uses a separate temporary directory. The checker tests cleanup with a sealed tree.

### L23. Quote source exactly and keep its explanation separate

Give each quotation a tracked source path and a contiguous block of whole lines.
Use separate excerpts for separated passages. Explain omitted context in the label.
Correct a moved or changed excerpt in the same increment that changes its source.

**Source:** [Excerpt convention](book/excerpts.md), retained background. Session evidence: `rust-2024-toolchain-k7`, 2026-10-25.
**Ravel application:** `task docs:excerpts` compares bytes and rejects untracked, generated, linked and `.grove` paths.
Labels avoid line numbers that drift. Bare Rust and TOML blocks need a fragment, example or excerpt label.
The check never rewrites the page to make itself pass.

### L24. Keep book checks working at each implementation handoff

Move an executable example and its checker when their runtime dependency changes.
Do not leave a known failing book check for a later prose stage.
Reconcile fixtures, help text and scripts that still name the removed input.

**Source:** Session F1, `rhai-policy-increments-k6` and integration `k40`, 2026-10-25.
**Ravel application:** `typescript-worker-cutover-k31` owns chapter 9's mechanical policy port and the freshness checker.
`typescript-delivery-removal-k32` owns fixtures that quote the removed SDK.
The later book draft owns the teaching rewrite.

### L25. Install and check the version that the book describes

Give the reader the supported installation path and a version check.
Keep the release version in one place and write it during the release.
Do not imply that an older installed binary implements an unpublished example.

**Source:** Background owner R17, `book-read-one-k70`, 2026-10-18: “Set at release time”.
**Ravel application:** Contract §1, “The reader's Ravel”, uses Homebrew and one chapter 3 placeholder.
The release guards check that value. Read 1 explicitly uses the checkout build until Rhai ships.

## Use figures to explain and inspect them at reading size

### L26. Choose a visual for the reader's question

Use a diagram for a mechanism or communication path that needs spatial or sequential explanation.
Use a table for a comparison, mapping or short sequence.
Explain the takeaway beside the visual and give a concrete example where the mechanism needs one.
Keep each figure's colour key in one local place.

**Source:** Owner F2/F5, `rhai-book-use-k74`, 2026-10-27, and background R8/R11, `book-read-one-k70`, 2026-10-17 to 2026-10-18.
R8 identified the same colour description before the diagram and in its key.
**Ravel application:** Contract §1, “Figure needs”, and §2 require the notice and inheritance figures.
The contract interprets F7 as permission to repeat explanations while retaining R8 for keys.
That distinction is session analysis, not a new quotation from the owner.

A concrete example can need both a sequence and an outcome mapping. Draw the sequence when it connects an initial request to a later action across participants. Keep the table when it distinguishes alternatives that the sequence does not show. Check both against the same example.

**Source:** Art `rhai-book-use-k86`, 2026-10-28, applies owner findings F9 and F11.
**Ravel application:** Chapter 1 now follows the review through `changes-needed`.
Its table also states the caller’s action for `approved`, an unexpected value and a failed session.

### L27. Break a long prose run with useful information

Introduce a figure, table or code block before the agreed screen of prose becomes too long.
A heading or list does not itself supply that break.
Keep the visual relevant to what the reader needs to understand.

**Source:** Background owner R11, `book-read-one-k70`, 2026-10-18: “One screen, code counts”.
**Ravel application:** Contract §2 sets a 450-word threshold at the 750-pixel column.
`task docs:breaks -- --strict` reports longer runs. Its controls check the counting rules.

Draft `rhai-book-use-k89`, 2026-10-28, added two terms and a sentence about literal names to the opening of chapter 4. The run before the first table grew to 485 words.
The opening word list compared each term on the same attribute, so the draft made it a table. The table carries the same information and breaks the run.

A list of parallel items can make a run too long. Then prefer a table that the layout rules permit. Do not add a decorative break.
Draft `rhai-book-use-k90` made chapter 5's opening word list a table for the same reason. Its new column “In the review” carries information that the list did not have.

### L28. Keep one visual vocabulary and one editable source

Share colours, fonts, type scale, strokes, arrows and spacing across diagram types.
Record any reason for a notation-specific difference.
Give each figure one authoritative source and reproducible output.

**Source:** Background owner contract decisions of 2026-10-16 to 2026-10-18, including R10 in `book-read-one-k70`.
Contract §3 and [figure mechanics](book/figures.md) retain them.
The owner chose “Crisp” after comparing all nine figures.
**Ravel application:** Typst sources use shared layout and drawing modules, with one SVG and layout record per figure.
The earlier sketch style remains historical evidence.

### L29. Preserve meaning when changing a renderer or style

Compare entities, relations, branches, labels, keys and lifetime marks against the prior figure.
Check both the layout data and the rendered result.
A word-set comparison cannot establish position, multiplicity or visible text.

**Source:** Background `book-figure-viewing-check-k118` and `ravel-book-k101` in `figures.md`, 2026-10-17 to 2026-10-19.
Session evidence: `rhai-book-use-k72`, 2026-10-26.

**Ravel application:** Layout records separate geometry from drawing style.
The crisp restyle kept records unchanged. Later art checked semantic changes against the source and surrounding text.
Session `rhai-book-use-k77` found that Typst converted `--json` to an en dash in a figure.
Escape literal command punctuation and inspect the rendered label, not only the source.

### L30. Pin every input that can change a render

Pin the renderer, packages and fonts. Check their versions and digests before rendering.
Remove ambient fonts, package downloads and environment effects from the comparison.
Treat a fallback warning as evidence that the requested rendering did not occur.

**Source:** Background experiments recorded by `book-figure-retire-plantuml-k117` and `book-figure-viewing-check-k118` in `figures.md`, 2026-10-17.
Missing font families still rendered through fallback with exit 0.
**Ravel application:** `task setup` supplies the pins. `task docs:figures` renders offline from a private environment and fails on renderer diagnostics.
`task docs:figures:test` exercises corrupt pins, caches, imports and fonts.

### L31. Measure text where the reader sees it

Inspect the full figure and its key at chapter width, including every part of a tall figure.
Measure effective text size from the rendered width and viewBox.
Prefer wrapping and a taller sequence to shrinking labels or deleting explanations.

**Source:** Background `ravel-book-k101`, 2026-10-19, in `figures.md`. Session `rhai-book-use-k72`, 2026-10-26.
**Ravel application:** Figure mechanics target ordinary text near 12 pixels or larger at a 750-pixel column.
The full-size link supplies detail, but does not replace the chapter-width inspection.
The shared key needed a rendered measurement to expose padding that the layout measurement missed.

### L32. Keep figures understandable without selectable SVG text

Provide alt text, a caption, a prose explanation and a full-size link.
Keep these alternatives consistent with the figure's scope and omissions.
State book-specific conventions and departures from notation.

**Source:** Contract §3 and background `book-figure-viewing-check-k118`/`ravel-book-k101`, 2026-10-17 to 2026-10-19.
Session evidence: `rhai-book-use-k72`, 2026-10-26.
**Ravel application:** Typst writes glyph paths, so the figure cannot be the sole source of a fact.
The process-authority figure explicitly omits evaluation harness runs.
Cancellation arrows describe signal attempts rather than observed cleanup.

### L33. Report visual limits and size costs honestly

Name the browser, theme, viewport, page regions and full-size views actually inspected.
State the views that remain unchecked.
Record an exceeded benchmark as exceeded, with its accepted consequence.
Do not confuse compressed local bytes with measured network transfer.

**Source:** Background whole-book art, `ravel-book-k101`, 2026-10-19. Sessions `rhai-book-use-k72`/`k73`, 2026-10-26.
**Ravel application:** `figures.md` retains the glyph-path format despite the old 300 KB and 2 MB benchmarks.
Local Chrome observations do not establish GitHub rendering, all themes, new-reader comprehension or platform qualification.

### L34. Explain a decision to omit a visual

Record the reader question and what already answers it.
Distinguish an editorial choice from a restriction of the contract or a limitation of the medium.
Reconsider the choice when reader evidence shows that the existing explanation is insufficient.

**Source:** Background art records in `figures.md`, 2026-10-18 to 2026-10-19. Session `rhai-book-use-k72`, 2026-10-26.
**Ravel application:** Earlier passes retained tables instead of duplicate diagrams.
The owner's F2 and F5 later required new diagrams. That reader evidence governs the correction run.

## Prove what checks establish and collect reader evidence

### L35. Make every instrument demonstrate a failure

Check a known valid subject and a deliberately invalid subject with the same instrument.
For an absence claim, also find the class where it legitimately remains.
Do not trust a successful exit without checking what the command actually examined.

**Source:** Session evidence, `rhai-policy-k5`, `rhai-endpoints-removal-k64` and `rhai-book-use-k74`, 2026-10-25 to 2026-10-27.
Background figure porting records show a pattern that missed green arrows until a removed label exposed the omission.
**Ravel application:** Link, figure, digest and prose checks use planted failures.
Strict modes matter because the default book prose reports exit 0 despite findings.

Integration `configuration-contract-k37`, 2026-11-27, wrote a local anchor check that removed underscores from heading anchors.
It reported the valid anchor `#ravel_skill_directories` as broken. A planted broken anchor cannot show such a false alarm.
Include a known valid subject of each special form, such as an anchor with an underscore.

### L36. Enumerate the whole claim before classifying matches

Use the scope of the claim rather than a remembered file list.
Include dotfiles, root files, help text and summary layers when they fall within that scope.
Do not truncate lines before matching or rely on a growing list of suspected words.

**Source:** Session evidence, `rhai-endpoints-removal-k64`, 2026-10-26.
Its first search cut lines at 200 characters and missed obsolete CLI help.
**Ravel application:** The later token inventory found that help text.
This file's audit enumerates every running log, then classifies all owner/human matches.

Proof `rhai-book-use-k87`, 2026-10-28, corrected its inventory pattern before it relied on the result.
The first pattern allowed letters and underscores, so it omitted the codes `source_not_utf8` and `env_not_utf8`.
Include every character that the subject's identifiers permit. Test the extractor with an identifier from each character class, including digits.
This is evidence about the inventory instrument, not a missing reference entry. Both codes were already in chapter 6.

### L37. Freeze inputs before measuring

Finish edits before a check. Give one measurement one writer.
Digest every input before and after, including manifests, fixtures, tools and instructions that the check reads.
Compare repeated runs item by item rather than comparing totals alone.

**Source:** Sessions `rhai-llm-removal-k63`, `rhai-book-use-k27`, `k70`, `k71`, `k73` and `k74`, 2026-10-26.
**Ravel application:** Book proofs recorded unchanged subject digests and per-example outcomes.
Source changes during a run require a fresh measurement.

Draft `rhai-book-use-k90`, 2026-10-28, found a digest that compared two errors. In zsh, an unquoted `$D` with several paths stays one word. Thus, `shasum` failed before and after the run, and `diff` reported no difference.
Read the digest lines before you trust their comparison. An array, such as `"${files[@]}"`, gives one argument for each path.

### L38. Keep an unexplained failure unexplained

Retain failed output before a cleanup removes it.
Do not assign a later discovered cause to an earlier failure whose bytes are lost.
Separate source observations, reproduced defects and unexecuted test designs in the report.

**Source:** Background lost selection render and later metadata-only failures in `figures.md`, 2026-10-16.
Session review records `rhai-try-boundary-limits-k47` and `rhai-measured-reads-k52`, 2026-10-25.
**Ravel application:** The figure evidence retains the lost-render uncertainty.
Review findings distinguish source-derived counterexamples from executed reproductions and hand verification to integration.

### L39. Check actual link destinations and image loading

Check local files and anchors, then check each external destination separately.
Use a missing page, anchor or image to show that the check fails.
Before you correct a page for a reported failure, open one reported link by hand. A false failure is a defect of the instrument, not of the page.
Inspect the visible image as well as its load status.

**Source:** Sessions `rhai-book-use-k27`, `k70`, `k71`, `k73` and `k74`, 2026-10-26 to 2026-10-27.
**Ravel application:** The Rhai address ending in `/book/language/` returned 404 despite appearing in a search result.
Read 1 checked nonzero image dimensions with an absent-image control.
The browser's hidden mdBook zoom copy does not count as a second visible figure.
Draft `rhai-book-use-k82`'s first link script reported every same-page anchor of chapter 5 as broken, because it resolved the page without its directory. The built HTML had each id.

Draft `rhai-book-use-k83` found that mdBook gives the heading “`--exit-dir DIR`” the id `--exit-dir-dir`, with the two dashes of the option.

Owner F13, `rhai-book-use-k74`, 2026-10-28, asks for a link when the book mentions Grove.
Link each page's introduction of an external project to the authoritative entry point that its reader needs, such as its documentation or repository.
Keep the local explanation of why the project appears.
The Grove repository is `https://github.com/Linkuistics/grove`. The session opened that destination successfully on the same date.
Draft `rhai-book-use-k88` links Grove in chapter 1, the only page of chapters 1–3 that names it.

### L40. Keep checker rules distinct from editorial judgement

Check what a rule actually governs. Preserve quotations, code identifiers and historical records as such.
Read advisories in context rather than changing meaning to remove them.
A checker needs an explicit scope and a test when that scope changes.

**Source:** Session `rhai-book-use-k69`, 2026-10-26.
The word `binding` appeared on a glossary `_Avoid_` line that names a rejected word.
**Ravel application:** `ste.md` records that the two word checks exempt those lines while other rules still apply.
The checker has a control and a mutation for that exemption.
Book-specific and general prose checkers cover different surfaces.

Draft `rhai-book-use-k88`, 2026-10-28, found that the general prose checker applies a departure marker to one line's scope.
A marker before a table covers only the header row. A problem in a later row stays reported. A reworded line moves the report to the next occurrence.
Put the marker at the reported line, with the reason, or reword where the meaning permits.

Proof `rhai-book-use-k78`, 2026-10-28, checked the figure layout records as
well as the chapters. The chapters passed, but the new figure labels still
had semicolons. The figure text also repeated a literal diagnostic whose
words the checker treated as prose. The correction kept the full diagnostic
in the chapter and put the concrete selection labels in the figure.
Apply the prose contract to every delivered medium, and preserve literal
output where the medium can identify it as code.

Proof `rhai-book-use-k96`, 2026-10-29, found a disallowed “-ing” word in the new installed-files key.
The chapter text passed, but the figure layout record failed. Include generated figure text in the strict prose gate after a label changes.

Session `rhai-executable-book-examples-k100`, 2026-10-28, applies this scope rule to an example checker's build precondition.
The retiring worker's digest and installed path blocked examples that used only the Rust binary.
Scanning all Rust files also treated a newer integration test as a stale production binary, although Cargo could reuse that binary.
Define freshness by the inputs of the executable that the example actually runs.
Check both sides: a newer production input must refuse, and an unrelated newer test must pass.
The controls use a scratch checkout with independent timestamps, so they do not change the source they are measuring.

The fresh review found that a path pattern could include tests when the checkout had an ancestor named `src`.
Placing the scratch checkout under such an ancestor reproduced the false refusal.
Include the surrounding path in a control when a check uses path patterns.
Selecting source directories before traversal avoids this dependency.
The excerpt-checker controls also assumed that chapters 1–6 contained no excerpts after chapter 4 had gained one.
A control over a changing document should require valid excerpts without freezing their count.

Use a dedicated fixture for the separate case of a document with no excerpts.

Combine `harness-delivery-k6`, 2026-11-26, found a long-sentence report that depended on the line wrapping.
The same four-line paragraph gave a 28-word sentence as wrapped, and no finding when one line break was removed.
The paragraph on one line gave no finding either.
Controlled pairs with possessives and with a quotation across a line break did not reproduce it, so the cause is unknown.

When a report disagrees with your own count, bisect it in a scratch copy.
Join one line break at a time, and find the break that changes the report.
Reword the reported sentences, and do not mark a departure for a count that a reader does not see.

### L41. Keep reader evidence separate from mechanical and model evidence

Record the reader's words, location, progress, task performance and unreached material.
Label a stand-in reader and the limits of that substitution.
Stop at an early comprehension failure instead of treating a passed proof as a reason to continue.

**Source:** Background `book-read-one-k70`, 2026-10-16 to 2026-10-18. Owner agreement `rhai-book-use-k27`, 2026-10-26.
Session `rhai-book-use-k74`, 2026-10-27 to 2026-10-28.

**Ravel application:** Contract §4 requires both reads after proof.
The owner completed Part I, chapters 1–3, on 2026-10-28 and supplied findings F9–F16.
The owner reported no Part II progress, practical task performance or viewing surface.
It establishes no result for a developer new to Ravel.

### L42. Apply the pattern of a finding across its agreed scope

Extract the underlying explanation problem before correcting the quoted passage.
Check each page for the same problem.
Route corrections to the stage that owns them and finish the correction pipeline before the next dependent read.

**Source:** Owner, `rhai-book-use-k74`, 2026-10-27: “apply the patterns of these re-statements”.
The owner later extended those patterns to the entire book and chose “Parts I–II first”.
**Ravel application:** Contract §2 states the patterns from the owner's findings.
`rhai-book-use-k75` through `k78` correct chapters 1–6. `rhai-book-inside-k34` applies them to chapters 7–11 before Read 2.
Read 1 remains live for the re-review.

On 2026-10-28, the owner first chose to collect the remaining Parts I–II notes before one combined correction.
After the Part I review, the owner changed that choice: apply all lessons before the Part II read.
The second correction run now precedes that read. Keep the earlier choice as history and make the latest choice explicit in the handover.

## Communicate decisions and hand work to the next session

### L43. Record the owner's words separately from your interpretation

Quote the relevant words and date the decision.
Label what the session inferred, what the owner explicitly chose and what remains unknown.
Give changed requirements a durable home where future producers will read them.

**Source:** Sessions `plan-k1`, `llm-calls-through-harnesses-k58` and `rhai-book-use-k74`, 2026-10-24 to 2026-10-27.
**Ravel application:** The issue amendment, contract and running logs distinguish accepted choices from session readings.
“The result” read as “the rest”, tone within STE and the figure-key distinction remain interpretations.
L46 below assesses the proposed causal reading separately.

### L44. Make a question answerable and preserve its settled answer

State the trade-off, recommend an answer and give the evidence for it.
Ask for missing information that affects the decision.
Carry the answer into dependent artifacts instead of asking the same question again without new evidence.

**Source:** Session evidence, `plan-k1`, `rhai-llm-upgrade-proof-k21` and `llm-calls-through-harnesses-k58`, 2026-10-24 to 2026-10-26.
The abandoned upgrade proof records a second session asking again after the owner chose a design change.
**Ravel application:** Design task `rhai-policy-k2` explicitly consumes settled requirements without another interview.
The harness design states rejected alternatives and their consequences.
The repeated question supplies the lesson, not a claim that the owner endorsed it.

### L45. Give a handover enough context to act independently

Name the artifact, stable handle, source revision, concrete defect, owner and required check.
State accepted dependencies and the work that remains live.
Use the existing document pipeline when one already owns the whole document.

**Source:** Sessions `rhai-policy-increments-k40`, `llm-harness-replan-k60` and `rhai-book-use-k27` through `k78`, 2026-10-25 to 2026-10-27.
**Ravel application:** Task bodies carry specific findings and checks. Node briefs carry cross-chapter handoffs.
The split draft retained one copy-edit/art/proof pipeline.
Shared figure changes also identify the later chapter whose alternative becomes stale.

### L46. Report a causal claim only as strongly as its evidence permits

Separate an observed defect from a theory about why it arose.
Keep a useful hypothesis visible without presenting it as an owner decision or a measured cause.

**Source:** This session's assessment of `rhai-book-use-k74`, 2026-10-27.
**Ravel application:** Accept that short, compliant prose omitted explanations and that F1–F8 expose those omissions.
Reject “STE alone caused compressed, abstract prose” as an established cause. No controlled comparison supports “alone”.

The old “Terms” and “Stock phrasing” rules did encourage page dependence, as their text and F7 show.
Both recorded reads followed passing proofs and found comprehension problems. That supports L41, not a measured failure rate for all checks.

### L47. Keep the working copy and durable record reviewable

Inspect new tool output files before the commit and move incidental browser artifacts outside the working copy.
Use a focused commit message that names the task and the delivered change.
Record decisions when they settle rather than reconstructing a session narrative at the end.

**Source:** Session history from `plan-k1` through `rhai-book-use-k74`, 2026-10-24 to 2026-10-27.
The `documentation-lessons-k79` task lists a browser-written snapshot as a candidate lesson from k74.
**Ravel application:** The task's proposed snapshot lesson is precautionary session evidence, rather than an owner quotation.
The current commit history ranges from concise subjects to subjects that repeat long implementation inventories.
Put detailed evidence in task records, and preserve a useful subject and focused explanation for the next reader.

`configuration-contract-k19` reproduced the browser case on 2026-11-27.
The Playwright browser tool wrote `.playwright-mcp/` at the root of the workspace, and jj recorded its screenshots in the working copy.
The session removed them before its commit.

### L48. Capture lessons as they arise and keep later decisions current

Add each new documentation or communication lesson to the shared record when it arises.
Give it a transferable rule, a source, an evidence class and a concrete application.
Mark obsolete decisions beside their replacements.

**Source:** Owner, `rhai-book-use-k74`, 2026-10-27:

<!-- tc: off because these are the owner's quoted words -->
> By learnings I mean *all* the things about documentation and communication that we have learnt in this grove.
<!-- tc: on -->

**Ravel application:** The root brief and book contract require later sessions to extend this file.
The correction tasks and both later drafts repeat that duty.
The skill remains an “On the horizon” item until the owner chooses its home.

On 2026-10-28, the owner reiterated: “Remember that we want to generalise this feedback to construct a skill”.
The record must supply reusable authoring decisions, their scope and ways to check them, as well as the original observations.
The opening paragraphs state how to distil those decisions. The final skill covers the whole grove's lessons, including later reader findings.

### L49. Preserve source rights when recording a rule

State borrowed rules in your own words and cite their source.
Keep a source's distribution restriction distinct from permission to consult it.
Record the licence and the reason for fetching or retaining third-party material.

**Source:** Background `book-read-one-k70` and renderer records, 2026-10-17 to 2026-10-18, in contract §2 and `figures.md`.
**Ravel application:** The contract records the owner's local STE PDF, its digest and its distribution restriction.
It permits paraphrased rules with their numbers rather than committing the PDF or its text.
The contract also attributes the retained Google-style points and names their CC BY 4.0 licence.
The figure note records why the project fetches CeTZ and the licence of that dependency.

### L50. Use invented examples and explicit permission for live calls

Preserve the useful shape of an example without copying personal data or credentials.
Use dummy values to test sensitive output paths.
Before a live call, state its purpose and cost and ask for the required permission.

**Source:** Sessions `rhai-example-policies-k25`, `rhai-llm-call-scenarios-k67` and `rhai-harness-smoke-k66`, 2026-10-26.
The owner approved “Yes, one call per harness”.
**Ravel application:** Contract §1, “Examples policy”, keeps default examples on fakes.
The owner-shaped configuration script uses invented programs. The credential probes share a sentinel and read no real sign-in.
The real-call record preserves only the agreed answer shape and the information needed to reproduce the recipe.

### L51. Separate a prose conversion from a change of meaning

Convert existing prose to the agreed writing rules before the semantic edit.
Keep the conversion in its own change so a reviewer can assess meaning without unrelated wording changes.
For a large document, state which sections remain outside that conversion.

**Source:** Session commit messages `01654277d4f6`, 2026-10-24, `f24c5b3cc856`, 2026-10-25, and `3e9ee1002e42`, 2026-10-27.
Their task handles are `rhai-policy-k2`, `llm-calls-through-harnesses-k58` and `rhai-book-use-k74` respectively.
The first says that the separate change makes the later design diff show only meaning.
**Ravel application:** The glossary, job ADR, policy spec, root brief and contract prose section received separate conversions before semantic edits.
The prose checker and a read of each conversion diff establish the boundary.
Historical records and owner quotations retain their words.

### L52. Give real values before the reader can run the example

On a page before the reader can run the product, show real output as a labelled fragment of a recorded run.
Record the build, the date and the environment of that run in the task.
Choose environment values that keep the output short, and say in the label which parts change in each run.

**Source:** Session evidence, `rhai-book-use-k80`, 2026-10-27.
Contract §2, “Give a diagram and a concrete example”, asks for real values, and chapter 1 comes before the installation in chapter 3.
**Ravel application:** Chapter 1 shows the routing notice, the JSON `selection` member, two nested `RAVEL_EXIT_FILE` paths and the `end-session` failure from runs of the checkout build.
The nested run used `TMPDIR=/tmp`. Its label names the random parts of each path and the `/private/tmp` path that macOS shows.

### L53. Put the new explanation in the first draft of a correction run

When a reader finding applies to every page, size each draft by the pages that it reads in full.
Put the page that introduces the new explanation in the first draft.
Later drafts then restate that explanation in the same terms.

**Source:** Session evidence, `rhai-book-use-k75`, 2026-10-27.
Chapters 1–6 had about 4,870 lines, and chapter 4 alone had about 1,500 lines.
**Ravel application:** Draft `rhai-book-use-k80` takes Part I, because chapter 1 holds the new explanations of Rhai, a selection, the routing notice and `RAVEL_EXIT_FILE`.
Drafts `rhai-book-use-k81`, `rhai-book-use-k82` and `rhai-book-use-k83` take chapters 4, 5 and 6. Their task bodies name the passages that restate chapter 1.

### L54. Give a design reason only from its record

When an explanation needs the reason for a rule, find that reason in the specification or a decision record.
If no record states a reason, state the difference and its effect for the reader.
Do not write a likely motive as the design's reason.

**Source:** Session evidence, `rhai-book-use-k81`, 2026-10-28.
Three planned reasons in chapter 4 had no record.
They concerned the two bases of imports and measured reads, the capture of policy output and the prompt on standard input.
**Ravel application:** Chapter 4 says that an import and a measured read can find two different files from one relative name. It says that the arguments of a recipe stay the same for each prompt.
The draft's decision log names the specification sections that it read.

Draft `rhai-book-use-k83` removed its own motive for the reserved grant classes of chapter 6. The text now gives the description in the source: controls of a language runtime, of the dynamic loader or of Ravel.

### L55. Claim the order of two outputs when the order teaches the point

When the text explains that one output comes before another, make one claim cover both outputs.
A claim of two adjacent lines fails when their order changes. Two separate claims do not.
Show an order that the check cannot claim in a labelled fragment of a real run.

**Source:** Session evidence, `rhai-book-use-k82`, 2026-10-28.
The text routing notice precedes the launch, and the JSON notice follows the supervision attempt. Chapter 5 teaches that difference.
**Ravel application:** The notice example of chapter 5 claims the text notice and the fake agent's next line as one block. A changed character in either line failed the check.
The JSON notice holds values that change in each run, so a fragment of a real run shows the agent's line before the JSON document.

### L56. Inspect the rendered page after an edit beside a code block

An edit that ends inside a line can join the rest of that line to new text.
After a closing code fence, that join leaves the fence open, and the page shows the following prose as code.
Prose, break and example checks then read less text and still pass.
After such an edit, search the built page for raw Markdown, such as a fence or a heading marker.
Then compare the heading ids with the headings.

**Source:** Session evidence, `rhai-book-use-k83`, 2026-10-28.
**Ravel application:** In chapter 6, “`--json`”, a new fragment ended where an old sentence continued on the same line.
The built page showed the rest of the entry as code, and the heading “`end-session RESULT`” had no id. The STE, break and example checks passed.

The link check found the missing anchor.
The draft then searched the built HTML for lines with a fence, a heading marker or an escaped `tc` comment as their first text.
That search found the leak. After the edit that closed the fence, the same search found nothing.

### L57. Teach one concrete case before the general model

Give a particular task and real values first. Follow its actions to the result.
Then name the general roles and explain which parts apply to other cases.
Keep the same example through that transition, so the reader can connect each abstract statement to a known case.

**Source:** Owner F9, `rhai-book-use-k74`, 2026-10-28.
The owner explicitly preferred a concrete explanation followed by abstraction or generalisation.
**Ravel application:** Contract §2 now makes this order a whole-book requirement.
Draft `rhai-book-use-k88` opens chapter 1 with “Follow one code review from request to result”, before the roles.
The next section, “What the review shows about every session”, maps each general role to its part in the review. Chapter 2 opens with the same review.

Draft `rhai-book-use-k89`, 2026-10-28, applied the rule to a general model in a later chapter. Chapter 4's order of an evaluation now follows chapter 1's review request, with its real kind, program and routing notice.
Then one sentence says that every evaluation follows the same order. The interactive section carries the same review to its results, `approved` and `changes-needed`.

Reuse the earlier concrete case where a later page generalises it. The reader then meets known values, not a new example.
Explain each term that the concrete trace uses before the trace, even when a fuller explanation follows it.

Draft `rhai-book-use-k90`, 2026-10-28, opened chapter 5 with chapter 1's review: its command, its result, its status and the orchestrator's next action.
The chapter's term table and order table then have a column “In the review”. Each general word and each row keeps a known value beside it.
A column of the earlier case's values connects a general table to that case without a second explanation.

Draft `rhai-book-use-k91`, 2026-10-28, applied the rule to the lookup chapter. Chapter 6 opens with chapter 1's review request and its result, then gives its word table with the column “In the review”.
Its fragments now show the review's prompt file and result. Thus, a reader who enters at any entry meets the same values as in chapters 1 and 5.

### L58. Explain the task, its completion instruction and the use of its result together

When the reader needs to understand a caller's complete task, naming only the requested work leaves the result unexplained.
Show the instruction, the possible results, the condition for each result and the caller's next action.
Distinguish the task's chosen result words from meanings that the underlying tool enforces.

**Source:** Owner F9, `rhai-book-use-k74`, 2026-10-28.
**Ravel application:** The proposed review example names files and tells the LLM when to send `approved` or `changes-needed` with `ravel end-session`.
The explanation then says what the orchestrator does after each result. These two words are the session's proposed example, not the owner's required vocabulary.

Draft `rhai-book-use-k88` shows the prompt file, a table of its four parts and a real run with a fake agent.
A table then gives the orchestrator's action for each outcome. The outcomes also cover an unexpected value and a failure status.

Draft `rhai-book-use-k90`, 2026-10-28, made the caller's side executable in chapter 5.
A complete example runs an orchestrator script. The script checks the status, reads the result and requests a `fix` session for `changes-needed`.
When the example's command is the caller and not the product, say whose output the output block shows. The block then shows the orchestrator's lines, not Ravel's result stream.

### L59. Prefer familiar terms and qualify them where precision matters

Use the reader's familiar term when it describes the concept accurately.
Add a qualifier when two different artifacts would otherwise share one name.
Reconcile the glossary and dependent terms when the preferred name changes.
Keep literal interfaces exact, unless the product change also owns those interfaces.

**Source:** Owner F10, `rhai-book-use-k74`, 2026-10-28, prefers “configuration” to “owner policy”.
**Ravel application:** Contract §2 requires that replacement in reader-facing prose.
The session proposes “configuration script” for the Rhai file and “settings” for the JSON values.
The proposal preserves the distinction between executable choices and host limits.
Draft `rhai-book-use-k88` adopted those words, with “Rhai worker” and “selection context”. L63 gives the reasons and the scope.

### L60. Put format versions where the reader needs them

Do not attach a version label to each mention of a familiar data format.
Name the document's purpose in the explanation. Put exact version fields in examples and in the entry that teaches their required values.
This removes incidental detail without changing the interface that the reader must use.
Draft `rhai-book-use-k88` recorded the rule in `ste.md`, “JSON documents”. Chapters 1–3 now say “JSON routing notice” and “JSON data”.

**Source:** Owner F11, `rhai-book-use-k74`, 2026-10-28.
**Ravel application:** The next correction removes incidental “version-1 JSON” and “version-2 JSON” labels from prose.
Exact `schemaVersion` values remain in executable examples and the reference.
This boundary is the session's interpretation of the request, not a request to change the JSON protocol.

### L61. Use headings that state their subject in familiar words

A heading must help the reader predict the subject, question or outcome of its section.
Name that subject in familiar words. Avoid unusual shorthand or metaphors that need the section's explanation before they make sense.
For a section about limits, name the relevant checks and their scope.
Read headings without their body text to check whether their subjects remain clear.
When a heading changes, reconcile its contents entry and inbound links as part of the same edit.

**Source:** Owner F14 and F15, `rhai-book-use-k74`, 2026-10-28.
**Ravel application:** The chapter 1 section covers platform checks, reader observations and publication surfaces.
The session proposes “See what we tested and what remains unchecked”. The draft owns the final title and its links.

The owner also found “The actors and their words” unusual and called “their words” jarring.
The session proposes “Who does what in a Ravel session” for chapter 2.
Both examples support descriptive headings. They do not impose one grammatical form on every document.

Draft `rhai-book-use-k88` adopted both proposals. It also renamed “Policy evaluation and supervision” and three other headings for the new terms.
It changed every inbound anchor in the book and the spec's citation of the chapter 4 title. A link check with a planted old anchor showed the change.

### L62. Name a familiar command instead of an abstract paraphrase

When the stated reader already knows a tool, use its ordinary command name to give a precise instruction.
Check the prerequisite agreement before treating the command as familiar.
Keep the action, its object and any required condition clear. Explain a command when the reader does not yet know it.
Plain language uses the reader's known vocabulary. It need not replace precise commands with longer descriptions.

**Source:** Owner F16, `rhai-book-use-k74`, 2026-10-28.
**Ravel application:** Chapter 3 says “then make it the current directory”.
The owner prefers “and `cd` into it”. Everyday shell use is a stated prerequisite, so the command makes the instruction more direct.
The correction belongs to the draft and copy-edit stages.
Draft `rhai-book-use-k88` writes “Create an empty directory for the example and `cd` into it.”

### L63. Reconcile a term across prose and product names

When a name that the reader sees changes, find every form that names the concept. Include its short form.
In Ravel, the bare word “policy” named the same concept as “owner policy”. A change of the phrase alone would give one concept two names.

Choose each qualified term in one shared record before any chapter changes.
Then each later draft uses the same words.
For a prose-only change, keep literal file names, options, codes and help text exact. Explain a retained name where necessary.
When the owner also requests a product rename, coordinate that implementation with its documentation and remove obsolete retained-name explanations.

Route each other surface to its owner. A glossary, a specification and command help can have different owners.


**Source:** Session evidence, `rhai-book-use-k88`, 2026-10-28, after owner F10.
The owner's words were “configuration” in place of “owner policy”. The qualifiers are the session's choice.

**Ravel application:** “Policy” occurred about 1,250 times in chapters 1–6. `ste.md`, “Configuration words”, and `CONTEXT.md` hold the term map.
The CLI option `--config` already matched the new term. `rhai-spec-reconciliation-k33` owns the specs, ADRs and README.
The CLI help is part of the product interface. `rhai-book-inside` owns chapters 7–11.

Owner F18 later requested the rename in filenames and arguments. `configuration-names-k92` owns the product change before the next book correction.

**Check:** Search each changed page for the old words. Classify each match as a literal, a quotation, a record of the decision or an omission.

Draft `rhai-book-use-k89`, 2026-10-28, applied the map to text that the reader sees in an example's output. A refusal `message` in an example script appears on standard error. Thus, it is prose, and it follows the map. The expected output of the example changed with it.
That draft retained Ravel's own diagnostic words, `VERSION` strings and labels as literals or identifiers.

The later product rename changes Ravel-owned names. It does not rewrite arbitrary owner-supplied data.

Session `configuration-names-k114`, 2026-10-29, extends this rule to comments and overloaded words.
Classify what each occurrence names before replacing it. An operating-system cancellation policy is not an owner configuration script.
A comment that names a historical JSON field or a deliberately rejected filename must retain that exact identifier.
Check both the remaining old tokens and the new replacement phrases: an old-token search cannot find a wrong new phrase.

The session reviewer found these errors in comments, the reference opening and a cancellation table. The mechanical corrections retain the existing contract.

**Additional session evidence:** `configuration-names-k113`, 2026-10-29,
changed diagnostic codes and JSON fields. Retained-name explanations in
chapters 1, 2 and 5 then became false, including an example that used a new
code to illustrate the old word. The implementation removed those explanations
and reconciled the field names in summaries, tables and executable output.
CLI checks carry old words through owner-supplied values unchanged. The frozen
comparison translates named fields and exact known messages, rather than
replacing words throughout the captured data.

Draft `rhai-book-use-k118`, 2026-10-29, found two old-name explanations that the rename had made false. Each contained only new tokens.

Chapter 6 said that the words “the configuration script” in a diagnostic are Ravel's words for the configuration script. Before the rename, the diagnostic said “policy”.
It also said that Ravel does not select `config.rhai` as a default. Before the rename, the default was another file. Now `config.rhai` is the default.

An old-token search cannot find such a sentence. Search for a sentence that names the new term twice, or that denies a property of the new name.

The renamed headings of chapter 4 changed 102 inbound anchors in four other chapters. The draft changed only the anchors there. The link texts that quote old titles belong to the drafts that own those chapters.
**Check:** Search the old anchors in the whole repository. Run the same search on the parent revision as a control.

### L64. Run a recorded fragment again when its example changes

A fragment of a real run is not executed by the example check. Thus, a change to the example's files can make the fragment false, and every check still passes.
When you change an input that a recorded fragment shows, run the example again. Then copy the new values into the fragment and record the run.
Values such as a byte count, a digest, a duration or a source path change with the input.

**Source:** Session evidence, `rhai-book-use-k90`, 2026-10-28.
**Ravel application:** Chapter 5's notice example changed its refusal message and its prompt source for the review.
The real-run fragment of the JSON routing notice still showed the old script's byte count, its digest and `"promptSource": "argument"`. A new run gave the values that the fragment now shows.

**Check:** For each changed complete example, search the same section for a fragment that names a real run. Compare each value that depends on an input.

Draft `rhai-book-use-k91`, 2026-10-28, found the same defect in another chapter. Chapter 6 quoted chapter 5's review run in four fragments: the command, the script, the JSON routing notice and the failure document.
Draft `rhai-book-use-k90` changed that run and checked its own section. Chapter 6 still showed the old prompt, the result `continue`, 605 bytes and `"promptSource": "argument"`.
A reference page often quotes the examples of the teaching chapters. Thus, the search for a stale fragment covers the whole document, not only the changed section.

**Check:** Search the whole document for each name of the changed example. Search for its file names and its result too, for example “the review session of chapter 5”, `review-prompt.txt` and `changes-needed`.
Compare each fragment that a search finds.

### L65. Make a link text agree with what its destination now says

A link text names or describes its destination. When the destination changes, the link text can become false while the link still resolves.

After a heading changes, give each inbound link the new heading. Alternatively, name the part that it points to, such as a row of a table.
Replace a generic label that many links share, such as “Policy behaviour”, with the subject of each destination. The reader then knows where each link goes before following it.
When the text says that the destination describes something, read the destination and check that claim.

**Source:** Session evidence, `rhai-book-use-k91`, 2026-10-28.
**Ravel application:** Chapter 6 had six links to a renamed chapter 5 section with five different texts, such as “operational limits” and “platform limits”. Each now names the section or its row.

A note said that the linked section describes two cases. That section describes only one of them. The note now links each case to its own section.
Many table rows of chapter 6 used the label “Policy behaviour” for eight different sections of chapter 4. Each label now names its section.

**Check:** For each changed heading, list the inbound link texts. Classify each as the new heading, a named part or a stale description.
For a link text that states what the destination contains, read the destination.

The following checks apply the rules where a judgement has no standalone executable check.

| Rules | Contract section or check in Ravel |
|---|---|
| L01–L11 | Contract §1 and §2 define the reader and explanatory patterns. The owner's reads under §4 test the explanations. |
| L12–L18 | Contract §2 governs prose and terminology. Proof compares each behavioural summary with the normative documents named in §1. |
| L19–L25 | Contract §1 requires coverage inventories, runnable examples and exact excerpts. The example and excerpt tasks check their mechanics. |
| L26–L34 | Contract §1 names figure needs. Section 3 governs media. Figure comparison and visual inspection check different properties. |
| L35–L42 | Contract §1 requires coverage evidence. Section 4 separates reader evidence. The named checks need controls and unchanged inputs. |
| L43–L48 | The source audit below checks attribution. A read of task bodies and `jj diff` checks handoffs and incidental artifacts. |
| L49–L51 | Contract §2 records source restrictions. The prose checker and separate conversion diffs check writing changes before semantic edits. |
| L52–L53 | The draft's running log records each run that a fragment quotes. The node brief names each draft's pages and the passages that restate earlier ones. |
| L54 | The draft's decision log records the source of each reason that the text gives. Proof compares each reason with the normative documents. |
| L55 | The examples check compares each multi-line claim byte for byte. Proof reads each order that the text states against a claim or a labelled fragment. |
| L56 | A search of the built HTML for raw Markdown, and a count of headings against heading ids, follow an edit beside a code block. |
| L57–L62 | Contract §2 records the Part I findings of 2026-10-28. Draft applies them throughout the book, and proof checks the explanations, exact interfaces and links. |
| L63 | A search of each changed page for the old term, with each match classified. `ste.md` and `CONTEXT.md` hold the term map. |
| L64 | A search of the whole document for real-run fragments of each changed example, and a new run when an input that it shows changed. |
| L65 | A list of the inbound link texts of each changed heading, each classified, and a read of each destination that a link text describes. |
| L73 | For each observation of a demonstration, the value that the other role would give. |
| L74 | A list of the link targets outside `docs/book/src/`, each resolved from its page and checked against the built site. |
| L75 | For each complete example, the files that the product reads by the location of its executable, and the claimed lines that they can change. |
| L76 | For each excerpt and each named function of a walkthrough, the chain of calls from the entry point that reaches it. |
| L77 | For each question that a walkthrough answers about a runtime value, a claimed line of a complete example that shows the value. |

### L66. Explain why unfinished work must stop

Before stopping unfinished work, state the condition that prevents further progress, its evidence, and the work that remains.
An incomplete task explains why it is not complete. It does not explain why the session cannot continue.
Record the explanation where the next session can find it. A crash can prevent the explanation, so retain independent exit evidence too.

**Source:** Owner question in `rhai-book-use-k85`, 2026-10-28, after two copy-edit sessions requested `grove-force-stop` with incomplete reads.
The visible transcripts stated that the reads were incomplete but did not say why the sessions could not continue. The owner asked for a way to debug that decision and requested the added instruction for this continuation.

**Ravel application:** A future force-stop explanation names the preventing condition, evidence, remaining work and why continuation or decomposition cannot resolve it. The task's running log preserves it.

**Check:** Read the explanation without the preceding conversation. It must distinguish the observed condition from an inferred cause and identify the next action.

### L67. Make setup visible and check the reader's sequence

When a tutorial asks the reader to prepare an example, name that example.
Show its workspace, file paths, contents and complete command.
Explain the purpose of each file. Distinguish what the reader creates from what an execution command creates.
Show the complete command before a table explains its parts. Explain differences between examples where they occur.

A tutorial check must account for the preparation that its runner supplies.
Associate each reader action with an instruction already encountered or a declared prerequisite.
Record an unsupported inference, missing tool or missing input instead of silently supplying it.
Preserve state between dependent steps and reset only where the tutorial specifies a reset.

**Source:** Owner finding F17 and the owner's intended TestSubject use, `rhai-book-use-k74`, 2026-10-28.
The owner reported that chapter 4's setup section did not identify the files and that its table did not make sense.
The owner wants TestSubject to execute tutorial steps in the specified environment and expose undeclared tools or expertise.
They clarified that it must check all instructions, prerequisites and context, and that an LLM reads the tutorial and decides what to do.

**Evidence:** The chapter's file blocks and complete command occur after the setup table.
Direct inspection of `scripts/examples.sh`, `run_example`, shows automatic parent-directory creation, file copying and executable permissions before any example command.
These mechanics are declared in `docs/book/examples.md`. They do not test whether a reader was told how to prepare those inputs.

**Ravel application:** Contract §2 requires a concrete setup sequence throughout the book.
Chapter 4 is a proposed first TestSubject case. TestSubject itself is still pre-development.
Its intended learner is an LLM that reads the actual prose and uses tools to perform the steps.
A parser, hidden fixture or prewritten action sequence must not supply the understanding or preparation that the tutorial is meant to provide.

The LLM can use declared prerequisite knowledge and explicitly referenced material. It must expose unsupported assumptions instead of silently correcting the instructions.

The first bounded LLM trial completed the example and found no material information gap, although the owner had reported confusing setup.
It used the later file blocks and the declared shell prerequisites. Its execution result was correct, but it did not identify the owner's context complaint.
Thus, procedural executability and instructional sufficiency need separate judgements. One model's successful derivation does not settle the latter.

The trial also read beyond its stopping boundary during a later citation lookup. Supply a physically bounded corpus when that boundary matters.

Proof `rhai-book-use-k96`, 2026-10-29, used physically bounded copies for a second trial in a separate leaf.
The LLM ran the revised first example once and reported no instruction gap. The supervisor checked the captured result and unchanged inputs separately.
The reader's first report described standard error before it read the captured output. Its unedited report and separate correction preserve that error.

Read each observation before reporting it. A plausible diagnostic is not evidence of the actual stream.
This trial supplies one model judgement and one execution result. It does not replace the owner's resumed read or establish novice comprehension.

**Check:** Follow the visible instructions from the declared initial environment, recording the source of every action and the resulting state.
Prove that a validator notices a missing setup step, a reordered dependency, an absent required tool and an incorrect output claim.
Separate observed execution from model judgements about prerequisite knowledge and from human-reader evidence.

Draft `rhai-book-use-k115`, 2026-10-29, applied the rule to chapters 3 and 4.
Each example now has a named directory, a tree of its paths, and a table of who makes each path and why. Numbered steps and a labelled fragment for `mkdir` and `cd` follow.
The table of the command's parts now follows the complete command. Each later example of chapter 4 has a paragraph that names its directory and its differences from the first example.

That draft also followed the visible steps in zsh, the default macOS shell. It saved the files without the executable bit, as a text editor does, and ran each example's blocks in one shell process.
Twelve of 13 examples matched exactly. The other differed only in the `<scratch>/work` substitution, which the page now explains.

A control that omitted `chmod` failed with status 126. This mechanical walk shows that the visible steps are executable. It is not evidence that a reader understands them.

Draft `rhai-book-use-k116`, 2026-10-29, applied the rule to chapter 5, where each example belongs to a different section.
The setup section lists the eight examples, their directories and the files to save. The tree, the path table and the command-part table stay at the first example, because its files need that section's explanation.
A reader can enter chapter 5 after chapter 3, so the section restates chapter 4's steps instead of a link to them.

The same walk ran the visible steps of all eight examples, and each matched exactly. The control without `chmod` failed seven of them.
It could not fail the confinement example, which has no `bin` directory. Choose a control that reaches each subject, or name the subjects that it cannot reach.

### L68. Write each example command for the reader's shell

An example checker often runs each block in a noninteractive shell. A reader types the same lines into an interactive shell, where some commands behave differently.
For example, `|| exit "$?"` stops a failed `sh -c` block early. In a reader's interactive shell, the same `exit` closes the shell.

Write each command so that it is safe and correct when the reader types it. Keep the checker's failure detection through the expected output and status.
Name the reader's shell when its behaviour matters, such as a continuation prompt for a multi-line loop.

**Source:** Session evidence, `rhai-book-use-k115`, 2026-10-29, during the F17 correction.
**Ravel application:** Chapter 4 removed `|| exit "$?"` from eleven preparation lines. Its interactive-routes loop now uses `|| break`.
A failed preparation still changes the next command's output, so the check still fails.

**Check:** Run the visible commands in the reader's default shell, after only the preparation that the page states. Then plant one omitted step and see that run fail.

### L69. Check a qualifier against the source, because it implies its complement

A qualifier limits a statement, and the reader then infers the opposite for the excluded case.
Thus, “never reads X from a terminal” tells the reader that Ravel reads X from other sources.
Check each qualifier against the source. Remove it when the behaviour has no such limit.

**Source:** Session evidence, `rhai-book-use-k116`, 2026-10-29.
**Ravel application:** Chapter 5 said that Ravel “never reads a prompt from the standard input of a terminal”.
`crates/ravel/src/inputs.rs` never reads a prompt from standard input at all, so the chapter now says that. The specification `configuration-evaluation.md` has the same narrow words, “terminal stdin”.

**Check:** For each “never”, “only” or “always” statement with a qualifier, find the code that enforces it. Read whether the code has the qualifier too.

Draft `rhai-book-use-k117`, 2026-10-29, found the same defect in a fragment label without a qualifier. Chapter 1 said that Ravel “does not read the words” of the prompt file. Ravel reads the file and gives its text unchanged to the configuration script. The label now says that Ravel does not interpret the text.

Proof `rhai-book-use-k96`, 2026-10-29, found the same false label in chapter 5's repeated review prompt.
The chapter 1 correction had not reached that copy. Distinguish a byte read from semantic interpretation in every repetition, including fragment labels.

Integration `configuration-contract-k37`, 2026-11-27, found the converse defect. A restriction without its condition reads as a rule for every case.
The first wording of the joined argument said that "any other operand of `..` raises an error". A reader could infer that ordinary Lua concatenation of a string and a number refuses.
The rule now puts its condition first: an operand that is the prompt marker. A probe showed that plain `..` still works.

### L70. Say when a command is not yet for the reader to run

A conceptual page before the installation can show commands as fragments. A reader who sees a command can try to type it, and the command then fails for a reason that the page does not give.
Near the top of the page, say that it has nothing to run. Name the first procedure that the reader runs.
At a command that looks complete, say what it needs before the reader can type it.

**Source:** Session evidence, `rhai-book-use-k117`, 2026-10-29, during the F17 correction.
**Ravel application:** Chapters 1 and 2 now say that each code block is a fragment. They name chapter 3, “Run the first session”, and its directory `~/ravel-first-session`.
Chapter 1's review request now says what it needs: an installed Ravel, the prompt file and a script with a rule for `review`.
Chapter 2 says that `ravel end-session changes-needed` fails with status 1 in the reader's own shell, because that shell has no result path.

**Check:** Read each command block of a page that comes before the installation. For each block, find the sentence that says whether, where and when the reader runs it.

### L71. Name the inputs of a real run when its values differ from the story

A real-run fragment can replace a part of the story that the book cannot run. For example, a fake agent replaces a real harness.
Its output then shows values that differ from the story. Say which inputs produced the run, and say which value each input changed.

**Source:** Session evidence, `rhai-book-use-k117`, 2026-10-29.
**Ravel application:** Chapter 1's review story says that the configuration chooses Claude Code. The real run's routing notice names the provider `local` and the model `fake`.
The text now says that the run used the chapter's own short script at its default path, and that this script selects a fake agent.
A label that said “the same session” for a separate `--json` run now says “the same request, run again with `--json`”.

**Check:** For each real-run fragment, compare each value in it with the story around it. Where a value differs, find the sentence that names the input that changed it.

### L72. Derive a reference list again from the code after a component is removed

When a component leaves the product, a reference list can keep the entries that the component needed.
A stale restriction does not fail an example, because no example uses the name that it refuses. Thus, every check still passes.
After a removal, find the code that defines each list in the reference. Compare the list with that code, item by item.

**Source:** Session evidence, `rhai-book-use-k118`, 2026-10-29.

**Ravel application:** Chapter 6 listed nine classes of names that a grant cannot use. They included `BUN_*` and four `NODE_*` names of the removed Bun worker.
`excluded` in `crates/ravel/src/environment.rs` refuses only `LD_*`, `DYLD_*`, `RAVEL_*` and `HARNESS_DISPATCH_*`. Its unit test asserts that the `BUN_*` and `NODE_*` names are grantable.
The help and the specification already named the four classes. The chapter now names them too.

The same read found that the installed-layout table lacked the notice file that the installation now places.

**Check:** For each list in a reference entry, name the source that defines it. Such a source can be a function, a constant or a manifest. Compare each item. A test that asserts the complement, such as names that stay grantable, is direct evidence.

### L73. Observe the property that tells two roles apart

A demonstration that two roles are separate must observe a property that differs between them.
When one executable has two roles, its name and its program path are the same in both. Such an observation cannot show which role acted.

**Source:** Session evidence, `ravel-book-inside-k329`, 2026-11-11.
**Ravel application:** Chapter 7's example shows that the Ravel CLI, not the Rhai worker, performs a harness run.
`ps -o comm=` gave `ravel` for the parent. The worker is the same binary, so that value would be the same if the worker were the parent.
The fakes now print `ps -o args=`. The Ravel CLI shows `ravel start-session`, and the worker shows `ravel-rhai-config-worker`.

**Check:** For each observation that a demonstration uses, name the value that the other role would give. If the two values are equal, choose another property.

### L74. Name a repository file outside the book instead of a link to it

A relative link from a book page to a file outside the book's source tree works in a checkout and on GitHub.
The built site does not hold that file, so the same link fails there.
Name the file and its repository path in code font. Keep the explanation on the page, so that the reader need not open the file.

**Source:** Session evidence, `ravel-book-inside-k329`, 2026-11-11.
**Ravel application:** The first draft of chapter 7 linked three decision records with `../adr/…`. That path was also wrong: the records are in `docs/adr/`, two levels up.
Chapter 6 already named a specification by its path, without a link. Chapter 7 now names each record and its path in the same way, and it restates each reason.

**Check:** List each link target outside `docs/book/src/`. Resolve each one from the page's directory. Then decide whether the built site holds it.

### L75. Find the example inputs that the checker's build does not have

An example check runs one build in one environment. A reader runs an installed product in another.
An input that only the installation has can change the reader's output while the check passes.
For each example, list the inputs that the product reads outside the command's own environment. Then make the example's claims independent of them, or say how they change the output.

**Source:** Session evidence, `ravel-book-inside-k329`, 2026-11-11.
**Ravel application:** A Homebrew installation writes `share/ravel/installation.json`. With no `skills.sources`, Ravel then reads the default skill directory, also under `env -i` with an empty `HOME`.
If that directory holds a source, the prompt gains a preamble. The checkout build has no record, so the examples check cannot see this.

Proof `ravel-book-inside-k311` tested all complete examples with a copied
executable, a real installation record and a valid default source. Eight
examples in chapters 4 and 5 failed while the checkout-build check passed.
The session examples now explicitly disable sources in their private
settings, and their setup and file inventories name that input. Chapter 7
uses the same settings rule. The retired-format example refuses before skill
resolution. The proof evidence records both builds' final results.

**Check:** For each complete example, name each file that the product finds through the location of its executable. Leave out files that it finds through `HOME` or the working directory. Compare a claimed line that such a file can change.

### L76. Check that an excerpt is still on the path that the text describes

An excerpt check shows that the quoted lines still exist in the file. It does not show that the described path still runs through them.
A change can replace a component and keep its old functions in the file.
A change can also remove functions that the text names, while the excerpts beside them still pass.
Trace each excerpt and each named function from the entry point, through the calls that the text describes.

**Source:** Session evidence, `ravel-book-inside-k330`, 2026-11-12.
**Ravel application:** Before this draft, chapter 8's 12 excerpts passed. Its evaluation section still named `evaluate_and_resolve`, `choice::judge`, `worker::evaluate`, `config::selected` and a TypeScript worker file.
None of them exists in 2.0.0.

The chapter now follows `choose_prepared`, `evaluate_and_resolve_rhai`, `rhai_worker::front::evaluate` and `worker::supervise`. Its path table names the function of each step, in the order of the calls.
`main` also no longer calls `Cli::try_parse_from`. The same chapter named it, and no earlier reader reported it.

**Check:** For each excerpt and each named function, name its caller on the described path, up to `main`. A name without a caller on that path is stale, even when its excerpt passes.

### L77. Answer a question about a runtime value with a claimed line

A walkthrough often answers a question such as “what does this function receive here?”. A reading of the source gives the answer for the reader's case only when every branch is understood.
A complete example that prints the value turns the answer into a claim that the examples check repeats.

**Source:** Session evidence, `ravel-book-inside-k330`, 2026-11-12.
**Ravel application:** The earlier chapter 8 said that the worker supplies `undefined` without a context, which is TypeScript. The Rhai source sends null in `request.context`, and `evaluate_with` passes it on.
The refusal example of chapter 8 prints `type_of(context)`, and the check claims `config stdout: The context is ().`. A control copy that claimed `map` failed.

**Check:** For each runtime value that the text states, find the claimed line that shows it.
If no example shows it, add the print to the nearest complete example.
Otherwise, say that the value comes from a reading of the source.

### L78. Measure a claim that a chapter changes little

A plan can say that a chapter changes little because its subject did not change. That statement is a claim about the code, and the plan did not measure it.
Compare the subject's source at the chapter's last thorough revision with the current source. Then read each statement of the chapter against the change.

**Source:** Session evidence, `ravel-book-inside-k331`, 2026-11-12.
**Ravel application:** The paused charter said that the runner was unchanged, so chapter 9 would change least.

From the book's last whole copy-edit, `b8903f3a8537`, `crates/keyed-launch/` changed in 19 files. The runner gained a third launch mode, `run_captured`, for harness runs. That mode has its own POSIX session, pipes, stop request and poll interval, and it installs no signal handler.
Chapter 9 named none of it. Its cancellation table, its launch-mode table, its signal-state section and its guarantees needed changes.

**Check:** Before you mark a chapter as almost unchanged, show the diff of its subject since its last thorough revision. Name each statement of the chapter that the diff can reach.

### L79. Show a precedence rule with a pair of runs that differ in one line

A rule such as “a signal wins over the deadline” is a comparison. One run shows only one side of it.
Two complete examples that differ in one line show both sides, and each run is a control for the other. A program in the example can make the timing deterministic, so the example needs no test harness.

**Source:** Session evidence, `ravel-book-inside-k331`, 2026-11-12.
**Ravel application:** Chapter 9's `ravel-parts-deadline` has a fake harness that writes a note at TERM and stays. The deadline alone gives `selection_timeout`, status 124.

In the second example, the fake's `trap` also sends TERM to its parent, the Ravel CLI. That TERM arrives after the deadline and before the kill grace ends, which is the case of the specification's scenario. The result is `selection_cancelled`, status 143, with `selection_timeout` under “original failure:”.
A control copy that claimed 124 for the second example failed.

**Check:** For each precedence rule that the text states, find the two claimed runs that show it. Name the one line in which they differ.

### L80. Treat the environment of a check as one of its inputs

A test suite reads the environment of the shell that runs it. An exported variable can then do the work that the code under test should do.
A mutant that removes that work still passes, and the suite fails for a reason that is not in the code.
Before a check that a book reports, name the variables that the suite or its fakes read from the environment. Run the check without them, or say that they were set.

**Source:** Session evidence, `ravel-book-inside-k308`, 2026-11-12.
**Ravel application:** The trial script of chapter 11 exported `HOMEBREW_NO_INSTALL_CLEANUP=1`, which the operator's notes ask for on each Homebrew command.
The fake `brew` of `scripts/release-channel.test.sh` logs that variable from its environment. The mutant that removes the export from `scripts/release-install.sh` therefore passed every control, and `task release:lifecycle:test` failed.
A second run with `env -u HOMEBREW_NO_INSTALL_CLEANUP` and no other change passed, and each of the 48 mutants failed a control. Chapter 11 now tells the reader to run the suite without the variable.

**Check:** For each suite that a chapter reports, list the variables that the suite's fakes read. Run the suite once with each one set and once without, and compare the results.

### L81. Check each “not yet” statement against the current state

A limit such as “no release carries the book yet” names an event that has not happened. When the event happens, nothing fails, and the statement stays.
It then tells the reader to avoid a resource that exists, such as a published book.
For each statement with “yet”, “until” or “no … so far”, find the event that ends it. Check whether that event has happened.

**Source:** Session evidence, `ravel-book-inside-k308`, 2026-11-12.
**Ravel application:** Chapter 3 said that no release carries the book, and chapter 11 said that the newest release tag, `v1.0.0`, has no `docs/book`.
The tag `v1.1.0` holds `docs/book`, its chapter 3 has the line `ravel 1.1.0`, and the site serves `https://linkuistics.github.io/Ravel/v1.1.0/` with HTTP 200.
Chapter 1 also said that the book on GitHub Pages stays unchecked until that release. The three chapters now say that 1.1.0 was the first release that carried the book. Contract section 1, “Omissions and unknowns”, still says that the site is unchecked until that release, and the proof stage received that case.

**Check:** Search the document for “yet”, “until” and “not … so far”. For each match, name the observation that would end the limit, and make it.

### L82. Map a waiting task's done-when list to the delivered work before you draft

A task file can wait while another workstream delivers the same document. The task then describes a state that no longer exists, and a session that obeys it drafts the document a second time.
Before you draft, find the commits that last changed the document and its subject. Map each item of the task's done-when list to the delivered text, its check result, or a gap.
Then diff the subject from the delivered proof to the current source. Only a change in that diff, or a gap in the map, needs new work.

**Source:** Owner evidence, `rhai-book-use-k74`, 2026-11-13: “I think this may already be done!”
Session evidence, `rhai-book-inside-k35`, 2026-11-14.
**Ravel application:** The draft task for chapters 7–9 still described a Bun worker and eight old excerpts.

A later grove had already drafted those chapters in `56dac027`, `f6ee3135` and `47c6422e`. It then copy-edited them, added figures and proofed the whole book in `424af53d`.
After that proof, only the version number in `Cargo.toml` changed under `crates/`, and the three chapters did not change. Each done-when item mapped to delivered text, and the four book checks passed again.

**Check:** For each done-when item, name the delivered location or the gap. Show the diff of the subject since the delivered proof, and name each statement that the diff can reach.

### L83. Check a transition's present-tense statements against the system that it changes

A procedure written during a transition describes the temporary state in the present tense, such as “the unversioned formula stays at the old version”.
Such a sentence has no “until” or “yet”, so the search of L81 cannot find it.
When the transition ends in an external system, such as a package tap, nothing in the repository changes, and every check still passes.
Before you approve such a chapter, read the current state of each external system that the procedure changes.
Then search the document for the values of the temporary state, such as the old version and the transition's own names.

**Source:** Session evidence, `rhai-book-inside-k36`, 2026-11-14.
**Ravel application:** The search of L81 in chapters 10 and 11 found one stale sentence, the checkout's version before the cut.
The tap's remote `main` then showed the promotion of 2.0.0 to unversioned `ravel`, with the deprecated `ravel@2`.
Chapter 11 still said, in the present tense, that Grove accepts only Ravel 1.x and that unversioned `ravel` stays at 1.1.0.

The chapter now tells the 2.0.0 transition in the simple past. It also says that each later cut selects `CHANNEL=unversioned`.
A search for `ravel@2` and `1.1.0` found the same state in chapter 3, chapter 6, the contract and the README. Draft `rhai-book-inside-k120` received them, because they are outside the chapters of k36.

**Check:** List each external system that the document's procedure changes, and read its current state. Search the whole document for each value of the temporary state. Classify each match as history, a rule or a stale present-tense claim.

### L84. Run each command with the values that an earlier procedure on the page gives

A page can show a value in one procedure, such as an install prefix. A later command can then use a placeholder for the same input.
The reader then uses the earlier value. A guard in the later command can refuse it, and no check runs that combination.
For each placeholder, find the earlier value on the page that the reader can use for it. Run the command with that value.

**Source:** Session evidence, `rhai-book-inside-k36`, 2026-11-14.
**Ravel application:** Chapter 10 installs into `target/install-trial`, then names `task smoke:pair OLD=… NEW=…`.
The pair script refuses a prefix inside the real home, and a checkout is usually there. The run with the chapter's prefix failed with status 201.
The chapter now states the rule and shows a prefix outside the home. The pair check passed with such a prefix.

**Check:** List each placeholder in the page's commands. Name the earlier value that the reader can use for it, and run the command with that value.

### L85. State the reason for each step, and check the reason again when its state ends

A step can depend on a temporary state for its reason, not only for its values.
When that state ends, the step can still succeed. Thus, a search for old values and every run still pass, and the reader does work that has no purpose.
A step without a stated reason cannot be checked in this way.

Give the reason for each step of a procedure where the step occurs.
When a state that a procedure depends on ends, read the reason of each step again. Remove the step, or write its new reason.

**Source:** Session evidence, `rhai-book-inside-k120`, 2026-11-14.

**Ravel application:** Chapter 3 told the reader to run `brew trust linkuistics/taps` before `brew install`.
The reason was that a versioned formula also loads the unversioned formula, and Homebrew refuses an untrusted formula.
After the promotion, the reader installs the unversioned `ravel`, which needs no other formula. A full name trusts that formula and records the trust.
The `brew trust` step still worked, but it trusted every current and future item of the tap for no reason. The draft removed it.

The same fragment set `HOMEBREW_NO_INSTALL_CLEANUP=1`, but the chapter gave no reason for it.
The draft found the reason in Homebrew's manual page. `brew install` upgrades an installed outdated formula, and the upgrade then removes old versions.
The chapter now states that reason, so a later check can find out whether the reason still applies.

**Check:** For each step, quote the sentence that gives its reason, or record that it has none.
For each reason, name the state that it depends on and read that state in the external system. Remove a step whose reason no longer holds, and run the procedure again without it.

### L86. Tell the readers of a frozen copy what changed

A release can publish a copy of a document that nobody can change afterwards, such as a book for each version.
An external change can then make an instruction in that copy stale, although the copy still names the current version.
Correct the current text. Also tell the readers who followed the old instruction what changed and what to do.
Name the frozen copy, the old instruction and the check that shows the new state.

**Source:** Session evidence, `rhai-book-inside-k120`, 2026-11-14.

**Ravel application:** The book of 2.0.0 on GitHub Pages has the version line `ravel 2.0.0`. It installs `ravel@2` and puts the directory of that formula on `PATH`.
The tap later deprecated `ravel@2` for `ravel`. A reader of that copy who has `ravel 2.0.0` sees no difference in the version check.
That reader's `PATH` then keeps `ravel@2` ahead of later upgrades of `ravel`.

Chapter 3 now names that copy and the old step. It tells the reader to remove the directory from `PATH` and check `command -v ravel`.

**Check:** List each frozen copy that the current text replaces, such as each published release of the document. Compare its instructions with the current text.
For each difference that an external change caused, find the sentence in the current text that tells the old copy's reader what to do.

### L87. Separate evidence of current behaviour from evidence of a transition

A check of the current system can pass after its earlier form has disappeared.
That result establishes what works now. It cannot establish that a conversion
preserved the earlier behaviour, or that an earlier file was kept unchanged.
When reporting a completed transition, name which claims require the earlier
input and say whether that input was available. Keep those claims open until
the input is recovered or the owner accepts a narrower completion criterion.

**Source:** Session evidence, `owner-policy-conversion-k39`, 2026-11-14.

**Ravel application:** The conversion task expected to compare `policy.ts`
under 1.1.0 with a candidate Rhai file under 2.0.0. The live directory already
contained the Rhai file and no TypeScript file. All 72 current routing checks
passed, including the secondary jj directory grant. The evidence report
separates those results from the unavailable old/new comparison. The owner
accepted the current verification and waived the historical comparison before
the task was closed.

**Check:** For each preservation or equivalence claim in a transition report,
name both compared inputs and the comparison result. If either input is
missing, state the narrower claim that the available check supports.

### L88. Resolve a skill's generic path against the component that owns the document

A shared skill can name a repository-relative path, such as `docs/research/<slug>-b.md`.
A product with several components keeps the documents of each component in its own directory.
Read such a path relative to the component that owns the subject.
When the task names a path, use the task's path.

**Source:** Session evidence, `harness-delivery-k6`, 2026-11-26.

**Ravel application:** The family skill of the research pack names `docs/research/<slug>-b.md`.
The session `harness-delivery-k5` therefore wrote survey B to the root `docs/research/`.
The combiner's task file named `launcher/docs/research/`, and the context map gives the root to product-wide records.
The combiner moved the file without an edit.

**Check:** For each new document, compare its directory with the path in the task file.
Also compare it with the component directories in `CONTEXT-MAP.md`.

### L89. Grade an agreement between two model-written sources by the independence of their evidence

Two surveys from models can agree because both read one vendor page, or because both repeat one training corpus.
An agreement on one source counts once.
For each load-bearing agreed claim, name the evidence class of each source.
Give a verdict: independent, shared source or single source.
Test a claim that rests on documentation alone with the installed artefact, where a test is cheap.

**Source:** Session evidence, `harness-delivery-k6`, 2026-11-26. The `grove-combine-research` skill states the rule: "Agreement without independent primary sourcing is a red flag, not a confirmation."

**Ravel application:** The combined survey `launcher/docs/research/harness-delivery.md` grades each agreement.
Both surveys took the Claude Code skill budgets from one documentation page, so the adapter measures them.
Survey B proposed a Gemini CLI system settings path from the tagged documentation.
One `gemini --help` run in a scratch home showed that the CLI skips such a file unless root owns it.

**Check:** For each agreed claim in a combined document, find both bases and the verdict.
For each verdict of shared source, find the measurement that a later step owes.

### L90. Record a silence only for a search that ran and a control that matched

A survey records "no primary source found" as a finding, so that a later reader skips that search.
That record is a measurement.
It needs a search that ran, the terms that it used, and a control that found a known item with the same instrument.
A helper's statement that it did not search is not silence. Run the search, or keep the question open.

A search can also read clean because the instrument failed.
Markup can split a quoted sentence in a fetched page, so remove the markup before you search for a quotation.

**Source:** Session evidence, `lua-runtime-k18`, 2026-11-26.

**Ravel application:** The build helper said that it did not search `mlua`'s issues for the `getrandom` link failure of Lua 5.5.
The first draft of `launcher/docs/research/lua-runtime-a.md` still listed that question under silence.
The session then searched for "getrandom" and "glibc", with "panic=abort" as a control that found mlua#628.
In the same session, two searches of raw HTML found no match for exact quotations from the Lua manual and the Luau sandbox guide.
Both quotations matched after the session removed the markup.

**Check:** For each silence entry, find its search terms and a control that matched.
For each quotation checked on a web page, find that the search ran on text without markup.

### L91. Search for a renamed record's old name, not only for its links

A rename of a decision record or a specification leaves citations behind.
A link checker finds only link targets. Prose can also name the old path in
code font, and it can quote the old title.
Search every document, brief and code comment for the old slug. Update the path
and the title together.

**Source:** Session evidence, `configuration-contract-k19`, 2026-11-27.

**Ravel application:** The record `configuration-script-uses-rhai` became
`the-configuration-script-uses-lua`. Two book chapters named the old path in
code font, and one quoted the old title. No link checker would see either.
A search for the old slug found them, and the release-channels specification
and two briefs.

**Check:** After a rename, search for the old slug. Find no match outside frozen
evidence and finished task files.

### L92. Keep a long code example out of a blockquote that a prose checker reads

A prose checker can read each line of a blockquote as prose, also inside a
fenced code block. A departure marker before the blockquote then does not reach
those lines.
Give a long code example a plain label paragraph, such as "Complete example",
and a fenced block outside the blockquote. Keep a blockquote for a short note.

**Source:** Session evidence, `configuration-contract-k19`, 2026-11-27.

**Ravel application:** The first draft of
`launcher/docs/specs/lua-configuration.md` put its Lua examples in
blockquotes. The checker reported long sentences on lines of Lua code.
Markers before the blockquotes did not accept them. The examples now follow
plain label paragraphs, as the 2.0.0 specification's code blocks do.

**Check:** Run the checker on the document. Find no finding on a line of code.

### L93. Split a specification along the boundary of a later removal

A part of a design that a later release removes needs a specification of its
own. The removal then takes away a whole file. It does not edit a shared
document, where a remaining rule can lose the clause that it depends on.
Keep the section titles of the shared specification stable, so that links and
code comments still find them.

**Source:** Session evidence, `configuration-contract-k19`, 2026-11-27. The
owner asked on 2026-11-26 that the removal of Rhai "doesn't entangle".

**Ravel application:** The Rhai sections of `configuration-evaluation.md`
moved to `rhai-configuration.md`. The Lua contract went to
`lua-configuration.md`. Ten of the eleven anchors that other documents cite
stayed in the shared specification. The one broken anchor, `the-rhai-worker`,
now points to the configuration worker.

**Check:** Find that each part a later release removes has its own document.
Check every anchor that other documents cite into the split documents.

### L94. Give a computed rule as one formula, with the default of each optional input

Prose such as "the smaller of A and B, less C" fits two formulas. A reader can
take C from the smaller value or from B alone.
Give the formula in code font. Name the source of each variable. Give the value
of each optional input that the formula reads.

**Source:** Session evidence, finding F4 of the review
`configuration-contract-k36` and its integration `configuration-contract-k37`,
2026-11-27.

**Ravel application:** The decision steps of
`launcher/docs/specs/lua-configuration.md` said "the smaller of `timeoutMs` and
the time that remains, less a reserve". Take 30 seconds left, a `timeoutMs` of
1 second and a reserve of 6 seconds. One reading skipped the run, and the other
gave it 1 second. `timeoutMs` and `sees` also had no default. The spec now
states `min(timeoutMs, ms − reserve)` and both defaults. Two neighbouring rules
chose the formula: the static warning and the default deadline of a harness
run.

**Check:** For each computed value, find one formula and a default for each
optional input. Compute one boundary case under every reading of the old prose.

### L95. Name an operator in words where no code font protects it

A prose checker reads each full stop as the end of a sentence. In plain text
without code font, such as a caption string in JSON, the checker then counts
the Lua operator `..` as two sentence ends.
In such text, name the concept that the operator builds. Keep the operator in
code font in the specification.

**Source:** Session evidence, `configuration-contract-k37`, 2026-11-27.

**Ravel application:** The captions of
`launcher/docs/design/lua-configuration/diagrams.json` are plain strings. A
caption that named `..` gave the checker a paragraph of 8 sentences. The
captions now say "a joined argument", the term of the specification.

**Check:** Run the checker on the captions through standard input. Find no
paragraph finding that an operator causes.

### Disposition of the task's candidate readings

These dispositions concern session analysis recorded in the task mandate. They are not additional owner decisions.

| Candidate | Disposition and rule |
|---|---|
| STE alone caused compressed and abstract prose. | Reject the causal claim. Accept the observed missing explanations. L12/L46. |
| The old term-link and restatement rules encouraged page dependence. | Accept from the old contract text and F7. L05/L10/L46. |
| R8 and F7 differ because keys and explanations serve different purposes. | Retain as the contract's interpretation, not a fresh owner quotation. L26. |
| Both reads found problems after proofs passed their checks. | Accept the two recorded observations. Do not infer universal checker coverage or a measured failure rate. L41/L46. |
| Reader commands need a private shell. | Accept from the inherited completion path described in k74. L22. |
| Figure and link checks need failing controls, including checks of external addresses. | Accept from the absent-image and 404 observations. L35/L39. |
| Browser snapshots belong outside the working copy. | Retain as a precaution from k79's candidate report. This session did not reproduce that browser write. L47. |

### L96. Check code citations of a specification after its sections move

A code comment cites a section of a specification by its title. When a
section moves to another specification, the comment still reads well, and no
build or test fails. Only a check of each citation against the headings finds
the stale reference.
List every cited title with its file, and compare it with the headings of that
file. Give the check a positive control: a citation that you know is stale.

**Source:** Session evidence, `lua-routing-k20`, 2026-11-27.

**Ravel application:** The Rhai sections of
`launcher/docs/specs/configuration-evaluation.md` moved to
`rhai-configuration.md`. The check found code that still cited
*The configuration module* and *Conversion at the boundary* in the shared
specification. It also gave false alarms. A requirement heading carries the
prefix "Requirement:", and one parenthesis can cite two specifications.

**Check:** Run the citation check after a split. Find the known stale
citation, and classify each other finding by hand.

## Owner-decision audit

The audit baseline is `0f16c8e38f8d`, before this leaf's own running log and this document.
It contains 80 Markdown task files and briefs, including live, DONE and ABANDONED records.
The source reading includes all 80 files. Of these files, 55 have a `Decisions (running log)` section.
The scan ends each log at its next level-two heading.

The reproducible search splits each log at every unindented `- ` line.
It also splits at lines with `**` as their first two characters.
This gives 575 segments, including list items within a larger decision.
A case-insensitive whole-word search for `owner` or `human` finds 97 segments.
These are search matches, not 97 owner decisions.
The complete reading also checks decisions without either word, including the “rest is agreed” consequences in k27.

The following 20 entries are the distinct owner decisions or findings about documentation and communication at the audit baseline.
One entry can settle several closely related requirements. Repeated reports of the same choice do not add entries.
This count excludes the earlier grove's background decisions and this document's own statements.

| Decision | Source and date | Recorded words or choice | Disposition |
|---|---|---|---|
| D01 | `plan-k1`, 2026-10-24. `rhai-policy-k2`, 2026-10-24 to 2026-10-25 | Provider keeps the model-origin meaning. No verbatim answer survives. | L13. |
| D02 | `plan-k1`, 2026-10-24 | A migration guide translates three policies and adds an LLM example. No verbatim answer survives. | Replaced by D05. L02 preserves the change. |
| D03 | `plan-k1`, 2026-10-24 | The owner approved the text of the separate Grove issue. | L03 and L43 keep caller conventions separate and preserve approved scope. |
| D04 | `rhai-policy-k2`, 2026-10-24 to 2026-10-25 | A design review precedes planning. No verbatim answer survives. | L18 and L45 retain document review and handoff ownership. |
| D05 | `rhai-book-use-k27`, 2026-10-26 | One-off manual migration, then “rest is agreed”. | L02. No migration chapter or TypeScript prerequisite. |
| D06 | `rhai-book-use-k27`, 2026-10-26 | “rest is agreed” accepts the retained prerequisites and Rhai teaching within chapter 4. | L01–L02. No separate Rhai tutorial chapter. |
| D07 | `rhai-book-use-k27`, 2026-10-26 | “rest is agreed” accepts unchanged chapter numbers. | L02. |
| D08 | `rhai-book-use-k27`, 2026-10-26 | “rest is agreed” retains both reader checkpoints. | L41. The owner retained both reads. |
| D09 | `rhai-book-use-k74` F1, 2026-10-27 | Characteristics, example and documentation at the first Rhai mention. | L04. |
| D10 | `rhai-book-use-k74` F2, 2026-10-27 | Explain selection and notice, with a diagram and example. | L05–L06, L26. |
| D11 | `rhai-book-use-k74` F3, 2026-10-27 | “to extend or modify the prompt” | L08. |
| D12 | `rhai-book-use-k74` F4, 2026-10-27 | Explain the desired harness/model/effort/prompt choice first. | L08. |
| D13 | `rhai-book-use-k74` F5, 2026-10-27 | Explain the inheritance mechanism with a diagram. | L07, L26. |
| D14 | `rhai-book-use-k74` F6, 2026-10-27 | Follow the launched program through termination to the returned result. | L09. |
| D15 | `rhai-book-use-k74` F7, 2026-10-27 | Repeat and restate. | L10. |
| D16 | `rhai-book-use-k74` F8, 2026-10-27 | “a more conversational tone where possible” | L11. |
| D17 | `rhai-book-use-k74`, 2026-10-27 | Apply the patterns before the re-review, later extended to the entire book. | L42. The later scope extends the same decision. |
| D18 | `rhai-book-use-k74`, 2026-10-27 | Record all lessons for a skill, clarified to include all documentation and communication. | L48. The clarification extends the same decision. |
| D19 | `rhai-book-use-k74`, 2026-10-27 | “Parts I–II first” | L42. The rest follows before Read 2. |
| D20 | `llm-calls-through-harnesses-k58`, 2026-10-25 to 2026-10-26 | “Also comment on issue 2” | L43. Publish the agreed amendment where the original requirements remain visible. |

Each row below accounts for the numbered search matches, in path order at the baseline.
A range includes every match in that range. “Session” denotes analysis or a report, not another owner decision.

| Match numbers | Source | Disposition |
|---|---|---|
| 1–7, 9–10 | `plan-k1` | Product cutover, capabilities, providers, test seam, confirmation, callers, release and task order. No separate writing lesson. L17/L21/L45 use their implications. |
| 8 | `plan-k1` | D02. |
| 11 | `plan-k1` | D01, raised here and settled in k2. |
| 12 | `plan-k1` | D03. |
| 13–14, 16–17 | `rhai-policy-k2` | Toolchain, isolation, run opt-in and settings. Product decisions, not separate writing lessons. |
| 15, 18 | `rhai-policy-k2` | D01 and D04. |
| 19–23 | `rhai-policy-increments-k3`/`k6` | Session planning and coverage statements. L17, L19, L24 and L45. |
| 24–27 | `rhai-policy-increments-k40`, `rhai-engine-limits-k45`, `rhai-try-boundary-limits-k46` | Session corrections to evidence requirements and guarantees. L15, L17, L21 and L41. No new owner approval follows from these reports. |
| 28–33 | `rhai-llm-anthropic-call-k55`, `rhai-llm-budgets-k18`, `rhai-llm-openai-types-k19` | API and accounting choices or proposed options. Product detail, with source discipline under L15/L20. |
| 34–36, 38–39 | `llm-calls-through-harnesses-k58` | Recursion, Rig removal and trust are product decisions. The catchable schema rule is explicitly a session choice. L15/L43 preserve their scope and attribution. |
| 37 | `llm-calls-through-harnesses-k58` | D20. |
| 40–45 | `rhai-llm-upgrade-proof-k21` | Product redirection and repeated reports of its fate. L44 records the communication lesson about the repeated question. |
| 46–54 | `llm-calls-through-harnesses-k59`/`k61` | Session review and triage of contracts. L15–L16 and L38. No new owner writing decision. |
| 55–57 | `llm-harness-replan-k60`, `rhai-llm-removal-k63` | Session smoke-task, tree and JSON-feature consequences. L17/L45 retain handoffs. |
| 58–59 | `rhai-endpoints-removal-k64` | Session glossary and search classifications. L13/L36. |
| 60–61 | `rhai-upgrade-task-k65` | Session test-seam statement and documentation handoff. L19/L45. |
| 62 | `rhai-llm-call-scenarios-k67` | Session correction of the notice guarantee. L15–L16. |
| 63 | `rhai-harness-smoke-k66` | Permission for two real calls. An operational choice, not a writing lesson. |
| 64–66 | `rhai-harness-smoke-k66` | Session measurements of sandbox home, sign-in and arguments. L20–L22. |
| 67–72 | `rhai-example-policies-k25` | Example placement, invented personal-policy shape, failure rules, translation and handoff. L02/L20/L21/L45. No new owner writing decision. |
| 73–75 | `rhai-book-use-k27` | D05–D08. The full reading also includes prerequisite and chapter-number consequences without an owner keyword. |
| 76–77 | `rhai-book-use-k69`/`k73` | Session terminology and read placement. L13/L41/L45. |
| 78–82 | `rhai-book-use-k74` | Mechanical checks, highlighter warning, private environment, handover and reader-evidence limits. L22/L39/L41/L45. |
| 83–88 | `rhai-book-use-k74` | D09–D14, the six passage findings. |
| 89–91 | `rhai-book-use-k74` | D15–D16 and their evidence-class introduction. |
| 92 | `rhai-book-use-k74` | D17. |
| 93 | `rhai-book-use-k74` | Session web checks, not an owner finding. L39. |
| 94–96 | `rhai-book-use-k74` | Session contract and routing reports. L10/L26/L42/L43/L45. |
| 97 | `rhai-book-use-k74` | D17–D19. The last segment contains the scope extension, skill clarification and sequencing answer. |

The full reading adds lessons that the keyword search cannot find by itself.
These include strict-check scope, stale references, source inventories, failed controls and visual evidence in the mechanics files.
L01–L51 identify their sources individually.

### Background audit and provenance

The earlier `book-read-one-k70` at `fa7b73f` is background throughout this file.
R1–R17 map respectively to L03, L14, L14, L04, L14, L09, L14, L26, L03, L28, L27, L09/L14, L09/L14, L03, L03, L09 and L25.
Its later choices resolve the caller pronoun, the result verb, STE scope, crisp style, prose-break threshold and release version.
It also records approved correction runs and acceptance of the reduced README and removed guides.
L12, L14, L18, L28, L41 and L42 retain those lessons.
The temporary “submit” choice has no current authority over “send”.

The source reading includes every current task and brief, the glossary, the five cited ADRs and all five book contract/mechanics files.
The full commit messages from `01bc4eec4416` through `0f16c8e38f8d` supply the current grove's history.
Current-grove dates follow the dated log where available. A two-day range preserves a commit/log date difference rather than inventing a precise conversation date.
Historical task paths remain available in version control after Grove removes its tree.

To reproduce the background read, run:

```sh
jj file show -r fa7b73f .grove/23-k55/39-DONE-requirements--book-read-one-k70.md
```

To inspect the current-grove messages, run:

```sh
jj --no-pager log -r '01bc4eec4416::0f16c8e38f8d' --no-graph -T 'commit_id.short() ++ " " ++ description ++ "\n"'
```

The audit search uses this algorithm against the baseline files:

```python
from pathlib import Path
import re
import subprocess

revision = "0f16c8e38f8d"
paths = subprocess.check_output(
    ["jj", "file", "list", "-r", revision, ".grove/**"], text=True
).splitlines()
counts = {"files": 0, "logs": 0, "segments": 0, "matches": 0}
for path in sorted(path for path in paths if Path(path).suffix == ".md"):
    source = subprocess.check_output(
        ["jj", "file", "show", "-r", revision, path], text=True
    )
    counts["files"] += 1
    heading = re.search(r"^## Decisions \(running log\)\s*$", source, re.M)
    if heading is None:
        continue
    counts["logs"] += 1
    body = re.split(r"^## ", source[heading.end():], maxsplit=1, flags=re.M)[0]
    starts = list(re.finditer(r"^(?:\*\*[^\n]+|- [^\n]+)", body, re.M))
    for index, start in enumerate(starts):
        end = starts[index + 1].start() if index + 1 < len(starts) else len(body)
        segment = body[start.start():end]
        counts["segments"] += 1
        if re.search(r"\b(?:owner|human)\b", segment, re.I):
            counts["matches"] += 1
            print(counts["matches"], path, index + 1)
print(counts)
```

The search count does not itself prove that the search found every semantic decision.
The full reading and explicit dispositions supply that additional check.
Future additions need their own date and audit scope rather than a silent change to this baseline count.

## Read 1 addition, 2026-10-28

This addition covers the owner's message after the resumed chapter 1 read in `rhai-book-use-k74`.
It preserves that message's six findings as F9–F14 in the task's running log.
It does not change the scope or counts of the baseline audit above.

| Finding | Owner evidence | Disposition |
|---|---|---|
| F9 | Explain the prompt, completion instruction, possible results and caller's next action. Teach a concrete case before the general model. | L57–L58 and contract §2. |
| F10 | Prefer “configuration” to “owner policy”. | L59. The session's proposed qualifiers remain distinct from the owner's words. |
| F11 | Remove version labels at incidental JSON mentions. | L60. Preserve required fields in exact examples and reference entries. |
| F12 | Explain the separate copy of Ravel and the reasons for it. | L07. Check the process mechanism and its purpose against the source and ADR. |
| F13 | Link Grove to its repository. | L39. The session checked that destination. |
| F14 | Replace the opaque heading about evidence limits. | L61. Preserve the section's distinct limits and reconcile its links. |

The owner also said, “I have read all of Chapter 1.” L41 records that progress separately from the unreported practical tasks.

The owner then chose “Collect the remaining notes first (Recommended)” before one combined correction run.
L42 records that sequence. It settles the correction timing while the reader checkpoint remains live.

The owner then reiterated the skill goal. L48 and this document's opening paragraphs now state the generalisation method and its limits.

The owner later completed Part I, chapters 1–3, and supplied two more findings.
F15 rejects the chapter 2 title's unusual shorthand. F16 prefers the familiar `cd` command to the abstract directory instruction.
L61 and L62 preserve those general lessons, with the Ravel corrections as examples.

The owner then said, “I would like you to apply all the lessons before I proceed to Part II.”
That instruction replaces the earlier timing choice. L42 records the current sequence: correct chapters 1–6, then resume the Part II read.

### L97. State the failures that a fallback does not cover

A specification that gives a fallback often lists the outcomes that use it.
A reader then assumes that every failure uses it. A failure outside the list,
such as a mistake in the configuration, has no rule. The implementation must
choose one in silence.
For each fallback, name the failures that it covers and the failures that it
does not cover. Give the code of each failure that does not use it.

**Source:** Session evidence, `lua-decision-k38`, 2026-11-27.

**Ravel application:** *A kind that a model routes* in
`launcher/docs/specs/lua-configuration.md` listed six outcomes of the run.
It did not say what happens when the harness entry of `ask` has no adapter.
The implementation refused as `route_unsupported`, with or without a
fallback, and the spec now states that rule. It also states that a menu route
keeps the reason that the owner wrote.

**Check:** For each fallback in a specification, list the failures that can
reach it. The text must give each one the fallback or a refusal code.

### L98. State how two ordered rules interact, and test each remedy by following it

A specification can give rules in an order, such as "refuse a collision" and
then "a field of the route replaces the field of a base". A reader expects the
later rule to settle the case that the earlier rule refuses. The order alone
does not tell the reader that the later rule never applies to that case.
Where a later rule seems to rescue a case that an earlier rule refuses, say in
one sentence whether it does. A remedy in a refusal message has the same
risk. Follow each remedy once, and check that the refusal goes away.

**Source:** Session evidence, `lua-bounds-k39`, 2026-11-27.

**Ravel application:** *Base routes* in `launcher/docs/specs/lua-configuration.md`
refuses two bases that set one field, and then lets the route's own field
replace a base's field. The owner agreed that no order settles a collision.
The code refused correctly, but its remedy said "set the field in the route
itself", which still refuses. An engine test found it. The remedy now says to
remove the field from one base, and the spec states the interaction.

**Check:** Find each case that an earlier rule refuses and a later rule seems
to allow. For each remedy text, write a test.
The test applies the remedy and expects no refusal.

### L99. Copy a sample refusal in a specification from a run of the built program

A sample of output in a specification has no check behind it. When the code
changes the format, the sample stays as it was, and every check still passes.
L64 covers a book fragment that goes stale after its example changes. Here, a
change to the code makes the sample stale, and the specification's own example
does not change.
Make a sample refusal from one run of the built program, and copy its line
exactly. When a change touches a message, run the sample again.

**Source:** Session evidence, `lua-bounds-k39`, 2026-11-27.

**Ravel application:** The sample in *Misspelt and invalid fields* of
`launcher/docs/specs/lua-configuration.md` was stale. It showed
`config.lua: kinds.review: unknown field "efort"`. The built Ravel prints `kinds.review.efort: unknown
field "efort"`, which names the field's whole path, as the rule above the
sample requires. The sample now copies the first line of that run.

**Check:** Run the case of each sample of output once with the built program.
Compare the printed line with the sample, character by character.

### L100. Run a citation check over every citing file, not over one change

A citation check that follows one change reads only what that change touched.
It finds the citations of the moved sections, in the source that the change
edited. A test comment cites the same sections, and the change did not edit
it. A citation can also name a section that the cited specification does
not hold at all.
Run the check of L96 over every source and test file, and over every cited
specification. Classify each finding by hand, because one parenthesis can
cite two documents.

**Source:** Session evidence, `lua-isolation-k40`, 2026-11-27.

**Ravel application:** `lua-routing-k20` ran the check of L96 after the split.
This leaf ran it again over `crates/ravel/src`, `crates/ravel/tests` and
`build.rs`. It found six Rhai tests that still cited *The Rhai worker*,
*Migration* or *The configuration module* in
`launcher/docs/specs/configuration-evaluation.md`. It also found three
comments in `inputs.rs`, `limits.rs` and `signal_state.rs` that cited
*Command interface*, *Bounded context* and *Execution and authority* in
`session-execution.md`. That specification has none of those sections.

**Check:** Run the citation check over all tracked source and test files.
Expect the false alarms of L96, and read each finding beside the headings.

### L101. Make the component the subject of a claim about what it adds

A specification said that a release with the Lua runtime "needs no separate
Lua installation, and the archives gain no file". The sentence meant the
runtime. Its subject was the archives, so it claimed a fact about every file
of the release. A later leaf added three Lua examples to the archives, and the
sentence became false although the runtime still added no file.
When a sentence states what one component adds or removes, make that component
its subject. A claim about a shared artefact, such as an archive, a manifest or
an installation, holds only until other work changes that artefact.

**Source:** Session evidence, `lua-packaging-k41`, 2026-11-27.

**Ravel application:** *Runtime and bindings* in
`launcher/docs/specs/lua-configuration.md` now says that "the runtime adds no
file to the archives". *Installed layout and delivery* in
`launcher/docs/specs/configuration-evaluation.md` lists the files of the
archives.

**Check:** For each sentence about a shared artefact, ask which work it
describes. When the answer is one component, rewrite the sentence with that
component as its subject.

### L102. Run the book checks in a leaf that moves or removes a tracked file

An implementation leaf moved `harness-table.rhai` from the examples directory
to the test fixtures. It changed the two tests that read the file, and
`task check` passed. Chapter 4 of the book still quoted the file by its old
path, so the excerpt check failed. `task check` runs no book check, so the leaf
saw no failure. The next leaf found it, because its own acceptance ran
`docs:excerpts:test`.

When a leaf moves or removes a tracked file, run `task docs:excerpts` and
`task docs:examples` before its commit, even when it changes no page. L23 says
to correct a moved excerpt in the same increment, and this check finds the
excerpt.

**Source:** Session evidence, `rhai-isolation-scripts-k43`, 2026-11-27. The
move was in `lua-packaging-k41`.

**Ravel application:** The excerpt label in
`launcher/docs/book/src/04-write-a-configuration-script.md` now names
`crates/ravel/tests/fixtures/harness-table.rhai`.

**Check:** For each moved or removed path, run the two book checks, or search
`docs/book/src` for the old path.

### L103. Explain code in a removable module's neighbour without the module

A unit-test leaf moved fixtures from the Rhai worker to the Lua worker. The
first comment in the new Lua fixture said that a route function runs "as a
Rhai `select` did". The isolation check of the Rhai module failed on that
comment, because a later major removes the Rhai module. After that removal, the
comment would explain the code by a reference to removed code.

When code sits beside a module that a later release removes, explain the code
by its own behaviour. Do not compare it with the module that leaves. Keep a
comparison in the running log or in the commit message, which record history.

**Source:** Session evidence, `rhai-isolation-unit-tests-k44`, 2026-11-27.

**Ravel application:** The comment in
`launcher/crates/ravel/src/lua_worker/fixtures.rs` now says that the function
runs in the evaluation phase, after the load phase.

**Check:** Run `task rhai:isolation`. In another project, search the code
beside a removable module for the name of that module.

### L104. Point from a removable module to its neighbour, never back

A test leaf moved Rhai cases out of shared test files into Rhai test files.
The first comments in the shared files named the new Rhai files, so that a
reader could find the moved cases. The isolation check of the Rhai module
failed on those comments. After the removal of the module, each pointer would
name a file that no longer exists.

When a removable module and a shared file refer to each other, put the
reference in the removable module. Its comment names the shared file, which
stays. The shared file explains its own cases and names no file of the
module. L103 covers a comparison with the module, and this rule covers a
pointer to it.

**Source:** Session evidence, `rhai-isolation-mixed-tests-k45`, 2026-11-27.

**Ravel application:** `rhai_diagnostics.rs`, `rhai_skills.rs` and
`rhai_hostile.rs` name `config_diagnostics`, `skills_launch` and `hostile`.
Those three Lua files name no Rhai file.

**Check:** Run `task rhai:isolation`. In another project, search the shared
files beside a removable module for the paths of that module.

### L105. Back a claim of absence with a check that finds the thing where it exists

The Lua specification said that a release needs no separate Lua installation.
The release smoke ran a Lua evaluation on each target, but a Lua evaluation
succeeds just as well with a Lua library from the system. The owner's Mac
holds LuaJIT, and the Linux floor image holds Lua 5.1 for `rpm`. So the
evaluation alone did not show the claim.

When a document claims that a product needs no X, name the check that shows
the absence on each target. The check must also find X in a subject that
holds it, in the same environment. Otherwise a check that cannot see X at
all reads the same as a product without X.

**Source:** Session evidence, `configuration-parity-k21`, 2026-11-27.

**Ravel application:** The release smoke lists the libraries that the dynamic
loader loads for `bin/ravel`, and none may be a Lua library. On Linux, the
same listing of the floor image's `rpm` must name `liblua-5.1`. The installed
Lua case returns `_VERSION`, which must be `Lua 5.5`. The shared
specification's *Installed layout and delivery* states the check.

**Check:** Run `task release:smoke`. Each target prints the number of
libraries and the control. In another project, find each "needs no" or
"without" claim in a specification, and name the check and its control.

### L106. State what each placement of a discovered file does to the owner's live setup

The owner comparison needed a Lua translation of the owner's `config.rhai`.
Ravel discovers `config.lua` and `config.rhai` in one directory and refuses
when both exist. The question about the location of the translation named
that effect: a copy beside `config.rhai` would stop each Grove session under
the next Ravel release. The owner chose the subdirectory at once.

A program can discover a file by its name or its place. When a question asks
where to put such a file, state what each option does to the owner's live
sessions. Say what happens now and what happens after the next release.

**Source:** Owner evidence, a choice in `configuration-parity-k21` on
2026-11-27. The owner chose `~/.config/ravel/lua/config.lua`, the recommended
option.

**Ravel application:** `task rhai:parity` reads the translation from that
subdirectory by default. The shared specification's *Test seams* gives the
reason.

**Check:** Before a question about a file location, list the programs that
discover files there. Give the rule of each program.

### L107. Measure the material before you adopt a limit from a standard

The Agent Skills standard limits a skill description to 1,024 characters. The
skill design measured the 64 installed skills first. One description, in the
third-party skill `quint:quint-modeling`, had 1,224 characters. The limit of
the standard would have made a real skill invalid. The specification took
1,536 characters, the length that Claude Code lists in full.

Before a specification adopts a limit from a standard, measure the material
that the limit will govern. State the largest real value beside the chosen
limit, so that a reader sees why the limit differs from the standard.

**Source:** Session evidence, `skill-contract-k22`, 2026-11-27.

**Ravel application:** The section *Descriptions* of the skill discovery
specification states the limit and the Claude Code length. The decision record
`a-skill-has-one-form` keeps the form that the measurement tested.

**Check:** For each limit in a specification, name the measurement behind it
and its largest real value.

### L108. Settle a mock-up that contradicts itself by an agreed rule, and say so

A configuration mock-up that the owner accepted held two comments that cannot
both hold. One said that a route's `applied` adds to the default. Another route
used `applied = {}` to remove the default skill. The owner had accepted the
density of the mock-up, not that contradiction. The skill design settled it by
the rule that the owner had agreed for the Lua contract: a route's own field
replaces the default whole. The running log records the contradiction and the
rule.

When a mock-up that an owner accepted contradicts itself, do not choose a
reading in silence. Settle it by a rule that the owner agreed elsewhere, and
record both the contradiction and that rule. When no agreed rule settles it,
ask the owner.

**Source:** Session evidence, `skill-contract-k22`, 2026-11-27.

**Ravel application:** The section *Defaults and replacement* of the skill
discovery specification states the rule. Its example route wants the default
skill and one more, so it lists both.

**Check:** Before a design builds on a mock-up, compare each comment of the
mock-up with the values of its examples.

### L109. Quote an agreement exactly, and say when no restatement came

At the agreement point of the skill design, the session asked the owner to
restate the decision in their own words. The owner wrote "I agree with your
recommendation". The running log quotes that reply and states that no
restatement came. The agreement therefore rests on the session's summary of
eight rules, which the owner accepted. A paraphrase recorded as the owner's
restatement would claim an understanding that nobody showed.

When an owner agrees without a restatement, quote the reply exactly. State
that the agreement rests on the summary that the owner accepted, and keep that
summary beside the reply.

**Source:** Owner evidence, the reply in `skill-contract-k22` on 2026-11-27.

**Ravel application:** The running log of `skill-contract-k22` quotes the reply
and lists the eight rules of the summary.

**Check:** For each recorded agreement, find the owner's exact words and the
summary that they answered.

### L110. Name the parts that a channel carries, not "everything"

The agreement request of the delivery design said that Codex and Gemini CLI
receive "everything" in one channel. Two views labelled the same part "texts".
The owner read those words as every skill body, and wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> We shouldn't force the agent to read all the skills - only unconditional skills and skill triggers should be in that file.
<!-- tc: on -->

The design already held that rule. The summary hid it behind a word that names
no set.

In a summary for a decision, replace "everything", "all" and "the texts" with
the list of parts that they stand for. Where a part has a limit, such as "the
description and file, never the body", state the limit in the same place.

**Source:** Owner evidence, the reply in `skill-delivery-contract-k46` on
2026-11-28.

**Ravel application:** The section *The preamble under Lua* of the skill
discovery specification states the rule. The views of delivery say "applied bodies" and
"available descriptions".

**Check:** Search each agreement request and each view label for "everything",
"all" and "texts". Name the parts each time.

### L111. Say which rules a restatement covers

The owner agreed the delivery design and restated one rule of it: "unconditional
skills in full, everything else as triggers only". The running log quotes the
answer. It also states that the restatement covers the content rule, and not
the channels, the hooks or the inspection commands. A partial restatement
recorded as a restatement of the whole decision would claim an understanding
that the owner did not show.

When a restatement covers part of a decision, quote it exactly. Name the
rules that it covers and the rules that it leaves out.

**Source:** Owner evidence, the reply in `skill-delivery-contract-k46` on
2026-11-28. [L109](#l109-quote-an-agreement-exactly-and-say-when-no-restatement-came)
covers an agreement with no restatement.

**Ravel application:** The running log of `skill-delivery-contract-k46`
records the restatement and its scope.

**Check:** For each recorded restatement, compare its content with the list of
rules that the agreement request summarised.

### L112. Compare each view with its specification before an agreement request

The session changed how a hook finds the delivery record: an option replaced
an environment value. The specification followed the change. The view of a
hook run and its caption kept the earlier rule, and the owner agreed the slice
with that view in place. The session found the drift only when it marked the
views as agreed.

Before you ask for agreement, read each changed view and caption beside the
section of the specification that it draws. Correct each difference first.

**Source:** Session evidence, `skill-delivery-contract-k46`, 2026-11-28.

**Ravel application:** The view `hook-run` of the skill discovery views now
names the option `--delivery`, as the specification states.

**Check:** For each view in a design discussion, name the section that it
draws. Compare each label with that section.

### L113. Make a fragment a faithful case or a neutral one

The hook fragment of the skill form described "Controlled-English writing
rules" and gave `session-start` an `inject` handler. The writing rules log each
new session and check an off switch, so that conversion would lose both. A
session that converts the pack could copy the fragment as its template. The
design review found the conflict, and the integration replaced the fragment
with a neutral skill.

When a fragment resembles a real artifact, make it the exact form of that
artifact, or give it neutral content. A plausible example of a real case that
is wrong teaches the wrong conversion.

**Source:** Session evidence, finding F3 of `skill-delivery-contract-k47`,
integrated by `skill-delivery-contract-k48` on 2026-11-28.

**Ravel application:** The hook fragment of the skill discovery specification
is now a skill for change notes. The section *Full skill support* states the
real form of the writing rules.

**Check:** For each fragment, ask whether it resembles a real artifact of the
repository. If it does, compare the two.

### L114. Give two equal headings a scope before a new one takes the anchor

The delivery slice added a heading "The preamble" above the Rhai heading of the
same text. The new heading took the anchor `#the-preamble`, and the Rhai
heading moved to `#the-preamble-1`. A shared paragraph still linked the first
anchor. Its link resolved and reached the wrong contract, so no link check
could find the defect.

Before you add a heading whose text the document already holds, give both
headings a scope. Then check each caller of the old anchor by its meaning.

**Source:** Session evidence, finding F8 of `skill-delivery-contract-k47`,
integrated by `skill-delivery-contract-k48` on 2026-11-28.

**Ravel application:** The skill discovery specification has the headings
*The preamble under Lua* and *The preamble under Rhai*.

**Check:** List the headings of a document that share a text. Each one
carries a scope.

### L115. State a computation of a vendor from its source, with a value that the vendor produced

The specification said that Codex hashes "the compact, key-sorted JSON of the
declaration". Codex hashes a normalised identity instead, with an event label,
an effective matcher and an effective timeout. An implementation of the
paraphrase would leave each hook untrusted on the pinned version.

When a design depends on a value that a vendor computes, state the exact input
from the vendor's source, and name the functions. Pin one expected value that
the vendor itself produced.

**Source:** Session evidence, finding F1 of `skill-delivery-contract-k47`,
integrated by `skill-delivery-contract-k48` on 2026-11-28.

**Ravel application:** The Codex section of the skill discovery specification
states the identity and the key. The acceptance of `codex-adapter-k26` pins a
hash that Codex reported.

**Check:** For each value that a vendor computes, find its source function and
a pinned value from the vendor.

### L116. Say which level a path variable names, with one resolved path

The design set `GEMINI_CLI_HOME` to the overlay of `~/.gemini`. Gemini CLI
takes that variable as the home of the user and appends `.gemini`, so the
overlay sat one level too high. The research had recorded the right level. The
specification showed no resolved path, so nobody compared the two.

When a variable names a directory, state the level that it names. Give one
value with the paths that the program then reads.

**Source:** Session evidence, finding F2 of `skill-delivery-contract-k47`,
integrated by `skill-delivery-contract-k48` on 2026-11-28.

**Ravel application:** The Gemini CLI section of the skill discovery
specification resolves `GEMINI_CLI_HOME=/session/root`. The glossary entry
**Session home** names the `.gemini` level.

**Check:** For each variable that names a directory, the specification shows
one resolved path.

### L117. Scope each clause of a section that serves two contracts

The section on the default skill directory serves Lua and Rhai. Its opening
gave each language its rule. Later clauses and one remedy kept the Rhai rule
alone, such as `"sources": []` to isolate a `HOME`. Under Lua, that remedy
does nothing. The paragraph on read access had the same defect with
`request.skills`.

In a section that serves two contracts, give each clause its scope, also each
example and each remedy. A scope in the opening does not reach a later clause.

**Source:** Session evidence, finding F8 of `skill-delivery-contract-k47`, and
a clause that `skill-delivery-contract-k48` found on 2026-11-28.

**Ravel application:** The sections *Default skill directory* and *Read access
and delegation* of the skill discovery specification scope each clause.

**Check:** In each shared section, search for each key or field that only one
contract has.

### L118. Move each reading of an open rule into the specification

The implementation of the skill form met five rules that the specification
left open. An example is whether the collapse of white space applies to a
description from metadata. The session chose the narrower reading of each and
recorded it in the running log of its task. That log disappears when the
grove finishes, so the next reader of the specification would meet the same
open rules.

When code settles a rule that the specification leaves open, state that
reading in the specification in the same leaf.

**Source:** Session evidence, `skill-sources-k23`, on 2026-11-28.

**Ravel application:** The sections *The metadata form*, *Descriptions*,
*Where a namespace comes from* and *`ravel inspect-config`* of the skill
discovery specification state the five readings.

**Check:** Before you retire an implementation leaf, compare its running log
with the specification. Each reading in the log is in the specification.

### L119. Let the function that names a type give its article

A refusal said "a description that is a integer". The message put "a" before
a type name that a function supplied. That function returned "integer",
"array" and "null" as well as "string".

When a message puts a generated noun after an article, the function that names
the noun supplies the article too. A test asserts one message with each
article.

**Source:** Session evidence, `skill-sources-k23`, on 2026-11-28. A unit test
found the fault.

**Ravel application:** `Node::kind` in `crates/ravel/src/skills/metadata.rs`
gives "an integer", "a string" and "a null value".

**Check:** Search the messages for an article in front of an interpolation.

### L120. Name each part that varies in a promise of exact bytes

The specification promised that the preview shows the exact bytes of the
prompt. The caller block of that prompt holds a nonce, and each run draws a
new nonce. A test compared a preview with a later run and failed on the
nonce alone.

When a document promises exact bytes, it names each part that changes
between runs. It also says which bytes of a frame belong to the delimiter.

**Source:** Session evidence, `preview-session-k50`, on 2026-11-28. A test
of the leaf found the gap.

**Ravel application:** The section *`ravel preview-session`* of the skill
discovery specification, and the help of the command, name the nonce. They
also say that the newline before each END line belongs to the delimiter.

**Check:** For each promise of exact or equal output, list each random or
time-based input of that output.

### L121. Mark a stand-in where the real value comes only from a run

Static inspection shows each menu route of a decision. A launch writes the
reason of a menu route without its own reason from the outcome of the run.
Inspection runs nothing. Its first draft left the reason empty, and the judge
of the route then reported a false `selection_malformed`.

When a report shows a value that only a later run can give, show a stand-in
that says so. Never leave the field empty, and never show a value that looks
like the real one.

**Source:** Session evidence, `inspect-config-routes-k49`, on 2026-11-28. A
trial run of the command showed the false refusal.

**Ravel application:** `ravel inspect-config` shows "FROM, the menu entry
NAME, as the decision chooses it". The section *`ravel inspect-config`* of
the skill discovery specification states that stand-in.

**Check:** For each field of a static report, ask which step gives its value.
Each field that a later run gives holds a marked stand-in.

### L122. Build the facts of a report once, and render each format from them

`ravel inspect-config` writes the same report as text and as JSON. Its
specification says that each JSON member holds the facts of its text
section. Two separate renderers can drift, and no reader of one output
notices a fact that only the other output holds.

When one command writes two formats of one report, build the facts once as
data. Then render each format from that data.

**Source:** Session evidence, `inspect-config-routes-k49`, on 2026-11-28.

**Ravel application:** `crates/ravel/src/skills/inspect.rs` and
`inspect_kinds.rs` build the sections Configuration, Harness entries, Budgets
and Kinds as JSON facts, and the text renders those facts. The three skill
sections of `skill-sources-k23` still have two renderers.

**Check:** Search each text renderer for a value that it reads from a source
other than the shared facts.

### L123. Put a new fact of an agreed report inside the member that it describes

The owner agreed the six top-level members of the JSON output of
`ravel preview-session`. A later adapter added the line about full skill
support. A seventh top-level member would change the agreed shape without
the owner. A reader who checks the members against the specification would
then find a member that the specification does not list.

When a specification lists the agreed members of a report, put a new fact
inside the member that it describes. Then name the nested member in the
specification.

**Source:** Session evidence, `claude-code-adapter-k25`, on 2026-11-28.

**Ravel application:** The JSON of `ravel preview-session` holds
`fullSkillSupport` inside `delivery`. The text shows it in the Limitations
section, as the specification states. The section *`ravel preview-session`*
names the nested member.

**Check:** For each new member of a report, find the list of members in the
specification. A new top-level member needs the owner's agreement.

### L124. Write a text for each reader that receives it

Ravel gave one short preamble to two readers. The main agent read it in its
prompt, and each delegate read it through a hook. The text said that the
system prompt held the applied skills. It told the reader to read the record
only when it could not see them. That was true for the main agent.

A Claude Code delegate has no such system prompt. In the real trial, a
delegate took the text at its word, never read the record and broke the
applied skill.

When one text reaches readers in different situations, check each claim
against each reader. A claim about what the reader can see, or already
holds, is true only for some readers. Write a separate text for a reader
whose situation differs, or remove the claim. A condition can ask the
reader to judge its own context. Then tell the reader what to do without
the condition.

**Source:** Session evidence, `claude-code-trial-k51`, on 2026-11-28. The
first real trial of the Claude Code adapter showed the failure.

**Ravel application:** Ravel's own SubagentStart hook gives the delegate
preamble. It says that the skills bind the delegate too, and it tells the
delegate to read the record before it acts. The short preamble stays in the
prompt of the main agent. The specification defines both texts in *The
preamble under Lua*.

**Check:** For each text that more than one channel delivers, list its
readers. Then read each claim as each reader. A real trial, not a fake
harness, shows whether a model obeys the text.

### L125. Name a serialised field by its name on the wire

The specification gave the recipe of the Codex trust hash from the source of
Codex. It named the timeout member of the hashed identity `timeout_sec`. That
is the name of the field in the Rust struct. A serde attribute renames it to
`timeout`, and the hash covers the renamed form. An adapter that followed the
text would compute a hash that Codex never trusts. Codex then skips each hook
without a message.

When a document states a format that a program serialises, name each member
as the serialised output names it. A declaration in the source can differ
from its output through a rename, a flattened member or a skipped value.
Check the recipe against an output of the program itself, not only against
its source.

**Source:** Session evidence, `codex-adapter-k26`, on 2026-11-28. The
app-server request `hooks/list` of Codex 0.172.0 reported a hash. Only the
member name `timeout` gave that hash.

**Ravel application:** The section *Codex* of the skill discovery
specification names the member `timeout`, and it says why the struct name
differs. A unit case of the adapter pins two hashes that Codex reported.

**Check:** For each serialised format in a document, find one output of the
program. Compare each member name with that output. A hash or a signature over the
format is the strictest comparison, because one wrong name changes the whole
value.

### L126. Say what a passing check isolates

The Codex trial passed its check that a delegate of a configured role follows
the applied skill. Ravel's own hook gave that delegate the delegate preamble.
The parent also forwarded the delivery record in its spawn message. Either
channel alone could give the same pass. A reader who sees only the name of
the check takes it as proof of the hook channel.

When a report records a passing check, state what the evidence isolates. Name
each other channel that could give the same result. If the run cannot tell
the channels apart, say so beside the result. A pass then claims no more
than the run observed.

**Source:** Session evidence, `codex-trial-k52`, on 2026-11-28. The parent's
reply said that both subagents received the question "along with the
required Ravel delivery instructions". Codex stored the spawn message
encrypted, so the record could not show its text. The trial of
`claude-code-trial-k51` met the same confound.

**Ravel application:** The running log of `codex-trial-k52` states that the
role delegate received the preamble through the hook. It also states that
the run cannot tell which channel led the delegate to the record.

**Check:** For each passing check, list the inputs that could produce its
evidence. If more than one input was present in the run, the record says so
next to the pass.

### L127. Give the unit of a shared field for each system

The spec described the hook declaration of three harnesses. Each declaration
has a member named `timeout`. The spec gave whole seconds for Claude Code and
Codex. For Gemini CLI it gave no unit, and a reader would carry the seconds
over. Gemini CLI reads the same member in milliseconds. A hook declared in
seconds there would time out a thousand times too early.

When a document compares one field across several systems, state its unit
for each system. A shared field name says nothing about a shared unit. Where
the source does not state the unit, say so beside the field.

**Source:** Session evidence, `gemini-cli-adapter-k27`, on 2026-11-28. The
hook reference in the bundle of Gemini CLI 0.71.1 gives "Execution timeout in
milliseconds (default: 60000)". A deliberate mutation that wrote seconds
failed the adapter test.

**Ravel application:** The section "Gemini CLI" of the skill discovery spec
states that the `timeout` of a Gemini CLI hook is in milliseconds. The
sections of Claude Code and Codex state whole seconds.

**Check:** List each numeric field in a comparison across systems. For each
system, find its unit or a sentence that says the unit is unknown.

### L128. Write down a predicted failure before the measurement runs

The trial of the Gemini CLI adapter checks that the agent reads an available
skill outside the working directory. The bundle of Gemini CLI 0.71.1 showed
that its file tools read only inside the workspace. The adapter adds no
workspace directory for the snapshots. So the real trial will probably fail
that check. A later session runs the trial, and it would otherwise meet the
failure without its cause.

Sometimes the source predicts the result of a later measurement. Then record
the prediction and its evidence in the handoff. The measuring session reads
the handoff first. A prediction is not a result. Keep the measurement, and
let it settle the prediction.

**Source:** Session evidence, `gemini-cli-trial-task-k53`, on 2026-11-28.
`Config.validatePathAccess` in the bundle refuses a read outside the
workspace directories and their read-only paths.

**Ravel application:** The running log of `gemini-cli-trial-task-k53`
predicts the failure of `available-skill-read`. The check keeps each read
attempt and its error in the report.

**Check:** For each check of a later measurement, ask whether the source
already predicts its result. Where it does, find the prediction in the
handoff and the evidence that the check records.

### L129. Let an instructed model read for a person, and label it as a stand-in

A judgement of clarity needs a reader who reads as a person would. The
owner's experience is that a model with the owner's skills reads well for a
person when an instruction asks for clarity. So a model may judge whether a
text is clear for a person. Instruct it with every recorded lesson about
documents and communication. Give it only the text, so that it reads as a
newcomer. Label its verdict as a stand-in's, as L41 requires.

**Source:** Owner, `review-method-k29`, 2026-11-29. Linkuistics/Ravel#8
records the session that showed it. The owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> I have found that when you (the LLM with my current skills) are instructed
> to make something clear, easy to read and understand, you can do a
> fantastic job
<!-- tc: on -->

**Ravel application:** In the corpus review, a fresh subagent inside each
adversarial review judged clarity for a person. Its shared instructions draw
on this record, issue 8, Grove's teaching and exchange rules and the writing
rules. On 2026-12-12, `clarity-kind-k74` turned the reviewer into the Grove
kind `clarity-review`. The reader instructions are now `reader.md` of the
skill `grove-clarity-review`. `skills/communication/docs/clarity-reviewer.md`
maps each lesson to a check, or gives the reason that it does not apply.

**Check:** Find the instructions that the clarity reader received. They name
the lessons, and the reader saw only the text under review. The report labels
the reader as a stand-in.

### L130. Convert upstream prose too, so that the skillset reads as one

A skillset that keeps upstream text verbatim mixes voices and rules. The owner
prefers one consistent skillset to literal upstream text. So convert adapted
upstream prose like the rest. Keep its licence notice with the text that it
covers. Its provenance comment then says "adapted" instead of "bundled
verbatim", and it keeps the upstream commit.

**Source:** Owner, `review-method-k29`, 2026-11-29: “Actually, I'm not
concerned about keeping upstream content literal. We need to make our skillset
consistent.”

**Ravel application:** The corpus review converts the interview procedure that
`grove-requirements` bundles from mattpocock/skills. The writing pack's cleanup
proposes a change to the writing rules' instruction never to convert upstream
text.

**Check:** Take each upstream passage in a skill. Find its converted form, its
licence notice and a provenance comment that says "adapted".

### L131. Test a rule that counts against the definition of what it counts

A rule that limits a count in each unit is only as strict as the definition
of that unit. The hook form let one block act in each turn. It also defined a
turn as the work after a prompt of the human or after the message of a block.
Each block therefore opened a new turn, so the limit never stopped a second
block. The views, the decision record and the owner's restatement all meant
one block until the next prompt of the human.

When a rule counts in each unit, apply it to the case that the rule exists to
stop. Read the definition of the unit for that case. If that case can open a
new unit, the rule limits nothing, so correct the definition.

**Source:** Session evidence, `hook-form-k132`, on 2026-12-05. The glossary
entry "Turn" and the section "The texts of a turn" of the skill discovery
specification held the old definition.

**Ravel application:** The glossary and the specification now define a turn
from a prompt of the human to an end that no block holds. After a block,
`texts` holds the texts after the message of the block.

**Check:** For each limit of one item in each unit, find the definition of
the unit. The item must not open a new unit.

### L132. Use a more explicit word instead of defining a new term

A defined term asks the reader to learn it and to keep it in mind. A person who
works in several domains at once cannot keep each domain's defined terms in
mind, as a model can. So when a term is unclear, replace it with a more
explicit word that the reader already knows. Do not resolve it with a
definition. Keep a coined term only when no explicit word does its job, and
give the reason. This lesson narrows L05: a local explanation serves only a
term that has no explicit word.

**Source:** Owner, `requirements-decisions-k84`, on 2026-12-05. A question to
the owner used the name "Grove's spine". The owner wrote three messages:

<!-- tc: off because the owner's words are quoted verbatim -->
> Spine is not a common usage for most readers.

> We should in general resolve ambiguous or unclear terms not by defining
> them, but by using more explicit and obvious terminology.

> The idea that better, more explicit terms are superior to defining new
> terms is a general rule. I know DDD focuses on term definitions, but for
> software engineers usings LLMs to build systems, we tend to work over a
> number of domains concurrently, and humans, unlike machines, are not good
> at remembering context apply defined terms. Better to not require new
> terms.
<!-- tc: on -->

For the spine, the owner suggested "common skills". The session used the
singular, "the common skill", because the spine is one skill.

**Ravel application:** The application of the requirements sitting replaces
the coined terms of the requirements skills with explicit words. Examples are
"the common skill" for "the shared spine" and "the full interview" for "a
full grilling". The task `explicit-terms-k141` changes the clarity reviewer's
instructions and the writing rule on project terms before the cleanup of the
research skills. The cleanup protocol of the corpus review carries the rule
to every later cleanup. The cleanup of Grove's core applies it to Grove's own
coined names, and the owner decides each new command name.

**Check:** For each term that a text defines, try a more explicit word in its
place. If the text keeps its meaning without the definition, use that word.

### L133. Put what a decision needs where the person will see it

A dialog can fail to show part of a question. In the requirements sitting,
the summary that the owner had to agree sat in the preview of an option. The
owner reported that the preview was not shown. So put everything that the
person must read to decide in the question text or in the message. A preview
can repeat that content, but it must not carry it alone.

**Source:** Owner, `requirements-decisions-k84`, on 2026-12-05: "preview not
shown". The session then showed the summary as text in its message, and the
owner agreed.

**Ravel application:** The requirements sitting showed its summary for
agreement as text in its message.

**Check:** Remove every preview from the question. The person can still
decide from what remains.

### L134. Quote a phrase with the grammar that it had in its sentence

A phrase that you lift out of its sentence can change its grammar. The
interview of `grove-requirements` said "Commit decisions and add leaves to the
task tree only after …", with "commit" as a verb. Quoted alone as "commit
decisions", the phrase read as if "commit" described the decisions. Quote
enough of the sentence to keep its grammar. Or name the phrase by its
meaning, such as "when decisions become binding".

**Source:** Owner, `requirements-decisions-k84`, on 2026-12-05:

<!-- tc: off because the owner's words are quoted verbatim -->
> yes, although I'm not happy with "commit decisions" - commit seems like an
> adjective, whereas I think you mean "committed decisions"?
<!-- tc: on -->

**Ravel application:** The approved text of the interview drops the word
"commit". It names what waits instead: a spec, a decision record or a brief.

**Check:** Read each quoted fragment alone. If it can be read as another part
of speech, quote more of its sentence, or replace it with its meaning.

### L135. Set each old phrase beside the plain words that replace it

A plain rewrite can drop part of what an old phrase said. A reader of the new
text alone cannot see the loss, because nothing marks it. So set each old
phrase beside the words that replace it. Then name what the old words carry
and the new ones do not. Restore each loss, or record why it goes. L12 gives
the remedy when a substitution loses meaning, and this lesson gives a way to
find the loss.

**Source:** Session evidence, `research-decisions-k87`, on 2026-12-06. The
cleanup `research-skills-k86` proposed plain descriptions for the four
research skills, and its review `research-skills-k146` flagged no loss. A
fresh subagent that read the decision question found two losses. "Merges"
replaced "union", which says that the combined document drops nothing. The
plain description of `grove-research-b` dropped "literature and prior art".
The owner chose the recommended option: the plain descriptions, with both
meanings restored.

**Ravel application:** The question on the descriptions listed each old
phrase beside its plain counterpart. The application `research-changes-k88`
writes the restored descriptions, and a review reads them.

**Check:** For each phrase that a rewrite replaces, write the old phrase and
the new one side by side. Name what the old phrase says and the new one does
not. Restore that meaning, or record why it goes.

### L136. Read a skill's description as the filter that chooses the skill

A harness lists each skill by its description, and the model decides from that
description whether to load the skill. So a condition in a description acts on
the whole skill. "For a repository that has not chosen its own", in the
description of a coding style, could make a model skip the style in any
repository with a configuration file. The model would then also lose the
defaults that the configuration does not set. Put a condition that limits
single rules in the body, where the model reads it after it loads the skill.

**Source:** Session evidence, `engineering-decisions-k92`, on 2026-12-06. The
cleanup `coding-styles-k89` proposed the phrase for the six coding styles, and
its review found no fault in it. A fresh subagent that rehearsed the decision
question predicted the skip. The owner chose the descriptions without the
phrase.

**Ravel application:** Each coding style's description says that it is the
default coding style for its language, and that the repository's own
configuration wins. It states no condition on the repository.

**Check:** Read each description alone, as a model that chooses skills. Name
each case in which the description makes the model skip the skill. In each
such case, the whole skill must truly not apply.

### L137. Say whether a changed rule covers new work or existing work

A rule that changes a default can read as an order to change existing work.
"Omit it in code that supports only Python 3.14 or later" can make an agent
remove `from __future__ import annotations` from working code. Code that reads
type hints while it runs can depend on the strings that the statement makes.
So say whether a rule covers what the agent adds, or also what already exists.
"Do not add it" leaves existing code as it is.

**Source:** Session evidence, `engineering-decisions-k92`, on 2026-12-06. A
fresh subagent that rehearsed the Python question raised the risk. The session
rewrote its text with "do not add". Later it changed its own "Do not use" to
"Do not add" for the same reason.

**Ravel application:** The Python style's item on the statement says "Do not
add".

**Check:** Take each rule that changes a default. Ask whether an agent could
read it as an order to change existing work. If the rule means new work only,
use a verb that says so, such as "add" or "write".

### L138. Ask for a general rule before the options that it would decide

Options inside an unstated rule make the person rebuild the rule from cases.
The engineering sitting put two version questions with their options: a
boundary for a Python statement, and the default Rust edition. The owner
declined them and stated one rule instead. That rule settled both questions.
It also reached four more version claims in the styles that no question named.
So when several questions turn on one unstated rule, ask for the rule first,
in plain words, and derive the cases from the answer.

**Source:** Owner, `engineering-decisions-k92`, on 2026-12-06:

<!-- tc: off because the owner's words are quoted verbatim -->
> Our rules should use latest version and best practices for each language
<!-- tc: on -->

**Ravel application:** The rule set the Rust edition to 2024, and it removed
the Python style's recommendation of the statement. The task
`current-coding-styles-k155` brings each version claim of the six styles to the
latest stable release.

**Check:** Before a question with options, name the general rule that would
choose between them. If the person has not stated that rule, and other
questions turn on it too, ask for the rule first.

### L139. Test a tool's behaviour, and treat its own description as a claim

A program's help and its tool descriptions are text, and text can drift from
the code. In `codebase-memory-mcp` 0.10.6, three descriptions disagreed with
the program's answers. No help listed `format` for `query_graph`, but the tool
accepted it. A description named the key `semantic_results`, and the answer
used `semantic`. Another named `next`, and the answer used `next_cursor`.

So check each version-dependent claim with a real call, and quote the field
names of the answer. Where the description differs, follow the behaviour, and
record the difference as an open point. This extends L20: the official source
of a command-line tool includes the tool's own answers.

**Source:** Session evidence, `codebase-memory-release-k156`, on 2026-12-06.
The session read the help of each tool and the MCP schemas, and then it ran
each rule of `using-codebase-memory` against an indexed export.

**Ravel application:** `using-codebase-memory` names `format` for the two
tools whose help leaves it out. Its record lists the three differences as an
open point.

**Check:** For each field name or parameter that a document quotes, run one
call that shows it. If the call and the description disagree, quote the call.

### L140. Keep a settled dispute visible in the report that it changes

When a person settles a dispute, the report must still show that the dispute
existed. The runner of the regression screen first counted each settled
verdict and then dropped it from the list of disagreements. So after the
owner settled 11 disagreements of the two judges, the report said "The judges
agree on each verdict". That sentence was false, and it hid the owner's
decisions from every later reader.

So list each settled item with the positions of both sides and the
settlement. A sentence about the state after the settlement says that no
dispute is open. It does not say that the sides agreed.

**Source:** Session evidence, `screen-run-k70`, on 2026-12-07. The session
saw the sentence in the regenerated report after it wrote the owner's
settlement.

**Ravel application:** `harness.py report` lists each settled verdict with
the verdicts of both judges and the owner's answer. Then it says "No
disagreement of the judges is open". `harness_test.py` checks both lines.

**Check:** After a settlement, read the report's summary of the dispute. Each
settled item appears with both positions, and no sentence calls it agreement.

### L141. Name the rule that produced the options, so the person can reject it

A question can hide the rule that chose its options. The first question of
the rule move put three homes for the rules on asking a person to decide.
Grove's placement record produced them, because it places a rule by the
session kinds that the rule binds today. The question did not name that rule.
The owner chose a home, and then rejected the rule after reading the summary.
The decision reopened, and five more questions followed.

So when a recorded rule produces the options, state the rule in plain words in
the question. The person can then reject the rule, and not only pick an
option. This is [L138](#l138-ask-for-a-general-rule-before-the-options-that-it-would-decide)
one step further: the general rule existed, but the person did not hold it.

**Source:** Owner, `core-rules-move-k94`, on 2026-12-07:

<!-- tc: off because the owner's words are quoted verbatim -->
> Are requirements the only time that you need to interact with the user? I
> would have have thought that interaction, communication, diagrams, language
> etc are more fundamental than a particular task, and more fundamental in
> some sense even than grove.
<!-- tc: on -->

**Ravel application:** `docs/adr/skills-are-layered-by-subject.md` places a
rule by its subject. `looper/docs/adr/corpus-rules-have-one-owner.md` gained a
layer test before its function.

**Check:** Before a question with options, find the rule that produced them.
Name it in the question, and accept a rejection of the rule as an answer.

### L142. Check each relative link of a file that moved

A relative link counts its steps from the file that holds it. When the file
moves to another depth, each link that leaves its own directory reaches a
different place. No error appears in the file, and a check that reads the
rules does not open the links. `configure-grove` had four links to Grove's
docs and assets. After the move from Grove's repository into `skills/looper/`,
each climbed to the wrong root and reached nothing.

So after a move, list every relative link that leaves the moved directory, and
open each target and anchor. This is [L39](#l39-check-actual-link-destinations-and-image-loading)
applied to a move: a link that worked before the move proves nothing after it.

**Source:** Session evidence, `looper-kinds-k99`, on 2026-12-09. The cleanup
resolved each link of the skill from its new place.

**Ravel application:** The four links of `configure-grove` now climb to the
repository root and enter `looper/`. The record of the skill lists them.

**Check:** For each moved file, resolve each relative link from the file's new
directory. Each target and each anchor exists.

### L143. Show what the person will see before you list the rules

The first explanation of a question on the reach of five rules listed the
rules in the skill's own words. The owner chose the recommended option, and
then asked for the explanation again. The second explanation opened with
what the owner sees in a session. It showed a coded question beside its plain
form, and it gave each option as what the owner receives and what it costs. The
owner then restated the choice correctly.

So open with the person's own experience and one concrete example. The rules
can follow.

**Source:** Owner, `looper-decisions-k100`, on 2026-12-09:

<!-- tc: off because the owner's words are quoted verbatim -->
> Please explain it to me again
<!-- tc: on -->

**Ravel application:** The later questions of that sitting took the form of
the second explanation.

**Check:** Before you ask, read the question as the person. Find the sentence
that says what they will see, and the example that shows it.

### L144. Ask for the choice and the sentence in one plain message

A dialog with options returned only the chosen option, although its question
asked for a sentence in a note. A plain message that asked for the choice and
one sentence brought back both, in one reply. So when a decision record will
hold a decision, ask in plain text. Then one reply carries the choice and the
person's own sentence.

**Source:** Session evidence, `looper-decisions-k100`, questions 1 and 8, on
2026-12-09.

**Ravel application:** That sitting asked each question that a decision record
would hold in plain text, and it kept the dialog for the other questions.

**Check:** At an agreement point, one reply can hold both the choice and the
sentence.

### L145. Name a skill for the activity that it lets the model do

The owner rejected names of things for new skills, such as `figures` and
`documents`, and chose names of activities. A name of an activity tells a
person and a model what the skill makes possible. A general noun can mislead
about the skill's scope.

**Source:** Owner, `looper-decisions-k100`, on 2026-12-09:

<!-- tc: off because the owner's words are quoted verbatim -->
> Skill names should be as specific as possible, avoiding misleading
> generality.

> I would like all skills to be named for the the activity it enables the LLM
> to do.
<!-- tc: on -->

**Ravel application:** The new skills are `communicating-clearly`,
`asking-a-person-to-decide`, `drawing-figures`, `writing-documents`,
`recording-decisions`, `writing-specs` and `keeping-the-glossary`. A task
renames the existing skills by the same rule.

**Check:** Read each skill's name as a phrase with a verb. It names one
activity, and no broader one.

### L146. Check a category's name against the domain's classifications

The design of the move placed general working rules in a folder named
"process". The owner then saw two meanings in the word: the development
process of a lifecycle, and the practices of implementation work. The owner
asked for an ontology of development. SWEBOK, ISO/IEC/IEEE 12207 and the
Essence standard agreed that such rules are practices of a team's way of
working, not steps of a lifecycle.

So before a word names a category, check it against the classifications that
the domain already has.

**Source:** Owner, `looper-decisions-k100`, on 2026-12-09:

<!-- tc: off because the owner's words are quoted verbatim -->
> We really need an ontology about development to work out where these
> things go - I'm sure people have worked this out and written about it.
<!-- tc: on -->

**Ravel application:** The working rules go to the engineering folder, as
practices that improve implementation work.

**Check:** For each category's name, find its term in an established
classification of the domain, or state why none fits.

### L147. State a rule for explaining as moves in an order

The owner observed that the order of a decision request, and the rules of its
checklist, match the Universal Refinement Grammar. That grammar represents how
authors explain technical subjects, as moves in an order, and the owner meant
it for this use. A rule stated as moves in an order is one that a grammar can
check.

**Source:** Owner, `looper-decisions-k100`, on 2026-12-09:

<!-- tc: off because the owner's words are quoted verbatim -->
> BTW: these sequencing and content rules are an exact match to the URG
> system, which is what I was intending it to be used for.
<!-- tc: on -->

**Ravel application:** The first line of the checklist of
`asking-a-person-to-decide` gives the order of a request. The coordination of skills through grammars stays
a later step of the root brief.

**Check:** A rule for explaining names its moves, and the order in which they
come.

### L148. Name the upkeep of a file with "maintaining", not "keeping"

The design of the move proposed `keeping-a-taskfile` for the skill that runs
and extends a project's Taskfile. It matched the earlier name
`keeping-the-glossary`. The owner accepted the other names and changed this
verb. In the session's reading, "keeping" can mean only to hold a thing.
"Maintaining" names the work that keeps a file current.

**Source:** Owner, `practices-move-k176`, on 2026-12-09:

<!-- tc: off because the owner's words are quoted verbatim -->
> the proposed are ok except that to 'maintain' is better than to 'keep'.
<!-- tc: on -->

**Ravel application:** The skill is `maintaining-a-taskfile`.
`skill-renames-k178` asks the owner whether `keeping-the-glossary` changes
too.

**Check:** For a skill that keeps a file or a record current, the verb of its
name is "maintaining".

### L149. Open a decision request with everything that agreement approves

The first draft of a question on a design opened with its options. A fresh
reader then took the decision as the number of skills and their names. It
missed that agreement also approved the split of each rule, the Grove text
that stays and the loads. The rewrite opened with those three parts, and a
second fresh reader stated each of them.

So when one agreement approves several things, name them all in the first
paragraph. Otherwise the reader takes the decision as the visible choice
alone.

**Source:** Session evidence, `practices-move-k176`, the two rehearsals of
its question, on 2026-12-09.

**Ravel application:** The question on the working rules opened with what
moves, what stays in Grove and how a session loads each skill.

**Check:** A fresh reader restates every part that agreement approves, and
not only the option that the person chooses.

### L150. Put a lesson where the next session will read it

A sitting asked for the owner's sentence in the text before a dialog with
options. Twice the dialog returned only the chosen option. A plain message
then brought the sentence in one reply. Lesson L144 recorded the same failure
two days earlier, and this record held its rule. But the sitting did not read
this record before its questions, and its skills and briefs did not carry the
rule.

So when a lesson changes how a session works, also put its rule in a text
that the session reads. That text is a skill that the session loads, or a
brief in its chain.

**Source:** Session evidence, `design-decisions-k106`, questions 2 and 6, on
2026-12-11.

**Ravel application:** The brief of the corpus review gained a note for the
remaining sitting, `skill-renames-k178`. The skill `asking-a-person-to-decide`
asks for the sentence "in the same message that asks for the decision". It
does not say that a dialog returns only the chosen option. The owner chose a
task, `sentence-in-plain-message-k207`, that adds the rule to the skill.

**Check:** A new session follows the rule of a recorded lesson without
reading this record.

### L151. Give a rejection a reason that shows when it stops holding

A decision record that names a rejected alternative can read as final. Then
nobody reopens the alternative when its circumstances change. A rule that
asks the writer to name what would reopen it needs foresight of each such
change. The owner asked instead for a reason so specific that any change
that makes it false reopens the alternative. A later decision can then reject
it again.

<!-- tc: off because the owner's words are quoted verbatim -->
**Source:** The owner, in `design-decisions-k106`, questions 3 and 8, on
2026-12-11: "We should maybe ensure that the rejection reason is *so
specific* that any change that invalidates that reason brings it back as an
option. We can always re-reject it, but at least we don't remain commited to
obsolete decisions."
<!-- tc: on -->

**Ravel application:** The merged format of decision records in
`recording-decisions`, which `design-changes-k107` writes. Its minimal record
asks for the specific reason for each rejection.

**Check:** For each rejected alternative, a reader can name a fact whose
change would make the reason false.

### L152. State a general rule in its general form, and keep the project's case in the project

A sitting drafted a rule for a general skill on design. The project's
decision record called the rule general design policy. But the draft named
the project's own cases, such as decision records, task trees and a status
word in a file name. So the owner read it as a rule about Grove's own
mechanisms. The redraft stated why the rule holds for any system, and it left
the project's details to the project's record.

So when a rule goes into a general skill, state it for any system. Keep the
project's choices in the project's own record. That record names the general
rule.

<!-- tc: off because the owner's words are quoted verbatim -->
**Source:** The owner, in `design-decisions-k106`, in the answer to its
summary on 2026-12-12: "I'm worried that the discussion of persistent files
is too specific to grove itself. It is a general architectural principle, but
you seem to be phrasing it only in relation to the grove mechanisms."
<!-- tc: on -->

**Ravel application:** The principle "Treat stored files as an interface" in
`codebase-design`, which `design-changes-k107` writes. The section "The
policy" of `docs/adr/project-data-has-one-naming-grammar.md` states Ravel's
application, and it names the principle.

**Check:** The rule reads true for a system that shares none of the project's
mechanisms.

### L153. Check each quotation of a delegated reader with a script before it enters a document

A lead split the reading of 19 skills among six readers of the same model.
Each reader returned its passages as a file, a line and a quotation. A script
looked for each quotation at its line in the installed file. All 254
quotations occurred in their files, and six gave a line that was off inside
the stated range. The lead's own draft then lost the code marks of one
quotation, and the same script found that fault.

So give every cited passage one form: a path with a line, then the
quotation. Run the script over the whole document before it lands. This
lesson applies L23 and L35 to work that a lead delegates.

**Source:** Session evidence, `skill-findings-k73`, on 2026-12-12.

**Ravel application:** `skills/communication/docs/research/skill-findings-a.md`.
The script checked each of its 172 cited passages.

**Check:** The script finds each quotation at its cited line. Before the clean
run, it reported a failure on a quotation that was known to be wrong.

### L154. Keep each quotation on one source line in a document that the writing checker reads

The checker of the writing rules masks a quotation in double quotes only
within one line of the source. It checks a quotation that wraps across lines
as the writer's own prose. A reworded quotation breaks L23, so the writer
cannot correct such a finding inside the quotation. Keep each quotation on one
source line, and let that line run long. Put a quotation that holds its own
double quotes in code font, which the checker also masks.

**Source:** Session evidence, `skill-findings-k73`, on 2026-12-12. A quoted
sentence of the owner's Jujutsu skill holds a semicolon. The checker reported
the semicolon while the quotation wrapped, and it reported nothing once the
quotation stood on one line.

**Ravel application:** `skills/communication/docs/research/skill-findings-a.md`.

**Check:** The checker reports no finding inside a quotation.

### L155. Check a delegate's claims about records against the records before they enter a document

A lead gave one delegate the reports of 30 reviews and asked for a summary of
the evidence. The summary named a handle and a commit for each claim. The
lead checked four claims against the reports before it wrote them into a
document. Two held. One was a misreading: the delegate said that a review cut
the reader's instructions short, but the review gave them whole, by design.
The lead could not find the fourth claim in the reports.

A quotation script cannot find such faults, because the claim is the
delegate's reading, not a quotation. So check a sample of the claims against
their records, and drop each claim that you cannot find. Say in the document
how many claims you checked and what you dropped. This lesson applies L46 and
L89 to a summary that a lead delegates.

**Source:** Session evidence, `clarity-kind-k74`, on 2026-12-12.

**Ravel application:** `skills/communication/docs/clarity-reviewer.md`, "The
evidence of the corpus review".

**Check:** The document states how many claims the lead checked. Each claim
in it names a record that holds it.

### L156. Decide a word pair for the whole file when the checker compares the whole file

The checker of the writing rules compares each group of verbs, such as
"start" and "launch", across the whole file. It reports only the first use
of the second word. A writer who rewords that one use exposes the next use,
and the finding moves instead of closing. So read every use of both words in
the file first. Then reword the real alternation, or mark one departure whose
reason names the distinction that the whole file keeps.

**Source:** Session evidence, `book-k279`, on 2026-12-20. Two rounds of edits
moved 14 of 26 findings to later lines before the edits decided each pair
for the whole chapter.

**Ravel application:** The `synonym-rotation` markers in the chapters of
`launcher/docs/book/src/`. "Launch" names the creation of the managed
process, and "start" names another process or step.

**Check:** Each `synonym-rotation` marker gives a reason for the whole file,
not only for the flagged line.

### L157. Put a marker before the first line of its paragraph

A departure marker is an HTML comment on its own line. In Markdown, such a
line inside a paragraph ends the paragraph, so the rendered page shows two
paragraphs. Put the marker before the first line of the paragraph that it
covers, or inside a table row. A script finds a misplaced marker: the line
before the marker is text of a paragraph.

**Source:** Session evidence, `book-k279`, on 2026-12-20. A helper reported
one marker in the middle of a paragraph of chapter 1. The script then found
two more, in chapters 6 and 11. All three came from the same conversion.

**Ravel application:** The chapters of `launcher/docs/book/src/`.

**Check:** No `<!-- tc:` line follows a line of paragraph text.

### L158. Search for a stale phrase across line breaks

A Markdown source wraps its prose at a set width, so a phrase can span
two lines. A search line by line then misses it, and the clean result
looks like a corrected document. Search with a pattern that allows a line
break between the words. Then run the same search for the new phrase as a
positive control.

**Source:** Session evidence, `book-k283`, on 2026-12-20. A search for
"harness, model and effort" found six routing-notice sentences. A helper
then found a seventh in chapter 1, where the phrase wrapped after "which".

**Ravel application:** The chapters of `launcher/docs/book/src/`.

**Check:** The multi-line search finds the stale phrase nowhere, and the
same search finds the new phrase.

### L159. Run the length checks again after a correction that adds words

A correction often adds a condition, a referent or an explanation. The
added words can push a paragraph past six sentences or a run of prose past
the break limit. The correction for one class then breaks another class that
an earlier stage had passed. Run the sentence, paragraph and break checks
after the last correction, not only before the first.

**Source:** Session evidence, `book-k283`, on 2026-12-20. Art's longer
alternative text made two paragraphs of seven sentences. This proof's own corrections in
chapters 2, 5, 6 and 10 pushed a run of prose over 450 words three times.
They also made four paragraphs of seven sentences. The final checks found each one.

**Ravel application:** Every stage of the book's pipeline, and `proof` most
of all, because no stage follows it.

**Check:** Strict `docs:ste`, strict `docs:breaks` and the session checker
pass on the final text of each stage.

## On the horizon

On 2026-10-28, the owner proposed notebook-like tutorials and runnable examples.
Such a tutorial might use only a formal structure.
Explore readable steps with executable blocks and explicit prerequisites.
Also explore shared state between steps, reset rules, and expected outputs or state checks.
The existing Markdown example checker, `scripts/examples.sh`, can serve as a base. No format is selected yet.

Mechanical execution and the reader assessment are separate questions.
The TestSubject lesson above states the owner's intended use of an LLM reader.
Chapter 4 is the proposed first case. TestSubject is still pre-development in its own repository.

**Source:** The root brief of this grove, “On the horizon”, promoted by `finish-k138` on 2026-11-14 before the grove was removed.
