# The clarity reviewer: sources and evidence

This document is for the people who maintain the clarity reviewer. The
reviewer is the Grove session kind `clarity-review`, in this pack. A
`clarity-review` session gives a fresh subagent one text and a set of reader
instructions. The subagent explains the text and marks each passage that a
person could misread. The session then compares that explanation with the
record of what the text must say.

The kind ships two files, in
`plugins/communication/skills/grove-clarity-review/`:

- `SKILL.md` holds the procedure of the session.
- `reader.md` holds the instructions of the subagent, the stand-in reader.

Until 12 December 2026, this document held the reader instructions too. The
corpus review gave this document to each fresh subagent. To run a clarity
read without the kind, give the subagent `reader.md`, not this document.

This document holds three things. The first is the sources of the reader
instructions, and the second is the map from each source to a check. The
third is the evidence of the corpus review that shaped the kind.

## Changing the reader instructions

Change a check of `reader.md` and its row in the map below together. Then
test the changed instructions before a review uses them. The review of the
first instructions did this, in commit `69ecb6c6`. A trial reader received the
instructions and two invented skills. One skill had planted failures, and one
was plain. The trial passed when the reader marked each planted failure and
nothing in the plain skill.

## The evidence of the corpus review

The corpus review of the Ravel repository ran 30 adversarial reviews with a
fresh reader of the shared instructions. Each review's report is in its
commit, or in its task file under `.grove/14-k10/`. Each paired integration
classified the reader's marks. The leaf `clarity-kind-k74` read those reports
and built the kind from them. This section names each lesson and where the
kind applies it.

A model collected the evidence. The leaf checked four of its
claims against the reports, and it dropped one claim that it could not find
there.

### What the reader did well

The reader found passages with two readings that it could not decide between.
Examples are the reviews `tc-core-k122`, `requirements-skills-k139`,
`doubt-driven-k151`, `spine-loop-k166` and `design-changes-k208`. It found
ambiguities that a cleanup had added, as in `editorial-skills-k126`,
`spine-documents-k172` and `design-kinds-k205`. It found wrong pointers, as
in `looper-kinds-k174`, and wrong examples, as in `tc-references-k124`. Its
explanation, written before the checks, gave the reviewer a baseline to
compare. The kind keeps all of this unchanged.

### The limits that the kind settles

| Lesson | Evidence | Where the kind applies it |
|---|---|---|
| "Directory" did not say whether it includes subdirectories | `writing-changes-k129`, commit `05e46175` | `reader.md`, "What you receive" and step 1 of "How to read the text" |
| A local explanation of a term sat beside the permission to leave outside dependencies unopened | `writing-changes-k129`, repeated in `explicit-terms-k144` | `reader.md`, the paragraph on a term of a named outside text |
| The general threshold for a mark sat beside checks that said "mark" directly | `writing-changes-k129` | `reader.md`, the threshold paragraph in "The checks" |
| "Stating" a term was not told apart from using it | `writing-changes-k129`, repeated in `explicit-terms-k144` and `looper-changes-k193` | `reader.md`, the question item on a term that needs no definition |
| The reader could not judge a copy of a file that it did not receive | `writing-changes-k129` | `reader.md`, the example item, and part 4 of "The report" |
| A condition stood only in the source map, which the reader need not apply | `writing-changes-k129` F1, corrected in `writing-changes-k130` | The map stays in this document, and `reader.md` states each condition itself |

### The failures that the reader could not see

The reader never sees the earlier version or the record. So it repeated a
narrowed or widened meaning as faithful, as in `research-skills-k146` and
`coding-styles-k149`. It did not mark word swaps that changed a meaning, as in
`project-tools-k153` and `editorial-skills-k126`. It missed new definitions
that disagree with code or with other files, as in `spine-loop-k166`,
`spine-growth-k168` and `spine-documents-k172`. It could not check facts that
need a run of a program, as in `current-coding-styles-k159` and
`codebase-memory-release-k161`.

The kind gives these comparisons to the session, in "Compare the explanation
with the record" of `SKILL.md`. To help them, `reader.md` asks the reader to
state the force of each rule with the text's own words.

The reader also missed a summary that dropped the exceptions of a full rule in
its own input, in `looper-changes-k193` and `doubt-driven-k151`. The summary
item of `reader.md` now asks for an item-by-item comparison of each exception
and condition.

### The marks that integration dismissed

Most dismissed marks fell in four groups:

- Ambiguity in text that the change did not touch. `looper-changes-k194`
  called all 19 marks of its reader "noise for this application".
- Grove's vocabulary and the loads of other skills, which the text means to
  have, as in `requirements-skills-k140` and `looper-kinds-k175`.
- Marks that came from a partial input, as in `explicit-terms-k144`, which
  gave one reference file alone.
- Marks that an earlier review had already raised, as in
  `model-led-references-k201`, which repeated `model-led-core-k199`.

The kind answers each group in "Sort the marks" of `SKILL.md`. It also gives
the reader the whole text, and it asks the reader to list a dependency once,
not to mark it.

### Several readers

One reader per skill can mean many readers in one review. The review
`coding-styles-k149` (`39e51e98`) used twelve readers, one for each skill.
In `editorial-skills-k126` (`e7f5fabc`), six readers each explained a
different skill. Each explanation largely matched that skill's record.
This showed which instructions the readers could recover. It did not show
whether a person understood the skill or an agent followed it.

The review `requirements-changes-k142` (`ce8a0cbc`) also assigned a different
skill to each of three readers. None checked another reader's account of the
same skill. In `general-skill-conformance-k191` (`25fe0f20`), three readers
raised questions about passages that the change left untouched.

What if two readers agree about the same text? Finding 3 of
`requirements-skills-k139` (`a74c9793`) distinguishes support for a specific
criticism from evidence that a person can use the document.

The kind makes a further judgement. Two readers that share a model and
instructions can make the same mistake. So the kind uses one reader for
each text. It creates a second reader only when the first report is unusable.

### What no review measured

No review measured the cost of a read in time or tokens. No person read a
text to check a mark, so each result is a stand-in's verdict. Lesson L41 of
`launcher/docs/documentation-lessons.md` states that limit.

## Sources

Paths start at the repository root. The lessons, the communication skills
and the writing sitting are at commit `96f83ad7`.

- The record of lessons about documents and communication,
  `launcher/docs/documentation-lessons.md`, lessons L01 to L155.
- The issue "Plain explanations for the human: reader rules and checks on
  every surface", <https://github.com/Linkuistics/Ravel/issues/8>, read on
  2026-11-29. Its findings 1 to 6 and its suggestions apply.
- The teaching rules,
  `skills/communication/plugins/communication/craft/writing-documents/references/teaching-the-reader.md`.
- The rules for each text for a person and for a question, which were
  Grove's exchange rules:
  `skills/communication/plugins/communication/craft/communicating-clearly/SKILL.md`
  and
  `skills/communication/plugins/communication/craft/asking-a-person-to-decide/SKILL.md`.
- The house style,
  `skills/communication/plugins/communication/craft/writing-documents/references/house-style.md`.
- The writing rules,
  `skills/communication/plugins/communication/craft/writing-in-controlled-english/`. The
  reader instructions use its aim, its scope, `references/words.md` for the rule `domain-terms`
  and `references/descriptions.md` for `gradual-order` and
  `repeat-key-terms`.
- The writing sitting of 4 December 2026, in the running log of
  `.grove/14-k10/12-k65/12-DONE-requirements--writing-decisions-k78.md`. Its
  approved reader rules apply, and its question 10 adds the rule for positive
  instructions.
- The procedure of a reader checkpoint at commit `c0b3465a`,
  `skills/requirements/plugins/requirements/skills/grove-requirements/reader-test.md`.
- The method of the corpus review, in Grove task files at commit `c0b3465a`.
  One is the running log of `review-method-k29`, in
  `.grove/14-k10/01-DONE-requirements--review-method-k29.md`. Its questions 7
  and 8 and the entry "The clarity reviewer carries every lesson learnt"
  apply. The other is the cleanup protocol in `.grove/14-k10/_corpus-review.md`.

## How the sources map to the checks

Each row names a source and the part of the reader instructions that applies
it. A source
that does not apply to a skill gives the reason. A cell in quotation marks
names a section or check heading of `reader.md`. The two reasons that recur most
are these:

- **No run:** the source needs a run of a program or a check, and the clarity
  reviewer runs nothing.
- **No source:** the source compares the text with a document outside the
  skill, which the clarity reviewer does not receive. The other reads of the
  review judge it.

### The record of lessons

| Lesson | Where the reader instructions apply it, or why it does not apply |
|---|---|
| L01. Agree the reader and the tasks before the structure | "The person you stand in for", and the first item of "The purpose comes first, and the explanation builds in order" |
| L02. Teach the current subject without an unnecessary migration story | The last item of "One name stays with one thing, in familiar words" |
| L03. Open with the intended use and its reason | "The purpose comes first, and the explanation builds in order" |
| L04. Introduce a technology at its first mention | "One name stays with one thing, in familiar words", the item on a tool, format or technology |
| L05. Explain a term before each page needs it | Adapted: L132 narrows it to an invented term that stays. "A more explicit word replaces a defined term", the local explanation |
| L06. Name the actor, action, destination and reader of an output | "Each passage says who acts, on what, and what follows", the item on what the agent writes |
| L07. Explain the mechanism behind an abstract verb | "The mechanism comes before its name" |
| L08. State the reader's goal before the capability | "The purpose comes first, and the explanation builds in order" |
| L09. Follow an action through to the caller's result | "Each passage says who acts, on what, and what follows", the item on a procedure |
| L10. Repeat explanations where they help the reader | "The purpose comes first, and the explanation builds in order", the item on a restatement |
| L11. Speak to the reader in connected prose | "The purpose comes first, and the explanation builds in order", and the register item of "One name stays with one thing, in familiar words" |
| L12. Use writing limits without removing meaning | The compression item of "The purpose comes first, and the explanation builds in order", and "The writing checker gives no evidence of clarity" |
| L13. Give one concept one name | "One name stays with one thing, in familiar words" |
| L14. Prefer a familiar verb and a clear referent | The pronoun item of "Each passage says who acts, on what, and what follows", and "One name stays with one thing, in familiar words" |
| L15. Scope each guarantee to what its mechanism can establish | "Each rule states its scope and its limits", the item on a guarantee |
| L16. Correct summaries and tables with their detailed rule | "Each rule states its scope and its limits", the last item |
| L17. Separate a new contract from delivered behaviour | The last item of "One name stays with one thing, in familiar words", which asks for a label on a planned feature |
| L18. Keep decisions, specifications, teaching and evidence distinct | The last item of "One name stays with one thing, in familiar words", on design history that the agent does not act on |
| L19. Derive complete coverage from the subject | Adapted to coverage of the read: steps 1 and 5 of "How to read the text", and part 4 of "The report" |
| L20. Check version-dependent instructions against their source | Does not apply. No source: the tool's source and help are outside the skill |
| L21. Make the visible complete example the executable input | Its labels apply: the item on a complete example or a fragment. Its run does not apply. No run |
| L22. Isolate examples and live reader exercises from the agent's session | Does not apply. It concerns the shell in which a reader or a checker runs an example. No run |
| L23. Quote source exactly and keep its explanation separate | The separation applies: the quotation item of "Text that the agent passes on works for its receiver". The exactness does not apply. No source |
| L24. Keep book checks working at each implementation handoff | Does not apply. It concerns the checks of a book, and a skill has none |
| L25. Install and check the version that the book describes | Does not apply. It concerns the installation chapter of a book |
| L26. Choose a visual for the reader's question | The figure items of "Examples, figures, tables, links and layout support the text" |
| L27. Break a long prose run with useful information | Adapted: the item on lists and tables. The word threshold belongs to a book contract, and it does not apply |
| L28. Keep one visual vocabulary and one editable source | Does not apply. It concerns how an author produces figures |
| L29. Preserve meaning when changing a renderer or style | Does not apply. It compares a figure with its earlier form, which the reviewer does not receive |
| L30. Pin every input that can change a render | Does not apply. It concerns a figure build. No run |
| L31. Measure text where the reader sees it | Does not apply. It measures a rendered figure, and the reviewer receives text files |
| L32. Keep figures understandable without selectable SVG text | The item that a fact is never only in a figure |
| L33. Report visual limits and size costs honestly | Adapted: part 4 of "The report" names each file that the reviewer could not read |
| L34. Explain a decision to omit a visual | Does not apply. It concerns an author's record of an editorial choice |
| L35. Make every instrument demonstrate a failure | Does not apply. It governs how an author proves a check. A review can still test this reviewer with a planted failure |
| L36. Enumerate the whole claim before classifying matches | Adapted: steps 1 and 5 of "How to read the text", the pattern search in part 3 of "The report", and the summary item |
| L37. Freeze inputs before measuring | Does not apply. It governs a measurement. No run |
| L38. Keep an unexplained failure unexplained | Adapted: the last paragraph of "The report" |
| L39. Check actual link destinations and image loading | Links inside the skill apply: the link item. External destinations do not apply. No source |
| L40. Keep checker rules distinct from editorial judgement | The opening of "The checks", and "The writing checker gives no evidence of clarity" |
| L41. Keep reader evidence separate from mechanical and model evidence | "The person you stand in for", the first failure in "How to read the text", and parts 1 and 4 of "The report" |
| L42. Apply the pattern of a finding across its agreed scope | The pattern search in part 3 of "The report" |
| L43. Record the owner's words separately from your interpretation | The item on a person's words in "Text that the agent passes on works for its receiver" |
| L44. Make a question answerable and preserve its settled answer | The item on a trade-off in "Text that the agent passes on works for its receiver" |
| L45. Give a handover enough context to act independently | The handover item in "Text that the agent passes on works for its receiver" |
| L46. Report a causal claim only as strongly as its evidence permits | The causal claim in the last item of "Text that the agent passes on works for its receiver", and the last paragraph of "The report" |
| L47. Keep the working copy and durable record reviewable | Does not apply. It governs an author's commits |
| L48. Capture lessons as they arise and keep later decisions current | Adapted: the "new pattern" finding in part 3 of "The report" |
| L49. Preserve source rights when recording a rule | Does not apply. The review's check of provenance and licences owns it. No source |
| L50. Use invented examples and explicit permission for live calls | Does not apply. It governs privacy and permission when an author makes examples. L113 covers the faithful example |
| L51. Separate a prose conversion from a change of meaning | Does not apply. It governs how the cleanup makes its changes |
| L52. Give real values before the reader can run the example | Does not apply. It concerns a book page before the reader installs the product. L121 covers a placeholder |
| L53. Put the new explanation in the first draft of a correction run | Does not apply. It governs how a correction run is cut |
| L54. Give a design reason only from its record | Does not apply. No source: the records of decisions are outside the skill |
| L55. Claim the order of two outputs when the order teaches the point | Does not apply. It concerns an example checker. No run |
| L56. Inspect the rendered page after an edit beside a code block | Adapted: the markup item |
| L57. Teach one concrete case before the general model | The item on a concrete case in "The purpose comes first, and the explanation builds in order" |
| L58. Explain the task, its completion instruction and the use of its result together | The task item of "Each passage says who acts, on what, and what follows" |
| L59. Prefer familiar terms and qualify them where precision matters | "One name stays with one thing, in familiar words" |
| L60. Put format versions where the reader needs them | The item on incidental detail |
| L61. Use headings that state their subject in familiar words | The heading item, and step 8 of "How to read the text" |
| L62. Name a familiar command instead of an abstract paraphrase | The item on a familiar word and a known command |
| L63. Reconcile a term across prose and product names | The first item of "One name stays with one thing, in familiar words" |
| L64. Run a recorded fragment again when its example changes | Does not apply. No run |
| L65. Make a link text agree with what its destination now says | Inside the skill: the link item |
| L66. Explain why unfinished work must stop | The stop item of "Each passage says who acts, on what, and what follows" |
| L67. Make setup visible and check the reader's sequence | "The person you stand in for", which keeps the read to what the person can follow, and "I could not work out" in part 2 of "The report" |
| L68. Write each example command for the reader's shell | Does not apply. Whether a command behaves well needs a run. No run |
| L69. Check a qualifier against the source, because it implies its complement | The qualifier item of "Each rule states its scope and its limits" |
| L70. Say when a command is not yet for the reader to run | Adapted: the item on a command block |
| L71. Name the inputs of a real run when its values differ from the story | Adapted: the item on the values of an example |
| L72. Derive a reference list again from the code after a component is removed | Does not apply. No source: the code that defines a list is outside the review's text |
| L73. Observe the property that tells two roles apart | Does not apply. It concerns a demonstration that runs. No run |
| L74. Name a repository file outside the book instead of a link to it | Adapted: the item on a pointer to a file outside the skill |
| L75. Find the example inputs that the checker's build does not have | Does not apply. No run |
| L76. Check that an excerpt is still on the path that the text describes | Does not apply. No source |
| L77. Answer a question about a runtime value with a claimed line | Does not apply. No run |
| L78. Measure a claim that a chapter changes little | Does not apply. It governs a plan's claim about code |
| L79. Show a precedence rule with a pair of runs that differ in one line | Does not apply. No run. L98 covers how a person reads two ordered rules |
| L80. Treat the environment of a check as one of its inputs | Does not apply. No run |
| L81. Check each “not yet” statement against the current state | Adapted: the item on "yet", "until" and "for now". The reviewer cannot read the current state, so it checks that the text names the ending event |
| L82. Map a waiting task's done-when list to the delivered work before you draft | Does not apply. It governs how a session starts a waiting task |
| L83. Check a transition's present-tense statements against the system that it changes | Adapted: the same item, on a temporary state stated as permanent |
| L84. Run each command with the values that an earlier procedure on the page gives | Does not apply. No run |
| L85. State the reason for each step, and check the reason again when its state ends | The step item of "Each passage says who acts, on what, and what follows" |
| L86. Tell the readers of a frozen copy what changed | Does not apply. It concerns published copies of a book |
| L87. Separate evidence of current behaviour from evidence of a transition | Does not apply. It governs a report of evidence |
| L88. Resolve a skill's generic path against the component that owns the document | The path item of "Each rule states its scope and its limits" |
| L89. Grade an agreement between two model-written sources by the independence of their evidence | Does not apply. It governs how a combiner weighs evidence |
| L90. Record a silence only for a search that ran and a control that matched | Does not apply. It governs a search |
| L91. Search for a renamed record's old name, not only for its links | Does not apply. It needs a search of the repository, and the review's check of references owns it |
| L92. Keep a long code example out of a blockquote that a prose checker reads | Does not apply. It concerns how the checker reads a blockquote |
| L93. Split a specification along the boundary of a later removal | Does not apply. It concerns the structure of a set of specifications |
| L94. Give a computed rule as one formula, with the default of each optional input | The formula item |
| L95. Name an operator in words where no code font protects it | Does not apply. It concerns how the checker reads a full stop |
| L96. Check code citations of a specification after its sections move | Does not apply. No source |
| L97. State the failures that a fallback does not cover | The fallback item |
| L98. State how two ordered rules interact, and test each remedy by following it | The item on a later rule that seems to rescue a case. Its test of a remedy needs a run, and that part does not apply |
| L99. Copy a sample refusal in a specification from a run of the built program | Does not apply. No run |
| L100. Run a citation check over every citing file, not over one change | Does not apply. No source |
| L101. Make the component the subject of a claim about what it adds | The item on what one part adds |
| L102. Run the book checks in a leaf that moves or removes a tracked file | Does not apply. It concerns the checks of a book |
| L103. Explain code in a removable module's neighbour without the module | Adapted: the item on a comparison with an older or removed form |
| L104. Point from a removable module to its neighbour, never back | Does not apply. It concerns the direction of references between code files |
| L105. Back a claim of absence with a check that finds the thing where it exists | Does not apply. It governs how an author proves a claim |
| L106. State what each placement of a discovered file does to the owner's live setup | Adapted: each option says what it changes for the person, now and later |
| L107. Measure the material before you adopt a limit from a standard | Does not apply. It governs how an author chooses a limit |
| L108. Settle a mock-up that contradicts itself by an agreed rule, and say so | Adapted: the contradiction item, which reports both passages and chooses no reading |
| L109. Quote an agreement exactly, and say when no restatement came | The item on a record of an agreement, in "Text that the agent passes on works for its receiver". It checks the instructions for such a record. L43 covers the separation of a person's words |
| L110. Name the parts that a channel carries, not "everything" | The item on "everything", "all" and "the texts" |
| L111. Say which rules a restatement covers | The item on a record of an agreement, in "Text that the agent passes on works for its receiver". It checks the instructions for such a record |
| L112. Compare each view with its specification before an agreement request | Adapted: the item that a table or a figure says what the text says |
| L113. Make a fragment a faithful case or a neutral one | The item on a faithful or neutral example |
| L114. Give two equal headings a scope before a new one takes the anchor | The heading item |
| L115. State a computation of a vendor from its source, with a value that the vendor produced | Does not apply. No source |
| L116. Say which level a path variable names, with one resolved path | The path item |
| L117. Scope each clause of a section that serves two contracts | The item on a section that serves two cases |
| L118. Move each reading of an open rule into the specification | Does not apply. It governs where an implementation records a reading |
| L119. Let the function that names a type give its article | Does not apply. It concerns code that builds messages |
| L120. Name each part that varies in a promise of exact bytes | Adapted: the item on an exact or identical copy |
| L121. Mark a stand-in where the real value comes only from a run | The placeholder item |
| L122. Build the facts of a report once, and render each format from them | Does not apply. It concerns code that renders a report |
| L123. Put a new fact of an agreed report inside the member that it describes | Does not apply. It concerns the agreed shape of a report |
| L124. Write a text for each reader that receives it | The item on readers in different situations |
| L125. Name a serialised field by its name on the wire | Does not apply. It needs the program's output. No source |
| L126. Say what a passing check isolates | The item on what a check examines |
| L127. Give the unit of a shared field for each system | The item on units |
| L128. Write down a predicted failure before the measurement runs | Does not apply. It governs a handoff before a measurement |
| L129. Let an instructed model read for a person, and label it as a stand-in | The whole file. Part 1 of "The report" gives the label |
| L130. Convert upstream prose too, so that the skillset reads as one | Does not apply. It governs how the cleanup treats upstream text |
| L131. Test a rule that counts against the definition of what it counts | "Each rule states its scope and its limits", the item on a rule that limits a count in each unit |
| L132. Use a more explicit word instead of defining a new term | "A more explicit word replaces a defined term", and the question item on a term that needs no definition |
| L133. Put what a decision needs where the person will see it | The item on everything that the person needs to decide, in "Text that the agent passes on works for its receiver" |
| L134. Quote a phrase with the grammar that it had in its sentence | The quotation item of "Text that the agent passes on works for its receiver" |
| L135. Set each old phrase beside the plain words that replace it | Does not apply to the reader, which never sees the earlier version. `SKILL.md` applies it, in "Compare the explanation with the record" |
| L136. Read a skill's description as the filter that chooses the skill | The item on a condition in the description, in "Each rule states its scope and its limits" |
| L137. Say whether a changed rule covers new work or existing work | The item on a rule that changes a default |
| L138. Ask for a general rule before the options that it would decide | The item on a recorded rule that produced the options |
| L139. Test a tool's behaviour, and treat its own description as a claim | Does not apply. No run |
| L140. Keep a settled dispute visible in the report that it changes | The item on a report that a person's settlement changes |
| L141. Name the rule that produced the options, so the person can reject it | The item on a recorded rule that produced the options |
| L142. Check each relative link of a file that moved | Adapted: the link item checks each link inside the text. The move itself does not apply. No source |
| L143. Show what the person will see before you list the rules | The item on an explanation that opens with what the person will see |
| L144. Ask for the choice and the sentence in one plain message | The item on an agreement point, which asks for a plain message |
| L145. Name a skill for the activity that it lets the model do | The item on the name of a skill or a category |
| L146. Check a category's name against the domain's classifications | Adapted: the item on the name of a skill or a category marks a misleading scope. The check against the domain's classifications does not apply. No source |
| L147. State a rule for explaining as moves in an order | Does not apply. It governs how an author states a rule, so that a grammar can check it |
| L148. Name the upkeep of a file with "maintaining", not "keeping" | The item on a familiar word, which must be accurate |
| L149. Open a decision request with everything that agreement approves | The decision request item, whose opening names each thing that one agreement approves |
| L150. Put a lesson where the next session will read it | Does not apply. It governs where an author records a lesson. The kind applies it to itself, because `reader.md` carries each rule that applies |
| L151. Give a rejection a reason that shows when it stops holding | The item on a record that rejects an alternative |
| L152. State a general rule in its general form, and keep the project's case in the project | The item on a general text, in "Each rule states its scope and its limits" |
| L153. Check each quotation of a delegated reader with a script before it enters a document | Does not apply. No run |
| L154. Keep each quotation on one source line in a document that the writing checker reads | Does not apply. It concerns how the checker reads a quotation |
| L155. Check a delegate's claims about records against the records before they enter a document | Does not apply to the reader. This document applies it, in "The evidence of the corpus review" |

### Issue 8

| Source | Where the reader instructions apply it, or why it does not apply |
|---|---|
| Finding 1. Sentence rules cannot see the reader | "The writing checker gives no evidence of clarity", and the three checks that the issue names |
| Finding 2. The rule `domain-terms` admits internal vocabulary without a test of need | "A more explicit word replaces a defined term" |
| Finding 3. No hook checks the surfaces that the human reads | The surfaces apply: step 7 of "How to read the text", "Text that the agent passes on works for its receiver" and the item on diagram boxes. The hooks do not apply, because they are mechanisms of a harness |
| Finding 4. The always-on instruction points attention at sentence form only | Adapted: the opening of "The checks" points the reviewer at the person, not at sentence form |
| Finding 5. A charter can force codes into the exchange | The items on forced codes and on a rule held at a glance |
| Finding 6. The structure of the rewrite gave most of the improvement | The decision request item, and "The mechanism comes before its name" |
| Suggestion: name the reader in the precedence order | The standard of the whole review: the person follows the text without decoding it. The change of the writing rules is a proposal of the writing cleanup |
| Suggestion: a hard rule `coded-reference` | "The plain statement comes before the identifier", with its deletion test and its kinds of coded reference |
| Suggestion: a test of need for `domain-terms` | "A more explicit word replaces a defined term" |
| Suggestion: a reference file for a decision request | The decision request item |
| Suggestion: four reader lines in the always-on instruction | The first three lines: the three checks that the issue names, and "The purpose comes first, and the explanation builds in order". The fourth line: the question items |
| Suggestion: score every assistant text of a turn | Does not apply. It changes a hook |
| Suggestion: check the question dialog before the human sees it | The check of the text applies through "Text that the agent passes on works for its receiver". The hook does not apply |
| Suggestion: send reply findings back | Does not apply. It changes a hook |
| Suggestion: check diagram box text | The item on diagram boxes |
| Suggestion: plain charters for requirements sessions | The item on forced codes |
| Suggestion: rehearse before asking | The method of the kind: a fresh reader explains the text in its own words |
| Suggestion: plain diagrams | The item on diagram boxes |
| Suggestion: a short checklist for the exchange rules | The question items give them as short checks |
| Suggestion: ask for the restatement with the choice | The item on an agreement point, which asks for the restatement together with the choice |

### The teaching rules, the rules for the exchange and the house style

These rules were Grove's when the corpus review wrote the first instructions. The rule move of the
corpus review put them in general skills of this folder. The teaching rules
and the house style are in `writing-documents`. The rows marked "Exchange"
are the rules for a person and for a question, in `communicating-clearly` and
`asking-a-person-to-decide`. They now bind every text for a person and each
question that asks a person to decide.

| Source | Where the reader instructions apply it, or why it does not apply |
|---|---|
| Teaching: teach the model before the notation | "The purpose comes first, and the explanation builds in order" |
| Teaching: establish the actors before a label | "Each passage says who acts, on what, and what follows", and "The mechanism comes before its name" |
| Teaching: explain what this reader cannot infer | "A more explicit word replaces a defined term", the compression item and the item on incidental detail |
| Teaching: compare, then state the principle, then name the limit | The item on a new distinction or a choice |
| Teaching: one name for one entity | "One name stays with one thing, in familiar words" |
| Teaching: keep the domain, the roles and the choices distinct | In part: "Four roles", and the item on a list of examples. Its judgement of a design's choices belongs to the review's read of purpose |
| Teaching: normative text traces to its rule | Does not apply as a trace. No source. The item on the force of a rule keeps each restriction recoverable |
| Teaching: invent no observation | Adapted: part 2 of "The report" forbids filling a gap, and its last paragraph forbids an invented cause |
| Teaching: state the subject positively, and keep every restriction recoverable | The heading item, and the item on the force of a rule |
| Exchange: define or ask about a term before a trade-off that depends on it | The question items. The item on a term that needs no definition carries the rule's exception and its test of evidence |
| Exchange: state the problem and its cost before any option | The question items |
| Exchange: ask for a restatement at an agreement point | The item on an agreement point |
| Exchange: follow the house style | The register item, and the layout items |
| Exchange: follow the teaching rules, with plain names on every surface | "Text that the agent passes on works for its receiver", and the item on diagram boxes |
| House style: task headings start with a bare infinitive | Does not apply. It is a rule of form, which the copy-edit stage owns. A heading that a person misreads is still a finding under the heading item |
| House style: a complete sentence introduces a procedure | Does not apply. It is a rule of form |
| House style: register | The register item |
| House style: no length target | The compression item: what needs explaining sets the length |
| House style: the form of a step | Does not apply. The writing rules own the form of a step |
| House style: a demonstrative takes a noun where its referent could be unclear | The pronoun item |
| House style: voice | Does not apply. It is a rule of form. A missing actor is still a finding under "Each passage says who acts, on what, and what follows" |
| House style: front-loading | The heading item |
| House style: keywords with their BCP 14 meaning | The item on the force of a rule |
| House style: terms from the glossary | "A more explicit word replaces a defined term" |
| House style: code font | Does not apply. It is a rule of form |
| House style: example labels | The item on a complete example or a fragment |
| House style: stock phrasing | The register item |
| House style: simple layout | The item on lists and tables |
| House style: normative text and aids | The item on a note or an example beside a rule |

### The writing rules, the reader checkpoint and the method

| Source | Where the reader instructions apply it, or why it does not apply |
|---|---|
| Writing rules: the aim of one meaning on the first read | The standard of the whole review |
| Writing rules: the core sentence rules | Does not apply. The checker and the writing rules own them. "The checks" tells the reviewer not to mark them |
| Writing rules: `domain-terms` | "A more explicit word replaces a defined term", which tests each defined term against a more explicit word |
| Writing rules: `gradual-order` and `repeat-key-terms` | The item on one new fact in each sentence, and "One name stays with one thing, in familiar words" |
| Writing rules: markers | The last paragraph of "The writing checker gives no evidence of clarity" |
| Reader checkpoint: an early failure stops the read | Adapted: "How to read the text" records the first failure and continues, so that the report covers the whole skill |
| Reader checkpoint: label the stand-in, and keep its results apart | Part 1 of "The report" |
| Method, question 7: the reader checks, the fresh reader and the label | The three checks that issue 8 names, "What you receive", "The writing checker gives no evidence of clarity" and part 1 of "The report" |
| Method, question 8: only the skill and these instructions, an explanation and marked passages | "What you receive", and parts 2 and 3 of "The report" |
| Method: the clarity reviewer carries every lesson learnt | This map |
| Writing sitting, question 1: the reader joins the precedence order | The standard of the whole review: the person follows the text without decoding it |
| Writing sitting, question 2: `coded-reference` at the advisory level | "The plain statement comes before the identifier". The level of the checker does not apply, because the reviewer runs nothing |
| Writing sitting, question 3: a restatement only for a spec or a decision record | The decision request item, and the item on an agreement point |
| Writing sitting, question 4: the wider test of need | Adapted: L132 replaces the test of need. "A more explicit word replaces a defined term" tests whether the passage keeps its meaning with a more explicit word |
| Writing sitting, question 10: an instruction for a model says what to do | The item on positive instructions, in "Text that the agent passes on works for its receiver" |
