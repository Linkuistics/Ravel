# Catalogue forces: a mining register of criteria and forces for where to cut and when to merge

## Scope and use

This register mines the catalogues of criteria and forces listed in
`strategy-catalogues-a.md` §11.2 into candidates for the decomposition
catalogue. It is the `research-a` leaf `catalogue-forces-k33` of the
`catalogue-breadth` node. Its one consumer is the admission step of this
cluster, `catalogue-forces-k34`, which decides what enters the catalogue and
merges each candidate into the entries the catalogue already holds.

**It holds candidates, not entries.** Nothing here is admitted, and no
candidate is recommended by being listed. A catalogue's presence is not
evidence for its entries: almost every catalogue mined here rests on its
authors' assertion (`strategy-catalogues-a.md` §11).

**What a candidate is here.** Most rows of these catalogues are not moves. They
judge where a boundary should fall; they do not change one. Each candidate
therefore has a **type**:

- **Field contribution:** a criterion or force that feeds named fields of
  named entries: signals, typed preconditions, contraindications with
  alternatives, near misses, forces, checks or evidence. This is the common
  type.
- **New entry:** a row that states an intervention (a split, merge, placement
  or restriction) with a before-condition that no admitted entry's whole
  predicate holds. The record names the entries it overlaps and the fact that
  tells them apart.
- **Unmapped:** a criterion whose driver has no vocabulary key. It is recorded,
  as the unmapped moves of `catalogue-moves-a.md` §3.13 were, not admitted.

Rows that are scorers, metrics, checklists or selection procedures are not
candidates. §5.1 names the owner of each. Rows that are local code edits,
documentation or naming rules, or process stances are screened in §5.2 with a
proposed reason.

**How it is organised.** Candidates are grouped by the entanglement kind they
address, in the catalogue's twelve-key vocabulary (`guide.md` in
`plugins/linkuistics/skills/decomposition-design/references/catalogue/`). A
criterion that several catalogues state is **one candidate** with a row per
source, because the admission step merges by criterion, not by catalogue name.
Each candidate says what it adds to which entries, and whether it duplicates,
specialises or conflicts with what those entries already say.

**Where to read.**

- **An overview:** Findings at a glance, then the table at the head of §3.
- **Admitting candidates:** §3 (candidates by kind), then §4 (the forces the
  sources set against each other) for each candidate's counterweight.
- **Recording rejections:** §5 lists the instruments and every screened source
  row with a proposed reason, and §5.3 accounts for each catalogue.
- **Wording and licences:** §1, per source and per candidate; each
  candidate's source rows repeat the access status.
- **What was not read:** §2 (the coverage map), §6 (silences) and §7 (access
  gaps).
- **Handed forward:** §8, for the admission step, the sibling mining leaves and
  the agent lens.

**Evidence letters.** These are the letters of the earlier surveys in this
grove, so the admission step can use them without remapping:

| Letter | Meaning |
|---|---|
| **T** | Theorem or formal model |
| **X** | Controlled experiment, including a benchmark ablation |
| **M** | Empirical or observational study |
| **R** | First-hand engineering report, post-mortem or official inquiry |
| **A** | Advocacy, textbook assertion, or argument without reported evidence |

A letter describes the *kind* of the source's own evidence for a criterion,
not its quality and not the catalogue's reputation.

**Labels.**

- **Inference** marks this register's synthesis: every entanglement-kind
  assignment, every field contribution, every duplicate, specialisation or
  conflict note, and every correspondence between catalogues that the sources
  do not state. None is a source's claim.
- **Secondary** marks a field taken from someone other than the catalogue's
  authors. Such a field must be checked against the primary before admission.
- **Agent lens** paragraphs follow the root brief's standing lens. **Evidence**
  there marks documented findings about agents, **Hypothesis** an adaptation
  that needs the trials. Human-era evidence remains evidence.

**Field names.** Each candidate reports the fields its sources support:

- **Criterion:** what the source says the criterion or force is.
- **Direction:** whether it pushes towards splitting, towards keeping together
  or merging, or can point either way.
- **Observation:** how the source says the criterion is seen or measured; this
  feeds an entry's signals and typed preconditions.
- **Remedy:** the move the source says the criterion calls for, if any.
- **Limits:** trade-offs, conditions under which the criterion does not apply,
  and counterexamples; these feed contraindications and near misses.
- **Contributes to:** the entries and fields the candidate would feed, as this
  register's inference.
- **Empty:** the fields no source supplies. They are data: the admission step
  writes them as new synthesis or leaves them empty.

**Locators.** Each field cites the source and its locator: a URL, a section, a
page, a slide, or a line number in a saved text. Quotations are verbatim from
the saved text of the source. A paraphrase is never in quotation marks.

**Duplicate notes.** Each candidate carries one or more of these notes against
the catalogue's 106 current entries. All are this register's inference:

- **Duplicates `entry`:** the entry already states the criterion. Merge the new
  sources as evidence, aliases or observation; do not create a second entry.
- **Specialises `entry`:** a narrower or sharper form of what the entry states,
  by scale, trigger or observation. Admission decides whether it becomes a
  signal, a precondition or a variant paragraph.
- **Conflicts with `entry`:** the source recommends against the entry's move in
  a case the entry's predicate, as written, admits.
- **New:** no current entry holds the criterion or the move.

## Findings at a glance

- **The forces are two lists, and most catalogues state both.** Richardson's
  five repulsive and five attractive forces, the six disintegrators and four
  integrators of *The Hard Parts*, Service Cutter's cohesiveness and
  compatibility criteria, Martin's CCP against CRP, and Beck's cost of coupling
  against cost of decoupling all set splitting against keeping together (§4).
  The catalogue's split entries already carry most of the split side. The
  merge side, and the forces that make a split cost more than it hides, are
  where these catalogues add most (CF-09, CF-10, CF-70 to CF-73).
- **Almost everything here is a field contribution.** Only a few rows state a
  move no admitted entry holds: client-specific interfaces (CF-41), an
  invented owner for an orphaned responsibility (CF-91), a general interface
  instead of one shaped by a single caller (CF-06), and the component-based
  decomposition patterns of *The Hard Parts* (CF-81). The rest sharpen the
  signals, preconditions, contraindications and forces of entries the catalogue
  already has (§3).
- **The most widely stated limit is on speculative separation.** Larman,
  Martin, Parnas, Beck, the SEI report, *The Hard Parts* and Khononov each say,
  in their own terms, that protecting against a variation nobody can name
  costs more than it saves (CF-03). The catalogue already writes this limit
  into its inversion, policy, hiding and port entries, so the mining adds
  sources, not a new condition.
- **Cutting along the order of processing is the most repeated warning.**
  Parnas 1972 and 1979, Ousterhout and Moseley & Marks all reject boundaries
  that follow execution order. `split-into-phases` survives the warning only
  through its independent-change condition, which the sources give a sharper
  test for (CF-20).
- **The sources disagree on the test for what belongs together.** Co-change (SRP,
  CCP, Beck, SEI, Richardson's design-time coupling) against shared purpose
  (SAiP's semantic coherence, the "functionally related" criterion Beck
  questions) against co-use (CRP, Lakos's unit of release). They also disagree
  on how far to split: Martin and Beck lean to splitting, Ousterhout to fewer,
  deeper units (§4).
- **Many criteria are quality attributes and team structure.** Service
  Cutter's compatibility criteria, Richardson's segregation by characteristics
  and four of the six disintegrators have no vocabulary key, and nor do team
  autonomy and shared ownership. They are recorded as unmapped (CF-U1 to
  CF-U4).
- **Evidence is assertion almost throughout.** The exceptions are Service
  Cutter's two self-judged sample systems, the A-7E report behind Parnas,
  Clements & Weiss (R), Wirfs-Brock's comparison of two designs with metrics
  (R), Mann's matrix-accuracy studies (M, mechanical patents) and Bhushan's
  single software case (R). None tests a criterion's effect on a decomposition
  outcome (§6).
- **Licences allow adaptation in six places only:** connascence.io (CC BY-SA
  3.0), Service Cutter's criteria data (Apache 2.0) and ESOCC paper (HAL,
  CC BY 4.0), Lakos's CppCon 2016 slides (derivative and commercial use
  permitted), the SAiP chapter 7 slides (a Creative Commons Attribution
  licence, version not stated) and the Context Mapper documentation (MIT).
  Everything else is summarise-only (§1).

## 1. The catalogues mined, their access and their licences

Keys in brackets are used throughout. §9 gives the full reference for each.
**Wording** says what the admission step may do with a source's text:
*summarise* means summary with citation and short attributed quotation only;
*adaptable* means the stated licence permits adapted wording under its terms.
**Letter** grades the catalogue's own evidence for its entries.

| Key | Catalogue | Priority | Access in this pass | Licence or terms, as stated | Wording | Entries seen | Letter |
|---|---|---|---|---|---|---|---|
| SC | Service Cutter coupling criteria (Gysel & Kölbener, bachelor thesis, HSR 2015; ESOCC 2016 paper with Giersche & Zimmermann) | high | open: thesis, tool repository (criteria in `data.sql`, card images, wiki), ESOCC paper | thesis: no licence statement; repository: "All source code is released under the terms of the Apache 2.0 license."; ESOCC: Springer "open access chapter", HAL copy "CC BY 4.0 - Attribution" | summarise (thesis); adaptable (repository data, Apache 2.0 with notice; ESOCC, CC BY 4.0) | 16 criteria, 14 implemented; a 7-question questionnaire | A: two sample systems of about 20 nanoentities, judged by the authors against their own expectations |
| CON | Connascence (Page-Jones 1992, 1995, 1999; connascence.io; Weirich's talks) | high | open: all 12 connascence.io pages and their source; Weirich's own slides. Page-Jones's paper and books not read (ACM 403) | connascence.io: "This work is licensed under a Creative Commons Attribution-ShareAlike 3.0 Unported License."; Weirich slides: "All Rights Reserved" | adaptable (connascence.io, BY-SA 3.0); summarise (Weirich, Page-Jones) | 9 types, 3 properties; contranascence and 2 rules in Weirich | A: code examples |
| BCK | Balanced coupling (Khononov, *Balancing Coupling in Software Design*, 2024), **supplement** to CON | supplement | summaries: coupling.dev, the author's repository, two interview transcripts, the publisher's contents; the book not read | coupling.dev: "All rights reserved."; repository: CC BY-NC-SA 4.0, with an `ai.txt` stating "Disallow-Training: yes" | summarise | 3 dimensions, 4 integration-strength levels, a balance rule, 4 quadrants | A: the author's experience |
| DEDM | Dark energy and dark matter forces (Richardson, microservices.io, 2021–23) | high | open: all ten force pages, the overview posts, the Assemblage posts, the QCon SF 2022 transcript; slides, videos and paid content not read | "All rights reserved" | summarise | 5 + 5 forces; 1 candidate force | A: worked examples |
| SAHP | *Software Architecture: The Hard Parts* (Ford, Richards, Sadalage & Dehghani 2021) | high | chapter 7 in full, from the publisher's free chapter distributed by Thoughtworks; the authors' 2021 workbook and a 2024 podcast; front matter to chapter 2 in the publisher preview; chapter 5 not read (secondary notes only) | "All rights reserved." | summarise | 6 disintegrators, 4 integrators; 6 decomposition patterns (names) | A: worked examples and a fictional case narrative |
| PAR | Parnas, "On the Criteria To Be Used in Decomposing Systems into Modules" (CACM 1972) | high | open: full text (TU Eindhoven course copy) | ACM: "General permission to republish, but not for profit, all or part of this material is granted, provided that reference is made to this publication" | summarise | 1 criterion, 3 comparison criteria, 5 listed decompositions, 1 procedure | A: the KWIC thought experiment; R for the translator project the paper reports |
| PAR79 | Parnas, "Designing Software for Ease of Extension and Contraction" (ICSE 1978; TSE 1979), **supplement** | supplement | open: the ICSE 1978 edition (damaged OCR); the TSE edition unreachable | no licence statement found | summarise | 4 problem classes, 4 design steps, 4 conditions for "uses" | A: a worked example |
| PCW | Parnas, Clements & Weiss, "The Modular Structure of Complex Systems" (ICSE 1984; TSE 1985), **supplement** | supplement | open: the ICSE 1984 edition | IEEE copyright line only | summarise | 7 goals, 3 structures, the module-guide rules | R: the A-7E redesign, "tentative" by the authors' own account |
| OTP | Moseley & Marks, "Out of the Tar Pit" (2006) | medium | open: full text | no licence statement found | summarise | 2 tables, 2 recommendations, 1 architecture | A: argument |
| APOSD | Ousterhout, *A Philosophy of Software Design* (2018; 2nd ed. 2021) | medium | summaries: the author's open extract (OCR of an image PDF), CS 190 notes and slides, the written debate with Martin, an interview transcript; the book not read | extract: "All rights reserved."; debate and course pages: no licence statement | summarise | 23 principles, 19 red flags, the chapter 9 criteria (as far as open) | A: classroom experience |
| GRASP | Larman, GRASP (*Applying UML and Patterns*, 1997–2004; "Protected Variation", IEEE Software 2001) | medium | summaries: one application chapter (publisher sample), contents and index, the 2001 article; pattern definitions secondary | IEEE copyright on the article; book copyright on the sample | summarise | 9 patterns | A |
| RDD | Wirfs-Brock & McKean, role stereotypes and control styles (*Object Design*, 2003; articles 1992–2006) | medium | summaries: the author's 1992 and 1994 articles and 2006 tutorial notes; the book not read (e-mail gate) | "encourages use of these resources for personal enrichment"; commercial use by request | summarise | 6 stereotypes, 3 + 3 control styles, about 11 guidelines | R: a comparison of two designs with metrics ("How Designs Differ") |
| MAR | Martin, "Design Principles and Design Patterns" (2000); "Granularity", "Stability" (1996–97); SRP chapter (2002) | medium | open: the author's postings (archived) | "All Rights Reserved." | summarise | 11 principles, 4 symptoms, 3 metrics | A: "proven over time", no data |
| RIEL | Riel, *Object-Oriented Design Heuristics* (1996) | medium | summaries: the author's own 1996 posting of the heuristics list, the publisher's contents and preface; chapter text not read | book copyright; no licence statement | summarise | 61 heuristics | A |
| RM | Rechtin & Maier, systems-architecting heuristics (*The Art of Systems Architecting*, 1997–2025; Rechtin 1997 NAP paper) | medium | summaries: Rechtin's own 1997 paper, the publisher's 4th-edition preview; Appendix A not read | CRC: "no part of this book may be reprinted"; NAP paper: no licence statement captured | summarise | 27 heuristics seen | A; one cited cost study (75–90 percent of end cost fixed up front) |
| TRIZ | Altshuller's contradiction matrix and its software adaptations | brief-directed | open: parameters, principles, selection procedure, accuracy studies; the matrix table itself not fetched; Mann's software matrix not open | TRIZ Journal: "Authors will always remain in control of their content and will keep their copyright." | summarise | 39 parameters, 40 principles | M: Mann 2002 (mechanical patents); R: one software case (Bhushan 2008) |
| TF | Beck, *Tidy First?* newsletter drafts and outline (2021–25), **handed forward** | handed forward | summaries: free posts in full, paid chapters to the preview; saved by `catalogue-moves-k21` | "© 2026 Kent Beck" | summarise | 22 criteria and forces | A: "This hypothesis needs experimental backing." |
| LAK | Lakos, colocation criteria and physical-design rules (CppCon 2016, ACCU 2019 decks; *Large-Scale C++* Vol. I sample, 2020), **handed forward** | handed forward | summaries: slides and the sample through §2.4; the chapter that explains the four colocation criteria not read | CppCon 2016: "Permission is granted to copy, distribute, and display this material, and to make derivative works and commercial use of it."; Vol. I: Pearson, all rights reserved | adaptable (CppCon 2016 slides); summarise (the rest) | 4 colocation criteria, 2 essential rules, about 15 other rules | A; R for Bloomberg practice as reported |
| SEI | Bachmann, Bass & Nord, *Modifiability Tactics* (CMU/SEI-2007-TR-002), with SAiP 3rd-ed. slides [SAIP] and Cervantes & Kazman 2024 excerpt [DSA2], **handed forward** | handed forward | open (TR-002); summaries (SAIP, DSA2) | TR-002: CMU copyright, external use by request; SAIP slides: "Creative Commons Attribution License" (version not stated); DSA2 page: "All rights reserved, including those for text and data mining and training of artificial intelligence" | summarise (TR-002, DSA2); adaptable with attribution (SAIP slides; version not stated, third-party host) | 4 model parameters and the criteria behind the tactics | A: a cost-model argument |
| CMSC | Context Mapper's use of the Service Cutter criteria (Kapferer 2019, 2020; AR pages), **handed forward** | handed forward | open: AR pages and both theses | docs: MIT License; theses: no licence statement | adaptable (docs); summarise (theses) | 7 ARs mapped to criteria; 12 decomposition criteria | A |

**Wording by candidate.** A candidate's text may be adapted only where it
comes from an adaptable source, under that source's terms; everything else in
it is summarise-only. *Inference* from the table above:

| Candidate | Parts that may be adapted, and the terms |
|---|---|
| CF-01 | SC CC-4's definition (repository data, Apache 2.0 with notice); CMSC AR-4's page (MIT) |
| CF-02 | SC CC-2's definition (Apache 2.0); CMSC AR-2 (MIT); SAIP's checklist slide (CC BY, version not stated) |
| CF-05 | connascence.io's types, properties and remedies (CC BY-SA 3.0; adaptations carry share-alike) |
| CF-06, CF-50, CF-53, CF-60, CF-73, CF-80 | Lakos's CppCon 2016 slides only (permission for derivative and commercial use, with the Bloomberg notice); the ACCU 2019 deck and Vol. I are summarise-only |
| CF-09 | SAIP's Refactor slide (CC BY) |
| CF-10 | SC CC-1 and CC-9 (Apache 2.0; CC-1's ESOCC wording CC BY 4.0); connascence of value and identity (CC BY-SA 3.0); CMSC AR-1 and AR-6 (MIT) |
| CF-21 | connascence of execution and timing (CC BY-SA 3.0) |
| CF-42, CF-65, CF-72, CF-80, CF-U1 | the SC criteria they cite (Apache 2.0); CMSC AR-5 for CF-U1 (MIT) |
| CF-70 | CMSC AR-7 (MIT) |
| CF-U2 | SC CC-3 (Apache 2.0); CMSC AR-3 (MIT) |
| All other candidates | summarise-only |

**Not a catalogue of its own:** Weirich's talks, Rutherford's and Rivero's
posts on connascence (secondary), Dahan's rule as quoted on a Service Cutter
card, and Accelerate as cited by Richardson are carried inside the rows that
cite them.

## 2. Coverage map

**Searched.** Every catalogue in `strategy-catalogues-a.md` §11.2, in priority
order, through seven delegated web passes run in parallel: one each for
Service Cutter, connascence with its balanced-coupling supplement, Richardson
with *The Hard Parts*, Parnas with *Out of the Tar Pit*, Ousterhout, GRASP with
the role stereotypes and Martin, and Riel with Rechtin & Maier and the TRIZ
contradiction matrix. An eighth pass had no web access. It extracted the
items `catalogue-moves-a.md` §8.2 handed forward (Beck, Lakos, the SEI report
and Context Mapper's use of the Service Cutter criteria) from the texts that
leaf's passes had saved. Each pass saved the text it relied on and recorded
every criterion the catalogue lists, detailed or not.

**Supplements added because the primary pointed to them.**

- Khononov's balanced coupling beside connascence: it states its levels by
  reference to connascence ("The levels of static connascence can be used to
  compare contract and model coupling", coupling.dev).
- Parnas 1979 and Parnas, Clements & Weiss beside Parnas 1972: the 1972 paper
  leaves the "uses" relation and the module hierarchy to later work, and these
  papers state their criteria.
- Beck, Lakos and the SEI report, handed forward by `catalogue-moves-a.md`
  §8.2.
- The TRIZ contradiction matrix, which the catalogue-breadth brief directs to
  this leaf as a selection device indexed by conflict.

**Stopping point for the medium-priority catalogues.** All seven were mined as
far as their open material goes, and every criterion each open source lists is
recorded. Where the book's own text was closed (Ousterhout, Larman, Riel,
Rechtin & Maier, Wirfs-Brock), the passes used the authors' own open material
and marked other people's summaries as secondary. *Out of the Tar Pit* and
Martin's papers were read in full.

**Deliberately left out.**

- The other clusters of §11 belong to the sibling mining leaves. Where a
  catalogue here carried moves, smells or solution patterns (Martin's patterns
  as remedies, the symptoms of rotting design, Ousterhout's red flags as
  smells, the collaboration patterns Richardson evaluates), §8.2 hands them
  forward rather than mining them.
- Catalogues met as leads and not in §11.2: Nygard's five reasons for change
  (cited in a 2020 report of a Khononov talk), Myers's module coupling levels
  (as mapped by Weirich and Khononov), Cockburn's "Prioritizing Forces in
  Software Design" (the origin of Protected Variations), and the DDD
  bounded-context heuristics of Tune & Millett, Tigges and Plöd cited by
  Kapferer. §7 lists them.
- Criteria already in the catalogue were not re-mined from the content surveys;
  each candidate's duplicate note points to the entry instead.

**How the passes worked, and where they departed from the rules.** The root
brief's pass rules bound every pass: no personal identifier to any service, no
browser, no spoofed or browser user-agent, no re-request of a walled page,
incremental registers, and no jj command while passes ran. The fetch helper
used curl's own user-agent. The departures, each small, are recorded here:

- The fetch helper reported two Wikipedia pages (connascence, GRASP) as
  blocked, because the page code contains the word "captcha". Each response was
  in fact the article. Neither page was requested again; the text was
  extracted from the single saved response and used only as secondary context.
- Two passes wrote their records at the end rather than after each batch
  (Ousterhout in full, Service Cutter in four appends). Every source was saved
  as it was fetched, so an interruption would have lost records, not evidence.
- The Richardson pass tried an unreachable host three times by different URLs
  (connection failures, not a wall). The Connascence pass read a 2001 forum
  thread once before recognising it as an unauthorised reproduction of
  Page-Jones's book text; it quotes and relies on nothing from it.
- The Ousterhout extract is an image PDF; its text was produced by local OCR of
  the saved file. The Parnas 1979 text is badly damaged OCR; quotations from it
  close intra-word spaces and mark remaining damage `[sic OCR]` in the pass
  register.
- Searches surfaced unauthorised full copies of *The Hard Parts*, *The Art of
  Systems Architecting* (2nd and 3rd editions), Ousterhout's book and Riel's
  full list. None was opened.

**Provenance judgements.** Riel's heuristics list is the author's own 1996
posting to a mailing list, archived by his former research group; this
register treats it as author-released. Chapter 7 of *The Hard Parts* is the
publisher's free chapter as Thoughtworks distributes it. The pageplace preview
of the same book is treated as a publisher preview; only the chapter 5 pattern
names depend on it, and they also appear in the authors' own workshop outline.

**Quotation check.** A script matched every quotation of twelve characters or
more in this register against the passes' saved source texts and the
repository's catalogue files, and every one matched. A few matched only once
punctuation and spacing were ignored: the damaged OCR of Parnas 1972 and 1979,
Lakos's slide line breaks (written " / " here) and PDF hyphenation in *The Hard
Parts*. Two one-word mutations of real quotations and one invented phrase had
to fail, and did. The script also listed the source files behind each
quotation. Every quotation whose files belonged to a catalogue other than the
nearest key beside it was read by hand. Each was correctly attributed, or it
was reworded so the attribution is explicit. The saved texts are the passes'
working copies, not part of the repository; the locators in each record point
to the published sources.

## 3. Candidates by entanglement kind

Each candidate is filed under its **primary** kind: the kind whose
classification sentence ("changing/checking X requires Y because of Z") the
criterion most directly tests. Secondary kinds follow in the record. Every kind
assignment is this register's inference; the sources use their own
vocabulary. The identifiers (CF-nn) are this register's, for the admission
step's disposition table; they are not proposed entry slugs, and they are not
ordered by section.

A source row reads `key: criterion name (locator; access)`. Access is **full**
(the criterion's text was read), **summary** (an open summary, slide or
preview only), **secondary** (someone else's description) or **name** (the
name only).

**All candidates.** The type, the primary kind and the note against the
catalogue; the records below carry the reasons.

| ID | Candidate | Type | Primary kind | Against the catalogue |
|---|---|---|---|---|
| CF-01 | Hide each decision likely to change in one unit | Field contribution | `shared-decision` | Duplicates `hide-a-changeable-decision` |
| CF-02 | Gather what changes together; separate what changes for different reasons | Field contribution | `shared-decision` | Duplicates `split-by-reason-for-change` and `merge-units-that-change-together` |
| CF-03 | Protect only a variation you can name | Field contribution | `shared-decision` | Duplicates the variation conditions of `invert-a-dependency`, `separate-policy-from-mechanism`, `hide-a-changeable-decision` and `purposeful-ports` |
| CF-04 | Do not hide what the caller needs | Field contribution | `shared-decision` | Specialises the contraindication of `hide-a-changeable-decision` |
| CF-05 | Keep strong coupling close and weaken what crosses a boundary | Field contribution | `shared-decision` | Specialises `merge-units-that-change-together`, `carry-the-guarantee-in-the-value`, `purposeful-ports` |
| CF-06 | Separate a general mechanism from its special-purpose uses | New entry (one form); field contribution | `shared-decision` | Specialises `separate-policy-from-mechanism` and `build-on-the-simpler-mechanism`; the interface form is new |
| CF-07 | Keep a unit to one abstraction; spin off what shares no data | Field contribution | `shared-decision` | Specialises the signals of `split-by-reason-for-change` |
| CF-08 | Place behaviour with the data it uses | Field contribution | `shared-decision` | Duplicates `place-a-responsibility-with-the-data-it-uses`; conflicts with CF-30 |
| CF-09 | Shared domain code pulls units together; shared infrastructure code does not | Field contribution | `shared-decision` | Specialises `unify-variants-into-a-general-unit`, `duplicate-a-small-piece-to-cut-a-dependency`, `merge-units-that-change-together` |
| CF-10 | Keep what must commit atomically under one owner | Field contribution | `split-invariant` | Duplicates `one-consistency-unit-per-invariant` and the matching contraindication of `run-local-transactions-with-compensations` |
| CF-11 | Place a cross-entity constraint by the volatility of its knowledge | Field contribution | `split-invariant` | Specialises `hide-a-changeable-decision` and `one-consistency-unit-per-invariant` |
| CF-20 | Do not cut along the order of processing | Field contribution | `step-coordination` | Conflicts in part with `split-into-phases`; sharpens its independent-change condition |
| CF-21 | Keep an ordering or update policy under one owner | Field contribution | `step-coordination` | Specialises `orchestrate-the-flow` and `insert-an-intermediary` |
| CF-22 | Centralised, delegated and dispersed control | Field contribution | `step-coordination` | Specialises the forces of `orchestrate-the-flow` and `give-peers-a-higher-level-owner` |
| CF-30 | Separate essential logic from state, and both from accidental state and control | Field contribution | `logic-effects` | Specialises `separate-calculation-from-effects` and `derive-redundant-state` |
| CF-31 | Hidden state localises change; explicit inputs aid reasoning | Field contribution | `logic-effects` | Specialises the forces of `make-inputs-explicit` |
| CF-40 | Pull complexity down; do not export decisions to callers | Field contribution | `caller-obligation` | Specialises `assign-obligation-to-its-authority`, `define-errors-out-of-existence`; duplicates `weaken-an-over-specified-promise` for Parnas's case |
| CF-41 | Give each client group its own interface onto one implementation | New entry | `dependency-tangle` | New; overlaps `purposeful-ports` and `split-by-reason-for-change` |
| CF-42 | Let only stable, explicit, small data cross a boundary | Field contribution | `caller-obligation` | Specialises `stop-exposing-a-mutable-representation`, `coarsen-a-chatty-interface`, `link-to-related-data-instead-of-embedding-it` |
| CF-50 | Keep dependencies acyclic and decide each use | Field contribution | `dependency-tangle` | Duplicates `slice-into-levels`, `move-responsibility-to-break-a-cycle`, `invert-a-dependency`; adds a near miss |
| CF-51 | Depend in the direction of stability | Field contribution | `dependency-tangle` | Specialises `invert-a-dependency` (contraindication) and `restrict-dependencies-to-declared-paths` |
| CF-52 | Declare the allowed dependencies in advance; restrict who may use a leaky interface | Field contribution | `dependency-tangle` | Specialises `restrict-dependencies-to-declared-paths` |
| CF-53 | Build, link and test coupling is a boundary cost | Field contribution | `dependency-tangle` | Specialises `duplicate-a-small-piece-to-cut-a-dependency` and `invert-a-dependency` |
| CF-60 | Siblings compose through their container or a structurer | Field contribution | `implicit-composition` | Specialises `give-peers-a-higher-level-owner` |
| CF-65 | A required separation is a boundary the design may not merge | Field contribution | `requirement-coupling` | Duplicates the justification clause of `merge-units-that-change-together` |
| CF-66 | A promised availability or latency pulls parts together or weakens the promise | Field contribution | `requirement-coupling` | Specialises `weaken-an-over-specified-promise` and `offer-a-weaker-opt-in-variant` |
| CF-70 | A boundary that hides less than it costs | Field contribution | `over-split` | Duplicates `merge-units-that-change-together` and `inline-a-function-into-its-only-caller` |
| CF-71 | Keep the logical boundary; meet efficiency and deployment needs in the implementation | Field contribution | `over-split` | Duplicates `consolidate-deployment-keep-the-logical-boundary` and `collapse-layers-in-the-implementation` |
| CF-72 | Communication across a boundary attracts its parts together | Field contribution | `over-split` | Specialises `merge-units-that-change-together` and `consolidate-deployment-keep-the-logical-boundary` |
| CF-73 | Balance granularity: cost within a large unit against ripple across small ones | Field contribution | `over-split` | Specialises the forces of the split and merge entries |
| CF-75 | Cut so that each part, or level, can be checked alone | Field contribution | `joint-verification` | Specialises the verification benefit of `slice-into-levels` and `separate-calculation-from-effects` |
| CF-80 | Weigh how hard a cut is to reverse, and when to make it | Field contribution | `transition-obstacle` | Specialises the forces of the transition entries |
| CF-81 | Decompose an existing monolith by components (*The Hard Parts*, ch. 5) | New entry (thin) | `transition-obstacle` | New; overlaps `unify-variants-into-a-general-unit` and `merge-units-that-change-together`; fields secondary |
| CF-90 | Name the change a boundary must absorb before judging it | Field contribution | `missing-decision` | Specialises the preconditions of the split and hiding entries |
| CF-91 | Every responsibility has exactly one owner | Field contribution; New entry (one form) | `missing-decision` | Specialises the checks of the split entries; the invented-owner form is new |
| CF-U1 | Separate parts whose quality requirements differ | Unmapped | unmapped | Proposed unmapped, as quality-attribute drivers were in `catalogue-moves` |
| CF-U2 | Align boundaries with team ownership | Unmapped | unmapped | Proposed unmapped, as `catalogue-moves` CM-U4 |
| CF-U3 | Separate parts whose technology or build pipeline differs | Unmapped | unmapped | Proposed unmapped |
| CF-U4 | Decompose only an organisation ready to run the result | Unmapped | unmapped | Proposed out of scope |

### 3.1 `shared-decision`

#### CF-01 Hide each decision likely to change in one unit

**Duplicates `hide-a-changeable-decision`**, which already cites Parnas. The
mining adds the procedure's observation, a source for each scale and a set of
concrete decision kinds.

- **Sources.**
  - PAR: the information-hiding criterion and the concluding procedure
    ("The Criteria", "Conclusion"; full).
  - PAR79: information hiding as three crucial steps (IV.B; full, damaged OCR).
  - PCW: the design principle restated as secrets; primary and secondary
    secrets (§II, "Module Description"; full).
  - SC: CC-4 Structural Volatility (thesis §4.2; full). CMSC: AR-4 Extract
    Aggregates by Volatility, which names CC-4 and Parnas as its reason (AR-4
    page; full).
  - GRASP: Protected Variations (Larman 2001; full).
  - MAR: the Open Closed Principle (2000 paper; full).
  - APOSD: information hiding and its red flag, information leakage (CS 190
    notes; extract ch. 6; summary).
  - BCK: model coupling (coupling.dev; summary).
- **Kinds.** `shared-decision`.
- **Criterion.**
  - PAR: "Every module in the second decomposition is characterized by its
    knowledge of a design decision which it hides from all others."
  - PCW: "system details that are likely to change independently should be the
    secrets of separate modules; the only assumptions that should appear in the
    interfaces between modules are those that are considered unlikely to
    change."
  - GRASP: "Identify points of predicted variation and create a stable
    interface around them."
- **Direction.** Splitting, one unit per decision; and keeping together
  everything that depends on one decision.
- **Observation.**
  - PAR's walk-through counts the modules each listed change touches: "The
    first change is confined to one module in both decompositions."
  - PAR's decision kinds, from the KWIC list: input format, whether data is
    held in core, the packing of characters, whether an index replaces a stored
    copy, and whether sorting happens once or on demand.
  - APOSD's leakage test: "Information leakage: opposite of information hiding -
    Implementation details exposed, other classes depend on them".
  - SC measures volatility as a classification: "How often change requests
    need to be implemented affecting a nanoentity’s structure."
  - PCW's module guide finds the owner: "The module guide tells you which
    module(s) will require a change."
- **Remedy.** PAR: "We propose instead that one begins with a list of
  difficult design decisions or design decisions which are likely to change."
  PAR79 IV.B: "The interface must be general but the contents should not be."
- **Limits.** See CF-03 (speculative protection) and CF-04 (hiding what the
  caller needs). PCW: "Applying this principle is not always easy. It is an
  attempt to minimize the expected cost of software and requires that the
  designer estimate the likelihood of changes."
- **Contributes to.** *Inference.* `hide-a-changeable-decision`: the change
  walk-through as an observation for its signals and preconditions; PAR's
  decision kinds as examples of its change axis; PCW's module guide as the
  answer to its "at hundreds of modules" force (already cited via DM C1).
- **Empty.** No source gives a measured effect of hiding a decision.
- **Evidence.** A for PAR, GRASP, MAR, APOSD, BCK and SC; R for PCW (A-7E).

#### CF-02 Gather what changes together; separate what changes for different reasons

**Duplicates `split-by-reason-for-change` (the split side) and
`merge-units-that-change-together` (the merge side).** Both entries already
cite Martin and Beck. The mining adds the definitions behind them, a measured
form of the observation, and the disagreement about what counts as "together".

- **Sources.**
  - MAR: the Single Responsibility Principle (PPP ch. 9; 2014 post; full) and
    the Common Closure Principle (2000 paper; "Granularity"; full).
  - SEI: the cohesion parameter and the criteria for Split a Responsibility
    and Maintain Semantic Coherence (TR-002 §5.2, §6.1.1, §6.2.1; full).
    SAIP: the design checklist for allocating responsibilities (ch. 7 slides;
    summary). DSA2: Redistribute Responsibilities (§3.5.1; summary).
  - TF: coupling with respect to a change; cohesion (newsletter; summary).
  - DEDM: Minimize design time coupling (force page; full).
  - SC: CC-2 Semantic Proximity (thesis §4.2; full). CMSC: AR-2, which names
    CC-2 as its reason (AR-2 page; full).
  - SAHP: code volatility (ch. 7; full).
  - PAR79: the unit of change is not a subprogram (Discussion 4; full).
  - APOSD: bring together if information is shared (CS 190 notes; summary).
- **Kinds.** `shared-decision`; the merge side is `over-split`.
- **Criterion.**
  - MAR: "Gather together the things that change for the same reasons.
    Separate those things that change for different reasons." (2014); "Classes
    that change together, belong together." (2000).
  - SEI: "We define the strength of the coupling of two responsibilities as the
    probability that a modification to one responsibility will propagate to
    the other."
  - TF: "Two elements are coupled with respect to a particular change if
    changing one element necessitates changing the other element."
  - DEDM: "The degree of design-time coupling between a pair of software
    elements is the likelihood that they need to change together for the same
    reason."
- **Direction.** Both: split along reasons that change apart, merge what
  changes together.
- **Observation.**
  - SAHP measures the rate from version control: "Objectively measuring the
    frequency of code changes in a service (easily done through standard
    facilities in any source code version-control system)".
  - TF: "you can find coupling by grepping for “make sure” in your code base".
  - DEDM: "Services that repeatedly change in lockstep due to design time
    coupling".
  - MAR's test by motive: "If you can think of more than one motive for
    changing a class, then that class has more than one responsibility."
  - SC scores co-access by use case, weighting writes most: "SCORE_WRITE_ACCESS:
    10 SCORE_READ_ACCESS: 3".
- **Remedy.** SEI: "One common criterion for splitting a responsibility is that
  the children of the responsibility can be modified independently." SAIP:
  allocate responsibilities "that will be changed (or impacted by the change)
  together in the same module". DEDM: "Package tightly coupled subdomains
  together".
- **Limits.**
  - Realised against potential coupling. TF: "These static properties are only
    potential cost. If nothing ever triggers the coupling, the cost is never
    realized."
  - The SEI split pays only on a condition: "for changes that only affect a
    portion of the initial responsibility, splitting the responsibility reduces
    the cost."
  - MAR allows re-coupling in the implementation behind separated interfaces:
    "This is not desirable, but it may be necessary."
  - History misleads. BCK: "we are naturally inclined to infer volatility by
    examining historical commit frequency. However, this method is prone to
    inaccuracies."
  - The disagreement on the criterion itself is in §4.2.
- **Contributes to.** *Inference.*
  - `split-by-reason-for-change`: SAHP's version-control measure and TF's
    "make sure" search as observations for its observed-divergence condition;
    SEI's independence criterion restates its independence condition in the
    source's words; MAR's interface-only split as a variant where the
    implementation must stay coupled.
  - `merge-units-that-change-together`: DEDM's lockstep signal and SEI's
    collocation parameter as sources for its common-change test; TF's
    realised-coupling limit as a contraindication for merging on static
    dependency alone.
- **Empty.** No source reports the effect of acting on the criterion.
- **Evidence.** A throughout.

#### CF-03 Protect only a variation you can name

**Duplicates the variation conditions** already written into three entries:
`invert-a-dependency` requires that "a variation or a check that needs the
detail replaced actually exists", `separate-policy-from-mechanism` that
"several policies are needed or the policy changes on its own schedule", and
`hide-a-changeable-decision` says to leave a decision alone "If the decision is
not expected to change and every holder is one unit already", and
`purposeful-ports` has a quality precondition that the port hides "a mechanism
decision that is likely to change or that obstructs checking". The last entry
also records SEI's wrapper condition as considered and not adopted, with its
reason. This is the most widely stated limit the mining found, and the
catalogue already carries it where it applies.

- **Sources.**
  - GRASP: the limits of Protected Variations (Larman 2001; full).
  - MAR: strategic closure (OCP) and the Mitigating Forces of the Dependency
    Inversion Principle ("Granularity"; 2000 paper; full).
  - PAR79: general against flexible (Discussion 3; full, damaged OCR).
  - PCW: likelihood-of-change estimation and review (§II; full).
  - TF: realised against potential coupling; the coupling/decoupling
    trade-off (newsletter; summary).
  - SEI: the condition on Use a Wrapper; the factors the model leaves out
    (TR-002 §6.3.2, §4; full). SAIP: deferred binding's cost (slides; summary).
  - SAHP: the extensibility disintegrator (ch. 7; full).
  - BCK: low volatility balances strong coupling (coupling.dev; summary).
  - RIEL: complexity against flexibility (preface; summary). RM: efficiency
    against universality (Rechtin 1997; full).
- **Kinds.** `shared-decision`; secondary `dependency-tangle`.
- **Criterion.**
  - GRASP: "Sometimes, the cost of speculative future proofing to achieve these
    goals outweighs the cost incurred by a simple, highly coupled “brittle”
    design that is reworked as necessary in response to true change
    pressures."
  - MAR: "100% closure is not attainable. Closure must be strategic."
  - SEI: "The cost of changing the wrapper is assumed to be less than the cost
    of changing A. If it’s not, the addition of a wrapper makes no sense."
  - SAHP: "apply this driver only if it is known ahead of time that additional
    consolidated contextual functionality is planned, desired, or part of the
    normal domain."
- **Direction.** Against a speculative split; for a split only where the
  variation is predicted or recurring.
- **Observation.** GRASP: "A good designer can identify the likely points of
  instability or variation and apply PV to those points but not others." PCW:
  estimates "are based on past experience", checked by "formal review
  procedures". SAHP: "wait on this driver as a primary means of justifying a
  granularly disintegration until a pattern can be established".
- **Remedy.** TF: "If one element can be insulated from a likely change in
  another at reasonable cost, then it’s worth doing sooner rather than later.
  Breaking other forms of coupling will be more expensive and might be better
  defered until just before a triggering change."
- **Limits.** MAR's non-volatile exception: "the string.h standard C library is
  very concrete, but is not at all volatile." BCK's legacy case: "given that’s
  a legacy system, and it’s not going to change, it’s fine to take its data
  from its database". PAR79: "No one can tell a designer how much flexibility
  and generality should be built into a product" (Discussion 3).
- **Contributes to.** *Inference.* Sources and evidence for the four existing
  conditions, and SAHP's "wait ... until a pattern can be established" as an
  observation rule for them. Nothing here reopens `purposeful-ports`'s
  decision on the wrapper condition.
- **Empty.** No source states how likely a change must be to justify the
  protection. Larman's novice, intermediate and expert contrast is anecdote.
- **Evidence.** A; GRASP's airline rules engine and pager-system scripting are
  first-hand anecdotes (R, one each).

#### CF-04 Do not hide what the caller needs

**Specialises the contraindication of `hide-a-changeable-decision`** ("If
clients depend on a performance or ordering characteristic of the hidden
decision, hiding it breaks them"). The sources extend it from performance to
any detail the caller must know to use the unit correctly.

- **Sources.**
  - APOSD: false abstraction (extract §6.4; full).
  - OTP: un-needed data abstraction and data hiding (§9.2.4; full).
  - PCW: restricted modules, where a secret cannot be confined (§"Restricted
    and Hidden Modules"; full).
- **Kinds.** `shared-decision`; secondary `caller-obligation`.
- **Criterion.** APOSD: "The backspace method in the original version of the
  text class was a false abstraction. It purported to hide information about
  which characters are deleted, but the user interface module really needs to
  know this". OTP: "un-needed data abstraction actually represents another
  common (and serious) cause of complexity."
- **Direction.** Against hiding; the detail stays explicit at the boundary.
- **Observation.** APOSD: "user interface developers are likely to read the
  code of the backspace method in order to confirm its precise behavior."
- **Remedy.** APOSD: "When the details are important, it is better to make
  them explicit and as obvious as possible". PCW, where disclosure cannot be
  avoided: "the use of modules that provide such information is restricted."
- **Limits.** OTP argues against a kind of encapsulation that Parnas advocates
  (§4.1); neither source cites the other.
- **Contributes to.** *Inference.* `hide-a-changeable-decision`: the reader
  test (callers read the implementation to confirm behaviour) as a
  contraindication signal; `open-the-implementation` as its alternative
  already. PCW's restricted form feeds CF-52.
- **Empty.** No source gives a test for when a detail "matters" beyond the
  reader test.
- **Evidence.** A.

#### CF-05 Keep strong coupling close and weaken what crosses a boundary

**Specialises `merge-units-that-change-together`** (the co-location half),
**`carry-the-guarantee-in-the-value`** and **`purposeful-ports`** (the
weakening half). No admitted entry states the rule that ties the two halves:
the stronger the coupling, the closer the parts must be. The per-form
conversions are local code edits except where they change an interface.

- **Sources.**
  - CON: the nine types and the properties strength, degree and locality
    (connascence.io; full); Weirich's Rule of Locality and Rule of Degree
    (slides; full); Page-Jones's three guidelines (secondary: Rivero).
  - BCK: integration strength, distance, the balance rule and its four
    quadrants (coupling.dev; summary).
  - RIEL: 2.7, nil or export coupling only (1996 list; summary).
- **Kinds.** `shared-decision`; secondary `over-split` (the tight-coupling
  quadrant) and `caller-obligation` (intrusive coupling).
- **Criterion.**
  - CON: "Stronger connascences are more acceptible within a module. Weaker
    connascences should be used between entities that are far apart (in
    separate modules or even codebases)." Weirich: "As the distance between
    software elements increases, use weaker forms of connascence."
  - BCK: "High integration strength is balanced by low distance: the components
    must co-evolve, but cascading changes are not costly to implement. This
    relationship represents high cohesion."
  - Page-Jones (secondary: Rivero): "Minimize any remaining connascence that
    crosses encapsulation boundaries."
- **Direction.** Both: co-locate strongly coupled parts; separate only what
  shares weak, explicit knowledge.
- **Observation.**
  - CON's strength order is stated in prose only in part ("connascence of name
    is the weakest connascence"; "Static connascences are considered to be
    weaker than dynamic connascences"). The full order exists only as the
    site's sort metadata, and sources disagree on position against algorithm
    (§4.5).
  - BCK's four levels, strongest first: intrusive ("Intrusive coupling occurs
    when private interfaces are used for integration."), functional, model and
    contract coupling.
  - BCK's quadrants name the failure states: "This is what is typically called
    tight coupling—or a step toward a distributed monolith." and "we have a set
    of unrelated components located close to each other—a state known as low
    cohesion."
  - CON's degree: "Does the coupling in question affect 2 entities, or 200?"
- **Remedy.** Per form, from CON and Weirich: meaning to name by a named
  constant, meaning to type ("It can be improved to connascence of type by
  creating a 'Cost' type"), position to name ("turning the list into a
  dictionary or class"), algorithm to name by one shared function. BCK: "If you
  can turn a model coupling into contract coupling, probably, you should do it.
  But not always. Sometimes you have to share a model."
- **Limits.** CON: converting meaning to name "increased the amount of
  connascence of name". BCK's volatility exception: "If a component shares a
  large amount of knowledge but is not expected to change—for example, a legacy
  system that is no longer evolving—the effects of shared knowledge are
  balanced by its low volatility." BCK on the binary form: "For brevity, this
  article uses a simple binary model".
- **Contributes to.** *Inference.*
  - `merge-units-that-change-together`: the tight-coupling quadrant (strong
    knowledge shared across a distant boundary) as a signal, and the
    low-cohesion quadrant as its near miss.
  - `carry-the-guarantee-in-the-value`: meaning-to-type as a source.
  - `purposeful-ports` and `contain-compatibility-at-a-boundary`: model-to-
    contract coupling as a source ("Façade, Open-host service / Published
    language (DDD), Anti-corruption layer (DDD), Data transfer objects").
  - `stop-exposing-a-mutable-representation`: intrusive coupling and RIEL 2.7
    as signals.
  - The balance rule and the strength orders are selection aids (§5.1).
- **Empty.** Page-Jones's own wording and order could not be read; the numeric
  balance formula is book-only.
- **Evidence.** A. Rutherford's report of using the strength order to choose
  the next refactoring is secondary R.

#### CF-06 Separate a general mechanism from its special-purpose uses

**Specialises `separate-policy-from-mechanism` and
`build-on-the-simpler-mechanism`**, and **one form is new.** The new form is
Ousterhout's: an interface shaped by one caller's operations, made general so
that the caller-specific knowledge moves out of the unit. Neither entry's
predicate holds it. `separate-policy-from-mechanism` needs a policy "that must
vary independently", and `build-on-the-simpler-mechanism` needs two functions,
one of which can be built on the other. The text class of Ousterhout's example
has neither. Its interface carries the user interface's operations
("backspace", "delete selection").

- **Sources.**
  - APOSD: general-purpose modules are deeper; separate general-purpose and
    special-purpose code; push specialisation up or down (extract ch. 6; full).
  - PAR79: components that perform more than one function (III.C; full,
    damaged OCR).
  - LAK: do not colocate non-primitive functionality (CppCon 2016 slides
    849–964; Vol. I headings; summary).
  - RM, TRIZ: efficiency against universality; universality (Rechtin 1997;
    TRIZ principle 6; full).
- **Kinds.** `shared-decision`; secondary `caller-obligation`.
- **Criterion.** APOSD: "the module’s functionality should reflect your current
  needs, but its interface should not. Instead, the interface should be general
  enough to support multiple uses." and "specialized code should be cleanly
  separated from general-purpose code."
- **Direction.** Splitting: the general mechanism from its special uses.
- **Observation.** APOSD: "If a method is designed for one particular use, such
  as the backspace method, that is a red flag that it may be too
  special-purpose." and "If you have to write a lot of additional code to use a
  class for your current purpose, that’s a red flag that the interface doesn’t
  provide the right functionality." Three questions: "What is the simplest
  interface that will cover all my current needs?"; "In how many situations
  will this method be used?"; "Is this API easy to use for my current needs?"
- **Remedy.** APOSD: "See if you can replace several special-purpose methods
  with a single general-purpose method." The undo example splits three ways:
  the general mechanism, the specific actions and the grouping policy, and
  "Each of these categories can be implemented without any understanding of
  the other categories."
- **Limits.** APOSD: "Reducing the number of methods makes sense only as long
  as the API for each individual method stays simple"; "don’t get carried away
  and build something so general-purpose that it is difficult to use for your
  current needs." The rule concerns one mechanism at a time: "it may make sense
  to combine special-purpose code for one mechanism with general-purpose code
  for another." RM: "Efficiency is inversely proportional to universality."
- **Contributes to.** *Inference.* A new-entry candidate for the interface
  form, *Generalise an interface shaped by one caller*, with near misses
  `separate-policy-from-mechanism` (a varying policy) and
  `build-on-the-simpler-mechanism` (two fused functions); CF-03 bounds it. The
  undo three-way split is a worked source for `separate-policy-from-mechanism`.
- **Empty.** Transition, invariant and inverse are empty; the source is about
  new code.
- **Evidence.** A: classroom experience ("general-purpose classes were almost
  always better than special-purpose alternatives").

#### CF-07 Keep a unit to one abstraction; spin off what shares no data

**Specialises the signals of `split-by-reason-for-change`.** These are
structural cohesion signals. The entry's predicate asks for change history or
change scenarios; a structural signal is evidence to look for them, not a
substitute.

- **Sources.**
  - RIEL: 2.8 one key abstraction; 2.10 spin off non-related information; 3.2
    god classes; 3.4 non-communicating behaviour; 4.6 most methods use most
    data (1996 list; summary).
  - RDD: role overload as a split signal; "Don't make any one role too big"
    (1992 article; 2006 notes; summary).
  - GRASP: High Cohesion (secondary: Grzybek; primary application in the
    sample chapter).
  - SAHP: service scope and function (ch. 7; full).
  - APOSD: keep apart unrelated information (CS 190 notes; summary).
- **Kinds.** `shared-decision`.
- **Criterion.** RIEL 2.10: "Spin off non-related information into another
  class (i.e. non-communicating behavior)." RIEL 3.4 defines the term: "methods
  which operate on a proper subset of the data members of a class". SAHP: "Is
  the service doing too many unrelated things?"
- **Direction.** Splitting.
- **Observation.** RIEL 3.2's name test: "Be very suspicious of an abstraction
  whose name contains Driver, Manager, System, or Subsystem." SAHP's naming
  test: "if a service is too hard to name because it’s doing multiple things,
  then consider breaking apart the service." RDD's role question: "Is it
  perhaps taking on too many behaviors by assuming both a coordinating role as
  well as performing a useful service?"
- **Remedy.** Spin off (RIEL); "create new classes of objects to share the
  load" (RDD).
- **Limits.**
  - SAHP: cohesion "is nevertheless highly subjective when it comes to
    services", and strong cohesion alone does not justify a split.
  - SAHP's post-split check: "always check to see if strong cohesion can be
    formed with the “leftover” functionality."
  - RDD encourages blends: "Common blends: service provider and information
    holder, interfacer and service provider, structurer and information
    holder."
- **Contributes to.** *Inference.* `split-by-reason-for-change`: disjoint
  method and field clusters, a name that needs "and" or "Manager", and a
  role mix as signals; SAHP's leftover-cohesion check as a check for every
  split entry.
- **Empty.** No source ties structural cohesion to change cost.
- **Evidence.** A.

#### CF-08 Place behaviour with the data it uses

**Duplicates `place-a-responsibility-with-the-data-it-uses`.** **Conflicts
with CF-30**, which separates logic from state.

- **Sources.** GRASP: Information Expert (sample chapter; summary). RIEL: 2.9,
  3.3 (1996 list; summary). RDD: "Keep behavior with related information"
  (2006 notes; summary). PAR: decomposition 1 (full).
- **Kinds.** `shared-decision`.
- **Criterion.** GRASP: "Information Expert suggests that the object that has
  the information required to fulfill the responsibility should do it." RIEL
  2.9: "Keep related data and behavior in one place."
- **Direction.** Keeping together.
- **Observation.** RIEL 3.3: "Beware of classes that have many accessor methods
  defined in their public interface, many of them imply that related data and
  behavior are not being kept in one place."
- **Remedy.** Move the behaviour to the data holder.
- **Limits.** RIEL 3.6 names it as one reason models depart from the real
  world. GRASP yields to Controller and Creator: "As always, Expert should be
  the first pattern considered unless it is a controller or creation problem".
  OTP separates logic from state (CF-30); `split-into-phases` and
  `separate-calculation-from-effects` rest on that side.
- **Contributes to.** *Inference.* The accessor count as a signal for the
  entry's behaviour form; the conflict with CF-30 as a near miss (logic that
  must be checked without its state).
- **Empty.** Evidence of effect.
- **Evidence.** A.

#### CF-09 Shared domain code pulls units together; shared infrastructure code does not

**Specialises `unify-variants-into-a-general-unit`,
`duplicate-a-small-piece-to-cut-a-dependency` and
`merge-units-that-change-together`.** The sources supply a discriminator the
two duplication entries need: whether the shared part is domain logic that
changes with the units, or infrastructure that does not.

- **Sources.**
  - SAHP: the shared-code integrator (ch. 7; full); Gather Common Domain
    Components (ch. 5; secondary: Lebrero).
  - SEI: Abstract Common Services (TR-002 §6.2.2; full). SAIP: Refactor
    (slides; summary).
  - APOSD: bring together to eliminate duplication (CS 190 notes; name).
  - RIEL: 5.8 to 5.11, the kinds of commonality (1996 list; summary).
  - PAR79: duplication against loops in "uses" (III.D, Discussion 5; full).
- **Kinds.** `shared-decision`; secondary `over-split`.
- **Criterion.** SAHP: "if the percentage of shared domain code is relatively
  high", with its example of shared domain code that "makes up over 40%" of the codebase; "Frequent
  shared code changes"; "Defects that cannot be versioned". SEI: "Since A’ and
  B’ provide essentially the same service, they could be implemented only once
  in a slightly more general form."
- **Direction.** Merging, or extracting one shared part, when the shared code
  is domain logic.
- **Observation.** SAHP's share of common domain code and the frequency of its
  change; RIEL's kind of commonality: data only (a contained class), data and
  behaviour (a common base), interface only ("only if they will be used
  polymorphically").
- **Remedy.** SAHP: "consolidate these five services into a single service to
  avoid multiple deployments". SEI: implement the service once.
- **Limits.** SAHP: "infrastructure-related cross-cutting functionality such as
  logging, auditing, authentication, authorization, and monitoring that all
  services use is not a good driver for putting services back together";
  versioning as a mitigation. PAR79: "some duplication of effort seems preferable to a system in which nothing runs unless everything" runs.
- **Contributes to.** *Inference.* The domain-or-infrastructure fact as a
  discriminator between `unify-variants-into-a-general-unit` and
  `duplicate-a-small-piece-to-cut-a-dependency`; SAHP's "defects that cannot be
  versioned" as a signal that the variants' shared part must change together;
  RIEL 5.11 as a precondition on unifying by interface alone.
- **Empty.** The 40 percent figure is an example, not a threshold the authors
  defend.
- **Evidence.** A.

### 3.2 `split-invariant`

#### CF-10 Keep what must commit atomically under one owner

**Duplicates `one-consistency-unit-per-invariant`**, and the contraindication
of `run-local-transactions-with-compensations` that already points to it ("If
the participants' state can share one owner"). That entry's isolation
condition already excludes the dirty-read case Richardson names. The mining
adds observations, a per-operation strength and the decision owner.

- **Sources.**
  - SC: CC-9 Consistency Constraint and CC-1 Identity and Lifecycle
    Commonality (thesis §4.2; full). CMSC: AR-1 and AR-6, which name CC-1
    (AR pages; full).
  - DEDM: Prefer ACID over BASE (force page; full).
  - SAHP: the database-transactions and data-relationships integrators (ch. 7;
    full).
  - BCK: functional coupling, "transactional" degree (coupling.dev; summary).
  - CON: connascence of value and of identity (connascence.io; full).
- **Kinds.** `split-invariant`; secondary `requirement-coupling` where the
  atomicity is a promise.
- **Criterion.**
  - SC CC-9: "A group of nanoentities that have a dependent state and therefore
    need to be kept consistent to each other.", with Dahan's rule on the card:
    "If modifying the value of one attribute involves changing the value of
    another, then those two attributes should fall under the responsibility of
    the same service."
  - SAHP: "Is an ACID transaction required between separate services?"
  - DEDM: "the desire to implement an operation using an ACID transaction acts
    as an attractive force between the operation’s subdomains."
  - CON: "Connascence of value is when several values must change together."
- **Direction.** Keeping together, or merging.
- **Observation.**
  - SAHP's function-to-table map, "where owner implies writes (and
    corresponding reads) and access implies read-only access to a table not
    owned by that function", with the symptom that "every operation in
    Service B requires access to data in table 5 (owned by Service C)".
  - DEDM: whether the distributed form needs compensating transactions, and
    whether its lack of isolation allows "what is termed a dirty read".
  - SAHP's failure symptom: "data is left in an inconsistent state, resulting
    in complex error handling".
- **Remedy.** SAHP: "if having a single-unit-of-work ACID transaction is
  required from a business perspective, these services should be consolidated
  into a single service". DEDM: "eliminate the need for compensating
  transactions by collocating" the subdomains.
- **Limits.**
  - The force varies per operation. DEDM: "The strength of the force depends
    upon the details of an operation."; a two-step create-then-notify case:
    "the lack of ACID transactions is not a significant problem."
  - Merging may break the repulsive forces: "it might violate one or more of
    the dark energy forces." (DEDM).
  - The business decides, and may choose otherwise: SAHP's second worked
    trade-off keeps the services separate for security and will "work out how
    we can mitigate some of the issues with data consistency".
  - SC's constraints are soft in the tool: a weighted score, not a partition
    rule (the pass's reading of the scorer code, against the thesis wording
    "guarantees").
  - SAHP: "in most cases it isn’t feasible to reorganize database table entity
    relationships for the sake of breaking apart a service."
- **Contributes to.** *Inference.*
  - `one-consistency-unit-per-invariant`: the function-to-table map and the
    need for compensation as observations for its true-invariant condition;
    SAHP's "required from a business perspective" as an authority precondition.
  - `run-local-transactions-with-compensations`: DEDM's two createOrder()
    cases as sources for its existing contraindication and isolation
    condition.
  - `split-an-entity-between-contexts-sharing-its-identity`: SC CC-1 ("share a
    common lifecycle (create, read, update, delete)", ESOCC) as the near miss
    where the lifecycle, not only the identity, is shared.
- **Empty.** No source measures the cost of the compensating alternative.
- **Evidence.** A; SC's sample systems (A, self-judged).

#### CF-11 Place a cross-entity constraint by the volatility of its knowledge

**Specialises `hide-a-changeable-decision` and
`one-consistency-unit-per-invariant`.** Riel states a pair of heuristics
selected by one fact, and Moseley & Marks argue that encapsulation places such
constraints badly.

- **Sources.** RIEL: 4.9 to 4.12 (1996 list; summary). OTP: encapsulation and
  multi-object constraints (§5.1.1; full).
- **Kinds.** `split-invariant`; secondary `shared-decision`.
- **Criterion.** RIEL 4.11: "The semantic information on which a constraint is
  based is best placed in a central third-party object when that information is
  volatile." RIEL 4.12: "The semantic information on which a constraint is
  based is best decentralized among the classes involved in the constraint when
  that information is stable."
- **Direction.** Both, chosen by volatility.
- **Observation.** OTP: "if several of the access procedures access or
  manipulate the same bit of state, then there may be several places where a
  given constraint must be enforced".
- **Remedy.** RIEL: a central third party for volatile constraint knowledge.
  OTP: constraints in the logic, not in the objects: "the logic specifies a set
  of integrity constraints — boolean expressions which must hold at all times."
- **Limits.** OTP: "encapsulation-based integrity constraint enforcement is
  strongly biased toward single-object constraints". RIEL 4.9: a class per
  constraint "Often this will lead to a proliferation of classes".
- **Contributes to.** *Inference.* `one-consistency-unit-per-invariant`: a near
  miss where the constraint's *knowledge* is volatile but its state has one
  owner; the alternative is `hide-a-changeable-decision` over the rule.
- **Empty.** Everything beyond the one-sentence statements.
- **Evidence.** A.

### 3.3 `step-coordination`

#### CF-20 Do not cut along the order of processing

**Conflicts in part with `split-into-phases`.** Four sources reject
boundaries that follow execution order; the entry recommends one. The
entry survives the warning through two parts of its own text, its
independent-change condition and the contraindication "If every change crosses
the format, keep the concerns together". The sources give that condition a
sharper test. The predicate needs only that *a* change or check touches one
concern without the other, so it admits phases whose intermediate format is
itself a decision likely to change. Parnas's KWIC case shows such a change
crossing every phase.

- **Sources.**
  - PAR: the processing-step (flowchart) criterion, rejected ("The Criteria",
    "Conclusion"; full).
  - PAR79: a chain of data-transforming components (III.B; full, damaged OCR).
  - APOSD: temporal decomposition as a red flag (CS 190 notes; summary).
  - OTP: control as accidental (§7.1.2; full).
- **Kinds.** `step-coordination`; secondary `shared-decision`.
- **Criterion.** PAR: "the order in time in which processing is expected to
  take place should not be used in making the decomposition into modules."
  APOSD: "Temporal decomposition: one of the most common causes of information
  leakage - Code structure reflects the order in which operations execute".
- **Direction.** Against a split by phase; for a split by hidden decision.
- **Observation.** PAR: in the phase decomposition "the interfaces between the
  modules are the fairly complex formats and table organizations described
  above", and a storage change "would result in changes in every module!".
  PAR79: the successor's input requirements depend on the predecessor's
  output, so a phase is "hard to remove".
- **Remedy.** PAR: begin from the list of decisions likely to change (CF-01).
- **Limits.** PAR records the other side: the phase decomposition is cheaper
  to run, since "there is relatively infrequent transfer of control between
  modules", and it was "a useful abstraction for systems with on the order of
  5,000-10,000 instructions".
- **Contributes to.** *Inference.* `split-into-phases`: a near miss, *phases whose intermediate format encodes a decision likely to change*, with the
  alternative `hide-a-changeable-decision` over the format; the change
  walk-through of CF-01 as the observation for its independent-change
  condition. PAR, PAR79, APOSD and OTP as sources recorded against the entry.
- **Empty.** No source reports a case where a phase split was the right cut.
- **Evidence.** A; PAR's translator project (R, one report).

#### CF-21 Keep an ordering or update policy under one owner

**Specialises `orchestrate-the-flow` and `insert-an-intermediary`.** Parnas
hides the processing sequence in one module; Parnas, Clements & Weiss give the
update policy between a producer and its consumers to one module, the data
banker. The data banker fits `insert-an-intermediary`'s predicate (parts that
run at different rates), and adds a policy the entry does not name: when a
value is recomputed.

- **Sources.**
  - PAR: decomposition 5, hide the processing sequence (full).
  - PCW: the Data Banker Module (B:3.3; full).
  - CON: connascence of execution and of timing (connascence.io; full).
  - BCK: temporal coupling as the lowest degree of functional coupling
    (coupling.dev; summary).
- **Kinds.** `step-coordination`; secondary `implicit-composition`.
- **Criterion.** PAR: "The sequence in which certain items will be processed
  should (as far as practical) be hidden within a single module." PCW: the Data Banker Module, a middleman that "determines when new values for
  these data are computed."
- **Direction.** Splitting the ordering or policy out, into one owner.
- **Observation.** CON: "Connascence of execution is when the order of
  execution of multiple components is important."; "locks must be acquired and
  released in the same order everywhere in the entire codebase".
- **Remedy.** PCW: "The producer and consumers of a particular datum can be
  written without knowing whether or not the Data Banker stores the value or
  when a stored value is updated."
- **Limits.** PCW: "The Data Banker is not used if consumers require specific
  members of the sequence of values computed by the producer or if they require
  values associated with a specific time". PAR: "(as far as practical)".
- **Contributes to.** *Inference.* `insert-an-intermediary`: the data banker as
  a variant whose contract is an update policy, with PCW's exclusion as its
  contraindication. `orchestrate-the-flow`: PAR's rule as the principle behind
  its single coordinator.
- **Empty.** Evidence of effect beyond the A-7E design.
- **Evidence.** A; R for the data banker (A-7E).

#### CF-22 Centralised, delegated and dispersed control

**Specialises the forces of `orchestrate-the-flow` and
`give-peers-a-higher-level-owner`.** Wirfs-Brock names what a single
coordinator costs, which the orchestration entry records only in part.

- **Sources.**
  - RDD: the three control styles and the three extra 1994 styles (2006 notes;
    1994 article; full).
  - RIEL: 3.1 distribute intelligence; 3.2 god classes (1996 list; summary).
  - SAHP: orchestration as the alternative to merging a workflow (ch. 7; full).
  - DEDM: collaboration patterns change the strength of the attractive forces
    (overview post; QCon SF 2022 transcript; full).
- **Kinds.** `step-coordination`; secondary `over-split` (dispersed control).
- **Criterion.** RDD, centralised: "you place major decision-making
  responsibilities in only a few objects—those stereotyped as controllers.";
  delegated: "Decisions made by controllers will be limited to deciding what
  should be done and handling exceptions."; dispersed: "distributing
  decision-making across many objects involved in a task."
- **Direction.** Both; RDD prefers delegation.
- **Observation.** RDD's symptoms of centralised control: "Controllers becoming
  dependent on information holders' contents"; "Changes rippling among
  controller and controlled objects". Of dispersed control: "Little or no value
  added by those receiving a message and merely delegating to the next object
  in the chain".
- **Remedy.** RDD: "objects with control responsibilities tend to be
  coordinators rather than controllers controlling every action." DEDM: redesign
  the operation's collaboration before repartitioning: "Sometimes, you can
  reduce the strength of those forces by redesigning the operation.
  Alternatively, you might need to repartition the subdomains."
- **Limits.** RDD's case for centralisation: "Control is easy to locate.
  Changing the order of task steps is much simpler if all control is
  concentrated into a single object." Delegation's cost: "Objects in such a
  long chain may appear to ‘pass the buck’".
- **Contributes to.** *Inference.* `orchestrate-the-flow`: RDD's centralised
  symptoms as a contraindication (the coordinator reads and writes the
  participants' data), with the alternative of delegating decisions to the
  participants; dispersed-control symptoms as a signal for CF-70.
- **Empty.** RDD's metrics study compares two designs of one system only.
- **Evidence.** R ("How Designs Differ": "the design metrics indicate that the
  data-driven design was more complex, and had more dependencies between
  objects."); A otherwise.

### 3.4 `logic-effects`

#### CF-30 Separate essential logic from state, and both from accidental state and control

**Specialises `separate-calculation-from-effects` and
`derive-redundant-state`**; the latter already cites Moseley & Marks. The
mining adds the removability test, the allowed references between the parts,
and two criteria that Service Cutter's catalogue does not cover.

- **Sources.**
  - OTP: essential against accidental complexity; Table 1; the Separate
    recommendation; the removability test; Figure 1 (§6, §7; full).
  - CMSC: decomposition criteria DC-5 and DC-6, marked "Not covered" by
    Service Cutter (Kapferer 2019, Table 2.1; full).
  - RIEL: 3.5 the model never depends on the interface (1996 list; summary).
  - PCW: hardware-hiding, behaviour-hiding and software-decision modules
    (§III.A; full).
- **Kinds.** `logic-effects`; secondary `joint-verification`.
- **Criterion.** OTP: "The first thing that we're doing is to advocate
  separating out all complexity of any kind from the pure logic of the system".
  CMSC DC-5 separates processing or business logic from input and output code. RIEL 3.5: "the model should never be dependent on the interface. The
  interface should be dependent on the model."
- **Direction.** Splitting.
- **Observation.** OTP's test for what is essential: "if the user doesn't even
  know what something is (e.g. a thread pool or a loop counter ...) then it
  cannot possibly be essential". Its Table 1 classes derived data as accidental
  state: "Data of this kind can always be re-derived (from the input data — i.e.
  from the essential state) whenever required."
- **Remedy.** OTP's allowed references: the essential state "can make no
  reference to either of the other parts"; the logic "will make no reference to any part of the accidental" specification; and "changes to either of the
  others may require changes here" in the accidental part.
- **Limits.** OTP: performance and ease of expression require accidental
  state; ease of expression "clashes with the goal of separation". The
  separation is conceptual: "it may be ideal to use different languages for
  each".
- **Contributes to.** *Inference.*
  - `separate-calculation-from-effects`: the removability test (the system "should still function completely correctly"
    with the accidental but useful parts removed) as a check; OTP's reference rule as the
    dependency direction the entry's result should state.
  - `derive-redundant-state`: Table 1 as its classification, already partly
    cited.
  - The Service Cutter silence on DC-5 and DC-6 is a finding for §6: the most
    cited service-cutting catalogue has no criterion for this kind.
- **Empty.** No measured case.
- **Evidence.** A.

#### CF-31 Hidden state localises change; explicit inputs aid reasoning

**Specialises the forces of `make-inputs-explicit`.** Moseley & Marks name the
trade-off the entry makes, from the side that argues against it.

- **Sources.** OTP: state and modularity (§5.2.4; full).
- **Kinds.** `logic-effects`; secondary `dependency-tangle`.
- **Criterion.** "Working within a stateful framework it is possible to add
  state to any component without adjusting the components which invoke it."
  Against it, in a functional program you can tell "exactly what will control the outcome of a procedure (i.e. function) simply by looking at the arguments supplied where it is invoked."
- **Direction.** Both.
- **Limits.** "The trade-off is between complexity (with the ability to take a
  shortcut when making some specific types of change) and simplicity (with huge
  improvements in both testing and reasoning)."
- **Contributes to.** *Inference.* `make-inputs-explicit`: the cost side of its
  forces (every caller changes when a hidden input becomes explicit).
- **Empty.** Observation, remedy beyond the trade-off.
- **Evidence.** A.

### 3.5 `caller-obligation`

#### CF-40 Pull complexity down; do not export decisions to callers

**Specialises `assign-obligation-to-its-authority` and
`define-errors-out-of-existence`**; **duplicates
`weaken-an-over-specified-promise`** for Parnas's circular-shift case, which
that entry already cites.

- **Sources.**
  - APOSD: pull complexity downward; interfaces make the common case simple;
    overexposure (CS 190 notes; SE Radio 520; summary; overexposure name only).
  - PAR: reveal no more than necessary (the circular-shift correction; full).
  - RIEL: 2.3, 2.5, 2.6 on the public interface (1996 list; summary).
  - RDD: trust regions (2006 notes; summary).
- **Kinds.** `caller-obligation`.
- **Criterion.** APOSD: "Pull complexity down into modules: - Let a few module
  developers suffer, rather than thousands of users". PAR: "By prescribing the
  order for the shifts we have given more information than necessary and so
  unnecessarily restricted the class of systems that we can build without
  changing the definitions."
- **Direction.** Keeping the difficulty inside the lower unit.
- **Observation.** APOSD, on configuration parameters: "the user has even less
  knowledge to set those than the designer did." RIEL 2.6: "Do not clutter the
  public interface of a class with things that users of that class are not able
  to use or are not interested in using.."
- **Remedy.** APOSD: "Solve, don't punt: - Handle error conditions rather than
  throwing exceptions", and minimise configuration parameters. RDD: "Objects deep inside a trust region can be designed to not
  check for well-formed or timely requests".
- **Limits.** APOSD 1st ed. §8.3 "Taking it too far" (title only; not read).
- **Contributes to.** *Inference.* `assign-obligation-to-its-authority`:
  exported configuration as a signal that callers hold a decision the unit has
  more authority over; RDD's trust-region border as the place checks go.
  `define-errors-out-of-existence` already cites Ousterhout.
- **Empty.** When pulling down is wrong is book-only.
- **Evidence.** A.

#### CF-42 Let only stable, explicit, small data cross a boundary

**Specialises `stop-exposing-a-mutable-representation`,
`coarsen-a-chatty-interface` and `link-to-related-data-instead-of-embedding-it`.**
Service Cutter's two communication criteria judge what may form the published
language between parts; the tool never implemented them.

- **Sources.** SC: CC-10 Mutability and CC-13 Network Traffic Similarity
  (thesis §4.2, §9.4.2; full). RIEL: 2.7 and 9.2 (1996 list; summary). BCK:
  contract coupling (coupling.dev; summary).
- **Kinds.** `caller-obligation`; secondary `over-split` (traffic).
- **Criterion.** SC CC-10: "Immutable information is much simpler to manage in
  a distributed system than mutable objects. Immutable nanoentities are
  therefore good candidates for the published language shared between two
  services." SC CC-13: "Small and less frequently accessed nanoentities are
  better suited to be shared between services."
- **Direction.** Other: it selects what crosses a boundary, not whether to cut.
  SC: "Both criteria of type communication do not describe which nanoentities
  should or should not be modeled in the same service, but which nanoentities
  are more suitable for being exposed as published language".
- **Observation.** Mutable or immutable; size and access frequency by use case.
- **Remedy.** SC: "Service decomposition should be done in a way that favors
  sharing immutable nanoentities over mutable ones." RIEL 9.2: "Do not change
  the state of an object without going through its public interface."
- **Limits.** SC: "we only implemented 14 out of 16 identified coupling
  criteria"; the two communication criteria are the missing two.
- **Contributes to.** *Inference.* `stop-exposing-a-mutable-representation`:
  Dahan's observation on the card ("When you find something immutable, that is
  an indication that there is some loose coupling between the two sides passing
  immutable data.") as evidence; `coarsen-a-chatty-interface` and
  `link-to-related-data-instead-of-embedding-it`: size times frequency as the
  observation that decides between them.
- **Empty.** Everything the tool did not implement.
- **Evidence.** A.

### 3.6 `dependency-tangle`

#### CF-41 Give each client group its own interface onto one implementation

**New.** No admitted entry splits an interface by its clients while leaving
the implementation whole. It overlaps two entries, and a fact tells each
apart. `purposeful-ports` states an application's need of an *external
mechanism* as purpose-specific interactions; here the provider is the system's
own unit and its clients differ. `split-by-reason-for-change` splits the
*unit*; here the unit stays, and only its interface divides. Martin states the
move as the fallback where the implementation cannot be divided.

- **Sources.** MAR: the Interface Segregation Principle (2000 paper;
  "Granularity"; full); the interface-only form of SRP (PPP ch. 9; full); the
  Common Reuse Principle (2000 paper; full).
- **Kinds.** `dependency-tangle`; secondary `shared-decision`.
- **Before.** MAR: "whenever a change is made to one of the methods that
  ClientA calls, ClientB and ClientC may be affected. It may be necessary to
  recompile and redeploy them."; CRP: "A dependency upon a package is a dependency upon everything within the package."
- **Mechanics.** MAR: "create specific interfaces for each client and multiply
  inherit them into the class."; "clients should be categorized by their type,
  and interfaces for each type of client should be created."
- **After.** MAR: "The ISP acknowledges that there are objects that require
  non-cohesive interfaces; however it suggests that clients should not know
  about them as a single class." For SRP: "It separates the two
  responsibilities into two separate interfaces".
- **Inverse.** EMPTY in the sources (merging interfaces).
- **Transition.** MAR, for evolution: "adding new interfaces to existing
  objects, rather than changing the existing interface".
- **Trade-offs.** MAR: "care must be taken not to overdo it. The specter of a
  class with hundreds of different interfaces ... would be frightening indeed."
  An interface per client would make "the service ... depend upon each and
  every client in a bizarre and unhealthy way" (the source's ellipses).
- **Invariant.** EMPTY.
- **Empty.** Invariant, inverse, evidence beyond examples.
- **Evidence.** A.

#### CF-50 Keep dependencies acyclic and decide each use

**Duplicates `slice-into-levels`** (which states Parnas's conditions and
sandwiching), **`move-responsibility-to-break-a-cycle`** and
**`invert-a-dependency`** (Martin's two remedies for a cycle). The mining adds
Lakos's rules, one near miss and a definition of what counts as a
dependency.

- **Sources.**
  - PAR: the "uses" hierarchy; hierarchy and clean decomposition are
    independent ("Hierarchical Structure"; full).
  - PAR79: loops in "uses"; the four conditions; sandwiching (III.D, IV.D; full,
    damaged OCR).
  - MAR: the Acyclic Dependencies Principle ("Granularity"; 2000 paper; full).
  - LAK: no cyclic physical dependencies; no long-distance friendships;
    logical/physical coherence (CppCon 2016 slide 56; Vol. I §2.2.24, §2.3;
    full for §2.2.24 and §2.3).
  - OTP: the references allowed between the parts (Figure 1; full).
  - RDD: restrict an object's responsibilities to a single domain (2006 notes;
    summary). RIEL: 2.2, 4.13, 5.2 (1996 list; summary).
- **Kinds.** `dependency-tangle`.
- **Criterion.** MAR: "The dependencies betwen packages must not form cycles."
  (the source's spelling). LAK: "Allowed (explicitly stated) dependencies among
  physical aggregates must be acyclic." PAR79's conditions for letting A use B
  are already in `slice-into-levels`.
- **Observation.**
  - MAR: "They have to build their test suite with CommError, GUI, Comm,
    ModemControl, Analysis, and Database!"; a cycle means packages "must always
    be released at the same time. They have, in effect, become one large
    package."
  - LAK's dependency relation includes testing: "An aggregate y Depends-On
    another aggregate x if any file in x is required in order to compile, link,
    or thoroughly test y."
  - RDD's test asks whether one object can be built without any knowledge of the other; if so, they are unlikely to belong to the same domain.
- **Remedy.** MAR: "Cycles can be broken in two ways. The first involves
  creating a new package, and the second makes use of the DIP and ISP." LAK: the
  nine levelization techniques, recorded as moves in `catalogue-moves-a.md`.
- **Limits.**
  - LAK rejects a mechanical repartition that removes a cycle at the cost of
    coherence: it would "suffice to mechanically repartition these components"
    only "If all that were needed was to have two libraries where the envelope
    of component dependencies across aggregates was acyclic", and the result is
    labelled "Logical/physical incoherence (BAD IDEA)".
  - LAK lists "Cyclic Dependency" among the four reasons to *colocate* two
    classes: a cycle may live inside a component, never across components. No
    open text states when to colocate rather than untangle.
  - PAR79: "some duplication of effort seems preferable to a system in which nothing runs unless everything" runs.
- **Contributes to.** *Inference.* `move-responsibility-to-break-a-cycle`: a
  near miss, *the cycle can be removed only by splitting a logical subsystem across physical units*, with LAK's coherence guideline ("Architecturally
  cohesive logical entities should be tightly encapsulated within physical
  ones.") as the alternative; LAK's colocation of a cycle as the merge-side
  alternative. LAK's Depends-On definition as the observation for the
  `dependency-tangle` question.
- **Empty.** Evidence of effect.
- **Evidence.** A; LAK's Bloomberg practice as reported (R, secondary to the
  talks).

#### CF-51 Depend in the direction of stability

**Specialises `invert-a-dependency`** (a contraindication it lacks) and
**`restrict-dependencies-to-declared-paths`.**

- **Sources.** MAR: the Stable Dependencies and Stable Abstractions Principles;
  the Mitigating Forces of DIP; volatility ("Stability"; 2000 paper; full).
  GRASP: Low Coupling as the sample chapter applies it (summary). BCK:
  volatility (coupling.dev; summary). DEDM: the Fast deployment pipeline page's
  use of DIP (full).
- **Kinds.** `dependency-tangle`; secondary `shared-decision`.
- **Criterion.** MAR: "Depend in the direction of stability."; "a “Good
  Dependency” is a dependency upon something with low volatility." GRASP:
  "higher coupling in and of itself is not a problem; rather, it is especially
  coupling to unstable things that is a problem."
- **Observation.** MAR's proxy: "there is one factor that influences volatility
  that is very easy to measure. I call this factor stability." (measured by the
  I metric, §5.1).
- **Remedy.** MAR: "Any package that we expect to be volatile should not be
  depended upon by a package that is difficult to change!"
- **Limits.** MAR: "Not all packages should be stable"; "The DIP makes the
  assumption that anything concrete is volatile." with the string.h exception
  (CF-03).
- **Contributes to.** *Inference.* `invert-a-dependency`: the contraindication
  *the concrete dependency is on a unit that does not change*, with the
  alternative "keep the direct dependency".
- **Empty.** A volatility measure that is not a proxy.
- **Evidence.** A.

#### CF-52 Declare the allowed dependencies in advance; restrict who may use a leaky interface

**Specialises `restrict-dependencies-to-declared-paths`.** Lakos declares the
permitted edges before code exists; Parnas, Clements & Weiss restrict the set
of users of an interface that reveals a secret. The second is a form the entry
does not state: its predicate routes a bypassing unit through a named
neighbour that already uses the lower unit, while Parnas, Clements & Weiss
restrict every use of an interface that reveals a secret, with no neighbour to
route through.

- **Sources.** LAK: "Dependency by Decree" (Vol. I §2.2.14–2.2.15; CppCon 2016
  slides 78–82; full). PCW: restricted modules (R) (§"Restricted and Hidden
  Modules"; full).
- **Kinds.** `dependency-tangle`; secondary `shared-decision`.
- **Criterion.** LAK: "The definition of every physical aggregate must comprise
  the speciﬁcation of (1) the entities it aggregates, and (2) the external
  entities that it is allowed to depend on directly." PCW: "We found that it was
  not always possible to confine information to a single module in a real
  system."
- **Observation.** LAK: "As new functionality is added, unexpected physical
  dependencies can be detected and flagged as implementation errors."
- **Remedy.** PCW: "To reduce the cost of software changes, the use of modules
  that provide such information is restricted. Restricted interfaces are
  indicated by" an (R) mark in the guide.
- **Limits.** LAK: extracting actual dependencies with tools "misses the point:
  The purpose of stating allowed dependencies is to be anticipatory, not
  reactive."
- **Contributes to.** *Inference.* `restrict-dependencies-to-declared-paths`:
  LAK as a source and a check (flag undeclared edges); PCW's restricted
  interface as a variant, *restrict the users of an interface that reveals a secret*, for admission to place as a variant paragraph or a separate entry.
- **Empty.** Evidence of effect.
- **Evidence.** A; R for PCW (A-7E).

#### CF-53 Build, link and test coupling is a boundary cost

**Specialises `duplicate-a-small-piece-to-cut-a-dependency`** (whose predicate
already names being "built, checked, released or placed" without the provider)
**and `invert-a-dependency`.** The sources separate the coupling a client
sees in its code from the coupling it pays at build, link and test time.

- **Sources.** LAK: encapsulation against insulation; the unit of release is
  atomic (CppCon 2016 slide 541; Vol. I §2.2.4; full for §2.2.4). MAR: CRP's
  revalidation cost (2000 paper; full). DEDM: Fast deployment pipeline (force
  page; full). SAHP: shared code and versioning (ch. 7; full).
- **Kinds.** `dependency-tangle`; secondary `joint-verification`.
- **Criterion.** LAK: an implementation detail "that can be altered, added, or
  removed without forcing clients to rework their code is said to be
  encapsulated", and insulated when changed "without forcing clients to
  recompile" (paraphrased from slide 541). LAK: "Every physical aggregate should
  be treated atomically for design purposes."
- **Observation.** LAK: "we must assume that any use of a UOR could well result
  in incorporating all of it — and everything it depends on — into our final
  executable program." DEDM: "Ideally, it should build, test and deploy a
  service within 15 minutes."
- **Remedy.** DEDM: "If a subdomain requires a remote test environment then
  ideally it should be packaged as a separate component."
- **Limits.** LAK's slides pose the cost of insulation as a question and do not
  answer it: "What costs are generally associated with insulation?"
- **Contributes to.** *Inference.* `duplicate-a-small-piece-to-cut-a-dependency`:
  LAK's UOR atomicity as the reason the whole provider comes along; DEDM's
  remote-test-environment case as a signal for separating a part.
- **Empty.** A measure of the cost that is not a build time.
- **Evidence.** A.

### 3.7 `implicit-composition`

#### CF-60 Siblings compose through their container or a structurer

**Specialises `give-peers-a-higher-level-owner`.** Riel forbids siblings to use
each other and routes their interaction through the container; Wirfs-Brock
extracts relationship maintenance into a structurer.

- **Sources.** RIEL: 4.13, 4.14 (1996 list; summary). RDD: the structurer
  stereotype; "Avoid taking on nonessential responsibilities" (2006 notes;
  summary). LAK: Manager Class, a levelization technique (CppCon 2016 slide
  535; recorded as a move in `catalogue-moves-a.md`).
- **Kinds.** `implicit-composition`; secondary `dependency-tangle`.
- **Criterion.** RIEL 4.14: "Objects which share lexical scope, i.e. those
  contained in the same containing class, should not have uses relationships
  between them." RIEL 4.13: "A class must know what it contains, but it should
  never know who contains it."
- **Observation.** RDD: "An object that has a lot of links to others is going
  to be harder to maintain and move to a new context."
- **Remedy.** RDD: "Assign responsibilities for maintaining nonessential
  relations to new structurers."
- **Limits.** RDD: "Too many objects with responsibilities to “glue” others
  together can also make a design brittle and hard to understand."
- **Contributes to.** *Inference.* `give-peers-a-higher-level-owner`: RIEL 4.14
  as a signal and RDD's glue warning as a contraindication.
- **Empty.** Everything beyond the statements.
- **Evidence.** A.

### 3.8 `requirement-coupling`

#### CF-65 A required separation is a boundary the design may not merge

**Duplicates the justification clause of `merge-units-that-change-together`**
("no isolation, trust, scaling or independent-ownership need justifies keeping
the boundary"). The sources supply the named cases, and one alternative: meet
the requirement by design rather than by a boundary.

- **Sources.**
  - SC: CC-16 Security Constraint; CC-12 Predefined Service Constraint (thesis
    §4.2; full).
  - DEDM: Segregate by characteristics, the regulation and security rows (force
    page; full).
  - SAHP: the security disintegrator and the customer-registration decision
    (ch. 7; full).
- **Kinds.** `requirement-coupling`; secondary `transition-obstacle` (CC-12's
  legacy case).
- **Criterion.** SC CC-16: "Groups of nanoentities are semantically related but
  must not reside in the same service in order to satisfy information security
  requirements. This restriction can be established by an external party such
  as a certification authority or an internal design team." DEDM: "segregate
  the regulated subdomains into separate service(s). This will enable you to
  develop the unregulated subdomains using DevOps practices."
- **Direction.** Keeps a boundary against every merging force.
- **Observation.** SC: "Demilitarized zones or other groups of nanoentities that
  should be composed to different services." SC CC-12, for existing systems: "A
  predefined service represents a service that already exists and and
  therefore is harder or impossible to change." (the source's repetition).
- **Remedy.** SAHP: split the service so that credit "card information can be made more secure because the set of credit card operations is going into only a single-purpose service."
- **Limits.** SAHP: "security can be controlled through design (use of a custom
  library with special encryption) rather than architecture (breaking up
  functionality into separate deployment units)."
- **Contributes to.** *Inference.* `merge-units-that-change-together`: the named
  cases as examples of its justification clause; SAHP's design alternative as a
  near miss for splitting on security alone.
- **Empty.** Evidence of effect.
- **Evidence.** A.

#### CF-66 A promised availability or latency pulls parts together or weakens the promise

**Specialises `weaken-an-over-specified-promise` and
`offer-a-weaker-opt-in-variant`.** Richardson gives two remedies for runtime
coupling, and only one of them merges.

- **Sources.** DEDM: Minimize runtime coupling (force page; full). BCK:
  runtime coupling (coupling.dev; summary). SAHP: the workflow integrator's
  fault-tolerance impact (ch. 7; full).
- **Kinds.** `requirement-coupling`; secondary `over-split`.
- **Criterion.** DEDM: "Runtime coupling is the degree to which the availability
  of one service is affected by the availability of another service." BCK:
  "Runtime coupling occurs when the availability of one component is impacted
  by the availability of another."
- **Observation.** DEDM: "the Order Service cannot respond to the POST request
  until the Customer Service responds to it." SAHP: "if Service C goes down, all
  other services become nonoperational because of a transitive dependency".
- **Remedy.** DEDM: "A local operation has no runtime coupling because all of
  its subdomains are implemented by the same service."; or "respond to a
  synchronous request with a partial outcome and then asynchronously complete
  the operation."
- **Limits.** DEDM: the second remedy "makes the client more complex since it
  must be able to handle partial outcomes". BCK: "reducing runtime coupling
  increases the distance between components. To keep coupling balanced, an
  increased distance must be compensated by reducing shared knowledge".
- **Contributes to.** *Inference.* `weaken-an-over-specified-promise`: the
  partial-outcome response as an instance (the synchronous promise becomes *a partial outcome now, the rest later*); `consolidate-deployment-keep-the-logical-boundary`:
  the co-location remedy.
- **Empty.** Evidence of effect.
- **Evidence.** A.

### 3.9 `over-split`

#### CF-70 A boundary that hides less than it costs

**Duplicates `merge-units-that-change-together`** (its tests "one cannot be
understood without reading the other" and "one unit's operations only forward
to the other's") **and `inline-a-function-into-its-only-caller`.** Both already
cite Ousterhout and Beck. The mining adds named signals from six more
catalogues and the debate about how far to split.

- **Sources.**
  - APOSD: deep and shallow modules; classitis; pass-through methods; conjoined
    methods; "Different layer, different abstraction" (CS 190 notes; debate
    README; summary).
  - RIEL: 2.11 roles, 3.9 an operation turned into a class, 3.10 agent classes,
    5.15 a derived class with one instance (1996 list; summary).
  - RDD: dispersed control (2006 notes; full).
  - BCK: the tight-coupling quadrant (coupling.dev; summary).
  - DEDM: the More the Merrier anti-pattern; the distributed monolith (posts;
    full).
  - SC: questionnaire question 6, the nanoservice antipattern (thesis §4.3;
    full). CMSC: AR-7 Merge Bounded Contexts (AR page; full).
  - TRIZ: Trimming (Nakagawa 2005; summary); Bhushan's 2008 case (full).
- **Kinds.** `over-split`.
- **Criterion.** APOSD: "Shallow class - Complex interface and/or not much
  functionality - Invoking a method isn't much easier than just typing in the
  code of the method."; two methods are entangled, "conjoined" in the book's term, "if, in order to
  understand how one of them works internally, you also need to read the code of
  the other." CMSC AR-7: "sometimes a
  decomposition may be too fine-granular".
- **Observation.**
  - APOSD: "If you've ever found yourself flipping back and forth between the
    implementations of two methods as you read code, that's a red flag that the
    methods might be entangled."
  - RIEL 3.9: "Be suspicious of any class whose name is a verb or derived from a
    verb.", "Especially those which have only one piece of meaningful behavior".
  - RDD: "Little or no value added by those receiving a message and merely
    delegating to the next object in the chain".
  - TRIZ Trimming's test: "Does the component to be trimmed perform any useful
    function in the system?"
  - Bhushan's case: splitting into more modules raised the measured complexity,
    because "of the increased number of couplings among various modules".
- **Remedy.** APOSD: "Entangled methods can usually be improved by combining
  them so that all the code is in one place." RIEL 3.9: "Ask if that piece of
  meaningful behavior needs to be migrated to some existing or undiscovered
  class."
- **Limits.** The debate (§4.3): Martin, "if I must err, I'd rather err on the
  side of decomposition. ... They can always be inlined if we judge them to have
  gone too far."; Ousterhout, "decomposition can be taken too far." Bhushan's
  case also shows the other remedy: a router between the modules brought the
  complexity back down.
- **Contributes to.** *Inference.* `merge-units-that-change-together`: the
  "flipping back and forth" observation for its understanding test; RIEL 3.9
  and RDD's value-per-hop for its forwarding test; TRIZ Trimming's two
  questions as a check. `insert-an-intermediary`: Bhushan's router as an
  alternative to merging where the couplings are many-to-many.
- **Empty.** A measured threshold.
- **Evidence.** A; R for Bhushan's one case.

#### CF-71 Keep the logical boundary; meet efficiency and deployment needs in the implementation

**Duplicates `consolidate-deployment-keep-the-logical-boundary` and
`collapse-layers-in-the-implementation`.** Seven sources separate the logical
boundary from its implementation and deployment, and several say the three
decompositions are distinct structures.

- **Sources.**
  - PAR: efficiency, a module is not a subroutine ("Efficiency and
    Implementation"; full).
  - PCW: the module, uses and process structures; the efficiency exception
    (§I, B:3.1; full).
  - PAR79: modules are not levels (Discussion 4; full, damaged OCR).
  - OTP: performance as required accidental state, declared and left to
    infrastructure (§7.2.3, §7.3.1; full).
  - LAK: deployment is not architecture (Vol. I §2.15 headings; name).
  - SC: logical against physical services (thesis §3.1; full).
  - SAHP: one service with three internal components (ch. 7 case; full).
  - RIEL: 9.1, physical criteria must not corrupt the logical design (1996
    list; summary).
- **Kinds.** `over-split`; secondary `implicit-composition`.
- **Criterion.** PAR: "To achieve an efficient implementation we must abandon
  the assumption that a module is one or more subroutines". PCW: "there is no
  simple relation between modules and processes." RIEL 9.1: "Object-oriented
  designers should never allow physical design criteria to corrupt their
  logical designs."
- **Observation.** PAR: the frequency of control transfers between modules.
  SC: "Physical services might be congruent with logical services but very
  often more complex cases split logical services in multiple physical
  services."
- **Remedy.** PAR: "a tool by means of which programs may be written as if the
  functions were subroutines, but assembled by whatever implementation is
  appropriate." SAHP: "make three distinct architectural components in the
  single service. We can delineate assignment, routing, and shared code with
  separate namespaces". OTP: "leave it to a completely separate infrastructure
  (on which our system will eventually run) to maintain."
- **Limits.** PAR: "If such a technique is used, the separation between modules
  may not be clear in the final code." RIEL 9.1 continues: "However, very often
  physical design criteria is used in the decision making process at logical
  design time."
- **Contributes to.** *Inference.* Both entries: PAR and PCW as older sources
  for their principle; SAHP's namespaces as a worked case for
  `consolidate-deployment-keep-the-logical-boundary`; PCW's three structures as
  a near miss for any split proposed to meet a process or deployment need.
- **Empty.** Evidence of effect.
- **Evidence.** A; R for PCW.

#### CF-72 Communication across a boundary attracts its parts together

**Specialises `merge-units-that-change-together` and
`consolidate-deployment-keep-the-logical-boundary`** (whose predicate names data
moving across the boundary "at a cost that dominates their work"). The sources
give the observation per operation and a rule of thumb.

- **Sources.**
  - DEDM: Simple interactions and Efficient interactions (force pages; full);
    the per-operation procedure (Assemblage step 3; full).
  - SAHP: the workflow-and-choreography integrator (ch. 7; full).
  - SC: CC-5 Latency (thesis §4.2; full).
  - RIEL: 4.1 to 4.4 on collaborators and messages (1996 list; summary).
  - RM: minimal communications between subsystems; low external complexity
    (Rechtin 1997; full).
- **Kinds.** `over-split`; secondary `step-coordination`.
- **Criterion.** DEDM: "An operation’s complexity is proportional to the number
  of components that collaborate to implement it and the number of messages
  they exchange."; "A distributed system operation’s efficiency is proportional
  to the number of messages that are exchanged between the services that
  implement it and the size of those messages." RM: "In partitioning, choose the
  elements so that they are as independent as possible, that is, elements with
  low external complexity and high internal complexity."
- **Observation.** SAHP's rule of thumb: "if 30% of the requests require a
  workflow between services to complete the request and 70% are purely atomic
  ... then it might be OK to keep the services separate. However, if the
  percentages are reversed, then consider putting them back together again."
  DEDM ranks operations first: "business critical operations that need to be
  highly available should either be local to a single service or be distributed
  across as few services as possible".
- **Remedy.** DEDM: "you should strive to group the subdomains so that the
  critical operations are as simple as possible." SC CC-5: "These nanoentities
  should be modelled in the same service to avoid remote calls."
- **Limits.** SAHP: "This assumes, of course, that overall performance matters.
  There’s more leeway in the case of backend functionality where an end user
  isn’t waiting for the request to complete." DEDM: "it’s not always possible to
  create a microservice architecture where all operations are local."
- **Contributes to.** *Inference.* `merge-units-that-change-together`: the
  per-operation count of collaborating units and messages, weighted by
  criticality, as a signal; `coarsen-a-chatty-interface` as the alternative
  that keeps the boundary.
- **Empty.** SAHP's 30/70 split is a rule of thumb, not a measured threshold.
- **Evidence.** A.

#### CF-73 Balance granularity: cost within a large unit against ripple across small ones

**Specialises the forces of the split entries and
`merge-units-that-change-together`.** Every catalogue here names both failure
states; few say how to weigh them, and those that do disagree (§4.3).

- **Sources.**
  - TF: the balance of element size (2009 essay; "Chunk Size"; full).
  - MAR: the tension between the package cohesion principles (2000 paper;
    full).
  - LAK: balance of peers; three levels are enough; component size; colocate
    only with good reason (Vol. I §2.2.2, §2.2.16–2.2.21; CppCon 2016 slide
    972; summary).
  - PCW: goals (a) and (g) (full).
  - RIEL: 4.7 no more contained objects than short-term memory; 5.4 against 5.5
    (1996 list; summary).
  - SAHP: the two opposing forces; Identify and Size Components (ch. 7; full;
    ch. 5, secondary).
  - DEDM: the two extremes (overview post; full).
- **Kinds.** `over-split`; secondary `shared-decision`.
- **Criterion.** TF: "If elements are too large, each change will be more
  expensive than it needs to be. If elements are too small, changes will ripple
  across elements." SAHP: "The secret of arriving at the appropriate level of
  granularity for a service is achieving an equilibrium between these two
  opposing forces." MAR: "These three principles are mutually exclusive. They
  cannot simultaneously be satis-fied."
- **Direction.** Both.
- **Observation.** TF: "we shouldn’t talk about function length but rather
  distribution of function length". LAK: peers "should be of comparable
  physical complexity"; a component is "typically only a few hundred to a
  thousand lines of source". RIEL 4.7: "A favorite value for this number is
  six." SAHP ch. 5 (secondary: Lebrero): "Not too big, not too small == ~ 1-2
  standard deviation from average."
- **Remedy.** MAR resolves the package tension by phase: "Early in a project,
  architects may set up the package structure such that CCP dominates ... Later,
  as the architecture stabilizes, the architects may refactor the package
  structure to maximize REP and CRP". LAK sets the burden of proof on merging:
  "Colocate logical constructs only with good reason: / i.e., friendship;
  cycles; parts-of-whole; flea-on-elephant."
- **Limits.** SAHP: "One common mistake many development teams make is focusing
  too much on granularity disintegrators while ignoring granularity
  integrators." DEDM: a fine-grained architecture "might be a fragile
  distributed monolith". LAK's four colocation criteria are open only as names
  (§7).
- **Contributes to.** *Inference.* The two-sided force paragraph for the split
  entries and `merge-units-that-change-together`, with MAR's phase rule as a
  condition. The size figures go to the evaluation (§5.1), not to predicates.
- **Empty.** No source measures the balance point.
- **Evidence.** A.

### 3.10 `joint-verification`

#### CF-75 Cut so that each part, or level, can be checked alone

**Specialises the verification benefit of `slice-into-levels` and of
`separate-calculation-from-effects`.** The sources state checkability as a
reason for a cut, and one states that a weaker language per part is the point
of the separation.

- **Sources.**
  - PAR79: each level a testable subset (IV.D.2; full, damaged OCR).
  - PCW: goal (d), test any combination of old and new module versions (full).
  - OTP: power corrupts; a restricted language per component (§4.4, §7.3.2;
    full).
  - LAK: hierarchical testability (Vol. I §2.14 headings; name).
  - DEDM: components testable locally (Fast deployment pipeline; full).
- **Kinds.** `joint-verification`; secondary `logic-effects`.
- **Criterion.** PCW: "If the interfaces of the modules are not revised, it
  should be possible to run and test any combination of old and new module
  versions." OTP: "The vital importance of separation comes simply from the fact
  that it is separation that allows us to" restrict the power of each component
  independently.
- **Observation.** OTP: "the more powerful a language (i.e. the more that is
  possible within the language), the harder it is to understand systems
  constructed in it."
- **Remedy.** OTP: "there is no sense in having control specification
  primitives in a language for specifying state."
- **Limits.** OTP: "or different subsets of the same language, provided it is
  possible to forcibly restrict each component to the relevant subset."
- **Contributes to.** *Inference.* The `checkability` conditional field of
  `slice-into-levels` (a level is a testable subset) and of
  `separate-calculation-from-effects` (the logic is checked in a restricted
  language). No source claims a verification saving; the fields should not
  either.
- **Empty.** Evidence of a narrower check.
- **Evidence.** A.

### 3.11 `transition-obstacle`

#### CF-80 Weigh how hard a cut is to reverse, and when to make it

**Specialises the forces of the transition entries** (`expand-migrate-contract`,
`branch-by-abstraction`, `separate-exposure-from-deployment`). The sources
disagree on timing (§4.4).

- **Sources.**
  - TF: reversibility; the value of tidying before a behaviour change
    (newsletter; full for the free posts).
  - LAK: good physical design from inception; re-architecture after release
    (CppCon 2016 slide 836; Vol. I §2.3; summary).
  - RM: stable intermediate forms; the first-day and first-review heuristics
    (Rechtin 1997; full).
  - BCK: intrusive coupling to a legacy system is acceptable when it will not
    change (Tech Lead Journal; summary).
  - SC: CC-12, a predefined service (thesis §4.2; full). CMSC: DC-4, existing
    services (Kapferer 2019, Table 2.1; full).
- **Kinds.** `transition-obstacle`.
- **Criterion.** TF: "There are irreversible structure changes, or at least
  expensive-to-reverse structure changes, like extracting a service. Be more
  careful with those." RM: "Complex systems will develop and evolve within an
  overall architecture much more rapidly if there are stable intermediate forms
  than if there are not."
- **Observation.** LAK: "Once released to clients, however, the already arduous
  task of re-architecting a subsystem will invariably become qualitatively more
  intractable, often insurmountably so."
- **Remedy.** TF: "If a project is one big, irreversible decision, the project
  will be more valuable if sliced into a sequence of reversible decisions."
- **Limits.** TF: "The value of tidying peaks just before the behavior change
  the tidying facilitates." against LAK: "Good physical design must be
  introduced / from the inception of an application." (the slide's line break).
- **Contributes to.** *Inference.* A force for the transition entries: an
  extracted service or published boundary is expensive to reverse, so the
  intermediate forms should be stable and each step reversible. The timing
  disagreement belongs to the redesign process, which owns when to act (§5.1).
- **Empty.** Evidence.
- **Evidence.** A; RM cites studies that "75-90 percent of the end cost was
  determined up front" (not read).

#### CF-81 Decompose an existing monolith by components (*The Hard Parts*, ch. 5)

**New (thin).** Six named patterns for moving an existing monolith towards
domain services. `catalogue-moves` did not mine them, because §11.2 lists the
book among the forces. The authorised material gives only names, pages and
the entry form; every field below is **secondary**. Two patterns overlap
admitted entries: Gather Common Domain Components with
`unify-variants-into-a-general-unit`, and Create Domain Services with the
transition entries. The discriminator is that these patterns act on a whole
codebase in a stated order, where the entries act on named units.

- **Sources.** SAHP ch. 5: Identify and Size Components (p. 84), Gather Common
  Domain Components (p. 94), Flatten Components (p. 101), Determine Component
  Dependencies (p. 111), Create Component Domains (p. 120), Create Domain
  Services (p. 126) (publisher preview contents; the authors' workshop
  outline; names). Fields: Lebrero's and Milanović's book notes (secondary).
- **Kinds.** `transition-obstacle`; secondary `shared-decision`.
- **Before.** (secondary: Milanović) component-based decomposition applies "if
  monolith is modular"; otherwise "Tactical forking (if the monolith is a big
  ball of mud)".
- **Mechanics.** (secondary: Lebrero) "Initially, apply in order:" the six
  patterns; for sizing, "Size == # statements."; for flattening, "All code
  should be in a component."; for the last, "Don’t apply this pattern until all
  domains have been identified and refactored."
- **After.** (secondary: Lebrero) "Service-based architecture." Related author
  statement: service-based architecture "is as far toward microservices as we
  can get, but we're keeping a single database because it's just too
  complicated to break the thing apart." (Ford, Thoughtworks podcast).
- **Inverse, Transition, Invariant.** EMPTY.
- **Entry form (authorised).** Each pattern has a "Pattern Description",
  "Fitness Functions for Governance" and a worked case (publisher contents).
- **Contributes to.** *Inference.* Admission may decline to admit on secondary
  fields alone. The fitness functions are checks the entries lack, if the
  chapter is read.
- **Evidence.** A (secondary).

### 3.12 `missing-decision`

#### CF-90 Name the change a boundary must absorb before judging it

**Specialises the preconditions of the split and hiding entries**
(`split-by-reason-for-change`'s "stated change scenarios",
`hide-a-changeable-decision`'s change-axis condition). The sources make the
change scenario a precondition of any boundary judgement.

- **Sources.**
  - SEI: be specific about the expected modifications (TR-002 §4, §6; full).
    SAIP: what can change, its likelihood, when and by whom (slides; summary).
  - TF: coupling with respect to a particular change (newsletter; summary).
  - PAR: the partial list of decisions likely to change (full).
  - PCW: likelihood estimates and review (full).
  - DEDM: rank the operations before designing (Assemblage step 3; full).
- **Kinds.** `missing-decision`.
- **Criterion.** SEI: "Modifiability, as a concept, is not sufficiently specific
  to aid designers. They must know what specific modifications are expected in
  order to apply the appropriate tactics that will allow for those
  modifications." DEDM: "The service architecture is designed incrementally, one
  operation at a time. First, you rank the operations by descending
  importance."
- **Observation.** SAIP: determine the likely changes by considering "technical, legal, social, business, and customer forces."
- **Remedy.** SEI: "We must be specific about the expected modifications whose
  cost will be reduced by the use of tactics."
- **Limits.** TF: "The unpredictability of changes renders it impossible to
  statically determine the “best” design for a system."
- **Contributes to.** *Inference.* A typed precondition (well-formedness):
  *the change scenario or ranked operation the boundary is judged against is named*. Much of this belongs to the redesign process, which owns the
  iteration's change scenarios (§5.1).
- **Empty.** How many scenarios suffice.
- **Evidence.** A.

#### CF-91 Every responsibility has exactly one owner

**Specialises the checks of the split entries**, and **one form is new**:
Larman's Pure Fabrication, an invented owner for a responsibility that no
domain concept can hold without harming cohesion or coupling. The nearest
entries are `give-peers-a-higher-level-owner` (an owner for peers' shared
structure) and `one-owner-for-cleanup`; neither states the general case.

- **Sources.**
  - PCW: goal (g); the module guide (full).
  - RDD: "Don't overlap responsibilities" (2006 notes; summary).
  - GRASP: Controller, Creator and Pure Fabrication (sample chapter;
    secondary: Wikipedia, Grzybek).
  - RM: interface mis-fits are eliminated during architecting (4th-ed.
    preface; summary).
- **Kinds.** `missing-decision`; secondary `implicit-composition`.
- **Criterion.** PCW: the submodules must admit "convincing arguments that the
  submodules have no overlapping responsibilities and that they cover all of the
  responsibilities that the module is intended to cover." Pure Fabrication
  (secondary: Grzybek): "Assign a highly cohesive set of responsibilites to an
  artifical or convenience class that does not represent a problem domain
  concept." (the source's spelling).
- **Observation.** PCW: "When we tried to work without the guide numerous
  problems slipped between the cracks and responsibilities ended up either in
  two modules or in none."
- **Remedy.** PCW: write the module guide first. GRASP's Controller: choose a
  facade or use-case controller by cohesion ("Choosing a use-case con-troller
  is suitable when there are many system operations").
- **Limits.** RDD: "It isn't necessary to build in overlapping responsibilities
  unless your system explicitly demands redundancy."
- **Contributes to.** *Inference.* A check for every split entry: the parts
  cover the original's responsibilities and do not overlap. The invented-owner
  form as a new-entry candidate on secondary wording, with near miss
  `place-a-responsibility-with-the-data-it-uses` (a domain owner exists).
- **Empty.** Pure Fabrication's own text is closed; its Contraindications field
  could not be read.
- **Evidence.** A; R for PCW.

### 3.13 Unmapped: criteria whose driver has no vocabulary key

These criteria are driven by a quality attribute, by team structure or by
technology. The vocabulary has no key for them, as `catalogue-moves` found for
its quality-attribute moves (§3.13 there). Each is recorded, not proposed for
admission. The admission step may prefer to list them as a gap in the
vocabulary for the maintainer.

#### CF-U1 Separate parts whose quality requirements differ

- **Sources.** SC: CC-6 Consistency Criticality, CC-7 Availability Criticality,
  CC-8 Content Volatility, CC-11 Storage Similarity, CC-14 Security
  Contextuality, CC-15 Security Criticality (thesis §4.2; full). CMSC: AR-5
  (full). DEDM: Segregate by characteristics (full). SAHP: scalability and
  throughput; fault tolerance (ch. 7; full). BCK: runtime coupling (summary).
- **Criterion.** SC CC-7: "As providing high availability comes at a cost,
  nanoentities classified with different characteristics should not be composed
  in the same service." SAHP: "Do parts of the service need to scale
  differently?"
- **Limits.** SAHP on fault tolerance: "when those services need to talk to one
  another, nothing is really gained from a fault-tolerance perspective." DEDM:
  "Segregating subdomains by their resource requirements is mostly beneficial
  when operating at high scale when there are significant cost savings." SC's
  proposed interaction: "Persisted nanoentities with huge storage requirements
  should not be placed in the same service as nanoentities with high
  consistency requirements".
- **Note.** *Inference.* Parts of this group touch keyed entries:
  `consolidate-deployment-keep-the-logical-boundary`'s isolation record,
  `separate-fault-tolerance-from-application-behaviour` and
  `separate-reads-from-mutation-ownership`. The driver itself has no key.
- **Evidence.** A.

#### CF-U2 Align boundaries with team ownership

- **Sources.** SC: CC-3 Shared Owner (full). CMSC: AR-3 (full). DEDM: Team
  autonomy (full). BCK: socio-technical distance (summary). PAR: independent
  development (full). MAR: SRP's actors (2014 post; full). OTP: teams organised
  by component (§9.2.5; full).
- **Criterion.** SC CC-3: "Service decomposition should try to keep entities
  with the same responsible owner together while not mixing entities with
  different responsible instances in one service." DEDM: "Team autonomy is the
  ability of a team to make decisions and take actions without the need for
  approval from other teams."
- **Observation.** DEDM: "if there are N teams ... each team potentially has to
  coordinate with N-1 teams. The coordination effort is proportional to O(N^2)".
- **Note.** *Inference.* `catalogue-moves` proposed its team moves (CM-U4) out
  of scope. MAR's actors make this criterion a source of the reasons for change
  in CF-02 ("remember that the reasons for change are people", as the Service
  Cutter card quotes Martin).
- **Evidence.** A; DEDM cites *Accelerate* (M, not read).

#### CF-U3 Separate parts whose technology or build pipeline differs

- **Sources.** DEDM: Support multiple technology stacks; Fast deployment
  pipeline (full). SAHP data disintegrators (workbook names; summary).
- **Criterion.** DEDM: "two Java-based subdomains that use different versions
  of the same library must be packaged as different components."
- **Evidence.** A.

#### CF-U4 Decompose only an organisation ready to run the result

- **Sources.** DEDM: Organizational unpreparedness, a candidate force never
  added to the list (2023 post; full).
- **Criterion.** "if an organization is not willing or able to use the
  microservice architecture properly, it might be better off sticking with the
  monolithic architecture."
- **Note.** It judges whether to distribute at all, not where a boundary
  falls. Proposed out of scope.
- **Evidence.** A.

## 4. Forces the sources set against each other

The sources state these oppositions themselves unless a row is marked
*Inference*. Each row names the candidates it bears on, so that admission can
write a two-sided forces paragraph and a contraindication that points to the
other side.

### 4.1 Splitting against keeping together

| Split side | Keep-together side | Stated by | Bears on |
|---|---|---|---|
| Five dark-energy forces | Five dark-matter forces: "The job of architect is to design an architecture that minimizes the repulsive forces within components AND minimizes the attractive forces between components." | DEDM | CF-02, CF-10, CF-72, CF-U1–U3 |
| Six granularity disintegrators | Four integrators: "Two opposing forces for service granularity are granularity disintegrators and granularity integrators." | SAHP | CF-02, CF-10, CF-72, CF-73 |
| Compatibility criteria | Cohesiveness criteria: "Cohesiveness criteria are mainly satisfied by consolidating nanoentities in one service while compatibility criteria request exactly the opposite, namely the separation of nanoentities." | SC | CF-10, CF-U1 |
| Cost of coupling | Cost of decoupling: "The fundamental tradeoff is between the cost of coupling & the cost of decoupling" | TF | CF-03, CF-73 |
| CRP (small packages, for reusers) | CCP (large packages, for maintainers): "The REP and CRP makes life easy for reusers, whereas the CCP makes life easier for maintainers." | MAR | CF-02, CF-41, CF-73 |
| Too many services (questionnaire 6) | Too few services (questionnaire 7) | SC | CF-73 |
| Modularity | Granularity: "Embrace modularity but beware of granularity." | SAHP (Richards, podcast) | CF-73 |

Named pairs within the lists, with the decision the source records:

- Code volatility against database transactions; security against database
  transactions; extensibility against workflow responsiveness. Each is settled
  by the business sponsor in the worked example, and the sponsor chose
  differently in different cases (SAHP ch. 7). **Inference:** the order of the
  forces is a requirement decision, not a design constant; CF-10's authority
  precondition follows.
- Fault tolerance against workflow: splitting gains nothing if the parts must
  call each other (SAHP).
- Team autonomy against simple interactions: "A standalone Coupon Service might
  improve team autonomy but it makes the createOrder() operation, which redeems
  coupons more complex." (DEDM).
- Prefer ACID against the dark-energy forces; 2PC against sagas: "2PC has ACID
  semantics, which are simple and familiar, but it results in tight runtime
  coupling." (DEDM).
- Security Constraint against Semantic Proximity: zones "semantically related
  but must not reside in the same service" (SC).

### 4.2 What belongs together

The sources disagree on the test:

- **Co-change:** MAR (SRP, CCP), SEI, SAIP's checklist, TF, DEDM's design-time
  coupling, SAHP's code volatility, SC's structural and content volatility.
- **Shared purpose:** SAIP's "Increase Semantic Coherence: If the
  responsibilities A and B in a module do not serve the same purpose, they
  should be placed in different modules."; SAHP's service scope; RIEL 2.8.
  TF reports designers who hold this criterion and questions it: "What exactly
  does “functionally related” mean?"
- **Co-access or co-use:** SC's semantic proximity by use case; MAR's CRP; LAK's
  unit of release.
- **Shared knowledge:** PAR's hidden decision; APOSD's "if two pieces of code
  access the same information, bring them together"; CON and BCK.

*Inference:* the SEI report and the SAiP slides word the same tactic by
different criteria, change-based and purpose-based, which the handed-forward
pass noticed. The catalogue's `shared-decision` key and
`split-by-reason-for-change` take the co-change and shared-knowledge side.
Admission should record the other two as near misses, not merge them in.

### 4.3 How far to split

- **Martin against Ousterhout.** "We disagree on how far to decompose: you
  recommend decomposing code into much smaller units than I do." Martin: "if I
  must err, I'd rather err on the side of decomposition." Ousterhout: "when
  decomposed methods are entangled, they are harder to read than if they were
  not decomposed, and this defeats the whole purpose of decomposition." Agreed:
  "we disagree on the relative weighting of those two values." (APOSD debate
  README).
- **Beck against Ousterhout.** "He’s a lumper, I’m a splitter." (TF); Beck's
  2009 text: "the most care should be spent on reducing coupling", against his
  later "Coupling can be hard to reduce. Cohesion is almost always easy to
  increase."
- **Lakos's default.** Colocation needs one of four reasons; the default is one
  class per component (LAK). **RDD's default** runs the other way: "Only if
  objects in different categories behave differently in your software do you
  need to keep different categories as distinct candidates."
- **RIEL** on depth: 5.4 "Theoretically, inheritance hierarchies should be deep"
  against 5.5 "Pragmatically, ... no deeper than an average person can keep in
  their short term memory".

These bear on CF-70 and CF-73, and on the root brief's claim that LLM
development favours small modules (§8.3).

### 4.4 When to decide a boundary

- TF: decide just before the change that needs it; "Thou shalt not delay the
  first feature" to get the design right (executive briefing).
- LAK: "Good physical design must be introduced / from the inception of an
  application."; after release, re-architecture becomes "qualitatively more
  intractable".
- RM: "In architecting a new program, all the serious mistakes are made in the
  first day."
- MAR: the package structure "cannot be designed from the top down"; CCP early,
  REP and CRP later.

*Inference:* the disagreement is partly one of scope. Lakos and Rechtin speak of
physical or system architecture that is costly to reverse; Beck of code-level
structure that he says is "(usually) cheaply reversible". CF-80 carries it.

### 4.5 Within the connascence catalogue

- The strength order of position against algorithm: connascence.io's sort
  metadata and Brown put position below algorithm; Weirich's list, Rutherford
  and Khononov ("connascence of position is considered the strongest form of
  static connascence") the other way (CON, BCK). Page-Jones's own order could
  not be read.
- Connascence against module coupling: they "cannot be merged into a single
  scale" (BCK); Myers's classification "Failed to extend well to Objects and
  Dynamic Languages" (Weirich).
- coupling.dev defines complexity as strength and distance "both high or both
  low", but its formula covers only the first (BCK).

### 4.6 Hiding against exposing

- Parnas's information hiding (CF-01) against Moseley & Marks's "Data Hiding"
  as a cause of complexity (CF-04). *Inference:* the handed-forward pass found
  that neither cites the other. The discriminator is who needs the detail: a
  decision likely to change that no caller needs, against a detail callers must
  know to use the unit.
- Information hiding against findability: "We realized that the use of
  information hiding could backfire." without a module guide (PCW).
- Efficiency against information hiding (PAR; PCW B:3.1; RM "Efficiency is
  inversely proportional to universality."), resolved in the implementation
  (CF-71).

## 5. Source rows not carried as candidates

### 5.1 Selection devices and instruments: dispositions with owners

These rows score, measure, check or select. Each is proposed as an instrument
or loop disposition with the owner named, following the inherited test
("Design move, instrument or loop step, decided first", catalogue-breadth
brief).

| Row | Source | What it does | Proposed owner | Stated limits |
|---|---|---|---|---|
| Criterion scoring, priorities and graph clustering | SC (thesis §6; code); CMSC (the Service Cutter integration, later deactivated) | Scores each pair of nanoentities from −10 to 10 per criterion, weights by priority (0 to 13), clusters the graph | Evaluation design, as a candidate instrument for generating alternative cuts; the redesign process for comparison | "pseudo accuracy"; "By removing edges with a score lower than zero, information about the need for separation is lost."; two sample systems, one judged "bad" |
| Decomposition Questionnaire (7 questions) | SC (thesis §4.3) | Judges a whole cut | The redesign process (judging an iteration) | "In a good decomposition solution, the answer to all those questions should be yes."; automatic grading not implemented |
| Stepwise suggestions instead of whole decompositions | CMSC (Kapferer 2020, future work) | Proposes one extraction at a time from the criteria | The redesign process (iteration step) | Not built |
| Balance rule and quadrants | BCK | Classifies a boundary by strength, distance and volatility | The catalogue guide, as a candidate routing aid (Hypothesis) | "For brevity, this article uses a simple binary model"; numeric form book-only |
| Connascence strength order | CON; Rutherford (secondary) | Orders refactoring priority | The redesign process (next-entanglement choice) | Order disputed (§4.5) |
| Instability, abstractness, distance from the main sequence | MAR; SAHP ch. 4 (names) | Package metrics | Evaluation design | MAR: "They are imperfect, and reliance upon them as the sole indicator of a sturdy architecture would be foolhardy." |
| Collaborator, message and fan-out counts | RIEL 4.1–4.4 | Coupling measures | Evaluation design | Statement only |
| Size by statements; public operations; 1–2 standard deviations | SAHP ch. 7; ch. 5 (secondary) | Size measures | Evaluation design | "Granularity is not defined by the number of classes or lines of code in a service" |
| Scoring a structure change against past behaviour changes | TF ("“Testing” Structure Changes") | Replays history against a candidate structure | Evaluation design | "Post hoc."; "Hill climbing."; "Goodhart’s Law." |
| Cumulative component dependency | LAK (Vol. I §3.7.4 heading) | Dependency metric | Evaluation design | Text not open |
| Chidamber–Kemerer metrics on two designs | RDD ("How Designs Differ") | Comparison of alternatives | Evaluation design | One system, two designs |
| Per-operation pass/fail table against the ten forces | DEDM (Assemblage step 3) | Compares candidate realisations of an operation | The redesign process | "there’s a risk that some decisions will be suboptimal from a global perspective" |
| Trade-off statements settled by the business sponsor | SAHP ch. 7 | Turns a force conflict into a requirement decision | The redesign process, as the route to a requirement change | Case examples only |
| The TRIZ contradiction matrix | TRIZ | Maps an (improving, worsening) parameter pair to the most frequently used principles | The catalogue guide, as a candidate conflict-indexed lookup beside the kind routing (Hypothesis); not an entry | "The matrix shows which principles have been most popular, not which are necessarily the best"; software matrix not open; software users "disappointed" |
| Module guide | PCW | Documents each module by its secrets | The design-views work (a representation) | "information hiding in complex systems is practical but only if the design begins with the writing of a module guide" |
| Red flags as warning bells; "design it twice" | APOSD; RIEL preface | Prompts to look for a design change; generate alternatives | The redesign process (loop) | RIEL: "The reader does not get a prioritized ordering of the heuristics." |
| Trade-off method: find entangled parts, analyse coupling, assess impact | SAHP (preview, ch. 1) | A loop | The redesign process | Stated only |

### 5.2 Screened rows, by reason

**Local code edits with no boundary effect.** CON's conversions inside one unit
(name, type, meaning, position at statement level) where no interface changes;
contranascence's namespace remedy; TF's tidyings (reading order, cohesion order,
chunk statements, explaining variables and constants, guard clause, dead code,
normalise symmetries, reconcile parameter order, move declaration and
initialisation, isolate change); LAK's `#include` criteria; RIEL 5.6, 5.7,
5.16, 5.17, 6.1–6.3, 8.1; APOSD's define special cases out (covered by
`define-errors-out-of-existence`). Proposed reason: a local code edit that
moves no party, state, interface or promise.

**Documentation, naming and readability.** APOSD: comments describe what is not
obvious; write the comments first; names; code should be obvious; consistency;
the red flags vague name, comment repeats code, implementation documentation
contaminates interface, nonobvious code, inconsistencies. RIEL 2.4. Proposed
reason: not a design move. The naming test is kept as a signal in CF-07 (the
open text of *The Hard Parts* supports it; Ousterhout's red flag hard to pick
name is known by name only), and for hard to describe the open text supports only APOSD's
slide form "Documentation has to be long to be complete".

**Process stances.** APOSD: complexity is incremental, strategic against
tactical programming, continual small investments, increments are
abstractions. TF: structure and behaviour changes in separate pull requests;
options against cash flows; cost of delay and the Kingman formula; the 30
percent budget; rules for tidying; design blunders. RM: Simplify!, Scope!,
success defined by the beholder, first-day mistakes, the first design review,
the problem statement, unstated assumptions, extreme requirements, proven
against state of the art, value, performance against price, quality, COTS,
decisions that drive value, a single mind. LAK: firm-wide coherence. Proposed
reason: the campaign's loop or the organisation, not a boundary criterion.

**Premises and definitions.** TF: Constantine's equivalence, power laws,
"beneficially relating elements"; SEI: the definitions of responsibility and
average cost, the factors the model leaves out; BCK: modularity and
complexity; OTP: complexity from code volume, "complexity breeds complexity",
"simplicity is hard"; APOSD: the symptoms and causes of complexity (change
amplification, cognitive load, unknown unknowns, dependencies, obscurity);
PAR: the module as a responsibility assignment; SAHP: coupling, the
architecture quantum. Proposed reason: framing that other candidates cite; kept
as evidence where a candidate uses it.

**Smells and symptoms, handed to `catalogue-smells`.** MAR: rigidity,
fragility, immobility, viscosity; APOSD's red flags as smells (shallow module,
information leakage, temporal decomposition, pass-through method, repetition,
special-general mixture, conjoined methods, classitis); RIEL 3.2 god classes;
DEDM's More the Merrier and distributed monolith. They are carried here as
signals where a candidate needs them, and §8.2 hands the rest forward.

**Solution patterns, handed to `catalogue-solutions`.** MAR's patterns as
remedies (Abstract Server, Adapter, Observer, Bridge, Abstract Factory);
GRASP's Polymorphism and Indirection (duplicates of
`replace-type-dispatch-with-variant-units` and `insert-an-intermediary`);
DEDM's collaboration patterns (saga, command-side replica, API composition,
CQRS), whose per-pattern evaluation is in slides not read.

**Substitutability.** MAR's Liskov Substitution Principle and RIEL 5.1, 5.2,
5.14, 5.18. Proposed reason: a contract on inheritance, carried by
`replace-inheritance-with-delegation` and `state-pre-and-postconditions`; RIEL
5.14 ("Do not model the dynamic semantics of a class through the use of the
inheritance relationship.") is a contraindication for
`replace-type-dispatch-with-variant-units` and is listed in §8.1.

**Physical parameters and non-decomposition principles.** TRIZ's physical
parameters and the principles `catalogue-moves-a.md` §5.3 already attached as
analogical sources. Proposed reason: no software reading.

### 5.3 Accounting by catalogue

The row counts are each pass's own count of what its register holds; the
destinations are this register's.

| Catalogue | Rows the pass recorded | Candidates | Instruments (§5.1) | Screened (§5.2) |
|---|---|---|---|---|
| SC | 16 criteria; questionnaire; scoring | CC-1, CC-9 → CF-10; CC-2 → CF-02; CC-3 → CF-U2; CC-4 → CF-01; CC-5 → CF-72; CC-6, 7, 8, 11, 14, 15 → CF-U1; CC-10, 13 → CF-42; CC-12, 16 → CF-65 (CC-12 also CF-80) | scoring and clustering; questionnaire (question 6 also CF-70) | none |
| CON | 12 site entries; 4 Page-Jones and Weirich entries; 2 rules | strength, degree, locality, guidelines, rules → CF-05; execution, timing → CF-21; value, identity → CF-10 | strength order | the local conversions; contranascence |
| BCK | 15 records, 7 compact rows | integration strength and levels, distance, balance, quadrants → CF-05; lifecycle coupling, volatility → CF-02, CF-03; runtime coupling → CF-66, CF-U1; socio-technical distance → CF-U2; generic-subdomain volatility → CF-03; temporal coupling → CF-21 | balance rule | modularity and complexity; afferent and efferent counts (criticised) |
| DEDM | 10 forces; 1 candidate; 5 method rows | simple components → CF-07; team autonomy → CF-U2; fast pipeline → CF-53, CF-U3; tech stacks → CF-U3; segregate → CF-U1, CF-65; simple and efficient interactions → CF-72; ACID → CF-10; runtime → CF-66; design-time → CF-02; unpreparedness → CF-U4 | per-operation table | More the Merrier, distributed monolith (smells) |
| SAHP | 6 disintegrators; 4 integrators; 6 patterns; 5 related lists | scope → CF-07; volatility → CF-02; scalability, fault tolerance → CF-U1; security → CF-65; extensibility → CF-03; transactions, data relationships → CF-10; workflow → CF-72, CF-66; shared code → CF-09; patterns → CF-81 | size metrics; trade-off statements; trade-off method | data-ownership techniques and reuse patterns (handed forward, §8.2) |
| PAR | 18 records | criterion, procedure, KWIC list, changeability → CF-01; comparison criteria → CF-01, CF-U2; circular shift → CF-40; decompositions 1–5 → CF-08, CF-01, CF-21; flowchart → CF-20; efficiency → CF-71; hierarchy → CF-50; compiler carry-over → CF-01 evidence | none | decomposition 2 (calling sequences: language-specific); module as assignment (premise) |
| PAR79 | 13 records, 4 compact rows | III.A → CF-01; III.B → CF-20; III.C → CF-06; III.D, IV.D → CF-50; IV.A → CF-80; IV.B → CF-01; presence hidden → CF-01; IV.C, levels → CF-50, CF-75; Discussion 3 → CF-03; 4 → CF-02, CF-71; 5 → CF-09; kernel critique → CF-70 (against merging functions said to be almost always used together) | none | Discussion 7 (binding time; covered by CF-01) |
| PCW | 22 records, 2 compact rows | principle, secrets, top-level split → CF-01; likelihood → CF-03, CF-90; goals (a), (g) → CF-73, CF-91; (b), (c) → CF-01; (d) → CF-75, CF-80; (e), (f) → CF-91; three structures → CF-71; restricted → CF-52; hidden → CF-01; function drivers → CF-72; shared services → CF-09; data banker → CF-21; efficiency exception → CF-71 | module guide | primary and secondary secrets, fuzzy boundaries (documentation) |
| OTP | 19 records, 3 compact rows | essential/accidental, Table 1, control, Separate, removability, Figure 1 → CF-30; Avoid → CF-30; performance, ease of expression → CF-71, CF-30; state and modularity → CF-31; power corrupts, restricted language → CF-75; multi-object constraints → CF-11; data abstraction → CF-04; teams → CF-U2 | none | code volume and the §4.4 causes (premises) |
| APOSD | 65 rows | information hiding, leakage → CF-01; general-purpose, special-general, unnecessary specialisation → CF-06; false abstraction → CF-04; pull complexity down, common case, overexposure → CF-40; deep/shallow, classitis, pass-through, conjoined, different layer → CF-70; bring together, keep apart, related near, one task in one place, splitting and joining → CF-02, CF-07, CF-09, CF-70; temporal decomposition → CF-20; decide what matters → CF-01 | red flags; design it twice | documentation, naming, process stances; TOC-only rows |
| GRASP | 9 patterns | Expert → CF-08; Creator, Controller, Pure Fabrication → CF-91; Low Coupling → CF-51; High Cohesion → CF-07; Protected Variations → CF-01, CF-03 | none | Polymorphism, Indirection (solutions) |
| RDD | 6 stereotypes; 6 control styles; about 11 guidelines | stereotypes, blends → CF-07; control styles → CF-22; keep behaviour with information → CF-08; one role not too big → CF-07; one thing in one place, blur distinctions → CF-73 (merge side), CF-09; single domain → CF-50; nonessential responsibilities, structurers → CF-60; overlap → CF-91; trust regions → CF-40 | CK metrics study | none |
| MAR | 11 principles; 4 symptoms; 3 metrics; volatility; pattern pairings | SRP, CCP → CF-02; OCP → CF-01, CF-03; DIP → CF-51, CF-03; ISP, CRP → CF-41; REP, tension → CF-73; ADP → CF-50; SDP, SAP, volatility → CF-51 | I, A, D | symptoms (smells); patterns (solutions); LSP |
| RIEL | 61 heuristics | 2.7, 9.2, 2.1 → CF-42, CF-05; 2.8, 2.10, 3.2, 3.4, 4.6 → CF-07; 2.9, 3.3 → CF-08; 2.11, 3.7, 3.9, 3.10, 5.15 → CF-70; 3.1 → CF-22; 3.5 → CF-30; 3.6 → CF-08 (conflict); 3.8 → screened (system boundary); 2.2, 4.13, 5.2 → CF-50; 2.3, 2.5, 2.6 → CF-40; 4.5, 4.8, 7.1 → CF-60; 4.7, 5.4, 5.5 → CF-73; 4.9–4.12 → CF-11; 4.14 → CF-60; 5.8–5.11 → CF-09; 5.12, 5.13 → duplicate `replace-type-dispatch-with-variant-units`; 5.14, 5.18 → §8.1; 5.19 → screened (reuse); 9.1 → CF-71 | 4.1–4.4 | 2.4; 5.1–5.3, 5.6, 5.7, 5.16, 5.17; 6.1–6.3; 8.1 |
| RM | 27 heuristics | partitioning, minimal communications, cohesion and coupling → CF-72; autonomous components → CF-80; stable intermediate forms → CF-80; leverage at the interfaces, mis-fits → CF-91; development scope → CF-73; hardware against software → CF-71; efficiency against universality → CF-06, CF-03 | none | the other list items (process stances); policy triage, ensuring cooperation (names only) |
| TRIZ | 39 parameters; 40 principles; Trimming; Mann's set | parameter 36, Bhushan's case, Trimming → CF-70 | the matrix | the other parameters and principles (§5.2; `catalogue-moves-a.md` §5.3) |
| TF | 22 records, 17 compact rows | coupling, realised coupling, cohesion → CF-02; coupling/decoupling, insulate-or-defer → CF-03; balance, mind-sized chunks → CF-73; one pile → CF-70 (duplicate of `merge-units-that-change-together`); reversibility, timing → CF-80; "functionally related" → §4.2 | history scoring | premises; tidyings; process stances |
| LAK | 18 records, 28 compact rows | colocation criteria, colocate with reason, balance, three levels, component size → CF-73; no cycles, no long-distance friendship, coherence, depends-on → CF-50; aggregate by similar dependencies, UOR atomic, insulation → CF-53; decree → CF-52; non-primitive functionality → CF-06; deployment not architecture → CF-71; inception, big ball of mud → CF-80 | CCD | `#include` criteria; firm-wide coherence; levelization techniques (moves, already in `catalogue-moves-a.md`) |
| SEI | 14 records, 9 compact rows | coupling strength, cohesion parameter, split criterion, collocate A′B′, SAIP checklist, redistribute → CF-02; abstract common services → CF-09; wrapper condition, deferred binding → CF-03; be specific → CF-90; semantic coherence → §4.2; collocating computations → CF-71; layering cost → CF-73 | none | responsibility and cost definitions; factors left out (premises) |
| CMSC | 7-row map; 9 records; 3 unused criteria | AR-1, AR-6 → CF-10; AR-2 → CF-02; AR-3 → CF-U2; AR-4 → CF-01; AR-5 → CF-U1; AR-7 → CF-70; DC-4 → CF-80; DC-5, DC-6 → CF-30 | the Service Cutter integration; stepwise suggestions | loose coupling between and high cohesion within (premise) |

## 6. Silences: searched, nothing found

- **No source tests a criterion's effect on an outcome.** Every catalogue
  offers criteria for where to cut; none reports a study in which applying
  one produced a better decomposition by a measure fixed in advance. The
  nearest are Service Cutter's two self-judged sample systems, Wirfs-Brock's
  metric comparison of two designs of one system, and Bhushan's single case.
  Mann's accuracy studies test whether the TRIZ matrix predicts the principle
  an inventor used, not whether the result was better.
- **No weighting is stated anywhere.** Riel: "The reader does not get a
  prioritized ordering of the heuristics." Richardson's forces carry no weights
  in any open page; his method for weighing them is in slides not read. The
  Hard Parts hands the weighing to the business sponsor. Service Cutter's
  priorities are user-set, and its authors warn of "pseudo accuracy".
- **Service Cutter has no criterion for separating logic from I/O or business
  code from technical code.** Kapferer's decomposition criteria DC-5 and DC-6
  are marked "Not covered" in the mapping to Service Cutter.
- **No criterion for ordering between owners as its own entanglement** beyond
  Parnas's decomposition 5, connascence of execution and timing, and the data
  banker. `catalogue-moves-a.md` §8.2 reported the same silence for moves.
- **No open statement of the connascence strength order.** The full order
  exists only as connascence.io's sort metadata; Page-Jones's paper and books
  could not be read.
- **No open definition of Lakos's four colocation criteria.** The slides give
  names and diagram labels; the explaining section of Vol. I is not in the
  sample. No text reconciles "Single Solution" with "parts-of-whole".
- **No open list of Mann's software contradiction-matrix parameters.** Searches
  for the 22 parameters and for Mann's 2004 "TRIZ for Software?" found only
  mentions.
- **No errata or open summary of Ousterhout's principles and red flags** from
  the author; three red-flag names (overexposure, hard to pick name,
  special-general mixture) and two chapter 9 indicators (used together,
  overlap conceptually) appear in no open author text.
- **No open text for GRASP's Contraindications and Benefits fields**, nor for
  Rechtin & Maier's Appendix A or chapter 2 on applying heuristics.

## 7. Access gaps: known, not read

- **Books:** Page-Jones 1995 and 1999; Khononov 2024 (chapter 10's numeric
  balance, chapter 7's degrees of coupling, chapter 13's cases); *The Hard
  Parts* chapters other than 7 (chapter 5's patterns, chapter 6's data
  disintegrators and integrators, chapters 8, 9 and 11); Ousterhout's book
  beyond the extract; Larman's pattern chapters; Wirfs-Brock & McKean (the free
  PDF needs an e-mail address, which the pass rules forbid sending); Riel's
  chapter text; *The Art of Systems Architecting* chapter 2 and Appendix A;
  Lakos Vol. I chapter 3; *Tidy First?* (O'Reilly, 403) and its paid chapters;
  Mann's *Systematic (Software) Innovation* and *Matrix 2003*.
- **Walled or unreachable:** the ACM copy of Page-Jones 1992 (403); the IEEE
  TSE 1979 edition of Parnas's extension-and-contraction paper (host
  unreachable); the TSE 1985 edition of Parnas, Clements & Weiss (not located
  openly); O'Reilly's pages for *The Hard Parts* (403); developertoarchitect.com
  (unreachable); Maier's 1996 INCOSE paper on Wiley (403); the paper on TRIZ for software
  architecture on ScienceDirect (403); the old triz-journal.com host (522); a
  Karasik software-matrix page (timed out).
- **Not fetched by choice:** Richardson's slide decks and videos, and his paid
  content; Weirich's talk videos; Ousterhout's Talks at Google transcript (the
  third-party host returned 403); Martin's separate OCP, LSP, DIP and ISP
  articles (their content is in the 2000 paper); the Service Cutter
  performance-analysis branch.
- **Leads outside §11.2:** Nygard's five reasons for change; Myers's module
  coupling; Cockburn's "Prioritizing Forces in Software Design" (1996); Stevens,
  Myers & Constantine 1974; Ozkaya, Kazman & Klein on the cost factors the SEI
  model omits; Tune & Millett, Tigges and Plöd on bounded-context heuristics;
  third-party evaluations that use Service Cutter as a baseline (for example
  Mono2Micro); Mann's "Complexity Increases And Then..." (2003).
- **Unauthorised copies seen and not opened:** full PDFs of *The Hard Parts*,
  *The Art of Systems Architecting* (2nd and 3rd editions), Ousterhout's book,
  a third-party copy of Riel's full list, a third-party copy of Page-Jones 1992,
  and a copy of Maier's systems-of-systems paper. The pass registers list the
  URLs.

## 8. Handed forward

### 8.1 For the admission step (`catalogue-forces-k34`)

- **Plan by new patterns.** By the inherited proportion rule, a `review-impl`
  step is cut only for a pattern no admitted entry carries. Here that means the
  new-entry candidates (CF-41, CF-06's interface form, CF-91's invented owner,
  CF-81). The rest add sources, signals, contraindications and near misses to
  entries that already carry the pattern; the largest of these are CF-20's
  near miss on `split-into-phases` and CF-50's on
  `move-responsibility-to-break-a-cycle`. A contribution that changes a
  route's predicate or answer advances the entry's revision and repeats its
  admission (inherited rule).
- **The new-entry candidates are few and thin.** CF-41 (client-specific
  interfaces) has primary text for every field but the inverse. CF-06's
  interface form and CF-91's invented owner rest partly on secondary wording.
  CF-81 rests wholly on secondary notes. Test each overlap against the other
  entry's whole predicate as written (the k218 lesson): the records name the
  discriminating fact, but admission reads the predicate.
- **Record each contraindication with its alternative.** Most sources here
  state a limit without an alternative. The records name one where a source
  does (CF-03, CF-04, CF-20, CF-50, CF-51); elsewhere the alternative is this
  register's inference.
- **Additional contraindications without a candidate of their own:** RIEL 5.14
  for `replace-type-dispatch-with-variant-units` (variation that is state, not
  type, should not become subclasses); TF's realised-coupling limit for merging
  on static dependency alone (CF-02); SAHP's leftover-cohesion check for every
  split entry (CF-07).
- **Wording.** Only connascence.io (BY-SA 3.0, share-alike), Service Cutter's
  repository data (Apache 2.0) and ESOCC paper (CC BY 4.0), Lakos's CppCon
  2016 slides, the SAiP slides (CC BY, version not stated) and the Context
  Mapper documentation (MIT) permit adaptation.
  Khononov's repository is BY-NC-SA with an `ai.txt` that disallows training;
  treat it as summarise-only. Everything else is summarise-only.
- **Check the secondary fields.** Page-Jones's guidelines (Rivero), GRASP's
  Problem and Solution wording (Wikipedia, Grzybek), *The Hard Parts* chapter 5
  (Lebrero, Milanović) and Rechtin & Maier's leverage-at-interfaces (Fixson's
  review) are secondary.
- **Quality-attribute and team criteria are unmapped.** CF-U1 to CF-U4 have
  no key. Together with `catalogue-moves`'s unmapped rows they are the largest
  gap the vocabulary shows; the maintainer may want the gap recorded, not the
  criteria admitted.
- **Kinds are a proposal.** Several candidates fit the vocabulary awkwardly
  (CF-41 under `dependency-tangle`, CF-20 under `step-coordination`). Reader
  consistency is untested (`guide.md`), and these assignments are one reader's.

### 8.2 For the sibling mining leaves

- **`catalogue-smells`:** Martin's four symptoms of rotting design; Ousterhout's
  red flags (the author's own slide list, with the three names that appear in
  no open author text); Riel's god class, proliferation of classes and agent
  classes; Richardson's More the Merrier and distributed monolith; Richardson's
  Assemblage step 4 smells ("Teams that lack of autonomy because too many teams
  work together on the same service"; "Services that repeatedly change in
  lockstep due to design time coupling").
- **`catalogue-coordination`:** Richardson's collaboration patterns and how
  each resolves the forces (saga, 2PC, command-side replica, API composition,
  CQRS; the per-pattern evaluation is in slides not read); Wirfs-Brock's control
  styles; *The Hard Parts* chapter 11 on orchestration as the alternative to
  merging a workflow; the data banker (CF-21); *The Hard Parts* chapter 9 data
  ownership techniques (table split, data domain, delegate, service
  consolidation).
- **`catalogue-evolution`:** *The Hard Parts* chapter 8 reuse patterns (code
  replication, shared library with versioning, shared service, sidecars) as the
  alternatives to the shared-code integrator; Martin's REP (the release unit as
  the reuse unit); Parnas, Clements & Weiss goal (d), testing any combination of
  old and new versions; tactical forking (secondary) as a replacement delivery.
- **`catalogue-solutions`:** Martin's patterns paired with the violations they
  remedy (Abstract Server, Adapter, Observer, Bridge, Abstract Factory);
  Larman's Polymorphism, Pure Fabrication and Indirection.

### 8.3 Agent lens

- **Hypothesis: criteria premised on human memory transfer to a context
  budget, not away.** RIEL 4.7 ("A favorite value for this number is six."),
  Beck's mind-sized chunks, Lakos's single sheet of paper and Ousterhout's
  cognitive load all rest on what one human can hold. **Inference:** an agent
  can re-read cheaply but works within a finite context, so the criteria keep
  their direction and lose their numbers. Conjoined methods (CF-70) keep their
  cost for an agent: both must be loaded to understand either.
- **The root brief's central claim meets a named disagreement.** The human's
  statement that LLM development favours small modules sides with Martin and
  Beck in §4.3. Ousterhout's objection, that entangled small units must be read
  together, is an argument about reading, and it applies to an agent that must
  load both. **Hypothesis:** the trials can test whether agents do better with
  small entangled units or larger unentangled ones at matched change footprint;
  the synthesis's finding that change footprint, not unit size, tracks success
  already points that way.
- **Hypothesis: agents can populate criteria that humans found too costly to
  enter.** Service Cutter's authors report that "Significant effort is required
  to enter SSAs"; the per-operation tables of Richardson and the function-to-
  table map of *The Hard Parts* are mechanical to extract. An agent can build
  them from code and history. **Inference:** that lowers the cost of the
  observation, not the "pseudo accuracy" risk of aggregating it.
- **Evidence, human-era, on history as an observation.** Khononov warns that
  commit frequency misleads, and Beck that only realised coupling costs. An
  agent computing co-change from version control inherits both limits.
- **Hypothesis: team-based criteria change most.** Conway's law, team autonomy
  and shared ownership (CF-U2) presuppose human teams whose coordination cost
  grows with their number. Where agents do the work, the premise changes; the
  trials can observe whether the ownership criterion still predicts the cost of
  a change.

## 9. References

Each reference gives the source as the pass read it, keyed as in §1. In
brackets: access in this pass. Saved texts are the passes' working copies in
the session scratchpad, not part of the repository.

- **SC** Gysel, M. & Kölbener, L. *Service Cutter: A Structured Way to Service
  Decomposition*. Bachelor thesis, HSR Rapperswil, December 2015 (v1.0.1).
  https://eprints.ost.ch/id/eprint/476/ [open]. ServiceCutter repository,
  https://github.com/ServiceCutter/ServiceCutter (criteria in
  `Engine/src/main/resources/data.sql`; wiki "Coupling-Criteria") [open].
  Gysel, M., Kölbener, L., Giersche, W. & Zimmermann, O. "Service Cutter: A
  Systematic Approach to Service Decomposition". ESOCC 2016, LNCS 9846.
  https://doi.org/10.1007/978-3-319-44482-6_12; https://inria.hal.science/hal-01638590
  [open].
- **CON** connascence.io, https://connascence.io/, source
  https://github.com/connascence/websource [open]. Page-Jones, M. "Comparing
  techniques by means of encapsulation and connascence". CACM 35(9), 1992
  [not read]; *What Every Programmer Should Know About Object-Oriented Design*
  (1995) and *Fundamentals of Object-Oriented Design in UML* (1999) [book;
  contents only]. Weirich, J. "The Grand Unified Theory of Software
  Development" (2009) and "Connascence Examined" (2012), slides in the author's
  GitHub repositories `presentation_connascence` and
  `presentation-connascence-examined` [open]. Rivero, M. "About connascence",
  http://garajeando.blogspot.com/2017/01/about-connascence.html [secondary].
  Rutherford, K. posts on connascence, silkandspinach.net, via
  web.archive.org [secondary].
- **BCK** Khononov, V. *Balancing Coupling in Software Design*. Addison-Wesley,
  2024 [book; contents only]. https://coupling.dev/ [open]; repository
  https://github.com/vladikk/modularity [open]; InfoQ,
  https://www.infoq.com/presentations/video-podcast-vlad-khononov/ [open];
  Tech Lead Journal #188, https://techleadjournal.dev/episodes/188/ [open].
- **DEDM** Richardson, C. "Designing an architecture using dark matter and dark
  energy", https://microservices.io/post/microservices/2021/11/30/dark-matter-dark-energy.html;
  "About dark energy and dark matter",
  https://microservices.io/post/architecture/2023/03/26/dark-energy-dark-matter-force-descriptions.html;
  the force pages listed at https://microservices.io/articles/index.html;
  Assemblage, https://microservices.io/post/architecture/2023/02/09/assemblage-architecture-definition-process.html
  and https://microservices.io/post/architecture/2023/10/17/assemblage-step-3-defining-a-service-architecture.html;
  "Organizational Unpreparedness",
  https://microservices.io/post/refactoring/2023/07/25/dark-matter-force-organizational-unpreparedness.html;
  QCon SF 2022 transcript,
  https://www.infoq.com/presentations/dark-energy-matter-microservices/ [all
  open].
- **SAHP** Ford, N., Richards, M., Sadalage, P. & Dehghani, Z. *Software
  Architecture: The Hard Parts*. O'Reilly, 2021. Chapter 7, free chapter,
  https://www.thoughtworks.com/content/dam/thoughtworks/documents/books/bk_software_architecture_hard_parts_ch7_en.pdf
  [open]; publisher preview to chapter 2 via pageplace [open]; the authors'
  workshop materials, https://github.com/nealford/architecturethehardparts.github.com
  [open]; Thoughtworks podcast "Software service granularity: Getting it right",
  2024,
  https://www.thoughtworks.com/en-es/insights/podcasts/technology-podcasts/software-service-granularity-getting-it-right
  [open]. Lebrero, D., https://danlebrero.com/2022/03/30/software-architecture-the-hard-parts-book-summary/
  [secondary]; Milanović, M.,
  https://newsletter.techworld-with-milan.com/p/what-i-learned-from-the-software
  [secondary].
- **PAR** Parnas, D. L. "On the Criteria To Be Used in Decomposing Systems into
  Modules". CACM 15(12), 1972, 1053–1058.
  https://www.win.tue.nl/~wstomv/edu/2ip30/references/criteria_for_modularization.pdf
  [open].
- **PAR79** Parnas, D. L. "Designing Software for Ease of Extension and
  Contraction". ICSE 3, 1978; IEEE TSE SE-5(2), 1979.
  https://www.cs.tufts.edu/~nr/cs257/archive/david-parnas/extension.pdf [open,
  ICSE edition].
- **PCW** Parnas, D. L., Clements, P. C. & Weiss, D. M. "The Modular Structure of
  Complex Systems". ICSE 7, 1984; IEEE TSE SE-11(3), 1985.
  https://cse.msu.edu/~cse870/Input/SS2002/MiniProject/Sources/parnas84-mod-structure.pdf
  [open, ICSE edition].
- **OTP** Moseley, B. & Marks, P. "Out of the Tar Pit". 2006.
  https://curtclifton.net/papers/MoseleyMarks06a.pdf [open].
- **APOSD** Ousterhout, J. *A Philosophy of Software Design*. Yaknyam Press,
  2018; 2nd ed. 2021 [book]. Second-edition extract,
  https://web.stanford.edu/~ouster/cgi-bin/aposd2ndEdExtract.pdf [open]; CS 190
  course pages, e.g.
  https://web.stanford.edu/~ouster/cgi-bin/cs190-winter18/lecture.php?topic=modularDesign
  [open]; Ousterhout, J. & Martin, R. C. "A Philosophy of Software Design vs
  Clean Code", https://github.com/johnousterhout/aposd-vs-clean-code [open]; SE
  Radio 520,
  https://se-radio.net/2022/07/episode-520-john-ousterhout-on-a-philosophy-of-software-design/
  [open, machine transcript].
- **GRASP** Larman, C. *Applying UML and Patterns*. Prentice Hall, 1997; 2nd ed.
  2002; 3rd ed. 2004 [book; sample chapter 17 of the 2nd edition,
  https://www.informit.com/content/images/0130925691/samplechapter/0130925691.pdf,
  open]. Larman, C. "Protected Variation: The Importance of Being Closed". IEEE
  Software 18(3), 2001. https://martinfowler.com/ieeeSoftware/protectedVariation.pdf
  [open]. "GRASP (object-oriented design)", Wikipedia [secondary]; Grzybek, K.
  https://www.kamilgrzybek.com/blog/posts/grasp-explained [secondary].
- **RDD** Wirfs-Brock, R. & McKean, A. *Object Design: Roles, Responsibilities,
  and Collaborations*. Addison-Wesley, 2003 [book]. Wirfs-Brock, R.
  "Characterizing Your Objects" (1992), "Characterizing Your Application's
  Control Style" (1994), "How Designs Differ", "A Brief Tour of
  Responsibility-Driven Design" (2006), https://www.wirfs-brock.com/PDFs/ [open].
- **MAR** Martin, R. C. "Design Principles and Design Patterns" (2000);
  "Granularity" (1996); "Stability" (1997); "The Single Responsibility
  Principle" (PPP ch. 9, 2002), objectmentor.com via web.archive.org [open].
  "The Single Responsibility Principle",
  https://blog.cleancoder.com/uncle-bob/2014/05/08/SingleReponsibilityPrinciple.html
  [open].
- **RIEL** Riel, A. J. *Object-Oriented Design Heuristics*. Addison-Wesley, 1996.
  https://www.informit.com/store/object-oriented-design-heuristics-9780201633856
  [contents and preface]; the author's 1996 posting of the heuristics list,
  https://www2.ccs.neu.edu/research/demeter/related-work/riel/heuristics2.txt
  [open, author-released].
- **RM** Maier, M. W. & Rechtin, E. *The Art of Systems Architecting*. CRC
  Press, 1996–2025 [publisher preview of the 4th ed.]. Rechtin, E. "Remarks On
  Reducing Space Science Mission Costs", in *Reducing the Costs of Space
  Science Research Missions*, National Academies Press, 1997,
  https://www.nationalacademies.org/read/5829/chapter/9 [open].
- **TRIZ** The TRIZ Journal articles, cited by author and URL (titles as the
  saved pages give them were not all legible): Domb, E. (1998) on the 39
  features, https://the-trizjournal.com/39-features-altshullers-contradiction-matrix/;
  Domb, E. on resolving contradictions with the 40 principles,
  https://the-trizjournal.com/innovation-tools-tactics/breakthroughdisruptive-innovation-tools/resolving-contradictions-40-inventive-principles/;
  Mann, D. (2002) on the matrix's accuracy for mechanical inventions,
  https://the-trizjournal.com/assessing-accuracy-contradiction-matrix-recent-mechanical-inventions/;
  Mann, D. (2004) comparing the classical and new matrices, part 2,
  https://the-trizjournal.com/comparing-classical-new-contradiction-matrix-part-2-zooming/;
  Mann, D. & DeWulf, S. (2003) on updating the matrix, reposted "by the courtesy
  of the Authors" at
  https://www.osaka-gu.ac.jp/php/nakagawa/TRIZ/eTRIZ/epapers/e2003Papers/eMannDeWulf0303/eMannMatrix030316.html;
  Nakagawa, T. (2005), the first of his notes on software engineering and TRIZ,
  https://the-trizjournal.com/software-engineering-triz-1-structured-programming-reviewed-triz/;
  Rawlinson (2001), https://the-trizjournal.com/triz-software/; Rea (2005),
  https://the-trizjournal.com/triz-software-using-inventive-principles/;
  Bhushan (2008), a case study of TRIZ in software design,
  https://the-trizjournal.com/case-study-use-of-triz-in-software-design/;
  Rajic (2020) on the matrix's effectiveness [all open].
- **TF** Beck, K. *Tidy First?* O'Reilly, 2023 [book, not read]; newsletter
  "Software Design: Tidy First?", https://newsletter.kentbeck.com/ (posts
  "coupling-and-cohesion", "theory-outline", "tldr-cohesion",
  "downside-of-design-as-increasing", "testing-structure-changes",
  "structure-and-behavior", "taming-complexity-with-reversibility",
  "30-tidying", "one-pile", "chunk-size"; paid posts "coupling", "cohesion",
  "constantines-equivalence" to the preview) [summaries].
- **LAK** Lakos, J. "Large-Scale C++: Advanced Levelization Techniques",
  CppCon 2016, https://raw.githubusercontent.com/CppCon/CppCon2016/master/Presentations/Advanced%20Levelization%20Techniques/Advanced%20Levelization%20Techniques%20-%20John%20Lakos%20-%20CppCon%202016.pdf
  [open]; "C++ Modules and Large-Scale Development", ACCU 2019,
  https://accu.org/conf-docs/PDFs_Autumn_2019/John_Lakos_-_C++_Modules_and_Large-Scale_Development.pdf
  [open]; *Large-Scale C++ Volume I*. Addison-Wesley, 2020, sample pages,
  https://www.informit.com/content/images/9780201717068/samplepages/9780201717068_Sample.pdf
  [summary].
- **SEI** Bachmann, F., Bass, L. & Nord, R. *Modifiability Tactics*.
  CMU/SEI-2007-TR-002, 2007.
  https://resources.sei.cmu.edu/asset_files/TechnicalReport/2007_005_001_14858.pdf
  [open]. **SAIP** Bass, L., Clements, P. & Kazman, R. *Software Architecture in
  Practice*, 3rd ed., chapter 7 slides [summary]. **DSA2** Cervantes, H. &
  Kazman, R. *Designing Software Architectures*, 2nd ed., §3.5,
  https://www.informit.com/articles/article.aspx?p=3197432&seqNum=5 [summary].
- **CMSC** Context Mapper, "Architectural Refactorings",
  https://contextmapper.org/docs/architectural-refactorings/ [open]. Kapferer, S.
  "Service Decomposition as a Series of Architectural Refactorings", term
  project, HSR 2019, https://eprints.ost.ch/id/eprint/784/ [open]; "A Modeling
  Framework for Strategic Domain-driven Design and Service Decomposition",
  master thesis, HSR 2020, https://eprints.ost.ch/id/eprint/821/ [open].
