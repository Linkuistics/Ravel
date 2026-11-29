# Catalogue smells: a mining register of smells and anti-patterns as signals, contraindications and near misses

## Scope and use

This register mines the smell and anti-pattern catalogues listed in
`strategy-catalogues-a.md` §11.6 into candidates for the decomposition
catalogue. It is the `research-a` leaf `catalogue-smells-k35` of the
`catalogue-breadth` node. Its one consumer is the admission step of this
cluster, `catalogue-smells-k36`, which decides what enters the catalogue and
merges each candidate into the entries the catalogue already holds.

**It holds candidates, not entries.** Nothing here is admitted, and no
candidate is recommended by being listed. A catalogue's presence is not
evidence for its entries: almost every catalogue mined here rests on its
authors' assertion (`strategy-catalogues-a.md` §11).

**What a candidate is here.** A smell is not a move. It says how an entangled
design shows itself, and the catalogue keeps that inside its entries: each
entry's Signals field lists what can indicate its entanglement kind, and its
contraindications and near miss say when the move looks right and is not. A
candidate is therefore **one structural situation**, under whatever names the
catalogues give it, with a **type**:

- **Signal contribution:** the situation indicates a kind that admitted
  entries already address. The candidate feeds their signals, and brings the
  evidence on how often the signal misleads.
- **Contraindication or near-miss contribution:** the sources state when the
  structure is intended, acceptable or not worth removing. These feed the
  contraindications, with their alternatives, and the near misses of named
  entries. Most candidates carry both this type and the first.
- **New entry:** the remedy a source names is an intervention with a
  before-condition that no admitted entry's whole predicate holds. There are
  two (CS-12 and CS-81), and both are thin.
- **Unmapped:** the smell is driven by a quality attribute, by operations or
  by organisation, which have no vocabulary key. It is recorded, as the
  unmapped rows of `catalogue-moves-a.md` §3.13 and `catalogue-forces-a.md`
  §3.13 were, not admitted.

Detectors, metrics, rankings and lookup tables are not candidates. §5.1 names
the owner of each. Smells that are local code edits, naming, documentation,
test or tool matters are screened in §5.2 with a proposed reason.

**A signal opens an inquiry and does not decide it.** The source survey set
that rule for navigation (`strategy-catalogues-a.md` §10.2, N2), and this
register's evidence supports it. Each candidate therefore carries the
published evidence on false positives beside its signal, and §4 collects that
evidence by family. Three kinds are kept apart, because they answer different
questions:

- **Agreement:** whether two detectors, or two people, flag the same things.
- **Judged intended or harmless:** the share of flagged instances that a
  person who knows the system would leave alone.
- **Measured effect:** whether flagged code changes more, fails more or
  costs more effort, and whether that survives a control for size.

**How it is organised.** Candidates are grouped by the entanglement kind they
address, in the catalogue's twelve-key vocabulary (`guide.md` in
`plugins/linkuistics/skills/decomposition-design/references/catalogue/`). A
situation that several catalogues describe is **one candidate** with a row per
source, because the admission step merges by situation, not by smell name.
Each candidate says what it adds to which entries, and whether it duplicates,
specialises or conflicts with what those entries already say.

**Where to read.**

- **An overview:** Findings at a glance, then the table at the head of §3.
- **Admitting candidates:** §3 (candidates by kind), with §4.1 to §4.7 for
  what each signal's evidence can bear and §4.8 to §4.12 for the structures
  that one catalogue calls a smell and another a pattern.
- **Recording rejections:** §5 lists the instruments and every screened
  source row with a proposed reason, and §5.3 accounts for each catalogue.
- **Wording and licences:** §1, per source and per candidate.
- **What was not read:** §2 (the coverage map), §6 (silences) and §7 (access
  gaps).
- **Handed forward:** §8, for the admission step, the sibling mining leaves
  and the agent lens.

**Evidence letters.** These are the letters of the earlier surveys in this
grove, so the admission step can use them without remapping:

| Letter | Meaning |
|---|---|
| **T** | Theorem or formal model |
| **X** | Controlled experiment, including a benchmark ablation |
| **M** | Empirical or observational study |
| **R** | First-hand engineering report, post-mortem or official inquiry |
| **A** | Advocacy, textbook assertion, or argument without reported evidence |

A letter describes the *kind* of the source's own evidence for an entry, not
its quality and not the catalogue's reputation. A catalogue compiled from
other people's writing is **A** for each entry, even where the compiling was
systematic: a literature review shows that a smell is written about, not that
it was observed.

**Labels.**

- **Inference** marks this register's synthesis: every entanglement-kind
  assignment, every field contribution, every duplicate, specialisation or
  conflict note, every statement that two catalogues' entries describe the
  same structure, and every reading of what a study's figure means for a
  signal. None is a source's claim.
- **Secondary** marks a field taken from someone other than the catalogue's
  authors. Such a field must be checked against the primary before admission.
- **Agent lens** paragraphs follow the root brief's standing lens.
  **Evidence** there marks documented findings about agents, **Hypothesis**
  an adaptation that needs the trials. Human-era evidence remains evidence.

**Field names.** Each candidate reports the fields its sources support:

- **Sources:** one row per catalogue, as `key: the source's name for the
  structure (locator; access)`.
- **Signal:** what the sources say the structure is.
- **Recognition:** how the sources say it is seen: a symptom, a question, a
  formal predicate, a metric with its threshold, or co-change in the history.
  This feeds an entry's signals and typed preconditions.
- **False positives:** the evidence that the signal misleads, of the three
  kinds above, with the conditions under which each figure was obtained.
- **Remedy:** the move each source names, with the condition it attaches,
  and the admitted entry that holds that move.
- **Exceptions:** the contexts in which a source says the structure is
  intended, acceptable or not worth removing, and what removing it costs.
  These feed contraindications and near misses.
- **Contributes to:** the entries and fields the candidate would feed, as
  this register's inference.
- **Empty:** the fields no source supplies. They are data: the admission step
  writes them as new synthesis or leaves them empty.

**Locators.** Each field cites the source and its locator: a URL, a section,
a table, a page or an entry identifier. Quotations are verbatim from the
saved text of the source. A paraphrase is never in quotation marks.

**Duplicate notes.** Each candidate carries one or more of these notes against
the catalogue's 108 current entries. All are this register's inference:

- **Duplicates `entry`:** the entry's signals, contraindications or near miss
  already state the point. Merge the new sources as evidence; do not add a
  second signal for the same situation.
- **Specialises `entry`:** a narrower or sharper form of what the entry
  states, by scale, by predicate or by exception. Admission decides whether
  it becomes a signal, a precondition, a contraindication or a near miss.
- **Conflicts with `entry`:** a source recommends against the entry's move,
  or calls its result a smell, in a case the entry's predicate, as written,
  admits.
- **New:** no current entry holds the situation or the remedy.

## Findings at a glance

- **Smells are field contributions, almost without exception.** Of 44
  candidates, 38 feed the signals, contraindications and near misses of
  entries the catalogue already holds. Two state a remedy no entry holds
  (CS-12 and CS-81), and both are thin. Four are unmapped groups. The
  catalogue's entries were written from Fowler, the reengineering patterns and
  the Interface Refactoring Catalog, so most smell names are already an
  entry's signal or alias (§3).
- **What the smell catalogues add is the exceptions and the evidence, not the
  signals.** For most candidates the signal is already in an entry. The
  mining adds when the structure is intended, what removing it costs, and how
  often the signal misleads.
- **A signal opens an inquiry, and the evidence says how often the inquiry
  ends without a move.** Where someone who knew the system judged flagged
  instances, large shares were intended, not worth changing, or not the
  structure at all: 41 of 65
  architectural detections in one study, at least 1173 of 1215 strict chain
  violations in another, 165 of 209 detected hub services in a third, and as
  many as 71% of code clones in a fourth. Each figure is one study's, on its
  own sample, and two of the four chose samples that inflate it (§4.3).
- **Detectors for the same smell do not agree, and their precision figures
  measure presence, not harm.** Tools flag different classes for the same
  smell name, history-based and structural detection of the change smells do
  not overlap at all in the one study that compared them, and the high
  precision figures come from oracles that asked whether the structure is
  there (§4.2, §4.5).
- **Size is the signal with the most evidence against acting on sight.** One
  study of maintenance effort finds that no smell predicts effort once file
  size and change count are counted; two history studies find an association
  that size does not remove. Owners often report large units as intended
  (CS-04, §4.4).
- **Every cure is another catalogue's smell.** Hiding a delegate makes a
  forwarder; splitting a large unit makes small ones, or a hub; removing
  global data lengthens parameter lists; merging coupled services makes a
  large one. The sources say so themselves (§4.9). The catalogue's rule that
  each contraindication names an alternative is where these pairs belong.
- **One structure is a smell in one catalogue and a pattern in another.** A
  shared database, several services on one host, shared code and an interface
  in front of an unstable component each appear on both sides (§4.8).
- **The most-reported microservice anti-patterns are not about division.**
  In the interview study, the entry most often reported is local logging (17
  of 27), and the distributed monolith was reported by none under its nearest
  name. Operations, resilience, organisation and security have no vocabulary
  key and are recorded as unmapped (CS-U1 to CS-U4).
- **Two kinds have no smell at all.** No catalogue read lists a smell for
  `requirement-coupling` or `joint-verification` (§6).
- **Remedy choice is where the smell catalogues are thinnest.** Most have no
  exceptions field. One gives a condition for each of three remedies of a
  single smell (CS-20), and its detector cannot tell which condition holds.
- **Evidence is assertion for most catalogues.** The exceptions are the
  interview study (M), the hotspot-pattern studies (M), and the first-hand
  reports behind the architectural smells, the reengineering patterns and the
  stability anti-patterns (R). No study tests whether acting on a signal
  improved a decomposition (§6).
- **Nothing here is an observation at design time.** Every detector and
  study reads code or history. For initial design the smell catalogues supply
  contraindications and near misses; the observations must come from the
  predicted changes and the stated promises (§4.12, §6).
- **Licences allow adaptation in six places only:** the author version of the
  microservice taxonomy (CC BY-SA 4.0), the reengineering patterns (CC BY-SA
  3.0), and four MIT-licensed repositories. The Interface Refactoring Catalog
  forbids adaptation. Everything else is summarise-only (§1).
- **Eight rows of the source survey's catalogue list need correcting,**
  among them the count of Neri et al.'s refactorings, the date of Sharma's
  taxonomy and the access to Garcia et al. (§8.1).

## 1. The catalogues mined, their access and their licences

Keys in brackets are used throughout. §9 gives the full reference for each.
**Wording** says what the admission step may do with a source's text:
*summarise* means summary with citation and short attributed quotation only;
*adaptable* means the stated licence permits adapted wording under its terms.
**Letter** grades the catalogue's own evidence for its entries.

| Key | Catalogue | Priority | Access in this pass | Licence or terms, as stated | Wording | Entries seen | Letter |
|---|---|---|---|---|---|---|---|
| T19 | Microservices anti-patterns: a taxonomy (Taibi, Lenarduzzi & Pahl 2019/20) | high | open: the arXiv author version, read in full; the Springer chapter not read | the arXiv page links the article's rights to Creative Commons BY-SA 4.0; chapter: "© 2020 Springer Nature Switzerland AG" | adaptable (author version, share-alike); summarise (chapter) | 20 anti-patterns; 7 further proposals that no interviewee had experienced | M: 27 interviews; harm is the interviewees' perception |
| T18 | On the definition of microservice bad smells (Taibi & Lenarduzzi 2018), **supplement** | supplement | abstract only; the 11 names come from Walker, Das & Cerny 2020 (**secondary**) | no licence statement found | summarise | 11 names | M: 72 developers, by its abstract |
| NERI | Design principles, architectural smells and refactorings for microservices (Neri, Soldani, Zimmermann & Brogi 2019/20) | high | open: the arXiv preprint and the data; the version of record not read | arXiv non-exclusive distribution licence; data repository: "GPL-3.0 license" | summarise | 4 principles, 7 smells, 13 refactorings in 14 smell–refactoring pairs | A per entry: a review of 41 studies, none observed in a system |
| MF | μFreshener detector, the same group's code, **supplement** | supplement | open: the detector's source; both papers that describe it inaccessible | "MIT License" (code) | adaptable (code); the papers not read | 9 smell names, 8 with a rule | A: no validation found |
| JOT13 | Towards a principle-based classification of structural design smells (Ganesh [Samarthyam], Sharma & Suryanarayana 2013) | high | open, read in full; full template printed for one smell only | "Published by AITO · Open Access since 2002"; no licence named | summarise | 31 | A; a questionnaire to 12 architects (M) |
| RFDS | *Refactoring for Software Design Smells* (Suryanarayana, Samarthyam & Sharma 2014) | high | summaries: the authors' summary sheet, review checklist, slide decks, interview and article, and a co-author's two papers; **no chapter read** | "All rights are reserved, including those for text and data mining, AI training, and similar technologies." | summarise | 25 | A; M for the co-author's detector study |
| TAX | A Taxonomy of Software Smells (Sharma, online) | high | open: the repository's data files, all entries | "MIT License" / "Copyright (c) 2017 Tushar Sharma"; nothing specific to the entry texts | adaptable for the steward's own wording; many entries restate in-copyright books, so trace wording to the primary | 279 | A: a compilation with one reference per entry |
| SS18 | A survey on software smells (Sharma & Spinellis 2018), **supplement** | supplement | open: the authors' preprint | "This manuscript version is made available under the CC-BY-NC-ND 4.0 license." | summarise | definitions, causes, detection families | M: a survey of 445 studies |
| MO | Hotspot patterns (Mo, Cai, Kazman & Xiao 2015) and architecture anti-patterns (Mo et al. 2019) | medium | open: authors' copies, both read in full | "© 2015 IEEE"; none found on the 2019 manuscript | summarise | 5 and 6 | M: 10 and 19 projects; one architect's judgement of 6 instances |
| GAR | Architectural bad smells (Garcia, Popescu, Edwards & Medvidovic 2009, both papers); with Mo, Garcia, Cai & Medvidovic 2013 | medium | open: the first author's own copies, read in full | no licence statement found | summarise | 4; 1 more in the 2013 paper | R: two industrial systems and published cases |
| AZ | Architectural smells detected by tools (Azadi, Arcelli Fontana & Taibi 2019), **supplement** | supplement | open: an author's copy | no licence statement found | summarise | 12 numbered; 25 names | A: a tool survey from the authors' knowledge |
| AF16 | Antipattern and code smell false positives (Arcelli Fontana, Dietrich, Walter, Yamashita & Zanoni 2016) | medium | open: the paper; the companion catalogue (technical report RA-5/15) inaccessible | no licence statement found | summarise | 10 smells and 2 anti-patterns; 9 classes of false positive | A: a meta-synthesis with no rates |
| JM | Code Smells Catalog (Jerzyk & Madeyski 2022–23) | medium | open: all 56 entry files and the paper | "MIT License" / "Copyright (c) 2022-2026 Marcel Jerzyk" | adaptable | 56 | A |
| MANT | Mäntylä's grouping of Fowler's smells (Mäntylä, Vanhanen & Lassenius 2003; the author's page), **supplement** | supplement | open: an archived library copy of the paper; the author's page; the thesis unreadable | "© 2003 IEEE" | summarise | 7 groups; 5 on the page | M: a survey in one company, 12 respondents |
| AP | *AntiPatterns* (Brown, Malveau, McCormick & Mowbray 1998) | medium | summaries: the authors' archived site (a synopsis per entry, four entries at length), their tutorial slides, the publisher's contents and index; the book not read | "All rights reserved." | summarise | 41 | A: consulting experience and anecdote |
| RI | *Release It!* stability anti-patterns and patterns (Nygard 2007, 2018) | medium | summaries: the publisher's extracts, the author's slides, blog and one interview; neither edition read | "No part of this publication may be reproduced"; slides "© Michael Nygard, 2009" | summarise | 12 and 12, with 2 first-edition names | R: the author's production experience |
| KER | Smells to Refactorings Quick Reference Guide (Kerievsky 2005) | low | open: the sheet, from `catalogue-moves`' saved text; the book's chapter not read | "All Rights Reserved" | summarise | 27 | A |
| SPOILED | Spoiled patterns (Bouhours, Leblanc & Percebois 2009; the first author's site) | low | open: the paper and the site's entry pages; the research report with the original fifteen inaccessible | "©JOT, 2009"; no licence on the site | summarise | 15 in the paper, 20 on the site | R: student designs, no accuracy data |
| FOW | *Refactoring*, 2nd ed., chapter 3, "Bad Smells in Code" (Fowler with Beck 2018; 1st ed. 1999), **handed forward** | handed forward | open: the publisher's excerpt of the chapter and the first edition's sample pages, saved by `catalogue-moves` | "© 2026 Pearson. All rights reserved, including those for text and data mining and training of artificial intelligence and similar technologies." | summarise | 24, and 2 first-edition smells | A: "We have looked at lots of code" |
| IRC | Interface Refactoring Catalog, the smell index (Stocker & Zimmermann, v1.0), **handed forward** | handed forward | open, saved by `catalogue-moves` | "This work is licensed under Attribution-NoDerivatives 4.0 International (CC BY-ND 4.0)." | summarise: the licence allows no adaptation | 63 distinct smells in 94 smell–refactoring pairs | A: pattern writers' workshops |
| OORP | *Object-Oriented Reengineering Patterns* (Demeyer, Ducasse & Nierstrasz 2003; open edition 2008–09), **handed forward** | handed forward | open, saved by `catalogue-moves` | "Creative Commons Attribution-ShareAlike 3.0 Unported license" | adaptable (share-alike) | 12 problem and detection records; 23 listed symptoms | R: industrial reengineering projects |
| ZIM | Architectural refactoring papers and slides (Zimmermann 2014–15); the ART knowledge base (Bisig 2016), **handed forward** | handed forward | open, saved by `catalogue-moves` | papers: "© Olaf Zimmermann, 2014."; ART repository: "Apache License" | summarise (papers); the ART data has no licence of its own | 6 and 34 | A |
| MAR | Symptoms of rotting design (Martin 2000 and related postings), **handed forward** | handed forward | open, saved by `catalogue-forces` | "Copyright (c) 2000 by Robert C. Martin. All Rights Reserved." | summarise | 4 symptoms; 11 further warning signs | A |
| APOSD | Red flags (Ousterhout, *A Philosophy of Software Design* 2018, 2021), **handed forward** | handed forward | summaries: the author's course slides and notes, the open extract (OCR), the written debate with Martin, one interview; the book not read | "All rights reserved." | summarise | 15 on the author's slides, 4 named elsewhere, 3 names in no open author text | A: classroom experience |
| RIEL | *Object-Oriented Design Heuristics* (Riel 1996), **handed forward** | handed forward | summaries: the author's own posting of the heuristics list, the publisher's contents and preface | book copyright | summarise | 61 heuristics, 45 of which name a design problem | A |
| RMIO | Anti-patterns and smells on microservices.io (Richardson 2019–25), **handed forward and supplemented** | handed forward | open: the adoption anti-pattern series, the later posts, the Assemblage page and the force pages | "All rights reserved" | summarise | 15 | A: "observed while working with numerous clients" |
| SAHP | *Software Architecture: The Hard Parts* (Ford, Richards, Sadalage & Dehghani 2021), **handed forward** | handed forward | chapter 7 (the publisher's free chapter), two podcasts with the authors, the publisher preview | "All rights reserved." | summarise | 12 warnings and anti-patterns | A |
| TI20 | On the study of microservices antipatterns: a catalog proposal (Tighilt et al. 2020), **lead mined compactly** | lead | open: an author's copy | ACM notice permitting personal and classroom copies | summarise | 16 | M: 27 papers and 67 open-source systems; no count per entry |
| SBA | Service-based antipatterns repository (Bogner et al. 2019), **lead mined compactly** | lead | open: the repository's 36 entry files; the paper not read | "MIT License" | adaptable (the repository's own wording; **secondary** for the sources it restates) | 36 | A: a literature review of 14 articles |

The studies that supply false-positive and effect evidence are not catalogues.
§4 names each with what it measured, and §9 gives its reference.

**Wording by candidate.** A candidate's text may be adapted only where it
comes from an adaptable source, under that source's terms; everything else in
it is summarise-only. *Inference* from the table above:

| Candidate | Parts that may be adapted, and the terms |
|---|---|
| CS-01, CS-03 to CS-07, CS-09 to CS-12, CS-14, CS-21, CS-31, CS-35, CS-36, CS-40 to CS-42, CS-51, CS-52 | JM's entry text (MIT, with the copyright notice). Passages in which an entry quotes Fowler or another book are not covered |
| CS-04 to CS-07, CS-09, CS-35, CS-70 | OORP's symptom, detection and exception text (CC BY-SA 3.0, share-alike) |
| CS-01, CS-04, CS-08, CS-13, CS-20, CS-40, CS-43, CS-45, CS-50, CS-53, CS-60, CS-80, CS-81, CS-U1, CS-U3 | T19's author-version text (CC BY-SA 4.0, share-alike) |
| CS-04, CS-05, CS-07, CS-08, CS-13, CS-14, CS-20, CS-22, CS-25, CS-30, CS-35, CS-37, CS-40, CS-42, CS-44, CS-50, CS-55, CS-70, CS-80 | SBA's repository wording (MIT), where it is the repository's own and not a restatement of a cited source |
| CS-20, CS-45, CS-81 | the rules in MF's code (MIT) |
| any candidate with a TAX row | the steward's own wording only (MIT); where an entry restates Lippert & Roock, Brown et al., Fowler or Suryanarayana et al., treat it as summarise-only |
| All other candidates and source rows | summarise-only. IRC's licence (CC BY-ND) forbids adaptation outright |

**Not a catalogue of its own:** Walker, Das & Cerny's detector study, Ponce
et al.'s security smells, Lippert & Roock's architecture smells (seen only as
Sharma's restatements) and Stal's architectural smells (two names in
Zimmermann) are carried inside the rows that cite them.

## 2. Coverage map

**Searched.** Every catalogue in `strategy-catalogues-a.md` §11.6, in priority
order, through ten delegated passes run in parallel. Seven mined the listed
catalogues from the web: Taibi with Richardson's anti-patterns; Neri; the
principle-based design smells; Sharma's taxonomy; hotspot patterns with
Garcia's architectural smells; Jerzyk & Madeyski with the spoiled patterns;
and *AntiPatterns* with *Release It!*. One gathered false-positive, agreement
and effect evidence by smell family, starting from the false-positive
catalogue. Two had no web access: they extracted the smell material that
`catalogue-moves-a.md` §8.2 and `catalogue-forces-a.md` §8.2 handed forward
from the texts those leaves had saved. Each pass saved the text it relied on
and accounted for every entry its catalogue lists, in a full record or a
compact row.

**All four high-priority catalogues were mined.** T19 and NERI were read in
full in their author versions. The design-smell article was read in full; the
book that carries its exceptions was not, and the gap is recorded below. The
taxonomy's 279 entries were all read.

**Stopping point for the medium and low rows.** All eight were mined as far
as their open material goes:

- **Hotspot patterns and Garcia's architectural smells:** read in full. The
  source survey listed Garcia as blocked; the first author's own copies are
  open.
- **The false-positive catalogue:** the paper read in full. The companion
  report that holds its per-entry detail no longer resolves.
- **Jerzyk & Madeyski:** all 56 entry files read.
- ***AntiPatterns*:** a one-line synopsis and refactored solution for all 41
  entries; long text for four. The Known Exceptions section exists for the 18
  full entries and was open for two.
- ***Release It!*:** the author's slides for the first edition's entries and
  one full section; six second-edition entries are names only.
- **Kerievsky's sheet and the spoiled patterns:** read in full; the low
  priority shows in how little they add (§5.1, CS-12).

**Supplements added because the primaries point to them.**

- Taibi & Lenarduzzi 2018 beside the 2019 taxonomy, which extends it.
- Richardson's adoption anti-patterns beside his handed-forward smells, which
  T19 takes six of its organisational entries from.
- Tighilt et al. and Bogner et al.'s repository, which the Taibi pass met as
  leads and mined compactly because both state exceptions that T19 lacks.
- Mo et al. 2019 beside the 2015 hotspot patterns, which it redefines.
- Azadi et al. 2019 and the open papers on the Arcan detector beside Garcia,
  for how tools define the same smells and what their validation reports.
- Mäntylä's grouping beside Jerzyk & Madeyski, whose first facet extends it.
- Sharma & Spinellis's survey beside the taxonomy, whose steward wrote it.
- The detector code of Neri's group, because the review gives no recognition
  rule for any smell.

**Deliberately left out.**

- The other clusters of §11 belong to the sibling mining leaves. Where a
  catalogue here carried solution patterns, coordination patterns or
  transition moves, §8.2 hands them forward.
- The primary sources behind the taxonomy's entries were not re-mined where
  another pass read them (Fowler, Suryanarayana et al., Garcia, Mo, Brown,
  Riel). Lippert & Roock 2006, which 26 entries cite, is a book and was not
  sought; its entries appear here as the taxonomy's restatements.
- Smells of tests, configuration code, databases, spreadsheets, grammars,
  energy use and presentation in the taxonomy were listed and screened, not
  mined, apart from the few that concern division (§5.3).
- Moves already in the catalogue were not re-mined from the content surveys;
  each candidate's duplicate note points to the entry instead.

**How the passes worked, and where they came close to the rules.** The root
brief's pass rules bound every pass: no personal identifier to any service, no
browser, no spoofed or browser user-agent, no re-request of a walled page,
incremental registers, and no jj command while passes ran. The fetch helper
used curl's own user-agent. No pass reported a broken rule. The close calls,
each small, are recorded here:

- **A second host after a block.** Three passes, after a 403 from one host,
  requested the same paper once from a different author or institutional
  posting (the Azadi paper, the Arcan tool paper, the Cerny tertiary study).
  No URL was requested twice. This register treats a different posting as a
  different page.
- **Internet Archive captures.** Used where an author's or institution's own
  address had moved or gone: the *AntiPatterns* authors' site, the library
  copy of Mäntylä's 2003 paper, his own page. The archive refused connections
  to one pass after about twenty quick requests; the pass paused and resumed
  at a slower rate, which is a rate limit and not a wall.
- **Guessed addresses.** Two passes guessed author-page URLs from a naming
  pattern; some returned 404 and one returned an unrelated paper, which was
  deleted unread.
- **Local processing.** Several passes re-extracted saved PDFs in reading
  order, ran local OCR on scans with no text layer (the *AntiPatterns*
  publisher excerpts, the Ousterhout extract) and dumped saved spreadsheets.
  Two figure labels in Neri et al. were read from a locally rendered page
  image and are not quoted here.
- **Late registers.** The offline forces pass wrote two of its five sections
  in one step. Its sources were held texts, so nothing could be lost.
- **Unauthorised copies.** Searches surfaced full copies of *AntiPatterns*,
  *Release It!* and the design-smells book. None was opened. One page that
  says it consists mostly of excerpts from *Release It!* was fetched once,
  recognised, deleted and not used.

**Provenance judgements.**

- **The design-smells book's exceptions are secondary.** The book's
  "practical considerations" and "potential causes" were found only in a
  third party's course notes that paraphrase it section by section, with no
  statement of authorisation. This register uses them as a secondary summary,
  never in quotation marks, and marks each use. Admission should read the
  book before adopting any of them.
- **SourceMaking was not used.** Its anti-pattern pages no longer serve
  anti-pattern text, and no permission statement was seen.
- **The GOPROD site's pattern pages** restate Gang-of-Four text with no
  authorisation statement. Only the names of the spoiled patterns listed on
  them were taken; the quotations come from the site's own spoiled-pattern
  pages.
- **The preview of *The Hard Parts*** carried over from `catalogue-forces` is
  treated as it was there, as a publisher preview. Two warnings rest on it
  (§3.6, CS-50).

**Quotation check.** A script matched every quotation of twelve characters or
more in this register against the passes' saved source texts, the texts held
from the two earlier leaves and the repository's catalogue files. It listed
the files behind each quotation, and each quotation whose files belonged to a
catalogue other than the key beside it was read by hand. §2.1 reports the
result. The saved texts are the passes' working copies, not part of the
repository; the locators in each record point to the published sources.

### 2.1 Result of the quotation check

- **Text.** The register holds 772 quotations of twelve characters or more.
  All match a saved text.
  - 723 match exactly, after quotation marks, ligatures, dashes and white
    space are normalised.
  - 7 match once a hyphen at a line end is rejoined.
  - 6 match on letters and digits only. These come from slide transcripts
    that drop spaces, from titles, and from the reengineering patterns, whose
    LaTeX quotation marks are printed here as ordinary ones.
  - 36 match with gaps. They are table cells of T19 and TI20 and one passage
    of a two-column preprint, where the saved text interleaves the columns.
    For these the check required every word of the quotation, in order,
    within a bounded stretch of the file, allowing a word broken at a line
    end. They are printed here as the passes rejoined them.
- **Controls.** 87 control strings were run through the same check: 85
  quotations with one word changed, among them every one of the 36 matched
  with gaps, and two invented sentences. None matched.
- **Attribution.** For each quotation the script listed the files that hold
  it and compared them with the source key nearest before it. It set 86
  aside for reading: 38 whose files were not the key's source, and 48 with no
  key in the same paragraph or table cell. Read by hand, one was
  misattributed and is corrected: a sentence about mistyped stores came from
  the group's paper on its miner, not from the detector's code (§5.1). The
  others were quotations introduced by a phrase and not a key (the
  design-smell detector paper, the review checklist, the pattern pages of
  microservices.io), licence statements in the table of §1, entries of the
  service-based repository, whose files carry the entry's name, and the
  repository's own guide and entries.
- **Limits.** The check shows that the words are in a saved file of the
  named source. It does not check a locator (section, table or page), which
  is each pass's reading, and it does not check a paraphrase. Fields marked
  secondary were not checked against a primary, because none was read.

## 3. Candidates by entanglement kind

Each candidate is filed under its **primary** kind: the kind whose
classification sentence ("changing/checking X requires Y because of Z") the
situation most directly fits. Secondary kinds follow in the record. Every kind
assignment is this register's inference; the sources use their own
vocabulary. The identifiers (CS-nn) are this register's, for the admission
step's disposition table; they are not proposed entry slugs. They were given
by kind as the drafting went, so §3.9 (CS-40 to CS-45) comes after §3.7
(CS-60).

A source row reads `key: the source's name for the structure (locator;
access)`. Access is **full** (the entry's text was read), **summary** (an open
summary, slide or table only), **condensed** (the article's short form of an
entry), **thin** (a taxonomy entry of one line and one reference),
**secondary** (someone else's description) or **name** (the name only).

**All candidates.** The type, the primary kind and the note against the
catalogue; the records below carry the reasons. "Signal" and "exceptions"
stand for the first two types of the Scope section.

| ID | Candidate | Type | Primary kind | Against the catalogue |
|---|---|---|---|---|
| CS-01 | One kind of change edits several units | Signal; exceptions | `shared-decision` | Duplicates the signals of `hide-a-changeable-decision` and `merge-units-that-change-together` |
| CS-02 | Units that change together with no declared dependency | Signal | `shared-decision` | Duplicates one signal of `hide-a-changeable-decision` |
| CS-03 | One unit changes for several unrelated reasons | Signal; exceptions | `shared-decision` | Duplicates the signals of `split-by-reason-for-change` |
| CS-04 | One unit holds most of the behaviour, or is very large | Exceptions | `shared-decision` | Specialises `split-by-reason-for-change`: size is not its signal |
| CS-05 | Behaviour sits apart from the data it uses | Signal; exceptions | `shared-decision` | Duplicates the signals of `place-a-responsibility-with-the-data-it-uses` |
| CS-06 | The same case analysis is repeated at several sites | Signal; exceptions | `shared-decision` | Duplicates the signals of `replace-type-dispatch-with-variant-units` |
| CS-07 | The same logic or concept has more than one owner | Signal; exceptions | `shared-decision` | Duplicates the signals of `unify-variants-into-a-general-unit`; conflicts with it in part |
| CS-08 | Code shared between separately released units | Signal; exceptions | `shared-decision` | Duplicates `catalogue-forces` CF-09 |
| CS-09 | A client reaches its supplier through a chain of other units | Signal; exceptions | `shared-decision` | Duplicates the signals of `hide-a-delegate-behind-its-server` |
| CS-10 | An interface exposes how the unit is built | Signal; exceptions | `shared-decision` | Duplicates the signals of `hide-a-changeable-decision` and `stop-exposing-a-mutable-representation` |
| CS-11 | Inheritance where the contract is not shared | Signal; exceptions | `shared-decision` | Duplicates the signals of `replace-inheritance-with-delegation` |
| CS-12 | Independent variations multiplied out in one structure | New entry, handed on | `shared-decision` | New; the remedy is a solution pattern (§8.2) |
| CS-13 | Units cut along technical layers or processing steps | Signal; exceptions | `shared-decision` | Duplicates `catalogue-forces` CF-20 |
| CS-14 | One operation or entry point hides several behaviours | Signal | `shared-decision` | Duplicates the signals of `split-an-operation-on-its-dispatch-flag` |
| CS-20 | Stored state written by more than one unit | Signal; exceptions | `split-invariant` | Specialises `one-consistency-unit-per-invariant`, `single-writer` and `shrink-a-unit-to-its-true-invariants` |
| CS-21 | Global or widely writable state | Signal; exceptions | `split-invariant` | Specialises `make-ownership-exclusive`, `stop-exposing-a-mutable-representation` and `make-inputs-explicit` |
| CS-22 | One logical update spans owners | Signal | `split-invariant` | Duplicates `catalogue-forces` CF-10 |
| CS-25 | A second path bypasses the channel that keeps order | Signal; exceptions | `step-coordination` | Specialises `insert-an-intermediary` and `restrict-dependencies-to-declared-paths` |
| CS-30 | Interaction mechanics mixed into application logic | Signal; exceptions | `logic-effects` | Duplicates the signals of `purposeful-ports` and `separate-calculation-from-effects` |
| CS-31 | Application units bound to one external product's interface | Signal; exceptions | `logic-effects` | Duplicates the signals of `purposeful-ports` |
| CS-35 | Every caller repeats a check, a set-up or a recovery | Signal; exceptions | `caller-obligation` | Duplicates the signals of `define-errors-out-of-existence`, `state-environment-assumptions`, `one-owner-for-cleanup` and `assign-obligation-to-its-authority` |
| CS-36 | A concept with no owning type | Signal; exceptions | `caller-obligation` | Duplicates the signals of `carry-the-guarantee-in-the-value` |
| CS-37 | One task needs many small calls | Signal | `caller-obligation` | Duplicates the signals of `coarsen-a-chatty-interface` and `let-the-caller-name-the-response-content` |
| CS-40 | Units split more finely than they pay for | Signal; exceptions | `over-split` | Duplicates the signals of `merge-units-that-change-together`, `inline-a-function-into-its-only-caller` and `consolidate-deployment-keep-the-logical-boundary` |
| CS-41 | A unit that only forwards | Signal; exceptions | `over-split` | Duplicates one signal of `merge-units-that-change-together` |
| CS-42 | Structure built for a variation nobody uses | Signal; exceptions | `over-split` | Duplicates `catalogue-forces` CF-03 |
| CS-43 | Separately deployed units that change and release together | Signal; exceptions | `over-split` | Duplicates the signals of `consolidate-deployment-keep-the-logical-boundary` and `group-services-behind-a-domain-gateway` |
| CS-44 | One operation spans many units | Signal | `over-split` | Duplicates `catalogue-forces` CF-72 and CF-66 |
| CS-45 | Consumers must know how the system is partitioned | Signal; exceptions | `over-split` | Specialises `group-services-behind-a-domain-gateway` |
| CS-50 | A dependency cycle | Signal; exceptions | `dependency-tangle` | Duplicates the signals of `move-responsibility-to-break-a-cycle`, `slice-into-levels` and `give-peers-a-higher-level-owner` |
| CS-51 | The general depends on the specific | Signal; exceptions | `dependency-tangle` | Specialises `invert-a-dependency` and `move-responsibility-to-break-a-cycle` |
| CS-52 | A dependency the interface does not declare, or that cannot be replaced | Signal; exceptions | `dependency-tangle` | Duplicates the signals of `make-inputs-explicit` and `break-a-dependency-to-create-a-test-seam` |
| CS-53 | An interface wider than any one client group needs | Signal | `dependency-tangle` | Duplicates the signals of `give-each-client-group-its-own-interface` |
| CS-54 | A dependency against stability or against the declared layering | Signal; exceptions | `dependency-tangle` | Specialises `restrict-dependencies-to-declared-paths` and `invert-a-dependency` |
| CS-55 | A unit through which change propagates | Signal; exceptions | `dependency-tangle` | Specialises `split-by-reason-for-change` and `give-each-client-group-its-own-interface` |
| CS-60 | Interactions hidden in a shared channel or held by a central hub | Exceptions | `implicit-composition` | Specialises `insert-an-intermediary` and `orchestrate-the-flow`: their failure modes |
| CS-70 | Signs that an existing system resists the move, and when to leave it alone | Exceptions | `transition-obstacle` | Specialises the signals and contraindications of the transition entries |
| CS-80 | No stated compatibility promise | Signal | `missing-decision` | Duplicates `state-the-compatibility-promise` |
| CS-81 | A remote call with no stated failure rule | New entry, or unmapped | `missing-decision` | New; overlaps `put-distribution-in-the-interface` and `insert-an-intermediary` |
| CS-82 | A division or a responsibility that nobody decided or owns | Signal | `missing-decision` | Duplicates `catalogue-forces` CF-91 |
| CS-U1 | Deployment, operations and observability | Unmapped | unmapped | Proposed unmapped; bears on `consolidate-deployment-keep-the-logical-boundary` |
| CS-U2 | Resilience, capacity and performance | Unmapped | unmapped | Proposed unmapped, as `catalogue-forces` CF-U1 |
| CS-U3 | Organisation, process and adoption | Unmapped | unmapped | Proposed unmapped, as `catalogue-moves` CM-U4 and `catalogue-forces` CF-U2, CF-U4 |
| CS-U4 | Security | Unmapped | unmapped | Proposed out of scope |

**Record form.** Each record opens with its note against the catalogue, then
gives the fields of the Scope section in a fixed order. **Evidence** closes
each record with the letter for each source's own support.

### 3.1 `shared-decision`

#### CS-01 One kind of change edits several units

**Duplicates the signals of `hide-a-changeable-decision` and
`merge-units-that-change-together`**, which both list a change that lands on
several units, the second under the name shotgun surgery. The mining adds the
sources' own recognition text, the choice of remedy by case, and the evidence
that the two ways of detecting it find different things.

- **Sources.**
  - FOW: Shotgun Surgery (ch. 3; full).
  - JM: Shotgun Surgery (entry `shotgun-surgery`; full). KER: Shotgun Surgery
    and Solution Sprawl (sheet; summary).
  - MANT: the Change Preventers group (2003 paper §3.3; full).
  - GAR: Scattered Parasitic Functionality (QoSA §5.2; full). AZ: Scattered
    Functionality (§IV.5; full).
  - MAR: Rigidity (2000 paper, p. 2; full). APOSD: change amplification
    (extract, OCR; summary).
  - RFDS: Broken Modularization (summary sheet; summary). TAX: Shotgun
    Surgery `SS`, Broken Modularization `BM`, Scattered Parasitic
    Functionality `SPF` (entries; full, thin).
  - IRC: Responsibility spread (smell index; full).
  - T19: lesson learned 4 (§1.5; full). RMIO: design-time coupling at every
    scale (force page; full).
- **Kinds.** `shared-decision`; `over-split` where the units share nothing
  that one owner could not hold (see CS-43 for the deployed form).
- **Signal.**
  - FOW: "You whiff this when, every time you make a change, you have to make
    a lot of little edits to a lot of different classes."
  - MAR: "Rigidity is the tendency for software to be difficult to change,
    even in simple ways. Every change causes a cascade of subsequent changes
    in dependent modules."
  - GAR: "Scattered Parasitic Functionality describes a system where multiple
    components are responsible for realizing the same high-level concern and,
    additionally, some of those components are responsible for orthogonal
    concerns."
  - T19: "developers should be alerted if they need to have deep knowledge of
    the internal details of other services or if changes in a microservice
    require changes in another microservice."
  - MANT states the norm both this candidate and CS-03 break: "the classes
    and the possible changes need to have a one-to-one relationship".
- **Recognition.**
  - By history. HIST13 detects it from co-changing methods and says why
    structure alone will not do: "it is quite difficult to identify
    characteristics of such a smell solely based on code analysis", because
    the smell is defined by one change triggering many others.
  - By a merge test. GAR: "The three components in Figure 4 cannot be
    combined without creating a component that deals with more than one
    clearly-defined concern." Where that holds, the concern needs an owner of
    its own; where it does not, the units can be merged.
  - By concern mining. AZ reports that one tool counts accesses to external
    components and another clusters by topic model, and concludes "The
    detection of this smell depends on the definition of concern on which the
    tool relies."
- **False positives.**
  - *Agreement.* HIST13: its history detector and a structural rule shared
    none of the correct instances of Shotgun Surgery or of Divergent Change,
    and the structural rule found none of the hand-identified Shotgun Surgery
    instances. The oracle was built by two Master's students.
  - *Judged intended.* DINU26: of 20 Scattered Functionality detections on
    one mature library, 13 were judged intended designs, 5 partly valid and 2
    genuine, by one expert. AFLPM20: 2 of 3 judged instances were harmless,
    because the smell assumes units organised by feature and "smells like
    Scattered Functionality, Insufficient Package Cohesion and Feature
    Concentration are meant to point out defects in a package-by-feature [27]
    organization which is desirable in some cases, but not when the actual
    design is layered."
  - *Metric form.* AF16: the metric form of Shotgun Surgery (a method with
    many callers) fires on accessors: "As an established pattern in Java
    beans, getters and setters can be safely excluded from being Shotgun
    Surgery, especially when they are in the simplest canonical form."
  - *Effect.* SJOBERG13: "the significant effect for God Classes and the
    small effect for Shotgun Surgery disappeared when we adjusted for file
    size." That study measured effort per file, and its authors note that
    "other types of smells may hinder maintenance outside of a particular
    file’s scope."
  - *Rarity.* HIST13's oracle held four Shotgun Surgery instances across the
    systems studied.
- **Remedy.** The sources name four, each with its case:
  - Bring the pieces under one owner. FOW: "In this case, you want to use
    Move Function (198) and Move Field (207) to put all the changes into a
    single module." This is `hide-a-changeable-decision` where the pieces
    encode one decision, and `place-a-responsibility-with-the-data-it-uses`
    where they compute from one unit's data.
  - Merge first. FOW: "A useful tactic for shotgun surgery is to use inlining
    refactorings, such as Inline Function (115) or Inline Class (186), to
    pull together poorly separated logic." This is
    `merge-units-that-change-together`.
  - Put a phase between. FOW: "Split Phase (154) is often useful here if the
    common functions can combine their output for a consuming phase of
    logic." This is `split-into-phases`.
  - Give a cross-cutting concern its own unit. GAR, for status reporting
    spread over the Linux kernel: "more maintainable solutions exist, such as
    implementing a monitoring connector to exchange status reporting data or
    creating an aspect [27] for status reporting."
- **Exceptions.**
  - GAR: "One situation where scattered functionality is acceptable is when
    the SharedConcern needs to be provided by multiple off-the-shelf (OTS)
    components whose internals are not available for modification."
  - MGCM13, on its one example system: "it turns out that concern 3 has the
    scattered functionality decay instance because all components communicate
    through messages—an example where the decay instance is not necessarily a
    problem with the system’s design."
  - FOW accepts the merged result as a stage: "we aren’t afraid of creating
    something large as an intermediate step to reorganization".
  - JM names over-splitting as a cause, which makes this the cost of curing
    CS-03 too hard: the entry cites Wake for an "overzealous attempt to
    eliminate Divergent Change".
- **Contributes to.** *Inference.*
  - `hide-a-changeable-decision` and `merge-units-that-change-together`: the
    co-change form of the signal, with HIST13 as evidence that a call-count
    metric is not the same signal.
  - `merge-units-that-change-together`: GAR's merge test as a near miss
    (units that change together and cannot be merged without mixing
    concerns), and the off-the-shelf exception as a contraindication whose
    alternative is to leave the structure.
  - `split-by-reason-for-change`: over-splitting as a failure mode, with this
    signal as how it shows.
- **Empty.** No source measures the effect of removing the structure. No
  study has a system's own developers judge detected co-change instances
  (§6).
- **Evidence.** A for FOW, JM, KER, MAR, APOSD, RFDS, TAX, IRC, RMIO and AZ;
  R for GAR; M for T19 and MANT.

#### CS-02 Units that change together with no declared dependency

**Duplicates one signal of `hide-a-changeable-decision`** ("units change
together without being structurally close, which co-change history can
show"). The mining adds the formal predicate, its thresholds and the figures
that show how weakly it discriminates.

- **Sources.**
  - MO: Implicit Cross-module Dependency (2015 §III.B.2; full) and Modularity
    Violation Group (2019 §3.2.2; full).
  - AZ: Implicit Cross-module Dependency (§IV.11; full). TAX: `CROSSM` and the
    grammar smell Soulmates `GDS` (entries; full, thin).
  - RMIO: the hidden form of lockstep change (a 2020 post; full) and the
    detection advice (2023 and 2025 posts; full).
  - MGCM13: a sentence of the 2013 paper (full).
- **Kinds.** `shared-decision`.
- **Signal.**
  - MO 2015: "If, for all the files in m1 , there is no structural relation
    with any of the files in m2 , but there exist files in m1 which change
    together with one or more files in m2 more than cochangethr times, then
    we consider the two modules follow a Implicit Cross-module Dependency
    pattern."
  - AZ gives the reading: "the highlighted correlation between two, or more,
    classes that seem to change together can be employed to discern a single
    responsibility that has been split among more than one class."
  - RMIO: "those modules would need to be changed in lockstep even though
    there were no interface changes."
- **Recognition.** A co-change count over the revision history, set against
  the absence of a structural relation. MO 2015 used a threshold of four
  co-changes ("In this work we assume cochangethr to be 4."); MO 2019 lowered
  it ("Here, we uniformly assume a cochangethr of 2."). RMIO gives the
  practitioner's form: "If you regularly see JIRA (for example) issues that
  are implemented by commits for the same group of services, then that’s an
  indication of tight design-time coupling."
- **False positives.**
  - *Judged.* MO 2015 showed one instance of the nine detected in a
    commercial system to its architect, who confirmed it: it "revealed a
    fundamental problem that was not detectable by other tools. This revealed
    a poor design decision that caused a large number of co-changes among
    files that had no structural relationship."
  - *Selectivity.* In MO 2019, with the threshold at two, the pattern flags
    between 47% and 58% of the files of several projects (Table 2, as the
    pass read it). A signal that half a code base carries selects little.
  - *Effect.* In MO 2015 it is the weakest of the four patterns measured, and
    its files are less bug- or change-prone than average on at least one
    measure in four of ten projects (Table VIII, as the pass read it).
  - *Wording.* The sources hedge: MO, "The more often two structurally
    unrelated files change together, the more likely that there are implicit
    dependencies between them"; AZ, classes "that seem to change together".
  - *History is needed.* MO 2015: "for projects where this information is not
    available, it is impossible to detect these architecture issues."
- **Remedy.** MO 2015 says only that such modules "have harmful implicit
  dependencies that should be removed". RMIO's rule is the positive form: "a
  business rule should be implemented by a single module. Also, business
  rules that often change together should also be implemented by a single
  module."
- **Exceptions.** None stated. MO 2015 qualifies its own claim with "in many
  of these cases".
- **Contributes to.** *Inference.* `hide-a-changeable-decision`: the
  predicate as the observation behind its co-change signal, with the
  threshold stated, and the selectivity figures as the reason the signal
  needs the entry's change-axis precondition before it means anything.
- **Empty.** No remedy with steps; no exception; no precision figure.
- **Evidence.** M for MO; A for AZ, TAX and RMIO.

#### CS-03 One unit changes for several unrelated reasons

**Duplicates the signals of `split-by-reason-for-change`**, which carries
divergent change as an alias and cites Fowler's Large Class. The mining adds
the remedy's branches, the detector evidence and a limit on when the signal
can be read at all.

- **Sources.**
  - FOW: Divergent Change (ch. 3; full). JM: Divergent Change (entry; full).
    KER: Divergent Change (sheet; summary).
  - JOT13 and RFDS: Multifaceted Abstraction (§5.1.12; book 3.4; condensed
    entry and summary). TAX: `DC3`, `MA2` (entries; full, thin).
  - MAR: a class with more than one responsibility (SRP chapter; full).
  - RIEL: non-communicating behaviour, #3.4 and #2.8 (list; statement only).
  - IRC: Low cohesion, Change log jitter, Data lifetime mismatches,
    Insufficient changeability (smell index; full).
  - SAHP: a service that is hard to name (ch. 7; full).
- **Kinds.** `shared-decision`.
- **Signal.**
  - FOW: "Divergent change occurs when one module is often changed in
    different ways for different reasons."
  - RFDS: "This smell arises when an abstraction has more than one
    responsibility assigned to it."
  - IRC: "The operations in the endpoint deal with multiple, not necessarily
    related domain concepts. Consequently, the endpoint has more than one
    reason to change during its evolution."
- **Recognition.**
  - From the change history, as a maintainer can recite it. FOW: "I will have
    to change these three functions every time I get a new database; I have
    to change these four functions every time there is a new financial
    instrument". IRC: "The operation has been, and continues to be, modified
    frequently, according to the commit logs kept by the version control
    system."
  - From internal structure. RIEL #3.4: "Beware of classes which have too
    much non-communicating behavior, i.e. methods which operate on a proper
    subset of the data members of a class." The design-smell detector tests a
    cohesion metric above 0.80 on a type with at least seven fields and
    methods (Sharma et al. 2020, §4.3.3).
  - From a naming test. SAHP: "if a service is too hard to name because it’s
    doing multiple things, then consider breaking apart the service."
- **False positives.**
  - *Agreement.* HIST13 found 14 instances by hand in five systems. Its
    history detector reached 73% precision and 79% recall on them; a
    structural rule reached 20% and 7%, and the two detectors shared none of
    the correct instances.
  - *Frequency under a metric rule.* Multifaceted Abstraction is 0.3% of the
    design smells the co-author's detector found in 1,988 repositories
    (Sharma et al. 2017, Table II). The rule and the smell's reputation as
    common do not meet.
  - *Subjectivity.* SAHP on its own test: "Because “single purpose” is left
    for individual opinion and interpretation, it is difficult to know whether
    to break apart this service or not."
- **Remedy.** FOW conditions the split on how the two concerns relate:
  - "If the two aspects naturally form a sequence—for example, you get data
    from the database and then apply your financial processing on it—then
    Split Phase (154) separates the two with a clear data structure between
    them." This is `split-into-phases`.
  - "If there’s more back-and-forth in the calls, then create appropriate
    modules and use Move Function (198) to divide the processing up." This is
    `split-by-reason-for-change`.
- **Exceptions.**
  - The signal is not available early. FOW: "context boundaries are usually
    unclear in the early days of a program and continue to shift as a
    software system’s capabilities change."
  - Responsibilities may have to share a unit. MAR: "This is not desirable,
    but it may be necessary. There are often reasons, having to do with the
    details of the hardware or OS, that force us to couple things that we’d
    rather not couple."
  - SAHP adds a check on the remainder: after any split, see whether the
    left-over functionality still coheres (ch. 7; `catalogue-forces` CF-07).
- **Contributes to.** *Inference.*
  - `split-by-reason-for-change`: FOW's recitation as the form its
    change-history signal takes; MAR's forced coupling as a contraindication,
    with splitting the interfaces and leaving the implementation as the
    alternative MAR gives (CS-53); the early-days limit as a reason its
    observed-divergence precondition may be unknown, not failed.
  - `split-into-phases`: FOW's sequence condition as a signal that routes a
    divergent-change observation to it.
- **Empty.** No effect measurement for this smell alone; the effect studies
  pool it with size smells (CS-04).
- **Evidence.** A throughout; M for the detector figures.

#### CS-04 One unit holds most of the behaviour, or is very large

**Specialises `split-by-reason-for-change`.** Size and concentration are how
catalogues and detectors usually find a unit with several responsibilities,
and they are the signal with the most evidence against acting on sight. The
catalogue's split entries do not list size as a signal, and this candidate
argues that they should not.

- **Sources.**
  - FOW: Large Class (ch. 3; full). JM: Large Class, which absorbs seven
    other names (entry; full). KER: Large Class (sheet; summary).
  - AP: The Blob (web table and slides; summary). RIEL: god classes, #3.2 and
    #3.1 (list; statement only). OORP: god class (Split Up God Class; full).
  - JOT13: Large Abstraction, Controlling Abstraction (§5.1.9, §5.1.11;
    condensed). RFDS: Insufficient Modularization (book 5.2; summary).
  - AZ: God Component (§IV.6; full). GAR: Brick Concern Overload (MGCM13;
    full). TAX: God Class `GC`, The Blob `BL`, Large Class `LC`, Too Large
    Packages/Subsystems `TLP`, Feature Concentration `AFC` (entries; thin).
  - T19: Megaservice (Table 1.2; full). TI20: Mega Microservice (§4.1.3;
    full). SBA: Megaservice, Bloated Service (repository; secondary for T18).
  - IRC: God endpoint (smell index; full). ZIM: an overloaded component
    (slides; full).
- **Kinds.** `shared-decision`.
- **Signal.**
  - AP: "Procedural-style design leads to one object with numerous
    responsibilities and most other objects only holding data."
  - RFDS: "This smell arises when an abstraction exists that has not been
    completely decomposed, and a further decomposition could reduce its size,
    implementation complexity, or both."
  - T19: "A service that does a lot of things. A monolith."
  - AZ: "this smell indicates that a component implements an excessive number
    of concerns and accumulates too much control."
- **Recognition.** The sources disagree on what to count.
  - By name and role. RIEL #3.2: "Do not create god classes/objects in your
    system. Be very suspicious of an abstraction whose name contains Driver,
    Manager, System, or Subsystem."
  - By change. OORP: "changes to the system always result in changes to the
    same class."
  - By size. One detector flags a class above 27,000 lines or a package above
    30 classes, another a type with more than 20 public methods, 30 methods
    or a weighted method count of 100; a third counts concerns by topic model
    (AZ §IV.6; Sharma et al. 2020, §4.3.11).
  - By ownership. T19: "Several business processes implemented in the same
    service. Service composed by several modules, and developed by several
    developers, or several teams".
  - By clients. FOW: "The clients of such a class are often the best clue for
    splitting up the class. Look at whether clients use a subset of the
    features of the class. Each subset is a possible separate class."
- **False positives.** This is the best-studied family (§4.6), and the
  studies do not agree.
  - *Judged intended.* VAUCHER09 tracked detected God classes through the
    history of two systems: "in some cases, a GC is created by design as the
    best solution to a particular problem because, for example, the problem
    is not easily decomposable or strong requirements on efficiency exist."
    In Xerces "91 (66%) showed no significant variations and followed the
    constant stereotype. 16 GCs (12% corresponding to improvement trends)
    were corrected by developers." Of the constant group, "82% of the classes
    from this group were playing roles in at least one of the following
    design patterns: Abstract Factory, Adapter, Observer, and Prototype."
    AF16 names the cases: a visitor with many operations, a class that
    implements a large toolkit interface, generated parsers and model
    classes, a faithful port. AFLPM20: 2 of 4 judged God Components were
    harmless, one "a package that contains many classes hierarchically
    organized in that package to avoid boilerplate code". SAS21: "The two
    architects, instead, expressed some skepticism when discussing its
    importance and disregarded it as they saw no added technical value in
    splitting a GC."
  - *Agreement.* AFBZ12: two detectors' agreement on God Class ranged from
    0.23 to 0.62 (kappa) on one system, and one tool's set contained the
    other's: 7 classes against 46 of 295. PAIVA17, against an expert list:
    "The reference list has only 12 God Classes", where the tools reported
    98, 33 and 20; precision ran from 8% to 78% by tool and system. SS18
    notes that the literature holds three different definitions of the term.
  - *Effect, against.* SJOBERG13: "None of the 12 investigated smells was
    significantly associated with increased effort after we adjusted for file
    size and the number of changes", and "reducing the amount of
    functionality in one file (for example, refactoring a God Class) will
    also lead to a higher number of total files or larger other files."
    ABBES11: "the occurrence of one antipattern does not significantly
    decrease developers’ performance while the combination of two
    antipatterns impedes significantly developers."
  - *Effect, for.* KHOMH12: classes in antipatterns are more change- and
    fault-prone, and "size alone cannot explain the higher odds". PALOMBA18,
    comparing the same class with and without the smell: "an increase of
    +283% of the change-proneness median value (46 vs 12)." PALOMBA14:
    developers do see it: "Smells related to complex/long source code are
    generally perceived as an important threat by developers."
  - *What tracks severity.* AFLPM20: "God Component’s instances did not show
    a link between the severity and the number of classes contained in the
    package even considering only true positives instances, but we
    identified a relationship between the developers’ severity perception and
    the Lack Of Component Cohesion of the affected package."
- **Remedy.** Split by the clients' uses (FOW, above); move behaviour to the
  data-holding collaborators (AP; OORP, already cited in
  `place-a-responsibility-with-the-data-it-uses`); or leave the unit and
  change its interface. OORP gives the condition for the last: "If the god
  class consists of stable, legacy code that rarely needs to be extended or
  modified, then refactoring it is a questionable investment of effort", and
  where it is the clients that change, "Then the clients should be shielded
  from the god class since it is not presenting a clean interface."
- **Exceptions.**
  - Stable code (OORP, above). Secondary (course notes on RFDS): a system's
    few key classes and generated code may stay large.
  - The split has costs. OORP: "Splitting up a god class is a long, slow and
    tedious process."; "Maintainers will no longer be able to go to a single
    god class to locate behavior to fix."; "The number of classes will
    increase."
  - A bad split trades one smell for another. AZ: "through a poor
    refactoring process, it is possible to separate the concern into several
    classes that use or are used by the God Component. Therefore, the
    problematic class is no longer a God Component (because the concern has
    been spit), but it will become a Hub-Like class, for all the dependencies
    that are generated during the refactoring process." VAUCHER09: "The
    correction of a GC may also move the problem to a different class."
  - A large unit need not disturb others. AZ: "the Modularity principle is
    violated because of the lack of separation of concerns but the dependency
    structure is healthy because the change in the God Component does not
    promote changes in other classes."
  - At service scale the opposite fault is one step away. TI20 warns that
    splitting must not produce nano services, and that merging must "not
    become Mega Services" (CS-40).
- **Contributes to.** *Inference.*
  - `split-by-reason-for-change`: a near miss. A unit that is large, central
    or named Manager, with no two reasons for change shown, resembles the
    entanglement and does not meet the predicate; VAUCHER09 and SJOBERG13
    supply the fact that tells them apart (history: a unit that became large
    against one that was created so). The contraindication for stable code,
    with OORP's alternative of shielding the clients, which is
    `give-each-client-group-its-own-interface` or `purposeful-ports` by
    case. AZ's hub as a failure mode.
  - `place-a-responsibility-with-the-data-it-uses`: AP's form of the signal
    (one unit acts, its neighbours only hold data), which the entry's "data
    container" signal states from the other side.
- **Empty.** No source gives a size at which a unit should be split that
  survives a second source. FOW refuses to give one (§4.1).
- **Evidence.** A for the catalogues; R for OORP; M and X for the studies.

#### CS-05 Behaviour sits apart from the data it uses

**Duplicates the signals of `place-a-responsibility-with-the-data-it-uses`**,
which names feature envy and the data container. The mining adds the
exceptions, which the sources state more fully than for any other smell, and
the detector evidence.

- **Sources.**
  - FOW: Feature Envy, Data Class (ch. 3; full). JM: Feature Envy, Fate over
    Action (entries; full). KER: Feature Envy, Data Class (sheet; summary).
  - JOT13: Envious Abstraction, Passive Abstraction (§5.1.13, §5.1.2;
    condensed). RFDS: Broken Modularization (book 5.1; summary).
  - OORP: data containers (Move Behavior Close to Data; full).
  - RIEL: many accessor methods, #3.3 (list; statement only).
  - TAX: Feature Envy `FE`, Data Class `DC4` (entries; thin). SBA: Data
    Service, CRUDy Interface (repository). MANT: the Couplers group.
- **Kinds.** `shared-decision`.
- **Signal.**
  - FOW: "A classic case of Feature Envy occurs when a function in one module
    spends more time communicating with functions or data inside another
    module than it does within its own module."
  - RFDS: "This smell arises when data and/or methods that ideally should
    have been localized into a single abstraction are separated and spread
    across multiple abstractions."
  - RIEL #3.3: "Beware of classes that have many accessor methods defined in
    their public interface, many of them imply that related data and behavior
    are not being kept in one place."
- **Recognition.** OORP: "Duplicated client code that manipulates data of
  separate provider classes." The design-smell detector finds only the
  data-holder form, a type with no methods and at least five fields: "We only
  detect the first variant of the smell."
- **False positives.**
  - *Agreement.* AFBZ12: two Feature Envy detectors agreed at chance (kappa
    between −0.02 and 0.14); in one version one tool flagged 7 methods and the
    other 64, with 5 in common. PAIVA17: "There are no instances of Feature
    Envy in Health Watcher. However, JSpIRIT reported the highest number of
    methods, reporting 111 methods, while JDeodorant reported 90 and inFusion
    reported 48."
  - *Effect.* PALOMBA18: no rise in change-proneness while a class has
    Feature Envy; fault-proneness rose. SJOBERG13: associated with effort
    before adjustment for size and changes, not after. For data classes, AF16
    reports that "several reports conclude that this smell has only little
    negative impact on maintainability of the subject class".
  - *Perception.* PALOMBA14 puts Feature Envy among the smells whose
    perception depends on the case.
  - *OORP's own doubt.* "It may not be clear whether client code really
    should be moved to the data provider."
- **Remedy.** Move the behaviour to the data. FOW: "The heuristic we use is
  to determine which module has most of the data and put the function with
  that data." For a data class: "Look for where these getting and setting
  methods are used by other classes. Try to use Move Function (198) to move
  behavior into the data class." The admitted entry holds this move.
- **Exceptions.** The sources agree on more exceptions here than anywhere
  else, and several are patterns the catalogue itself may recommend:
  - Behaviour kept apart because it changes apart. FOW: "The fundamental rule
    of thumb is to put things together that change together. Data and the
    behavior that references that data usually change together—but there are
    exceptions." and "Of course, there are several sophisticated patterns that
    break this rule. From the Gang of Four [gof], Strategy and Visitor
    immediately leap to mind." AF16 says the same of visitors, and AFBZ12:
    "a Visitor relocates on purpose some code outside the class where it
    would naturally belong".
  - A record that is a hand-off. FOW: "one of the best exceptions is a record
    that’s being used as a result record from a distinct function
    invocation." and "A good example of this is the intermediate data
    structure after you’ve applied Split Phase (154)."
  - A transfer object at a remote boundary. AF16: "The combination of
    attributes in a single entity improves performance of remote data
    transfers, which is often a critical factor that outweighs the
    detrimental effects of the code smell." JM: "Data Transfer Objects (DTO)
    are not uncommon with the dominance of web-based applications and
    communications over API." SS18 uses this as its worked case of a smell
    that "is not a quality problem because it is the result of a conscious
    design decision".
  - Units one cannot or should not change. OORP: "It is almost always a bad
    idea to modify generated classes, since you will lose your changes if the
    code ever needs to be regenerated."; library classes; configuration and
    mapping classes; and collections, which "are really designed as data
    providers."
  - The move has a cost. OORP: "If the moved behavior also accesses client
    data, turning these accesses into parameters will make the interface of
    the provider more complex and introduce explicit dependencies from the
    provider to the client."
- **Contributes to.** *Inference.*
  `place-a-responsibility-with-the-data-it-uses`: near misses (a visitor or
  strategy; the intermediate record of `split-into-phases`; a transfer object
  at a boundary that `coarsen-a-chatty-interface` creates), each with the
  source's distinguishing fact; contraindications for generated and external
  units; and the detector evidence against treating a tool's flag as the
  signal. The entry's change-axis condition already carries FOW's rule.
- **Empty.** No source says how to tell a hand-off record from a data class
  that is missing its behaviour, other than immutability (FOW: "A key
  characteristic of such a result record is that it’s immutable (at least in
  practice).").
- **Evidence.** A for the catalogues; R for OORP; M for the studies.

#### CS-06 The same case analysis is repeated at several sites

**Duplicates the signals of `replace-type-dispatch-with-variant-units`**,
which was adapted from OORP's type-check patterns. The mining adds the
sources' stop conditions, which are unusually explicit.

- **Sources.**
  - FOW: Repeated Switches; first edition, Switch Statements (ch. 3; full).
    JM: Conditional Complexity (entry; full). KER: Switch Statement,
    Conditional Complexity (sheet; summary).
  - OORP: self type checks, client type checks, conditionals over state
    (Transform Conditionals to Polymorphism; full).
  - JOT13: Missing Hierarchy, Unexploited Hierarchy (§5.4.2, §5.4.3;
    condensed). RFDS: Missing Hierarchy, Unexploited Encapsulation (book 6.1,
    4.4; summary).
  - MAR: selection on a type code, the Open Closed Principle (2000 paper;
    full). RIEL: explicit case analysis, #5.12 and #5.13 (list).
  - TAX: Switch Statement `SS2`, Type Queries `TQ`, Missing Hierarchy `MH`,
    Unexploited Encapsulation `UE` (entries; thin).
- **Kinds.** `shared-decision`.
- **Signal.**
  - FOW: "So we now focus on the repeated switch, where the same conditional
    switching logic (either in a switch/case statement or in a cascade of
    if/else statements) pops up in different places."
  - RFDS: "This smell arises when client code uses explicit type checks
    (using chained if-else or switch statements that check for the type of
    the object) instead of exploiting the variation in types already
    encapsulated within a hierarchy."
- **Recognition.** OORP: "Look for long methods with complex decision
  structures on some immutable attribute of the object that models type
  information." The design-smell detector counts the
  types tested in one method. The authors wrote their own scripts for it,
  since general tools miss both forms (their interview).
- **False positives.** HALL14: "Switch Statements had no effect on faults in
  any of the three systems". OORP on detection: "Since the requisite
  subclasses do not yet exist, it can be hard to tell when conditionals are
  being used to simulate multiple types." No study judges detected instances.
- **Remedy.** One unit per variant, which the admitted entry holds. FOW's
  first edition gives a second remedy for the small case: "If you only have a
  few cases that affect a single method, and you don’t expect them to change,
  then polymorphism is overkill. In this case Replace Parameter with Explicit
  Methods (285) is a good option." That is
  `split-an-operation-on-its-dispatch-flag`.
- **Exceptions.**
  - A single switch is not the smell. FOW: "Even in our more wild-eyed youth,
    we were never unconditionally opposed to the conditional." MANT's page
    adds that a switch "might be considered acceptable or even good design in
    procedural programming".
  - Few sites, fixed set. OORP: "Explicit type checks are not always a
    problem and we can sometimes tolerate them."
  - The conditional keeps the variants in one place. OORP: "Case statements
    group all the variants into a single place instead of spreading the
    different cases across different classes. However, they lead to design
    that is less flexible if the case statement appears in more than one
    place." and, of the remedy, "All the behaviors are now dispersed into
    multiple but related abstractions, so getting an overview of the behavior
    may be more difficult."
  - Well-understood state machines. OORP: "In certain domains, such as
    parsers, table-driven behavior, encoded as conditionals over state, are
    well-understood, and factoring out the state objects may just make the
    code harder to understand, and hence to maintain."
  - A frozen provider. OORP: "If the provider hierarchy is frozen" the
    behaviour cannot move to it.
  - Class count. OORP: "If you have 20 different algorithms you may not want
    to have 20 new classes each with only one method."
  - Secondary (course notes on RFDS): a type test at the point where outside
    input is turned into objects, or inside a factory, may stay.
  - The limit on the principle. MAR: "100% closure is not attainable.
    Closure must be strategic."
- **Contributes to.** *Inference.* `replace-type-dispatch-with-variant-units`:
  the contraindications above, each with its alternative (leave the
  conditional; split the operation on its flag); the factory and the parser
  as near misses. The entry's predicate already requires two or more
  dispatching sites, which is the sources' main guard.
- **Empty.** No measured effect of the move.
- **Evidence.** A; R for OORP.

#### CS-07 The same logic or concept has more than one owner

**Duplicates the signals of `unify-variants-into-a-general-unit`**, and
**conflicts in part with it**: two of the studies read here find that most
duplication is deliberate or harmless. The catalogue already holds the
opposite moves (`duplicate-a-small-piece-to-cut-a-dependency`,
`inline-a-wrong-abstraction-into-its-callers`); the mining supplies evidence
for the choice between them.

- **Sources.**
  - FOW: Duplicated Code; Alternative Classes with Different Interfaces (ch.
    3; full). JM: Duplicated Code, Oddball Solution, Alternative Classes with
    Different Interfaces (entries; full). KER: Duplicated Code, Oddball
    Solution (sheet; summary).
  - AP: Cut-and-Paste Programming; Reinvent the Wheel (web tables; summary).
  - JOT13 and RFDS: Duplicate Abstraction; Unfactored Hierarchy (§5.1.8;
    book 3.7, 6.3; summary). OORP: duplicated code (Detecting Duplicated
    Code; full).
  - SBA: Duplicated Service, Stovepipe Service (repository). IRC: Synonyms
    for single concept (smell index; full). ZIM: different data access
    implementations (ART; full). APOSD: code duplication (slides; name).
  - TAX: `DA`, `UH2`, `CPP` and the duplication entries (thin).
- **Kinds.** `shared-decision`.
- **Signal.**
  - FOW: "If you see the same code structure in more than one place, you can
    be sure that your program will be better if you find a way to unify
    them."
  - RFDS: "This smell arises when two or more abstractions have identical
    names or identical implementation or both."
  - JM: "If a similar problem is solved differently in different parts of the
    project, it is an Oddball Solution."
- **Recognition.** Clone detection. OORP: "Browsing the code is not an
  effective way of discovering duplication; you will only find duplicated
  code by accident." The design-smell detector flags exact clones of more
  than 20 lines, chosen "to avoid detecting smaller auto-generated code
  snippets as clones."
- **False positives.**
  - *Judged intended.* KAPSER08, sampling clone pairs in two C systems and
    judging each: "as many as 71% of the clones could be considered to have a
    positive impact on the maintainability of the software system." The share
    judged good ran from 33% to 71% by system and clone length, and it varied
    by the reason for the copy: platform variants and boiler-plate were
    mostly sound, while "Parameterized code clones were considered harmful
    76% of the time in the sample of small clones". One judge, an author.
    DINU26: all 25 detections of a similarity-based "redundant abstraction"
    rule were judged intended.
  - *Effect.* RAHMAN12: "the great majority of bugs are not significantly
    associated with clones. Second, we find that clones may be less defect
    prone than non-cloned code." WAGNER16, on inconsistent clones only: "Of
    the type-3 clones, 17 % contain faults."
  - *Behaviour.* HAN22: "Of the code smells that reviewers suggested
    ignoring, duplicated code makes up the majority".
  - *Agreement.* AFBZ12: two duplicate detectors' agreement ran from 0.00 to
    0.50 (kappa), and exact text matching also flags runs of accessors.
  - *Scope.* AF16: duplication in generated code is not the smell; exclude
    generated folders.
- **Remedy.** Unify, which the admitted entry holds. FOW's first edition
  frames the placement choice: "You have to decide where the method makes
  sense and ensure it is there and nowhere else." For two units with the same
  role and different interfaces, FOW moves behaviour "until the protocols
  match".
- **Exceptions.**
  - Understand the copy first. KAPSER08: "a manager should try to understand
    the reason behind the duplication before deciding what action (if any) to
    take."
  - Different applications. OORP: "If both the old and new pieces of code
    belong to different applications, the harm is minimal."
  - Different contexts under one name. IRC, before merging two endpoints: "A
    domain-driven approach such as Context Mapping help decide whether
    endpoints truly belong to different Bounded Contexts or should be
    merged."
  - Separately released units. SBA: "In Microservices on the other, you
    consciously allow duplication to exist up to a certain degree, because it
    reduces coupling and dependencies in your system." See CS-08.
  - One fragment, three readings. The design-smell authors ask of a single
    example: "Could it be Duplicate Abstraction, Unfactored Hierarchy, or
    Unnecessary Abstraction smell?"
  - Secondary (course notes on RFDS): duplication among sibling types must
    be tolerated where the language lacks the feature that would remove it.
- **Contributes to.** *Inference.*
  - `unify-variants-into-a-general-unit`: KAPSER08's clone kinds as a near
    miss (copies that exist for platform variation or experiment resemble
    variants of one concept and are not meant to change together), which the
    entry's shared-change condition already denies; the context-map check as
    a precondition observation.
  - `duplicate-a-small-piece-to-cut-a-dependency` and
    `inline-a-wrong-abstraction-into-its-callers`: KAPSER08 and RAHMAN12 as
    adjacent evidence that duplication is often the cheaper state. Neither
    study measures those moves.
- **Empty.** No study measures unifying.
- **Evidence.** A for the catalogues; R for OORP; M for the studies.

#### CS-08 Code shared between separately released units

**Duplicates `catalogue-forces` CF-09**, whose disposition already fed
`unify-variants-into-a-general-unit`, `duplicate-a-small-piece-to-cut-a-dependency`
and `merge-units-that-change-together`. The smell catalogues add a direct
disagreement about which way to go.

- **Sources.**
  - T19: Shared Libraries; Lack of Microservice Skeleton (Tables 1.3, 1.6;
    full). T18: Shared Libraries (name; secondary detail from Walker et al.).
  - TI20: Shared Libraries (§4.2.1; full). SBA: Stovepipe Service
    (repository).
  - SAHP: shared domain code (ch. 7; full; already CF-09).
- **Kinds.** `shared-decision`; `over-split`.
- **Signal.** T19: "Usage of shared libraries between different
  microservices." Harm: "Tightly couples microservices together, leading to a
  loss of independence between them. Moreover, teams need to coordinate with
  each other when they need to modify the shared library."
- **Recognition.** T19 flags any shared library. Walker et al.'s detector
  narrows it (secondary): "Clearly, some shared outside libraries will exist
  among the microservices; however, the focus should be on any in-house
  libraries."
- **False positives.** Walker et al. matched their own manual count on two
  benchmark systems (4 of 4, 2 of 2). No one who owned the systems judged the
  instances. T19: 8 of 27 interviewees reported it, median harm 4 of 10.
- **Remedy.** The sources point both ways.
  - Remove the sharing. T19: "Two possible solutions: 1) accept the
    redundancy to increase dependency among teams; 2) extract the library to
    a new shared service that can be deployed and developed independently by
    the connected microservices." (The word "dependency" is the source's; the
    sense is independence.) TI20: "Runtime assets should not be shared even
    at the cost of the DRY principle [31]".
  - Introduce the sharing. T19's own entry for repeated start-up code
    prescribes "introduction of a common code boilerplate". SBA's Stovepipe
    Service treats the duplication as the fault: "Common low level
    functionality such as logging or currency conversion is duplicated over
    several services."
  - Merge the units. SAHP: where shared domain code changes often, consider
    consolidating the services (CF-09).
- **Exceptions.** SAHP supplies the discriminator the smell catalogues lack:
  "Not all uses of shared code drive granularity integration. For example,
  infrastructure-related cross-cutting functionality such as logging,
  auditing, authentication, authorization, and monitoring that all services
  use is not a good driver for putting services back together". TI20 states
  the benefit of sharing: "Sharing libraries among microservices is useful to
  ensure consistency and have a single location where to update a library."
- **Contributes to.** *Inference.* Nothing beyond CF-09's dispositions,
  except: T19's interview count and harm rank as evidence that practitioners
  report the signal and rate it low; and the T19 pair (Shared Libraries
  against the missing skeleton) as a recorded disagreement inside one
  catalogue (§4.8).
- **Empty.** No source says how much change to the shared code makes sharing
  the worse option, beyond SAHP's "frequent".
- **Evidence.** M for T19 and TI20; A for SBA and SAHP.

#### CS-09 A client reaches its supplier through a chain of other units

**Duplicates the signals of `hide-a-delegate-behind-its-server`**, which
names the message chain. The mining adds the trade-off with CS-41, which every
source states, and the strongest false-positive figure in the register.

- **Sources.**
  - FOW: Message Chains (ch. 3; full). JM: Message Chain, Tramp Data
    (entries; full). KER: Message Chains (sheet; summary).
  - OORP: navigation code (Eliminate Navigation Code; full).
  - MANT: the Encapsulators group (2003 paper §3.5; full).
  - TAX: Message Chains `MC`; the performance smell Circuitous Treasure Hunt
    `PCTH` (entries; thin). JOT13 lists message chains as a variant of
    Envious Abstraction.
- **Kinds.** `shared-decision`.
- **Signal.** FOW: "You see message chains when a client asks one object for
  another object, which the client then asks for yet another object". OORP
  gives the consequence by change impact: a change to a class reaches its
  indirect clients as well as its direct ones.
- **Recognition.** OORP: "Navigation code can be detected by simple pattern
  matching." The rule behind most detectors is the Law of Demeter.
- **False positives.**
  - *Judged.* SPEICHER20 applied a strict Law of Demeter rule to a framework
    known for its design and judged every match: "This combination led to
    1215 potential smells of which at most 42 are true positives." With
    adaptations that hold for any Java program the precision rose: "The
    original rule had a precision of 42/1215 = 3.5 %. Even without taking
    JHotDraw 5.1 specific ideas into account a precision of 42/(1215 − 472 −
    149 − 499) = 42/95 = 44.2 % is reachable." The author chose the case to
    stress the rule ("we choose a rather rigid bad smell definition, so that
    we can expect a high number of potential smells in the code. Second, we
    choose a thoughtfully designed piece of software") and was the only
    judge. One of the 42 was a real design fault, a mediator that the code
    bypassed.
  - *Agreement.* HALL14: "Overall the three tools do not agree with each
    other on what a Message Chain is.", and of two human inspectors, "Overall
    tools and people do not substantially agree on what a Message Chain is
    and they identify different code constructs as Message Chains."
  - *Effect.* KHOMH12: "only MessageChain has a significant impact on
    change-proneness in all systems". HALL14: message chains raised faults in
    two of three systems, by under ten per cent.
  - *Look-alike.* AF16: a builder written in a fluent style can be detected
    as a message chain, and "this is often wrong, since that style allows
    chaining calls to the same object, while the Message Chain smell addresses
    chain of calls to different objects."
    OORP: "you should filter out sequences of calls converting one object to
    another one".
- **Remedy.** FOW: "The move to use here is Hide Delegate (189)." and then a
  better one where it applies: "Often, a better alternative is to see what
  the resulting object is used for.", moving the using code down the chain.
  The first is the admitted entry; the second is
  `place-a-responsibility-with-the-data-it-uses`.
- **Exceptions.**
  - The remedy produces CS-41. FOW: "In principle, you can do this to every
    object in the chain, but doing this often turns every intermediate object
    into a middle man." MANT: "The smells in this category are somewhat
    opposite, meaning that decreasing one smell will cause the other to
    increase.", qualified by "Removing the Message Chains smell does not
    always cause the Middle Man smell and vice versa, since the best solution
    is often to restructure the class hierarchy by moving methods or adding
    subclasses." JM marks the two antagonistic and says of four related
    smells: "All possibilities should be properly balanced so that none of
    the smells dominate".
  - Structure that is meant to show. OORP: "Navigation code may be the best
    solution when objects are graphically presented or mapped to a database.
    In such cases the goal is to really expose and mimic the structural
    relationships between classes."
  - Wide interfaces. OORP: the remedy "may lead to large interfaces.", and
    "It may happen that giving away internal information can reduce the
    interface of a class."
  - Stable elements. SPEICHER20: "The coupling became less relevant for
    stable elements."
  - FOW's own stance: "Some people consider any method chain to be a terrible
    thing. We are known for our calm, reasoned moderation."
- **Contributes to.** *Inference.* `hide-a-delegate-behind-its-server`: the
  fluent chain and the conversion chain as near misses, with AF16's fact (the
  same object, not different ones); SPEICHER20 as the evidence that a
  Demeter-rule match is not the signal; OORP's database and display cases as
  contraindications. The entry's own-reasons condition already guards against
  CS-41.
- **Empty.** No source gives a chain length that matters. OORP's filter is
  "more than two calls".
- **Evidence.** A; R for OORP; M for the studies.

#### CS-10 An interface exposes how the unit is built

**Duplicates the signals of `hide-a-changeable-decision` and
`stop-exposing-a-mutable-representation`.** The mining adds the degrees the
sources distinguish and the evidence that owners often do not see it as a
problem.

- **Sources.**
  - JOT13: Deficient Encapsulation in two degrees; Violated Encapsulation
    (§5.2.1, §5.2.3; condensed). RFDS: Deficient Encapsulation, Leaky
    Encapsulation (book 4.1, 4.2; summary).
  - FOW: Insider Trading; first edition, Inappropriate Intimacy (ch. 3;
    full). JM: Insider Trading, Indecent Exposure (entries; full). KER:
    Indecent Exposure, Inappropriate Intimacy (sheet; summary).
  - APOSD: information leakage (course notes; summary). RIEL: #2.5, #2.6,
    #2.7 and #9.2 (list). TAX: `LE`, `DE`, `II`, Subsystem-API Bypassed `SAB`
    (entries; thin).
  - IRC: Leaky encapsulation; Tight coupling of data contract; Sell what is
    on the truck (smell index; full).
- **Kinds.** `shared-decision`; `split-invariant` where the exposed part is
  mutable state under a rule.
- **Signal.**
  - JOT13: "Lenient encapsulation: An encapsulation is lenient when the
    declared accessibility of one or more members of an abstraction is more
    permissive than actually required." and "Vulnerable encapsulation: It
    occurs in the case when implementation details of an abstraction are
    exposed (or implementation details are inadequately protected) making it
    vulnerable to misuse or corruption of its state."
  - IRC: "The implementation data model is leaking through the API." and
    "Anything exposed will be used according to Hyrum’s Law."
  - TAX, restating Lippert & Roock at subsystem scale: "The clients actually
    unauthorizedly expand the subsystem-API."
- **Recognition.** The design-smell checklist: "The class returns handle to
  one or more of its internal data structures through public methods". The
  detector flags any public field. The leaky form has no detector.
- **False positives.** PALOMBA14 lists exposed data and intimacy among the
  smells "generally not perceived by developers as design problems", and
  quotes an original developer: "Thus high coupling between these two classes
  is justified from my point of view". PALOMBA18 found no change-proneness
  effect for exposed data. No detector study judges instances.
- **Remedy.** Hide the decision or stop handing out the representation, which
  the two admitted entries hold. FOW adds a third: "If modules have common
  interests, try to create a third module to keep that commonality in a
  well-regulated vehicle, or use Hide Delegate (189) to make another module
  act as an intermediary."
- **Exceptions.**
  - Hiding what the caller must know. APOSD's false abstraction (already
    `catalogue-forces` CF-04): "When the details are important, it is better
    to make them explicit and as obvious as possible".
  - The transfer object is itself a coupling. IRC: "If multiple clients use
    the same DTOs, they might indirectly also be coupled consequently."
  - Some trade is necessary. FOW: "To make things work, some trade has to
    occur, but we need to reduce it to a minimum and keep it all above
    board."
  - Secondary (course notes on RFDS): access between a nested class and its
    enclosing class; direct field access chosen for performance; a low-level
    helper that no outside client uses.
- **Contributes to.** *Inference.* `stop-exposing-a-mutable-representation`
  and `hide-a-changeable-decision`: the lenient and vulnerable degrees as two
  signals that are often merged; PALOMBA14 as evidence that owners accept
  some exposure knowingly; the helper class with no outside clients as a near
  miss.
- **Empty.** No measured effect of narrowing an interface.
- **Evidence.** A; M for the studies.

#### CS-11 Inheritance where the contract is not shared

**Duplicates the signals of `replace-inheritance-with-delegation`.** The
mining adds the sources' grading of the signal, which is that most of the
time it is not worth acting on.

- **Sources.**
  - FOW: Refused Bequest (ch. 3; full). JM: Refused Bequest (entry; full).
    KER: Refused Bequest (sheet; summary).
  - JOT13 and RFDS: Rebellious Hierarchy, Broken Hierarchy; JOT13 alone:
    Convenience Hierarchy, Intimate Hierarchy (§5.4.5 to §5.4.7, §5.4.12;
    book 6.7, 6.8; summary).
  - MAR: a subclass that breaks its base class's contract (2000 paper; full).
    RIEL: #5.1, #5.3, #5.17 (list). TAX: `RB`, `RH`, `BH` (thin).
- **Kinds.** `shared-decision`.
- **Signal.** RFDS: "This smell arises when a subtype rejects the methods
  provided by its supertype(s)." and "This design smell arises when
  inheritance is used wrongly instead of using composition." JOT13's Intimate
  Hierarchy is the state form: "This design smell arises when the subtype(s)
  directly access the state of supertype(s) [ADGN10]."
- **Recognition.** The checklist: a derived method that rejects a base
  method by an empty body, an exception or an error value. The detector for
  Broken Hierarchy tests for the absence of any overridden method, which is a
  different symptom from broken substitutability; it produced one false
  positive in two detections on the project where it was checked.
- **False positives.** SJOBERG13: "Refused Bequest was significantly
  associated with decreased effort." PALOMBA14 puts it among the smells whose
  perception depends on the case.
- **Remedy.** FOW: for a refused interface, "don’t fiddle with the hierarchy;
  you want to gut it by applying Replace Subclass with Delegate (381) or
  Replace Superclass with Delegate (399)." This is the admitted entry.
- **Exceptions.**
  - Usually too weak to act on. FOW: "Nine times out of ten this smell is too
    faint to be worth cleaning." and "We don’t mind refusing
    implementations—but refusing interface gets us on our high horses."
  - Secondary (course notes on RFDS): rejecting some methods can be a
    considered choice that avoids multiplying types, as in read-only
    collections; a method not yet implemented; an override emptied for
    performance.
- **Contributes to.** *Inference.* `replace-inheritance-with-delegation`:
  FOW's grading as a contraindication (a subclass that ignores inherited
  implementation and honours the interface is not the entanglement), which
  the entry's unwanted-interface condition already requires; the read-only
  collection as a near miss, if admission confirms it in the primary.
- **Empty.** No measured effect of the move.
- **Evidence.** A.

#### CS-12 Independent variations multiplied out in one structure

**New, and handed on.** No admitted entry holds the remedy, which is a
solution pattern (bridge, strategy, decorator). The situation is a
`shared-decision` signal with no entry to route to.

- **Sources.**
  - RFDS: Missing Encapsulation (book 4.3; summary, thin).
  - JM: Combinatorial Explosion; Parallel Inheritance Hierarchies (entries;
    full). KER: Combinatorial Explosion (sheet; summary).
  - FOW, first edition: Parallel Inheritance Hierarchies (ch. 3; full).
    JOT13: Parallel Hierarchy (§5.4.13; condensed). TAX: `PIH`, `ME` (thin).
  - SPOILED: fifteen to twenty alternative designs for problems that
    Composite, Decorator and Bridge solve (paper and site; one shown in the
    paper).
- **Kinds.** `shared-decision`.
- **Signal.**
  - RFDS: "This smell occurs when implementation variations are not
    encapsulated within an abstraction or hierarchy."
  - JM: "Instead, what should be an independent decision, gets implemented
    via a hierarchy."
  - FOW: "In this case, every time you make a subclass of one class, you also
    have to make a subclass of another."
- **Recognition.** The checklist: "The class hierarchy exhibits “nested
  generalizations”, i.e., the first level in a inheritance hierarchy factors
  one generalization and the further levels “multiples out” all possible
  combinations." FOW: "You can recognize this smell because the prefixes of
  the class names in one hierarchy are the same as the prefixes in another
  hierarchy." SPOILED matches class-diagram shapes and then asks the
  designer, because "the designer must verify if the detected fragment has
  the same intent as the considered alternative fragment."
- **False positives.** No detector exists for Missing Encapsulation; its
  authors call it "one of the most widely found smells in real-world software
  but also a difficult smell for tools to detect automatically." SPOILED
  reports no accuracy and states the limit: "our detection system is limited
  by the lack of semantic interpretation."
- **Remedy.** RFDS: "this is one of the smells where design patterns (such as
  Strategy, Decorator, or Bridge depending on the context) can be used for
  refactoring." FOW: make instances of one hierarchy refer to instances of
  the other. JM lists Tease Apart Inheritance and adds: "It's pretty hard to
  fix, as the existence of this Code Smell (Design Smell) occurs as soon as
  the system's design is decided."
- **Exceptions.**
  - JM: "This smell can happen naturally when trying to model a problem in a
    domain. The problem arises when these hierarchies are created
    artificially and unnecessarily (for example, by adding a standard prefix
    throughout the classes)."
  - SPOILED argues for replacement only under expected change: "As we
    consider that the model may evolve, it is useful to guarantee that there
    are extensibility and decoupling possibilities." Its premise that the
    pattern is always the better design is an axiom of the paper ("“A design
    pattern” is the optimal reusable micro-architecture for a type of
    problem."), not a finding.
- **Contributes to.** *Inference.* No admitted entry. The nearest are
  `separate-policy-from-mechanism`, where one dimension is a policy that
  varies on its own schedule, and `replace-type-dispatch-with-variant-units`,
  which handles one dimension. Proposed: record as a signal with no route,
  and hand the remedy to `catalogue-solutions`, which mines the pattern
  catalogues (§8.2). `catalogue-moves-a.md` records Tease Apart Inheritance
  under CM-U5, moves named without a description, among Fowler's
  first-edition big refactorings; admission should check that row before
  deciding.
- **Empty.** Preconditions, steps, costs and evidence. SPOILED's "strong
  points" per pattern are a check list for the result, not a move.
- **Evidence.** A; R for SPOILED (student designs).

#### CS-13 Units cut along technical layers or processing steps

**Duplicates `catalogue-forces` CF-20**, whose disposition gave
`split-into-phases` its near miss on execution order. The smell catalogues add
the service-scale name, a harm ranking and detector evidence.

- **Sources.**
  - T19: Wrong Cuts (Table 1.4; full). T18: Wrong Cuts (name). TI20: Wrong
    Cut (§4.1.1; full). SBA: Wrong Cuts (repository; secondary for T18).
  - AP: Functional Decomposition (web table; summary). TAX: Functional
    Decomposition `FD`, Tree-like Dependency Graph `TDG` (thin).
  - APOSD: temporal decomposition (course notes; summary; already CF-20).
  - JOT13 and RFDS: Imperative Abstraction (§5.1.4; book 3.2; summary).
    RIEL: an operation turned into a class, #3.9 (list).
  - NERI and RMIO: single-layer teams, the organisational form (see CS-U3).
- **Kinds.** `shared-decision`; `step-coordination` where the cut follows
  execution order.
- **Signal.**
  - T19: "Microservices should be split based on business capabilities, not
    on technical layers (presentation, business, data layers)."
  - APOSD: "Code structure reflects the order in which operations execute".
  - RFDS: "This smell arises when an operation is turned into a class."
  - TAX, restating Lippert & Roock: "Tree-like dependency graphs indicate a
    functional decomposition of the system."
- **Recognition.** TI20 gives symptoms: "(1) high microservice coupling; (2)
  process calls; (3) front-end/ORM microservices; or, (4) deployment
  dependencies." JOT13 gives a class-scale test: "(a) the class name
  containing only a verb (or start with a verb), (b) having only one method
  with mostly the same name as the class, (c) the class shares no inheritance
  relationships." T19 gives none.
- **False positives.**
  - Walker et al. (secondary for T18): "Wrong cuts depend on the business
    logic and, therefore, nearly impossible to automatically detect without
    extrapolating a deep understanding of the business domain." Their
    detector reported two on a benchmark its authors judged well cut: "the
    testbed was designed well and did not have any that we could manually
    determine were wrongly cut. However, our application found two potential
    wrongly cut microservices".
  - DELUCA26, three language models against a labelled benchmark: one
    "attains 100% precision but only 20% recall, whereas Gemini reaches 100%
    recall at the cost of a much lower precision (42%)".
  - TUFANO17: a rule-based detector's precision for Functional Decomposition
    was 70%, by two authors' judgement.
  - T19: 15 of 27 interviewees reported it, and it shares the highest median
    harm (8 of 10). "Wrong Cuts, Cyclic Dependencies, Hardcoded Endpoints,
    and Shared Persistency are still considered the most harmful issues."
- **Remedy.** T19: "Clear analysis of business processes and the need for
  resources." TI20: decompose on business capabilities. Neither is a move
  with steps.
- **Exceptions.**
  - The remedy costs coordination. TI20: implementing new "functionality that
    spans multiple business capabilities requires coordination and efficient
    communication tools between teams."
  - Secondary (course notes on RFDS): a class that is an operation on purpose
    (a command, a strategy, a state) is not the smell; JOT13's clause (c)
    excludes classes inside a hierarchy for the same reason.
  - IRC uses "Wrong cuts" for a different thing: one endpoint that serves
    several purposes (CS-03).
- **Contributes to.** *Inference.* `split-into-phases`: T19 and TI20 as
  service-scale sources for the near miss CF-20 supplied, with the harm rank
  as the reason it matters; the detector evidence as a reason the signal
  needs a domain reading. `split-by-reason-for-change`: a layer is not a
  reason for change, which the entry's observed-divergence condition already
  implies.
- **Empty.** How to find the capability boundaries. T19 does not define a
  business capability.
- **Evidence.** M for T19 and TI20; A for the rest.

#### CS-14 One operation or entry point hides several behaviours

**Duplicates the signals of `split-an-operation-on-its-dispatch-flag`.** The
mining adds the architecture-scale form and a name collision the admission
step should not trip over.

- **Sources.**
  - GAR: Ambiguous Interfaces (QoSA §5.3; full). SBA: Ambiguous Interface
    (repository; restates GAR).
  - JM: Flag Argument (entry; full). FOW: flag parameters, under Long
    Parameter List (ch. 3; full).
  - IRC: Combinatorial explosion of input options; Role and/or
    responsibility diffusion (smell index; full).
  - AZ: Ambiguous Interface, a different structure under the same name
    (§IV.9; full).
- **Kinds.** `shared-decision`; `implicit-composition` at architecture scale
  (see CS-60).
- **Signal.** GAR: "Ambiguous Interfaces are interfaces that offer only a
  single, general entry-point into a component." IRC: "Boolean parameters or
  other flags that determine the execution path lead to a combinatorial
  explosion of possibilities."
- **Recognition.** GAR gives two criteria: "First, an Ambiguous Interface
  offers only one public service or method, although its component offers and
  processes multiple services. The component accepts all invocation requests
  through this single entry-point and internally dispatches to other services
  or methods. Second, since the interface only offers one entry-point, the
  accepted type is consequently overly general."
- **False positives.** None reported. GAR names widely used systems that have
  the structure by design (a messaging standard's single receive method).
- **Remedy.** GAR: "A more precise interface would increase understandability
  by narrowing the number of possible subscribers to the publishing
  service." JM and FOW: one operation per behaviour, which the admitted entry
  holds.
- **Exceptions.**
  - GAR states what the structure buys: with a single entry point, the
    system it studied "is able to easily achieve dynamic adaptation." It
    gives no acceptable-context sentence for this smell, the only one of its
    four without one.
  - IRC, of the inverse move: "The implementation logic must distinguish
    between the merged operations. The tests must cover all possible
    combinations of the merged operations."
- **Contributes to.** *Inference.* `split-an-operation-on-its-dispatch-flag`:
  GAR's two criteria as the component-scale form of its signal. The entry's
  at-the-call condition (a caller fixes the selector as a literal) does not
  hold for messages dispatched by type on a bus, so GAR's case is a
  specialisation the entry may not cover as written.
- **Name collision.** AZ's Ambiguous Interface is "the mistake of
  over-engineering an abstraction (an interface or a pure abstract class) by
  adding methods intended to accommodate potential future requirements",
  which is CS-42. Only one of the tools AZ surveys uses GAR's definition.
- **Empty.** Costs; evidence of effect.
- **Evidence.** R for GAR; A for the rest.

### 3.2 `split-invariant`

#### CS-20 Stored state written by more than one unit

**Specialises `one-consistency-unit-per-invariant`, `single-writer` and
`shrink-a-unit-to-its-true-invariants`.** The same observation routes to
three different moves, and one source says so. It is also the structure the
catalogues disagree about most (§4.8).

- **Sources.**
  - NERI: Shared persistence, with three refactorings (§4.4; full). MF: the
    detector rule (code; full).
  - T19: Shared Persistence; Inappropriate Service Intimacy (Tables 1.4, 1.2;
    full). T18: both (names). TI20: Shared Persistence (§4.3.6; full). SBA:
    Shared Persistency; Sand Pile (repository).
  - IRC: Conflicting data ownership (smell index; full).
  - SAHP: services whose data cannot be separated (ch. 7; full; already
    `catalogue-forces` CF-10). RMIO: the Shared database and Database per
    service pattern pages (full), read for §4.8.
- **Kinds.** `split-invariant`; `over-split` where the sharing shows that the
  units are one (NERI's third remedy).
- **Signal.**
  - T19: "Different microservices access the same relational database. In
    the worst case, different services access the same entities of the same
    relational database."
  - T19, Inappropriate Service Intimacy: "The microservice keeps on
    connecting to private data from other services instead of dealing with
    its own data."
  - IRC: "In monoliths (i.e., monolithic systems or monolithic backend), a
    single shared database might be accessed by multiple teams or modules
    without clear ownership boundaries."
- **Recognition.**
  - MF's rule is a count: a data store with more than one accessing node. It
    cannot tell reading from writing, or the three situations NERI
    distinguishes, and it offers all three remedies for every match.
  - Walker et al. (secondary for T18): "the persistence of each module is
    compared to the others to find shared datasources."
  - TI20's symptoms: "(1) multiple microservices share the same configuration
    files and deployment environments; (2) database tables are prefixed; or
    (3) databases have a lot of schemas."
  - SAHP maps each function to the tables it owns and the tables it reads.
- **False positives.**
  - PIGAZZINI20: a detector found two instances in thirty open-source
    projects, and two authors confirmed both. "We obtained a precision value
    of 100% since all the found instances represent true instances of
    microservice smells." That figure means the structure was present. Nobody
    who owned the systems said whether it was intended.
  - The detectors flag what one catalogue offers as the remedy. T19's second
    and third solutions keep one database with private tables or a private
    schema per service; TI20 lists prefixed tables and many schemas as
    symptoms; MF and Walker et al. flag any shared store (§4.8).
  - T19: 10 of 27 interviewees reported Shared Persistence, median harm 6 of
    10; 5 of 27 reported Inappropriate Service Intimacy, median harm 5.
- **Remedy.** NERI: "They apply to different situations, highly depending on
  the microservices accessing the same database."
  - *Split the store.* "recommended when the microservices accessing the same
    database implement separate business logics working on disjoint portions
    of such database". Cost: "if some data is to be replicated among the
    databases obtained from the split, then mechanisms for (eventual) data
    consistency should be introduced after the refactoring". In the
    catalogue's terms no invariant spans the portions, so the sharing was of
    a server and not of state: `shrink-a-unit-to-its-true-invariants`, or
    `split-an-entity-between-contexts-sharing-its-identity` where both hold
    records of one entity.
  - *One owner in front of it.* "The data manager becomes the only
    microservice interacting with and managing the database"; "it is
    considered as always applicable", at the price of "some additional
    communication overhead". This is `single-writer` at service scale, and
    the data banker that `catalogue-forces` handed to the coordination leaf.
  - *Merge the units.* "this may be a signal of the fact that the application
    has been split too much", in which case "the possibility of merging such
    microservices is a concrete option to be evaluated". T19 gives the same
    remedy for intimacy: "Consider merging the microservices." This is
    `merge-units-that-change-together`.
  - *Private tables or schema in one server.* T19: "Three possible solutions
    for this anti-pattern are: use 1) independent databases for each service,
    2) a shared database with a set of private tables for each service that
    can be accessed only by that service, 3) a private database schema for
    each service." RMIO adds the condition this needs: "Without some kind of
    barrier to enforce encapsulation, developers will always be tempted to
    bypass a service’s API and access it’s data directly."
- **Exceptions.**
  - The shared store is a documented pattern. RMIO: "Use a (single) database
    that is shared by multiple services. Each service freely accesses data
    owned by other services using local ACID transactions.", with the stated
    drawback "Development time coupling - a developer working on, for
    example, the OrderService will need to coordinate schema changes with the
    developers of other services that access the same tables."
  - Sharing has benefits the split loses. TI20: "A persistence service (or
    microservice) shared among many microservices eases deployment and
    increases performance while ensuring the consistency of the data among
    the microservices.", and one database each "requires managing multiple
    database systems, implementing queries across multiple microservices, and
    ensuring the consistency among the different databases."
  - Splitting adds risk. IRC: "When using remote or replicated databases, be
    aware of the risk of stale data."
  - NERI hedges the smell itself: "possibly violating the decentralisation
    design principle".
- **Contributes to.** *Inference.*
  - `one-consistency-unit-per-invariant`, `single-writer`,
    `shrink-a-unit-to-its-true-invariants`: the shared store as a signal that
    names no invariant, with NERI's three cases as the routing question: do
    the writers touch disjoint data, one rule's data, or one responsibility's
    data.
  - `one-consistency-unit-per-invariant`: a near miss. Services that share a
    database server and write disjoint tables resemble a split invariant and
    are not one; T19's private-tables solution and RMIO's pattern supply the
    distinguishing fact.
  - `merge-units-that-change-together`: shared entities as a signal, on
    NERI's and T19's reading.
- **Empty.** NERI states no harm for the smell beyond a possible principle
  violation. No source measures any of the remedies.
- **Evidence.** M for T19 and TI20; A for NERI, SBA, IRC, RMIO and SAHP.

#### CS-21 Global or widely writable state

**Specialises `make-ownership-exclusive`, `stop-exposing-a-mutable-representation`
and `make-inputs-explicit`.** The mining adds a trade-off between this smell
and the cost of its usual cure, which the catalogue's `make-inputs-explicit`
states only as parameter growth.

- **Sources.**
  - FOW: Global Data; Mutable Data (ch. 3; full; both new in the second
    edition). JM: Global Data, Mutable Data, Tramp Data (entries; full).
  - JOT13: Unrestrained Encapsulation (§5.2.2; condensed). RFDS: a globally
    accessible static member, under Deficient Encapsulation (checklist).
  - RIEL: #8.1 and #9.2 (list). TAX: the configuration smell Deficient
    Encapsulation `CDE` (thin).
- **Kinds.** `split-invariant`; `dependency-tangle` for the hidden input.
- **Signal.** FOW: "The problem with global data is that it can be modified
  from anywhere in the code base, and there’s no mechanism to discover which
  bit of code touched it." JM: "Mutable data are harmful because they can
  unexpectedly fail other parts of the code."
- **Recognition.** FOW: "The most obvious form of global data is global
  variables, but we also see this problem with class variables and
  singletons." JM: "For the same reasons, a Singleton Pattern can also be
  problematic".
- **False positives.** None measured. HALL14 and the other studies do not
  cover it.
- **Remedy.** FOW: wrap it and narrow its scope, then, for mutable data,
  several moves by case, among them "In APIs, use Separate Query from
  Modifier (306) to ensure callers don’t need to call code that has side
  effects unless they really need to." and replacing derivable data with a
  query ("Mutable data that can be calculated elsewhere is particularly
  pungent."). These are `stop-exposing-a-mutable-representation`,
  `separate-query-from-modifier` and `derive-redundant-state`.
- **Exceptions.**
  - Immutable or small. FOW: "Global data that you can guarantee never
    changes after the program starts is relatively safe—if you have a
    language that can enforce that guarantee." and "The difference between a
    poison and something benign is the dose." Of mutable data: "Mutable data
    isn’t a big problem when it’s a variable whose scope is just a couple of
    lines—but its risk increases as its scope grows."
  - The cheap cure is another smell. JM says that data passed through units
    that do not use it can come from a cheap way of removing Global Data. JM
    marks
    Global Data antagonistic to Tramp Data, to Long Parameter List and to
    Message Chain.
  - FOW's first edition gives the matching exception for a long parameter
    list: "There is one important exception to making these changes. This is
    when you explicitly do not want to create a dependency from the called
    object to the larger object."
- **Contributes to.** *Inference.* `make-inputs-explicit`: tramp data as a
  failure mode of threading a former global through callers that do not use
  it, with JM's balance as the force; the first-edition exception as a
  contraindication for grouping parameters into a larger object where that
  object would be a new dependency. `make-ownership-exclusive`: FOW's
  immutability exception as a near miss.
- **Empty.** Evidence of effect.
- **Evidence.** A.

#### CS-22 One logical update spans owners

**Duplicates `catalogue-forces` CF-10** and the signals of
`run-local-transactions-with-compensations` and `keep-the-coordination`. The
smell catalogues add names and one remedy list.

- **Sources.** SBA: Transactional Integration (repository). SAHP: an
  operation that needs a single unit of work (ch. 7; full; already CF-10).
  IRC: Atomicity and consistency management issues (smell index; full).
  RMIO: an operation that needs ACID and spans services (force page; full).
- **Kinds.** `split-invariant`; `requirement-coupling`; `step-coordination`.
- **Signal.** SBA: "Transactions extend across service boundaries and are not
  isolated inside services." IRC: "Some clients might want to make sure that
  either all or none of the requests and corresponding responses complete
  successfully."
- **Recognition.** SAHP: after a partial failure, "data is left in an
  inconsistent state, resulting in complex error handling (which is also
  error prone) to reverse the original profile insert or take other
  corrective action".
- **False positives.** None reported.
- **Remedy.** SBA: "Resolve the transactional integration by using one of the
  patterns Orchestration, Saga or Inversion of Communications." SAHP:
  consolidate, where "having a single-unit-of-work ACID transaction is
  required from a business perspective". IRC: bundle the requests into one.
- **Exceptions.** The requirement may be wrong. SAHP's authors, in an
  interview, advise to "not blindly take constraints from business people
  around things like transactions when they don't really make domain sense."
  That is the `requirement` route (`weaken-an-over-specified-promise`), which
  CF-10 and CF-66 already feed.
- **Contributes to.** *Inference.* Nothing beyond CF-10 except the names, as
  established terms for the signal.
- **Empty.** Everything but names and the remedy list.
- **Evidence.** A.

### 3.3 `step-coordination`

The smell catalogues say little about ordering between owners as an
entanglement of its own, as both earlier mining leaves found for moves and
criteria. One candidate is filed here; CS-22, CS-44 and CS-60 carry this kind
as a secondary.

#### CS-25 A second path bypasses the channel that keeps order

**Specialises `insert-an-intermediary`** (its both-sides condition) **and
`restrict-dependencies-to-declared-paths`.** One source, with an observed
case.

- **Sources.** GAR: Extraneous Adjacent Connector (QoSA §5.4; full; the short
  paper calls it Extraneous Connector). SBA: the same (repository; restates
  GAR). MGCM13: its formal predicate (full). TAX: `EAC` (thin).
- **Kinds.** `step-coordination`; `implicit-composition`.
- **Signal.** GAR: "The Extraneous Adjacent Connector smell occurs when two
  connectors of different types are used to link a pair of components." The
  harm is to the guarantee the indirect connector gave: "while an event
  connector can enforce an ordered delivery of events (e.g., using a FIFO
  policy), the procedure call might bypass this ordering."
- **Recognition.** MGCM13 states it as a predicate over a recovered
  architecture: two components joined through two connectors of different
  types. No threshold.
- **False positives.** None measured. GAR's case was a deliberate shortcut:
  "This smell was accidentally introduced in MIDAS to solve another challenge
  encountered during the implementation".
- **Remedy.** In GAR's case the direct call was replaced by a route through
  an event connector. No general refactoring is given.
- **Exceptions.** GAR: "This smell may be acceptable in certain cases. For
  example, standalone desktop applications often use both connector types to
  handle user input via a GUI." GAR also states the general risk: "the
  beneficial effects of each individual connector may cancel each other out."
- **Contributes to.** *Inference.* `insert-an-intermediary`: a failure mode
  (a direct call left beside the intermediary defeats the ordering, delivery
  or replaceability the intermediary was introduced for), with GAR's
  predicate as its check. `restrict-dependencies-to-declared-paths`: a signal
  at component scale.
- **Empty.** Steps; costs; any second case.
- **Evidence.** R: one observed case in the authors' own system.

### 3.4 `logic-effects`

#### CS-30 Interaction mechanics mixed into application logic

**Duplicates the signals of `purposeful-ports` and
`separate-calculation-from-effects`.** The mining adds a stated
contraindication on performance, which those entries do not carry from a
primary source.

- **Sources.** GAR: Connector Envy (QoSA §5.1; full). SBA: Connector Envy;
  SOAPY Business Logic (repository). MGCM13: three formal cases (full). TAX:
  `ACE` (thin). RIEL: the model depends on the interface, #3.5 (list).
- **Kinds.** `logic-effects`.
- **Signal.** GAR: "Components with Connector Envy encompass extensive
  interaction-related functionality that should be delegated to a
  connector." The interaction services are "communication, coordination,
  conversion, and facilitation".
- **Recognition.** GAR: a component that imports a communication library, or
  whose interface does conversion. MGCM13 gives a threshold on how much of a
  component's text concerns an application-independent topic, chosen by the
  architect. Neither is validated.
- **False positives.** None measured. GAR allows that its own example may be
  intended: "the creators of Grid Datafarm may have intentionally built a
  gfsd with Connector Envy in order to avoid the performance effects of the
  indirection required for a fully separated connector."
- **Remedy.** Separate the interaction mechanism from the application code.
  GAR names no refactoring. The harm it removes is stated as a test
  consequence: "If a test fails, either the application logic or the
  interaction mechanism could be the source of the error."
- **Exceptions.** GAR: "The Connector Envy smell may be acceptable when
  performance is of higher priority than maintainability. More specifically,
  explicitly separating the interaction mechanism from the
  application-specific code creates an extra level of indirection." and
  "Highly resource-constrained applications that use simple interaction
  mechanisms without rich semantics may benefit from retaining this smell."
- **Contributes to.** *Inference.* `purposeful-ports` and
  `separate-calculation-from-effects`: GAR's four interaction services as
  what to look for in the signal; the performance and resource-constraint
  exception as a contraindication, whose alternative is to keep the
  mechanism in place and record the trade.
- **Empty.** Steps; measured effect.
- **Evidence.** R for GAR; A for the rest.

#### CS-31 Application units bound to one external product's interface

**Duplicates the signals of `purposeful-ports`** ("replacing or upgrading a
storage, device or remote mechanism forces changes to application rules").
The mining adds the one Known Exception that could be read from *AntiPatterns*.

- **Sources.** AP: Vendor Lock-In; Dead End; Continuous Obsolescence (site;
  the first at length). ZIM: Third party vendor dependency; Software
  compatibility not given anymore (ART; full). FOW, first edition: Incomplete
  Library Class (ch. 3; full). JM: Incomplete Library Class (entry; full).
  TAX: `VLI`, `ILC` (thin).
- **Kinds.** `logic-effects`; `transition-obstacle` where the product must be
  replaced.
- **Signal.** AP: "A software project adopts a product technology and becomes
  completely dependent upon the vendor’s implementation."
- **Recognition.** ART asks a yes-or-no question ("Is your system dependent
  on a third party product."), which any use of a product answers yes. AP
  gives symptoms in the long entry; none is a test.
- **False positives.** None measured.
- **Remedy.** AP: "An Isolation Layer provides separation from other software
  packages and technology.", set apart from ordinary layering: "In contrast
  to most layers, this is a very thin layer that does not contain application
  objects." FOW: add the missing behaviour beside the library, by a foreign
  method or a local extension.
- **Exceptions.** AP's Known Exceptions section, in full: "The
  Vendor-Lock-In AntiPattern is acceptable when a single vendor's code makes
  up the majority of code needed in an application." AP also warns against
  the opposite repair: "Direct modification of commercial software or
  reusable software creates significant maintenance burdens for a software
  system."
- **Contributes to.** *Inference.* `purposeful-ports`: AP's exception as a
  contraindication, with depending on the product directly as the
  alternative; AP's thin-layer remark is consistent with the entry's
  precondition that a port not be a renamed mechanism interface.
- **Empty.** How to tell when a product is "the majority".
- **Evidence.** A.

### 3.5 `caller-obligation`

#### CS-35 Every caller repeats a check, a set-up or a recovery

**Duplicates the signals of `define-errors-out-of-existence`,
`state-environment-assumptions`, `one-owner-for-cleanup` and
`assign-obligation-to-its-authority`.** The mining adds named forms and two
exceptions.

- **Sources.**
  - JM: Afraid To Fail; Null Check; Required Setup or Teardown Code;
    Special Case (entries; full). OORP: repeated null tests (Introduce Null
    Object; full).
  - JOT13 and RFDS: Incomplete Abstraction (§5.1.1; book 3.3; summary).
  - SBA: Client Completes Service (repository). APOSD: an interface that
    needs a lot of extra code to use; exceptions thrown in one place and
    caught in another (extract and notes; summary).
- **Kinds.** `caller-obligation`.
- **Signal.**
  - JM: null checks spread "everywhere: in guard checks, in condition blocks,
    and verifications clauses."
  - RFDS: "This smell arises when an abstraction does not support
    complementary or interrelated methods completely."
  - SBA: "the functionality of the service requires additional
    implementation for non-functional requirements by the client such as
    input validation and security checking."
  - APOSD: "If you have to write a lot of additional code to use a class for
    your current purpose, that’s a red flag that the interface doesn’t provide
    the right functionality."
- **Recognition.** RFDS's authors look for a missing half of a pair of
  operations (open and close, create and destroy). OORP: "Look for idiomatic
  null tests." No detector.
- **False positives.** None measured.
- **Remedy.** By form: a null object or an exception for the absent case
  (`define-errors-out-of-existence`); the missing operation added to the
  provider (`assign-obligation-to-its-authority`); set-up and clean-up owned
  by one place (`one-owner-for-cleanup`). APOSD: "Find a code structure where
  each category is only handled in one place."
- **Exceptions.**
  - The caller may keep some of the work on purpose. SBA: "The client can
    still include some code for e.g. data validation or security checking to
    enhance its performance or usability."
  - Callers may not agree on what the provider should do. OORP: "Multiple
    clients may not agree on the reasonable default behavior of the Null
    Object." and the move is not worth it "When very little code uses the
    variable directly or when the code that uses the variable is
    well-encapsulated in a single place."
  - A published interface may be too late to complete. The design-smell
    authors: "In case of public APIs (as in this case), it is often “too
    late” to fix it!"
  - Secondary (course notes on RFDS): a deliberately one-sided interface,
    such as a reader with no setter, is not the smell.
- **Contributes to.** *Inference.* `define-errors-out-of-existence`: OORP's
  disagreeing clients as a contraindication, which the entry's
  distinguishing-caller precondition already covers. The four entries'
  signals: the catalogue names above as established terms.
- **Empty.** Evidence of effect.
- **Evidence.** A; R for OORP.

#### CS-36 A concept with no owning type

**Duplicates the signals of `carry-the-guarantee-in-the-value`.** The mining
adds evidence that this family is where detectors and people agree least, and
that the structure is sometimes associated with fewer faults.

- **Sources.** FOW: Primitive Obsession; Data Clumps (ch. 3; full). JM:
  Primitive Obsession, Data Clump (entries; full). KER: both (sheet). RFDS:
  Missing Abstraction (book 3.1; summary). TAX: `MA`, `PO`, `DC` (thin).
- **Kinds.** `caller-obligation`; `missing-decision` for the absent owner.
- **Signal.** RFDS: "This smell arises when clumps of data or encoded strings
  are used instead of creating a class or an interface." FOW: "We find many
  programmers are curiously reluctant to create their own fundamental types
  which are useful for their domain—such as money, coordinates, or ranges."
- **Recognition.** FOW's deletion test for a clump: "A good test is to
  consider deleting one of the data values. If you did this, would the others
  make any sense?" No detector for Missing Abstraction.
- **False positives.**
  - *Agreement.* HALL14: two tools agreed on Data Clumps at kappa 0.05, and
    two human inspectors disagreed outright; "generally agreement levels
    between tools, between tools and humans, and even between humans were
    poor."
  - *Effect.* HALL14: "Data Clumps reduced faults in Apache and Eclipse but
    increased faults in ArgoUML". YAMASHITA13: Data Clump was associated with
    fewer reported maintenance problems.
  - *Judged intended.* AF16: flat encodings chosen for speed or kept in a
    faithful port, for example "the use of integer bit flags to encode
    state."
- **Remedy.** Create the type, which the admitted entry holds in its stronger
  form (restrict construction so the fact holds).
- **Exceptions.** FOW: "Don’t worry about data clumps that use only some of
  the fields of the new object." JM marks Primitive Obsession antagonistic to
  Lazy Element: the cure can produce a unit too small to pay for itself
  (CS-40). Secondary (course notes on RFDS): not where the new type would be
  over-engineering.
- **Contributes to.** *Inference.* `carry-the-guarantee-in-the-value`: the
  HALL14 figures as evidence against reading a detector's clump as the
  signal; the Lazy Element relation as a force.
- **Empty.** Evidence for the move.
- **Evidence.** A; M for the studies.

#### CS-37 One task needs many small calls

**Duplicates the signals of `coarsen-a-chatty-interface` and
`let-the-caller-name-the-response-content`**, which were adapted from the
Interface Refactoring Catalog. The mining adds names from the performance and
service catalogues and the paired opposite smells.

- **Sources.** IRC: High coupling; Underfetching; Confetti design; and the
  opposites Overfetching and God endpoint (smell index; full). SBA: Chatty
  Service; CRUDy Interface (repository). TAX: the performance smells Empty
  Semi Trucks `PEST`, Roundtripping `PRT`, Circuitous Treasure Hunt `PCTH`
  (thin). RIEL: #4.2 and #4.3 (list).
- **Kinds.** `caller-obligation`.
- **Signal.** IRC: "Two or more operations perform narrowly focused, rather
  low-level activities. Clients have to understand and combine all of these
  activities to achieve higher goals, leading to a degraded developer
  experience and coordination needs." SBA: "A high number of operations is
  required to complete one abstraction. Such operations are typically
  attribute-level setters or getters."
- **Recognition.** By trace: many requests for one task. No detector with
  reported accuracy.
- **False positives.** None measured.
- **Remedy.** Merge the operations, bundle the requests, or let the caller
  name what it wants; the admitted entries hold these.
- **Exceptions.** IRC states the cost of each remedy, and that the opposite
  smell lies on the other side: Overfetching for a response that carries
  everything, God endpoint for an endpoint that does everything. "Do not take
  this refactoring to the extreme; creating one endpoint per stakeholder
  group or per application usually does not make much sense". The fine-grained
  form has a merit IRC grants in passing ("rather flexible").
- **Contributes to.** *Inference.* Nothing beyond what `catalogue-moves`
  merged from IRC, except the names from the other catalogues.
- **Empty.** Evidence of effect.
- **Evidence.** A.

### 3.6 `dependency-tangle`

#### CS-50 A dependency cycle

**Duplicates the signals of `move-responsibility-to-break-a-cycle`,
`slice-into-levels` and `give-peers-a-higher-level-owner`**, and the kind's
routing question asks about a cycle directly. The mining adds the predicates,
a disagreement about the remedy at service scale, and evidence that the
signal is near-universal and that the harm falls beside the cycle, not in it.

- **Sources.**
  - MO: Cross-Module Cycle and Cross-Package Cycle (2015 §III.B.4–5; full);
    Clique and Package Cycle (2019 §3.2.5–6; full).
  - AZ: Cyclic Dependency (§IV.1; full). JOT13: Weakened Modularity, cyclic
    form (§5.3.1; condensed). RFDS: Cyclically-dependent Modularization (book
    5.3; summary). TAX: `DCP`, `CM`, `CMC`, `SCDG` (thin).
  - T19: Cyclic Dependency (Table 1.3; full). T18 (name). TI20: Cyclic
    Dependencies (§4.1.2; full). SBA: Cyclic Dependency (repository).
  - MAR: a cycle in the package graph; the morning-after syndrome
    (Granularity; full; partly `catalogue-forces` CF-50).
  - SAHP: cyclic dependencies between components (ch. 1, publisher preview).
    RIEL: #4.13 (list). RMIO: cycles among services that listen to one
    another's events (a conference answer; full).
- **Kinds.** `dependency-tangle`.
- **Signal.**
  - AZ: "this smell arises when two or more architecture components depend on
    each other directly or indirectly."
  - T19: "A cyclic chain of calls between microservices"
  - MAR: "the cycle has had the effect that MyApplication, MyTasks, and
    MyDialogs must always be released at the same time. They have, in effect,
    become one large package."
- **Recognition.** A cycle in the dependency graph. MO 2015 counts only
  cycles that cross its clustered modules: "If there is a dependency cycle
  and not all the files belong to the same closest module, we consider this
  to be a Cross-Module Cycle pattern." MO 2019 counts every strongly
  connected set of files. T19 gives "Existence of cycles of calls between
  microservices. E.g., A calls B, B calls C, and C calls back A." AZ: "all the
  tools detect this smell and the detection strategies are quite consistent
  with each others." SAHP checks it in the build with a dependency tool.
- **False positives.**
  - *Prevalence.* AFLRT19: a detector found cyclic dependencies in 101 of the
    103 open-source projects it analysed. MO 2019: package cycles involve 75%
    of the files of one project and about two thirds of three others (Table
    2, as the pass read it). MO 2015 detected over ten thousand cross-module
    cycles in each of three projects.
  - *Effect.* OYETOYAN15: "We found no evidence that classes in cycles are
    more change prone. However, classes in and near cycles have an increased
    change probability.", and "neither subtype knowledge nor the location of
    the cycle within the package containment tree are suitable criteria to
    distinguish between critical and harmless cycles." Class size was not
    controlled. MO 2019: "Package Cycle has the smallest impact." of its six.
  - *Judged.* No cycle instance was shown to a practitioner in either MO
    paper. SAS22: "cycles between fewer elements are less likely to be
    perceived as problematic - in fact, they could be intentional." SAS21:
    "most participants considered CD as detrimental for maintainability,
    reliability, and testability.", with a concrete cost: "a cycle prevented
    the creation of a microservice out of a subset of packages, as all the
    packages in the cycle had to be included in the microservice".
  - *People miss them.* In the design-smell detector study, "the volunteers
    found only unit-cycles i.e., cycles involving only two classes or
    components. However, the tool reported cycles with different lengths."
  - *Service scale.* PIGAZZINI20 and Walker et al. found no service cycles in
    their samples. DELUCA26: three language models scored 0% precision and
    recall on them.
- **Remedy.** The sources divide.
  - Move or extract what both depend on. MAR: "Cycles can be broken in two
    ways. The first involves creating a new package, and the second makes use
    of the DIP and ISP." The design-smell detector paper: "This smell can be
    refactored by breaking the cycle by moving some of the fields or methods
    to another class". These are the admitted entries.
  - Merge. TI20: "grouping strongly dependent microservices into a single
    microservice", with the caution "Developers should also ensure that the
    resulting microservices each fulfill one business capability and do not
    become Mega Services."
  - Mediate. T19: "Refinement of the cycles according to their shape [15] and
    application of an API-Gateway pattern [4]." SBA's restatement offers
    both: "Resolve the cycles by e.g. relocating functionality (merging) or
    use an intermediary like the API Gateway pattern."
- **Exceptions.**
  - Cycles a pattern or the language creates. MO 2019: "a dependency cycle is
    an intrinsic part of the visitor pattern: the visitor will visit the
    element while the element accepts the visitor." AF16: "Visitors: visitors
    generate circular dependencies between visitor and visited classes, and
    potentially also the respective packages." and "The use of (non-static)
    nested classes leads to Circular Dependencies between the respective
    classes caused by the compiler-generated reference to an instance of the
    enclosing class(es)".
  - Cycles inside one unit. AZ: "the intra-package cycles are usually
    considered less problematic compared to the inter-package cycles." MO
    2015: "We have observed that not all cyclical dependencies among files
    are equally harmful". Secondary (course notes on RFDS): a two-class cycle
    between a pair designed and used as one concept.
  - Necessary cycles between services. TI20: "Cyclic dependencies may be
    necessary when the output of one service should trigger an input
    microservice, for example when processing product orders result in orders
    for sub-products to be processed."
  - The structure cannot be fixed in advance. MAR: "The package structure
    cannot be designed from the top down."
- **Contributes to.** *Inference.*
  - `move-responsibility-to-break-a-cycle` and `slice-into-levels`: near
    misses (a visitor and its elements; a class and its inner class; a pair
    always used together), each with the source's fact; OYETOYAN15 as
    evidence that the cost shows in the units that depend on the cycle.
  - `merge-units-that-change-together`: a cycle between two small units as a
    signal, on TI20's reading, with TI20's caution as its failure mode. The
    entry's forwards-and-co-change tests do not mention cycles, so this is a
    proposed addition and not a duplicate.
  - The kind's question ("Does the obstructing dependency participate in a
    cycle?"): prevalence figures as a reminder that the answer is yes in
    almost every code base, so it routes but does not select.
- **Empty.** No source reports the effect of breaking a cycle.
- **Evidence.** M for MO, T19 and TI20; A for the rest.

#### CS-51 The general depends on the specific

**Specialises `invert-a-dependency` and `move-responsibility-to-break-a-cycle`.**
The mining adds the only smell entry in the cluster whose authors print their
exceptions in full, and one instance a practitioner rejected.

- **Sources.**
  - JOT13: Cyclic Hierarchy, printed with the full template (§4.1; full).
    RFDS: Cyclic Hierarchy (book 6.10; summary).
  - MO: Unhealthy Inheritance Hierarchy (2015 §III.B.3; 2019 §3.2.3; full).
  - AZ: Cyclic Hierarchy; Abstraction without Decoupling; Unutilized
    Abstraction (§IV.4, §IV.7, §IV.10; full and compact).
  - AF16: Subtype Knowledge (Table I; full). JM: Base Class depends on
    Subclass (entry; full). RIEL: #5.2 (list). JOT13: Overlooked
    Abstraction, Degraded Hierarchy (§5.1.7, §5.4.11; condensed).
- **Kinds.** `dependency-tangle`.
- **Signal.** JOT13: "This design smell arises when a supertype directly or
  indirectly refers to one of its subtypes, forming a cycle in the hierarchy".
  AZ's second form: "This AS describes a situation where a client class uses
  a service represented as an abstract type, but also a concrete
  implementation of this service, represented as a non-abstract subtype of
  the abstract type."
- **Recognition.** JOT13: "Detection Strategy: Check if the inheritance graph
  annotated with class relationships is a Directed Acyclic Graph (DAG)." MO
  2015 flags a client that depends on the parent "and all its children."; MO
  2019 weakens that to "one or more of its children.", which also matches any
  factory or composition root. AZ reports that two tools differ on exactly
  that point.
- **False positives.**
  - MO 2015: of three groups shown to the architect, one was rejected: "only
    UIH3 with 7 files has low maintenance costs." The project had 102
    detected instances.
  - AF16: "while instances of STK are common in real world programs [7],
    there is little evidence that their presence has a negative impact on
    maintainability [10]."
  - AZ holds the opposite for the first form: "it is far more likely to be an
    error or an oversight compared to any straightforward Cyclic Dependency,
    and this is why the AS is considered separately."
- **Remedy.** JOT13: "If the reference from supertype to subtype is
  accidental or incidental, refactor the supertype to eliminate such
  references. If the supertype requires the services of its subtypes,
  consider applying State or Strategy patterns [Gar07]." MO 2015: move code
  from the child to the parent. The co-author's detector paper adds a merge:
  "in some cases, it is feasible to merge both the subtype and supertype into
  one type to remove the smell".
- **Exceptions.** JOT13 prints two:
  - "This design smell might be acceptable if it is known that the supertype
    and subtype(s) are not going to change in future [SSC96]."
  - "Sometimes, to support unanticipated changes, when inheritance is used as
    registration mechanism or factory where the client should always refer to
    the supertype, it is acceptable for supertypes to refer to their
    subtypes."
  AF16 argues the second from the cost of the cure: the usual fixes add
  machinery, and "if there is one default implementation that is used in
  almost all cases, then the approach seen in Fig. 1 seems like the best
  solution."
- **Contributes to.** *Inference.* `invert-a-dependency`: the
  abstraction-bypassed form as a signal (a client that names both the
  abstraction and an implementation), and the factory or composition root as
  its near miss; JOT13's frozen-types exception duplicates the entry's
  condition that something varies. `move-responsibility-to-break-a-cycle`:
  the default-instance case as a near miss.
- **Empty.** Measured effect.
- **Evidence.** A; M for MO.

#### CS-52 A dependency the interface does not declare, or that cannot be replaced

**Duplicates the signals of `make-inputs-explicit` and
`break-a-dependency-to-create-a-test-seam`.** The mining adds named forms and
one stated counter-pressure.

- **Sources.** JM: Hidden Dependencies; Inappropriate Static; Side Effects
  (entries; full; the last an original proposition). ZIM: Difficulty to
  simulate interface (ART; full). IRC: Reduced testability (smell index;
  full). RI: the remark on unit isolation (an article; full).
- **Kinds.** `dependency-tangle`.
- **Signal.** JM: "Hidden Dependency is a situation where, inside a class,
  methods are silently resolving dependencies, hiding that behavior from the
  caller." ART: "It is hard to test a component due the difficulty to
  simulate an interface."
- **Recognition.** By the mocking a test needs. JM: "Each Global Variable is
  a hidden dependency that a tester has to mock."
- **False positives.** None measured.
- **Remedy.** Pass the dependency in; the admitted entries hold both forms.
- **Exceptions.** JM, on making a static method replaceable: "At the very
  present moment, when there are no different algorithms yet requested or
  planned, this is a stateless operation, which is acceptable for static
  methods." and "statics should be reserved for behavior that will never
  change", with a warning that the cure can be speculative (CS-42).
- **Contributes to.** *Inference.* `break-a-dependency-to-create-a-test-seam`:
  JM's stateless static as a near miss, which the entry's predicate already
  denies (a value read, not a collaborator constructed or a service called).
- **Empty.** Evidence.
- **Evidence.** A.

#### CS-53 An interface wider than any one client group needs

**Duplicates the signals of `give-each-client-group-its-own-interface`**,
admitted from `catalogue-forces` CF-41. The mining adds the one smell in this
register with a measured association with maintenance problems.

- **Sources.** MAR: fat interfaces (2000 paper; full; already CF-41). AP:
  Swiss Army Knife; Jumble (web table; summary). RFDS: the bloated-interface
  form of Insufficient Modularization (deck; summary). RIEL: #2.6 (list).
  TAX: Subsystem-API Too Large `SATL`, Swiss Army Knife `SAK` (thin). T19:
  lack of service abstraction, never experienced by an interviewee (Table
  1.7). The interface-segregation violation of YAMASHITA13.
- **Kinds.** `dependency-tangle`.
- **Signal.** MAR: "Classes that have “fat” interfaces are classes whose
  interfaces are not cohesive." AP's Jumble gives the split line: "Interface
  designs are an un-factored mixture of horizontal and vertical elements,
  leads to frequent interface changes, lack of reusability."
- **Recognition.** A table of clients against the operations they call,
  which the admitted entry already uses.
- **False positives.**
  - *Effect.* YAMASHITA13, in the same industrial study as SJOBERG13 and
    measuring problems developers reported: "the odds ratio for the code
    smell ISP Violation was the largest [Exp(B) = 7.610, p = 0.032]", and
    "Some of the problems caused by ISP Violation were: (1) Error
    propagation, (2) Change propagation, (3) Difficulties identifying the
    task context, and (4) Confusion due to inconsistent design." Six
    developers, four small systems, one project.
  - T19: no interviewee reported the service-scale form.
- **Remedy.** One interface per client group, which the admitted entry holds.
  The design-smell deck names it for a bloated interface: "Extract-class
  Client specific interfaces".
- **Exceptions.** MAR: the implementation may stay whole, and one interface
  per client is too far (already in the entry, from CF-41).
- **Contributes to.** *Inference.* `give-each-client-group-its-own-interface`:
  YAMASHITA13 as adjacent evidence for the harm its signal describes. It does
  not measure the move.
- **Empty.** Evidence for the move.
- **Evidence.** A; M for YAMASHITA13.

#### CS-54 A dependency against stability or against the declared layering

**Specialises `restrict-dependencies-to-declared-paths` and
`invert-a-dependency`**, and duplicates `catalogue-forces` CF-51 and CF-52.
The mining adds two detector definitions that are not the same test, the one
smell type that held up under expert review, and a recorded case of a remedy
being called the smell.

- **Sources.**
  - AZ: Unstable Dependency; Architecture Violation (§IV.3, §IV.12; full).
    The Arcan papers for the rule (see §4).
  - MAR: a stable package depending on a flexible one; the zones of
    exclusion; policy depending on detail (2000 paper, Stability; full;
    already CF-51).
  - TAX, restating Lippert & Roock: Upward References between Layers `URL`,
    Strict Layers Violated `SLV`, References between Vertically Separated
    Layers `RVSL`, Subsystem-API Bypassed `SAB`; and `AUD` (thin).
  - RIEL: #2.2, #3.5 (list).
- **Kinds.** `dependency-tangle`; the catalogue files
  `restrict-dependencies-to-declared-paths` under `shared-decision`.
- **Signal.** AZ: "Unstable Dependency describes a subsystem (component) that
  depends on other subsystems that are less stable than itself". TAX: "If a
  layer uses a higher located layer, the basic principle of layering has been
  ignored." and "It can always happen that a layer skips the one directly
  beneath it and accesses a layer further below instead, be it accidentally or
  on purpose."
- **Recognition.** Two tests under one name. Two tools use Martin's
  instability metric on a snapshot; a third uses co-change in the history. AZ:
  "the detection results obtained through Hotspot Detector and the ones
  obtained using Arcan or Designite are likely to be different from each
  other." For layering, conformance checking against a model the user writes:
  "the user has to manually specify the intended architecture."
- **False positives.**
  - *Judged.* DINU26: Unstable Dependency was the type that held up. Of 14
    detections, 2 were judged intended, 6 genuine and 6 partly valid:
    "Potential Redundant Abstractions are entirely false positives (25/25),
    while Unstable Dependencies are predominantly genuine issues (6/14 True
    Positive, 6/14 Partially Valid)."
  - *Perception.* SAS21: practitioners saw it as harmful and not critical,
    and "UD is less visible than the other smells: one cannot tell by looking
    at a package that it is less stable than another one without employing
    dedicated tooling."
  - *Prevalence.* AFLRT19: present in 95 of 103 projects.
- **Remedy.** Invert the dependency or route it through the declared path;
  the admitted entries hold both.
- **Exceptions.**
  - Non-volatile concrete units. MAR: "if you have tried and true modules
    that are concrete, but not volatile, depending upon them is not so bad."
    and, of concrete packages many depend on, "Such packages are harmless in
    the (0,0) zone since they are not likely to be changed."
  - Drift alone. GAR: "we do not consider the non-conformance of an
    implemented architecture to an intended architecture, by itself, to be an
    architectural smell." AZ catalogues exactly that, on a stated assumption:
    "we assumed that the intended architecture was “healthy”".
  - A remedy read as the smell. SAS21 reports practitioners who "used to
    create a dedicated interface to hide unstable components behind it as a
    “practice” to avoid the propagation of changes; however, this is
    precisely the description of a UD smell, being misinterpreted as a good
    practice." The practitioners' practice is `invert-a-dependency`. The
    disagreement is recorded in §4.8.
- **Contributes to.** *Inference.* `restrict-dependencies-to-declared-paths`:
  the layer-skip and upward-reference names as terms for its signals;
  GAR's remark as a near miss (a dependency the documents forbid that no
  recorded change has reached), which the entry's named-change condition
  already requires. `invert-a-dependency`: MAR's non-volatile exception
  duplicates its condition that something varies; the SAS21 case as a
  caution that a metric detector scores the entry's result as a defect.
- **Empty.** Evidence for either move.
- **Evidence.** A; M and X for the studies.

#### CS-55 A unit through which change propagates

**Specialises `split-by-reason-for-change` and
`give-each-client-group-its-own-interface`.** The mining adds formal
predicates, the measured association, and a clear class of intended
instances.

- **Sources.**
  - MO: Unstable Interface (2015 §III.B.1; 2019 §3.2.1; full); Crossing (2019
    §3.2.4; full).
  - AZ: Hub-Like Dependency and its variants (§IV.2; full). JOT13: Weakened
    Modularity, central form (§5.3.2). RFDS: Hub-like Modularization (book
    5.4; summary). TAX: `HM`, `UINT` (thin).
  - SBA: Bottleneck Service (repository). T18: ESB usage as Walker et al.
    detect it (secondary). ZIM: Bottleneck component (ART).
  - RMIO: an unstable module interface (a 2020 post; full).
- **Kinds.** `dependency-tangle`; `shared-decision`.
- **Signal.**
  - MO: "If a highly influential file is changed frequently with other files
    in the revision history, then we call it an Unstable Interface."
  - RFDS: "This smell arises when an abstraction has dependencies (both
    incoming and outgoing) with a large number of other abstractions."
  - RMIO: "Of course, not all changes can be hidden but it’s a design smell if
    a module’s interface is unstable."
- **Recognition.**
  - Unstable Interface, MO 2015: "For the file f1 , if there are more than
    Impactthr files which structurally depend on it and there are more than
    Changethr files which changed together with it more than cochangethr
    times, we consider it as an Unstable Interface." The thresholds are the
    analyst's ("let Impactthr be 10, Changethr be 8, and let cochangethr be
    4").
  - Hub, four incompatible rules. AZ: one tool flags a type that references
    more than seven concrete classes; one requires fan-in and fan-out of at
    least 20; one requires them balanced, "the difference between ingoing and
    outgoing dependencies must be less than a quarter of the total number of
    dependencies of the class."; one uses the mean plus one and a half
    standard deviations. "according to the different metrics and threshold
    values adopted, the detection results can be largely different."
- **False positives.**
  - *Effect.* MO 2015: files in an Unstable Interface pattern are the most
    bug- and change-prone of the four patterns; MO 2019: "Unstable Interface
    and Crossing have the largest impact, and Package Cycle has the smallest
    impact." Both instances shown to the architect in 2015 were confirmed.
  - *Selectivity.* MO 2019: "when we set the value to be 2, hundreds of
    trivial instances were identified within Cassandra." Not only large
    files: "only 24% of them are in the top 10% largest files".
  - *Judged intended.* BAKHTIN25, on hub services in 25 open-source systems:
    "Out of 251 analyzed microservices, 209 were detected as a hub by at least
    one method", of which "we concluded that 44 services are hubs, 51
    services are infrastructural hubs, and the remaining 114 services are not
    hubs and thus represent False Positives." The intended ones are named:
    "infrastructural hubs (IH), i.e., instances of microservices such as
    eureka, consul, configuration server, etc. Such services are required to
    connect to every other service due to their functionality and, thus, do
    not require the attention of the lead architect." Two authors judged.
    AFLPM20: the one package-level hub judged was harmless, "a package that
    contains utility classes which “are supposed to be used by classes of any
    kind”, as stated by the developers". MO 2019 names the same case as a
    threat: "a utility file often has more dependents than other files, so
    changes to this file are likely to cause more files to be changed
    together. In this paper, we did not distinguish such cases".
  - *Perception.* SAS22: "hubs can be intentional design choices that expose
    low-level functionality to components with a high level of abstraction
    under a single interface (as mentioned by some interviewees). Nonetheless,
    this could be a double-edged sword". SAS22 also records a ripple: "Two
    years ago I made some changes in Component X that propagated to 56
    components only because we changed the interface of that component."
  - *Agreement.* BAKHTIN25: "most considered hub detection approaches do not
    agree on the detected hubs".
- **Remedy.** MO 2015, for one confirmed instance: the interface "was overly
  complex, and had become a God interface. Divide-and-conquer would be the
  proper strategy to redesign the interface." The design-smell detector
  paper: "The smell can be refactored either by splitting the hub class using
  “extract class” or in some cases by applying “chain of responsibility”
  pattern". RMIO: stabilise the interface so that it "encapsulates the much
  larger implementation."
- **Exceptions.** Utility and infrastructure units (above). Secondary (course
  notes on RFDS): a system's few core abstractions. A split made badly
  creates the hub (AZ, quoted under CS-04).
- **Contributes to.** *Inference.*
  - `give-each-client-group-its-own-interface`: MO's Unstable Interface
    predicate as an observation for its obstruction condition (many
    dependents, and a record that they change with it).
  - `split-by-reason-for-change`: the hub as a signal, and the utility or
    registry unit as its near miss, with BAKHTIN25's counts.
  - `hide-a-changeable-decision`: RMIO's unstable interface as a signal that
    the interface names the decision.
- **Empty.** Measured effect of dividing a hub.
- **Evidence.** M for MO and the studies; A for the catalogues.

### 3.7 `implicit-composition`

#### CS-60 Interactions hidden in a shared channel or held by a central hub

**Specialises `insert-an-intermediary` and `orchestrate-the-flow`.** These are
the two ways an intermediary goes wrong: it hides who depends on whom, or it
takes on the participants' logic. Neither entry lists them as failure modes
from a primary source.

- **Sources.**
  - GAR: Ambiguous Interfaces on an event bus (QoSA §5.3; full; the
    interface form is CS-14).
  - NERI: ESB misuse, with one refactoring (§4.4; full). T19: ESB Usage
    (Table 1.3; full). T18: ESB Usage (name; Walker et al. secondary).
  - SAHP: always choreography; too much workflow (a podcast; ch. 7; full).
    RMIO: an operation with complex interactions (force page; full).
  - PONCE: Centralized Authorization (§3.10; compact).
  - RIEL: uses between siblings in one container, #4.14 (list; already
    `catalogue-forces` CF-60).
- **Kinds.** `implicit-composition`; `step-coordination`.
- **Signal.**
  - Hidden dependencies. GAR: "This smell appears especially in event-based
    publish-subscribe systems, where interactions are not explicitly modeled
    and multiple components exchange event messages via a shared event bus."
    and "A change to one publisher service of a component could impact (n −
    1) components, since all components appear to be subscribed to the event,
    even if they immediately discard this event."
  - Logic in the pipe. NERI: "When positioned as a single central hub (with
    the services as spokes)", and "Such ESB abuse may lead to undesired
    centralisation of business logic and dumb services".
  - No owner for the flow. SAHP's authors: "if you have a really complicated
    workflow with a lot of possible error conditions, that complexity has to
    go somewhere."
- **Recognition.** GAR recovered the real dependencies of its system by hand:
  determining them "was difficult". Walker et al. detect a bus as "a module
  with a high, almost outlier, number of connections and a relatively equal
  number of incoming and outgoing connections." The group that wrote NERI
  has no rule for ESB misuse in its detector.
- **False positives.** None measured. T19: 2 of 27 interviewees reported ESB
  usage; NERI: 6 of 41 studies, the least covered smell.
- **Remedy.**
  - Declare the subscriptions. GAR: "A more precise interface would increase
    understandability by narrowing the number of possible subscribers to the
    publishing service."
  - Keep the pipe dumb. NERI: "the topology should be refactored to remove
    the dependency on a single middleware component instance." and "The
    “smart” part should be left to the microservices". T19: "Adopt a
    lightweight message bus instead of the ESB."
  - Give the flow an owner. SAHP's authors: "there's a pretty strong
    correlation to complexity of workflow and need for orchestration." This
    is `orchestrate-the-flow`.
- **Exceptions.**
  - The bus buys replaceability (GAR; see CS-14).
  - What is wrong with a service bus is disputed. T19 names only a
    registration cost: "ESB adds complexities for registering and
    de-registering services on the ESB." Walker et al.: "There are pros and
    cons to this approach."
  - Centralising at the edge is commended by one review and a smell in
    another by the same group (§4.9): PONCE flags authorisation done only at a
    gateway because "the central authorization point tends to become a
    bottleneck".
- **Contributes to.** *Inference.*
  - `insert-an-intermediary`: two failure modes, each with a source. The
    intermediary's contract precondition (message forms, ordering, delivery
    and failure handling written down) is the entry's guard against the
    first; nothing in it guards against logic moving into the intermediary.
  - `orchestrate-the-flow`: SAHP's complexity condition as a signal, and
    NERI's hub as its failure mode when the coordinator takes the
    participants' decisions as well as the flow's.
- **Empty.** A test for when an intermediary holds too much.
- **Evidence.** R for GAR; A for the rest; M for T19.

### 3.8 `requirement-coupling`

No smell catalogue names a required guarantee as the cause of a coupling.
They describe the structure and prescribe a structural remedy. The one
exception is a remark, not an entry: the authors of *The Hard Parts* advise
questioning a transactional requirement before merging for it (CS-22), and
their chapter 7 has the business sponsor settle a conflict between an
integrator and a disintegrator (already `catalogue-forces` CF-66). CS-22 and
CS-44 carry this kind as a secondary. §6 records the silence.

### 3.9 `over-split`

The smell catalogues are the main published source for this kind. Every
catalogue that lists a too-large unit lists a too-small one, and four of them
warn that the cure for either produces the other.

#### CS-40 Units split more finely than they pay for

**Duplicates the signals of `merge-units-that-change-together`,
`inline-a-function-into-its-only-caller` and
`consolidate-deployment-keep-the-logical-boundary`**, and duplicates
`catalogue-forces` CF-70 and CF-73. The mining adds names at every scale, the
recognition texts, and evidence that the people who own the code rarely see
the class-scale form as a problem.

- **Sources.**
  - RMIO: More the merrier; an excessively fine-grained architecture (posts;
    full). T19: Microservice Greedy (Table 1.5; full). T18 (name). TI20: Nano
    Microservice (§4.1.4; full). SBA: Nanoservices; Sand Pile; Golden Hammer
    (repository). SAHP: grains of sand; "Not every portion of an application
    has to be microservices" (a podcast; ch. 7; full).
  - IRC: Extreme decomposition; Confetti design (smell index; full).
  - FOW: Lazy Element (ch. 3; full). JM: Lazy Element (entry; full). KER:
    Freeloader (sheet). JOT13: Trivial Abstraction (§5.1.5). RFDS:
    Unnecessary Abstraction (book 3.5; summary). AP: Poltergeists (web table
    and slides; summary). RIEL: the proliferation of classes; #5.15 (preface
    and list). APOSD: shallow classes; classitis; over-decomposition (notes
    and the debate; summary; already CF-70).
  - TAX: Too Small Packages/Subsystems `TSP`, Lazy Class `LC2`, Poltergeist
    `POL`, and the grammar smells TooModular `GXTM` and TooCoupled `GXTC`
    (thin).
- **Kinds.** `over-split`.
- **Signal.**
  - SBA: "A service is too fine-grained so that its communication and
    maintenance efforts outweigh its utility. Such services often require
    several other coupled services to complete an abstraction."
  - RMIO: "Defining more services moves complexity from within the services
    to between the services." and "Defining more services also increases the
    risk that changes will require multiple services to change it lockstep,
    which requires more coordination and planning and slows down
    development."
  - JM: "If a method, variable, or class does not do enough to pay for itself
    (for increased complexity of the project), it should be combined into
    another entity."
  - TAX, restating Lippert & Roock: "Packages/Subsystems with one or two
    classes are often not worth the effort of introducing them: the
    complexity created by the package/subsystem is not offset by its
    additional structuring."
- **Recognition.**
  - T19: "Microservices with very limited functionalities (e.g., a
    microservice serving only one static HTML page)".
  - TI20: "(1) the system has a large number of microservices; (2)
    microservices exchange a lot of information; or, (3) cyclic dependencies
    exist."
  - RMIO: "the, all too common, one service per developer architecture is
    probably too fine-grained." and time spent "writing collaboration logic."
  - SBA: "A nanoservice interface provides only one or very few operations."
  - The design-smell detector: a type with no methods and fewer than five
    fields.
- **False positives.**
  - *Perception.* PALOMBA14: "There are some smells that are generally not
    perceived by developers as design problems. Those smells are Class Data
    Should Be Private, Middle Man, Long Parameter List, Lazy Class, and
    Inappropriate Intimacy."
  - *Effect.* PALOMBA18: Lazy Class is one of four smells with no
    change-proneness effect. T19: 4 of 27 interviewees reported Microservice
    Greedy, median harm 3 of 10. TI20 rates the nano service low for
    developers and for users.
  - *Detector.* Unnecessary Abstraction produced one false positive in
    twenty detections where the design-smell detector was checked. Walker et
    al. found no greedy services on two benchmarks, and none by hand.
  - *The other side.* RMIO ranks an excessively fine-grained architecture as
    one of two smells that hinder development. The catalogues that surveyed
    practitioners rank it low; the consultant who sees failed adoptions ranks
    it high (§4.11).
- **Remedy.** Merge or inline, which the admitted entries hold. RMIO sets a
  floor: "a better approach to service decomposition is to start with one
  service per team since that’s the bare minimum needed for the teams to be
  loosely coupled." and "Additional services should only be defined when
  doing so clearly solves a problem with, for example, maintainability or
  testability." SBA's Sand Pile: "Regroup related elementary services into
  one software component with a common interface."
- **Exceptions.**
  - Smaller units have benefits. RMIO: "On the one hand, defining more
    services has several benefits. Each service is smaller and easier to
    understand and change. It’s also easier and faster to test.", limited by
    "there are diminishing returns with increasing the number of services."
    TI20: "Nano microservices increase the opportunities for reuse".
  - The merge overshoots. TI20: "The refactoring of nano microservices
    antipatterns can also lead to Wrong Cuts or Mega Microservices." SAHP's
    authors describe teams that "start putting things back together" and end
    with "this wad of things that are bundled together in an ad hoc way."
    AP's own catalogue holds both directions without a line between them:
    move behaviour out of The Blob, and for Poltergeists "Regroup into
    cohesive larger classes".
  - The causes are the catalogue's own moves. JM: "This smell can happen due
    to the aggressive refactorization process in which the functionality of a
    class was truncated."
  - APOSD, in the debate with Martin: "We agree that it is possible to
    over-decompose", against Martin's "They can always be inlined if we judge
    them to have gone too far."
- **Contributes to.** *Inference.*
  - `merge-units-that-change-together` and
    `consolidate-deployment-keep-the-logical-boundary`: recognition texts at
    service scale; RMIO's one-service-per-team floor as an observation for
    their ownership test; the overshoot as a failure mode with TI20 and SAHP
    as sources.
  - Every split entry: JM's and TI20's statement that the split's own
    over-application produces this kind, as a force.
  - PALOMBA14 and PALOMBA18 as evidence that the class-scale signal is weak
    alone, which fits the entries' requirement of a co-change or
    comprehension test and not a size test.
- **Empty.** No source gives a size below which a unit is too small that a
  second source repeats. No study measures merging.
- **Evidence.** A for RMIO, SBA, SAHP, IRC and the class-scale catalogues; M
  for T19, TI20 and the studies.

#### CS-41 A unit that only forwards

**Duplicates one signal of `merge-units-that-change-together`** ("a unit's
operations mostly forward to another unit's"). The mining adds the evidence
that removing such a unit may raise, not lower, the cost of change, and the
trade-off with CS-09.

- **Sources.** FOW: Middle Man (ch. 3; both editions; full). JM: Middle Man
  (entry; full). KER: Middle Man (sheet). JOT13: Delegating Abstraction
  (§5.1.3). RIEL: agent classes, #3.10 (list). APOSD: pass-through methods
  (slide; name, no held definition). TAX: Middle Man `MM`; Too Many Layers
  `TML` (thin). ZIM: excessive middleware (ART).
- **Kinds.** `over-split`.
- **Signal.** FOW: "You look at a class’s interface and find half the methods
  are delegating to this other class." TAX, restating Lippert & Roock: "One
  indication of unnecessary indirections are dumb delegations: one method
  simply invokes another method without implementing any functionality of its
  own."
- **Recognition.** FOW's "half the methods". No threshold beyond it.
- **False positives.**
  - *Effect.* PALOMBA18: no change-proneness effect while a class is a
    middle man, and removing one "is expected to increase the
    change-proneness of classes, since the non-smelly class will implement
    (without delegation) a set of responsibilities that are likely to be
    maintained by developers, thus triggering new changes." HALL14: "Middle
    Man reduced faults only in ArgoUML and Speculative Generality reduced
    faults only in Eclipse", and "We conclude that arbitrary refactoring is
    unlikely to significantly reduce fault-proneness and in some cases may
    increase fault-proneness."
  - *Perception.* PALOMBA14: "high levels of delegation between classes do
    not seem to bother developers."
- **Remedy.** FOW: "After a while, it is time to use Remove Middle Man (192)
  and talk to the object that really knows what’s going on." The two editions
  disagree on a middle man that adds behaviour: the first turns it into a
  subclass of the real object, the second folds it in by delegation.
- **Exceptions.**
  - Delegation is how encapsulation works. FOW: "Encapsulation often comes
    with delegation." JM: "Encapsulation (hiding internal details) in the
    world of Object-Oriented Programming is a typical pattern [[1](#sources)].
    However, the problem arises when it goes too far".
  - It is the result of curing CS-09. JM: "This can happen due to
    over-zealous refactorization of Message Chains." MANT's page: "Middle Man
    smell on the other hand represent a problem that might be created when
    trying to avoid high coupling with constant delegation."
  - Riel hedges: "During design time, many agents are found to be irrelevant
    and should be removed." Many, not all.
  - Not stated anywhere read: whether a forwarder that is a proxy, an adapter
    or a facade is excused. JOT13 lists the smell's variants without comment
    (§6).
- **Contributes to.** *Inference.* `merge-units-that-change-together`:
  PALOMBA18 is already cited there through a survey; this register read it
  and can confirm the entry's wording that the removal's effect was expected
  and not measured, and add HALL14. `hide-a-delegate-behind-its-server`: the
  antagonism, already guarded by its own-reasons condition.
- **Empty.** A test that tells a forwarder that hides something from one
  that does not.
- **Evidence.** A; M for the studies.

#### CS-42 Structure built for a variation nobody uses

**Duplicates `catalogue-forces` CF-03** ("Protect only a variation you can
name"), whose disposition fed the variation conditions of
`invert-a-dependency`, `separate-policy-from-mechanism`,
`hide-a-changeable-decision` and `purposeful-ports`. The smell catalogues add
a recognition test and the detector evidence.

- **Sources.** FOW: Speculative Generality (ch. 3; full). JM: Speculative
  Generality (entry; full). KER (sheet). JOT13: Unnecessary Hierarchy;
  Unutilized Abstraction (§5.4.10, §5.1.6). RFDS: Speculative Hierarchy;
  Unutilized Abstraction (book 6.5, 3.6; summary). AZ: Ambiguous Interface in
  its second sense (§IV.9; full). RIEL: #5.15 (list). TAX: Overgeneralization
  `OG`, Speculative Generality `SG` and four related entries (thin). SBA:
  Golden Hammer (repository).
- **Kinds.** `over-split`.
- **Signal.** FOW: "You get it when people say, “Oh, I think we’ll need the
  ability to do this kind of thing someday” and thus add all sorts of hooks
  and special cases to handle things that aren’t required." RFDS: "This smell
  arises when one or more types in a hierarchy are provided speculatively
  (i.e., based on imagined needs rather than real requirements)."
- **Recognition.** FOW: "Speculative generality can be spotted when the only
  users of a function or class are test cases." JOT13: "a supertype has at
  most one concrete subtype". RIEL #5.15: "Be very suspicious of any derived
  class for which there is only one instance."
- **False positives.**
  - *Detector.* Unutilized Abstraction is the design smell its detector gets
    wrong most, because the users lie outside the analysed code: "The tool
    generates false positive instances of unutilized abstraction majorly due
    to the project which is using the abstraction is not included in the
    analysis (for example a test project)." It is also the most frequent
    design smell that detector reports (21.6% of instances in 1,988
    repositories), so the largest count is the least reliable.
  - *Effect.* HALL14: Speculative Generality was associated with fewer
    faults in one of three systems and had no effect in the others.
    PALOMBA14: its perception depends on the case.
- **Remedy.** Collapse or inline: FOW names Collapse Hierarchy, Inline
  Function and Inline Class. These are the admitted merge and inline entries.
- **Exceptions.** FOW: "If all this machinery were being used, it would be
  worth it. But if it isn’t, it isn’t." JM marks it antagonistic to Dubious
  Abstraction, and sets it against making a fixed binding replaceable
  (CS-52). Secondary (course notes on RFDS): a deep hierarchy in a framework
  is built for its users to extend.
- **Contributes to.** *Inference.* CF-03's entries: FOW's and JOT13's tests
  (used only by tests; one concrete subtype) as observations for the
  condition that a variation exists; the detector's scope error as a near
  miss (an abstraction whose users are outside the analysed scope).
- **Empty.** Evidence of the cost of unused generality.
- **Evidence.** A; M for the studies.

#### CS-43 Separately deployed units that change and release together

**Duplicates the signals of `consolidate-deployment-keep-the-logical-boundary`**
(which carries "distributed monolith remedy" as an alias) **and
`group-services-behind-a-domain-gateway`.** The mining adds the primary
wording, a detection method and a striking gap between two sources on how
often it is seen.

- **Sources.** RMIO: the distributed monolith, defined in passing in six
  pages; services that change in lockstep; end-to-end testing as an
  anti-pattern (posts; full). T19: Sloth, a practitioner proposal, and lesson
  learned 4 (Table 1.7, §1.5; full). NERI: multiple services in one
  container (§4.1; full; the deployment form, see CS-U1).
- **Kinds.** `over-split`.
- **Signal.** RMIO: "a distributed monolith, where some or all services
  regularly change in lockstep." and, of a system released behind end-to-end
  tests, "You have a monolith - the unit of deployment - that’s comprised of
  services. Or, in other words, a distributed monolith."
- **Recognition.** RMIO: "One way to detect tight design-time coupling is to
  analyze Git commits to identify services that frequently change in
  lockstep." and, as a metric to track, "the frequency of breaking changes
  made to each service’s API". The release practice is itself a sign: "Some
  organizations, however, insist on end-to-end testing of the application
  before release."
- **False positives.** T19 lists the nearest practitioner proposal, "Creation
  of a distributed monolith due to the lack of independence of
  microservices", as experienced by none of its 27 interviewees. RMIO gives
  no count or case. The two sources' samples differ: conference attendees
  with at least two years of microservices experience against a consultant's
  clients.
- **Remedy.** RMIO gives two, with the cost of the first: "One solution would
  be to merge the two services, which simplifies development although might
  not address team autonomy. Another option, would be to reassign
  responsibilities and redefine APIs to reduce the degree of coupling." The
  first is `merge-units-that-change-together` or the consolidation entry; the
  second is `place-a-responsibility-with-the-data-it-uses`, for which RMIO
  gives a case: "moving the calculation of an order’s subtotal from the Order
  Service to the Restaurant Service reduced design-time coupling between the
  two services." For the test-bound form: "Rather than adopt end-to-end
  testing, the solution is to fix the architecture. An organization must
  reduce the number of services."
- **Exceptions.**
  - The single deployable is not the fault. RMIO: "the monolithic
    architecture is not an anti-pattern." and "If an organization insists on
    end-to-end testing before release then they should consider migrating to
    a monolithic architecture."
  - The same coupling costs less inside one code base. RMIO: "the
    consequences of two tightly design-time coupled packages in a monolith is
    not as severe as two tightly coupled microservices. A monolith has a
    single code base and so changing two packages simultaneously is
    relatively easy. It’s a single commit."
- **Contributes to.** *Inference.*
  `consolidate-deployment-keep-the-logical-boundary`: RMIO's detection method
  as an observation for its always-release-together test; the end-to-end test
  gate as a signal; RMIO's last quotation as evidence for the entry's claim
  that the boundary that costs is the deployment one. T19's zero as a caution
  on how often the signal is reported.
- **Empty.** How much co-change counts as "regularly".
- **Evidence.** A for RMIO; M for T19's count.

#### CS-44 One operation spans many units

**Duplicates `catalogue-forces` CF-72 and CF-66**, whose dispositions fed the
merge and consolidation entries and the two promise-weakening entries. The
smell catalogues add names and a runtime framing.

- **Sources.** SAHP: too much workflow between services (ch. 7; full;
  already CF-72). RMIO: an operation with low availability and high latency
  because it spans too many services (Assemblage page, one line; the
  runtime-coupling page; full). SBA: Service Chain; The Knot (repository).
  RI: SLA Inversion, first edition only; Integration Points (slides and
  extract; summary). TAX: the performance smells Falling Dominoes `PFD` and
  The One Lane Bridge `POLB` (thin).
- **Kinds.** `over-split`; `requirement-coupling` where a promised
  availability or latency is what the chain breaks.
- **Signal.** RMIO: "Operation that have low availability and high latency
  because they span too many service and require too many network round
  trips". SAHP: "if Service C goes down, all other services become
  nonoperational because of a transitive dependency with Service C". SBA: "A
  chain of service calls fulfills common functionality."
- **Recognition.** SAHP counts the share of requests that need the chain and
  the hops each takes. No detector.
- **False positives.** None measured.
- **Remedy.** SAHP: "it might be best to consider keeping the services
  together." RMIO: "One way to reduce an operation’s runtime coupling is to
  reduce the number of services that implement it.", or make the service
  self-contained, answering at once and finishing later, at a cost: "it makes
  the client more complex since it must be able to handle partial outcomes
  and somehow determine the final outcome of the operation."
- **Exceptions.** SAHP: "This assumes, of course, that overall performance
  matters." Nygard, on why finer division makes the first of his
  anti-patterns worse: "the more we move toward a large number of smaller
  services, the more we integrate with SaaS providers, and the more we go API
  first, the worse this is going to get."
- **Contributes to.** *Inference.* Nothing beyond CF-72 and CF-66, except
  Nygard's remark as a force for every service-scale split, and RMIO's
  client-complexity cost for the asynchronous alternative, which bears on
  `put-distribution-in-the-interface`.
- **Empty.** Thresholds; measured effect.
- **Evidence.** A; R for RI.

#### CS-45 Consumers must know how the system is partitioned

**Specialises `group-services-behind-a-domain-gateway`**, whose route is a
domain capability served by several services. The edge gateway the smell
catalogues prescribe is a different unit, and its over-use is itself a smell.

- **Sources.** T19: No API-Gateway (Table 1.3; full). T18 (name). NERI: No
  API gateway, with one refactoring (§4.2; full). TI20: No API Gateway
  (§4.3.3; full). MF: the detector rule (code). AP: Stovepipe System (web
  table and slides; summary). ZIM: Many communication channels; Many
  different interfaces (ART). PONCE: Publicly Accessible Microservices;
  Centralized Authorization (compact).
- **Kinds.** `over-split`; `caller-obligation`.
- **Signal.** The sources mean two different sets of callers.
  - External consumers. TI20: consumer applications need to be aware "of how the
    application is partitioned into microservices." NERI: "the
    clients of the application necessarily have to invoke its microservices
    directly."
  - Services among themselves. T19: "Microservices communicate directly with
    each other."
  - AP's Stovepipe System is the general form: "Ad hoc integration solutions
    and lack of abstraction lead to brittle, un-maintainable architectures".
- **Recognition.** MF: any externally reachable node that is not a message
  router. T19's detection text is any direct communication between services,
  which flags every service-to-service call. Walker et al. (secondary) warn
  above fifty modules and say: "Not having an API gateway is something that
  is not always possible to determine from code analysis alone." Their
  detector missed a gateway that one benchmark has.
- **False positives.** T19: 4 of 27 interviewees, median harm 5 of 10; its
  own problem text is a threshold: "Our interviewees reported being able to
  work with systems consisting of 50 interconnected microservices; however,
  if the number was higher, they started facing communication and
  maintenance issues."
- **Remedy.** Add a gateway. NERI: gateways "act as single entry points for
  all clients", and "The authors of all the selected studies discussing the
  No API Gateway smell agree". AP: "Proper use of abstraction, subsystem
  facades, and metadata leads to adaptable systems."
- **Exceptions.**
  - The gateway costs latency. TI20: "Implementing an API gateway may also
    slow down the microservices response times as it adds additional network
    operations."
  - The gateway accumulates what it should not. PONCE makes authorisation
    done only at the gateway a smell: "only handles authorization centrally,
    typically at the edge, while it does not enact any fine-grained
    authorization control at the microservices-level". NERI states no cost
    and commends centralising there: "rather than implementing end-user
    authentication or throttling in each microservice, these can be
    implemented once for the whole application in the API gateway".
  - A hub is the next smell. See CS-55 and CS-60.
- **Contributes to.** *Inference.* `group-services-behind-a-domain-gateway`:
  TI20's sentence as a signal; T19's fifty-service remark as an observation
  on when the cost begins; PONCE's and TI20's costs as forces. The edge
  gateway serves all capabilities at once, where the entry's gateway serves
  one domain; admission should decide whether that is a variant or outside
  the predicate.
- **Empty.** Preconditions for an edge gateway; what may be centralised in
  it.
- **Evidence.** M for T19 and TI20; A for NERI, AP, ZIM and PONCE.

### 3.10 `joint-verification`

No smell catalogue read has an entry about what must be checked together.
Their unit of harm is change, comprehension or runtime failure, not the scope
of a proof or a test. The nearest statements are two remarks, recorded here
without a candidate:

- Nygard, against reading unit isolation as sufficient: "The trouble is that
  problems emerge in the white spaces between units." (an article by the
  author). *Inference:* this is the observation behind
  `check-the-joint-at-component-observations`, from production experience,
  with no method.
- RMIO, on a release that needs end-to-end tests (CS-43): the test gate is a
  sign that the units cannot be checked alone.

§6 records the silence.

### 3.11 `transition-obstacle`

#### CS-70 Signs that an existing system resists the move, and when to leave it alone

**Specialises the signals and contraindications of the transition entries.**
The smell catalogues name few transition obstacles. What they add is the
reengineering patterns' stance on when a detected problem should not be
fixed at all, which no admitted entry states.

- **Sources.**
  - OORP: Fix Problems, Not Symptoms; If It Ain't Broke, Don't Fix It; the
    tolerated cases in each cluster (Setting Direction, Redistribute
    Responsibilities; full).
  - SBA: Data-Driven Migration; Big Bang; No Legacy (repository). AP:
    Autogenerated Stovepipe; Lava Flow; Dead End (site; the second at
    length). TAX: `AS` (thin).
  - IRC: Api rot and semantic diffusion; Feature/release inertia; Limited
    evolvability (smell index; full). ZIM: slow data migration after a
    schema change (papers and ART; full).
  - FOW: when not to refactor (an article by the author; full). VAUCHER09
    and TUFANO17 for how long detected smells persist.
- **Kinds.** `transition-obstacle`.
- **Signal.**
  - SBA: "You migrate from a monolithic application to a microservices
    architecture and try to migrate both service functionality and the
    corresponding data together."
  - AP: "Dead code and forgotten design information is frozen in an
    ever-changing design."
  - IRC: "API providers are reluctant to introduce new features because of
    the commitments made and guarantees given to existing API users (for
    example, in an SLA)."
  - AP's Autogenerated Stovepipe, as TAX restates it: "This smell arises when
    existing software system is converted to a distributed infrastructure
    without considering a change in the design and architecture of the
    system."
- **Recognition.** OORP reads the history for where the trouble lies:
  entities that change often, and those from which functionality was
  removed. "Portions of the software system that have been heavily extended
  are simply a sign of growth, not of evolution of the design."
- **False positives.** OORP, on metric outliers as a way to find problems:
  "Some of the entities having exceptional measurements will turn out not to
  be problematic. Metrics are only a heuristic and false positives are likely
  to occur." and "Up until now, no experiments exist that count how many
  problems remain undiscovered, nor is there any work on assessing the
  severity of the problems discovered." TUFANO17, across 200 projects: "80%
  of smells survive in the system. Also, among the 20% of removed instances,
  only 9% are removed as a direct consequence of refactoring operations."
- **Remedy.** OORP chooses among three by where the trouble shows:
  - Wrap. "If the code of a legacy component is basically stable, and
    problems mainly occur with changes to clients, then the problem is likely
    to be with the interface to the legacy component, rather than its
    implementation, no matter how nasty the code is."
  - Refactor. "If the legacy component is largely defect-free, but is a major
    bottleneck for changes to the system, then it should probably be
    refactored to limit the effect of future changes."
  - Replace, where defects are many (the read-through bridge the catalogue
    already cites).
  SBA, for the data: "After reaching a stable level of service granularity,
  migrate the data."
- **Exceptions.** This candidate is mostly exceptions.
  - OORP: "Software artifacts that are stable and do not threaten the future
    of the legacy system are not “broken” and do not need to be
    reengineered, no matter what state the code is in." and "There may well be
    parts of the legacy system that may be ugly, but work well and do not pose
    any significant maintenance effort. If these components can be isolated
    and wrapped, it may never be necessary to replace them."
  - OORP: "Anytime you “fix” something, you also risk breaking something
    else in the system."
  - FOW: "But just because code smells bad isn't enough of a reason on its
    own to refactor it." and "So if you don't need to to read and understand
    some code, then its poor structure won't harm you and you can happily
    leave it alone for a while."
  - GAR: "refactoring to reduce or eliminate an architectural smell may
    involve risk and almost always requires investment of developer effort."
  - AFLPM20, of developers shown true positives: no refactoring was wanted,
    because "the refactoring activity is too expensive and because sometimes
    the smell presence is" unavoidable.
- **Contributes to.** *Inference.*
  - The guide's shared fallback text already keeps the unchanged baseline
    available. OORP's rule gives that baseline a stated condition: stable,
    and not in the way of a planned change. It is a contraindication for
    every move on an existing system, and its alternative is "no change".
    Admission may prefer to cite it in the existing-system reference of the
    skill, not in each entry.
  - `dual-write-backfill-and-switch` and the other store moves: SBA's
    data-driven migration as a contraindication on order (settle the units
    before moving the data).
  - `intercept-at-the-edge`: OORP's wrap case as a signal.
- **Empty.** A test for "stable" that a second source repeats.
- **Evidence.** R for OORP; A for the rest; M for the studies.

### 3.12 `missing-decision`

#### CS-80 No stated compatibility promise

**Duplicates `state-the-compatibility-promise`**, the only admitted entry on
this kind. The smell catalogues add a name, counts and the cost of the
remedy.

- **Sources.** T19: API Versioning (Table 1.2; full). T18 (name). TI20: No
  API Versioning (§4.3.7; full). SBA: API Versioning (repository; secondary
  for T18). IRC: several smells that the evolution refactorings answer
  (smell index; already mined by `catalogue-moves`).
- **Kinds.** `missing-decision`.
- **Signal.** T19: "APIs are not semantically versioned."
- **Recognition.** A pattern match on interface paths. Walker et al.'s
  detector matched its authors' manual count exactly on two benchmarks (76
  and 62), which shows the rule finds unversioned paths and nothing about
  whether a promise was needed.
- **False positives.** T19: 6 of 27 interviewees, median harm about 6 of 10.
- **Remedy.** T19: "APIs need to be semantically versioned to allow services
  to know whether they are communicating with the right version of the
  service or whether they need to adapt their communication to a new
  contract."
- **Exceptions.** TI20: "it slows down development and deployment and leads
  to having to maintain multiple versions of the same APIs."
- **Contributes to.** *Inference.* `state-the-compatibility-promise`: TI20's
  cost as a force; T19's count as evidence that the omission is reported in
  practice. A version number in a path is not the promise the entry
  requires, so the detector's match is a near miss.
- **Empty.** Nothing the entry lacks.
- **Evidence.** M.

#### CS-81 A remote call with no stated failure rule

**New, or unmapped: admission decides.** The vocabulary's `missing-decision`
key names an absent failure rule. No admitted entry gives a remote call a
bound, a failure outcome or a limit on what one consumer's failure can take
from another. The earlier leaves recorded candidates driven by a quality
attribute as unmapped, and availability is one. Both readings are stated.

- **Sources.**
  - NERI: Wobbly service interactions, with four refactorings (§4.3; full).
    MF: the rule (code). T19: Timeout, a practitioner proposal no interviewee
    had experienced (Table 1.7). TI20: Timeouts (§4.3.4; full).
  - RI: Integration Points; Cascading Failures; Blocked Threads; Slow
    Responses; Unbounded Result Sets; Unbalanced Capacities; and the
    patterns Timeouts, Circuit Breaker, Bulkheads, Fail Fast, Handshaking
    (slides and extracts; one section in full).
  - TAX: the performance smell Falling Dominoes `PFD` (thin).
- **Kinds.** `missing-decision`; `caller-obligation`.
- **Signal.**
  - NERI: an interaction "is “wobbly” when a failure in mf can result in
    triggering a failure also in mi", which happens when the caller "is not
    provided with any solution for handling the possibility of mf to fail and
    be unresponsive."
  - RI: "A cascading failure occurs when a crack in one layer triggers a
    crack in a calling layer."
  - RI, of a caller that trusts its supplier to limit what comes back:
    "Don’t rely on the data producers. Their behavior can change overnight."
- **Recognition.** MF's rule: an interaction to a service that has neither a
  circuit breaker nor a timeout. An interaction that is not annotated counts
  as having neither, so the rule flags every plain call.
- **False positives.** No validation of MF was found. NERI: 28 of 41 studies
  discuss the smell, the most of its seven; that counts writing, not
  occurrence. T19 lists the nearest proposal as never experienced by its
  interviewees.
- **Remedy.** NERI gives four with literature weights, and one cost.
  - Circuit breaker (27 mentions): "the interaction protocol between two
    microservices is unaltered". RI: "Calling code must be prepared to
    degrade gracefully." and "Might motivate changes in business rules.
    Conversation needed!"
  - Timeouts (14 mentions). RI: "Calling code must be prepared for timeouts."
  - Bulkhead (13 mentions): "if cascading failures cannot be avoided, they
    should at least be limited by exploiting bulkheads". RI: "Capacity
    tradeoff: less resource sharing across pools."
  - Message broker (10 mentions): "there is no direct interaction between the
    two microservices, and the invoker does not fail when the invoked
    microservice fails", at a cost: "the usage of message brokers is more
    costly compared to circuit breakers. The reason is that message brokers
    require to intervene on the interaction protocol between two
    microservices". This one is `insert-an-intermediary`.
  - TI20, of the circuit breaker: "Implementing circuit breakers requires
    updating all microservices to call one another via the circuit breakers
    as proxies."
- **Exceptions.** RI: the group's detector does not check for a bulkhead,
  and RI ranks a circuit breaker below a protocol in which the supplier can
  refuse work: "Circuit breakers are a stopgap you can use when calling
  services that cannot handshake."
- **Against the catalogue.** *Inference.*
  - *As a move.* Each remedy changes a promise or a party: the caller's
    result gains a degraded outcome, a shared pool is partitioned, a supplier
    gains the right to refuse. By the inherited test (the intervention
    changes parties, state, interfaces, promises or where an obligation
    sits), they qualify. The before-condition is a call across an
    independent-failure boundary whose caller has no stated outcome when the
    supplier is slow or silent.
  - *Overlap.* `put-distribution-in-the-interface` shares that boundary. Its
    predicate concerns an effect that may or may not have been applied and a
    key that makes a repeat safe. It says nothing about a call that never
    returns, so its predicate denies this case. `insert-an-intermediary`
    holds the broker remedy. `partition-components-under-one-separation-mechanism`
    holds a partition under `joint-verification`, for a checked property, not
    for availability.
  - *As unmapped.* The driver is availability. The sources give no
    structural before-condition beyond the existence of a remote call, and no
    precondition that tells a call that needs a breaker from one that does
    not. On that reading the row joins CS-U2.
  - *Proposed:* record as a candidate for one thin entry (state a time bound
    and a failure outcome for a call across a failure boundary), with the
    breaker, the bulkhead and the refusing protocol as its deliveries, or
    record as unmapped with the gap named. The register does not choose.
- **Empty.** Preconditions, a check, an inverse, and any evidence beyond
  production experience and counts of mentions.
- **Evidence.** A for NERI and TI20; R for RI.

#### CS-82 A division or a responsibility that nobody decided or owns

**Duplicates `catalogue-forces` CF-91** (every responsibility has exactly one
owner) and the gap that leaf recorded: the `no` stream of `missing-decision`
is empty. The anti-pattern catalogues add names for the organisational form.

- **Sources.** AP: Architecture by Implication; Stovepipe Enterprise; Cover
  Your Assets; Lava Flow; Design by Committee (web tables; summary). ZIM:
  unclear roles of entities (a name from Stal). RI: Force Multiplier (an
  interview; summary). JOT13: Incomplete Abstraction's first case (§5.1.1).
  RMIO: "Microservices ate my application" (a 2025 post; full).
- **Kinds.** `missing-decision`.
- **Signal.** AP: "System that is developed without a documented
  architecture; often due to overconfidence based on recent success." and
  "Document driven software processes often employ authors who list
  alternatives instead of making decisions." JOT13: "A responsibility is
  partially fulfilled by an abstraction, and the rest of it is not covered
  elsewhere."
- **Recognition.** None that is a test. AP's long entries open with remarks
  overheard on projects.
- **False positives.** None measured.
- **Remedy.** AP's remedies are process: record the architecture from
  several viewpoints; inspect documents for decisions. RMIO: "Own your design
  decisions".
- **Exceptions.** AP's Known Exceptions sections for these entries were not
  open. A reader of the book reports the kind of thing they hold: "a
  stovepiped system, which may be undesirable in a production environment,
  may be totally acceptable in a prototype or research and development
  environment" (secondary: Jimenez, a term paper the authors host).
- **Contributes to.** *Inference.* Nothing for an entry. These are signals
  that a decision is missing, and the catalogue's `missing-decision` kind
  routes them; AP's remedies are loop and process steps, whose owner is the
  redesign process. Recorded for the maintainer beside CF-91's gap.
- **Empty.** Everything but names.
- **Evidence.** A.

### 3.13 Unmapped: smells whose driver has no vocabulary key

These follow the unmapped dispositions of `catalogue-moves-a.md` §3.13 and
`catalogue-forces-a.md` §3.13. Each is recorded, not proposed for admission.
Together they are well over half of what the microservice, anti-pattern and
stability catalogues hold.

#### CS-U1 Deployment, operations and observability

- **Sources.** T19: Hardcoded Endpoints, Local Logging, Lack of Monitoring
  (Tables 1.2, 1.4). NERI: Multiple services in one container;
  Endpoint-based service interactions, with service discovery and a message
  router as remedies (§4.1, §4.2). TI20: Manual Configuration, No CI/CD,
  Multiple Service Instances Per Host, No Health Check, Local Logging,
  Insufficient Monitoring, Hardcoded Endpoints (§4.2–4.4). MF: two rules.
  The configuration-implementation smells of TAX.
- **Why unmapped.** *Inference.* Each concerns how units are packaged,
  located or watched, not how responsibilities, state or promises are
  divided. T19's two most-reported entries are here: Local Logging (17 of 27)
  and Hardcoded Endpoints (10 of 27, joint highest harm).
- **What bears on the catalogue.** One point. Packaging two services in one
  container is a smell for NERI and TI20, and "Multiple service instances
  per host" is a documented pattern on microservices.io (§4.8). The admitted
  `consolidate-deployment-keep-the-logical-boundary` merges deployables on
  purpose, so a detector for this smell will flag its result.
- **Evidence.** M for T19 and TI20; A for NERI.

#### CS-U2 Resilience, capacity and performance

- **Sources.** RI: the anti-patterns Chain Reactions, Users, Blocked Threads,
  Self-Denial Attacks, Scaling Effects, Unbalanced Capacities, Dogpile, Force
  Multiplier, Slow Responses and the stability patterns (slides and
  extracts). TAX: 14 performance smells and 8 energy smells. ZIM: 17
  of ART's 34 smells. IRC: latency, scalability and security-isolation
  smells.
- **Why unmapped.** *Inference.* The driver is availability, capacity or
  speed. `catalogue-forces` recorded the matching criteria as CF-U1.
- **What bears on the catalogue.** Nygard's general cause is a structural
  one: "In your systems, tight coupling can appear within application code,
  in calls between systems, or any place a resource has multiple consumers."
  And his near miss for a hub-shaped system applies to CS-04 and CS-55: "Some
  people would call this a monolith, but that has negative connotations. It
  might be a nicely factored system that just has a lot of responsibility."
  CS-81 holds the part the `missing-decision` key may cover.
- **Evidence.** R for RI; A for the rest.

#### CS-U3 Organisation, process and adoption

- **Sources.** RMIO: Magic pixie dust, Microservices as the goal,
  Scattershot adoption, Trying to fly before you can walk, Focussing on
  technology, Red flag law, and teams that lack autonomy. T19: six of
  its eight organisational entries, and four of the proposals no interviewee
  had experienced. NERI: Single-layer teams. MF: three team rules. AP:
  the twelve management entries, and eight that the authors' tables file
  under development or architecture and that concern staffing, process or
  procurement (Mushroom Management, Fire Drill, Boat Anchor, Walking through
  a Mine Field, Wolf Ticket, Warm Bodies, The Grand Old Duke of York,
  Intellectual Violence). SS18: ten causes of smells,
  all human or process.
- **Why unmapped.** *Inference.* Team structure and process have no key;
  `catalogue-moves` CM-U4 and `catalogue-forces` CF-U2 and CF-U4 set the
  disposition.
- **What bears on the catalogue.** Three contraindications on splitting at
  all, each a source's own words:
  - RMIO: "making the adoption of microservices the goal and measuring
    success in terms of the number of services written".
  - RMIO: "A badly designed microservice architecture that lacks automated
    tests is likely to be worse than a monolith."
  - SAHP's authors: "One common mistake many development teams make is
    focusing too much on granularity disintegrators while ignoring
    granularity integrators."
  The first is the root brief's own warning about module counts, from a
  practitioner source. And T19's discount of one entry is a finding about
  ownership as a criterion: "the shared ownership of several microservices
  from one time is not considered as very important."
- **Evidence.** A; M for T19.

#### CS-U4 Security

- **Sources.** PONCE: ten security smells and ten refactorings from 58
  studies (compact). IRC: two security smells.
- **Why unmapped.** *Inference.* Out of the cluster's scope; `catalogue-forces`
  CF-65 already records a required separation as a boundary the design may
  not merge. The one structural point is in CS-45 (authorisation only at the
  gateway).
- **Evidence.** A.

## 4. What a signal's evidence can bear, and where the catalogues disagree

The candidates above carry their own false-positive evidence. This section
collects it, because the same studies bear on several candidates and because
their figures are easy to misread side by side. Study keys are in §9. §4.1
to §4.7 hold the evidence. §4.8 to §4.12 record where the catalogues
disagree: each row there is a disagreement the sources state or show, and
*Inference* marks this register's reading of what it means for an entry.

### 4.1 The catalogues' own stance: a smell indicates, it does not decide

Almost every catalogue says this of itself, in its own words.

- FOW: "smells don't always indicate a problem. Some long methods are just
  fine." and "One thing we won’t try to give you is precise criteria for when
  a refactoring is overdue. In our experience, no set of metrics rivals
  informed human intuition."
- GAR: "Architectural smells always involve a trade-off between different
  properties, and the system architects must determine whether action to
  correct the smell will result in a net benefit."
- OORP: "Measurements alone cannot determine whether a entity is truly
  problematic: some human assessment is always necessary." and "Identifying a
  potential problem is easy, the real difficult part is assessing the
  severity of the problem."
- SS18: "We suggest that the identified smells using tools must go through an
  expert-based scrutiny to finally tag them as quality problems."
- Walker et al.: "Code smells are not necessarily a problem but rather an
  indicator of a problem."
- SAS21: "the presence of AS does not always inevitably indicate that there is
  a problem, but it points to places in the system’s architecture that should
  be further analysed".
- IRC, of its smell-to-refactoring sheet: "Warning: The cheat sheet is a
  gross simplification of a set of complex design considerations; API redesign
  is a wicked problem."

**What "false positive" means differs by study.** Three definitions are in
use, and a figure is only comparable with another under the same one.

- *Harm-based.* AF16: "a false positive for an antipattern AP or a code smell
  CS is a code structure that satisfies the conditions that define AP/CS, but
  it is not clear that they have a net detrimental effect on the quality of
  the software system under analysis, or considered in the case study."
- *Owner-judged.* AFLPM20: "false positives, i.e., real smells present in the
  code which do not represent a problem, in their opinion."
- *Act-worthy.* SPEICHER20: "Such a match is called a true positive, if we
  would expect an experienced developer to change the program to remove the
  smell."

SS18 rejects the term for a smell that is present and harmless: "smells are
indicative by definition and thus it is unfair to tag smells as false-positive
based on the context". It keeps three outcomes apart instead: "A recorded
smell could be a false-positive instance, a smell that is not a quality
problem, or a definite quality problem." *Inference:* this register's three
kinds of evidence follow that separation, and the catalogue's rule that a
signal only opens an inquiry is the same position.

### 4.2 Agreement: do detectors, or people, flag the same things?

| Study | What was compared | Result | Limits |
|---|---|---|---|
| AFBZ12 | four Java detectors on six versions of one project, for six smells | "Overall, the general accordance among the tools is very low, with six cases where kappa is 0 and four cases where kappa cannot be calculated"; the high raw agreement is on absence: "The large majority of the agreement among the tools is on false values" | no human oracle |
| PAIVA17 | four detectors against an expert reference list, two systems | "The reference list has only 12 God Classes"; one tool reported 98, the others 33 and 20; God Class precision ran from 8% to 78% by tool and system; for Feature Envy in one system the reference list had none and the tools reported 111, 90 and 48 methods | two small systems |
| HALL14 | three detectors and people, for message chains | "generally agreement levels between tools, between tools and humans, and even between humans were poor." | three systems |
| HIST13 | a co-change detector against structural detectors, eight projects | no overlap between the two for Divergent Change or Shotgun Surgery; the structural detector reached 7% recall and 20% precision on Divergent Change | oracle built by master's students |
| BAKHTIN25 | several network methods for hub services, 25 systems | "most considered hub detection approaches do not agree on the detected hubs" | two authors judged |
| AZ | nine architecture-smell tools, by their documentation | "the application of different detection mechanisms for the same AS could lead to different results"; cycles are the exception: "all the tools detect this smell and the detection strategies are quite consistent with each others." | the authors' knowledge of the tools, no run |
| MANTYLA06 | human evaluators | "We found that the use of smells for code evaluation purposes can be difficult due to conflicting perceptions of different evaluators." | abstract only |

*Inference.* Two detectors that both claim a smell are not two observations
of one thing. A catalogue signal worded as a smell name ("a god class", "a
hub") inherits that ambiguity. A signal worded as an observation, such as a
count of files that changed together with this one in the history, does not,
and it brings its threshold into view. Cycles are the one family where tools agree
on what is present, and CS-50 shows that agreement on presence says nothing
about harm.

### 4.3 Judged intended or harmless: what share would an informed person leave alone?

| Study | What was flagged | Judge | Result | Limits the study states |
|---|---|---|---|---|
| DINU26 | 65 architectural smells from one detector on one Python library, its hardest tier | one author, then two more annotators | "False Positive (41 smells, 63.1%): the detected pattern is an intentional or acceptable design choice."; "True Positive (11 smells, 16.9%)"; by type, "Potential Redundant Abstractions are entirely false positives (25/25), while Unstable Dependencies are predominantly genuine issues (6/14 True Positive, 6/14 Partially Valid)." | "the hard-tier selection may amplify this rate"; "Our evaluation targets a single Python project (scikit-learn) and one detection tool (PyExamine)"; hubs and cycles excluded for too few instances |
| SPEICHER20 | 1215 violations of a strict Law of Demeter in one small framework | the author | "The original rule had a precision of 42/1215 = 3.5 %. Even without taking JHotDraw 5.1 specific ideas into account a precision of 42/(1215 − 472 − 149 − 499) = 42/95 = 44.2 % is reachable." | chosen to over-report: "we choose a rather rigid bad smell definition, so that we can expect a high number of potential smells in the code. Second, we choose a thoughtfully designed piece of software" |
| KAPSER08 | code clones in two systems | one author | "as many as 71% of the clones could be considered to have a positive impact on the maintainability of the software system."; one class was mostly harmful: "Parameterized code clones were considered harmful 76% of the time in the sample of small clones" | a single judge |
| BAKHTIN25 | 209 services detected as hubs by one or more methods, of 251 | two authors | "we concluded that 44 services are hubs, 51 services are infrastructural hubs, and the remaining 114 services are not hubs and thus represent False Positives." | "the Hub-like anti-pattern lacks an unambiguous definition and detection method." |
| AFLPM20 | 19 of 367 architectural smells in one industrial system, chosen by the authors as "the most interesting" | three of its developers | "only 6 were classified as false positives, for an overall precision equals to 70%. The AS with the higher rate of false positives are the HL on Package with 1/1 and SF with 2/3, while only 2/4 of GC and 1/4 of IPC are false positives." | a hand-picked sample; no refactoring was wanted for the true positives either |
| MO | six groups of files, from 138 instances detected in one commercial system | its architect | five confirmed as real maintenance problems; of the inheritance instances, "only UIH3 with 7 files has low maintenance costs." | one judge, six groups; neither paper reports precision or recall |
| VAUCHER09 | god classes in two systems, followed over releases | the authors; one primary developer asked | "in some cases, a GC is created by design as the best solution to a particular problem because, for example, the problem is not easily decomposable or strong requirements on efficiency exist."; in one system "91 (66%) showed no significant variations and followed the constant stereotype. 16 GCs (12% corresponding to improvement trends) were corrected by developers." | two systems |
| Walker et al. | wrong cuts on a benchmark system | the detector's authors | the detector reported two; the manual count was none | two benchmarks; the manual count is not independent |
| MGCM13 | scattered functionality in one system | the authors | "an example where the decay instance is not necessarily a problem with the system’s design." | one instance |

**What owners say, without a detector.**

- PALOMBA14, 34 subjects of whom 10 were original developers: "apparent
  violations of OO design principles, such as high levels of coupling or the
  absence of information hiding, do not necessarily reflect problematic
  situations. Sometimes they are simply the result of conscious choices made by
  developers." and, against that, "Smells related to complex/long source code
  are generally perceived as an important threat by developers."
- SAS21, 21 practitioners in three companies: "GC and CD are perceived as the
  most important ones, HL is considered “manageable”, and UD is considered
  detrimental but not critical." Of size: "it often happens by design; for
  instance, concerning GC, the component or the file is intended to be large."
- SAS22: "cycles between fewer elements are less likely to be perceived as
  problematic - in fact, they could be intentional."
- HAN22, from code review: "the main reason why developers chose to ignore
  the identified smells is that it is not worth fixing the smell".
- TUFANO17, 200 projects: "80% of smells survive in the system. Also, among
  the 20% of removed instances, only 9% are removed as a direct consequence of
  refactoring operations."

**The named classes of intended instance.** AF16 sorts the cases by cause,
without rates: "We stress that we performed a meta-synthesis, not a systematic
review."

| Class (AF16) | Its definition or example |
|---|---|
| Imposed, by a design pattern | "Imposed anti-patterns are side effects of conscious design decisions."; a visitor's cycle with what it visits; a fluent builder read as a message chain |
| Imposed, by the language | compiler-generated references between a nested class and its enclosing class |
| Imposed, by a framework | "Frameworks like J2EE sometimes recommend using certain antipatterns, trading them off with other qualitative attributes that are more valued in a given context." |
| Imposed, by an optimisation | "An example is the use of integer bit flags to encode state." |
| Imposed, by porting from non-object code | "It is a safer strategy to faithfully port this code, often using a single static method. While this leads to various smells including Primitive Obsession, Large Classes and Large Methods, it is a reasonable decision that minimises project risks." |
| Imposed, by legacy constraints | named, with no example in the paper |
| Inadvertent, from generated code | "Inadvertent antipatterns are created by tools that create (generate) or consume (analyze) code."; the filter is to "exclude folders containing only generated code from the analysis." |
| Inadvertent, from the program representation analysed | named |
| Inadvertent, from the analysis scope | "test code usually follows its own design rules imposed by respective frameworks, quite different from project ones." |

AF16 proposes them as detector filters: "The detection of the proposed false
positive categories could be implemented as a set of filters." Its own
conjecture is not tested: "We conjecture that state-of-the-art anti-pattern and
smell detection suffers from low precision due to the lack of attention on
these false positives". *Inference:* for the catalogue these are not filters
but near misses. Each names a reason a structure is as it is, and the reason
decides whether an entry's precondition holds. The candidates cite the class
that applies (CS-04, CS-05, CS-09, CS-36, CS-50, CS-51).

### 4.4 Measured effect: does flagged code change more, fail more or cost more?

| Study | Measured | Result | Control for size | Limits |
|---|---|---|---|---|
| SJOBERG13 | effort of six hired developers on 298 files in four systems, twelve smells | "None of the 12 investigated smells was significantly associated with increased effort after we adjusted for file size and the number of changes; Refused Bequest was significantly associated with decreased effort." | yes: "the significant effect for God Classes and the small effect for Shotgun Surgery disappeared when we adjusted for file size." | per-file effort: "other types of smells may hinder maintenance outside of a particular file’s scope." |
| KHOMH12 | change- and fault-proneness of classes in 13 anti-patterns, 54 releases of four systems | "in almost all releases of the four systems, classes participating in antipatterns are more change- and fault-prone than others." | "size alone cannot explain the higher odds" | "there is a relation between kinds of antipatterns and changeproneness but not for all antipatterns and not consistently across systems and releases." |
| PALOMBA18 | the same, 395 releases of 30 projects, 17,350 hand-validated instances | "smelly classes have a higher change- and fault-proneness than smell-free classes."; no change-proneness effect within a class for Middle Man, Lazy Class, Feature Envy and Class Data Should Be Private | size has an effect "at a lower extent" | "the smell is not the direct cause of fault-proneness but rather a co-occurring phenomenon in some parts of the system that are intrinsically fault-prone for various reasons." |
| HALL14 | faults against five smells in three systems | "Where smells did significantly affect faults, the size of that effect was small (always under 10 per cent)."; the direction varied by system | size enters as an interaction for one smell | "We conclude that arbitrary refactoring is unlikely to significantly reduce fault-proneness and in some cases may increase fault-proneness." |
| OYETOYAN15 | change-proneness of classes in and beside dependency cycles | "We found no evidence that classes in cycles are more change prone. However, classes in and near cycles have an increased change probability." | no: "We have not controlled for the size of classes and the size of their dependencies within each group." | the harm falls on "the classes that reference the cycles" |
| RAHMAN12 | defects against clones | "the great majority of bugs are not significantly associated with clones. Second, we find that clones may be less defect prone than non-cloned code." | not stated in the part read | four open-source projects; abstract and conclusion read |
| WAGNER16 | faults in inconsistent clones | "Of the type-3 clones, 17 % contain faults." | no | clones already changed inconsistently |
| ABBES11 | comprehension, with one or two anti-patterns | "the occurrence of one antipattern does not significantly decrease developers’ performance while the combination of two antipatterns impedes significantly developers." | an experiment, not a history study | Blob and Spaghetti Code only; POLITOWSKI20 reports the same for two occurrences of either |
| YAMASHITA13 | maintenance problems recorded as developers worked | "the odds ratio for the code smell ISP Violation was the largest"; and "interaction effects can occur between code smells that are distributed across coupled artifacts" | the same project as SJOBERG13; the outcome here is problems the developers reported, not effort | a summary paper; one project, six developers |
| MO | bug and change frequency of files in each pattern, 10 and then 19 projects | "the more hotspot patterns a file is involved in, the more error- and change-prone it is"; "Unstable Interface and Crossing have the largest impact, and Package Cycle has the smallest impact." | partly: of Unstable Interface files, "only 24% of them are in the top 10% largest files" | "our architecture anti-pattern detection is a retrospective analysis"; "we did not explore the predictive power of these anti-patterns." |
| SAS22 | change propagation and smell overlap, nine industrial systems | "a significant number of cycles (86% of 12135) overlap with a GC" | no | "We cannot claim of course, that the presence of the two smells are directly the cause of the ripple effects of these changes in other components." |
| LENARDUZZI19 | pull-request acceptance | "Unexpectedly, code quality turned out not to affect the acceptance of a pull request at all." | not relevant | rule violations from one static analyser, which include some smells; abstract only |

**The size confound is open, not settled.** SJOBERG13 finds that size and
change count explain the effort; KHOMH12 and PALOMBA18 find an association
that size does not remove. Their outcomes differ (effort of hired developers
against change and fault counts in history), and so do their smells.
YAMASHITA13 states the warning both sides accept: "Given that many code smells
definitions are based on size-related parameters, aggregating them at system
level would not provide more information than the more traditional system size
measured in LOC."

**One study measures a refactoring's side effect.** SJOBERG13: "reducing the
amount of functionality in one file (for example, refactoring a God Class) will
also lead to a higher number of total files or larger other files." DINU26
measures the same for agents (§8.3). No study measures a decomposition before
and after a move named in this register.

### 4.5 Precision figures that measure different things

Detector papers report precision, and the numbers look comparable. They are
not, because the oracle differs.

| Figure | Source | What the oracle was |
|---|---|---|
| 41.1% to 88.6% | a rule-based detector, as HALL14 cites it | hand-validated presence of the structure |
| mean 73%; 79% for Blob | TUFANO17's own detector | hand-validated presence, on a sample |
| 61% to 80% | HIST13's co-change detector | an oracle built by students |
| 100% precision, 66% recall | the Arcan tool, as AFLRT19 reports its earlier validation | developers' feedback on twelve projects |
| 70% to 100% | the same tool, as SAS22 summarises later studies | mixed |
| 100% | PIGAZZINI20, three microservice smells | eight instances; recall not computed |
| 96.6% precision, 99.1% recall | the design-smell detector of Sharma et al. 2020 | volunteers' manual findings on one project |
| 70% | AFLPM20 | owners judging 19 hand-picked instances as a problem or not |
| 24 of 65 not false | DINU26 | an author judging whether the design choice was intended |
| 3.5%, or 44.2% after general filters | SPEICHER20 | whether an experienced developer would change the code |
| 0% for cycles | DELUCA26, three language models on labelled microservice systems | benchmark labels |

*Inference.* The first seven rows ask whether the structure is there. The
next three ask whether it is a problem or worth changing, and those are the
low ones. A detector's precision should not be cited in an entry as evidence
that its signal is reliable unless the oracle was a judgement of harm.

### 4.6 The evidence by smell family

A reading aid. Each row points to the candidates that carry the detail.

| Family | Candidates | Agreement | Judged intended | Measured effect |
|---|---|---|---|---|
| Large or god class and component | CS-04, CS-03 | poor (AFBZ12, PAIVA17; three definitions in use, SS18) | often by design (VAUCHER09, SAS21, AFLPM20 2 of 4) | present in history studies; gone under size control for effort (SJOBERG13) |
| Misplaced responsibility, data class | CS-05 | near zero for Feature Envy (AFBZ12) | visitors, strategies, transfer objects, result records (AF16, FOW, OORP) | Feature Envy shows no within-class effect (PALOMBA18) |
| Change scattered or co-changing | CS-01, CS-02 | history and structure find different instances (HIST13) | not studied by owners | in MO the implicit-dependency pattern is negative in 4 of 10 projects, and its group form flags about half of all files in several |
| Dependency cycles | CS-50 | good on presence (AZ) | small cycles intended (SAS22); patterns impose them (AF16) | no more change-prone inside; neighbours are (OYETOYAN15); near-universal (AFLRT19) |
| Hubs and unstable dependencies | CS-54, CS-55 | poor for hubs (BAKHTIN25, AZ) | utilities and infrastructure (BAKHTIN25, AFLPM20); unstable dependencies mostly genuine (DINU26, 14 instances) | Unstable Interface among the strongest in MO |
| Primitive data, clumps | CS-36 | poor | bit flags, ported code (AF16) | direction varies by system (HALL14) |
| Duplication | CS-07, CS-08 | not compared here | most clones judged beneficial (KAPSER08); ignored in review (HAN22) | not defect-prone (RAHMAN12); inconsistent clones are (WAGNER16) |
| Chains, forwarders, lazy and speculative units | CS-09, CS-41, CS-40, CS-42 | poor for chains (HALL14) | very high for strict chains (SPEICHER20); all of one detector's redundant abstractions (DINU26) | chains raise change-proneness (KHOMH12); the other three show none (PALOMBA18) |
| Architectural smells in general | CS-50 to CS-55 | varies by tool (AZ) | 6 of 19 (AFLPM20); 41 of 65 (DINU26) | not derivable from code smells (AFLRT19) |
| Microservice smells | CS-13, CS-20, CS-40, CS-43, CS-45, CS-80, CS-81 | one detector validated by its authors (Walker et al.) | none studied | none studied |

### 4.7 What follows for the catalogue

All *Inference*, for the admission step to accept or reject.

1. **Keep signals as observations, not smell names.** The entries already do
   this. Where an entry's alias or signal is a smell name, the evidence above
   is a reason to say what is observed.
2. **Prefer signals about change to signals about shape.** The families with
   the best effect evidence are those defined by co-change and propagation
   (CS-02, CS-55). They need history, and they report the past. MO says so of
   its own patterns.
3. **Do not add size as a signal** (CS-04).
4. **Write the named classes of intended instance as near misses**, each with
   the observation that tells it from the real case: a pattern's imposed
   structure, generated code, a framework's required shape, a transfer or
   result record, a utility or infrastructure unit, a stable unit nobody
   plans to change.
5. **Do not cite detector precision as support for a signal** unless the
   oracle judged harm (§4.5).
6. **Treat co-occurrence as stronger than a single signal.** ABBES11,
   POLITOWSKI20, YAMASHITA13 and MO's dose finding agree on that, and
   PALOMBA14's second lesson says the same of intensity: "Instances of a bad
   smell may or may not represent a problem based on the “intensity” of the
   problem."

### 4.8 One structure, a smell in one catalogue and a pattern in another

- **A database shared by services.** T19, NERI and TI20 list it as an
  anti-pattern. microservices.io documents it as a pattern with stated
  benefits: "Use a (single) database that is shared by multiple services. Each
  service freely accesses data owned by other services using local ACID
  transactions." and "A developer uses familiar and straightforward ACID
  transactions to enforce data consistency". Its stated drawback is the
  smell: "Development time coupling - a developer working on, for example, the
  OrderService will need to coordinate schema changes with the developers of
  other services that access the same tables." TI20 gives the same benefit as
  a trade-off of removing the smell (CS-20).
- **Private tables or schemas in one database.** T19 lists them as two of
  three solutions. TI20 lists prefixed tables and many schemas as symptoms of
  the smell. Richardson accepts them: "You do not need to provision a database
  server for each service.", with the caution "Without some kind of barrier to
  enforce encapsulation, developers will always be tempted to bypass a
  service’s API and access it’s data directly." *Inference:* the three agree
  that the store is not the unit of ownership; they differ on whether a
  convention is enough (CS-20).
- **Several services on one host.** NERI and TI20 list it as a smell.
  microservices.io lists "Run multiple instances of different services on a
  host (Physical or Virtual machine)." as a deployment pattern (CS-U1).
- **Shared code.** T19 and TI20 say remove shared libraries; T19 also lists
  the lack of a common skeleton as an anti-pattern, and SBA's Stovepipe
  Service prescribes shared utility code. SAHP separates the two by what is
  shared: "Not all uses of shared code drive granularity integration." (CS-08).
- **A hidden unstable component.** SAS21 records practitioners describing an
  interface placed in front of unstable components as their practice, and the
  authors reading the result as the Unstable Dependency smell: "this is
  precisely the description of a UD smell, being misinterpreted as a good
  practice." *Inference:* the practice reads as the catalogue's own
  `invert-a-dependency`, an interface in front of what is unstable; the
  detector's rule and the move's result coincide (CS-54).
- **A design pattern's own structure.** AF16 lists the patterns whose correct
  use a detector flags (§4.3). The spoiled-pattern authors take the opposite
  axiom, that the pattern is the best structure and each alternative a smell:
  "“A design pattern” is the optimal reusable micro-architecture for a type of
  problem." Fowler's Speculative Generality is the standing objection to that
  axiom (CS-12, CS-42).

### 4.9 One smell, opposite remedies

- **A cycle between services.** TI20 merges: "grouping strongly dependent
  microservices into a single microservice". T19 refines the cycle and adds a
  gateway. SBA offers both (CS-50).
- **Services that keep reaching into each other.** T19: "Consider merging the
  microservices." RMIO gives the merge and its alternative, to "reassign
  responsibilities and redefine APIs to reduce the degree of coupling." The
  merged result is the Megaservice of the same catalogues (CS-20, CS-43).
- **A unit that is too large, and units that are too small.** AP holds both
  The Blob and Poltergeists; TI20 warns that fixing the nano service produces
  the mega one; AZ warns that splitting a god component badly produces a hub:
  "the problematic class is no longer a God Component (because the concern has
  been spit), but it will become a Hub-Like class, for all the dependencies
  that are generated during the refactoring process." (CS-04, CS-40, CS-55).
- **A chain and a forwarder.** MANT: "The smells in this category are
  somewhat opposite, meaning that decreasing one smell will cause the other to
  increase.", qualified at once: "Removing the Message Chains smell does not
  always cause the Middle Man smell and vice versa, since the best solution is
  often to restructure the class hierarchy by moving methods or adding
  subclasses." (CS-09, CS-41).
- **Global data and passed data.** JM marks Global Data antagonistic to Tramp
  Data and to Long Parameter List (CS-21, CS-52).
- **The API gateway.** NERI commends centralising cross-cutting work in it;
  PONCE makes authorisation only at the gateway a smell; TI20 states its
  latency cost (CS-45).
- **The service bus.** T19 replaces it with "a lightweight message bus";
  NERI keeps it and moves the logic out: "The “smart” part should be left to
  the microservices" (CS-60).

### 4.10 One name, two structures

- **Ambiguous Interface.** GAR: one general entry point that dispatches
  inside. AZ: an abstraction over-built for future needs (CS-14, CS-42).
- **Wrong cuts.** T19: services split by technical layer. IRC: an endpoint
  serving several purposes (CS-13, CS-03).
- **Scattered Functionality.** GAR requires both a scattered concern and a
  component with a second, orthogonal concern. AZ and the tools drop the
  second condition (CS-01).
- **Unstable Interface and Unstable Dependency.** MO's is a much-used file
  that changes often with its users; AZ's is a dependency on a less stable
  package, by a metric. Tools that implement one do not find the other: "the
  detection results obtained through Hotspot Detector and the ones obtained
  using Arcan or Designite are likely to be different from each other."
  (CS-54, CS-55).
- **Module.** MO's modules are file groups derived from a design-rule
  hierarchy; AZ's and the tools' are packages. A cross-module finding in one
  is not one in the other (CS-02, CS-50).
- **The principle a smell violates.** The design-smell authors moved feature
  envy and data class from abstraction to modularization, and type checks from
  hierarchy to encapsulation, between their article and their book.
  *Inference:* a classification by violated principle is not stable even for
  its authors, which is a caution for this register's own kind assignments.

### 4.11 How harmful, and how common

- **Cycles.** AZ: the cyclic dependency "is considered the most relevant and
  common AS". MO: "Package Cycle has the smallest impact." AFLRT19 finds
  cycles in 101 of 103 systems (CS-50).
- **The distributed monolith.** Central for RMIO; reported by none of T19's
  27 interviewees under its nearest name (CS-43).
- **Over-fine division.** High for RMIO and SAHP; median harm 3 of 10 in T19;
  low in TI20 (CS-40).
- **Duplication.** KER: "Duplicated code is the most pervasive and pungent
  smell in software." RAHMAN12: "Our findings do not support the claim that
  clones are really a “bad smell”" (CS-07).
- **Shared ownership.** An anti-pattern in the practitioner literature T19
  started from; among its interviewees, "the shared ownership of several
  microservices from one time is not considered as very important." (CS-U3).

### 4.12 What a smell is, and whether history is needed

- **Drift from the intended architecture.** GAR: "we do not consider the
  non-conformance of an implemented architecture to an intended architecture,
  by itself, to be an architectural smell." AZ lists Architecture Violation as
  one, and assumes "the intended architecture was “healthy”" (CS-54).
- **History.** GAR's smells are read from structure. MO's need the revision
  history: "for projects where this information is not available, it is
  impossible to detect these architecture issues." SS18 limits the method:
  "History-based methods have a limited applicability because only a few
  smells are associated with evolutionary changes." *Inference:* for initial
  design there is no history, so the co-change signals (CS-02, CS-55) are
  available only on an existing system. For a new design the nearest
  observation is the predicted change set, which is what the entries'
  preconditions already ask for.
- **Smell or anti-pattern.** SS18: "antipatterns get chosen but smells occur,
  mostly inadvertently". GAR sets its smells apart from anti-patterns, which
  "generally indicate organizational and process difficulties (e.g.,
  design-by-committee) rather than design problems". ZIM defines a smell
  against the requirements, not the structure: "An architectural smell is a
  suspicion (or indicator) that something in the architecture is no longer
  adequate under the current requirements and constraints, which may differ
  from the originally specified ones." *Inference:* ZIM's definition is the
  one that matches `requirement-coupling` and `transition-obstacle`, and no
  other catalogue here uses it (§6).
- **Thresholds.** FOW and OORP refuse them. The detectors need them, and say
  they are arbitrary: MO, "Changing the value of the thresholds will change
  the result sets. Determining the best thresholds and sensitivity of the
  results to threshold values is ongoing work."; SS18, "the proneness to
  false-positives cannot be eliminated in metrics and rule-based methods since
  one set of thresholds (or a method to derive thresholds) do not hold good in
  another context".

## 5. Source rows not carried as candidates

### 5.1 Instruments and selection devices: dispositions with owners

These rows detect, measure, rank or look up. Each is proposed as an instrument
or loop disposition with the owner named, following the inherited test
("Design move, instrument or loop step, decided first", catalogue-breadth
brief). None is proposed for the catalogue.

| Row | Source | What it does | Proposed owner | Stated limits |
|---|---|---|---|---|
| Hotspot and anti-pattern predicates | MO | Finds six patterns from a design-rule hierarchy and the revision history, with adjustable thresholds | Evaluation design, as a candidate observation on an existing system | "Changing the value of the thresholds will change the result sets."; "our architecture anti-pattern detection is a retrospective analysis"; no precision or recall reported |
| Dependency-graph smell detection (the Arcan tool) | AZ; AFLRT19; AFLPM20; SAS22 | Finds cycles, hubs and unstable dependencies | Evaluation design | Tool papers not read; flags almost every system (101, 100 and 95 of 103) |
| Design-smell detection by metric thresholds (the Designite tool) | Sharma et al. 2020 | Detects 19 of the 25 design smells | Evaluation design | "We detect 19 smells, all that is feasible to implement without detecting too many false-positives, out of 25 smells proposed in the catalog."; validated on one project |
| Rules over a typed architecture model (μFreshener) | MF | Eight rules, each paired with the refactorings it offers | Evaluation design | No validation found; the group's paper on its model miner (Soldani, Khalili & Brogi 2022) reports mistyped stores: "mongodb and mysql are not recognised to be Databases, but rather typed as Services" |
| Static detection of eleven microservice smells (MSANose) | Walker et al. | Pattern rules over service code | Evaluation design | Two benchmarks, counted by hand by the tool's group: "Not having an API gateway is something that is not always possible to determine from code analysis alone." |
| Co-change mining (HIST) | HIST13 | Finds change smells from association rules in the history | Evaluation design; the redesign process, for an existing system | Oracle built by students; four and fourteen instances of the two change smells |
| Smell detection with an agent repair benchmark | DINU26 | Detects architectural smells in Python and scores agents' repairs | Evaluation design; §8.3 | One project, one detector, a preprint |
| Concerns by topic model | MGCM13; AZ | Assigns concerns to components to find overload and scattering | Evaluation design | "The detection of this smell depends on the definition of concern on which the tool relies." |
| Conformance check against a declared architecture | AZ (Architecture Violation) | Compares actual dependencies with a stated intent | The check of `restrict-dependencies-to-declared-paths` | "the user has to manually specify the intended architecture." |
| A cycle check as a fitness function | SAHP (preview) | Fails a build on a component cycle | The checks of the cycle entries; evaluation design | "However powerful fitness functions are, architects should avoid overusing them." |
| Filters for intended instances | AF16 | Nine classes of imposed or inadvertent instance | The catalogue, as near misses (§4.3); not as filters | No rates; companion catalogue unread |
| Adaptation points in a smell definition | SPEICHER20 | Lets a project state its own design ideas so a rule stops flagging them | The skill's project-specific observations (Hypothesis) | "Our case study seems to indicate that precision in smell detection is only available at the cost of generality, and generality only at the cost of precision." |
| Facets and typed relations between smells | JM; MANT | Classifies smells and records causes, co-existence and antagonism | The catalogue guide, as a source of opposed pairs; not an entry | 195 relations with no stated method, 29 of them unreciprocated |
| Classification by violated principle | JOT13; RFDS | Names a smell after the principle it violates most, to point at a refactoring | The catalogue guide (routing), as a comparison | The authors moved smells between principles from article to book (§4.10) |
| Smell-to-refactoring lookup sheets | KER; IRC | Lists refactorings per smell | The catalogue guide: its routing tables do this job with conditions | KER carries no conditions; IRC: "Warning: The cheat sheet is a gross simplification of a set of complex design considerations; API redesign is a wicked problem." |
| Harm ranking by interviewees | T19 | Orders twenty anti-patterns by perceived harm | Evaluation design; the maintainer, for priority | "the rating of the harmfulness of the reported anti-patterns is only based on the perception of the practitioners and needs to be empirically validated." |
| Literature weight of a refactoring | NERI | Share of mentions among the studies that discuss a smell | None: evidence of attention, not of use | "a first measurement of how much a refactoring is used to resolve it" |
| Technical-debt codes and yes/no questions | ZIM (ART) | Scores each smell by probability and impact; recognises it by a question | The redesign process (priority) | The codes are the author's judgement |
| Metric outliers as a first look | OORP (Study the Exceptional Entities) | Lists entities with exceptional measurements for inspection | The redesign process, at first contact with an existing system | "Some of the entities having exceptional measurements will turn out not to be problematic. Metrics are only a heuristic and false positives are likely to occur."; "formulas that combine different measurements in a single number should be avoided as you loose the sense for the constituting elements." |
| Design-review checklist | RFDS (41 indicators) | Prompts a reviewer per smell | The redesign process (review) | "these are merely indicators of potential problems - you need to dig deeper and analyze further to confirm if they are actual problems or not." |
| Design-time coupling metrics | RMIO | Counts lockstep changes and breaking interface changes per service | Evaluation design | Stated only |
| After-check of a refactoring | IRC | Re-reads the smells after the change | The redesign process (the check after a move) | "Evaluate whether the smells are removed (or that at least some desired qualities have improved somewhat); record any remaining or new technical debt and identify additional follow-on refactorings." |

**Walk-away check.** With the tool uninstalled, what is still legible?

- **The catalogues need no tool.** TAX and JM are plain data and Markdown
  files in their repositories, and their sites are generated from those. SBA
  is a set of JSON files; its site is a script application that shows nothing
  without running, so the repository is the legible form.
- **MO's patterns survive as predicates** printed in the two papers, with the
  thresholds stated. Applying them needs a design-rule hierarchy and a
  revision history, which the authors' tool derives.
- **MF's rules survive as code:** eight short rules over a model format that
  is the group's own.
- **The design-smell detector's rules survive as thresholds** printed in the
  co-author's paper and in the open source of the Java version.
- **The Arcan rules do not survive here.** They were seen only as other
  papers describe them (§7).
- **The rankings and weights survive as tables:** T19's harm ranking in the
  paper, NERI's weights in the paper and in spreadsheets in a public
  repository.

*Inference:* what the catalogue could borrow from any of these is a predicate
or a threshold stated in prose, which passes the check. None of the tools is
needed to read a signal, and §4 gives the reasons not to depend on one to
judge it.

### 5.2 Screened rows, by reason

**Local code, naming, comments and formatting.** FOW: Mysterious Name, Long
Function, Loops, Temporary Field, Comments. JM: the nineteen compact entries
(names, comments, boolean and regular expressions, loops, callbacks, dead
code, long method, style) and Long Parameter List, Status Variable and
Temporary Field. KER: the counterparts of these. TAX: the 29 implementation
smells. IRC: the five naming smells. SBA: Ambiguous Service. AP: Input
Kludge, Spaghetti Code. Proposed reason: a local code matter that moves no
party, state, interface or promise.

**Shape of an inheritance tree.** JOT13: Folded, Complex and Polygonal
Hierarchy. RFDS: Wide, Deep and Multipath
Hierarchy. TAX: the same, with List-like Inheritance Hierarchy, Too Deep
Inheritance Hierarchy, Subclasses Do Not Redefine Methods and Inheritance
Hierarchies Without Polymorphic Assignments. RIEL #6.1. Proposed reason: a
count on one hierarchy, with a threshold and no change consequence stated.
The contract side of inheritance is CS-11 and CS-51; the unused side is CS-42.

**Package and subsystem hygiene, seen only as restatements.** TAX, restating
Lippert & Roock: Unused Packages, Package Hierarchies Unbalanced, Packages Not
Clearly Named, No Subsystems, Too Many Subsystems, No Layers, Visibility of
Dependency Graphs, Obsolete Classes, Inheritance between Protocol-Oriented
Layers, References between Vertically Separated Layers. Proposed reason: the
primary was not read (§7), and the restatements give a name and one line. One
of them carries a threshold worth checking against the primary: "If a system
consists of many more than 30 subsystems without further grouping, the
understandability of the system will be seriously impaired." *Inference:* that
is a signal for `give-peers-a-higher-level-owner` or `slice-into-levels`, if
the primary supports it.

**Other artefact kinds.** TAX: 15 test smells, 13 configuration
implementation smells, 13 database smells, 9 spreadsheet smells, 12
presentation smells, 8 energy smells, and 53 of the 56 grammar smells. The
eleven configuration design smells restate the design smells for
configuration code; one is cited (CS-21). The four database smells about
tables and constraints belong with the store moves that `catalogue-moves`
mined from the database refactoring catalogue. Proposed reason: outside the
cluster's subject.

**Restatements that add nothing.** SBA: Low Cohesive Operations and Scattered
Parasitic Functionality (CS-03 and CS-01 from their primaries). TAX: every
architecture and design entry whose primary another row cites. KER: the 22
smells that are Fowler's. RMIO: the two "architecture smells" of a 2023 post.
T18: its eleven names, which all survive into the 2019 taxonomy.

**Symptoms with no structure.** MAR: fragility, immobility and viscosity, as
symptoms of dependency structure in general (rigidity is cited in CS-01).
OORP: the thirteen warning signs and ten listed problems of its introduction,
most of which concern documentation, staff or process; the structural ones
point to the records the candidates cite. ZIM: the general definition. AP:
Ambiguous Viewpoint, Golden Hammer. Proposed reason: no before-condition a
design move could test. Golden Hammer is the catalogue's own warning against
applying one move everywhere, and the service-scale form of it is cited in CS-40.

**Solution patterns, handed to the sibling leaves (§8.2).** SPOILED's twenty
alternatives to six design patterns; RI's stability patterns other than
those in CS-81; AP's Isolation Layer and facades; NERI's service discovery,
message router and data manager.

**User-facing and functional rows.** IRC: Bad user experience, Poor
visibility, Polling proliferation, the two rows on REST constraints, and
Structured artifact serialized and therefore mangled. ZIM (ART): Missing online
formatting functionality. Proposed reason: a feature, a message format or an
interface style, not a division.

**Operations, performance, organisation and security.** Not screened:
recorded as CS-U1 to CS-U4.

### 5.3 Accounting by catalogue

The row counts are each pass's own count of what its register holds; the
destinations are this register's. A destination in brackets is a group, not
a candidate.

| Catalogue | Rows the pass recorded | Candidates | Instruments (§5.1) | Screened (§5.2) or unmapped |
|---|---|---|---|---|
| T19 | 20 anti-patterns; 7 proposals no interviewee had experienced | Wrong Cuts → CS-13; Cyclic Dependency → CS-50; Shared Persistence, Inappropriate Service Intimacy → CS-20; API Versioning → CS-80; Megaservice → CS-04; ESB Usage → CS-60; No API-Gateway → CS-45; Shared Libraries, Lack of Microservice Skeleton → CS-08; Microservice Greedy → CS-40; lesson learned 4 → CS-01, CS-43; proposals: lack of service abstraction → CS-53, Sloth → CS-43, Timeout → CS-81 | harm ranking | Hardcoded Endpoints, Local Logging, Lack of Monitoring → CS-U1; the six other organisational entries and four proposals → CS-U3 |
| T18 | 11 names (secondary) | follow T19's rows | none | Too Many Standards → CS-U3 |
| RMIO | 15, and one remark | More the merrier → CS-40; distributed monolith, lockstep services, end-to-end testing → CS-43, CS-01, CS-02; low availability and high latency → CS-44; ACID across services → CS-22; complex interactions → CS-60; event cycles → CS-50; unstable interface → CS-55; "Microservices ate my application" → CS-82; the two database pattern pages → CS-20, §4.8 | coupling metrics | six adoption anti-patterns and teams that lack autonomy → CS-U3; two restatements |
| TI20 | 16 | Wrong Cut → CS-13; Cyclic Dependencies → CS-50; Mega Microservice → CS-04; Nano Microservice → CS-40; Shared Libraries → CS-08; No API Gateway → CS-45; Shared Persistence → CS-20; Timeouts → CS-81; No API Versioning → CS-80 | none | the other seven → CS-U1 |
| SBA | 36 | 26 entries cited, in 19 candidates: CS-04, CS-05, CS-07, CS-08, CS-13, CS-14, CS-20, CS-22, CS-25, CS-30, CS-35, CS-37, CS-40, CS-42, CS-44, CS-50, CS-55, CS-70, CS-80 | none | Hard-Coded Endpoints → CS-U1; On-Line Only → CS-U2; Overstandardized SOA, The Shiny Nickel, Silver Bullet, Nothing New, Business Process Forever → CS-U3; Ambiguous Service (naming); two restatements |
| NERI | 7 smells; 13 refactorings in 14 pairs | Shared persistence → CS-20; ESB misuse → CS-60; No API gateway → CS-45; Wobbly service interactions → CS-81 | literature weights | Multiple services in one container, Endpoint-based service interactions → CS-U1; Single-layer teams → CS-U3 |
| MF | 9 names, 8 rules | rules for CS-20, CS-45, CS-81 | the detector | two rules → CS-U1; three team rules → CS-U3; one name with no rule (CS-60) |
| PONCE | 10 smells, compact | Publicly Accessible Microservices, Centralized Authorization → CS-45, CS-60 | none | the rest → CS-U4 |
| JOT13 | 31 | 27 cited, in 19 candidates: CS-03 to CS-07, CS-09 to CS-13, CS-21, CS-35, CS-40 to CS-42, CS-50, CS-51, CS-55, CS-82 | classification by principle | Folded, Complex and Polygonal Hierarchy; Dense Abstraction, which the book folds into the smell behind CS-04 |
| RFDS | 25 | 21 cited, in 19 candidates: CS-01, CS-03 to CS-07, CS-10 to CS-13, CS-21, CS-35, CS-36, CS-40, CS-42, CS-50, CS-51, CS-53, CS-55 | review checklist; the detector | Wide, Deep and Multipath Hierarchy; Unnecessary Hierarchy follows JOT13's row in CS-42 |
| TAX | 279: 131 full, 148 compact | the architecture and design entries follow their primaries; cited by identifier in 28 candidates | none | the other artefact kinds; package hygiene; hierarchy shape; twelve of Brown's entries → CS-U3 or CS-82 |
| SS18 | definitions, causes, detection families | definitions → §4.1, §4.12 | detection families | ten causes → CS-U3 |
| MO | 5 patterns (2015), 6 (2019) | Unstable Interface, Crossing → CS-55; Implicit Cross-module Dependency, Modularity Violation Group → CS-02; Unhealthy Inheritance Hierarchy → CS-51; Cross-Module Cycle, Clique, Package Cycle → CS-50 | the predicates | none |
| GAR | 4 smells; 1 more with formal predicates | Connector Envy → CS-30; Scattered Parasitic Functionality → CS-01; Ambiguous Interfaces → CS-14, CS-60; Extraneous Adjacent Connector → CS-25; Brick Concern Overload → CS-04 | topic-model concerns | none |
| AZ | 12 numbered smells; 25 names | Cyclic Dependency → CS-50; Hub-Like Dependency → CS-55; Unstable Dependency, Architecture Violation → CS-54; Cyclic Hierarchy, Abstraction without Decoupling, Unutilized Abstraction → CS-51; Scattered Functionality → CS-01; God Component → CS-04; Ambiguous Interface → CS-14, CS-42; Implicit Cross-module Dependency → CS-02 | conformance checking; the tool comparison | Multipath Hierarchy (hierarchy shape) |
| AF16 | 10 smells, 2 anti-patterns; 9 classes | Shotgun Surgery → CS-01; God Class → CS-04; Feature Envy, Data Class → CS-05; Duplicated Code → CS-07; Message Chains → CS-09; Data Clumps, Primitive Obsession → CS-36; Circular Dependencies → CS-50; Subtype Knowledge → CS-51 | the classes, as near misses | God Method (local); Dispersed Coupling (not cited) |
| JM | 56: 37 full, 19 compact | 33 entries cited, in 20 candidates: CS-01, CS-03 to CS-07, CS-09 to CS-12, CS-14, CS-21, CS-31, CS-35, CS-36, CS-40 to CS-42, CS-51, CS-52 | facets and relations | the 19 compact entries; Long Parameter List, Status Variable, Temporary Field (local); Dubious Abstraction (duplicates CF-07) |
| MANT | 7 groups | Change Preventers → CS-01; Encapsulators → CS-09, CS-41; Couplers → CS-05; the page's remark on switch statements → CS-06 | the grouping | Bloaters, Object-Orientation Abusers, Dispensables, Others (follow Fowler's rows) |
| SPOILED | 15 in the paper; 20 on the site | the class as a whole → CS-12 | none | handed to `catalogue-solutions` |
| AP | 41: 29 full, 12 compact | The Blob → CS-04; Cut-and-Paste Programming, Reinvent the Wheel → CS-07; Functional Decomposition → CS-13; Vendor Lock-In, Dead End, Continuous Obsolescence → CS-31; Swiss Army Knife, Jumble → CS-53; Poltergeists → CS-40; Stovepipe System → CS-45; Autogenerated Stovepipe, Lava Flow, Dead End → CS-70; Architecture by Implication, Stovepipe Enterprise, Cover Your Assets, Design by Committee → CS-82 | none | the twelve management entries and eight others → CS-U3; Spaghetti Code, Input Kludge, Ambiguous Viewpoint, Golden Hammer |
| RI | 12 anti-patterns, 2 first-edition names, 12 patterns | Integration Points, Cascading Failures, Blocked Threads, Slow Responses, Unbounded Result Sets, Unbalanced Capacities and five patterns → CS-81; SLA Inversion → CS-44; Force Multiplier → CS-82 | none | the rest → CS-U2; Test Harnesses → §8.2 |
| KER | 27 | the five of its own: Combinatorial Explosion → CS-12; Conditional Complexity → CS-06; Indecent Exposure → CS-10; Oddball Solution → CS-07; Solution Sprawl → CS-01 | the sheet | the 22 that are Fowler's |
| FOW | 24, and 2 first-edition smells | 21 cited: CS-01, CS-03 to CS-07, CS-09 to CS-12, CS-14, CS-21, CS-31, CS-36, CS-40 to CS-42; an article on when not to refactor → CS-70 | the no-thresholds stance (§4.1) | Mysterious Name, Long Function, Loops, Temporary Field, Comments |
| IRC | 63: 36 full, 27 compact | 23 cited by name: CS-01, CS-03, CS-04, CS-07, CS-10, CS-14, CS-20, CS-22, CS-37, CS-40, CS-52, CS-70; its sense of wrong cuts → CS-13, §4.10; the evolution smells → CS-80, CS-70 | cheat sheet; after-check | latency, scalability, load and fault-isolation smells → CS-U2; two security smells → CS-U4; naming, process and user-facing rows |
| OORP | 12 full, 23 compact | god class → CS-04; data container → CS-05; navigation code → CS-09; type checks and state conditionals → CS-06; duplicated code → CS-07; null tests → CS-35; the stance on leaving code alone → CS-70 | exceptional entities; learning from the past | the introduction's warning signs and problem lists |
| ZIM | 6 records; 34 ART smells (14 full, 20 compact) | overloaded component → CS-04; slow data migration → CS-70; Stal's unclear roles → CS-82 (his dependency cycles add nothing to CS-50); ART: CS-07, CS-31, CS-41, CS-45, CS-52, CS-55 | technical-debt codes | the performance and cost rows → CS-U2; one functional row |
| MAR | 4 symptoms; 11 further signs | rigidity → CS-01; SRP → CS-03; type selection → CS-06; substitution → CS-11; cycles, morning-after syndrome → CS-50; fat interfaces → CS-53; stability and layering → CS-54 | none | fragility, immobility, viscosity |
| APOSD | 30 rows | change amplification → CS-01; duplication → CS-07; information leakage → CS-10; temporal decomposition → CS-13; too-general interface, split exceptions → CS-35; shallow classes, classitis, over-decomposition → CS-40; pass-through methods → CS-41 | none | naming and comment flags, screened by `catalogue-forces` |
| RIEL | 61 heuristics, 45 naming a problem | 25 heuristics cited, in 18 candidates: CS-03 to CS-06, CS-10, CS-11, CS-13, CS-21, CS-30, CS-37, CS-40 to CS-42, CS-50, CS-51, CS-53, CS-54, CS-60 | none | hierarchy shape; the rest carried by `catalogue-forces` |
| SAHP | 12 warnings | hard to name → CS-03; shared code → CS-08; data and transactions → CS-20, CS-22; cycles → CS-50; choreography, workflow → CS-60, CS-44; grains of sand → CS-40 | cycle fitness function | disintegrator and integrator mistakes → CS-U3 |

## 6. Silences: searched, nothing found

- **No source tests a move that a smell prompted.** Every catalogue pairs
  smells with remedies; none reports a study in which applying the remedy
  improved a decomposition by a measure fixed in advance. The nearest
  statements are negative: SJOBERG13, "Our analyses indicate that refactoring
  classes with the 12 investigated code smells is unlikely to reduce
  effort."; HALL14 on arbitrary refactoring (§4.4); DINU26 on agents' repairs
  (§8.3).
- **Two vocabulary kinds have no smell.** No catalogue read lists a smell
  for `requirement-coupling` or for `joint-verification`. Their unit of harm
  is change, comprehension or runtime failure. Zimmermann's definition of an
  architectural smell (§4.12) is the only one framed against requirements, and
  his smells are quality-attribute symptoms (CS-U2).
- **`missing-decision` has names and no tests.** The anti-pattern catalogues
  name the absence of a decision (CS-82) and give no way to recognise it
  beyond remarks overheard on projects.
- **No owner-judged study of co-change smells.** The co-change signals have
  the best effect evidence (§4.6) and the least evidence on intent: one
  architect, six groups (MO).
- **No owner-judged or effect study of any microservice smell.** T19 and T18
  report what practitioners say is harmful. The detector studies check
  presence. No study was found that follows services with a smell and
  measures change, defects or effort, and none that asks owners whether
  detected instances were intended.
- **Most catalogues have no exceptions field.** AZ, MO, NERI and TAX have
  none. JM has an Exceptions section in 8 of 56 entries. JOT13 prints its
  exceptions for one smell of 31. T19 has no exceptions or causes fields; TI20
  has a trade-offs field. AP has a Known Exceptions section in each of its 18
  full entries, open for two.
- **No precondition for a remedy,** except NERI's three remedies for a shared
  store and Fowler's conditional remedies for the two change smells (CS-20,
  CS-01, CS-03).
- **No validation of μFreshener's rules** was found, and no validation of any
  detector by people independent of its authors except AFLPM20's three
  developers and MO's architect.
- **No size below or above which a unit is wrong that two sources share.**
  The thresholds differ by tool (§4.12), and the two sources that give
  everyday numbers disagree in kind: Ousterhout, "Classes in the range of
  200-2000 lines are fine"; the design-smell detector, more than 30 methods.
- **No statement on forwarding patterns.** Whether a forwarder that is a
  proxy, an adapter or a facade is excused from CS-41 is not stated in any
  text read.
- **No service category in the largest taxonomy.** TAX has no microservice or
  service smells; the word does not occur in its data.
- **No mapping between the design-smell article and the book** by their
  authors, and no harm ranking of the design smells.
- **Nothing on smells at design time.** Every detector and every study reads
  code or history. No source says how a smell is recognised in a design that
  is not built. *Inference:* for initial design, the smell catalogues supply
  near misses and contraindications, not observations; the observations have
  to come from the predicted change set and the stated promises.
- **Agents.** Two preprints (DINU26, DELUCA26). Nothing was found on agents
  using smells while designing, or on which smells matter less when the reader
  is an agent.
- **The trial systems.** No source was searched for them and none is used as
  an example.

## 7. Access gaps: known, not read

**Highest value.**

- **Cerny, Abdelfattah, Al Maruf, Janes & Taibi 2023**, a tertiary study that
  derives 58 microservice anti-patterns in five categories from 203. Abstract
  only; both repository routes refused. It is the nearest thing to a
  successor of T19, and its categories could change the service-scale rows of
  §3.
- ***Refactoring for Software Design Smells*, the chapters.** The book holds
  the "practical considerations" for all 25 smells, which are its
  contraindications. They were seen only in a third party's course notes.
  The publisher's pages and a chapter preprint refused; a library lending copy
  exists and was not used.
- ***AntiPatterns*, the Known Exceptions sections** of 16 of the 18 full
  entries, and the body of every entry but three.
- **The companion catalogue of AF16** (technical report RA-5/15), which holds
  the per-smell false-positive cases. Its address now returns the institute's
  home page.

**Catalogues and supplements.**

- T18's full text (its eleven smells are known here by name).
- The published versions of T19 and NERI; Soldani et al. 2021 and Brogi et
  al. 2019 on the μTOSCA tools; the paper on the service-based anti-pattern
  repository.
- *Release It!*, both editions, beyond the publisher's extracts. Six
  second-edition entries are names only: Dogpile, Force Multiplier (beyond an
  interview), Let It Crash, Shed Load, Create Back Pressure, Governor.
- The Arcan tool papers (2016, 2017).
- Lippert & Roock 2006, the source of 26 taxonomy entries; Stal's
  architectural smells; Kerievsky's chapter on smells; the table inside the
  cover of Fowler's book.
- The research report with the original fifteen spoiled patterns; Mäntylä's
  thesis.
- Nygard's posts on division, seen as titles: "The Entity Service
  Antipattern", "Services By Lifecycle", "The Perils of Semantic Coupling",
  "Bad Layering".

**Studies.**

- Olbrich et al. 2010, the earlier size-control result on god classes
  (address dead).
- Yamashita & Moonen 2013 (a survey of developers), Bavota et al. 2015,
  Melton & Tempero 2007 (cycles), Al-Mutawa et al. 2014, Tian et al. 2019,
  Fernandes et al. 2016, the 2023 microservice smell benchmark that DELUCA26
  uses, and the journal version of SAS22.
- Pigazzini, Arcelli Fontana & Walter 2021 on architectural smells and design
  patterns; Le et al.'s smell set; Kazman et al. 2015, the industrial case
  behind MO.
- Samarthyam et al. 2016 on refactoring for architecture smells.

**Read in part.** MANTYLA06, LENARDUZZI19 and T18 by abstract; RAHMAN12 by
abstract and conclusion; DELUCA26's author list was not extracted.

**Unauthorised copies.** Full copies of *AntiPatterns*, *Release It!* and the
design-smells book appeared in search results. None was opened or quoted.

## 8. Handed forward

### 8.1 For the admission step (`catalogue-smells-k36`)

- **Plan by new patterns.** By the inherited proportion rule, a `review-impl`
  step is cut only for a pattern no admitted entry carries. Here that is at
  most CS-81, and only if admission reads it as a move and not as an
  unmapped quality driver. CS-12's remedy is a solution pattern and goes to
  `catalogue-solutions` (§8.2). Everything else adds sources, signals,
  contraindications and near misses to entries that already carry the pattern.
  A contribution that changes a route's predicate or answer advances the
  entry's revision and repeats its admission (inherited rule).
- **The register is laid out for the admission checks.** Its sections follow
  `catalogue-forces-a.md`, so `scripts/catalogue-dispositions.sh` reads it
  unchanged. Run against this register it enumerates 94 units: the 44
  candidates, the 22 rows of §5.1 and 28 screened rows of §5.2, one for each
  bold lead and catalogue key. §5.3 is an accounting table and has no units.
  `scripts/catalogue-quotes.sh` found every quotation mark paired.
- **The contributions most likely to change an entry.**
  - CS-04: say in the split entries that size alone is not their signal, and
    add the intended large unit as a near miss.
  - CS-07: the duplication evidence for `unify-variants-into-a-general-unit`
    and the two entries that undo it.
  - CS-20: the three-way routing of a shared store, with NERI's conditions.
  - CS-50: which cycles are near misses, and where the harm falls.
  - CS-60: the two failure modes of an intermediary.
  - CS-09 with CS-41: the paired contraindications.
  - CS-45: whether an edge gateway is a variant of the domain gateway.
  - CS-70: a stated condition for leaving an existing structure alone.
- **Test each overlap against the other entry's whole predicate as written**
  (the k218 lesson). The records name a discriminating fact; admission reads
  the predicate.
- **A proposed rule for adopting a near miss.** *Inference.* Adopt one only
  where a source names the class of intended instance and an observation
  tells it from the real case. §4.3's classes meet the first condition; the
  second is mostly this register's synthesis and should be labelled so.
- **Record each contraindication with its alternative.** Sources that give
  one: NERI (CS-20), RMIO (CS-43, CS-44), FOW (CS-01, CS-03, CS-09), OORP
  (CS-06, CS-70), GAR (CS-30), TI20's trade-offs (CS-08, CS-20, CS-40, CS-45,
  CS-80), the full template of JOT13 (CS-51). Elsewhere the alternative is
  this register's inference, usually "no change".
- **Do not cite a detector's precision as support for a signal** unless the
  oracle judged harm (§4.5).
- **Check the secondary fields before adopting them.**
  - The design-smell book's practical considerations and causes (course
    notes).
  - T18's eleven names (Walker et al.), and the six SBA entries that restate
    T18.
  - TAX's restatements of Lippert & Roock.
  - AP's exception for a prototype (a term paper the authors host).
  - The Arcan rules and thresholds (AZ and SAS22, not the tool papers).
  - The rule-based detector's precision range (HALL14's citation).
- **Wording.** §1 gives the licence of each source and, per candidate, what
  may be adapted. Six sources permit adaptation under their terms: T19's
  author version (CC BY-SA 4.0), OORP (CC BY-SA 3.0), JM, SBA, the code of MF
  and the steward's own wording in TAX (all MIT). IRC's licence forbids
  adaptation. Everything else is summarise-only.
- **Corrections for the source survey's §11.6.** This leaf does not edit the
  earlier registers. The maintainer may want these recorded against eight
  rows of `strategy-catalogues-a.md` §11.6:
  - Neri et al.: 13 refactorings in 14 smell–refactoring pairs, not 16. The
    paper's text says 16; its figure, its data and the group's later paper
    give 13. Applicability conditions are stated for the remedies of one
    smell only (CS-20).
  - The design-smell article: its 210 are aliases and variants folded into
    the 31, not a pool the 31 were chosen from. The book's pool was more than
    530, by the authors' interview. The article prints its full template,
    with exceptions and a detection strategy, for one smell.
  - Hotspot patterns: five in 2015, six in the 2019 revision. Neither paper
    reports precision or recall.
  - Sharma's taxonomy: the entries were last extended in August 2019. The
    2026 date is the site's page frame.
  - Garcia et al.: not blocked. Both papers are open on the first author's
    site.
  - *AntiPatterns*: 41 entries by its contents and index. The publisher says
    40 and the authors' briefing 42. Its full template has 18 parts.
  - The false-positive catalogue: now read. It gives classes and examples,
    and no rates.
  - Spoiled patterns: 15 in the paper, for three patterns; 20 on the first
    author's site, for six.
- **Counts on which a source contradicts itself.** T19's prose says eight
  proposals were never experienced, and its table has seven. Jerzyk &
  Madeyski's entries bear out 15 original smells; their paper also says 16.
- **Kinds are a proposal.** Several candidates sit awkwardly: CS-12 under
  `shared-decision`, CS-45 under `over-split`, CS-81 under `missing-decision`.
  Reader consistency is untested (`guide.md`), and these assignments are one
  reader's.
- **The unmapped rows are the largest block.** CS-U1 to CS-U4 hold most of
  what the microservice, stability and anti-pattern catalogues list. With
  `catalogue-moves`' and `catalogue-forces`' unmapped rows, they are the
  vocabulary's largest gap; the maintainer may want the gap recorded, not the
  smells admitted.

### 8.2 For the sibling mining leaves

- **`catalogue-coordination`.**
  - The remedies of CS-81: timeouts, circuit breaker, bulkheads, fail fast,
    handshaking, and the second edition's back pressure, load shedding and
    governor (names only), with Nygard's stated costs.
  - SBA's remedy list for a transaction that spans services: "Resolve the
    transactional integration by using one of the patterns Orchestration, Saga
    or Inversion of Communications."
  - NERI's data manager (compare the data banker in `catalogue-forces` CF-21),
    message broker and message router, with literature weights.
  - SAHP's authors on choreography: "if you have a really complicated workflow
    with a lot of possible error conditions, that complexity has to go
    somewhere." and "there's a pretty strong correlation to complexity of
    workflow and need for orchestration."
  - RMIO's self-contained service, and Nygard's decoupling middleware.
- **`catalogue-evolution`.**
  - IRC's evolution smells, which this leaf did not mine: API version sprawl;
    resistance to change caused by uncertainty; tacit semantic changes; a
    large or partly unknown user base; an evolution strategy that does not
    meet client expectations; missing decisions about evolution policy.
  - TI20's cost of versioning (CS-80).
  - OORP's choice among wrapping, refactoring and replacing (CS-70).
  - SBA's Data-Driven Migration, Big Bang and No Legacy.
  - The alternatives to a shared library in T19 and TI20 (CS-08).
- **`catalogue-solutions`.**
  - CS-12 and its remedies: bridge, strategy, decorator. The design-smell
    authors: "this is one of the smells where design patterns (such as
    Strategy, Decorator, or Bridge depending on the context) can be used for
    refactoring."
  - The spoiled patterns: the strong points each pattern is said to give, and
    the authors' condition for replacing an alternative, "As we consider that
    the model may evolve, it is useful to guarantee that there are
    extensibility and decoupling possibilities."
  - AF16's list of what correctly applied patterns impose (a visitor's cycle
    and envy, a singleton's subtype knowledge, a builder's chains), as the
    cost side of those patterns.
  - JOT13's State or Strategy for a supertype that needs its subtypes; the
    design-smell authors' chain of responsibility for a hub.
  - AP's Isolation Layer; the API gateway; Nygard's test harness.

### 8.3 Agent lens

- **Evidence, one preprint: an agent can judge a signal false and act on it
  anyway.** DINU26: "Agents identify false positives with up to 𝜅 = 0.94
  expert agreement", and "All 25 Redundant Abstraction instances are false
  positives, yet agents still resolve 15 to 21 of them". The most active
  agent did the most damage: "GPT 5.3 Codex Spark resolves the most smells
  (31) but introduces 140 new ones (net −109), driven by module
  consolidations that create new dependency violations." and "Finding 4:
  Repair aggressiveness and net codebase quality are inversely related."
  Limits: one project, one detector, a hard tier chosen to be hard.
  *Inference:* the rule that a signal opens an inquiry and does not decide it
  is a rule agents break in the measured case, and the breach is in acting,
  not in judging. It supports keeping "no change" available at every route
  and checking a move's result against the signals it can create (§4.9).
- **Evidence, one preprint: unaided recognition of a structural smell by a
  language model is unreliable.** DELUCA26: "CD yields 0% precision and 0%
  recall for all three models", and for wrong cuts one model "attains 100%
  precision but only 20% recall", another "reaches 100% recall at the cost of
  a much lower precision (42%)". *Inference:* a cycle is a graph property an
  agent should compute, not read off.
- **Hypothesis: agents make the observation cheap, not the judgement.** An
  agent can compute co-change, cycles, fan-in and call chains over a whole
  repository at little cost. The evidence of §4 says the cost was never the
  problem: the co-change signal flags half the files, and cycles are in
  almost every system.
- **Hypothesis: intent has to be written down for an agent to respect it.**
  SPEICHER20: "Whether a potential violation is a true positive does not only
  depend on generic design ideas but as well on specific design ideas." A
  human owner carries those ideas; SAS22 finds that "God Components that are
  made by design are more easily understood by practitioners, because they
  understand their design". An agent meets the structure without them, unless
  decision records say why it is so. The named classes of §4.3 are the part
  that can be checked from the code alone.
- **Hypothesis: the smells humans notice most are not the ones with the best
  effect evidence.** PALOMBA14: developers perceive long and complex code as
  the threat and do not perceive coupling smells. The effect evidence favours
  propagation (CS-55) over size (CS-04). An agent has no such perception, and
  the trials can observe whether its own bias runs the other way, toward
  acting on whatever a tool reports.
- **Hypothesis: smells premised on reading load change weight.** Long
  functions, names and comments (§5.2) are costs of human reading. Chains and
  forwarders are partly reading costs and partly change costs. The trials can
  separate the two by change footprint.
- **The root brief's claim meets CS-40.** The human's statement that
  agent-driven development favours small modules has, on the human-era
  evidence, weak opposition at class scale (owners do not see lazy classes as
  a problem, and no effect is measured) and strong asserted opposition at
  service scale. The split's stated cost is an operation that spans many units
  (CS-44) and a change that spans many units (CS-43), and both are
  observable. **Hypothesis:** those two observations, not unit size, are what
  the trials should record.

## 9. References

Each reference gives the source as the pass read it, keyed as in §1 or as
used in §4. In brackets: access in this pass. Saved texts are the passes'
working copies in the session scratchpad, not part of the repository. The
key map was written by hand from the pass registers' citation lines.

**Catalogues and supplements.**

- **T19** Taibi, D., Lenarduzzi, V. & Pahl, C. "Microservices Anti-patterns:
  A Taxonomy". In *Microservices: Science and Engineering*, Springer, 2020,
  pp. 111–128, https://doi.org/10.1007/978-3-030-31646-4_5 [not read]. Author
  version, arXiv:1908.04101v3 [open, full].
- **T18** Taibi, D. & Lenarduzzi, V. "On the Definition of Microservice Bad
  Smells". *IEEE Software* 35(3), 2018,
  https://doi.org/10.1109/MS.2018.2141031 [abstract only].
- **Walker et al.** Walker, A., Das, D. & Cerny, T. "Automated Code-Smell
  Detection in Microservices Through Static Analysis: A Case Study". *Applied
  Sciences* 10(21), 7800, 2020 (CC BY) [open; a cached copy of the open-access
  article].
- **RMIO** Richardson, C. microservices.io: the adoption anti-pattern series,
  https://microservices.io/microservices/antipatterns/-/the/series/2019/06/18/microservices-adoption-antipatterns.html
  and https://microservices.io/tags/anti-patterns; "Why microservices: part
  4", https://microservices.io/post/microservices/2020/05/21/why-microservices-part-4.html;
  Assemblage,
  https://microservices.io/post/architecture/2023/02/09/assemblage-architecture-definition-process.html;
  the pattern pages Shared database and Database per service; the force pages
  held from `catalogue-forces` (its reference DEDM) [all open].
- **TI20** Tighilt, R., Abdellatif, M., Moha, N., Mili, H., El Boussaidi, G.,
  Privat, J. & Guéhéneuc, Y.-G. "On the Study of Microservices Antipatterns: a
  Catalog Proposal". EuroPLoP 2020. Author copy,
  https://assets.ptidej.net/Publications/Documents/EuroPLoP20.doc.pdf [open,
  full].
- **SBA** Bogner, J., Boceck, T., Popp, M., Tschechlov, D., Wagner, S. &
  Zimmermann, A. Service-based antipatterns repository,
  https://github.com/xJREB/service-based-antipatterns [open; the 36 entry
  files]. The paper, "Towards a Collaborative Repository for the Documentation
  of Service-Based Antipatterns and Bad Smells", ICSA-C 2019 [not read].
- **NERI** Neri, D., Soldani, J., Zimmermann, O. & Brogi, A. "Design
  principles, architectural smells and refactorings for microservices: a
  multivocal review". *SICS Software-Intensive Cyber-Physical Systems* 35,
  2020, https://link.springer.com/article/10.1007/s00450-019-00407-8 [not
  read]. Preprint, https://arxiv.org/abs/1906.01553 (v2) [open, full]. Data,
  https://github.com/di-unipi-socc/microservices-smells-and-refactorings
  [open].
- **MF** μFreshener core, the detector code,
  https://github.com/di-unipi-socc/microFreshener-core [open; code and README].
  Soldani, J., Khalili, J. & Brogi, A. "Offline Mining of Microservice-based
  Architectures". 2022,
  https://www.scitepress.org/PublishedPapers/2022/110610/110610.pdf [open].
- **PONCE** Ponce, F., Soldani, J., Astudillo, H. & Brogi, A. "Smells and
  Refactorings for Microservices Security: A Multivocal Literature Review".
  *Journal of Systems and Software* 192, 2022. Preprint, arXiv:2104.13303v1
  [open; compact].
- **JOT13** Ganesh, S. G., Sharma, T. & Suryanarayana, G. "Towards a
  Principle-based Classification of Structural Design Smells". *Journal of
  Object Technology* 12(2), 2013,
  http://www.jot.fm/issues/issue_2013_06/article1.pdf [open, full].
- **RFDS** Suryanarayana, G., Samarthyam, G. & Sharma, T. *Refactoring for
  Software Design Smells: Managing Technical Debt*. Morgan Kaufmann, 2014
  [book; no chapter read]. The authors' summary sheet, design-review
  checklist and slide decks (SlideShare transcripts); their article
  "Refactoring: Guided by Design Principles, Driven by Technical Debt"; the
  InfoQ review with the authors' answers [open, summaries]. Course notes that
  paraphrase the book, akmalrusli363.github.io/smell/Girish/ [secondary].
- **Sharma et al. 2020** Sharma, T. and co-authors. "An empirical
  investigation on the relationship between design and architecture smells".
  *Empirical Software Engineering*, 2020, preprint [open]. **Sharma et al.
  2017** "House of Cards: Code Smells in Open-source C# Repositories". ESEM
  2017, preprint [open].
- **TAX** Sharma, T. "A Taxonomy of Software Smells",
  https://www.tusharma.in/smells/; data,
  https://github.com/tushartushar/smells [open; all 279 entries].
- **SS18** Sharma, T. & Spinellis, D. "A survey on software smells". *Journal
  of Systems and Software* 138, 2018. Preprint,
  https://www.tusharma.in/preprints/smellsSurvey-preprint.pdf [open].
- **MO** Mo, R., Cai, Y., Kazman, R. & Xiao, L. "Hotspot Patterns: The Formal
  Definition and Automatic Detection of Architecture Smells". WICSA 2015,
  https://ranmo.github.io/papers/wicsa2015-Pattern.pdf [open, full]. Mo, R.,
  Cai, Y., Kazman, R., Xiao, L. & Feng, Q. "Architecture Anti-patterns:
  Automatically Detectable Violations of Design Principles". *IEEE
  Transactions on Software Engineering*, 2019, author manuscript,
  https://www.cs.drexel.edu/~yc349/papers/2019/tse2019.pdf [open, full].
- **GAR** Garcia, J., Popescu, D., Edwards, G. & Medvidovic, N. "Toward a
  Catalogue of Architectural Bad Smells". QoSA 2009,
  https://jgarcia.ics.uci.edu/wp-content/uploads/10.1.1.183.9958.pdf [open,
  full]; "Identifying Architectural Bad Smells". CSMR 2009, the first
  author's copy [open, full]. **MGCM13** Mo, R., Garcia, J., Cai, Y. &
  Medvidovic, N. "Mapping Architectural Decay Instances to Dependency
  Models". MTD 2013, the second author's copy [open, full].
- **AZ** Azadi, U., Arcelli Fontana, F. & Taibi, D. "Architectural Smells
  Detected by Tools: a Catalogue Proposal". TechDebt 2019, an author's copy
  on taibi.it [open, full].
- **AF16** Arcelli Fontana, F., Dietrich, J., Walter, B., Yamashita, A. &
  Zanoni, M. "Antipattern and Code Smell False Positives: Preliminary
  Conceptualization and Classification". SANER 2016,
  https://ir.cwi.nl/pub/25394/paper.pdf [open, full]. Companion catalogue,
  Poznań University of Technology, Tech. Rep. RA-5/15, 2015 [inaccessible].
- **JM** Jerzyk, M. & Madeyski, L. Code Smells Catalog,
  https://github.com/Luzkan/smells and https://codesmells.org [open; all 56
  entries]. "Code Smells: A Comprehensive Online Catalog and Taxonomy".
  *Studies in Systems, Decision and Control* 462, Springer, 2023 [open, the
  copy in the repository].
- **MANT** Mäntylä, M., Vanhanen, J. & Lassenius, C. "A Taxonomy and an
  Initial Empirical Study of Bad Smells in Code". ICSM 2003 [open; an
  Internet Archive capture of a library copy]. The first author's page,
  https://mmantyla.github.io/BadCodeSmellsTaxonomy [open].
- **SPOILED** Bouhours, C., Leblanc, H. & Percebois, C. "Bad smells in
  design and design patterns". *Journal of Object Technology* 8(3), 2009,
  http://www.jot.fm/issues/issue_2009_05/column5.pdf [open, full]. The first
  author's site, http://www.goprod.bouhours.net [open; the spoiled-pattern
  pages].
- **AP** Brown, W. J., Malveau, R. C., McCormick, H. W. & Mowbray, T. J.
  *AntiPatterns: Refactoring Software, Architectures, and Projects in Crisis*.
  Wiley, 1998 [book; not read]. The authors' site, antipatterns.com, in
  Internet Archive captures (the catalogue tables; Lava Flow, Vendor Lock-In,
  Wolf Ticket and Death by Planning at length; the tutorial briefing) [open,
  summaries]. Jimenez, E., a term paper the authors host [secondary].
- **RI** Nygard, M. T. *Release It! Design and Deploy Production-Ready
  Software*. Pragmatic Bookshelf, 2007; 2nd ed. 2018,
  https://pragprog.com/titles/mnee2/release-it-second-edition/ [book; the
  publisher's extracts only]. The author's slides "Failure Comes in Flavors"
  (JAOO 2009) and "Stability Patterns …and Antipatterns" (2012), his blog and
  InfoQ article, and a 2023 book-club transcript,
  https://gotopia.tech/articles/408/building-software-that-survives [open,
  summaries].
- **KER** Kerievsky, J. "Smells to Refactorings Quick Reference Guide", 2005,
  https://www.industriallogic.com/img/blog/2005/09/smellstorefactorings.pdf
  [open; held from `catalogue-moves`].
- **FOW** Fowler, M. with Beck, K. *Refactoring: Improving the Design of
  Existing Code*, 2nd ed. Addison-Wesley, 2018; chapter 3, "Bad Smells in
  Code", publisher excerpt,
  https://www.informit.com/articles/article.aspx?p=2952392 [open, full]; 1st
  ed., 1999, the publisher's sample pages [open, partial]; bliki entry
  CodeSmell, https://martinfowler.com/bliki/ [open].
- **IRC** Stocker, M. & Zimmermann, O. *Interface Refactoring Catalog*,
  Version 1.0, https://interface-refactoring.github.io/ (the smell index and
  the refactoring pages) [open; held from `catalogue-moves`].
- **OORP** Demeyer, S., Ducasse, S. & Nierstrasz, O. *Object-Oriented
  Reengineering Patterns*. Morgan Kaufmann, 2003; open edition, Square Bracket
  Associates, 2008–2009, CC BY-SA 3.0,
  https://github.com/SquareBracketAssociates/OORP [open; held from
  `catalogue-moves`].
- **ZIM** Zimmermann, O. "Architectural Refactoring: A Task-Centric View on
  Software Evolution". *IEEE Software* 32(2), 2015, author's copy;
  "Architectural Refactoring for the Cloud", SummerSOC 2015 submission; OOP
  2014 slides [open; held from `catalogue-moves`, which gives the addresses].
  Bisig, C. ART knowledge base, https://github.com/bisigc/art, and thesis,
  https://eprints.ost.ch/id/eprint/503/ [open].
- **MAR** Martin, R. C. "Design Principles and Design Patterns" (2000);
  "Granularity" (1996); "Stability" (1997); "The Single Responsibility
  Principle" (2002), objectmentor.com via web.archive.org [open; held from
  `catalogue-forces`].
- **APOSD** Ousterhout, J. *A Philosophy of Software Design*. Yaknyam Press,
  2018; 2nd ed. 2021 [book; not read]. Second-edition extract,
  https://web.stanford.edu/~ouster/cgi-bin/aposd2ndEdExtract.pdf; CS 190
  course pages; Ousterhout, J. & Martin, R. C. "A Philosophy of Software
  Design vs Clean Code",
  https://github.com/johnousterhout/aposd-vs-clean-code; SE Radio 520 [open;
  held from `catalogue-forces`].
- **RIEL** Riel, A. J. *Object-Oriented Design Heuristics*. Addison-Wesley,
  1996 [book; contents and preface]; the author's posting of the heuristics
  list,
  https://www2.ccs.neu.edu/research/demeter/related-work/riel/heuristics2.txt
  [open; held from `catalogue-forces`].
- **SAHP** Ford, N., Richards, M., Sadalage, P. & Dehghani, Z. *Software
  Architecture: The Hard Parts*. O'Reilly, 2021. Chapter 7, free chapter;
  publisher preview; Thoughtworks podcast "Software service granularity:
  Getting it right", 2024; an InfoQ podcast with the authors [open; held from
  `catalogue-forces`, which gives the addresses].

**Studies cited for false-positive, agreement and effect evidence.**

- **ABBES11** Abbes, M., Khomh, F., Guéhéneuc, Y.-G. & Antoniol, G. "An
  Empirical Study of the Impact of Two Antipatterns, Blob and Spaghetti Code,
  on Program Comprehension". CSMR 2011,
  http://www.ptidej.net/publications/documents/CSMR11a.doc.pdf [open].
- **AFBZ12** Arcelli Fontana, F., Braione, P. & Zanoni, M. "Automatic
  detection of bad smells in code: an experimental assessment". *Journal of
  Object Technology* 11(2), 2012,
  http://www.jot.fm/issues/issue_2012_08/article5.pdf [open].
- **AFLPM20** Arcelli Fontana, F., Locatelli, F., Pigazzini, I. & Mereghetti,
  P. "An Architectural Smell Evaluation in an Industrial Context". ICSEA
  2020,
  https://www.thinkmind.org/articles/icsea_2020_1_100_10042.pdf [open].
- **AFLRT19** Arcelli Fontana, F., Lenarduzzi, V., Roveda, R. & Taibi, D.
  "Are Architectural Smells Independent from Code Smells? An Empirical Study".
  *Journal of Systems and Software* 154, 2019, arXiv:1904.11755 [open].
- **BAKHTIN25** Bakhtin, A., Esposito, M., Lenarduzzi, V. & Taibi, D.
  "Leveraging Network Methods for Hub-like Microservice Detection".
  arXiv:2506.07683v2, 2025 [open; preprint].
- **DELUCA26** De Luca, M. and co-authors. "Are LLMs Ready for Anti-Pattern
  Detection in Microservice Architectures?" arXiv:2606.26927v1, 2026 [open;
  preprint].
- **DINU26** Dinu, I. G., Mihăescu, M. C. & Rebedea, T. "SmellBench:
  Evaluating LLM Agents on Architectural Code Smell Repair".
  arXiv:2605.07001v2, 2026 [open; preprint].
- **HALL14** Hall, T., Zhang, M., Bowes, D. & Sun, Y. "Some Code Smells have
  a Significant but Small Effect on Faults". *ACM TOSEM* 23(4), 2014,
  https://eprints.lancs.ac.uk/id/document/62240 [open].
- **HAN22** Han, X., Tahir, A., Liang, P., Counsell, S., Blincoe, K., Li, B.
  & Luo, Y. "Code Smells Detection via Modern Code Review: A Study of the
  OpenStack and Qt Communities". arXiv:2205.07535 [open].
- **HIST13** Palomba, F., Bavota, G., Di Penta, M., Oliveto, R., De Lucia, A.
  & Poshyvanyk, D. "Detecting Bad Smells in Source Code Using Change History
  Information". ASE 2013, https://fpalomba.github.io/pdf/Conferencs/C2.pdf
  [open].
- **KAPSER08** Kapser, C. J. & Godfrey, M. W. "“Cloning considered harmful”
  considered harmful: patterns of cloning in software". *Empirical Software
  Engineering* 13(6), 2008,
  https://plg.uwaterloo.ca/~migod/papers/2008/emse08-ClonePatterns.pdf [open].
- **KHOMH12** Khomh, F., Di Penta, M., Guéhéneuc, Y.-G. & Antoniol, G. "An
  exploratory study of the impact of antipatterns on class change- and
  fault-proneness". *Empirical Software Engineering* 17(3), 2012,
  http://www.ptidej.net/publications/documents/EMSE11b.doc.pdf [open].
- **LENARDUZZI19** Lenarduzzi, V., Nikkola, V., Saarimäki, N. & Taibi, D.
  "Does Code Quality Affect Pull Request Acceptance? An empirical study".
  arXiv:1908.09321 [abstract only].
- **MANTYLA06** Mäntylä, M. V. & Lassenius, C. "Subjective evaluation of
  software evolvability using code smells: An empirical study". *Empirical
  Software Engineering* 11(3), 2006 [abstract only].
- **OYETOYAN15** Oyetoyan, T. D., Falleri, J.-R., Dietrich, J. & Jezek, K.
  "Circular dependencies and change-proneness: An empirical study". SANER
  2015, https://hal.science/hal-01203525/document [open].
- **PAIVA17** Paiva, T., Damasceno, A., Figueiredo, E. & Sant'Anna, C. "On
  the evaluation of code smells and detection tools". *Journal of Software
  Engineering Research and Development* 5:7, 2017,
  https://link.springer.com/article/10.1186/s40411-017-0041-1 [open].
- **PALOMBA14** Palomba, F., Bavota, G., Di Penta, M., Oliveto, R. & De
  Lucia, A. "Do They Really Smell Bad? A Study on Developers' Perception of
  Bad Code Smells". ICSME 2014,
  https://www.inf.usi.ch/faculty/bavota/papers/icsme2014_smells.pdf [open].
- **PALOMBA18** Palomba, F., Bavota, G., Di Penta, M., Fasano, F., Oliveto,
  R. & De Lucia, A. "On the diffuseness and the impact on maintainability of
  code smells: a large scale empirical investigation". *Empirical Software
  Engineering* 23, 2018,
  https://link.springer.com/content/pdf/10.1007/s10664-017-9535-z.pdf [open].
- **PIGAZZINI20** Pigazzini, I., Arcelli Fontana, F., Lenarduzzi, V. & Taibi,
  D. "Towards Microservice Smells Detection". TechDebt 2020, the Tampere
  University repository copy [open].
- **POLITOWSKI20** Politowski, C., Khomh, F., Romano, S., Scanniello, G.,
  Petrillo, F., Guéhéneuc, Y.-G. & Maiga, A. "A Large Scale Empirical Study
  of the Impact of Spaghetti Code and Blob Anti-patterns on Program
  Comprehension". arXiv:2009.02438 [open].
- **RAHMAN12** Rahman, F., Bird, C. & Devanbu, P. "Clones: what is that
  smell?" *Empirical Software Engineering* 17(4-5), 2012,
  https://cabird.com/pdfs/rahman2012cwt.pdf [open; abstract and conclusion
  read].
- **SAS21** Sas, D., Pigazzini, I., Avgeriou, P. & Arcelli Fontana, F. "The
  perception of Architectural Smells in industrial practice". *IEEE
  Software*, 2021, arXiv:2110.06750 [open].
- **SAS22** Sas, D., Avgeriou, P. & Uyumaz, U. "On the evolution and impact
  of Architectural Smells: An industrial case study". *Empirical Software
  Engineering*, 2022, arXiv:2203.08702 [open].
- **SJOBERG13** Sjøberg, D., Yamashita, A., Anda, B., Mockus, A. &
  Dybå, T. "Quantifying the Effect of Code Smells on Maintenance Effort".
  *IEEE Transactions on Software Engineering* 39(8), 2013, the first author's
  manuscript [open].
- **SPEICHER20** Speicher, D. "Did JHotDraw Respect the Law of Good Style? A
  deep dive into the nature of false positives of bad code smells". *The Art,
  Science, and Engineering of Programming* 4(3), 2020, arXiv:2002.06191 (CC
  BY 4.0) [open].
- **TUFANO17** Tufano, M., Palomba, F., Bavota, G., Oliveto, R., Di Penta,
  M., De Lucia, A. & Poshyvanyk, D. "When and Why Your Code Starts to Smell
  Bad (and Whether the Smells Go Away)". *IEEE Transactions on Software
  Engineering* 43(11), 2017, https://mdipenta.github.io/files/TSE2653105.pdf
  [open; author's version].
- **VAUCHER09** Vaucher, S., Khomh, F., Moha, N. & Guéhéneuc, Y.-G.
  "Tracking Design Smells: Lessons from a Study of God Classes". WCRE 2009,
  http://www.ptidej.net/publications/documents/WCRE09b.doc.pdf [open].
- **WAGNER16** Wagner, S., Abdulkhaleq, A., Kaya, K. & Paar, A. "On the
  Relationship of Inconsistent Software Clones and Faults". ISSRE 2016,
  arXiv:1611.08005 [open].
- **YAMASHITA13** Yamashita, A. "How Good are Code Smells for Evaluating
  Software Maintainability? Results from a Comparative Case Study". ICSM 2013
  (doctoral symposium),
  https://cms.simula.no/sites/default/files/publications/Simula.simula.2062.pdf
  [open].

**Named and not read (§7).** Cerny, Abdelfattah, Al Maruf, Janes &
Taibi. "Catalog and detection techniques of microservice
anti-patterns and bad smells: A tertiary study". *Journal of Systems and
Software* 206, 2023, https://doi.org/10.1016/j.jss.2023.111829. Lippert, M. &
Roock, S. *Refactoring in Large Software Projects: Performing Complex
Restructurings Successfully*. Wiley, 2006.
