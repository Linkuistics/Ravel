# Catalogue moves: a mining register of candidate entries from the catalogues of moves

## Scope and use

This register mines the catalogues of design moves listed in
`strategy-catalogues-a.md` §11.1 into candidate entries for the decomposition
catalogue. It is the `research-a` leaf `catalogue-moves-k21` of the
`catalogue-breadth` node. Its one consumer is the admission step of this cluster,
`catalogue-moves-k32`, which decides what enters the catalogue and merges
duplicates into the entries the catalogue already holds.

**It holds candidates, not entries.** Nothing here is admitted, and no candidate
is recommended by being listed. A catalogue's presence is not evidence for its
entries: almost every catalogue mined here rests on its authors' assertion
(`strategy-catalogues-a.md` §11).

**How it is organised.** Candidates are grouped by the entanglement kind they
address, in the catalogue's twelve-key vocabulary (`guide.md` in
`plugins/linkuistics/skills/decomposition-design/references/catalogue/`). A move
that several catalogues name is **one candidate** with a row per source, because
the admission step merges by move, not by catalogue name. Each candidate says
whether it duplicates, specialises or conflicts with an entry the catalogue
already holds, or is new.

**Where to read.**

- **An overview:** Findings at a glance, then the table at the head of §3.
- **Admitting candidates:** §3 (the candidates by kind), then §4 (inverse pairs
  and duals) for each candidate's counterpart.
- **Recording rejections:** §5 lists every source row screened as not a design
  move, with the proposed reason, so each catalogue is accounted for.
- **Wording and licences:** §1, per source; each candidate's source table
  repeats the wording status.
- **What was not read:** §2 (the coverage map), §6 (silences) and §7 (access
  gaps).
- **Handed forward:** §8, for the admission step and the sibling mining leaves.

**Evidence letters.** These are the letters of the earlier surveys in this
grove, so the admission step can use them without remapping:

| Letter | Meaning |
|---|---|
| **T** | Theorem or formal model |
| **X** | Controlled experiment, including a benchmark ablation |
| **M** | Empirical or observational study |
| **R** | First-hand engineering report, post-mortem or official inquiry |
| **A** | Advocacy, textbook assertion, or argument without reported evidence |

A letter describes the *kind* of the source's own evidence for a move, not its
quality and not the catalogue's reputation.

**Labels.**

- **Inference** marks this register's synthesis: every entanglement-kind
  assignment, every duplicate or specialisation note, and every inverse pair a
  source does not state. None is a source's claim.
- **Secondary** marks a field taken from someone other than the catalogue's
  authors. Such a field must be checked against the primary before admission.
- **Agent lens** paragraphs follow the root brief's standing lens. **Evidence**
  there marks documented findings about agents, **Hypothesis** an adaptation
  that needs the trials. Human-era evidence remains evidence.

**Field names.** Each candidate reports the fields the sources support, in the
five parts of a transformation form (`strategy-catalogues-a.md` §1.3) plus the
catalogue schema's selection fields:

- **Before:** the smell, problem or precondition that calls for the move.
- **Mechanics:** the steps.
- **After:** the resulting structure and what it guarantees.
- **Inverse:** the inverse, dual or competing move the source names.
- **Transition:** the state in which old and new coexist.
- **Trade-offs:** costs, pitfalls and when not to use it; these feed the
  schema's forces, contraindications and near miss.
- **Invariant:** what the move preserves, where the source says.
- **Empty:** the schema fields no source supplies. They are data: the admission
  step writes them as new synthesis or leaves the entry incomplete.

**Locators.** Each field cites the source and its locator: a URL, a section, a
page, or for LaTeX sources a line number. Quotations are verbatim from the saved
text of the source. A paraphrase is never in quotation marks.

**Duplicate notes.** Each candidate carries one of these notes against the
catalogue's current entries. All are this register's inference:

- **Duplicates `entry`:** the same move. Merge it into the entry as an alias,
  a source row and evidence; do not create a second entry.
- **Specialises `entry`:** a narrower case of the entry, by scale, trigger or
  mechanism. Admission decides whether it becomes a variant paragraph or its own
  entry.
- **Conflicts with `entry`:** the opposite recommendation, or an inverse the
  entry does not yet record.
- **New:** no current entry holds the move.

## Findings at a glance

- **Most of what the move catalogues hold is already in the catalogue.** About
  half the candidates duplicate or specialise an admitted entry (§3, "All
  candidates"). The mining adds primary text, established names, inverses and
  transition states to those entries more often than it adds new moves.
- **The new moves cluster in three places.** Operation- and interface-level
  moves from the Interface Refactoring Catalog (CM-09, CM-11, CM-40, CM-43,
  CM-90); moves that change a dependency's shape rather than its direction
  (CM-03, CM-52, CM-55, CM-58, CM-59, and Feathers's test seams, CM-57); and
  Jackson's moves on how concepts compose (CM-60, CM-61).
- **The sources disagree on what a move preserves,** and say so: observable
  behaviour, intended semantics, feature set and semantics, model validity, or
  behavioural and informational semantics (§8.1). A merged entry must state the
  invariant per scale.
- **Two duals need a shared condition.** Unify or factor out (CM-04) against
  duplicate to cut a dependency (CM-55), and derive (CM-22) against store a
  calculated copy; each source states the deciding condition only on its own
  side (§4).
- **Evidence is assertion almost throughout.** Nearly every catalogue grades A
  for its entries. The exceptions are Baldwin & Clark's historical study (M) and
  valuation (T), Opdyke's and Morgan's formal conditions (T), and the Z
  catalogue's project report (R). None tests an individual move's effect (§6).
- **Two licences constrain wording.** The Interface Refactoring Catalog is CC
  BY-ND (summarise only), and OORP is CC BY-SA (adaptation carries share-alike)
  (§1).
- **Closed text leaves fields thin.** The mechanics of Fowler, Feathers,
  Kerievsky and Ambler & Sadalage are book-only; this register cites the books
  and leaves those fields empty rather than filling them from memory or from
  unauthorised copies (§7).

## 1. The catalogues mined, their access and their licences

Keys in brackets are used throughout. §9 gives the full reference for each.
**Wording** says what the admission step may do with a source's text: *summarise*
means summary with citation and short attributed quotation only;
*adaptable* means the stated licence permits adapted wording under its terms.
**Letter** grades the catalogue's own evidence for its entries.

| Key | Catalogue | Priority | Access in this pass | Licence or terms, as stated | Wording | Entries seen | Letter |
|---|---|---|---|---|---|---|---|
| JAC | Jackson, concept design moves (NFM 2022; *The Essence of Software*, 2021) | high | open: author's preprint, blog posts, three talk decks; the book not read | no licence found; the blog carries "© 2026 Daniel Jackson" | summarise | 6 moves in 3 dual pairs; "lifting" from a 2024 draft; 3 moves named but not written up | A: worked examples and the author's observation of designers |
| BC | Baldwin & Clark, modular operators (*Design Rules* vol. 1, 2000; HBS WP 01-075, 2001) | high | summaries: 01-075 gives one-line definitions; the book was blocked; per-operator detail comes from Sullivan et al. 2001 and Gamba & Fusari 2009 (**secondary**) | 01-075: "It may not be reproduced without permission of the copyright holder." | summarise | 6 operators and 3 named candidates | M for the operators' occurrence ("documented as occurring in modular computer designs", the authors' own study); T for their real-options valuation |
| SEI | Bachmann, Bass & Nord, *Modifiability Tactics*, CMU/SEI-2007-TR-002 | high | open, full text | © Carnegie Mellon; derivative works for internal use only, "Requests for permission to reproduce this document ... for external and commercial use should be addressed to the SEI Licensing Agent" | summarise | 8 coupling and cohesion tactics; 13 deferred-binding tactics named only; 8 patterns and 16 variants re-expressed as tactics | A: an argument from a cost model; "We do not claim that the tactics in this report are complete" |
| SAIP | Bass, Clements & Kazman, *Software Architecture in Practice* tactic lists (3rd ed. slides; Cervantes & Kazman 2024 excerpt) | high (supplement to SEI) | summaries: the authors' chapter slides and a publisher excerpt; the chapters not read | slides "distributed under Creative Commons Attribution License" (version not stated, third-party host); excerpt: publisher site | summarise | 8 tactics and a defer-binding category | A |
| ZIM | Zimmermann, architectural refactorings (IEEE Software 2015; SummerSOC 2015) | high | open author copies; the 2017 journal version paywalled | no licence; "© Olaf Zimmermann, 2014" | summarise | 3 templated ARs of "ten ARs ... captured so far"; about 80 named only | A: "action research" with practising architects, the authors' own |
| ART | Bisig, Architectural Refactoring Tool knowledge base (HSR 2016) | high (supplement to ZIM) | open: master's thesis and the tool's seed data | tool repository Apache License 2.0; no statement for the thesis | adaptable (seed data, with attribution and notice) | 20 templated ARs and 1 stub | A: each AR rated by experience basis, "theoretisch" or "praktisch" |
| IRC | Stocker & Zimmermann, Interface Refactoring Catalog v1.0 | high | open, all 25 entries in full | "Attribution-NoDerivatives 4.0 International (CC BY-ND 4.0)" | **summarise only**: the licence forbids adapted versions | 25 and 9 backlog names | A: the authors' sample applications; EuroPLoP writers' workshops 2023–25 |
| CM | Kapferer & Zimmermann, Context Mapper architectural refactorings | high | open: every AR page, two theses, a paper and the code | docs repository MIT; tool Apache License 2.0 | adaptable (MIT docs, with notice) | 11 ARs and 7 proposed | A: action research, one healthcare case study, "more than 20 exercise participants" (the authors' own) |
| DDR | Schwentner, Domain-Driven Refactorings (work in progress; book 2023–25) | high | open web catalogue; the book's catalogue appendices not read | no licence; "© 2026 Henning Schwentner" | summarise | 28 listed: 23 with a page, 5 names only | A: collected at a 2021 conference open space; every example section empty |
| OORP | Demeyer, Ducasse & Nierstrasz, *Object-Oriented Reengineering Patterns* | high | open, full text (LaTeX sources) | "Creative Commons Attribution-ShareAlike 3.0 Unported license" | adaptable, with attribution **and share-alike**: adapted wording would carry BY-SA | 49 patterns and 22 outside thumbnails | A: grounded in the FAMOOS industrial projects, asserted rather than reported |
| FOW | Fowler, *Refactoring* 2nd ed. 2018 (and 1st ed. 1999), refactoring.com | high | summaries: 66 cards (name, aliases, inverse, sketch; no prose), the free chapter 1, the chapter 3 excerpt, articles; the web edition needs a login | "© Martin Fowler"; publisher: "All rights reserved, including those for text and data mining and training of artificial intelligence" | summarise | 66 cards; 68 first-edition refactorings and 4 "big refactorings" accounted for | A: worked examples; mechanics "should work pretty well, most of the time" |
| DBR | Ambler & Sadalage, *Refactoring Databases* (2006), databaserefactoring.com | high | summaries: per-entry intent and diagram; one full entry (Rename Column); a chapter 3 excerpt; chapter 1 | "© Pramod Sadalage. All rights reserved."; diagrams © 2005 Ambler & Sadalage | summarise | 69 on the site; the book says 70 | A, with first-hand practice claims ("hundreds of projects") |
| FEA | Feathers, *Working Effectively with Legacy Code* (2004) | high | book: chapters 1 and 4, the detailed contents and index, the 2002 paper and 2009 slides are open; the technique chapters are not | all rights reserved | summarise | 24 dependency-breaking techniques; 3 seam types; sprout and wrap; about 30 problem-chapter moves | A: practice with clients, examples "fabricated" under non-disclosure |
| LAK | Lakos, levelization and insulation (1996; *Large-Scale C++* vol. I, 2019) | high | summaries: the author's CppCon 2016 and ACCU 2019 slides; contents pages and a sample of vol. I | slides: "Permission is granted to copy, distribute, and display this material, and to make derivative works and commercial use of it."; books reserved | slides adaptable, with attribution; books summarise | 9 levelization and 3 total-insulation techniques; partial insulation by example | A |
| HARE | Refactorings for Haskell, Kent | medium | open, all 21 entries | no licence found | summarise | 21 bidirectional entries and about 47 backlog names | A; the project's formalisation papers were not read |
| OPD | Opdyke, *Refactoring Object-Oriented Frameworks* (thesis, 1992) | medium | open copy of the full thesis | no licence found | summarise | 26 low-level and 3 high-level refactorings | T for the preconditions and preservation argument; "The practical utility of this approach is not known." |
| RTP | Kerievsky, *Refactoring to Patterns* (2004) | medium | summaries: online problem and solution per entry; the 2002 draft's mechanics for 17 entries | all rights reserved | summarise | 27 | A |
| TF | Beck, *Tidy First?* (2023) and newsletter | medium | summaries: free posts; the tidying drafts are paid; the book page was bot-walled | "© 2026 Kent Beck" | summarise | 15 book tidyings, 2 later ones, and a bidirectional refactoring list | A |
| TRIZ | Altshuller's 40 inventive principles, with software analogies (Rea 2001; Fulbright 2004; van den Tillaart 2006) | medium | open: Rea's two articles through mirrors of the TRIZ Journal archive, the later articles on the journal's site, and Nakagawa's and Mann's software papers | Rea Part 1 mirror: "Copyright 1997-2001 The TRIZ Institute ... All Rights Reserved."; no statement found on the others | summarise | 40 principles, each with a software analogy in at least one source | A: analogy; Altshuller's principles rest on a patent review |
| MOR | Morgan, *Programming from Specifications*, 2nd ed., Appendix C | medium | open: Appendix C and chapters 1, 3–6, 11, 16 and 17 | "Permission is granted to copy this material for private study; for other uses please contact the author." | summarise | 74 laws, 15 definitions, 8 abbreviations | T: correctness-preserving refinement laws with proofs |
| ZPAT | Stepney, Polack & Toyn, *A Z Patterns Catalogue I*, v0.1, YCS-2003-349 (2003) | medium | open, full text | no licence statement found | summarise | 87 headed entries, 18 of them refactorings and 4 "benefactorings" | A with R: refactorings "that LFM found useful in its various Z projects" |

**Book-bound catalogues are summarised, never copied.** For FOW, DBR, FEA,
LAK (books), RTP and TF the entry bodies are in books or behind a login or
paywall. This register quotes only open material and cites the book for the
rest (`strategy-catalogues-a.md` §11.11).

**Two licences constrain adaptation.** IRC is CC BY-ND 4.0: its entries can be
quoted with attribution and summarised, but an adapted version of its text may
not be distributed. OORP is CC BY-SA 3.0: its text can be adapted, but the
adapted passage then carries the same licence. **Inference:** the admission step
should summarise both in its own words, as it would a book, unless the corpus
chooses to accept BY-SA passages.

## 2. Coverage map

**Searched.** Every catalogue in `strategy-catalogues-a.md` §11.1, in priority
order, through eleven delegated passes run in parallel: one or two catalogues
each for the twelve high-priority catalogues, and two passes for the seven
medium-priority ones. Each pass fetched the catalogue's open entries, the
authors' own open material (papers, theses, talk slides, blog posts, sample
chapters, tables of contents and indexes) and, where the primary was closed,
secondary summaries marked as such. Each saved the text it relied on and
recorded every entry the catalogue lists, detailed or not.

**Supplements added because the primary pointed to them.**

- SAiP's tactic lists beside the SEI report, which revises their names.
- The ART knowledge base beside Zimmermann's papers: 20 templated ARs of the
  kind the 2015 paper says had been "captured so far" without listing them. The
  identification is this register's inference.
- The 1st-edition refactoring.com pages (a 2010 archive capture) beside
  Fowler's 2nd-edition cards, because the cards carry no prose and the old pages
  carry each refactoring's one-line problem and solution.
- Stocker & Zimmermann 2021, for the invariants that distinguish code,
  architectural and API refactoring.

**Stopping point for the medium-priority catalogues.** HARE, OPD, RTP and TF
were mined as far as their open material goes: every entry is recorded, and
full records are given where the source supplies conditions or mechanics. TRIZ,
MOR and ZPAT were mined in full: every principle, law and pattern is recorded,
with full records for those that structure a system or a specification into
parts (§5.3).

**Deliberately left out.**

- The other clusters of §11 (forces, smells, coordination, evolution and
  solution catalogues) belong to the sibling mining leaves of
  `catalogue-breadth`. Where a move catalogue here carried forces or smells
  (Lakos's colocation criteria, Beck's coupling and cohesion statements,
  Fowler's chapter 3), §8 hands them forward instead of mining them.
- Catalogues outside §11.1 met as leads: Stal's architecture refactorings, the
  microservice refactorings of Neri et al. 2019, Colla & Acerbis's
  *Domain-Driven Refactoring* (2025), the Ruby edition of *Refactoring*, the
  J2EE refactorings once linked from refactoring.com, and Liquibase's change
  types. §7 lists them.
- Catalogue content already in the catalogue was not re-mined from the content
  surveys; each candidate's duplicate note points to the entry instead.

**How the passes worked, and where they departed from the rules.** The root
brief's pass rules bound every pass: no personal identifier to any service, no
browser, no spoofed or browser user-agent, no re-request of a walled page,
incremental registers, and no jj command while passes ran. The fetch helper used
curl's own user-agent. The departures, each small, are recorded here rather than
concealed:

- One pass wrote a scratch file outside its pass directory and deleted it at
  once. This session also wrote a test fetch to a system temporary directory
  before the passes started, and deleted it.
- One pass's rapid requests to the Internet Archive were refused at the
  connection level (not a 403, 429 or challenge page). It paused and resumed at
  about one request every five seconds without further refusals.
- The Feathers pass found third-party pages that reproduce passages and step
  lists from the book. They are unauthorised copies of book text. This register
  quotes none of them and relies on none of them for a field. Feathers's own open
  material and secondary summaries, marked as such, supply what they can.
- Searches surfaced unauthorised full copies of several books (Fowler 1999,
  Lakos 1996, Feathers 2004, SAiP). None was opened.

**Quotation check.** A script matched every quotation of twelve characters or
more in this register against the passes' saved source texts and the
repository's catalogue files, with the unauthorised Feathers excerpts removed
from the corpus. All matched. A deliberately false control phrase had to fail,
and did. The script also listed the source files behind each quotation, and
every quotation whose files belonged to a different catalogue from the nearest
key cited beside it was read by hand; each was correctly attributed. The saved
texts are the passes' working copies, not part of the repository; the
locators in each record point to the published sources.

## 3. Candidates by entanglement kind

Each candidate is filed under its **primary** kind: the kind for which the
sources state a before-condition. Secondary kinds follow in the record. Every
kind assignment is this register's inference; the sources use their own
vocabulary. The candidate identifiers (CM-nn) are this register's, for the
admission step's disposition table; they are not proposed entry slugs, and
they are not ordered by section.

Each record gives the move's sources, its duplicate note, the fields the sources
supply with locators, and the fields none supplies. A source row reads
`key: entry name (locator; access)`. Access is **full** (the entry's text was
read), **summary** (only an intent, a sketch or an open summary), **secondary**
(someone else's description) or **name** (the name only).

**All candidates.** The primary kind and the duplicate note of each; the
records below carry the reasons.

| ID | Candidate | Primary kind | Against the catalogue |
|---|---|---|---|
| CM-01 | Split a unit by its reason for change | `shared-decision` | Duplicates `split-by-reason-for-change` |
| CM-02 | Move a responsibility to the unit whose data or purpose it shares | `shared-decision` | New |
| CM-03 | Hide a delegate ⇄ remove the middle man | `dependency-tangle` | New; the inverse is an alias of `merge-units-that-change-together` |
| CM-04 | Unify variants, or factor out their common part | `shared-decision` | New; conflicts with `inline-a-wrong-abstraction-into-its-callers` and CM-55 |
| CM-05 | Specialise a general unit into variants | `shared-decision` | New |
| CM-06 | Replace type dispatch with polymorphism | `shared-decision` | New |
| CM-07 | Put a mapped representation between a published contract and the implementation | `shared-decision` | New; specialises `hide-a-changeable-decision` |
| CM-08 | Encapsulate shared stored state behind an access interface | `shared-decision` | Specialises `hide-a-changeable-decision` |
| CM-09 | Carry context in the message payload | `shared-decision` | New |
| CM-10 | Parameterise a unit so variation becomes data | `shared-decision` | Specialises `separate-policy-from-mechanism` |
| CM-11 | Split an operation on its dispatch flag ⇄ merge operations | `shared-decision` | New |
| CM-12 | Move the encapsulation boundary up to a wrapper over a group | `shared-decision` | New |
| CM-13 | Choose one identity scheme for an entity | `shared-decision` | New |
| CM-14 | Translate at the boundary with a wrapper | `dependency-tangle` | Specialises `purposeful-ports` |
| CM-20 | Split or merge consistency units along entities | `split-invariant` | Specialises `shrink-a-unit-to-its-true-invariants` and `one-consistency-unit-per-invariant` |
| CM-21 | Split an entity between contexts, sharing only its identity | `shared-decision` | New |
| CM-22 | Make one source authoritative and derive the rest | `split-invariant` | Duplicates `derive-redundant-state`; its inverse conflicts |
| CM-23 | Give peer objects a higher-level owner | `dependency-tangle` | New |
| CM-24 | Change a shared reference into a value, and back | `split-invariant` | Duplicates `stop-exposing-a-mutable-representation` (one direction) |
| CM-25 | Serve reads from a separate endpoint and model | `split-invariant` | Duplicates `separate-reads-from-mutation-ownership` |
| CM-30 | Separate domain logic from presentation | `logic-effects` | Specialises `separate-calculation-from-effects` |
| CM-31 | Separate persistence from the domain object | `logic-effects` | Specialises `purposeful-ports` |
| CM-40 | Let the client choose the response content | `caller-obligation` | New |
| CM-41 | Coarsen a chatty interface | `caller-obligation` | Duplicates `coarsen-a-chatty-interface` |
| CM-42 | Paginate a large result | `caller-obligation` | Specialises `make-each-call-finite` |
| CM-43 | Link to related data instead of embedding it ⇄ inline it | `dependency-tangle` (extract); `caller-obligation` (inline) | New |
| CM-44 | Move the enforcement of a cross-unit rule to its authority | `caller-obligation` | Specialises `assign-obligation-to-its-authority` |
| CM-45 | Define the special case as a normal object | `caller-obligation` | Specialises `define-errors-out-of-existence` |
| CM-46 | Carry the guarantee in a value type | `caller-obligation` | Duplicates `carry-the-guarantee-in-the-value` |
| CM-47 | Separate the query from the modifier | `caller-obligation` | Duplicates `separate-query-from-modifier` |
| CM-48 | Stop exposing mutable state | `caller-obligation` | Duplicates `stop-exposing-a-mutable-representation` |
| CM-49 | State each operation's pre- and postconditions | `caller-obligation` | Duplicates `state-pre-and-postconditions` |
| CM-50 | Break a cycle by moving the coupling up or the shared part down | `dependency-tangle` | Duplicates `move-responsibility-to-break-a-cycle` |
| CM-51 | Refer to a peer by name or identifier only | `dependency-tangle` | Specialises `hold-an-identity-and-resolve-it-explicitly` |
| CM-52 | Turn a mutual dependency into a one-way dependency | `dependency-tangle` | New |
| CM-53 | Invert a dependency onto an abstraction the user owns | `dependency-tangle` | Duplicates `invert-a-dependency` |
| CM-54 | Move testable sub-behaviour into lower levels | `dependency-tangle` | Specialises `slice-into-levels` |
| CM-55 | Duplicate a small piece to cut a dependency | `dependency-tangle` | New; conflicts with CM-04 |
| CM-56 | Make a hidden input an explicit parameter | `dependency-tangle` | Duplicates `make-inputs-explicit` |
| CM-57 | Break a dependency to create a test seam | `dependency-tangle` | New |
| CM-58 | Replace inheritance with delegation ⇄ the reverse | `dependency-tangle` | New |
| CM-59 | Restrict dependencies to declared paths ⇄ relax them | `dependency-tangle` | New |
| CM-60 | Tighten or loosen a synchronisation | `implicit-composition` | New |
| CM-61 | Lift a per-object mapping out into configuration | `implicit-composition` | New |
| CM-62 | Insert an intermediary | `implicit-composition` | Duplicates `insert-an-intermediary` |
| CM-65 | Relax a lifetime or consistency promise | `requirement-coupling` | Specialises `weaken-an-over-specified-promise` |
| CM-66 | Change the deletion promise | `requirement-coupling` | New |
| CM-70 | Merge units that change together | `over-split` | Duplicates `merge-units-that-change-together` |
| CM-71 | Consolidate deployment, keep the logical boundary | `over-split` | Duplicates `consolidate-deployment-keep-the-logical-boundary` |
| CM-72 | Inline a function into its callers | `over-split` | Duplicates `inline-a-function-into-its-only-caller` |
| CM-75 | Consolidate processing onto one thread ⇄ introduce concurrency | `joint-verification` | Relates to `take-concurrency-out-of-the-verified-scope` |
| CM-80 | Keep old and new forms side by side for a stated window | `transition-obstacle` | Duplicates `expand-migrate-contract` |
| CM-81 | Keep an old contract alive by translation | `transition-obstacle` | Duplicates `contain-compatibility-at-a-boundary` |
| CM-82 | Migrate data through a read-through bridge | `transition-obstacle` | Specialises `dual-write-backfill-and-switch` |
| CM-83 | Add new behaviour in a new unit beside untested code | `transition-obstacle` | Specialises `put-new-work-in-the-new-form` |
| CM-84 | Replacement evidence | `transition-obstacle` | Evidence for the replacement delivery facet, not a mechanism |
| CM-90 | State and tighten the compatibility promise | `missing-decision` | New |
| CM-91 | Exclude a module now, augment later | `missing-decision` | New; weakly evidenced |
| CM-U1 | Distribute along an existing logical boundary | unmapped | New; inverse of `consolidate-deployment-keep-the-logical-boundary` |
| CM-U2 | Introduce a replicated read copy ⇄ remove it | unmapped | New; conflicts in direction with `derive-redundant-state` |
| CM-U3 | Move session state between tiers | unmapped | New |
| CM-U4 | Form and assign teams | unmapped | Proposed out of scope |
| CM-U5 | Moves named without a description | unmapped | Names only |

### 3.1 `shared-decision`

#### CM-01 Split a unit by its reason for change

**Duplicates `split-by-reason-for-change`.** Twelve catalogues name this move at
five scales: concept, class, component, endpoint and bounded context. The entry
already cites the SEI report through the combined survey. This mining adds the
primary text, the reason types, a staged transition and several inverses.

- **Sources.**
  - JAC: Split (§3.1, §4.1, §5.1, §5.4; full).
  - SEI: Split a Responsibility (§6.1.1; full).
  - SAIP: Split Module; Increase Semantic Coherence (3rd-ed. slides; summary).
  - OORP: Split Up God Class (Redistribute, L661–815; full).
  - FOW: Extract Class (card; 2nd ed. ch. 3, Divergent Change, Large Class,
    Data Clumps; summary).
  - ZIM: Split Component Responsibility; Split Component (2015 table; OOP 2014
    slides; name). ART: Split components to reduce overly tight coupling
    (ar/16; full).
  - CM: AR-2 Split Bounded Context by Features, AR-3 by Owner, AR-4 Extract
    Aggregates by Volatility, AR-5 Extract Aggregates by Cohesion (AR pages;
    full).
  - IRC: Extract Operation, also known as Extract Endpoint (full).
  - DDR: Extract Bounded Context; Extract Specialized Service (full).
  - FEA: seeing responsibilities, then Extract Class (ch. 20, contents and
    index; the 2002 paper; summary).
- **Kinds.** `shared-decision` (several decisions in one unit). **Inference:**
  IRC's pitfall below shows that the split can create a `split-invariant` where
  the parts still share state.
- **Before.**
  - Reason by purpose. Jackson's overloading diagnoses are before-conditions
    for split: "false convergence", "denied purpose", "emergent purposes" and
    "piggybacking" (JAC, book summary "The Essence of the Essence").
  - Reason by client. "Look at whether clients use a subset of the features of
    the class. Each subset is a possible separate class." (FOW, 2nd ed. ch. 3,
    Large Class).
  - Reason by change. OORP's detection list includes "changes to the system
    always result in changes to the same class." and "the class has an
    unrelated set of methods working on separated instance variables."
    (Redistribute, L704, L712).
  - Reason by feature, owner, volatility or a chosen criterion. CM states each
    as a precondition, e.g. "The aggregates must be assigned to different
    teams." (AR-3) and "The aggregates of the selected bounded context must have
    different likelihoods for change." (AR-4).
  - The SEI condition for a split to pay: "the children of the responsibility
    can be modified independently." (§6.1.1).
- **Mechanics.**
  - OORP stages it: "Incrementally redistribute the responsibilities of the god
    class either to its collaborating classes or to new classes that are pulled
    out the god class. When there is nothing left of the god class but a
    facade, remove or deprecate the facade." (L693).
  - DDR gives a forwarding sequence across a new context boundary: a new class,
    the old class forwarding to it, callers migrated one at a time, the old
    implementation deleted (Extract Specialized Service).
  - CM performs it as a model transformation and adjusts the context map so
    that downstream contexts keep access to what moved (Kapferer 2019 term
    project, §4.2.5).
- **After.** The SEI report states the invariant and the coupling rule: "The
  aggregate of the responsibilities is the initial responsibility", and external
  couplings go to the children "with a strength no greater than the original
  strength" (§6.1.1). Jackson: the combined function survives as a
  synchronisation, "Photocopying is still available as a synchronization of the
  two, but it is marginally less convenient." (§3.1).
- **Inverse.**
  - JAC: Merge, its dual (§3.1).
  - FOW: the card says "inverse of Inline Class".
  - CM: AR-7 Merge Bounded Contexts, with the caveat "(may need multiple merges
    to completely revert)" (AR-7 page).
  - IRC: "This refactoring is reverted by Merge Endpoints." (Extract Operation).
  - SEI: "The responsibilities could be merged; as an example, simply reverse the
    prior example." (§5.1).
  - All are CM-70 in this register.
- **Transition.**
  - OORP's stages: god class, then lightweight god class, then a facade that
    delegates, then clients redirected, then the facade deprecated or removed
    (L731, L747).
  - IRC: an HTTP redirect, or a strangler-fig approach, during migration
    (Extract Operation).
- **Trade-offs.**
  - OORP: "Splitting up a god class is a long, slow and tedious process." and
    "Maintainers will no longer be able to go to a single god class to locate
    behavior to fix." (L767, L769).
  - OORP contraindication: "If the god class consists of stable, legacy code
    that rarely needs to be extended or modified, then refactoring it is a
    questionable investment of effort." (L784). Its competing move is Present
    the Right Interface (CM-14).
  - ART: "Avoid to create too many components. This will increase the
    complexity of your system and rise your maintenance costs."
  - JAC: split and merge "trade off simplicity and directness of usage on the
    one hand with flexibility on the other." (§3.1).
  - IRC pitfall: after an extraction, check that concurrent access from the two
    endpoints "does not cause issues such as lost updates, phantom reads,
    deadlocks" (Extract Operation).
  - CM: "Whether an application of such an AR improves the architecture or not
    depends on the knowledge of the user." (Kapferer 2019 term project).
- **Invariant.** It varies by scale, and the sources say so (§8.1): observable
  behaviour for FOW; "scope and functionality" for ZIM; a model that "compiles
  without errors" for CM, which is not a behaviour guarantee.
- **Empty.** No source gives a near miss, and none gives a check that the split
  succeeded beyond regression tests. The entry's own near miss and
  independence check remain its synthesis.
- **Evidence.** A in every source. The CM validation (action research, a
  healthcare case study, exercise participants) is the authors' own and does
  not separate this AR from the method.
- **Wording.** OORP adaptable under BY-SA; CM adaptable (MIT); IRC
  summarise-only; the rest summarise.

#### CM-02 Move a responsibility to the unit whose data or purpose it shares

**New.** The nearest entries are narrower: `move-responsibility-to-break-a-cycle`
moves a responsibility only to break a cycle, and `hide-a-changeable-decision`
names the outcome, not this move. **Inference:** every source below moves one
behaviour or datum to the unit it belongs with, and none is cycle-specific.

- **Sources.**
  - FOW: Move Function, alias Move Method; Move Field (cards; ch. 3 Feature
    Envy, Shotgun Surgery, Insider Trading; ch. 1; summary).
  - OORP: Move Behavior Close to Data (Redistribute, L98–371; full).
  - DDR: Move Logic from Service to Entity; Heal Entity Anemia (full).
  - HARE: Inside or Outside the ADT (full, both directions).
  - ZIM: Move Responsibility (2015 SummerSOC Table 4, read by OCR; full), with
    Shift Responsibility to New Component and to Existing Component (2015 table;
    name).
  - SAIP: Increase Semantic Coherence, where the responsibility moves "to an
    existing module" (3rd-ed. slides; summary).
  - IRC: Move Operation (full).
  - DBR: Move Column (ch. 3 excerpt; summary); Migrate Method To Database and
    Migrate Method From Database (intents and diagrams; summary).
  - FOW (old web list): Move Class and Extract Package, both by Gerard Davison
    (name and one-line intent).
- **Kinds.** Primary `shared-decision`: the representation is known wherever the
  behaviour lives. Secondary `caller-obligation`, where clients hold behaviour a
  provider should (OORP), and `split-invariant`, where an anaemic entity cannot
  guard its own invariant (DDR Heal Entity Anemia).
- **Before.**
  - FOW Feature Envy: "The function clearly wants to be with the data, so use
    Move Function (198) to get it there." (ch. 3).
  - OORP: "Data containers offer only accessor methods or public instance
    variables, and not real behavior, forcing clients to define the behavior
    themselves instead of just using it." (L109).
  - DDR: "If a piece of domain logic operates only on one entity and forces that
    entity to expose its data, it might make sense to move it down into the
    entity." (Move Logic from Service to Entity).
  - ZIM smell: "A component seems to be overloaded and cluttered with diffuse
    features in its external interface" (Table 4, OCR).
- **Mechanics.**
  - FOW's ch. 1 sequence: "Once the new function fits its home, I take the
    original function and turn it into a delegating function so it calls the
    new function." The delegating function is then inlined.
  - OORP: create the method in the provider, call it from the client, then
    "remove the old method from the client or deprecate it." (L178).
  - DDR's page lists the first step backwards ("Copy the method from entity to
    service."); the rest of its steps show the intended direction. Admission
    should not copy that step.
- **After.**
  - OORP: "Data containers are converted to service providers with clear
    responsibilities." (L192).
  - HARE, moving a function out: "This has the effect of making flatten
    independent of the representation" (Inside or Outside the ADT).
- **Inverse.**
  - IRC: "The refactoring Move Operation reverts itself" (Move Operation).
  - HARE gives both directions with their conditions.
  - DBR: Migrate Method To Database and From Database are paired names. The
    sources do not call them inverses.
  - OORP names the exception: the Visitor pattern keeps behaviour apart from the
    data on purpose (L229).
- **Transition.** The original stays as a delegating function (FOW ch. 1) or a
  deprecated method (OORP L178). For stored data, DBR Move Column keeps a
  synchronisation trigger and gives the old column a drop date (ch. 3 excerpt).
- **Trade-offs.**
  - FOW gives the rule and its limit: "The fundamental rule of thumb is to put
    things together that change together." and "From the Gang of Four [gof],
    Strategy and Visitor immediately leap to mind." (ch. 3 Feature Envy).
  - OORP: "If the moved behavior also accesses client data, turning these
    accesses into parameters will make the interface of the provider more
    complex and introduce explicit dependencies from the provider to the
    client." (L206).
  - OORP's cases where the legacy solution stands: generated classes, library
    classes, configuration classes and mapping classes (L225–233).
  - HARE: "The left-hand code allows more efficiency, and direct access to the
    representation, whereas the right-hand code has the advantage of being
    representation-independent."
  - IRC: "Separation of concerns tends to make changes smaller, but also adds to
    the amount of dependencies between system parts." (Move Operation).
  - DBR ch. 3 names the competing move: where another database is the official
    repository, the right move is Use Official Data Source (CM-22), not Move
    Column.
- **Invariant.** Behaviour (FOW). IRC: "Test whether the source and the target
  endpoint still meet their contracts (both functional and non-functional
  characteristics)."
- **Empty.** The contraindication list outside OORP; a near miss; a check that
  the move reduced the number of units changed per change.
- **Evidence.** A. OORP's example is worked; DDR's example sections are empty.
- **Wording.** OORP adaptable under BY-SA; IRC summarise-only; others
  summarise.

#### CM-04 Unify variants into one general unit, or factor out their common part

**New.** No entry unifies variants or factors out a common element. It
conflicts in direction with `inline-a-wrong-abstraction-into-its-callers`, which
is its recovery move, and with CM-55 (duplicate to cut a dependency), its dual.

- **Sources.**
  - JAC: Unify (§3.2, §4.3, §5.2), and factoring out a shared concept (§6;
    full).
  - BC: Inverting (01-075 Table 1; the steps are **secondary**, Gamba & Fusari
    2009 §4.6, quoting the book's p. 323).
  - SEI: Abstract Common Services (§6.2.2; full). SAIP: Abstract Common
    Services; Refactor (3rd-ed. slides; summary).
  - OPD: Creating an abstract superclass, "Refactoring to Generalize" (ch. 6;
    full).
  - FOW: Extract Superclass; Pull Up Field, Pull Up Method, Pull Up Constructor
    Body (cards; ch. 3; summary); Form Template Method (1st ed. p. 345;
    summary). RTP: Form Template Method (online; summary).
  - DDR: Extract Shared Kernel (full). CM: AR-8 Extract Shared Kernel (full;
    see the note below).
- **Kinds.** `shared-decision`: variants hold copies of one decision.
- **Before.**
  - JAC: concepts "which might have been separated, but which share several key
    actions (notably adding and removing members)" (§4.3).
  - SEI: "A' and B' represent similar services." (§6.2.2).
  - SAIP: "undertaken when two modules are affected by the same change because
    they are (at least partial) duplicates of each other." (Refactor).
  - OPD: examples "implemented in concrete classes that intertwine the
    case-specific behavior with more general, common abstractions." (§3.2).
  - DDR: "Parts of the model are so common that they should not be
    duplicated."
- **Mechanics.** OPD: create a new class, move the two existing classes under
  it, then iterate: make signatures compatible, add them to the superclass,
  make bodies compatible, and migrate common code and variables up (ch. 6
  intro, p. 81). Each named sub-refactoring carries preconditions, e.g. "(the
  signatures of the member function in both subclasses match)" (§6.3).
- **After.** SEI: "they could be implemented only once in a slightly more
  general form. Any modification to that service would then only need to occur
  once" (§6.2.2). JAC: "The unification simplifies the user interface and its
  implementation" (§4.3).
- **Inverse.**
  - JAC: Specialize (CM-05), the dual.
  - FOW: Push Down Field and Push Down Method, as "inverse of" Pull Up.
  - CM: AR-8's inverse is named but not implemented: "Inline Bounded Context to
    Shared Kernel ... This would be the inverse refactoring to Extract Shared
    Kernel." (Kapferer 2020 thesis).
  - LAK: Redundancy (CM-55) is the dual in outcome.
- **Transition.** EMPTY.
- **Trade-offs.**
  - JAC: "But, as with all unifications, the move is not free of costs." Its
    Moira example: a list owned by an external group means "nobody can edit the
    list!" (§4.3).
  - JAC: "software designers tend to favor unification over specialization,
    often to reduce implementation effort." (§4.4).
  - SEI: the benefit holds only "if the modification under consideration
    affects the common service." (§6.2.2).
  - OPD: "Confidence that a reusable abstraction has been found cannot be
    attained until it has been applied to more than one concrete example in the
    problem domain." (§6.8.2). Automatic reorganisation risks classes that "may
    not correspond to meaningful design abstractions" (§6.8.2).
  - BC, **secondary** (Gamba): the structure "becomes less flexible because we
    add a new hierarchical level" (§4.6).
- **Invariant.** OPD: behaviour, through each sub-refactoring's preconditions.
- **Note.** DDR's Extract Shared Kernel creates a shared module that several
  contexts use. CM's AR-8 does the opposite: it turns a shared kernel into a
  separately owned upstream context "for it". Admission should keep them apart:
  the first factors a decision out; the second changes who owns it.
- **Empty.** A near miss (the wrong abstraction is one, in the existing entry).
- **Evidence.** A; OPD's preconditions are T-style but the choice of abstraction
  is "a design decision that cannot be entirely automated" (§6.2).

#### CM-05 Specialise a general unit into variants

**New.** The dual of CM-04. **Inference:** it is the move the
`shared-decision` "distinguish from" column describes ("similar code with
independent reasons to change").

- **Sources.** JAC: Specialize (§3.2, §4.4; full). FOW: Push Down Field and
  Push Down Method (cards; ch. 3 Refused Bequest; summary). HARE: Generalise or
  specialise a definition (right to left; full).
- **Kinds.** `shared-decision`.
- **Before.** JAC: "A general purpose lens can be used for close-ups, but not so
  effectively" (§3.2). FOW Refused Bequest: push the unused code to a sibling
  (ch. 3).
- **Mechanics.** JAC: "specialize breaks a single concept into more specialized
  variants." (blog post "Design Moves for Software").
- **After.** JAC's Lightroom example gives each variant its own semantics: "The
  colors of the ColorLabel con- cept are not ordered" (§4.4; the hyphen is the
  paper's line break).
- **Inverse.** Unify (CM-04).
- **Trade-offs.** JAC: "Intentional specializations are harder to find in
  software, since software designers tend to favor unification over
  specialization, often to reduce implementation effort." (§4.4). FOW: "Nine
  times out of ten this smell is too faint to be worth cleaning." (ch. 3 Refused
  Bequest).
- **Empty.** Transition; invariant; near miss.
- **Evidence.** A.

#### CM-06 Replace type dispatch with polymorphism

**New.** No entry holds it. **Inference:** it specialises
`hide-a-changeable-decision`. The changeable decision is the set of variants,
spelled out in every conditional that switches on them.

- **Sources.**
  - OORP: Transform Self Type Checks, Transform Client Type Checks, Factor out
    State, Factor out Strategy, Transform Conditionals into Registration
    (Transform, L92–1169; full). Introduce Null Object is CM-45.
  - OPD: Subclassing and simplifying conditionals, "Refactoring to Specialize"
    (ch. 7; full).
  - FOW: Replace Conditional with Polymorphism; Replace Type Code with
    Subclasses, aliases "Extract Subclass • Replace Type Code with
    State/Strategy" ⇄ Remove Subclass (cards; ch. 3 Repeated Switches, Primitive
    Obsession; summary). Extract Hierarchy (1st ed. big refactoring; name).
    Replace Conditional with Visitor (old web list, Ivan Mitrovic; name).
  - RTP: Replace Conditional Logic with Strategy; Replace State-Altering
    Conditionals with State; Replace Conditional Dispatcher with Command
    (online; summary; mechanics in the 2002 draft).
  - TF: "Flag field <-> subclasses" and "Flag field <-> delegate" (draft list
    "Tidy Together?"; name).
- **Kinds.** Primary `shared-decision`. Secondary `caller-obligation` for the
  client-side form, where clients test the provider's type.
- **Before.**
  - OORP: "Adding a new behavior always results in changes to the same set of
    methods and always results in adding a new case to the conditional code."
    (L107).
  - FOW Repeated Switches: "The problem with such duplicate switches is that,
    whenever you add a clause, you have to find all the switches and update
    them." (ch. 3).
  - OPD: "when the functions defined in a class have conditional statements
    that each test for the same set of conditions, this may suggest that
    subclasses should be defined corresponding to those conditions." (§3.3).
- **Mechanics.** OPD's four steps: choose a conditional whose conditions suggest
  subclasses; create a subclass per condition with a matching class invariant;
  copy and simplify the conditional in each subclass; specialise the
  instance-creating expressions (§7.1). OORP moves the cases into hook methods
  one at a time, running the tests after each (L164–176).
- **After.** OORP: "New behaviors can now be added in a incremental manner,
  without having to change a set of methods of a single class containing all
  the behavior." (L184; "a incremental" is the source's). For the client-side
  form: "The provider hierarchy offers a new, polymorphic service available to
  other clients as well." (L377).
- **Inverse.** FOW: Remove Subclass, alias "Replace Subclass with Fields",
  "inverse of Replace Type Code with Subclasses".
- **Transition.** The conditional survives until every case is a call (OORP
  L355–357). Factor out State: "The critical step is the last one, in which
  behavior is delegated to the new state objects." (L632).
- **Trade-offs.**
  - OORP keeps the conditional when "the set over which the method selection is
    fixed and will not evolve in the future" and "the type check is only made in
    a few places." (L200–201).
  - OORP: "All the behaviors are now dispersed into multiple but related
    abstractions, so getting an overview of the behavior may be more difficult."
    (L194).
  - FOW: "Even in our more wild-eyed youth, we were never unconditionally
    opposed to the conditional." (ch. 3 Repeated Switches).
  - OORP Factor out State should not be applied where "there are too many
    possible states, or the number of states is not fixed" (L650).
  - OPD: "There are cases where the state of an instance may change in a way
    that violates the invariants defined on the subclasses." The stated
    alternative moves the varying behaviour into a component class (§7.10.1),
    which is CM-58.
- **Invariant.** OPD: a class invariant per subclass that must hold "throughout
  the lifetime of each instance of a class" (§3.3). OORP: for State and
  Strategy, "The public interface of the original class does not have to
  change." (L639).
- **Registration variant.** OORP's Transform Conditionals into Registration
  inverts the dependency: tools register with a plug-in manager, and clients
  query it instead of switching (L915). **Inference:** it specialises
  `invert-a-dependency` as much as this move; admission may file it there.
- **Inference.** The move makes adding a variant cheap and adding an operation
  across variants dearer. The sources name the lost overview (OORP L194) but not
  the operations axis; the Visitor exception (OORP L229) is its trace.
- **Empty.** A near miss; a check.
- **Evidence.** A; OPD's examples are "real" framework changes (§3.1) and its
  conditions are formal, but its practical utility is "not known" (§11.2).

#### CM-07 Put a mapped representation between a published contract and the implementation types

**New, as an enabling move.** It specialises `hide-a-changeable-decision`: the
changeable decision is the implementation's type, which a published message
otherwise exposes.

- **Sources.** IRC: Introduce Data Transfer Object, also known as "Map and Wrap
  Representation Structure, Ubiquitous Language Wrapper" (full). IRC names
  FOW's Introduce Parameter Object as its code-level counterpart.
- **Kinds.** `shared-decision`.
- **Before.** "The refactoring is eligible for any API operation that uses an
  implementation type (for example, a domain class or a database-mapped entity)
  in a request or response message." Among its smells: "Anything exposed will be
  used according to Hyrum's Law."
- **Mechanics.** Create an immutable data-transfer object mirroring the current
  message, add the mapping, test it, return it from the operation, and check
  that the message structure is unchanged (IRC Instructions).
- **After.** "The implementation types can be changed without affecting the
  API."
- **Invariant.** "This refactoring is fully backward-compatible because it only
  changes the implementation, not the structure of the message."
- **Inverse.** None named.
- **Trade-offs.** "Do not over-eagerly apply this refactoring to all API
  operations, but use it only when its value is higher than its cost"; "DTOs are
  meant for communicating with external clients and should not be used
  internally in the API implementation."
- **Role.** IRC uses it as the preparatory step of six other entries: Add Wish
  List, Add Wish Template, Introduce Pagination, Encapsulate Context
  Representation, Extract Information Holder and Merge Operations.
- **Empty.** Transition (none needed); near miss.
- **Evidence.** A.
- **Wording.** Summarise only (CC BY-ND).

#### CM-08 Encapsulate shared stored state behind an access interface

**Specialises `hide-a-changeable-decision`.** The decision hidden is a stored
representation that several parties read: a schema, a record, a global.

- **Sources.**
  - DBR: Encapsulate Table With View; Add CRUD Methods; Add Read Method; Replace
    Method(s) With View ⇄ Replace View With Method(s) (intents and diagrams;
    summary).
  - HARE: Concrete to Abstract Data Type (full).
  - FOW: Encapsulate Variable, aliases "Encapsulate Field • Self-Encapsulate
    Field"; Encapsulate Record (cards; ch. 3; summary).
  - SEI: Use Encapsulation (§6.3.1; full). SAIP: Encapsulate (summary).
  - LAK: Fully Insulating Concrete Class, "Pimple" (CppCon 2016 slides
    587–629; summary).
  - ART: Consolidate data access to reduce dependencies (ar/17; full).
- **Kinds.** `shared-decision`. Secondary `transition-obstacle` where the state
  has consumers outside the change (DBR).
- **Before.**
  - HARE: "the 'rigidity' which results: the representation of the data is
    visible to all clients of the type."
  - FOW: "Our key defense here is Encapsulate Variable (132), which is always our
    first move when confronted with data that is open to contamination by any
    part of a program." (ch. 3 Global Data).
  - ART: "different components might have different implementations of data
    access or even different underlying data stores."
- **Mechanics.** DBR: "Wrap access to an existing table with a view." The
  diagram renames the table and gives the view the old name. SEI: "Encapsulation
  acts by enforcing information hiding behind an interface."
- **After.** SEI: "The strengths of coupling that previously went to
  responsibility A now go to the interface for A." ART: "The data source behind
  it should be transparent and easily replaceable."
- **Inverse.** SEI names the removal: the Layers variant "Layering through
  inheritance" removes the Use Encapsulation tactic (§8.4). DBR: Replace
  Method(s) With View and Replace View With Method(s) are paired names that
  change the kind of access interface.
- **Transition.** A view under the old name is DBR's transition device for
  Rename Table as well (Fowler & Sadalage 2016).
- **Trade-offs.**
  - FOW: "The value of encapsulation is proportional to the scope of the data
    access." (bliki SelfEncapsulation).
  - ART: "Don't introduce multiple data access components."
  - HARE, the reverse direction: "It is likely that this transformation will only
    be invoked in circumstances where earlier refactorings have substantially
    simplified the representation of an ADT."
  - LAK marks the extra indirection and per-object allocation of the insulating
    class on its slides; the cost sections of vol. I were readable only as
    headings.
- **Invariant.** DBR: a database refactoring improves design "while retaining
  both its behavioral and informational semantics." (book ch. 1).
- **Empty.** Near miss; check.
- **Evidence.** A.

#### CM-09 Carry context in the message payload instead of the transport

**New.** Nearest: `purposeful-ports`, which puts a mechanism behind a port;
this move takes a protocol's representation out of an interface contract.

- **Sources.** IRC: Encapsulate Context Representation, also known as "Add
  Context Metadata to Payload, Extract QoS Information from Headers" (full).
- **Kinds.** `shared-decision`: every operation depends on how one transport
  represents context.
- **Before.** "Technical metadata such as API Keys, session IDs, or other QoS
  properties … travel exclusively in the form of protocol headers." Smells:
  "Quality-of-Service (QoS) fragmentation and dispersion" and "Tight coupling to
  a communication protocol".
- **Mechanics.** "Design a data structure, the Context Representation, to
  represent the context information." Add it to the request and response
  messages of the target operations.
- **After.** "application-level Metadata Elements are bundled and included in
  the payload of the response message."
- **Inverse.** Stated as absent: "Undoing the content encapsulation is possible,
  but our Interface Refactoring Catalog does not contain an explicit inverse
  refactoring at present."
- **Transition.** Keep the headers too, so "the refactoring allows clients to
  choose between the old and new ways of providing context information."
- **Trade-offs.** If the payload is encrypted but an intermediary routes on the
  context, the move "might cause undesired decrypt/encrypt steps in the
  intermediary."
- **Empty.** Invariant; near miss.
- **Evidence.** A. **Wording.** Summarise only.

#### CM-10 Parameterise a unit so that variation becomes data

**Specialises `separate-policy-from-mechanism`.** The unit becomes a mechanism
that interprets parameters, and callers' variation becomes the policy they pass.

- **Sources.** SEI: Raise the Abstraction Level (§6.3.3; full). RTP: Replace
  Implicit Language with Interpreter (online; summary). HARE: Generalise a
  definition (left to right; full). SAIP: Defer Binding, as the cost and caution
  of the mechanisms this enables (3rd-ed. slides; summary).
- **Kinds.** `shared-decision`.
- **Mechanics.** SEI: "The parameters can be as simple as values for variables
  or as complex as statements in a specialized language that are subsequently
  interpreted."
- **After.** SEI: "Changes to B can be reflected in different parameters being
  passed to A that A is already equipped to handle." The transformation is a
  split: one part interprets the parameters, the other implements A (§6.3.3).
- **Trade-offs.** SAIP: "putting the mechanisms in place to facilitate that late
  binding tends to be more expensive."; "Do not introduce so many binding
  choices that change is impeded because the dependencies among the choices are
  complex and unknown."
- **Enables.** SEI lists ten deferred-binding tactics as enabled by this one
  (§6.3.3). §5 screens them as binding-time facets rather than moves.
- **Empty.** Inverse; transition; invariant; near miss.
- **Evidence.** A.

#### CM-11 Split an operation on its dispatch flag, and its inverse, merge operations behind a parameter

**New.** No entry covers the operation-level pair. **Inference:**
`split-by-reason-for-change` covers the unit-level split; this pair is the same
choice at one operation.

- **Sources.**
  - IRC: Split Operation, also known as "Decompose API Call" ⇄ Merge Operations,
    also known as "Colocate Responsibilities, Consolidate Operations" (full).
  - FOW: Remove Flag Argument, alias "Replace Parameter with Explicit Methods";
    Parameterize Function, alias "Parameterize Method" (cards; ch. 3 Long
    Parameter List; bliki FlagArgument; summary).
  - DBR: Parameterize Methods ⇄ Replace Parameter with Explicit Methods (intents
    and diagram; summary).
  - TF: "Method with boolean param <-> 2 methods" (draft list; name).
- **Kinds.** Primary `shared-decision`: one operation holds several behaviours
  chosen by a mode argument. Secondary `caller-obligation`: the split moves the
  choice to the caller.
- **Before.**
  - IRC Split: "Some operations acquire multiple responsibilities because new
    capabilities are added to the API."
  - FOW: "If a parameter is used as a flag to dispatch different behavior, use
    Remove Flag Argument (314)." (ch. 3).
  - IRC Merge: "An API endpoint contains two operations with similar, possibly
    overlapping responsibilities."
  - FOW Parameterize, 1st-ed. summary: "Several methods do similar things but
    with different values contained in the method body."
- **After.** IRC Split: "No provider-side dispatching or branching logic is
  required anymore."
- **Inverse.** IRC: "Merge Operations is the inverse refactoring." IRC also
  notes that Split Operation can undo Add Wish List (CM-40).
- **Transition.**
  - IRC Split: a content-based router can forward old requests; the flag is
    deprecated or removed according to the lifecycle guarantees given to
    clients.
  - IRC Merge: keep the original operations, forwarding to the merged one.
  - FOW bliki: "one option is to retain the method with the flag argument, but
    keep it hidden."
- **Trade-offs.**
  - IRC Split: "As a downside, the client implementation might become more
    complex because it has to decide which operation to call."
  - IRC Merge: "idempotence might get lost if a replacing PUT and an updating
    PATCH are merged"; "Implementing this refactoring in a backward-compatible
    way is not trivial".
  - FOW bliki: splitting can be messy "without significant duplication between
    the two."
- **Invariant.** IRC Split: "The amount of request-response message exchanges
  usually stays the same, though."
- **Empty.** Near miss.
- **Evidence.** A.

#### CM-12 Move the encapsulation boundary up to a wrapper over a group

**New.** It relates to `group-services-behind-a-domain-gateway`, which puts a
gateway in front of a group of services; this move does the same for components
whose details must stay public to one another.

- **Sources.** LAK: Escalating Encapsulation, with its single-component wrapper,
  multi-component wrapper and wrapper package forms (CppCon 2016 slides 423–533;
  vol. I §3.5.10 headings; summary).
- **Kinds.** Primary `shared-decision`. Secondary `dependency-tangle`: hiding
  the details inside each component would force cycles or friendship.
- **Mechanics.** "Escalating Encapsulation – Moving the point at which
  implementation details are hidden from clients to a higher level in the
  physical hierarchy." (slide 535). A wrapper component or package becomes the
  sphere of encapsulation and exposes only its own types.
- **After.** The lower components stay public and reusable; clients use only
  the wrapper. This is the pass's reading of slides 449–532, not a quoted claim.
- **Contraindication.** Lakos rejects "Hiding Header Files" as a "Bad Idea"
  because it convolves architecture with deployment and inhibits side-by-side
  reuse (slides 480–483).
- **Trade-offs.** Vol. I has sections on the overhead of wrapping and on misuse
  of the technique (§3.5.10.4, §3.5.10.10), readable only as headings.
- **Empty.** Inverse; transition; invariant.
- **Evidence.** A. **Wording.** The slides may be adapted with attribution.

#### CM-13 Choose one identity scheme for an entity

**New.** It relates to `hold-an-identity-and-resolve-it-explicitly`, which
decides how one party refers to another; this move decides which identity the
parties agree on.

- **Sources.** DBR: Introduce Surrogate Key ⇄ Replace Surrogate Key With Natural
  Key; Consolidate Key Strategy (intents, diagrams and the data-repair page;
  summary).
- **Kinds.** `shared-decision`: every foreign key depends on the key scheme.
- **Mechanics.** "Choose a single key strategy for an entity and apply it
  consistently through-out your database." (Consolidate Key Strategy).
- **Transition.** The diagrams keep the old key columns with drop dates and add
  population triggers for the new key; Consolidate Key Strategy's band is
  labelled "Deprecation Period".
- **Trade-offs.** Ambler's data-repair page: "Enables joining of data structures
  via common fields." and "Performance degradation during the transition period
  due to additional keys."
- **Inverse.** The surrogate and natural-key entries are opposite intents. The
  sources do not call them inverses.
- **Note.** Ambler moved Consolidate Key Strategy out of database refactoring in
  2023 and now files it as a "data repair" (agiledata.org).
- **Empty.** Before-condition; invariant; near miss.
- **Evidence.** A.

#### CM-21 Split an entity between contexts, sharing only its identity

**New.** It relates to `hold-an-identity-and-resolve-it-explicitly` and to
CM-01, of which it is the entity-level step.

- **Sources.** DDR: Extract Specialized Entity; Extract Specialized Anemic
  Entity; Extract Specialized Service; Extract Specialized Table (full; example
  sections empty; diagrams only).
- **Kinds.** Primary `shared-decision`: one entity carries several contexts'
  decisions. Secondary `split-invariant`: some attributes are duplicated in
  both contexts. DDR's diagram keeps `number` and `price` in both.
- **Before.** "you’ve found a monolithic domain model. In this you have
  identified an entity that has become too big. The decision has been made to
  split it." **Inference:** the source assumes the split decision; it supplies
  no selection guidance.
- **Mechanics.** A new class in the carved-out context; the old class holds it
  and forwards; fields move with Move Field and methods with Move Method; callers
  migrate step by step; the delegating field is finally removed. For the table:
  "Introduce synchronizing triggers on both the monolithic and the carved-out
  table. They must be invoked by any change to the data in the tables."
- **Inverse.** None named. It is "A special case of Extract Class", and the table
  form "A special case of Split Table".
- **Transition.** Forwarding while callers migrate; triggers with a drop date
  ("Add a drop date to the triggers.").
- **Trade-offs.** "Beware of the triggers triggering each other." and
  "Potentially not all rows existing in the monolith should also be present in
  the carved-out bounded context." (Extract Specialized Table).
- **Empty.** After; invariant; near miss; which duplicated attribute is
  authoritative. **Inference:** that last gap is a `split-invariant` the
  admission step must name.
- **Evidence.** A.

### 3.2 `split-invariant`

#### CM-20 Split or merge consistency units along entities

**AR-1 specialises `shrink-a-unit-to-its-true-invariants`; AR-6 specialises
`one-consistency-unit-per-invariant`.** The table moves are the same split and
merge at the level of stored data.

- **Sources.**
  - CM: AR-1 Split Aggregate by Entities ⇄ AR-6 Merge Aggregates (AR pages;
    Kapferer 2019 term project; full).
  - IRC names its Extract Information Holder and Inline Information Holder as
    the API-level counterparts of AR-1 and AR-6 (CM-43 carries them).
  - DBR: Split Table ⇄ Merge Tables (intents and diagrams; Fowler & Sadalage
    2016; summary).
- **Kinds.** `split-invariant`.
- **Before.**
  - AR-1: "As your bounded context develops you may face the problem that an
    aggregate contains entities which exhibit an unsatisfying cohesiveness."
    Precondition: "The input aggregate must contain at least two entities."
  - AR-6: "you may find multiple aggregates containing entities which belong
    together (for example because they share a common lifecycle)". Precondition:
    the two aggregates may not contain domain objects with the same name.
  - DBR Split Table: "Vertically split (e.g. by columns) an existing table into
    one or more tables."
- **After.** AR-1: "All entities become aggregate roots within their own
  aggregates." AR-6: "One aggregate containing all objects (entities, value
  objects, etc.) of the two input aggregates."
- **Inverse.** Stated on both CM pages: the AR-1 page lists "AR-6: Merge
  Aggregates" as its inverse, and the AR-6 page lists AR-1. The inversion is exact only when the original aggregates held
  one entity each (Kapferer 2019). DBR Split and Merge Tables are opposite
  intents, not stated inverses.
- **Transition.** DBR's diagrams keep both tables in sync by triggers, each with
  a drop date. Fowler & Sadalage: "A more complex case is Split Table,
  particularly if the access to the table is spread widely across the
  application code." (2016).
- **Invariant.** CM: "The provided refactorings ensure that the result is
  always a correct CML model which compiles without errors." **Inference:** this
  is a model-validity guarantee. It does not say the split respects the
  invariants the aggregate enforced, which is what the existing entries require.
- **Empty.** Trade-offs (none on the CM pages); near miss; the check that no
  invariant spans the new units.
- **Evidence.** A; CM's validation is the authors' own.
- **Wording.** CM adaptable (MIT); DBR summarise.

#### CM-22 Make one source authoritative and derive the rest

**Duplicates `derive-redundant-state`** (alias "one authority with derived
copies"). DBR's calculated-column moves are its inverse.

- **Sources.**
  - DBR: Use Official Data Source (intent and two diagrams; summary).
  - FOW: Replace Derived Variable with Query (card; ch. 3 Mutable Data;
    summary).
  - DBR, the inverse direction: Introduce Calculated Column with Add Trigger for
    Calculated Column (intents and diagrams; summary).
  - ZIM: Normalize ⇄ De-normalize relational database (SummerSOC §2.5; name).
- **Kinds.** `split-invariant`.
- **Before.** FOW: "Mutable data that can be calculated elsewhere is
  particularly pungent. It’s not just a rich source of confusion, bugs, and
  missed dinners at home—it’s also unnecessary." (ch. 3).
- **Mechanics.** DBR: "Use the official data source for a given entity, instead
  of the current one which you are using." Its diagrams show direct access and
  replication as two variants.
- **Inverse.** DBR: "Introduce a new column based on calculations involving data
  in one or more tables", maintained by a trigger. **Conflicts with
  `derive-redundant-state`:** it stores what the entry derives. **Inference:**
  admission should record it as the entry's inverse, with the performance
  reason that motivates it.
- **Competing move.** DBR ch. 3: when another database is the official
  repository, Use Official Data Source is the true refactoring rather than Move
  Column (CM-02).
- **Empty.** Transition (the diagrams show none); trade-offs; invariant.
- **Evidence.** A.

#### CM-24 Change a shared reference into a value, and back

**Reference to value duplicates `stop-exposing-a-mutable-representation`**
(aliases "use immutable values", "value object"). **Value to reference relates
to `hold-an-identity-and-resolve-it-explicitly`.**

- **Sources.** FOW: Change Reference to Value ⇄ Change Value to Reference
  (cards, "inverse of" on both; ch. 3 Mutable Data; bliki ValueObject;
  summary).
- **Kinds.** `split-invariant`: holders of a shared mutable referent all observe
  its updates.
- **Before.** FOW: "If a variable contains some data with internal structure,
  it’s usually better to replace the entire structure rather than modify it in
  place, using Change Reference to Value (252)." (ch. 3). The inverse, 1st-ed.
  summary: "You have a class with many equal instances that you want to replace
  with a single object."
- **Mechanics.** The cards' sketches: replace in-place mutation with a new value
  and reassignment; the inverse replaces construction with a repository lookup
  by identifier.
- **Trade-offs.** FOW bliki: "In many situations using references rather than
  values makes sense."
- **Empty.** Transition; invariant; near miss.
- **Evidence.** A.

#### CM-25 Serve reads from a separate endpoint and model

**Duplicates `separate-reads-from-mutation-ownership`** (aliases "CQRS",
"read model"). IRC adds the interface-level mechanics and a consistency choice.

- **Sources.** IRC: Segregate Commands from Queries, also known as "Introduce
  Command Query Responsibility Segregation (CQRS)" (full).
- **Kinds.** `split-invariant`.
- **Before.** "An endpoint cohesively bundles all operations dealing with a
  particular domain concept. Some of these operations modify the application
  state on the API provider side, while others only retrieve data." Smells
  include "Expensive queries slow down the execution of write operations".
- **Mechanics.** "Apply the Extract Operation refactoring to move the read-only
  operations to a new endpoint, the Read Model API." Then decide consciously on
  the data stores and, if they are distributed, on replication and backup.
- **Inverse.** "This refactoring refines Extract Operation in the context of
  CQRS; hence, Merge Endpoints reverts it."
- **Invariant.** "The messages and operations stay the same when applying this
  refactoring." The resource address may change; a gateway or version mediator
  preserves compatibility.
- **Trade-offs.** "Decide between strict and eventual consistency consciously";
  "read models and event messages sent as Data Transfer Objects (DTOs) over APIs
  increase the data coupling between clients and providers".
- **Evidence.** A. **Wording.** Summarise only.

### 3.3 `step-coordination`

No candidate mined here has `step-coordination` as its primary kind. The move
catalogues treat ordering between owners as something to remove by changing a
dependency, not as an entanglement of its own. CM-52 (turn a mutual dependency
into a one-way one) carries it as a secondary kind, and CM-60 (tighten or loosen
a synchronisation) changes how much agreement two concepts need. **Inference:**
the coordination catalogues of the sibling leaf `catalogue-coordination` are
where this kind's candidates will come from.

### 3.4 `logic-effects`

#### CM-30 Separate domain logic from presentation

**Specialises `separate-calculation-from-effects`**, where the effect context is
a user interface. FOW's big refactoring of the same name was dropped in the
2nd edition.

- **Sources.** DDR: Extract Entity from Smart UI; Extract Service from Smart UI
  (full). FOW 1st ed.: Separate Domain from Presentation (big refactoring,
  p. 370; name); Duplicate Observed Data (p. 189; one-line summary).
- **Kinds.** `logic-effects`.
- **Before.** DDR: "Smart UI is a pattern (in DDD considered an “anti-pattern,”
  see [Evans2004, p. 76]) that mixes up UI code and business logic." FOW 1st ed.
  (Duplicate Observed Data): "You have domain data available only in a GUI
  control, and domain methods need access."
- **Mechanics.** DDR: extract the business logic into a method; if it uses the
  class's fields, move logic and data into a new entity, and if it works only on
  its parameters, move it into a new service. Its choice rule is the pair of
  entries: "if it works only on its parameters, Extract Service from Smart UI
  might fit better."
- **After.** DDR: "This refactoring helps to separate the two concerns."
- **Transition.** FOW's Duplicate Observed Data keeps two synchronised copies:
  domain state in a domain object, a copy in the presentation, and an observer
  link between them (1st-ed. summary).
- **Empty.** Inverse; trade-offs; invariant; near miss.
- **Evidence.** A.

#### CM-31 Separate persistence from the domain object

**Specialises `purposeful-ports`.** The storage mechanism leaves the domain
object and sits behind a repository.

- **Sources.** DDR: Split Active Record into Aggregate and Repository, followed
  by Split Repository into Interface and Implementation (full). LAK: Escalating
  Heavy-Weight Dependencies, in which business objects stop loading themselves
  and loader components above the business logic depend on the database
  (CppCon 2016 slide 847; summary).
- **Kinds.** `logic-effects`.
- **Before.** DDR: an Active Record "does two things: (a) it represents a concept
  from the domain and (b) it manages the storage of that concept."
- **Mechanics.** Classify the methods as domain or data access; copy the data
  access into a repository; deprecate the originals; re-point every call; remove
  them. "Mark all data access methods in active record as @Deprecated or
  [Obsolete]or the like." (the source's spacing).
- **After.** "Remove data access methods from active record thus turning it into
  an aggregate/entity."
- **Transition.** Duplicate data-access methods coexist, the originals marked
  deprecated, while callers migrate.
- **Follow-up.** "Often, a follow-up step to this refactoring is to split the
  repository into interface and implementation." That step is CM-53.
- **Empty.** Trade-offs; invariant; inverse.
- **Evidence.** A.

### 3.5 `caller-obligation`

#### CM-40 Let the client choose the response content

**New.** It is an alternative to `coarsen-a-chatty-interface`, and close to
`open-the-implementation`, in which clients choose a strategy.

- **Sources.** IRC: Add Wish List, also known as "Introduce Payload Feature
  Toggle, Support Response Shaping and Expansion"; Add Wish Template (full).
- **Kinds.** Primary `caller-obligation`: under-fetching makes clients compose
  several calls. The other half of the smell, over-fetching, has no vocabulary
  key; it is a data-parsimony concern (§3.13).
- **Before.** "Not all API clients are interested in the same Data Elements that
  can be retrieved, and both clients and providers want to reduce unnecessarily
  transmitted and processed data." Smells: over-fetching, under-fetching, and
  "API does not get to the POINT".
- **Mechanics.** "Add a set-valued request parameter that allows clients to
  enumerate the desired Data Elements." The template variant copies the response
  schema into the request as a mock data-transfer object with inclusion markers.
- **After.** "The Wish List in the operation signature lets clients specify
  certain Data Elements they are interested in. The provider then tailors the
  response to the client's wishes."
- **Inverse.** "Split Operation could be used to undo this refactoring" (CM-11).
  The template is its successor: "A Wish List can be evolved and graduated into
  such a Wish Template with the Add Wish Template refactoring."
- **Transition.** Make the parameter optional and keep the current response, "to
  preserve the original behavior for clients that omit the Wish List".
- **Trade-offs.**
  - "Too many optional parameters can lead to difficult-to-use APIs, impeding
    learnability".
  - If wished-for data lives in another endpoint, "the API implementation is now
    depending on that other endpoint".
  - Security measures "might have to be adjusted because customers might
    retrieve more data in a single call than before".
  - Template: "Complex requests with deep nesting can put a strain on your
    infrastructure."; "do not become a middleware provider/vendor but use
    existing languages and engines such as GraphQL".
- **Empty.** Invariant beyond the catalogue's generic test step; near miss.
- **Evidence.** A. **Wording.** Summarise only.

#### CM-41 Coarsen a chatty interface: bundle requests, parameter objects, remote facades

**Duplicates `coarsen-a-chatty-interface`** (aliases "remote facade", "batch
the calls"). IRC's Bundle Requests adds partial-failure and retry obligations
the entry should carry.

- **Sources.** IRC: Bundle Requests (full). ZIM: Replace scalar parameters with
  data transfer object in service interface contract, "(to reduce number of
  remote calls)"; Expose Component Interface as Remote Service, glossed as
  "introduce remote façade with Data Transfer Object" (2015 papers; name and
  gloss).
- **Kinds.** `caller-obligation`.
- **Before.** "API clients make many small requests (in terms of request message
  size) in quick succession". Smells: "Atomicity and consistency management
  issues", "High latency/poor response time".
- **Mechanics.** "Define a Request Bundle as a data container that assembles
  multiple independent requests in a single request message." It is applied in
  place (a breaking change) or to a copied operation.
- **Inverse.** Stated as absent: the catalogue features no Unbundle Requests
  refactoring. Merge Operations prepares it.
- **Trade-offs.**
  - "Do the performance gains justify the extra effort and complexity? Be willing
    to undo if the new design turns out to be difficult to teach and maintain".
  - "If one of the requests in the bundle fails, how should the provider
    respond?"
  - Retrying a whole bundle "can lead to unintended consequences, such as
    duplicate processing", which the catalogue mitigates with an idempotent
    receiver. **Inference:** this ties the move to `put-distribution-in-the-interface`.
- **Empty.** Invariant; near miss.
- **Evidence.** A. **Wording.** IRC summarise only.

#### CM-42 Bound the work of each call: paginate a large result

**Specialises `make-each-call-finite`.**

- **Sources.** IRC: Introduce Pagination, also known as "Paginate Responses,
  Slice Response Message" (full).
- **Kinds.** Primary `caller-obligation` (clients report "that processing a large
  amount of data at once is challenging for them"). The existing entry is tagged
  `joint-verification`; admission decides whether this route adds a tag.
- **Before.** "An API operation returns a large sequence of Data Elements."
- **Mechanics.** Choose page, offset, cursor or time-based pagination; add the
  metadata and request parameters; "Provide default values so that existing
  clients will continue to work."
- **After.** "the client indicates the desired amount and position in the
  sequence of data in their request messages"; "More but smaller messages are
  exchanged after the refactoring has been applied."
- **Transition.** Return everything as one page when the request carries no
  pagination metadata. The source says what this variant costs: "While this
  approach is backward-compatible, it does not remove any of the above smells."
- **Trade-offs.**
  - The ordering must be consistent: "Otherwise, clients might receive
    inconsistent or duplicate results across multiple pages."
  - Behind a load balancer, either all page requests reach one instance,
    "effectively making the service stateful", or a cache is needed.
    **Inference:** pagination moves a consistency obligation onto the provider.
    It is a `split-invariant` the move creates.
- **Inverse.** None; Extract Information Holder is the named alternative.
- **Evidence.** A. **Wording.** Summarise only.

#### CM-43 Link to related data instead of embedding it, and its inverse, inline it

**New.** IRC names Context Mapper's AR-1 and AR-6 (CM-20) as the model-level
counterparts.

- **Sources.** IRC: Extract Information Holder, also known as "Extract Resource
  Representation, Provide Information Holder Link, Share Load, Split Load" ⇄
  Inline Information Holder, also known as "Inline Resource Representation,
  Embed Entity" (full; stated inverses).
- **Kinds.** Filed here because the pair is one candidate and its inline
  direction is the one a caller meets. Extract: primary `dependency-tangle`, since the first endpoint's
  implementation depends on the stores of the data it embeds, and secondary
  `shared-decision` for data with different lifetimes. Inline: primary
  `caller-obligation`, since clients follow links and resolve foreign keys, and
  secondary `over-split`. **Inference;** the source's smells are "Data lifetime
  mismatches", "God endpoint" and "Overfetching" against "Leaky encapsulation"
  and "Underfetching".
- **Before.** Extract: "An API operation returns multiple related, possibly
  deeply nested data structures to provide clients with a rich dataset in a
  single response." Inline: a relational database "exposed via an API with an
  endpoint for each table" leaves clients to resolve the relationships.
- **After.** Extract: "the first resource now accesses fewer repositories to
  assemble the response message." Inline: "After the refactoring, the linked
  information is included in the initial response, saving the client an
  additional request."
- **Inverse.** "The inverse API refactoring is Inline Information Holder." and
  "Extract Information Holder inverses this refactoring."
- **Transition.** Extract: mark the embedded entity deprecated and remove it at
  an announced time, under a limited lifetime guarantee. Inline: keep the link
  so "old clients can still follow the link".
- **Trade-offs.** Extract: "If most or all client calls follow the given Linked
  Information Holder, consider embedding the target element in the original
  representation again". Inline: "The referenced information holder should be
  part of the same API endpoint. Otherwise, performing the refactoring might
  introduce undesired dependencies between backend services."
- **Empty.** Invariant; near miss.
- **Evidence.** A. **Wording.** Summarise only.

#### CM-44 Move the enforcement of a cross-unit rule to the party with authority over it

**Specialises `assign-obligation-to-its-authority`.** The database moves shift
a rule between the clients and the store; FOW's pair shifts a statement between
the callers and the callee.

- **Sources.**
  - DBR: Add Foreign Key Constraint ⇄ Drop Foreign Key Constraint; Introduce
    Column Constraint ⇄ Drop Column Constraint; Make Column Non Nullable ⇄ Drop
    Non Nullable; Introduce Default Value ⇄ Drop Default Value; Add Trigger for
    Calculated Column; Introduce Cascading Delete; Introduce Trigger for History
    (intents and diagrams; summary).
  - FOW: Move Statements into Function ⇄ Move Statements to Callers (cards,
    "inverse of" on both; summary).
  - FOW (web edition only): Replace Exception with Precheck, alias "Replace
    Exception with Test", which moves the check to the caller (card; 1st-ed.
    summary).
- **Kinds.** Primary `caller-obligation`; secondary `split-invariant`.
- **Before.** DBR Add Foreign Key Constraint: "Add a foreign key constraint to an
  existing table to enforce a relationship to another table." FOW (Precheck),
  1st-ed. summary: "You are throwing an exception on a condition the caller
  could have checked first."
- **After.** Each DBR move changes who keeps the rule: clients no longer delete
  children once the database cascades (Introduce Cascading Delete), and no longer
  write history rows once a trigger does (Introduce Trigger for History).
- **Inverse.** The DBR pairs are opposite intents, not stated inverses. FOW's
  pair is stated.
- **Transition.** EMPTY: the site's diagrams for these entries show no
  transition band.
- **Note.** Ambler reclassified the constraint and default entries as "data
  repairs" in 2023 because they can change data semantics (agiledata.org).
- **Empty.** Trade-offs; invariant.
- **Evidence.** A.

#### CM-45 Define the special case as a normal object

**Specialises `define-errors-out-of-existence`.** FEA's Pass Null is the
test-only contrast.

- **Sources.** OORP: Introduce Null Object (Transform, L762–880; full). FOW:
  Introduce Special Case, alias "Introduce Null Object" (card; ch. 3 Temporary
  Field; summary). RTP: Introduce Null Object (online; summary).
- **Kinds.** `caller-obligation`.
- **Before.** OORP: "Client methods are always testing that certain values are
  not null before actually invoking their methods." (L773).
- **Mechanics.** OORP: "encapsulate the null behavior as a separate provider
  class so that the client class does not have to perform a null test." (L786).
- **After.** OORP: "The client code is much simpler after applying the pattern."
  (L827).
- **Trade-offs.** OORP: "Multiple clients may not agree on the reasonable
  default behavior of the Null Object. In this case, multiple Null Object classes
  may need to be defined." (L841). Keep the tests "If clients do not agree on a
  common interface." (L847).
- **Invariant.** OORP: "the interface of the provider does not have to be
  modified." (L829).
- **Empty.** Inverse; transition.
- **Evidence.** A.

#### CM-46 Carry the guarantee in a value type

**Duplicates `carry-the-guarantee-in-the-value`** and the "value object" alias
of `stop-exposing-a-mutable-representation`.

- **Sources.** FOW: Replace Primitive with Object, aliases "Replace Data Value
  with Object • Replace Type Code with Class" (card; ch. 3 Primitive Obsession;
  summary). DDR: Replace Primitive with Value Object (full). RTP: Replace Type
  Code with Class (online; summary).
- **Kinds.** `caller-obligation`.
- **Before.** FOW: "We find many programmers are curiously reluctant to create
  their own fundamental types which are useful for their domain—such as money,
  coordinates, or ranges." (ch. 3). DDR: "Many systems excessively use primitive
  types to express value-like domain concepts."
- **Mechanics.** DDR: "Make sure the class is both identity-less and immutable."
  Then use it in place of the primitive, step by step, and move validation and
  arithmetic into it.
- **Transition.** "Stepwise use the new value class where sofar a primitive type
  was used." (DDR; the source's spelling).
- **Empty.** Inverse; trade-offs.
- **Evidence.** A.

#### CM-47 Separate the query from the modifier

**Duplicates `separate-query-from-modifier`.**

- **Sources.** FOW: Separate Query from Modifier (card; ch. 3 Mutable Data;
  bliki CommandQuerySeparation; summary). FEA: Command/Query Separation (ch. 10,
  from the index; name).
- **Before.** FOW: "In APIs, use Separate Query from Modifier (306) to ensure
  callers don’t need to call code that has side effects unless they really need
  to." (ch. 3).
- **Trade-offs.** FOW bliki: "Popping a stack is a good example of a query that
  modifies state." It ends: "I'm prepared to break it to get my pop."
- **Evidence.** A.

#### CM-48 Stop exposing mutable state: encapsulate collections, remove setters

**Duplicates `stop-exposing-a-mutable-representation`.**

- **Sources.** FOW: Encapsulate Collection; Remove Setting Method (cards; ch. 3;
  summary); Hide Method (1st ed. p. 303; summary). DDR: Remove Setter; Replace
  Setter (full).
- **Kinds.** Primary `caller-obligation`; secondary `split-invariant`: DDR
  argues that anaemic entities "cannot ensure their consistency since they don’t
  encapsulate their data but expose it openly." (Heal Entity Anemia).
- **Before.** FOW: "We like to use Remove Setting Method (331) as soon as we
  can—sometimes, just trying to find clients of a setter helps spot
  opportunities to reduce the scope of a variable." (ch. 3).
- **Mechanics.** DDR Replace Setter: "Model with your domain experts the
  corresponding business process to find out what the right name for the new
  method will be." Then replace setter calls step by step and remove the
  setter.
- **Trade-offs.** DDR: "Warning: you may not find all calls with static code
  analysis, as many frameworks rely on getters and setters to work their dynamic
  magic."
- **Evidence.** A.

#### CM-49 State each operation's pre- and postconditions

**Duplicates `state-pre-and-postconditions`.**

- **Sources.** DDR: Introduce Contract (full). FOW: Introduce Assertion (card;
  ch. 3; summary).
- **Mechanics.** DDR: document pre- and postconditions and invariants, give each
  condition a named predicate method, and "Expose the predicate method by giving
  it the same visibility as the changed method."
- **Trade-offs.** DDR: "Unfortunately, most programming languages support only a
  poor man’s DbC with assertions."
- **Evidence.** A.

### 3.6 `dependency-tangle`

#### CM-50 Break a cycle by moving the coupling up or the shared part down

**Duplicates `move-responsibility-to-break-a-cycle`**, whose aliases already
include "extract what both depend on" (demotion). Escalation, the upward
direction, is not yet named in the entry.

- **Sources.** LAK: Escalation; Demotion (CppCon 2016 slides 107–166 and summary
  slide 535; vol. I §2.4 sample and §3.5.2–3.5.3 headings; summary). OORP: Learn
  from the Past's known use, which found in version history that a maintainer
  "was moving these methods to break circular dependencies and was in fact
  introducing a layer." (DetailedModel L632).
- **Kinds.** `dependency-tangle`.
- **Before.** Two peer components depend on each other: Lakos's example gives
  Rect and Box each a converting constructor from the other. "Note that
  Lakos'96 described 9 different ways to untangle cyclic physical dependencies"
  (slide 106).
- **Mechanics.** "Escalation – Moving mutually dependent functionality higher in
  the physical hierarchy." and "Demotion – Moving common functionality lower in
  the physical hierarchy." (slide 535).
- **After.** Escalation: a new utility component above both peers holds the
  conversions. Demotion: the shared information moves into a component both
  depend on, and the back-pointer to the owner disappears.
- **Inverse.** None named; the two are paired definitions in opposite
  directions.
- **Trade-offs.** Vol. I prefers escalating to a separate utility over choosing
  one peer to hold the co-dependent operator: "[Suboptimal] Arbitrarily choose
  one of the components to be at a higher-level and place the free operator
  there ... (thus introducing additional physical dependency for one of the
  components)" (§2.4).
- **Empty.** Transition; invariant; near miss.
- **Evidence.** A. **Wording.** Slides adaptable with attribution.

#### CM-51 Refer to a peer by name or identifier only

**Specialises `hold-an-identity-and-resolve-it-explicitly`.**

- **Sources.** LAK: Opaque Pointers; Dumb Data (CppCon 2016 slides 167–218;
  summary).
- **Kinds.** Primary `dependency-tangle`; secondary `split-invariant` (the
  resolver owns the peers).
- **Mechanics.** "Opaque Pointers – Having an object use another in name only."
  "Dumb Data – Using data that indicates a dependency on a peer object, but only
  in the context of a separate, higher-level object." (slide 535).
- **After.** The lower object no longer includes or calls the higher one; with
  dumb data, a higher-level owner resolves identifiers.
- **Trade-offs.** Shown only by example: navigation moves to clients above both
  objects, and client functions gain the resolving context, from `double
  firstEdgeWeight(const Node *node)` to `double firstEdgeWeight(const Graph& g,
  const Node *node)` (slides 213–217).
- **Empty.** Inverse; transition; invariant.
- **Evidence.** A.

#### CM-52 Turn a mutual dependency into a one-way dependency

**New.** It relates to `invert-a-dependency` and `move-responsibility-to-break-a-cycle`,
but the sources state it at the level of a relationship between two teams'
contexts, or between two classes.

- **Sources.** CM: AR-9 Suspend Partnership, with three modes; AR-10 Change
  Shared Kernel to Partnership ⇄ AR-11 Change Partnership to Shared Kernel (AR
  pages; Kapferer 2020 thesis; code; full). FOW 1st ed.: Change Bidirectional
  Association to Unidirectional ⇄ Change Unidirectional Association to
  Bidirectional (one-line summaries; 1st-ed. ch. 3).
- **Kinds.** Primary `dependency-tangle`; secondary `step-coordination`, since a
  partnership needs coordinated releases.
- **Before.** AR-9: "this requires a lot of coordination and communication
  between the teams and in some situations it might be beneficial to suspend
  such a partnership in order to increase team autonomy." FOW 1st ed.: "You have
  a two-way association but one class no longer needs features from the
  other."
- **Mechanics.** AR-9's modes: merge the two contexts (CM-70); extract a new
  context for the commonalities with two upstream-downstream relationships; or
  replace the partnership with one upstream-downstream relationship, for which
  "All parts which both contexts depend on are moved to the leading context.
  Thus, the dependency becomes unidirectional."
- **Discrepancy.** For the third mode, Context Mapper's code only replaces the
  relationship; the move of the shared parts that the page describes is not
  automated (pass reading of the code).
- **Inverse.** For the second mode, the thesis names an unimplemented inverse,
  "Inline Bounded Context to Partnership". AR-10 and AR-11 invert each other
  and change only the relationship's type: "interchangeable without impacts to
  the structure of the decomposition." FOW's pair is opposite by name.
- **Trade-offs.** Thesis, on the third mode: "Note that this option may move
  responsibilities and reduce the influence of the new downstream team."
- **Empty.** Transition; invariant beyond model validity.
- **Evidence.** A.

#### CM-53 Invert a dependency onto an abstraction the user owns

**Duplicates `invert-a-dependency`.** The sources add flavours, a registration
variant and an insulation reading.

- **Sources.**
  - LAK: Callbacks, in five flavours (data, function, functor, protocol,
    concept); Pure Abstract Interface, or protocol class (CppCon 2016 slides
    273–366, 577–585; summary).
  - DDR: Split Repository into Interface and Implementation, whose commented
    alias is "Apply DIP" (full).
  - FOW 1st ed.: Extract Interface (p. 341; one-line summary and ch. 3).
  - FEA: Extract Interface; Extract Implementer; Adapt Parameter (ch. 25, from
    the contents and index; the 2002 paper; summary).
  - OORP: Transform Conditionals into Registration (L883–1169; full; see
    CM-06).
  - ART: Introduce dependency injection to improve maintainability and
    testability (ar/27; full).
- **Kinds.** `dependency-tangle`.
- **Before.** DDR: "Database access is a technical detail that the domain layer
  should have no knowledge of." FOW 1st ed.: "Several clients use the same subset
  of a class's interface, or two classes have part of their interfaces in
  common." Its ch. 3 advice for a large class: "A useful trick is to determine
  how clients use the class and to use Extract Interface (341) for each of these
  uses."
- **Mechanics.** LAK: "Callbacks – Client-supplied functions/data that enable
  lower-level subsystems to perform specific tasks in a more global context."
  DDR: "Only the configuration of the dependency injection is allowed to know
  the repository implementation." FEA 2002: "Fortunately, you can easily sever
  the connection between any two objects. This is known as dependency
  inversion".
- **After.** LAK, protocol class: "Absolutely No Compile- or static Link-Time
  Dependencies" between client and implementation (slide 580).
- **Inverse.** LAK: the data callback is "Effectively Demotion" (slide 274),
  that is, CM-50.
- **Trade-offs.** OORP, registration: "You have to define two new classes, one
  for the object representing tool representation (plugin) and one for the
  object managing the registered tools (plugin manager)." (L1112).
- **Empty.** Transition; near miss.
- **Evidence.** A.

#### CM-54 Move independently testable sub-behaviour into lower levels

**Specialises `slice-into-levels`** (alias "sandwiching").

- **Sources.** LAK: Factoring (CppCon 2016 slides 398–422; vol. I §3.5.9
  heading; summary).
- **Kinds.** Primary `dependency-tangle`; secondary `joint-verification`, since
  the factored parts become separately testable.
- **Mechanics.** "Factoring – Moving independently testable sub-behavior out of
  the implementation of a complex component involved in excessive physical
  coupling." (slide 535). Private methods of the component become public
  methods of lower-level implementation components.
- **Invariant.** The client-facing component keeps its interface (the pass's
  reading of the example).
- **Empty.** Trade-offs; inverse; transition.
- **Evidence.** A.

#### CM-55 Duplicate a small piece to cut a dependency

**New.** It conflicts in direction with CM-04 (unify or factor out), and it
agrees with `inline-a-wrong-abstraction-into-its-callers` that duplication can
be cheaper than coupling.

- **Sources.** LAK: Redundancy (CppCon 2016 slides 219–272; vol. I §3.5.6
  heading; summary).
- **Kinds.** `dependency-tangle`.
- **Before.** A component needs a tiny piece of functionality, such as a
  leap-year test, that lives in a larger or higher component.
- **Mechanics.** "Redundancy – Deliberately avoiding reuse by repeating a small
  amount of code or data to avoid coupling." (slide 219). "Only the tiny subset
  needed for local use is replicated." (slide 264).
- **Trade-offs.** "A little redundancy may be best!" (slide 270). **Inference:**
  the entry must bound the duplicated piece and say what happens when it
  changes; the slides do not.
- **Inverse.** The implied competitor is reuse by dependency (slide 256).
- **Empty.** Transition; invariant; the change-coupling risk of the copy.
- **Evidence.** A.

#### CM-56 Make a hidden input an explicit parameter

**Duplicates `make-inputs-explicit`.** Several catalogues give the move for
globals, singletons and closures.

- **Sources.**
  - FEA: Parameterize Constructor; Parameterize Method (ch. 25, from the
    contents and index; summary).
  - RTP: Inline Singleton ⇄ Limit Instantiation with Singleton (online;
    summary; the source names the pair "away from" and "to" the pattern).
  - FOW: Replace Query with Parameter ⇄ Replace Parameter with Query (cards;
    summary). Old web list: Replace Static Variable with Parameter, by Marian
    Vittek (one-line intent).
  - HARE: Widen definition scope with compensation, λ-lifting (full).
  - TF: Explicit Parameters (paid; preview only); "Global <-> local state"
    (draft list; name).
- **Kinds.** `dependency-tangle`.
- **Before.** Old web list: "A function depending on a static variable needs to
  be reused in more general context."
- **Mechanics.** HARE: "compensate for any free variables unbound at the outer
  scope by making them parameters of the lifted definition."
- **Inverse.** FOW: Replace Parameter with Query, which moves the obtaining back
  into the callee; RTP: Limit Instantiation with Singleton.
- **Preconditions.** HARE's are formal, e.g. "Free variables converted to
  arguments must not be used polymorphically", with "Static scope analysis; call
  graph; type checking; module analysis." as the analysis required.
- **Empty.** Transition; trade-offs outside HARE.
- **Evidence.** A; HARE's conditions are stated per direction.

#### CM-57 Break a dependency to create a test seam

**New, as an enabling move.** No entry holds it. Its families approach CM-53
and CM-56, but the sources give it a purpose of its own: to get the code under
test before changing it.

- **Sources.** FEA: the 24 techniques of ch. 25, the seam model of ch. 4, and
  the 2002 paper's external and internal dependency breaking (chapters 1 and 4,
  the contents, the index and the 2002 paper; the technique text is **not
  read**).
- **Kinds.** Primary `dependency-tangle`: a hidden or constructed dependency
  prevents a test boundary. Secondary `logic-effects`.
- **Before.** "The refactorings in Dependency-Breaking Techniques are special in
  that they are meant to be done without tests, in the service of putting tests
  in place." (Introduction). "One of the biggest challenges in getting legacy
  code under test is breaking dependencies." (ch. 4).
- **Mechanics.** Create a seam: "A seam is a place where you can alter behavior
  in your program without editing in that place." Each seam has an enabling
  point, "a place where you can make the decision to use one behavior or
  another." (ch. 4). The families, by the seam they create (the grouping is this
  register's):
  - through a parameter: Parameterize Constructor, Parameterize Method, Adapt
    Parameter, Extract Interface, Extract Implementer, Introduce Instance
    Delegator (toward CM-53 and CM-56);
  - through an override: Subclass and Override Method, Extract and Override Call,
    Extract and Override Factory Method, Extract and Override Getter, Replace
    Global Reference with Getter;
  - by weakening a global or lifetime promise: Encapsulate Global References,
    Introduce Static Setter, Supersede Instance Variable;
  - by restructuring the class: Break Out Method Object, Expose Static Method,
    Primitivize Parameter, Pull Up Feature, Push Down Dependency;
  - outside the program text, screened in §5: Link Substitution, Definition
    Completion, Replace Function with Function Pointer, Template Redefinition,
    Text Redefinition.
- **Trade-offs.**
  - "In general, object seams are the best choice in object-oriented languages.
    Preprocessing seams and link seams can be useful at times but they are not as
    explicit as object seams." and "I like to reserve preprocessing seams and link
    seams for cases where dependencies are pervasive and there are no better
    alternatives." (ch. 4).
  - "in particularly nasty legacy code, often the best approach is to do what you
    can to modify the code as little as possible when you are getting tests in
    place." (ch. 4).
  - Later: "You may not be able to avoid hacks when first getting a system under
    test, but you are better off when you eventually refactor to make your test
    seams explicit" and "Favor explicit factoring for testing" (2009 slides).
- **Transition.** Many techniques are temporary steps toward a later
  restructuring; the open material says so only at the level of the whole
  catalogue (2009 slides above). The per-technique statements are in the
  excluded excerpts, so this field is empty per technique.
- **Rule.** "Never Hide a TUF within a TUC": a test-unfriendly feature ("File IO,
  database access, long computation, message sink to external lib, etc") inside
  a test-unfriendly construct ("Static method, non-virtual function,
  constructor, static initializer blocks, new expressions, singletons, special
  generics cases") (2009 slides). **Inference:** this is a design rule for
  `logic-effects`, close to `purposeful-ports`.
- **Invariant.** "Adding features, refactoring, and optimizing all hold existing
  functionality invariant." (ch. 1).
- **Empty.** Every technique's preconditions, steps and pitfalls in Feathers's
  own words (book only).
- **Evidence.** A: "The techniques I describe are ones that I've discovered and
  learned with coworkers and clients over the course of years" (Preface).

#### CM-58 Replace inheritance with delegation, and its inverse

**New.** No entry holds it. OPD's precondition ties it to
`make-ownership-exclusive`.

- **Sources.** OPD: Capturing aggregations and reusable components (ch. 8;
  full). FOW: Replace Superclass with Delegate, alias "Replace Inheritance with
  Delegation"; Replace Subclass with Delegate (cards; ch. 3 Insider Trading,
  Refused Bequest; summary); Replace Delegation with Inheritance (1st ed.
  p. 355; one-line summary). TF: "Flag field <-> delegate" (draft list; name).
- **Kinds.** `dependency-tangle`: a subclass depends on its parent's internals.
- **Before.** FOW: "Inheritance can often lead to collusion. Subclasses are
  always going to know more about their parents than their parents would like
  them to know." (ch. 3 Insider Trading). FOW 1st ed.: "A subclass uses only part
  of a superclasses interface or does not want to inherit data." OPD: "Whole-part
  relationships among objects are sometimes not obvious until implementation is
  underway." (§3.4).
- **Mechanics.** OPD: "All behavior inherited by the subclass/client from its
  superclass before the refactoring will be delegated to a new component, which
  is an instance of the old superclass." (§8.9).
- **Preconditions.** OPD: "In order for refactorings involving aggregates and
  their components to be behavior preserving, each component must be exclusive
  to one aggregate object." (§3.4.2), plus visibility conditions on the moved
  members (§8.9).
- **After.** OPD: "Before the refactoring, the services were inherited by the
  InodeSystem class; later, they were provided by its components." (§3.4.3).
- **Inverse.** FOW 1st ed., Replace Delegation with Inheritance: "You're using
  delegation and are often writing many simple delegations for the entire
  interface."
- **Transition.** OPD: "During refactoring, the new members of the component
  class are added before the old members are deleted from the aggregate class."
  (§8.5).
- **Trade-offs.** OPD: checks are needed that type requirements still hold, and
  "Previously inherited behavior may need to be copied into one of the classes."
  (§3.4.3).
- **Evidence.** OPD: T-style preconditions and a preservation argument; the
  examples are real framework changes (§3.1). FOW: A.

#### CM-59 Restrict dependencies to declared paths, and its inverse, relax them

**New.** It relates to `slice-into-levels` and to
`collapse-layers-in-the-implementation` (alias "collapse layers").

- **Sources.** SEI: Restrict Communication Paths (§6.3.4; full; defined as "A
  special case of using an intermediary"). SAIP: Restrict Dependencies
  (3rd-ed. slides; summary). ZIM: Split Layer, also known as Move Components to
  New Layer, and Add Layer ⇄ Join Adjacent Layers, also known as Collapse Layers
  (2015 table; OOP 2014 slides; name).
- **Kinds.** `dependency-tangle`.
- **Mechanics.** SEI: "remove a dependency caused by communication needs and
  then funnel this communication through an intermediary." SAIP: the tactic
  "restricts the modules which a given module interacts with or depends on."
- **After.** SEI's Layers illustration: "The possible communication paths are
  reduced to the number of layers minus one." (§8.3).
- **Inverse.** SEI: the relaxed layered system "is achieved by removing the
  Restrict Communication Paths tactic (i.e., removing an intermediary)", and
  "Removal of this tactic increases the coupling between layer N and layers N-2
  and below." (§8.4).
- **Empty.** Transition; costs (the report excludes them by design); near miss.
- **Evidence.** A.

#### CM-03 Hide a delegate, and its inverse, remove the middle man

**New for the hiding direction; the inverse duplicates an alias.**
`merge-units-that-change-together` already carries "remove middle man" as an
alias. No entry holds Hide Delegate or OORP's Eliminate Navigation Code.

- **Sources.** FOW: Hide Delegate ⇄ Remove Middle Man (cards, "inverse of" on
  both; ch. 3 Message Chains, Middle Man; summary). OORP: Eliminate Navigation
  Code, also known as the Law of Demeter (Redistribute, L374–658; full).
- **Kinds.** Primary `dependency-tangle`: an indirect client depends on the
  structure behind its provider. Secondary `shared-decision`.
- **Before.** FOW: "Navigating this way means the client is coupled to the
  structure of the navigation. Any change to the intermediate relationships
  causes the client to have to change." (ch. 3 Message Chains). OORP: "Changes
  in the interfaces of a class will affect not only direct clients, but also all
  the indirect clients that navigate to reach it." (L387).
- **Mechanics.** OORP applies Move Behavior Close to Data (CM-02) one level of
  navigation at a time, with the regression tests run after each level (L508,
  L511). FOW's 1st-edition summary: "Create methods on the server to hide the
  delegate."
- **After.** OORP: "Chains of dependencies between classes are eliminated, so
  changes in classes at the lowest level will impact fewer clients." (L524).
- **Inverse.** FOW: Remove Middle Man, "inverse of Hide Delegate". Its
  before-condition: "You look at a class’s interface and find half the methods
  are delegating to this other class." (ch. 3 Middle Man).
- **Transition.** EMPTY beyond OORP's level-by-level iteration.
- **Trade-offs.**
  - FOW: "In principle, you can do this to every object in the chain, but doing
    this often turns every intermediate object into a middle man. Often, a
    better alternative is to see what the resulting object is used for." (ch. 3
    Message Chains).
  - OORP warns against client-level accessors that only relay a provider's
    attributes (L517), and notes that systematic application can produce large
    interfaces (L532).
  - OORP: navigation code may be the best solution "when objects are
    graphically presented or mapped to a database." (L543).
- **Invariant.** Behaviour; OORP's regression tests "should run" after each
  level (L511).
- **Empty.** Near miss; check.
- **Evidence.** A. Worked examples in both.

#### CM-14 Translate at the boundary with a wrapper that presents the right interface

**Specialises `purposeful-ports`**, where the far side is a legacy or
unmodifiable component rather than an effect. It relates to
`contain-compatibility-at-a-boundary`, which keeps an old contract alive; this
move gives new clients a new one.

- **Sources.**
  - SEI: Use a Wrapper (§6.3.2; full).
  - OORP: Present the Right Interface, also known as Semantic Wrapper and
    Sweeping it Under the Rug (Migration, L703–775; full).
  - RTP: Unify Interfaces with Adapter; Extract Adapter (online; summary).
  - FEA: Skin and Wrap the API ⇄ Responsibility-Based Extraction (ch. 15, from
    the index; the when-to-use lists are in the excluded excerpts, so the
    fields are empty here).
  - FOW 1st ed.: Introduce Foreign Method; Introduce Local Extension (one-line
    summaries).
  - BC: Porting, "Makes a module compatible with two or more systems" (01-075
    Table 1). Its steps, **secondary** (Gamba & Fusari §4.7), link the portable
    module to each host "through the creation of specific translator modules".
- **Kinds.** Primary `dependency-tangle`: the unit, or its new clients, are
  bound to an interface they cannot change. Secondary `transition-obstacle`
  (OORP).
- **Before.**
  - OORP: "Implementing new components directly in terms of legacy components
    will bias the target towards the legacy architecture and design." (L720).
  - FOW 1st ed.: "A server class you are using needs an additional method, but
    you can't modify the class."
- **Mechanics.** OORP: "Identify the abstractions that you want to have in the
  new system, and wrap up the old software to emulate the new abstractions."
  (L731). SEI: "It is an interface for a module that transforms the data or
  control information for the module."
- **After.** OORP: "It is easier to wean the target system from legacy services
  if they can use appropriate abstractions from the start." (L742).
- **Inverse.** None named. OORP distinguishes it from Adapter: an adapter
  adapts an interface to one clients already expect, while this move introduces
  a new, more suitable interface (L770).
- **Transition.** The wrapper stands between target and legacy during
  migration (OORP L347).
- **Trade-offs.**
  - SEI: "The cost of changing the wrapper is assumed to be less than the cost of
    changing A. If it's not, the addition of a wrapper makes no sense."
  - OORP: "The new interface may not be stable, so developers may be reluctant to
    use it." (L750); "It can be hard to resist the temptation to simply wrap the
    procedural abstractions as utility classes." (L756).
  - OORP names Split Up God Class (CM-01) as the competing move when the wrapped
    component itself must change often (Redistribute L814).
- **Evidence.** A. OORP's known use is O'Callaghan's ADAPTOR pattern language
  (L762).
- **Empty.** Invariant; near miss.

#### CM-23 Give peer objects a higher-level owner that coordinates them

**New.** It relates to `one-owner-for-cleanup` and `make-ownership-exclusive`.

- **Sources.** LAK: Manager Class (CppCon 2016 slides 367–397; vol. I §3.5.8
  heading; summary).
- **Kinds.** Primary `dependency-tangle`: peers that own or coordinate each
  other depend on each other. Secondary `split-invariant`.
- **Mechanics.** "Manager Class – Establishing a class that owns and coordinates
  lower-level objects." (slide 535). The examples move ownership of list links
  and of graph nodes and edges into a List and a Graph.
- **After.** The peers sit one level below the owner, with no dependency between
  them (slide 389 diagram).
- **Empty.** Trade-offs; inverse; transition; invariant.
- **Evidence.** A. **Wording.** Slides adaptable with attribution.

### 3.7 `implicit-composition`

#### CM-60 Tighten or loosen a synchronisation between concepts

**New.** It relates to `connect-concepts-by-synchronisations`, which introduces
explicit synchronisations; this dual pair changes how strong an existing one
is. **Inference:** where the synchronisation is visible to users, the move
changes a published behaviour, so admission owes the requirement conditional
field.

- **Sources.** JAC: Tighten ⇄ Loosen (§3.3, §4.5, §4.6, §5.3, §5.4; blog;
  slides; full).
- **Kinds.** Primary `implicit-composition`. Secondary `requirement-coupling`
  (the degree of automation users are promised).
- **Before.** Tighten: concepts used together but coordinated by hand; in the
  Zoom example, "Unfortunately, people often forget to lower their hands" (§5.4).
  Loosen: "Obviously, the two concepts need to work in concert together, but in
  practice the synchronization has sometimes been too tight." (§5.3).
- **Mechanics.** "Tighten increases the synchronization between concepts; loosen
  weakens it." (blog). Loosening may give each concept its own copy of formerly
  shared state: "each concept has its own point, so that focus and exposure can
  be sam- pled independently." (§4.6; the paper's line break).
- **Inverse.** Each is the other's dual (§3.3).
- **Trade-offs.** "The tighten/loosen pair (Fig. 6) trade off automation and
  control." (§3.3). "With tight synchronization, the user does less but also has
  fewer options." (blog). Jackson's Hugo example shows a tightened
  synchronisation that, used carelessly, publishes a file and the files it
  references at different times (§4.5).
- **Invariant.** "Synchronization can never make a concept do an action it would
  not otherwise allow, and can therefore only restrict which actions happen."
  (§2.2).
- **Pitfall.** "The distinctions between the moves are not always as clear as
  they might be." (§6). The Keynote history is a split in the paper (§4.1) and a
  loosening in the 2024 workshop slides.
- **Empty.** Transition; near miss.
- **Evidence.** A: worked examples from familiar products.

#### CM-61 Lift a per-object mapping out of a concept into configuration

**New.**

- **Sources.** JAC: Lifting ("Concept Configuration", draft post, 2024; full).
- **Kinds.** Primary `implicit-composition`: an association that belongs to how
  two concepts are configured together is held inside one of them. The
  precondition involves `split-invariant`.
- **Before.** "Whenever a concept state includes relational mappings, we can
  consider moving a mapping outside the concept into application configuration
  state."
- **After.** "The importance of lifting is that it simplifies a concept by
  reducing its scope."
- **Precondition.** "Invariants prevent lifting." The combined remedy when one
  does: "separate out the link assignment functionality in a separate concept,
  and then lift the meeting concept."
- **Trade-offs.** Lifting a concept whose invariant spans instances would mean
  "maintaining this invariant in the synchronizations, violating the concept
  design principle that all significant functionality is held inside concepts."
- **Empty.** Inverse (the source names the unlifted form, not a move back);
  transition.
- **Evidence.** A. The source is a draft.

#### CM-62 Insert an intermediary between two parties

**Duplicates `insert-an-intermediary`** (aliases "message queue", "mediator",
"observer", "publish-subscribe"). The sources add the removal as the inverse and
several costs.

- **Sources.**
  - SEI: Use an Intermediary (§6.3.4; full), with the pattern variants that
    remove it (§8–15). SAIP: Use an Intermediary (summary).
  - DDR: Replace Method Call with Domain Event (full).
  - RTP: Replace Hard-Coded Notifications with Observer (online; summary).
  - ART: Centralize message routing and transformation to increase flexibility
    (ar/18; full).
  - ZIM: Split Connector into Component and Connectors, "Re-ify Collaboration"
    (OOP 2014 slides; name).
  - LAK: an adapter that breaks a cyclic link-time dependency between subsystems
    (CppCon 2016 slides 840–841; summary).
  - IRC backlog: Introduce Event Streaming (name).
- **Kinds.** Primary `implicit-composition`; secondary `dependency-tangle`.
- **Before.** DDR: "A method call causes relatively strong coupling. The calling
  object has to know the called object. Also, the communication is synchronous."
- **Mechanics.** SEI: "Create a new responsibility to act as the intermediary,
  and create a new module for it." The intermediary's kind matches the
  dependency: "if A is a data producer and B is a data consumer, a
  Publisher-Subscriber intermediary will remove A's knowledge that B is a
  consumer."
- **After.** SEI: "An intermediary breaks a dependency." DDR: "When an domain
  event is used, the caller doesn’t have to know the called object anymore.
  Instead both sides know the event only."
- **Inverse.** SEI: "The reverse transformation must be used to remove the
  tactic." (§8.4). Its Broker variant "Direct communication" is "a removal of
  one application of the Use an Intermediary tactic" (§11.4).
- **Trade-offs.** SEI: "Pipes break some, but not all, dependencies between
  adjacent filters" (§9.3). ART: "Centralized integration component (broker) is
  overloaded with rich business logic" and "Avoid to implement your own message
  broker."; "This requires a change in all involved parties."
- **Empty.** Transition; invariant. DDR does not state the cost of changing a
  synchronous command into an asynchronous notification.
- **Evidence.** A.

### 3.8 `requirement-coupling`

#### CM-65 Relax a lifetime or consistency promise

**Specialises `weaken-an-over-specified-promise`.** Its dual is CM-90's
tightening. It is a requirement move: the published promise changes.

- **Sources.** IRC: Relax Evolution Strategy (full). ZIM: "BASEify" (remove
  ACID) (SummerSOC Table 6; name).
- **Kinds.** `requirement-coupling`.
- **Before.** "Apply this refactoring when existing clients complain, for
  instance about the slow speed of API innovations." Smells include "API version
  sprawl" and "Feature/release inertia a.k.a. stale roadmap".
- **Mechanics.** Transitions between evolution patterns, e.g. from Two in
  Production to a Limited Lifetime Guarantee. "Relaxing guarantees might be more
  subtle than tightening them. Therefore, fewer transitions make sense".
- **Inverse.** "This refactoring is the opposite of Tighten Evolution Strategy."
- **Invariant.** "Both these actions do not change the API structure, but its
  developmental qualities and support properties."
- **Transition.** "this refactoring is best applied when planning and releasing a
  new major version". A version mediator (CM-81) serves clients who cannot
  migrate.
- **Trade-offs.** "Not having to maintain different versions in parallel makes
  the provider team more flexible, but limits the options client developers
  have."; "reducing these guarantees for the current version may not be
  feasible without risking contractual or trust issues".
- **Evidence.** A. **Wording.** Summarise only.

#### CM-66 Change the deletion promise: soft delete and hard delete

**New.** A requirement pair: readers' view of deleted rows changes.

- **Sources.** DBR: Introduce Soft Delete ⇄ Introduce Hard Delete (intents and
  diagrams; summary). The two intents define each other, the only mutual
  definition in the DBR catalogue.
- **Kinds.** `requirement-coupling`.
- **Mechanics.** Soft: "Introduce a flag to an existing table which indicates
  that a row has been deleted (this is called a soft/logical delete) instead of
  actually deleting the row (a hard delete)." Hard: remove the flag column and
  delete the rows.
- **Transition.** The hard-delete diagram deprecates the flag and a soft-delete
  trigger with a drop date; the soft-delete diagram gives the new flag an
  effective date.
- **Empty.** Before-condition; trade-offs; who must now filter deleted rows.
  **Inference:** every reader must filter once rows are only flagged, which is a
  new caller obligation the entry must state.
- **Evidence.** A.

### 3.9 `over-split`

#### CM-70 Merge units that change together

**Duplicates `merge-units-that-change-together`** (aliases include "inline
class", "collapse hierarchy", "remove middle man", "one pile"). Most catalogues
here carry the merge as the stated inverse of their split (CM-01).

- **Sources.**
  - JAC: Merge (§3.1, §4.2; full).
  - SEI: Maintain Semantic Coherence, which splits two responsibilities and
    collocates the parts an expected change touches (§6.2.1; full). SAIP:
    Redistribute Responsibilities (Cervantes & Kazman 2024; summary).
  - CM: AR-7 Merge Bounded Contexts (full). ZIM: Merge Components; Merge
    Component Responsibilities (2015 table; name).
  - IRC: Merge Endpoints (full).
  - DBR: Merge Tables (intent and diagram; summary).
  - FOW: Inline Class; Collapse Hierarchy; Combine Functions into Class (cards;
    ch. 3; summary).
  - TF: One Pile (free 2025 essay and paid preview; summary).
  - HARE: Merging multiple definitions (full). BC: combining two or more
    modules (01-075 fn. 10; name).
- **Kinds.** `over-split`. SEI's fragment form is also `shared-decision`.
- **Before.**
  - CM AR-7: "sometimes a decomposition may be too fine-granular"; "It can be
    applied if two bounded context are tightly coupled and the aggregates somehow
    belong together."
  - IRC Merge Endpoints: "This creates an undesired, rather tight coupling
    between the endpoints." Its smells include "Extreme decomposition".
  - SAIP: "If (related) responsibilities A, A′, and A″ are sprinkled across
    several distinct modules" (Redistribute Responsibilities).
  - TF: "Sometimes you read code that's been split into many tiny pieces but
    split in a way that hinders you from understanding it." (One Pile preview).
- **Mechanics.** IRC: "Move all operations from the source endpoint to the
  target endpoint." TF: "Inline as much of the code you need until it's all in
  one big pile. Tidy from there."
- **After.** CM AR-7: "One bounded context containing all aggregates of the two
  input bounded contexts." JAC: "The merged concept also permits some special
  functionality" (§3.1).
- **Inverse.** CM-01 in every source that names one.
- **Transition.**
  - TF calls One Pile "an interim design": "We have intermixed concerns." "We put
    them all in once place." "Now we can separate them cleanly." ("once" is the
    source's).
  - FOW: inline to pull together poorly separated logic, then extract again;
    "we aren’t afraid of creating something large as an intermediate step to
    reorganization." (ch. 3 Shotgun Surgery).
  - IRC: a redirect stub for the merged endpoint. DBR: synchronisation triggers
    with drop dates.
- **Trade-offs.**
  - JAC: merging trades flexibility for simplicity; the blog's Zoom proposal is
    "arguably a simpler solution, but it eliminates the ability to use muting in
    a more ad hoc way."
  - SEI: the collocation pays only when the untouched portions really are
    unaffected by the change (§6.2.1).
  - IRC: "Do not take this refactoring to the extreme"; differing security
    requirements need "a conscious architectural decision whether to merge or
    not."
  - TF: "Better to wait for that inspiration than jam an abstraction in there
    that only ends up making things worse."
- **Invariant.** IRC: compare the test results "to ensure that clients are
  served in the same way as before (both from a functional and from a
  non-functional point of view)."
- **Note.** Lakos's criteria for putting classes in one component (friendship,
  a cyclic dependency, a single solution, "Flea on an Elephant", slide 71) are
  forces for the merge side; §8 hands them to `catalogue-forces`.
- **Evidence.** A.

#### CM-71 Consolidate deployment units while keeping the logical boundary

**Duplicates `consolidate-deployment-keep-the-logical-boundary`.** Its inverse,
distributing along an existing boundary, is CM-U1.

- **Sources.** ZIM: Merge Deployment Units; Collapse Tiers; Consolidate Nodes
  (2015 table; name). IRC: Distribute Application Frontend, Option E, the return
  to a monolith (full). IRC cites a reverse transformation observed in practice:
  "The service mesh Istio realized the reverse transformation and went from
  microservices to modular monolith" (Split Application Backend Logic).
- **Kinds.** `over-split`.
- **Note.** IRC: "Option E actually is not a full refactoring on its own, but
  merely undoes other options."
- **Empty.** Every field except the inverse relation, for ZIM's names.
- **Evidence.** A; the Istio case is a cited first-hand report (R) in IRC's
  references, not read here.

#### CM-72 Inline a function into its callers

**Duplicates `inline-a-function-into-its-only-caller`.**

- **Sources.** FOW: Inline Function, alias "Inline Method" ⇄ Extract Function
  (cards; ch. 3; ch. 1; summary). HARE: Simple folding and unfolding (full). TF:
  Extract Helper and its inverse (free post: "Don't like my extracted helper
  function? Inline it."; summary).
- **Before.** FOW 1st ed.: "A method's body is just as clear as its name."
- **Transition.** FOW uses it as the last step of a move: "With that done, I use
  Inline Function (115) to call the new function directly" (ch. 1).
- **Evidence.** A.

### 3.10 `joint-verification`

#### CM-75 Consolidate processing onto one thread, and its inverse, introduce concurrency

**Relates to `take-concurrency-out-of-the-verified-scope`.** The sources name
the pair but give no verification rationale: their driver is throughput.

- **Sources.** ZIM: Distribute Processing (Introduce Concurrency) ⇄ Consolidate
  Processing (Remove Concurency) (2015 table; name; "Concurency" is the
  source's spelling). ART: Convert application from single- to multi-threading
  to improve scalability (ar/23; full).
- **Kinds.** `joint-verification`, by inference: the consolidating direction
  removes interleavings from a checked property's scope.
- **Before (introduce).** SummerSOC gloss: "Move from single program execution
  thread to multithreading (e.g., in mid-tier of business application to remove
  architectural smells such as poor throughput, blocking of input channels, and
  frequent timeouts." (the source omits the closing parenthesis).
- **Empty.** Every field for the consolidating direction.
- **Evidence.** A.

### 3.11 `transition-obstacle`

#### CM-80 Keep the old and new forms side by side for a stated window, then remove the old

**Duplicates `expand-migrate-contract`** (alias "parallel change"), and supplies
evidence for `deprecate-with-enforcement`. It is the catalogue-wide transition
device of DBR and appears inside many other sources' entries.

- **Sources.**
  - DBR: the transition period, catalogue-wide (Fowler & Sadalage 2016; the
    Rename Column entry in full; the chapter 3 excerpt; every diagram with a
    drop date; summary and full).
  - OORP: Deprecate Obsolete Interfaces; Distinguish Public from Published
    Interface (Migration, L778–950; full).
  - TF: New Interface, Old Implementation (free draft post; full).
  - OPD: the add-before-delete order inside one refactoring (§8.5; full).
  - FOW: Parallel Change (bliki, by Danilo Sato; context for Change Function
    Declaration and Introduce Parameter Object).
  - IRC: redirect stubs and deprecation in Move Operation, Rename Endpoint and
    Extract Information Holder (full).
- **Kinds.** `transition-obstacle`.
- **Before.** OORP: "Changing a public interface can break many clients."
  (L873). Feasible because "The old and the new interfaces can coexist for a
  period of time." (L883). TF: "So you need to call a routine & the interface
  makes it difficult/complicated/confusing/tedious."
- **Mechanics.**
  - TF: "Implement the interface you wish you could call & call it. Implement the
    new interface by simply calling the old one" and "(you can inline the
    implementation later after migrating all other callers)".
  - DBR: "A transition phase is a period of time when the database supports both
    the old access pattern and the new ones simultaneously. This allows older
    systems time to migrate over to the new structures at their own pace."
    (Fowler & Sadalage 2016). Rename Column adds a synchronisation trigger that
    "must be invoked by any change to the data row."
  - OORP: "Implement the new interface, but ``deprecate'' the old one." (L893;
    the source's TeX quotation marks).
- **After.** DBR ch. 3: "When the transition period has expired, the original
  schema plus any scaffolding code is removed and the database retested."
- **Trade-offs.**
  - OORP: "Clients are free to ignore deprecation." (L928), the gap that
    `deprecate-with-enforcement` closes; "It can be hard to decide when to really
    retire a deprecated component." (L936).
  - OORP: "If you want to keep the interface but change the semantics, you may
    need to introduce a new component and deprecate the old one." (L938).
  - DBR: "Requires capability to schedule, and then execute upon, removal of
    refactoring scaffolding once systems that access the data source are
    updated." (Ambler, agiledata.org §8).
  - DBR: "Not all database refactorings require a transition period." (ch. 3).
    The window "typically" runs "several quarters, if not years" (ch. 3).
  - Rename Column: "The primary trade-off is the cost of refactoring the external
    applications that access the column versus the improved readability and/or
    consistency provided by the new name."
  - OPD states the limit of preservation-at-every-step: "There are cases where
    states of temporary inconsistency might be desirable, for example when
    replacing one algorithm with another." (§11.2).
- **Terminology.** OORP's "published" means unstable and visible only inside a
  subsystem, and its "public" means stable and system-wide (L806). That is the
  reverse of the later usage in which a published interface is one consumed
  outside the team's control. Admission should not merge the terms by spelling.
- **Invariant.** DBR: "retaining both its behavioral and informational
  semantics" (ch. 1).
- **Evidence.** A; DBR adds first-hand practice claims.

#### CM-81 Keep an old contract alive by translating it to the new one

**Duplicates `contain-compatibility-at-a-boundary`** (aliases
"version-change modules", "compatibility shims").

- **Sources.** IRC: Introduce Version Mediator, also known as "Add Compatibility
  Gateway, Add Tolerant Proxy, Support Virtual Version" (full). DDR: the
  connection layer of Implement Bounded Context from Scratch (full). IRC:
  Segregate Commands from Queries, whose transition uses a gateway or mediator
  (full).
- **Kinds.** `transition-obstacle`.
- **Before.** "One of its supported versions will be retired soon, but existing
  clients still use it. One or more breaking changes have been introduced in
  subsequent, active versions."
- **Mechanics.** Add a new endpoint for the new version and turn the old one into
  a mediator with mapping rules for each kind of change (renames, added and
  removed fields, splits, merges), then responses and errors. DDR: "Add a
  connection layer to the monolith that behaves like the interface of the other
  (not yet carved-out) bounded contexts would do."
- **After.** "A rule-based Compatibility Mediator implements the compatibility
  mappings, either as plain code or declaratively, and acts as a gateway
  between" old clients and the new provider.
- **Contraindication.** "analyze whether the roles of an endpoint,
  responsibilities of an operation, and/or semantics of a Data Element change.
  Such changes require more than a rule-based mediator".
- **Transition.** The mediator is temporary: "Do not prolong the lifetime of the
  intermediary/the temporary mediation endpoint; for instance, do not place a
  second gateway in front of the gateway".
- **Trade-offs.** Old clients "might suffer from information loss through this
  filtering"; test "up to four (two times two) cases"; latency rises "as the
  number of request/response messages is doubled".
- **Evidence.** A; the IRC entry cites LinkedIn's marketing APIs as a known
  use.

#### CM-82 Migrate data through a read-through bridge while old and new run together

**Specialises `dual-write-backfill-and-switch`.** It replaces the backfill with
read redirection: new components read unmigrated data through the bridge.

- **Sources.** OORP: Make a Bridge to the New Town, also known as The Bridge to
  the New Town and Keep the Data — Toss the Code (Migration, L608–700; full).
- **Kinds.** `transition-obstacle`.
- **Before.** "How do you incrementally migrate data from a legacy system to its
  replacement while the two systems are running in tandem?" (L616).
- **Mechanics.** "Identify legacy and replacement components that deal with the
  same logical data entities." Then a data bridge "is responsible for
  redirecting \emph{read} requests from the new component to the legacy data
  source, if the data have not already been migrated" (L651; the TeX emphasis is
  the source's). "Adapt the legacy component to redirect \emph{write} requests
  to the new component, so that the new data stay up-to-date." (L653).
- **After.** "When all the data have been transferred, remove the bridge and the
  legacy component." (L655).
- **Trade-offs.** "A data bridge can be tricky to implement correctly if there is
  not a simple mapping between the legacy data and the new data." (L669). "Once
  some of the data has been transferred, it can be hard to go back." (L671). The
  performance overhead "may or may not be acceptable" (L673). Quoting Keller:
  stepwise migration is not common in applications with "a tightly coupled and
  very woven object net" (L679).
- **Evidence.** A; its known uses cite Brodie & Stonebraker and Keller (L686,
  L689), not read here.

#### CM-83 Add new behaviour in a new unit beside code that cannot yet be tested

**Specialises `put-new-work-in-the-new-form`**, at the scale of a method or
class inside one codebase.

- **Sources.** FEA: Sprout Method; Sprout Class; Wrap Method; Wrap Class (ch. 6,
  from the contents and index; the fields below are **secondary**: Nicolas
  Carlo, understandlegacycode.com). RTP: Move Embellishment to Decorator
  (online; summary).
- **Kinds.** `transition-obstacle`: the existing code cannot be put under test
  before the change.
- **Mechanics, secondary.** Sprout: "Create your code somewhere else." then
  "Identify where you should call that code from the existing code: the
  insertion point." Wrap: rename the old method, create a new one with the old
  name and signature, and call the old method from it with the new logic before
  or after.
- **Alternative.** Sprout inserts a call; wrap surrounds the existing behaviour
  ("When the change you need to do should happen before or after the existing
  code, you can also wrap it.", secondary).
- **Empty.** Every field in Feathers's own words; trade-offs; transition.
  **Inference:** the old code stays untested, so the move defers a restructuring
  rather than performing one.
- **Evidence.** A.

#### CM-84 Replacement evidence: extract a context, or build it from scratch

**Not a mechanism.** The catalogue treats replacement as a delivery facet of a
mechanism (`guide.md`, Counter-moves). These rows are evidence for that facet,
recorded so the admission step can attach them.

- **Sources.** DDR: Extract Bounded Context ⇄ Implement Bounded Context from
  Scratch, each "Alternative to" the other (full). RTP: test-driven replacement
  (ch. 2 sample). OORP: the wrap, refactor or rewrite routing of Fix Problems,
  Not Symptoms (SettingDirection L202–224; full).
- **Evidence for the facet.**
  - DDR: "Building a bounded context from scratch risks losing domain knowledge
    that is hidden in the monolith. Also, such a bounded context may suffer from
    second-system syndrome." and "Implementing newly from scratch is the only
    possibility when the modernization is also moving to another language."
  - RTP: "A test-driven refactoring involves applying test-driven development to
    produce replacement code and then swap out old code for new code (while
    retaining and rerunning the old code's tests)." (ch. 2).
  - OORP routes by where the trouble lies: a stable component whose clients
    struggle gets a new interface (CM-14); a working component that blocks
    change is split (CM-01); a component with many defects is replaced through a
    bridge (CM-82) (L214–218).
- **Evidence.** A.

### 3.12 `missing-decision`

#### CM-90 State the version and compatibility promise, and tighten it

**New.** It relates to `contain-compatibility-at-a-boundary` and to
`expand-migrate-contract`, which need a stated promise to work against. Its
dual is CM-65.

- **Sources.** IRC: Introduce Version Identifier, also known as "Apply Semantic
  API Versioning, Make Version Explicit (in Messages), Provide Compatibility
  Metadata"; Tighten Evolution Strategy (full). OORP: Distinguish Public from
  Published Interface (L778–857; full; see CM-80 on its terms).
- **Kinds.** Primary `missing-decision`: no one has decided what clients may
  rely on. Secondary `transition-obstacle`. The tightening direction changes a
  published promise, so it owes the requirement field.
- **Before.** Version identifier: "All clients invoke operations exposed by a
  single, unversioned endpoint." Tighten: "Clients are not clear enough about
  what they can expect from the provider." and "the provider has not given any
  lifetime or support guarantees."
- **Mechanics.** "Decide where to place the Version Identifier for each API
  element to be versioned." Tighten moves between evolution patterns, e.g. from
  Aggressive Obsolescence to a Limited Lifetime Guarantee.
- **After.** "Once a Version Identifier has been introduced, clients can choose
  which version of an endpoint they want to work with (assuming that multiple
  versions are supported, as described in the Two in Production pattern)." For
  tightening: "The life cycle guarantee that is targeted is not an architectural
  construct but a documentation element."
- **Inverse.** Tighten: "This refactoring is the opposite of Relax Evolution
  Strategy." (CM-65).
- **Trade-offs.** "Operational and capital expenditure … increases as lifetime
  guarantees are extended."; "Do not over-commit but find a balance between
  conflicting concerns". OORP: "Identifying an interface as ``published'' is
  purely a matter of convention and discipline." (L833).
- **Empty.** Invariant; near miss.
- **Evidence.** A. **Wording.** IRC summarise only.

#### CM-91 Exclude a module now and augment the system later

**New, and weakly evidenced.** Only one-line definitions are primary.

- **Sources.** BC: Excluding ⇄ Augmenting (01-075 Table 1). The pairing and
  the steps are **secondary** (Gamba & Fusari 2009 §4.4–4.5).
- **Kinds.** Primary `missing-decision`, by inference: a slot is decided before
  its content. The excluding direction drops function, so it is also a
  requirement move.
- **Definitions.** "Takes a module out of the system" and "Adds a new module to
  the system" (01-075 Table 1).
- **Secondary.** "The excluding operator permits to create a minimal design with
  the oppor- tunity to increase (using the augmenting operator) its size, scope
  and depth later on, if the initial design is successful." and "the whole
  structure and the suited design rules to incorporate the additional modules
  later on must be set since the beginning." (Gamba §4.5; the hyphen is the
  paper's line break).
- **Empty.** Every other field.
- **Evidence.** M for the operators' occurrence in computer designs (the
  authors' own historical study); T for their valuation; the fields are
  secondary.

### 3.13 Unmapped: moves whose driver has no vocabulary key

The vocabulary records **unmapped** as a result, not a thirteenth kind
(`guide.md`). These candidates move a boundary, but their sources motivate them
by a quality attribute (scalability, latency, data parsimony, team autonomy)
rather than by an entanglement the vocabulary names. Each lists the kinds whose
obligations it creates.

#### CM-U1 Distribute along an existing logical boundary

**New; the inverse of `consolidate-deployment-keep-the-logical-boundary`**
(CM-71).

- **Sources.** IRC: Distribute Application Frontend; Split Application Backend
  Logic; Split Application Backend Persistence (full). ZIM: Add Tier, Factor Out
  Node into New Tier, Assign Logical Component to New Deployment Unit, Split
  Deployment Unit (2015 table; name). ART: Add tier to improve independent
  scalability (ar/20; full).
- **Obligations created.** `split-invariant` and `requirement-coupling`: "Data
  stored together can be guaranteed to meet the ACID properties more easily than
  distributed data." (Split Application Backend Logic).
- **Precondition.** "logical layering is a prerequisite for it" (Split
  Application Backend Logic).
- **After.** "The business logic is now split and distributed to different
  physical hardware nodes (actual or virtual ones); its components communicate
  via a remote protocol such as gRPC or HTTP."
- **Invariant.** For the frontend move: "The data accepted from and displayed
  to end users as such does not change, but is transported and treated
  differently."
- **Trade-offs.** "Do not introduce microservices just because."; for
  persistence, "Applying the refactoring is one small step for a developer, a
  giant leap for DevOps."
- **Evidence.** A.

#### CM-U2 Introduce a replicated read copy, and its inverse, remove it

**New.** It conflicts in direction with `derive-redundant-state` and relates to
`separate-reads-from-mutation-ownership`.

- **Sources.** ZIM: Introduce Cache ⇄ Remove Cache (SummerSOC Table 3, OCR;
  2015 table; full and name). ART: Introduce caching to improve application
  scalability (ar/14; full). DBR: Add Mirror Table; Introduce Read Only Table
  (intents and diagrams; summary). IRC: Make Request Conditional (full).
- **Obligations created.** `split-invariant`: the copy can be stale.
- **Before.** ZIM: "A data store cannot handle concurrent queries (read
  requests) in reasonable time" (Table 3, OCR, which reads "Adata"). IRC: "An
  API endpoint provides data that changes rarely, and thus, some clients request
  and receive the same data frequently."
- **Mechanics.** ZIM's execution tasks: "Analyze read-write access profile";
  "Measure improvement potential of caching in a PoC, assess impact on test and
  operations (tech. risk)" (OCR).
- **Trade-offs.** IRC: "Does the condition cover all the data returned in the
  response? … Otherwise, clients might work with stale data."; "Do not
  mindlessly start caching all API responses on the client side. Cache design is
  hard to get right."
- **Inverse.** Remove Cache, placed in the same row of the 2015 table; not
  stated as an inverse.
- **Evidence.** A.

#### CM-U3 Move session state between tiers

**New.** It relates to `single-writer` and CM-U1.

- **Sources.** ZIM: Move session state management (2015 §5 candidates); Push
  application and/or session state management down to the database ⇄ Pull
  session state management up (SummerSOC §2.5); Move State to Database (Table
  6) (name and gloss). ART: Migrate from client to database session state to
  provide scalability (ar/11); Distribute session (instead of sticky sessions)
  (ar/21) (full).
- **Obligations created.** `split-invariant` where state is shared across
  instances.
- **Before.** The SummerSOC paper motivates it: "Server Session State is no longer
  recommended when deploying an application to the cloud; it prevents the
  presentation layer to be scaled out properly" (§3.2).
- **Empty.** Transition; inverse (the push and pull are listed together, not
  called inverses).
- **Evidence.** A.

#### CM-U4 Socio-technical moves: form and assign teams

**Proposed out of the catalogue's scope.** Recorded so the catalogue is
accounted for.

- **Sources.** DDR: Form Cross-Functional Team out of Layer-Team Members; Form
  Second Team out of Partly Layer-Team and First-Team Members ⇄ Form Second Team
  out of Only Layer-Team Members; Move Operations Team Member to DevOps Team
  (full); Form Enabling Team out of Layer-Team Members; Assign Bounded Context
  to Existing (Cross-Functional) Team (name). CM: AR-3 splits by owner (CM-01).
- **Proposal.** **Inference:** these move people, not software parties, state
  or promises. One rule bears on the catalogue's authority preconditions: a
  bounded context "should not belong to more than one team." (Form
  Cross-Functional Team).
- **Evidence.** A.

#### CM-U5 Moves named without a description

These have a name, and sometimes a gloss, but no field a candidate could carry.
They are listed so a later source can fill them.

- JAC: align a novel concept with a familiar one, which the paper names as a
  missing "more fundamental" move (§6); remove a redundant concept (book
  strategy).
- BC: replicating a module; extending a module (01-075 fn. 10).
- ZIM: Expose Internal Feature as Component Responsibility; Move Collaboration;
  Replace Service Provider; Streamline Web Client ⇄ Enrich Web Client; Change
  Message Exchange Pattern (2015 papers; OOP 2014 slides).
- CM, proposed and not implemented: Extract Aggregate; Split by Duplicate Entity
  (a linguistic boundary); Change Upstream-Downstream to Customer-Supplier and
  back (Kapferer 2019, 2020).
- IRC backlog: Move endpoint from one API provider to another; Switch from Full
  State Transfer to Event Sourcing; Split Application Kernel; Introduce Generic
  Command Element.
- DDR: Combine Value Objects; Replace Collection of Entities with Entity in Its
  Own Right; Replace Collection of Entities with Repository.
- FOW 1st ed. big refactorings: Tease Apart Inheritance; Convert Procedural
  Design to Objects. Their bodies are book-only.

## 4. Inverse pairs and duals

The admission step records these as `inverse-of` relations, or, for a regroup
counter-move, as `` `alternative-to` regroup ``. **Stated** means the source
names the pair as inverse, dual, opposite or reverting; **inferred** means the
pair is this register's reading of paired names, table rows or definitions.

| Move | Counterpart | Status and locator | Candidates |
|---|---|---|---|
| Split (concept) | Merge | stated, dual pair (JAC §3.1) | CM-01, CM-70 |
| Unify | Specialize | stated, dual pair (JAC §3.2) | CM-04, CM-05 |
| Tighten | Loosen | stated, dual pair (JAC §3.3) | CM-60 |
| Extract Class | Inline Class | stated, "inverse of" (FOW cards) | CM-01, CM-70 |
| Extract Function | Inline Function | stated (FOW cards) | CM-72 |
| Hide Delegate | Remove Middle Man | stated (FOW cards) | CM-03 |
| Pull Up Field, Pull Up Method | Push Down Field, Push Down Method | stated (FOW cards) | CM-04, CM-05 |
| Replace Type Code with Subclasses | Remove Subclass | stated (FOW cards) | CM-06 |
| Change Reference to Value | Change Value to Reference | stated (FOW cards) | CM-24 |
| Replace Parameter with Query | Replace Query with Parameter | stated (FOW cards) | CM-56 |
| Move Statements into Function | Move Statements to Callers | stated (FOW cards) | CM-44 |
| Replace Function with Command | Replace Command with Function | stated (FOW cards) | §5 (local) |
| Extract Variable | Inline Variable | stated (FOW cards) | §5 (local) |
| Replace Inheritance with Delegation | Replace Delegation with Inheritance | inferred: adjacent 1st-ed. entries, opposite names | CM-58 |
| Change Bidirectional Association to Unidirectional | Change Unidirectional Association to Bidirectional | inferred: paired 1st-ed. names | CM-52 |
| Extract Information Holder | Inline Information Holder | stated (IRC, both pages) | CM-43 |
| Split Operation | Merge Operations | stated (IRC, both pages) | CM-11 |
| Extract Operation | Merge Endpoints | stated (IRC, both pages) | CM-01, CM-70 |
| Segregate Commands from Queries | Merge Endpoints | stated: "Merge Endpoints reverts it" (IRC) | CM-25 |
| Tighten Evolution Strategy | Relax Evolution Strategy | stated, "the opposite of" (IRC, both pages) | CM-90, CM-65 |
| Move Operation, Rename Operation | themselves | stated, "reverts itself" (IRC) | CM-02; §5 |
| Add Wish List | Split Operation | stated: Split Operation "could be used to undo" it (IRC) | CM-40, CM-11 |
| Bundle Requests | none | stated absent: no Unbundle Requests (IRC) | CM-41 |
| Encapsulate Context Representation | none | stated absent (IRC) | CM-09 |
| AR-1 Split Aggregate by Entities | AR-6 Merge Aggregates | stated (CM, both pages); exact only for single-entity aggregates | CM-20 |
| AR-2, AR-3, AR-4, AR-5 | AR-7 Merge Bounded Contexts | stated (CM); AR-2 and AR-3 "may need multiple merges to completely revert" | CM-01, CM-70 |
| AR-10 Shared Kernel to Partnership | AR-11 Partnership to Shared Kernel | stated (CM) | CM-52 |
| AR-8 Extract Shared Kernel | Inline Bounded Context to Shared Kernel | stated, not implemented (Kapferer 2020) | CM-04 |
| AR-9 Suspend Partnership, mode b | Inline Bounded Context to Partnership | stated, not implemented (Kapferer 2020) | CM-52 |
| Every HARE entry | its right-to-left direction | stated: each entry is bidirectional with conditions per direction (HARE schema) | CM-02, CM-08, CM-56, CM-72; §5 |
| HARE Merging | HARE Splitting | stated: "This is defined in splitting." | CM-70; §5 |
| OPD create, delete, add, remove low-level pairs | their opposites | stated in the numbering of ch. 5 | §5 |
| OPD Refactoring to Generalize | Refactoring to Specialize | stated as dual in outcome: "the end results of applying these two refactorings are very similar" (§3.3) | CM-04, CM-06 |
| RTP Limit Instantiation with Singleton | Inline Singleton | stated: "to" and "away from" a pattern | CM-56 |
| SEI tactic application | its removal, the "reverse transformation" | stated (§8.4), with named removals: relaxed layering, layering through inheritance, Broker direct communication, MVC document view | CM-08, CM-59, CM-62 |
| SEI Split a Responsibility | merge | stated: "simply reverse the prior example" (§5.1) | CM-01, CM-70 |
| DBR Introduce Soft Delete | Introduce Hard Delete | stated: each intent defines the other | CM-66 |
| DBR Split Table, Split Column, Introduce Surrogate Key, Replace Method(s) With View, Migrate Method To Database, the constraint and default pairs | their opposites | inferred: opposite intents on the site | CM-20, CM-13, CM-08, CM-02, CM-44 |
| DBR Introduce Calculated Column | Replace Derived Variable with Query (FOW) | inferred: store versus derive | CM-22 |
| ZIM Elaboration AR | the Simplification AR in the same row (Split Component Responsibility and Merge Component Responsibilities; Split Layer and Join Adjacent Layers; Introduce Cache and Remove Cache; Add Tier and Collapse Tiers; and others) | inferred from the 2015 table's layout | CM-01, CM-59, CM-U2, CM-U1 |
| LAK Escalation | Demotion | inferred: paired definitions in opposite directions | CM-50 |
| LAK Redundancy | reuse (Abstract Common Services, Unify) | inferred dual in outcome | CM-55, CM-04 |
| BC Augmenting | Excluding | secondary: "frequently used together" (Gamba §4.4) | CM-91 |
| BC Splitting | combining two or more modules | inferred; the candidate operator is named only | CM-01, CM-70 |
| FEA Pull Up Feature | Push Down Dependency | inferred from their mechanics | CM-57 |
| TF every refactoring in the "Tidy Together?" list | its reverse | stated: "All of the refactorings work bi-directionally" | CM-06, CM-56, CM-58, CM-11 |
| ZPAT Extract Commonality | Inline a Name | stated: "This is essentially the Extract Commonality refactoring in reverse." | CM-04 |
| ZPAT refactoring | benefactoring | stated duality: structure changes and meaning is kept, or meaning changes and structure is kept (§14.2) | §8.1 |
| MOR module introduction, augmentation, procedure introduction | distribution, diminution, inlining | stated (ch. 11, 16, 17) | §5.3 |
| TRIZ Segmentation (1) | Merging (5) | inferred: opposite principles, not labelled inverse | CM-01, CM-70 |

**Duals across catalogues.** CM-04 (unify or factor out) and CM-55 (duplicate
to cut a dependency) recommend opposite things for the same shared fragment.
CM-22 (derive) and DBR's calculated column (store) recommend opposite things
for the same derived datum. **Inference:** each pair turns on a condition the
sources state only on one side (SEI: the change must touch the common service;
LAK: the piece must be tiny). The admission step should put that condition in
both entries' contraindications.

## 5. Source rows screened as not design moves

Every row a catalogue lists is either a source row of a candidate in §3 or
listed here with the **proposed** reason it is not a design move. The test is
the seed catalogue's: a move changes the software's parties, state, interfaces
or promises, or where an obligation sits; a change to a model, a proof, a test or
the documentation, with the design as input, is an instrument; selecting,
judging or stopping is the campaign's loop (`catalogue-breadth` brief, "Handed
forward"). The admission step confirms or overturns each proposal and records the
rejection. **Every reason is this register's inference.**

### 5.1 By reason

**Local code edits: no party, state, interface or promise moves.**

- FOW: Consolidate Conditional Expression; Decompose Conditional; Extract
  Variable ⇄ Inline Variable; Remove Dead Code; Replace Control Flag with Break;
  Replace Inline Code with Function Call; Replace Loop with Pipeline; Replace
  Magic Literal; Replace Nested Conditional with Guard Clauses; Substitute
  Algorithm; Slide Statements; Split Loop; Split Variable; Replace Temp with
  Query; Replace Function with Command ⇄ Replace Command with Function (FEA's
  Break Out Method Object is the same move); Encapsulate Downcast; Replace Array
  with Object; Introduce Parameter Object and Preserve Whole Object (parameter
  shape; IRC names Introduce Parameter Object as the code counterpart of CM-07);
  Replace Constructor with Factory Function; Combine Functions into Transform
  (**Inference:** close to CM-22's derivation at function scale); Return Modified
  Value (**Inference:** evidence for `separate-calculation-from-effects`, card
  only); Replace Error Code with Exception (an error-protocol change; card only).
- FOW, old web list: Reduce Scope of Variable; Remove Double Negative; Replace
  Assignment with Initialization; Replace Iteration with Recursion ⇄ Replace
  Recursion with Iteration; Reverse Conditional.
- RTP: Compose Method; Chain Constructors; Extract Parameter; Unify Interfaces;
  Extract Composite; Replace Implicit Tree with Composite; Replace One/Many
  Distinctions with Composite; Encapsulate Composite with Builder; Move
  Accumulation to Collecting Parameter; Move Accumulation to Visitor (the stated
  exception to CM-02); Replace Constructors with Creation Methods; Move Creation
  Knowledge to Factory; Encapsulate Classes with Factory; Introduce Polymorphic
  Creation with Factory Method. **Inference:** the factory entries hide the
  decision of which class to instantiate; admission may attach them to
  `hide-a-changeable-decision` as a creation variant.
- DBR method refactorings applied inside stored procedures: Consolidate
  Conditional Expression; Decompose Conditional; Extract Method; Introduce
  Variable; Remove Control Flag; Replace Literal with Table Lookup; Replace
  Nested Conditional with Guard Clauses; Split Temporary Variable; Substitute
  Algorithm; Remove Parameter; Reorder Parameters.
- TF tidyings: Guard Clauses; Dead Code; Normalize Symmetries; Reading Order;
  Cohesion Order (**Inference:** a regroup at the smallest scale); Move
  Declaration and Initialization Together; Explaining Variables; Explaining
  Constants; Explaining Comments; Chunk Statements; Delete Redundant Comments;
  Reconcile Parameter Order; Canonical Order. The "Tidy Together?" rows not
  used in §3: Constructor ⇄ Builder; Constructor ⇄ Factory; Index access ⇄ Named
  access; Collection mutation ⇄ mutation methods (**Inference:** CM-48 at small
  scale); Narrow ⇄ widen parameter; Increase ⇄ decrease visibility; Literal ⇄
  Constant; Boolean in constructor ⇄ subclasses; Conditional in code ⇄
  conditional in constructor or factory; Extract ⇄ inline fields; Static ⇄
  instance; Extract ⇄ inline method object; Move code up ⇄ down the call tree;
  Common parameter ⇄ constructor parameter and field; Move code to ⇄ from data
  (**Inference:** CM-02 at small scale).
- HARE: Add or remove an argument; Delete or add a definition; Introduce or
  remove a duplicate definition; Widen or narrow definition scope without
  compensation; Renaming; Remove dead code; Constructor or constructor function;
  Algebraic or existential type; Transform a data type into a new type; Add a
  constructor; Layered data types; Memoisation; Monadification; Generative
  folding; Splitting a definition (the inverse of the Merging row in CM-70); and
  the backlog of about 47 named ideas, including Split module and Move a
  declaration between modules, which have no conditions.
- OPD: the 26 low-level refactorings (create, delete, change, move and composite
  entity operations), which the high-level refactorings in CM-04, CM-06 and
  CM-58 compose.
- LAK: the partial-insulation examples (const array access, toy stack, adaptive
  memory pool), the criteria for an include in a header, and the Procedural
  Interface (a C-callable layer: **Inference**, a language-specific delivery of
  CM-08).

**Naming: the published identifier changes, nothing else.**

- FOW: Rename Field; Rename Variable; Change Function Declaration (aliases Add
  Parameter, Change Signature, Remove Parameter, Rename Function, Rename Method).
- IRC: Rename Endpoint; Rename Operation; Rename Representation Element. Their
  transition sections (redirect, deprecate the old name, a version mediator) are
  evidence for CM-80 and CM-81.
- DDR: Enforce Ubiquitous Language.
- DBR: Rename Column (its full text is evidence for CM-80); Rename Table; Rename
  View; Rename Method.

**Instruments: a model, a test or an understanding changes; the design is
input.**

- OORP: Setting Direction's Agree on Maxims, Appoint a Navigator, Speak to the
  Round Table, Most Valuable First, If It Ain't Broke Don't Fix It and Keep It
  Simple (process and scoping; Fix Problems, Not Symptoms is evidence for CM-84);
  First Contact's five patterns; Initial Understanding's three; Detailed Model
  Capture's five, including Look for the Contracts and Learn from the Past
  (evidence for CM-50); Detecting Duplicated Code's two; Tests: Your Life
  Insurance!'s six.
- OORP Migration Strategies' process patterns: Involve the Users; Build
  Confidence; Migrate Systems Incrementally (**Inference:** the existing-system
  path's loop, with Brodie & Stonebraker's "Chicken Little" as its known use);
  Prototype the Target Solution; Always Have a Running Version; Regression Test
  After Every Change; Conserve Familiarity; Use Profiler Before Optimizing.
- FEA: Link Substitution; Definition Completion; Replace Function with Function
  Pointer; Template Redefinition; Text Redefinition (seams outside the program
  text, which Feathers reserves for pervasive dependencies); Pass Null; pinch
  points and interception points (test placement); characterization tests
  (evidence for `run-the-old-implementation-as-the-oracle`); scratch
  refactoring; sensing variables; effect sketches; the safety practices
  (Preserve Signatures, Lean on the Compiler, Single-Goal Editing); Programming
  by Difference (a temporary subclass, normalised later).
- CM: the adjacent model transformations that generate new elements (derive
  subdomains, derive bounded contexts, derive frontend and backend systems,
  split a system context into subsystems, stakeholder and value transformations,
  story splitting). The site itself says they are not architectural refactorings.
- JAC: the four overloading diagnoses are before-conditions for CM-01, not moves.

**Binding-time facets: when a variation point is bound, not where a boundary
lies.**

- SEI: the 13 deferred-binding tactics (Use Aspect-Oriented Programming, Use
  Polymorphism, Parameterize Modules, Use Component Replacement, Use
  Configuration-Time Binding, Use Resource Files, Use Runtime Registration,
  Interpret Parameters, Use Start-Up Time Binding, Use Runtime Binding, Use Name
  Servers, Use Plug-Ins, Use Publisher-Subscriber). The report names them only.
  **Inference:** those with an intermediary (name servers, plug-ins,
  publish-subscribe) are deliveries of CM-62.
- SAIP 2024: compile-time parameterisation, discovery, shared repositories.
- ZIM: Change container technology; change dependency injection type.
- FOW old web list: Convert Dynamic to Static Construction ⇄ Convert Static to
  Dynamic Construction.

**Platform, provider or policy changes behind an unchanged boundary.**

- ZIM: De-SQL (templated; its trade-off, transactions redesigned for a store with
  different consistency, is evidence for CM-65); Replace DBMS; Virtualize
  Server, Storage and Network; Swap Cloud Provider; Change Operating System;
  Open Port; Change Messaging QoS; Upgrade Queue Endpoints; Swap Messaging
  Provider; Replace Transport Protocol; Change Protocol Provider; Swap IAM
  Provider; Replicate Credential Store; Federate Identities; Move Workload to
  Cloud; Privatize ⇄ Publicize Deployment; Merge Deployments (hybrid cloud);
  Add Cloud Resource; Replace Own Cache with Provider Capability; Precompute
  Results; Increase Number of Competing Consumers; Change Endpoint Theme; Change
  Aggregation Strategy; Replace Publish-Subscribe Channel with Recipient List;
  Collapse Filters and Merge Pipes (**Inference:** CM-70 in a pipeline); Change
  Distribution Algorithm; Change Scaling Strategy; Introduce Clustering ⇄ Remove
  Clustering; Change Load Balancing and Failover Policy; Move Deployment Unit;
  Add Cluster Node; Add Load Balancer; Add Firewall; the cache-policy
  adjustments (Prepopulate Cache ⇄ Start with Empty Cache, Change Cache Cleanup
  Strategy, Change Cache Entry Lookup Key, Add Lazy Loading); Downsize Mid-Tier
  Container Middleware; Rightsize Integration Middleware; Swap Hardware; the
  business-level billing AR.
- ART: Introduce load balancing; Migrate web application into a cloud
  environment; Scatter data (**Inference:** partitioning, relates to CM-U1);
  Upgrade of third-party software (its parallel operation of old and new
  versions is the only transition statement in ART); Introduce column-store;
  Introduce in-memory database; Switch server architecture from SPARC to x86;
  Extract batch application from application server; Replace SOAP-based Web
  service with RESTful HTTP resources; Consolidate and simplify product usage;
  Introduce online document formatting engine; the Add Multi-Tenancy Support
  stub.
- BC: Substituting, which replaces a module behind fixed design rules. The
  catalogue treats replacement as a delivery facet (CM-84).

**Data values and schema extensions: not refactorings by the source's own
definition.**

- DBR data quality, which Ambler reclassified in 2023 as "data repairs": Add
  Lookup Table; Apply Standard Codes; Apply Standard Type; Consolidate Key
  Strategy (used in CM-13); Drop Column Constraint; Drop Default Value; Drop Non
  Nullable; Introduce Column Constraint; Introduce Common Format; Introduce
  Default Value; Make Column Non Nullable (the constraint and default rows are
  also sources of CM-44); Move Data (a step of Move Column); Replace Type Code
  With Property Flags.
- DBR transformations, "Non-refactoring transformations" by the source: Insert
  Data; Introduce New Column; Introduce New Table; Introduce View; Update Data.
- DBR structural rows with no boundary change: Introduce Index; Replace Column;
  Replace LOB With Table; Replace One-To-Many With Associative Table; Split
  Column ⇄ Merge Columns. **Inference:** the last two make a relationship or a
  hidden structure explicit and could fold into CM-20; they are screened here
  because the sources give only an intent.

**Relationship relabels and team moves.** CM: AR-10 ⇄ AR-11, recorded in CM-52
but changing no structure by the source's statement. DDR: the socio-technical
moves (CM-U4) and the four withdrawn strategies (Carve Out Data Model First,
Carve Out Domain Model First, Give Core Domains to Best Team, Give Every Team
one Core Domain), which survive only in a comment in the site's source.

### 5.2 Accounting by catalogue

| Key | Rows listed by the source | Where each row went |
|---|---|---|
| JAC | 6 moves; lifting; 3 named-only; 4 diagnoses | CM-01, CM-04, CM-05, CM-60, CM-61, CM-70; named-only in CM-U5; diagnoses in CM-01 and §5.1 |
| BC | 6 operators; 3 candidates | CM-01 (splitting), CM-04 (inverting), CM-14 (porting), CM-91 (augmenting, excluding); substituting §5.1; candidates CM-70 and CM-U5 |
| SEI | 8 tactics; 13 deferred-binding tactics; 8 patterns and 16 variants | CM-01, CM-04, CM-08, CM-10, CM-14, CM-59, CM-62, CM-70; deferred binding §5.1; patterns and variants §4 |
| SAIP | the 3rd-edition hierarchy and the 2024 list | CM-01, CM-02, CM-04, CM-08, CM-10, CM-59, CM-62, CM-70; binding sub-tactics §5.1 |
| ZIM | 3 templated; about 80 named | CM-01, CM-02, CM-41, CM-59, CM-62, CM-70, CM-71, CM-75, CM-U1, CM-U2, CM-U3, CM-U5; the rest §5.1 |
| ART | 20 templated and 1 stub | CM-01, CM-08, CM-53, CM-62, CM-75, CM-U1, CM-U2, CM-U3; the rest §5.1 |
| IRC | 25 and 9 backlog | CM-01, CM-02, CM-07, CM-09, CM-11, CM-25, CM-40, CM-41, CM-42, CM-43, CM-65, CM-70, CM-71, CM-80, CM-81, CM-90, CM-U1, CM-U2; renames §5.1; backlog CM-62 and CM-U5 |
| CM | 11 ARs; 7 proposed; the adjacent transformations | CM-01, CM-04, CM-20, CM-52, CM-70; proposed CM-U5; adjacent §5.1 |
| DDR | 28 (5 name only); 4 withdrawn strategies | CM-01, CM-02, CM-04, CM-21, CM-30, CM-31, CM-46, CM-48, CM-49, CM-53, CM-62, CM-81, CM-84, CM-U4, CM-U5; Enforce Ubiquitous Language and strategies §5.1 |
| OORP | 49 patterns; 22 outside thumbnails | CM-01, CM-02, CM-03, CM-06, CM-14, CM-45, CM-53, CM-80, CM-82, CM-84; the rest §5.1; the thumbnails are other catalogues' entries (FOW, GoF, DeLano & Rising, Woolf, Dyson) and are covered under those |
| FOW | 66 cards; 68 first-edition and 4 big refactorings; 25 old web entries | CM-01 to CM-06, CM-08, CM-11, CM-14, CM-22, CM-24, CM-30, CM-44 to CM-49, CM-52, CM-53, CM-56, CM-58, CM-70, CM-72, CM-80, CM-U5; the rest §5.1; the 12 J2EE link-only entries are named in §7 |
| DBR | 69 and Add Parameter | CM-02, CM-08, CM-13, CM-20, CM-22, CM-44, CM-66, CM-80, CM-U2; the rest §5.1 |
| FEA | 24 techniques; 3 seam types; 4 chapter-6 moves; about 30 problem-chapter rows | CM-01, CM-14, CM-47, CM-53, CM-56, CM-57, CM-83; the rest §5.1 |
| LAK | 9 levelization; 3 total insulation; partial examples; 4 related moves | CM-08, CM-12, CM-23, CM-31, CM-50, CM-51, CM-53, CM-54, CM-55, CM-62; the rest §5.1 |
| HARE | 21 and about 47 backlog names | CM-02, CM-05, CM-08, CM-10, CM-56, CM-70, CM-72; the rest §5.1 |
| OPD | 26 low-level; 3 high-level | CM-04, CM-06, CM-58, CM-80; low-level §5.1 |
| RTP | 27 and 7 draft-only | CM-06, CM-10, CM-14, CM-45, CM-46, CM-56, CM-62, CM-83; the rest §5.1; draft-only entries §7 |
| TF | 15 book tidyings, 2 later tidyings and the "Tidy Together?" list | CM-06, CM-11, CM-56, CM-58, CM-70, CM-72, CM-80; the rest §5.1 |
| TRIZ | 40 principles | analogical sources for CM-01, CM-02, CM-04, CM-08, CM-10, CM-14, CM-53, CM-54, CM-59, CM-62, CM-70 (§5.3); no candidate of its own |
| MOR | 74 laws, 15 definitions, 8 abbreviations | instruments (§5.3); three laws handed to the proof owners |
| ZPAT | 87 entries | instruments (§5.3); four refactorings as evidence for CM-01, CM-02, CM-04, CM-23 |

### 5.3 The medium-priority catalogues that act on a specification or by analogy

**TRIZ: analogies, not candidates.** Altshuller's principles are
contradiction-indexed prompts from patent analysis. Their software analogies
map onto candidates already in §3, and no source states a before-condition, an
after-condition or a cost in software terms beyond an example. **Proposal:**
attach them to those candidates as analogical sources (A), not as entries.

- Segmentation (1): "Divide a system into autonomous components." and
  "Increase the level of granularity until a known atomic threshold is reached"
  (Rea 2001, Part 1). Nakagawa proposes extending it with stepwise refinement
  (2005). → CM-01.
- Taking out (2): "Separate an interfering part or property from an object, or
  single out the only necessary part (or property) of an object." (the TRIZ
  Journal's canonical wording). Rea's analogy is about grammars instead. →
  CM-02, CM-04.
- Merging (5): "Bring closer together (or merge) identical or similar objects"
  (canonical). Rea's software reading is parallel processes. → CM-70.
- Nested doll (7): "Uses multiple layers of abstraction." (van den Tillaart
  2006). Nakagawa: "it plays a major role in the software world where
  hierarchical construction of software systems is easy and prevailing." (2005).
  → CM-54, CM-59.
- Intermediary (24): "Let objects in memory not directly communicate with
  database tables directly but let them access through a mediator so if the
  database changes this change does not ripple though the whole software." (van
  den Tillaart 2006). → CM-62, CM-08.
- The other way round (13): Rea's analogy is an undo log. The canonical clause
  "Make movable parts (or the external environment) fixed, and fixed parts
  movable" has no software analogy in any source read. **Inference:** it reads
  as CM-53 (invert a dependency), but that reading is this register's.
- Universality (6), dynamics (15), another dimension (17, layering), flexible
  shells (30, a wrapper with a fixed interface), porous materials (31, exposing
  internals), homogeneity (33, a common interface), parameter changes (35) and
  composite materials (40): recorded by the pass with their analogies; each
  maps to CM-10, CM-14, CM-59 or CM-04, or to nothing at design level.
- The other 22 principles: no analogy that moves a boundary.
- The contradiction matrix, which indexes principles by the conflict they
  resolve, is a selection device. `catalogue-forces` may want it; Mann's
  software matrix ("currently 22x22") is not open.

**MOR: instruments on a specification.** The refinement laws transform a
specification into a program while preserving correctness: "prog 1 is re ned by
prog 2 ... exactly when for all postconditions A" what the first guarantees, the
second guarantees too (Definition 23.3; the gaps are the saved text's lost
ligatures). The design is their input. **Proposal:** screen them as
instruments, with `prove-on-the-abstract-specification-and-refine-down` and the
corpus skill `model-led-development` as owners. Three laws bear on design moves
and are handed to those owners:

- Module introduction gathers what one abstraction needs: "the three aspects of
  u (declaration, use, initialisation) would be widely separated, though they
  are all to do with a single abstraction. With a module they can be brought
  together." (ch. 16). Its converse is stated: "A local block containing a
  module declaration is equivalent in meaning to one in which the components are
  distributed back to their normal positions."
- A module can be "decoupled from parts of its context" by replacing an imported
  procedure with a local refinement of it (Appendix C, §16).
- Data refinement replaces a module's representation behind unchanged exported
  procedures, "provided the di erence cannot be detected by use of the exported
  procedures" (ch. 17). **Inference:** this is the formal statement of what
  `hide-a-changeable-decision` promises.

**ZPAT: refactorings of a specification.** The Z refactorings change a
specification's structure while preserving its meaning, and the catalogue
names six notions of meaning preservation, from "model equality" to "essential
meaning equivalence" (§14.2). **Proposal:** screen them as instruments with
the same owners. Four carry evidence for §3's candidates, from the authors' LFM
project:

- Split a State into Substates: "Components that constrain each other, and
  components that change together, are candidates for being in the same
  substate." (§16.4). The project's specification split into "four fairly
  independent sub-states" (§14.3). → CM-01 and `one-consistency-unit-per-invariant`.
- Move a State Component between Substates, for "a substate component
  frequently being used along with components in another substate". Its
  transition is stated: "This normally has to be done as one step, since the
  specification is likely to inconsistent during the move." (§16.4; "to
  inconsistent" is the source's). → CM-02.
- Extract Commonality ⇄ Inline a Name, stated inverses: "This is essentially the
  Extract Commonality refactoring in reverse." Its caution: "Make sure the newly
  named term is a meaningful concept in its own right, not just derived from a
  textual coincidence." (§16.4). → CM-04, and the `shared-decision` "distinguish
  from" column.
- Promotion separates per-instance state and operations from the collection
  that indexes them, with a framing schema between: "no details of the global
  operation or the local operation are required; the frame merely deals with
  states established by operations defined elsewhere." (§4.2). **Inference:**
  it is the specification-level form of CM-23 and of
  `check-the-joint-at-component-observations`.

The catalogue also separates "refactorings (changing structure without changing
meaning)" from "benefactorings (changing meaning without changing structure)"
(§14.2). **Inference:** that is the distinction the catalogue's `requirement`
conditional field draws, stated a decade earlier for specifications.

## 6. Silences: searched, nothing found

These absences are findings. Recording them stops a later reader running the
same searches.

- **Near misses and checks.** No catalogue mined here has a near-miss field or a
  check that a move achieved its aim, beyond regression tests. Both remain the
  catalogue's own synthesis, as `strategy-catalogues-a.md` §15.1 found for
  catalogues generally.
- **Transition states.** Only DBR (catalogue-wide), OORP (Migration
  Strategies), IRC (per entry) and DDR (forwarding and triggers) state how old
  and new coexist. JAC, BC, SEI, CM, ZIM, LAK and HARE give none; OPD excludes
  them by requiring preservation at every step (§11.2).
- **Inverses.** ZIM names none in its text; its table layout implies them. DDR
  names none on any page. DBR states one (soft and hard delete). FEA names
  none; its pairs are alternatives.
- **Costs of applying a move.** The SEI report excludes them on purpose
  (Section 4). CM pages have no trade-off section. LAK's slides pose costs as
  questions for discussion.
- **Evidence per entry.** No catalogue reports a study of an individual move's
  effect. The nearest are CM's authors' action research and case study, which
  evaluate the tool and method as a whole, and BC's historical study of computer
  designs, which evaluates the operators as a set.
- **Specific searches.**
  - Jackson's site: no catalogue of moves beyond the paper's six and the 2024
    "lifting" draft.
  - An open copy of *Design Rules* ch. 5, or of the 2006 chapter "Modularity in
    the Design of Complex Engineering Systems": none found.
  - Zimmermann's blog: no post dedicated to the 2015 catalogue; the "ten ARs"
    are listed in neither paper.
  - The partial-insulation techniques of Lakos 1996: no open list.
  - The to, towards and away table of *Refactoring to Patterns*: no open copy.
  - Ambler & Sadalage's chapter 2 list of database smells: no open text.
  - Feathers's technique chapters: no author-sanctioned open copy; only
    unauthorised excerpts, which were excluded.
  - The motivation and mechanics of FOW's four big refactorings: no open text;
    refactoring.com never had pages for them.
  - A repository for the Domain-Driven Refactorings catalogue separate from the
    author's site: none exists.

## 7. Access gaps: known, not read

No wall was crossed and no pirated copy was used. Where a catalogue's own text
was closed, the gap is named so the admission step knows which fields are
thin.

- **Books read only through samples, contents pages, indexes and the authors'
  open material:** *Design Rules* vol. 1 and vol. 2 (the MIT Press host
  returned 403); *Refactoring* 2nd ed. (every card's motivation, mechanics and
  example are in the web edition, which needs a login and book registration),
  and the 1st ed. body; *Refactoring Databases* (chapters 2 and 4–11);
  *Working Effectively with Legacy Code* (chapters 2, 3 and 5–25); *Large-Scale
  C++ Software Design* (chapters 5 and 6) and *Large-Scale C++* vol. I
  (§3.5–3.11 text); *Refactoring to Patterns* (chapters 3–11 and the direction
  table); *Tidy First?* (the book page was bot-walled; the drafts are paid);
  *Domain-Driven Transformation* (the English edition's catalogue appendices,
  pp. 383–416, may be fuller than the website); *The Essence of Software*; SAiP
  3rd and 4th ed. chapters.
- **Walled or failing pages, not re-requested:** direct.mit.edu and
  mitpress.mit.edu (403); ResearchGate (403); SSRN and the HBS faculty page for
  WP 02-078 (403); the HBS download of WP 19-073 (403); Oxford Academic, for
  Baldwin 2023 (403); the Semantic Scholar API (429); the O'Reilly pages for
  *Tidy First?* and *Domain-Driven Transformation* (403); Blackwell's (403); a
  library catalogue record (403); two sets of reading notes on hackmd (403);
  the journal version of Zimmermann's cloud paper, *Computing* 2017
  (paywalled); refactoring.com's sitemap (404).
- **Read but not usable as evidence:** third-party pages reproducing *Working
  Effectively with Legacy Code* (see §2).
- **Found as leads, not fetched:** Stal's architecture refactorings (OOPSLA
  2007 tutorial; 2014 chapter), which Zimmermann cites as the first AR
  catalogue; Neri, Soldani, Zimmermann & Brogi 2019 on microservice
  refactorings; Stocker, Kapferer, Zimmermann et al., EuroPLoP 2023–25 papers;
  Montesi et al. 2025 on API refactoring; Colla & Acerbis, *Domain-Driven
  Refactoring* (2025); Li & Thompson 2005 and Sultana & Thompson 2008 on
  formalising HaRe refactorings; Opdyke & Johnson 1993 on aggregation; Sadalage
  & Schuh 2002, the origin of the deprecation period; Ozkaya, Kazman & Klein
  (CMU/SEI-2007-TR-003) on tactic costs; Kazman & Bass 1994 (CMU/SEI-94-TR-010)
  on "unit operations"; the Ruby edition of *Refactoring*; the J2EE refactorings
  once linked from refactoring.com (Alur, Crupi & Malks); the 2002 draft-only
  entries of *Refactoring to Patterns*; Liquibase's change types.

## 8. Handed forward

### 8.1 For the admission step (`catalogue-moves-k32`)

- **State the invariant per scale.** The sources disagree on what a move
  preserves, and say so. Code refactoring preserves observable behaviour (FOW);
  an architectural refactoring preserves only "intended semantics", which
  "allows more radical changes" (Stocker & Zimmermann 2021, after Stal); an API
  refactoring keeps the "feature set and semantics" but "can affect the API
  behavior as observed by clients" (IRC); a Context Mapper refactoring keeps
  only a valid model; a database refactoring keeps "both its behavioral and
  informational semantics" (DBR). **Inference:** a merged entry that draws on
  several scales (CM-01, CM-70) must state the invariant per scale, or it will
  claim the strongest one for the weakest source.
- **Merge by move, keep the names.** Most of §3 duplicates or specialises an
  admitted entry. The established names belong in the entries' aliases, as the
  catalogue-breadth brief requires.
- **Wording.** IRC is summarise-only; OORP adaptation would carry BY-SA; FOW,
  DBR, FEA, RTP, TF and the LAK books are summarise-only; CM (MIT), ART
  (Apache 2.0) and the LAK slides permit adaptation with attribution.
- **Check secondary fields.** BC's per-operator fields and FEA's sprout and wrap
  fields come from secondary sources. The candidates say so; an admitted entry
  should either verify them against the book or cite them as secondary.
- **New patterns.** Candidates marked **New** may carry a pattern no admitted
  entry carries, which by the inherited proportion rule would cut a
  `review-impl` step. The strongest candidates for that are CM-04 with CM-55
  (the unify-or-duplicate dual), CM-06, CM-11, CM-43, CM-57 and CM-60.
- **Kinds are a proposal.** Several candidates fit the vocabulary awkwardly
  (CM-42's existing tag, CM-43's two directions, the unmapped §3.13). Reader
  consistency is untested (`guide.md`), and this register's assignments are one
  reader's.

### 8.2 For the sibling mining leaves

- **`catalogue-forces`:** Beck's coupling and cohesion statements (TF): coupling
  is defined "with respect to a particular change"; "Coupling can be hard to
  reduce. Cohesion is almost always easy to increase."; "The value of tidying
  peaks just before the behavior change the tidying facilitates." Lakos's
  colocation criteria (slide 71). SEI's coupling-strength definition, "the
  probability that a modification to one responsibility will propagate to the
  other" (§5.1). CM's use of Service Cutter's criteria as the reasons behind
  AR-2 to AR-5.
- **`catalogue-smells`:** FOW 2nd ed. ch. 3 (all 24 smells, open through the
  publisher's excerpt), which supplies most before-conditions here; IRC's
  by-smell index of about 65 smells; OORP's detection lists; the ART smells with
  technical-debt ratings; Kerievsky's 2005 smells-to-refactorings guide.
- **`catalogue-evolution`:** IRC's evolution-strategy entries and its links to
  the Patterns for API Design evolution patterns; OORP's published and public
  interfaces; DBR's transition period and its two logs (immediate changes and
  future removals, agiledata.org).
- **`catalogue-coordination`:** §3.3 found no move catalogue that treats
  ordering between owners as its own entanglement.

### 8.3 Agent lens

- **Hypothesis: book-bound mechanics may be recalled rather than read.** For
  FOW, FEA, RTP and DBR the open material lacks the mechanics. An agent may
  reproduce them from training. **Inference:** that makes the mechanics
  available but unverifiable, and it bears on the licence notes: a recalled
  paraphrase of a closed text is still a derivative of it. The trials can test
  whether entries that cite a book's mechanics without quoting them are applied
  as well as entries whose mechanics are written out.
- **Hypothesis: formal preconditions matter more to agents.** HARE and OPD state
  each direction's conditions in checkable form, and CM enforces them in code
  ("The context menu only shows ARs for which your selected model element
  fulfills the preconditions."). **Inference:** an agent can test such
  conditions mechanically where a human would judge them. The seed catalogue's
  typed preconditions are the place for them. Whether agents apply
  condition-gated entries more accurately is a trial question.
- **Hypothesis: the transition field carries more weight when rewriting is
  cheap.** The root brief's rewrite hypothesis lowers the cost of producing a
  replacement; it does not lower the cost of the coexistence window, the
  consumers outside the change, or the deprecation that clients are "free to
  ignore" (OORP L928). **Inference:** CM-80 to CM-84 keep their value however
  cheap the code becomes.
- **Evidence, human-era.** Every catalogue here rests on its authors' assertion
  (A). The premise most of them share is that a human must understand the code
  before changing it and can hold only so much at once (OORP's reverse-engineering
  clusters; FEA's "understanding" chapters). **Inference:** an agent's premise is
  different, but a finite context plays the same role, so the moves that shrink
  what must be read together keep their rationale.

## 9. References

Each entry gives the source as it was read, keyed as in §1. In brackets: the
evidence letter and the access (**full**: the text was read; **partial**: named
parts were read; **summary**: an intent, sketch or open summary only;
**secondary**: someone else's description). All pages were fetched on
2026-09-30.

**JAC**
- Jackson, D. "Concept Design Moves." NASA Formal Methods (NFM 2022), LNCS
  13260, 2022. Author's preprint:
  https://people.csail.mit.edu/dnj/publications/nfm-design-moves-22.pdf [A; full]
- Jackson, D. "Design Moves for Software", 18 April 2022,
  https://essenceofsoftware.com/posts/design-moves/ ; "The Essence of the
  Essence", 31 January 2022, https://essenceofsoftware.com/posts/distillation/ ;
  "Concept Configuration" (draft), 30 July 2024,
  https://essenceofsoftware.com/drafts/concept-extents/ ; talk decks for NFM
  2022, Boston ACM/IEEE 2022 and an Autodesk workshop 2024. [A; full]
- Jackson, D. *The Essence of Software*. Princeton University Press, 2021. [not
  read; the author's summary above]

**BC**
- Baldwin, C. Y. & Clark, K. B. "Modularity after the Crash." Harvard Business
  School Working Paper 01-075, May 2001,
  https://www.hbs.edu/ris/Publication%20Files/01-075_3a180fce-22c4-4d49-97ed-956e3bdbccc8.pdf
  [M/T; full]
- Baldwin, C. Y. & Clark, K. B. *Design Rules, Vol. 1: The Power of Modularity*.
  MIT Press, 2000, ch. 5. [not read; blocked]
- Sullivan, K. J., Griswold, W. G., Cai, Y. & Hallen, B. "The Structure and Value
  of Modularity in Software Design." ESEC/FSE 2001. [secondary for BC]
- Gamba, A. & Fusari, N. "Valuing Modularity as a Real Option." Real Options
  conference paper, February 2009. [secondary for BC; quotes the book with page
  numbers]

**SEI, SAIP**
- Bachmann, F., Bass, L. & Nord, R. *Modifiability Tactics*. CMU/SEI-2007-TR-002,
  Software Engineering Institute, September 2007,
  https://resources.sei.cmu.edu/asset_files/TechnicalReport/2007_005_001_14858.pdf
  [A; full]
- Bass, L., Clements, P. & Kazman, R. *Software Architecture in Practice*, 3rd
  ed., ch. 7 slides, "distributed under Creative Commons Attribution License",
  third-party host:
  https://www.philadelphia.edu.jo/academics/lalqoran/uploads/sap3chapter7.pdf
  [A; summary]
- Cervantes, H. & Kazman, R. *Designing Software Architectures*, 2nd ed.
  Addison-Wesley, 2024, §3.5.1, publisher excerpt:
  https://www.informit.com/articles/article.aspx?p=3197432&seqNum=5 [A; partial]

**ZIM, ART**
- Zimmermann, O. "Architectural Refactoring: A Task-Centric View on Software
  Evolution." *IEEE Software* 32(2), 2015. Author's copy:
  https://www.ost.ch/fileadmin/dateiliste/3_forschung_dienstleistung/institute/ifs/cloud-application-lab/ieeesw-pragarch-archrefactoringv10ac.pdf
  [A; full]
- Zimmermann, O. "Architectural Refactoring for the Cloud: a Decision-Centric
  View on Cloud Migration." SummerSOC 2015 submission (published in *Computing*
  99(2), 2017, not read):
  https://www.ost.ch/fileadmin/dateiliste/3_forschung_dienstleistung/institute/ifs/cloud-application-lab/arc-summersocsubmission2015v11.pdf
  [A; full; Tables 3 and 4 read by OCR]
- Zimmermann, O. "Architectural Refactoring – Agile Umsetzung von
  Modernisierungsentscheidungen." OOP 2014 slides:
  https://www.ost.ch/fileadmin/dateiliste/3_forschung_dienstleistung/institute/ifs/cloud-application-lab/arc-archrefaume4oopv102p.pdf
  [A; full]
- Stocker, M. & Zimmermann, O. "From Code Refactoring to API Refactoring: Agile
  Service Design and Evolution." SummerSOC 2021, CCIS 1429. Author's copy:
  https://interface-refactoring.github.io/assets/IRC-FromCodeRefactoringToApiRefactoringCCIS2021.pdf
  [M/A; full]
- Bisig, C. "Ein werkzeugunterstütztes Knowledge Repository für Architectural
  Refactoring." MSE thesis, HSR, 2016, https://eprints.ost.ch/id/eprint/503/ ;
  tool and seed data, https://github.com/bisigc/art (Apache License 2.0).
  [A; full]

**IRC**
- Stocker, M. & Zimmermann, O. *Interface Refactoring Catalog*, Version 1.0,
  https://interface-refactoring.github.io/ (entries at
  /refactorings/<name>.html; terms at /terms/). [A; full]

**CM**
- Kapferer, S. & Zimmermann, O. Context Mapper, "Architectural Refactorings",
  https://contextmapper.org/docs/architectural-refactorings/ and the eleven AR
  pages; code at https://github.com/ContextMapper/context-mapper-dsl. [A; full]
- Kapferer, S. "Service Decomposition as a Series of Architectural
  Refactorings." Term project, HSR, 2019, https://eprints.ost.ch/id/eprint/784/
  [A; full]
- Kapferer, S. "A Modeling Framework for Strategic Domain-driven Design and
  Service Decomposition." Master's thesis, HSR, 2020,
  https://eprints.ost.ch/id/eprint/821/ [A; full]
- Kapferer, S. & Zimmermann, O. "Domain-driven Service Design — Context
  Modeling, Model Refactoring and Contract Generation." SummerSOC 2020, CCIS
  1310. Authors' copy:
  https://contextmapper.org/media/SummerSoC-2020_Domain-driven-Service-Design_Authors-Copy.pdf
  [A; full]

**DDR**
- Schwentner, H. *Domain-Driven Refactorings* (work in progress),
  https://hschwentner.io/domain-driven-refactorings ; source,
  https://github.com/hschwentner/hschwentner.io [A; full]
- Lilienthal, C. & Schwentner, H. *Domain-Driven Transformation*. dpunkt, 2023;
  English edition O'Reilly, 2025. Publisher's sample:
  https://www.assets.dpunkt.de/leseproben/13698/Leseprobe.pdf [A; partial]

**OORP**
- Demeyer, S., Ducasse, S. & Nierstrasz, O. *Object-Oriented Reengineering
  Patterns*. Morgan Kaufmann, 2003; open edition, Square Bracket Associates,
  2008–2009, CC BY-SA 3.0. Sources:
  https://github.com/SquareBracketAssociates/OORP [A; full; locators are LaTeX
  line numbers]

**FOW**
- Fowler, M. *Refactoring: Improving the Design of Existing Code*, 2nd ed.
  Addison-Wesley, 2018. Online catalogue https://refactoring.com/catalog/
  [A; summary]; chapter 1, free download via
  https://www.thoughtworks.com/books/refactoring2 [full]; chapter 3, "Bad Smells
  in Code", publisher excerpt,
  https://www.informit.com/articles/article.aspx?p=2952392 [full].
- Fowler, M. "Changes for the 2nd Edition of Refactoring",
  https://martinfowler.com/articles/refactoring-2nd-changes.html ; "Refactoring
  2nd edition" memos, https://martinfowler.com/articles/refactoring-2nd-ed.html ;
  "Refactoring Module Dependencies",
  https://martinfowler.com/articles/refactoring-dependencies.html ; bliki entries
  ParallelChange, FlagArgument, CommandQuerySeparation, SelfEncapsulation,
  ValueObject and PublishedInterface under https://martinfowler.com/bliki/
  [A; full]
- Fowler, M. *Refactoring*, 1st ed. Addison-Wesley, 1999. One-line summaries from
  the old refactoring.com pages (Internet Archive capture, 2010) and the
  publisher's sample pages. [A; summary]

**DBR**
- Ambler, S. W. & Sadalage, P. J. *Refactoring Databases: Evolutionary Database
  Design*. Addison-Wesley, 2006. Catalogue site https://databaserefactoring.com/
  [A; summary]; chapter 3 excerpt, Redgate Simple Talk,
  https://www.red-gate.com/simple-talk/databases/sql-server/database-administration-sql-server/refactoring-databases-the-process/
  [partial]; Rename Column entry, http://agiledata.org/essays/renameColumn.html
  [full]; Ambler's catalogue, http://agiledata.org/essays/databaseRefactoringCatalog.html
  [summary].
- Fowler, M. & Sadalage, P. "Evolutionary Database Design", 2016 rewrite,
  https://martinfowler.com/articles/evodb.html [A; full]

**FEA**
- Feathers, M. C. *Working Effectively with Legacy Code*. Prentice Hall, 2004.
  Publisher's store page and sample chapters 1 and 4,
  https://www.informit.com/store/working-effectively-with-legacy-code-9780131177055 ;
  sample pages (contents, preface, introduction, index),
  https://ptgmedia.pearsoncmg.com/images/9780131177055/samplepages/0131177052.pdf
  [A; partial]
- Feathers, M. "Working Effectively With Legacy Code." Object Mentor, 2002,
  http://objectmentor.com/resources/articles/WorkingEffectivelyWithLegacyCode.pdf
  [A; full]
- Feathers, M. "The Return of the Son of 'Working Effectively with Legacy
  Code'", JAOO 2009 slides (the pass did not record the URL); "Characterization
  Testing", https://michaelfeathers.silvrback.com/characterization-testing
  [A; full]
- Carlo, N. "Key points of Working Effectively with Legacy Code",
  https://understandlegacycode.com/blog/key-points-of-working-effectively-with-legacy-code/
  [secondary]

**LAK**
- Lakos, J. "Large-Scale C++: Advanced Levelization Techniques." CppCon 2016
  slides,
  https://raw.githubusercontent.com/CppCon/CppCon2016/master/Presentations/Advanced%20Levelization%20Techniques/Advanced%20Levelization%20Techniques%20-%20John%20Lakos%20-%20CppCon%202016.pdf
  [A; full]
- Lakos, J. "C++ Modules and Large-Scale Development." ACCU 2019 slides,
  https://accu.org/conf-docs/PDFs_Autumn_2019/John_Lakos_-_C++_Modules_and_Large-Scale_Development.pdf
  [A; full]
- Lakos, J. *Large-Scale C++ Volume I: Process and Architecture*. Addison-Wesley,
  2019. Sample pages,
  https://www.informit.com/content/images/9780201717068/samplepages/9780201717068_Sample.pdf
  [A; partial]. *Large-Scale C++ Software Design*, 1996. [not read]

**HARE, OPD, RTP, TF**
- Refactoring Functional Programs project, University of Kent. "Refactorings for
  Haskell", https://www.cs.kent.ac.uk/projects/refactor-fp/catalogue/ [A; full]
- Opdyke, W. F. *Refactoring Object-Oriented Frameworks*. PhD thesis, University
  of Illinois at Urbana-Champaign, 1992,
  https://www.laputan.org/pub/papers/opdyke-thesis.pdf [T/A; full]
- Kerievsky, J. *Refactoring to Patterns*. Addison-Wesley, 2004. Online
  catalogue, https://www.industriallogic.com/refactoring-to-patterns/catalog/ ;
  chapter 2 sample,
  https://www.informit.com/content/images/0321213351/samplechapter/kerievsky_ch02.pdf ;
  afterword,
  https://www.informit.com/content/images/0321213351/forward/kerievsky_afterwords.pdf ;
  2002 draft v0.15 (Internet Archive capture); "Smells to Refactorings Quick
  Reference Guide", 2005,
  https://www.industriallogic.com/img/blog/2005/09/smellstorefactorings.pdf
  [A; summary]
- Beck, K. *Tidy First?* O'Reilly, 2023 [not read]; newsletter,
  https://newsletter.kentbeck.com/ , including "Tidying: New Interface, Old
  Implementation", https://newsletter.kentbeck.com/p/tidying-new-interface-old-implementation ,
  and "One Pile", https://newsletter.kentbeck.com/p/one-pile [A; summary]

**TRIZ, MOR, ZPAT**
- Rea, K. C. "TRIZ and Software - 40 Principle Analogies", Parts 1 and 2. *The
  TRIZ Journal*, September and November 2001. Read through mirrors:
  https://novalis.org/triz-talk/softwarearticle.html and
  https://www.metodolog.ru/triz-journal/archives/2001/11/e/index.htm [A; full]
- Fulbright, R. "TRIZ and Software Fini", 2004,
  https://the-trizjournal.com/triz-software-fini/ ; van den Tillaart, R. "TRIZ
  and Software - 40 Principle Analogies, a sequel", 2006,
  https://the-trizjournal.com/triz-software-40-principle-analogies-sequel/ ;
  the journal's page of the 40 principles with examples,
  https://the-trizjournal.com/40-inventive-principles-examples/ [A; full]
- Nakagawa, T. "Software Engineering and TRIZ (1)" and "(2)", TRIZCON 2005 and
  *The TRIZ Journal*, 2005; Mann, D. & DeWulf, S. "Updating the TRIZ
  Contradiction Matrix", TRIZCON 2003 (on T. Nakagawa's TRIZ Home Page). [A;
  full]
- Morgan, C. *Programming from Specifications*, 2nd ed. Prentice Hall, 1994;
  web edition https://www.cs.ox.ac.uk/publications/books/PfS/ [T; partial:
  Appendix C and chapters 1, 3–6, 11, 16, 17]
- Stepney, S., Polack, F. & Toyn, I. *A Z Patterns Catalogue I: specification
  and refactorings*, v0.1. University of York, YCS-2003-349, 2003,
  https://www-users.york.ac.uk/~ss44/bib/ss/zpattern/349.pdf [A/R; full]

**Surveys in this grove cited here**
- `docs/research/strategy-catalogues-a.md` (§1.3, §11, §11.11, §15).
- `plugins/linkuistics/skills/decomposition-design/references/catalogue/guide.md`
  (vocabulary, counter-moves, entry form).
