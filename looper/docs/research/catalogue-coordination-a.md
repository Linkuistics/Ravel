# Catalogue coordination: a mining register of state-ownership, coordination and verification-oriented structures

## Scope and use

This register mines the catalogues listed in `strategy-catalogues-a.md`
§11.3 (state ownership, invariants and coordination) and §11.8
(verification-oriented structure) into candidates for the decomposition
catalogue. It also mines the items that the three earlier mining leaves
handed forward to this cluster. It is the `research-a` leaf
`catalogue-coordination-k37` of the `catalogue-breadth` node. Its one consumer
is the admission step of this cluster, `catalogue-coordination-k38`, which
decides what enters the catalogue and merges each candidate into the entries
the catalogue already holds.

**It holds candidates, not entries.** Nothing here is admitted, and no
candidate is recommended by being listed. A catalogue's presence is not
evidence for its entries: almost every catalogue mined here rests on its
authors' assertion or on its authors' own proofs and systems
(`strategy-catalogues-a.md` §11).

**Most of these catalogues are already in the catalogue.** The seed slices
admitted entries from invariant confluence, CALM, CRDTs, Vernon's aggregate
rules, the verified library, the verified transformers, the certified layers,
the separation kernel and disjoint encryption. They read those sources
through the content surveys, so their evidence rows say "via DM" or "via CR".
This register read the primaries. A candidate is therefore one of four
**types**:

- **New entry:** an intervention with a before-condition that no admitted
  entry's whole predicate holds. The register names the nearest entries and
  the fact their predicates deny.
- **Field contribution:** the situation is an admitted entry's, and the
  sources add a precondition, a contraindication with its alternative, a near
  miss, a force, an obligation row, a cost or a step. The record names the
  entry and the field.
- **Evidence upgrade:** an admitted entry rests on a survey's reading of a
  source, and this register read the source itself. The record gives the
  primary's locators, its measured costs, its trusted base and its
  counter-cases, so the admission step can replace the "via" rows, and says
  where the primary differs from the survey's reading.
- **Unmapped:** the driver is a quality attribute (scale, performance,
  resilience) or organisation, which has no vocabulary key. It is recorded, as
  the unmapped rows of the three earlier registers were, not admitted.

Most candidates carry more than one type. Formalisms, checkers, proof
techniques, runtime mechanisms and specification patterns are not candidates:
§5.1 names the owner of each. Rows that are classes of computation, local
code or tool matters are screened in §5.2 with a proposed reason.

**Where the obligation goes.** The brief asks each candidate to record where
the checking, coordination or proof obligation goes
(`compositional-reasoning.md` §10). Every record has an **Obligations** field
that says, source by source, which obligation the structure **removes** by
restricting the design, which it **moves** and to whom, and which guarantee it
**drops**. §4 collects these by destination, because the same destinations
recur across catalogues and the admission step writes them into each entry's
obligation table.

**How it is organised.** Candidates are grouped by the entanglement kind they
address, in the catalogue's twelve-key vocabulary (`guide.md` in
`plugins/linkuistics/skills/decomposition-design/references/catalogue/`). A
structure that several catalogues describe is **one candidate** with a row per
source, because the admission step merges by structure, not by catalogue name.
Each candidate says what it adds to which entries, and whether it duplicates,
specialises or conflicts with what those entries already say.

**Where to read.**

- **An overview:** Findings at a glance, then the table at the head of §3.
- **Admitting candidates:** §3 (candidates by kind), with §4.1 to §4.6 for
  where the obligations go and §4.7 to §4.12 for the disagreements.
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
its quality and not the catalogue's reputation. A mechanised proof of a
structure is **T** for that structure's guarantee, and the system built with
it is **R** for its costs. A pattern mined from named open-source systems is
**R** only where the source reports the systems' behaviour; a list of known
uses with no report is **A**.

**Labels.**

- **Inference** marks this register's synthesis: every entanglement-kind
  assignment, every field contribution, every duplicate, specialisation or
  conflict note, every statement that two catalogues describe the same
  structure, and every obligation placement that the register reads from a
  source's mechanism rather than its words. None is a source's claim.
- **Pass reading** marks a reading that a mining pass made and the register
  keeps. It is inference too, made one step earlier.
- **Secondary** marks a field taken from someone other than the catalogue's
  authors. Such a field must be checked against the primary before admission.
- **Agent lens** paragraphs follow the root brief's standing lens.
  **Evidence** there marks documented findings about agents, **Hypothesis**
  an adaptation that needs the trials. Human-era evidence remains evidence.

**Field names.** Each candidate reports the fields its sources support:

- **Sources:** one row per catalogue, as `key: the source's name for the
  structure (locator; access)`.
- **Kinds:** the primary and any secondary entanglement keys, with the reason.
- **Before:** the situation the structure answers, and the conditions the
  sources attach (the schema's Choose-when and typed preconditions).
- **Mechanics:** what is done.
- **After:** the resulting structure and the contract it gives.
- **Obligations:** removed, moved (to whom) or dropped, by source.
- **Costs and limits:** costs, failure modes, counter-cases and when not to
  use it; these feed contraindications, near misses and forces.
- **Alternatives:** the competing structures the sources name, with the
  condition that chooses between them.
- **Contributes to:** the entries and fields the candidate would feed, as
  this register's inference.
- **Empty:** the fields no source supplies. They are data: the admission step
  writes them as new synthesis or leaves them empty.
- **Evidence:** the letter for each source's own support.

**Locators.** Each field cites the source and its locator: a URL, a section,
a table, a claim number, a page or an entry name. Quotations are verbatim from
the saved text of the source. A paraphrase is never in quotation marks.

**Duplicate notes.** Each candidate carries one or more of these notes against
the catalogue's 109 current entries. All are this register's inference:

- **Duplicates `entry`:** the entry already states the point. Merge the new
  sources as evidence; do not add a second entry.
- **Specialises `entry`:** a narrower or sharper form of what the entry
  states, by scale, predicate or mechanism. Admission decides whether it
  becomes a variant, a precondition, a contraindication or an entry.
- **Generalises `entry`:** a wider form of which the entry is a case.
- **Conflicts with `entry`:** a source recommends against the entry's move,
  or the entry's text says something the primary contradicts.
- **New:** no current entry holds the structure.

## Findings at a glance

- **Most of this cluster is already in the catalogue, read at second hand.**
  Twelve admitted entries were seeded from these catalogues through the
  content surveys. This register read the primaries: nine records are
  evidence upgrades, and in none did the primary contradict the entry (§3,
  §8.1).
- **What the primaries add is preconditions, limits and measured costs.**
  Invariant confluence assumes a commutative, associative, idempotent merge and
  known transactions, and proves that a coordination-free implementation
  exists, not that a given one is (CC-11). A CRDT's convergence is not its
  users' intention, and its history cannot always be reclaimed (CC-15). The
  verified library, the transformer and the layered kernel each name a trusted
  base and a counter-case (CC-40 to CC-42).
- **Twenty structures are new to the catalogue.** The strongest are
  backed by a theorem or a formal model: strengthening a global invariant into
  local ones that imply it (CC-05), keeping a visibility invariant by atomic
  publication (CC-06), deciding a join from local information (CC-60), and
  decomposing a system contract into sub-contracts checked once (CC-47). Others
  rest on one source's assertion: tentative operations (CC-16), a consistent
  core (CC-19), epochs and leases (CC-09), accepting now and completing later
  (CC-20), refusing work (CC-36), cancellation regions (CC-62) and scoped
  exception handling (CC-63).
- **Every candidate says where its obligation goes, and the destinations
  recur.** Obligations are removed by restricting the design, moved to a single
  owner, a part proved once, a coordinator, a medium, the caller or a stated
  assumption, or dropped (§4.1). Five candidates move work to callers; nine
  drop a guarantee that a requirement record must name (§4.5, §4.6).
- **Where moved obligations were measured, they were large and the failures
  sat at the boundary.** A verified library cost about two person-months and
  21.8K lines of proof; a verified Raft took 50,000 lines and a second paper;
  a certified kernel took 9.5 person-months. The one independent study found
  the bugs "mostly at the interface of verified and unverified components"
  (§4.3).
- **The choices the structures leave are often unguided.** The split into
  sub-contracts has "no formal guideline", the segmentation of a state space is
  the programmer's, and the follow-up owner of a demoted rule is decided by a
  question whose author's own case ends without an answer (CC-03, CC-05, CC-47).
- **Measured evidence is rare and specific.** One study measures application
  invariants in 67 Rails applications (FERAL); one tests two CRDT
  implementations (KLEP19); one studies bugs in verified systems (FONSECA17);
  the rest are proofs, the builders' own systems or authors' assertions. No
  study compares a design with and without any of these structures (§6).
- **Three vocabulary keys get no primary candidate.** Nothing here is primarily
  `dependency-tangle`, `over-split` or `transition-obstacle` (§6).
- **The sources disagree on four points worth recording.** Whether a shared
  store is a pattern (§4.7); what a saga is, and whether atomic distributed
  workflows are an option (§4.8); who should coordinate and where checks go
  (§4.9); and who owns compensation (§4.10).
- **Licences allow adaptation in six places only:** Evans's reference (CC BY
  4.0), Helland 2007 (CC BY 2.5), CALM (CC BY 4.0), Bloom (CC BY 3.0), the
  service-based repository (MIT) and the unified property-pattern wiki (CC BY-SA
  3.0). Vernon's essays, invariant confluence and Whittaker & Hellerstein forbid
  derivatives; everything else is summarise-only (§1).
- **Three passes broke a rule, each slightly:** one raw curl to an archive's
  availability service, and two stray scratch files outside a pass directory,
  deleted. No identifier was sent and no wall was crossed (§2).
- **Eight rows of the source survey's catalogue list need correcting** (§8.1).

## 1. The catalogues mined, their access and their licences

Keys in brackets are used throughout. §9 gives the full reference for each.
**Wording** says what the admission step may do with a source's text:
*summarise* means summary with citation and short attributed quotation only;
*adaptable* means the stated licence permits adapted wording under its terms.
**Letter** grades the catalogue's own evidence for its entries.

| Key | Catalogue | Priority | Access in this pass | Licence or terms, as stated | Wording | Entries seen | Letter |
|---|---|---|---|---|---|---|---|
| VER | "Effective Aggregate Design", Parts I to III (Vernon 2011) | high | open, read in full; figures are images, captions read | "Creative Commons Attribution-NoDerivs 3.0 Unported License" | summarise: the licence allows no derivatives | 4 rules, 4 reasons to break them, 6 further guidelines, 1 worked example | A |
| IDDD | *Implementing Domain-Driven Design*, chapter 10 (Vernon 2013), **supplement** | supplement | the publisher's sample pages: all of chapter 10; the rest of the book not read | "Copyright © 2013 Pearson Education, Inc. All rights reserved." | summarise | the chapter's additions: 8 records | A |
| DDDR | *Domain-Driven Design Reference* (Evans 2015), **supplement** | supplement | open, the entries mined read in full | "Creative Commons Attribution 4.0 International License" | adaptable, with attribution | 3 entries and 1 compact row | A |
| HEL07 | "Life beyond Distributed Transactions" (Helland, CIDR 2007), **supplement** | supplement | open, read in full; the 2016 Queue version blocked | "Creative Commons License Agreement (http://creativecommons.org/licenses/by/2.5/)" | adaptable, with attribution | 7 records and 1 compact row | A: "asserted and not justified" |
| IC | Coordination avoidance and invariant confluence (Bailis et al., PVLDB 2014, VLDB 2015) | high | open, the arXiv extended version read in full, with its appendices | PVLDB copy: "Creative Commons Attribution- NonCommercial-NoDerivs 3.0 Unported License"; arXiv non-exclusive distribution licence | summarise: no derivatives | 16 table pairs, 4 prose pairs, 13 further records | T for the claims; X for the prototype |
| CALM | "Keeping CALM" (Hellerstein & Alvaro, CACM 2020) | medium | open, the arXiv version read in full | arXiv: CC BY 4.0 | adaptable, with attribution | 18 records | A, restating ANV's theorem |
| ANV | Relational transducers for declarative networking (Ameloot, Neven & Van den Bussche), **supplement** | supplement | open, the 2010 arXiv preprint; the 2013 journal text not read | arXiv non-exclusive distribution licence | summarise | 1 record | T |
| BLOOM | Consistency analysis in Bloom (Alvaro et al., CIDR 2011), **supplement** | supplement | open, read in full | "Creative Commons Attribution License (http://creativecommons.org/licenses/by/3.0/)" | adaptable, with attribution | 1 record | A: two case studies |
| WH19 | Interactive checks for coordination avoidance (Whittaker & Hellerstein, PVLDB 2018), **supplement** | supplement | open, the key sections read | "Creative Commons AttributionNonCommercial-NoDerivatives 4.0 International License" (as extracted) | summarise: no derivatives | 5 rules | T; X for its prototype |
| FERAL | Feral concurrency control (Bailis et al., SIGMOD 2015), **supplement** | supplement | open, the authors' copy; sections 1 to 4 and 7 read, 5 in part | ACM personal-use notice | summarise | evidence only | M: 67 applications |
| CRDT | A comprehensive study of CRDTs (Shapiro et al., INRIA RR-7506, 2011) with the SSS 2011 paper (as RR-7687) | medium | open on HAL, both read in full; the survey's earlier block does not apply to HAL | HAL records state the licence as Autorisation HAL (both records) | summarise | 21 type designs, 17 with their own record; 6 foundation records | T: hand proofs |
| CRDTO | Conflict-free replicated data types, the encyclopedia entry (Preguiça, Baquero & Shapiro 2018), **supplement** | supplement | open, arXiv, read in full | arXiv non-exclusive distribution licence | summarise | 15 records | A |
| GOMES17 | Verifying strong eventual consistency (Gomes et al., OOPSLA 2017), **supplement** | supplement | open, arXiv, read in full; the Isabelle theories not fetched | "© 2017 Copyright held by the owner/author(s)." with ACM's notice | summarise | 3 records | T: mechanised |
| KLEP19 | Interleaving anomalies in collaborative text editors (Kleppmann et al., PaPoC 2019), **supplement** | supplement | open, the author's copy, read in full | ACM notice, author-held copyright | summarise | 2 records | M: tests of two implementations; T for RGA |
| LOCAL19 | Local-first software (Kleppmann et al., Onward! 2019), **supplement** | supplement | open, the author's copy; the findings read | ACM notice, author-held copyright | summarise | 3 findings | R |
| ORSET12 | An optimized conflict-free replicated set (Bieniusa et al., RR-8083, 2012), **supplement** | supplement | open, arXiv | arXiv record; no Creative Commons statement seen | summarise | 2 records | T |
| POSD | *Patterns of Distributed Systems* (Joshi 2023) | medium | summaries: the site's pattern summaries, the publisher's sample (chapter 1, chapter 2 pp. 13 to 33, the index), three podcast transcripts | site: "© Martin Fowler"; book: "Copyright © 2024 Pearson Education, Inc. All rights reserved." | summarise | 30, all summary only | A, with known uses from the index |
| WFCP | Workflow control-flow patterns, revised (Russell et al., BPM-06-22, 2006) | medium | open, the report and all 43 pages read | none; site footer "© Workflow Patterns Initiative" | summarise | 43: 36 full, 7 compact | T: coloured Petri net models; A: product ratings |
| WFDP | Workflow data patterns (Russell et al. 2004, 2005) | medium | open, the report and all 40 pages | none found | summarise | 40: 26 full, 14 compact | A: product survey |
| WFRP | Workflow resource patterns (Russell et al. 2004) | medium | open | none found | summarise | 43: 16 full, 27 compact | A |
| WFEX | Workflow exception handling patterns (Russell et al., BPM-06-04 and CAiSE 2006) | medium | open, both papers and the site | none found | summarise | 135 conceivable strategies, 107 applications listed; 12 component records | A |
| WFCTX | "Workflow Patterns Put Into Context" (van der Aalst & ter Hofstede), **supplement** | supplement | open, the author's manuscript | none found | summarise | evidence only | M, second-hand: project studies and process mining |
| OPL | Our Pattern Language (Keutzer, Mattson et al., about 2010) | medium to low | open; pages range from full texts to stubs; one page carries injected spam | none; theme footer "© 2026 Our Pattern Language" | summarise | 59 names: 32 full, 27 compact | A |
| PPP | *Patterns for Parallel Programming* (Mattson, Sanders & Massingill 2004) | medium to low | summaries: the authors' site, the publisher's preview, and the pre-book PLoP papers 1999 to 2003 in full; no book chapter read | PLoP: "Permission is granted to copy for the PLoP 2000 conference. All other rights reserved." (each year alike) | summarise | 19 patterns: 14 full, 5 compact | A |
| SPP | *Structured Parallel Programming* (McCool, Robison & Reinders 2012) | low | summaries: McCool 2010 (HotPar), Pro TBB chapters 8 and 16 (open access), the table of contents; no book chapter read | Pro TBB: "Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International License" | summarise | 33 names verified: 15 full, 18 compact | A; X for one speedup comparison |
| VIGOR | Verified-library split (VigNAT, SIGCOMM 2017; Vigor, SOSP 2019) | medium | open, the authors' copies, read in full | ACM personal-use notice | summarise | 6 full, 6 compact | T: mechanised; R: five functions |
| VERDI | Verified system transformers (Verdi, PLDI 2015; Raft, CPP 2016) | medium | open, the authors' copies, read in full | ACM notice (PLDI); none found (CPP) | summarise | 7 full, 10 compact | T: Coq; R |
| CERTIKOS | Certified abstraction layers (POPL 2015; OSDI 2016) | medium | open, read in full | ACM notice (POPL); USENIX open access (OSDI) | summarise | 10 full, 5 compact | T: Coq; R |
| RUSHBY | Separation kernel (Rushby 1981) and partitioning (Rushby 1999), the latter a **supplement** | medium | open, the author's copies, read in full | none found | summarise | 9 | A |
| GT00 | Protocol independence through disjoint encryption (Guttman & Thayer 2000) | low | open, the author's copy; the MITRE copy blocked | none found | summarise | 2 | T |
| DOR15 | Leaf-level specification (Dordowsky, F-IDE 2015) | low | open, arXiv, read in full | arXiv non-exclusive distribution licence | summarise | 3 | R: one case |
| FONSECA17 | An empirical study on the correctness of formally verified distributed systems (Fonseca et al., EuroSys 2017), **supplement** | supplement | open, the author's copy | "© 2017 Copyright held by the owner/author(s)." | summarise | evidence only | M |
| CSD | *Contracts for System Design* (Benveniste et al. 2018) and INRIA RR-8147 (2012) | medium | open: the authors' copy of the monograph and the report on HAL; the method chapters and meta-theory read in full, chapters 6, 8 and 9 in part | report: HAL licence Autorisation HAL; monograph: author copyright line, no licence | summarise | 30 records | T; R second-hand |
| PSP | Property specification patterns (Dwyer, Avrunin & Corbett 1998, 1999) | medium | the site and its survey data read in full; both papers blocked (ACM, 403) | none found | summarise | 9 patterns, scopes, notes, survey data | A; M for the survey data |
| PSPU | Unified property specification catalogue (Autili et al. 2015), **supplement** | supplement | the authors' wiki; the paper not read | "Creative Commons Attribution-ShareAlike 3.0 License" (wiki footer) | adaptable, share-alike | 17 entries, 8 compact rows | A |
| MIO | Microservice data and communication patterns (Richardson, microservices.io), **handed forward** | handed forward | open, every page read in full, with the author's posts and his QCon SF 2022 talk (InfoQ transcript, held from `catalogue-forces`); slides and videos not read | "Copyright © 2026 Chris Richardson • All rights reserved" | summarise | 16 full, 1 compact, 4 article records | A |
| SAHP | *Software Architecture: The Hard Parts*, chapters 9 to 13 (Ford, Richards, Sadalage & Dehghani 2021), **handed forward** | handed forward | the table of contents, chapter 1 glossary, the authors' workbook slides, talks and lesson abstracts; no chapter text; per-entry glosses **secondary** | "All rights reserved." | summarise | 26 from the contents | A |
| PCW | "The Modular Structure of Complex Systems" (Parnas, Clements & Weiss, ICSE 1984 edition), **handed forward** | handed forward | held text, read in full | IEEE copyright line | summarise | 10 | A: one redesign, not yet running |
| WB | Control styles and role stereotypes (Wirfs-Brock 1992 to 2006), **handed forward** | handed forward | held texts: the author's articles and tutorial notes; the book not read | "Wirfs-Brock Associates encourages use of these resources for personal enrichment." | summarise | 15: 8 full, 7 compact | A |
| RI | *Release It!* stability patterns (Nygard 2007, 2018), **handed forward** | handed forward | held texts: the publisher's first-edition extracts, the author's slides, blog and an interview; no second-edition chapter 5 text | "No part of this publication may be reproduced" | summarise | 12 patterns: 8 full, 4 names | R |
| NERI | Refactorings for microservice smells (Neri et al. 2019/20), **handed forward** | handed forward | held text, the preprint in full | arXiv; data repository "GPL-3.0 license" | summarise | 13 refactorings: 10 full, 3 compact | A: a review of 41 studies |
| SBA | Service-based antipattern repository (Bogner et al. 2019), **handed forward** | handed forward | held text, the entry files in full | "MIT License" | adaptable for the repository's own wording | 15 of 36: 3 full, 12 compact | A |
| GRASP | Controller (Larman, *Applying UML and Patterns*, 2nd edition, sample chapter), **handed forward** | handed forward | held text | book copyright | summarise | 3 compact rows | A |
| TARPIT | *Out of the Tar Pit* (Moseley & Marks 2006), **handed forward** | handed forward | held text | freely distributed by the authors | summarise | 1 compact row | A |
| AP | *AntiPatterns*, The Blob (Brown et al. 1998), **handed forward** | handed forward | held text: the authors' briefing slides | "All rights reserved." | summarise | 1 compact row | A |

**Wording by candidate.** A candidate's text may be adapted only where it
comes from an adaptable source, under that source's terms; everything else in
it is summarise-only. *Inference* from the table above:

| Candidate | Parts that may be adapted, and the terms |
|---|---|
| CC-01, CC-02, CC-03, CC-30 | DDDR's entry text (CC BY 4.0) and HEL07's text (CC BY 2.5), with attribution. VER and IDDD are summarise-only |
| CC-11, CC-12, CC-14 | CALM's text (CC BY 4.0) and BLOOM's (CC BY 3.0), with attribution. IC and WH19 forbid derivatives |
| CC-16 | HEL07 (CC BY 2.5) |
| CC-17 | SBA's own wording (MIT); not where it restates *SOA Patterns* |
| CC-49 | PSPU's wiki text (CC BY-SA 3.0, share-alike), for the pattern entries it adds |
| All other candidates and source rows | summarise-only |

**Not a catalogue of its own:** the author lessons and podcasts behind SAHP,
the transcripts behind POSD, Lebrero's and Milanović's notes (secondary for
SAHP), and the third-party detector and anomaly studies cited inside FERAL and
FONSECA17 are carried inside the rows that cite them.

## 2. Coverage map

**Searched.** Every catalogue in `strategy-catalogues-a.md` §11.3 and §11.8, in
priority order, and the items the three earlier mining registers handed to this
cluster, through ten delegated passes run in parallel. Nine mined from the web:
Vernon with Evans's reference and Helland; invariant confluence with CALM;
CRDTs; *Patterns of Distributed Systems*; the workflow patterns; the
parallel-programming pattern languages; the verified-system structures;
contract theory with the property specification patterns; and Richardson's
patterns with *The Hard Parts*. One had no web access: it extracted the data
banker, Wirfs-Brock's control styles, Nygard's stability patterns, Neri et
al.'s refactorings and the service-based repository's coordination entries
from the texts the earlier leaves had saved. Each pass saved the text it
relied on and accounted for every entry its catalogue lists, in a full record
or a compact row.

**Both high-priority catalogues were mined in full.** Vernon's three essays and
the invariant-confluence paper, with its appendix of claims, were read
end to end.

**Stopping point for the medium and low rows.**

- **CALM, CRDTs, the verified-system structures, contract theory:** read in
  full in the authors' own copies, except chapters 6, 8 and 9 of the contracts
  monograph, read in part.
- ***Patterns of Distributed Systems*:** the 30 web summaries, the publisher's
  sample (chapter 1, half of chapter 2, the index) and three podcast
  transcripts. No pattern chapter is open; every record is summary only, and
  its known uses come from the index.
- **Workflow patterns:** all four catalogues read in full on the initiative's
  site and in its reports. The consolidated 2016 book was not read.
- **Parallel-programming patterns:** OPL's site in full; PPP through the
  authors' pre-book conference papers, which hold full texts of most patterns,
  and no book chapter; SPP through two of its authors' open texts, and no book
  chapter. Their low priority shows in how little they add as moves (CC-U3).
- **Property specification patterns:** the site and the survey data in full;
  both papers were blocked, so the paper's coverage figures are unverified.
- **Disjoint encryption and leaf-level specification:** read in full.

**Supplements added because the primaries point to them.**

- Evans's reference and Helland 2007 beside Vernon, who builds on both.
- Ameloot et al., Bloom, Whittaker & Hellerstein and the Feral study beside
  invariant confluence and CALM: the formal theorem, the placement of
  coordination, the checker, and measured evidence.
- The 2018 overview, Gomes et al., the interleaving paper, local-first software
  and the optimised set beside the CRDT report: the proofs, a limit, a
  first-hand report and the metadata bound.
- *Implementing Domain-Driven Design* chapter 10, which the publisher posts in
  full.
- The 1999 partitioning report beside Rushby 1981, Fonseca et al. beside Verdi,
  the unified catalogue beside Dwyer's patterns, and "Workflow Patterns Put Into
  Context" beside the workflow catalogues.

**Deliberately left out.**

- The other clusters of §11 belong to the sibling mining leaves. Where a
  catalogue here carried contract-evolution or transition material, §8.2 hands
  it forward.
- Items the earlier registers already disposed of were not re-mined as
  candidates: the data banker (`catalogue-forces` CF-21), the circuit breaker
  and handshake (`catalogue-smells` CS-81), Neri et al.'s three remedies for a
  shared store (CS-20). Their records here add primaries and are typed
  accordingly.
- The computational patterns of OPL, the serial patterns of SPP and PPP's
  implementation mechanisms were listed and screened (§5.2).

**How the passes worked, and where they broke or came close to the rules.**
The root brief's pass rules bound every pass: no personal identifier to any
service, no browser, no spoofed or browser user-agent, no re-request of a
walled page, incremental registers, and no jj command while passes ran. The
fetch helper used curl's own user-agent. Three passes report a breach, each
small:

- **A raw request outside the helper.** The *Patterns of Distributed Systems*
  pass ran one curl command itself, to ask the Internet Archive's availability
  service whether a page was archived, with curl's default user-agent, no added
  header and no identifier. That breaks the letter of the rule against running
  raw curl. The archived pages it hoped to read then timed out; nothing from
  them is used.
- **Files outside the pass directory.** The workflow pass and the contracts
  pass each wrote one scratch file in `/tmp` by mistake; both were deleted, one
  of them empty. Neither held anything but extracted page text.

The close calls:

- **A timeout retried.** The contracts pass, after the helper timed out on an
  archived page, tried it once over https and once with WebFetch. A timeout is
  not a wall, but it is close to a repeated request.
- **A guessed address.** The same pass guessed one DOI; the request was
  blocked.
- **Archived copies of the author's own pages.** The *Patterns of Distributed
  Systems* pass treated Internet Archive copies of the author's former pages as
  author-posted copies and tried to fetch them; both attempts failed.
- **Publisher previews.** Two passes used a distributor's preview of a book
  (pageplace.de) as publisher-authorised, as `catalogue-forces` did.
- **Authors' slides held by others.** One OPL page adapting PPP is by authors
  other than the book's three; its fields are marked secondary.

**Provenance judgements.**

- ***The Hard Parts* glosses are secondary.** The book's chapters 9 to 13 are
  not open. Each technique, eventual-consistency pattern and saga is named in
  the publisher's contents, and the authors' own slides and talks describe some
  of them; per-entry glosses otherwise come from two readers' notes, marked
  secondary, never quoted as the authors' words. The saga ratings table is one
  reader's transcription.
- **Index-derived known uses.** *Patterns of Distributed Systems* known uses
  come from the book's open index, which shows that a system is discussed in a
  chapter, not what is said of it.
- **Podcast transcripts.** Three transcripts of Joshi's interviews are
  machine-made and contain errors ("HCD" for etcd); they are the author's words
  but not edited text, and are marked where used.
- **Unauthorised copies.** Searches surfaced copies of *Implementing
  Domain-Driven Design*, *Patterns of Distributed Systems*, *Patterns for
  Parallel Programming*, *Structured Parallel Programming*, *The Hard Parts* and
  the Dwyer papers. None was opened.

**Quotation check.** A script matched every quotation of twelve characters or
more in this register against the passes' saved source texts and the
repository's catalogue files. It listed the files behind each quotation, and
each quotation whose files belonged to a catalogue other than the key beside it
was read by hand. §2.1 reports the result. The saved texts are the passes'
working copies, not part of the repository; the locators in each record point
to the published sources.

### 2.1 Result of the quotation check

- **Text.** The register holds 603 quotations of twelve characters or more.
  All match a saved text or a repository file.
  - 597 match exactly, after quotation marks, ligatures, dashes and white space
    are normalised.
  - 3 match once a hyphen at a line end is rejoined.
  - 3 match on letters and digits only: slide lines and PDF extractions that
    drop or split characters.
  - No gapped match was needed.
- **Controls.** 68 control strings were run through the same check: 66
  quotations with one word changed, among them all six that did not match
  exactly, and two invented sentences. None matched.
- **Attribution.** For each quotation the script listed the files that hold it
  and compared them with the source key nearest before it. It set 147 aside for
  reading: 17 whose files were not the key's source, and 130 with no key in the
  same paragraph or table cell. Read by hand, none was misattributed. The 17
  were quotations of a catalogue entry with the entry named beside them,
  licence lines, sentences that two keys share (CALM's text in the row headed
  "CALM; ANV", the CRDT report quoted inside a row for its companion set), a
  supplement quoted inside its parent's record (LOCAL19 inside CC-15, where the key CRDT precedes it),
  and four of Richardson's sentences from his QCon talk transcript, which this
  register holds under MIO. The 130 sat in records whose Sources line names
  the source their files belong to, or in §1 and §8.1, where they quote the
  source survey's rows.
- **Limits.** The check shows that the words are in a saved file of the named
  source. It does not check a locator (section, table or page), which is each
  pass's reading, and it does not check a paraphrase. Fields marked secondary
  were not checked against a primary, because none was read.

## 3. Candidates by entanglement kind

Each candidate is filed under its **primary** kind: the kind whose
classification sentence ("changing/checking X requires Y because of Z") the
situation most directly fits. Secondary kinds follow in the record. Every kind
assignment is this register's inference; the sources use their own vocabulary.
The identifiers (CC-nn) are this register's, for the admission step's
disposition table; they are not proposed entry slugs, and they were given by
kind as the drafting went, so they are not in order.

No candidate has `dependency-tangle`, `over-split` or `transition-obstacle` as
its primary kind. Three carry them as secondary kinds: CC-02 (a reference as
the path to another unit's state), CC-04's merge branch (over-split) and CC-48
(a new part fitted around existing ones). The silence is recorded in §6.

A source row reads `key: the source's name for the structure (locator;
access)`. Access is **full** (the entry's text was read), **summary** (an open
summary, slide, index or table only), **name** (the name only) or
**secondary** (someone else's description).

**All candidates.** The type, the primary kind and the note against the
catalogue; the records below carry the reasons.

| ID | Candidate | Type | Primary kind | Against the catalogue |
|---|---|---|---|---|
| CC-01 | One consistency unit around the true invariants, changed one unit per transaction | Evidence upgrade; field contributions | `split-invariant` | Duplicates `one-consistency-unit-per-invariant` and `shrink-a-unit-to-its-true-invariants`; adds four contraindications |
| CC-02 | Reference other units by identity, resolved before the operation | Field contributions | `split-invariant` | Duplicates `hold-an-identity-and-resolve-it-explicitly` |
| CC-03 | Hand a cross-unit rule to a follow-up owner, decided by whose job it is | New entry, or a branch | `split-invariant` | New; or the content of `shrink-a-unit-to-its-true-invariants`' cross-owner policy |
| CC-04 | Give jointly written stored data one owner, choosing among split, new owner, delegate and merge | Field contributions | `split-invariant` | Duplicates `single-writer`, `one-consistency-unit-per-invariant` and `catalogue-smells` CS-20 |
| CC-05 | Strengthen a cross-owner invariant into local invariants that imply it | New entry | `split-invariant` | New; generalises `split-a-numeric-bound-into-shares` |
| CC-06 | Keep a visibility invariant by publishing related writes atomically | New entry | `split-invariant` | New |
| CC-07 | Keep a read-only replica of another owner's data where it is needed | New entry | `split-invariant` | New; inverse of `link-to-related-data-instead-of-embedding-it` |
| CC-08 | Classify each shared datum by its access discipline | New entry (process), or a chooser | `split-invariant` | New; points to four admitted entries |
| CC-09 | Fence a role's holder by epoch, and hold the role by lease | New entry | `split-invariant` | New |
| CC-10 | One decision point for replicated or concurrently written state | Field contributions | `split-invariant` | Duplicates `single-writer` |
| CC-66 | Pass data across a task boundary by value or locked reference | Field contributions | `split-invariant` | Specialises `stop-exposing-a-mutable-representation`; feeds CC-08 |
| CC-11 | Coordinate only the non-confluent pairs: the primary read | Evidence upgrade; field contributions | `step-coordination` | Duplicates `coordinate-only-the-non-confluent-pairs` |
| CC-12 | Restate an operation so that its pair becomes confluent | Field contributions | `step-coordination` | Specialises `weaken-an-over-specified-promise` and `decompose-a-compound-operation` |
| CC-13 | Confine the one non-confluent step of a transaction to its owner at commit | New entry, or a variant | `step-coordination` | Specialises `accumulate-then-coordinate-once` |
| CC-14 | Accumulate, then coordinate at points of order pushed late or localised; mark, then reclaim | Evidence upgrade; field contributions | `step-coordination` | Duplicates `accumulate-then-coordinate-once` |
| CC-15 | Use a convergent replicated data type: the primary read | Evidence upgrade; field contributions | `step-coordination` | Duplicates `use-a-convergent-replicated-data-type` |
| CC-19 | Confine agreement to a small consistent core | New entry | `step-coordination` | New |
| CC-20 | Accept the request now and complete the operation asynchronously | New entry, on a requirement branch | `step-coordination` | New |
| CC-21 | Make shared updates visible only at phase boundaries | New entry, or unmapped | `step-coordination` | New, or CC-U3 |
| CC-16 | Agree across owners by tentative operations, later confirmed or cancelled | New entry | `requirement-coupling` | New; alternative to `run-local-transactions-with-compensations` |
| CC-17 | Run local transactions with compensations: the primary reads | Field contributions | `requirement-coupling` | Duplicates `run-local-transactions-with-compensations`; adds the first named countermeasure |
| CC-18 | Keep the coordination: what the sources add | Field contributions | `requirement-coupling` | Duplicates `keep-the-coordination` |
| CC-25 | Decide who coordinates a flow | Field contributions | `implicit-composition` | Duplicates `orchestrate-the-flow` and `insert-an-intermediary` |
| CC-26 | Put a medium between parties that should not know each other | Field contributions | `implicit-composition` | Duplicates `insert-an-intermediary` |
| CC-60 | Let a join decide from local information | New entry | `implicit-composition` | New |
| CC-61 | State what a partial join does with late branches | New entry (thin), or a field of CC-60 | `implicit-composition` | New |
| CC-64 | Resolve a choice by a race the environment decides, and say who buffers signals | Field contributions | `implicit-composition` | Specialises `insert-an-intermediary` and `turn-a-race-into-a-domain-process` |
| CC-35 | Bound the wait on a remote call: what the stability patterns add | Evidence; field contributions | `missing-decision` | Duplicates `state-a-failure-rule-for-a-remote-call` |
| CC-36 | Let the provider refuse work it cannot take on | New entry | `missing-decision` | New; composes with `state-a-failure-rule-for-a-remote-call` |
| CC-37 | Give each consumer its own share of a shared resource (bulkheads) | Field contribution, or unmapped | `missing-decision` | Specialises `partition-components-under-one-separation-mechanism`, or CC-U2 |
| CC-62 | Declare a cancellation region and whether its cancellation is guaranteed | New entry | `missing-decision` | New |
| CC-63 | Bind exception handling to nested scopes, the most specific winning | New entry | `missing-decision` | New; generalises `state-a-failure-rule-for-a-remote-call` in part |
| CC-30 | Deduplicate at the receiver | Field contributions | `caller-obligation` | Duplicates `put-distribution-in-the-interface`; conflicts in part with `make-updates-commute` |
| CC-31 | Check requests at the edge of a trust region | Field contributions | `caller-obligation` | Specialises `carry-the-guarantee-in-the-value` and `assign-obligation-to-its-authority` |
| CC-40 | Keep state and iteration in a verified library: the primary read | Evidence upgrade; field contributions | `joint-verification` | Duplicates `keep-state-and-iteration-in-a-verified-library` |
| CC-41 | Separate fault tolerance from application behaviour: the primary read | Evidence upgrade | `joint-verification` | Duplicates `separate-fault-tolerance-from-application-behaviour` |
| CC-42 | Verify in thin layers: the primary read, and one layer rule | Evidence upgrade; field contributions | `joint-verification` | Duplicates `verify-in-thin-layers-one-state-view-each` |
| CC-44 | Partition under one separation mechanism: the primary read | Evidence upgrade | `joint-verification` | Duplicates `partition-components-under-one-separation-mechanism` |
| CC-45 | Keep protocol message forms disjoint: the primary read | Evidence upgrade | `joint-verification` | Duplicates `keep-protocol-message-forms-disjoint` |
| CC-46 | Put algorithmic complexity in leaf functions with contracts | New entry (thin) | `joint-verification` | New; a contraindication of `state-pre-and-postconditions` |
| CC-47 | Decompose a system contract into compatible sub-contracts, checked once | New entry | `joint-verification` | New |
| CC-48 | Derive the missing part's contract by quotient | New entry (thin) | `joint-verification` | New; or a variant of CC-47 |
| CC-49 | State environment assumptions: what contract theory adds | Field contributions | `joint-verification` | Duplicates `state-environment-assumptions` and `restate-a-requirement-in-observable-terms` |
| CC-50 | Keep each parallel composition equivalent to one serial order | New entry | `joint-verification` | New |
| CC-55 | Give a shared rule or value a module of its own | Field contributions | `shared-decision` | Duplicates `hide-a-changeable-decision` |
| CC-58 | Restrict the paths between a controller and what it controls | Field contribution | `logic-effects` | Specialises `purposeful-ports` |
| CC-U1 | Partitioning, placement and scaling | Unmapped | unmapped | As `catalogue-forces` CF-U1 |
| CC-U2 | Resilience and runtime protection | Unmapped | unmapped | As `catalogue-smells` CS-U2 |
| CC-U3 | Parallel speed-up strategies | Unmapped | unmapped | Proposed unmapped |
| CC-U4 | Organisation and resources | Unmapped | unmapped | As `catalogue-smells` CS-U3 |

**Record form.** Each record opens with its note against the catalogue, then
gives the fields of the Scope section in a fixed order. Records typed evidence
upgrade or field contributions give only the fields that add to the entry,
marked "(additions)". **Evidence** closes each record with the letter for each
source's own support.

### 3.1 `split-invariant`

#### CC-01 One consistency unit around the true invariants, changed one unit per transaction

**Evidence upgrade and field contributions for
`one-consistency-unit-per-invariant` and `shrink-a-unit-to-its-true-invariants`**,
which cite Vernon 2011 through DM C30 to C32 and already use his Scrum example
for their near misses. The mining adds the primary's locators, the rule that a
transaction changes one unit, the four stated reasons to break the rules (none
of which either entry records as a contraindication), one practitioner figure,
and Helland's account of why co-location fails silently.

- **Sources.**
  - VER: "Rule: Model True Invariants In Consistency Boundaries", "Rule: Design
    Small Aggregates", the one-instance-per-transaction rule and "Reasons To
    Break the Rules" (Parts I and II; full).
  - IDDD: chapter 10, the same rules near-verbatim, with "Optimistic
    Concurrency" and "Favor Value Object Parts" (publisher sample pages; full
    for the chapter).
  - DDDR: Aggregates (p. 16; full).
  - HEL07: the entity as the scope of serializability (§1, §2; full).
- **Kinds.** `split-invariant`; `over-split` where a unit is drawn too small to
  hold a true invariant.
- **Before.**
  - VER: "When trying to discover the aggregates in a bounded context, we must
    understand the model's true invariants. Only with that knowledge can we
    determine which objects should be clustered into a given aggregate."
  - VER, on what an invariant is here: "An invariant is a business rule that
    must always be consistent." and "When discussing invariants, we are
    referring to transactional consistency."
  - VER, the failing before-state: "the large cluster aggregate was designed
    with false invariants in mind, not real business rules."
  - DDDR: "It is difficult to guarantee the consistency of changes to objects
    in a model with complex associations."
- **Mechanics.**
  - VER: draw one boundary around exactly the attributes a true rule relates;
    "limit the aggregate to just the root entity and a minimal number of
    attributes and/or value-typed properties." The necessary ones are "those
    that must be consistent with others, even if domain experts don't specify
    them as rules."
  - VER: one unit per transaction: "a properly designed bounded context
    modifies only one aggregate instance per transaction in all cases."
  - DDDR: "Choose one entity to be the root of each aggregate, and allow
    external objects to hold references to the root only".
  - IDDD: make every invariant-relevant change touch the version the
    persistence mechanism checks: "Sometimes the only way to protect an
    invariant is to modify the Root version."
- **After.**
  - VER: "A properly designed aggregate is one that can be modified in any way
    required by the business with its invariants completely consistent within a
    single transaction."
  - DDDR: "Use the same aggregate boundaries to govern transactions and
    distribution." and "Keep an aggregate together on one server."
  - HEL07: "Each entity is defined as a collection of data with a unique key
    known to live within a single scope of serializability."
- **Obligations.**
  - *Moved* to the unit: every true invariant over its state, discharged at
    commit. VER: "When the transaction commits, everything inside one boundary
    must be consistent."
  - *Removed* from every transaction: cross-unit atomicity, by the
    one-unit-per-transaction restriction. VER moves the matching obligation
    onto the user interface: "it implies that the user interface should
    concentrate each request to execute a single command on just one aggregate
    instance."
  - *Moved* out of the boundary: every rule that is not a true invariant, to
    eventual consistency (CC-03).
  - *Moved* to the persistence mechanism: conflict detection, by version check
    at commit (IDDD, VER).
  - *Dropped*, by HEL07, across units: "Atomic Transactions Cannot Span
    Entities".
- **Costs and limits.**
  - VER names failure in both directions: "We could fall into the trap of
    designing for compositional convenience and make them too large. At the
    other end of the spectrum we could strip all aggregates bare, and as a
    result fail to protect true invariants."
  - VER, on what splitting costs: "weakening the invariant's consistency since
    the status can't be consistent by transaction."
  - HEL07, a failure the move can hide: "A simple test-case which counts on
    atomicity with a neighbor in a key-range partitioning will very likely
    experience that atomicity during the test deployment. Only later when
    redeployment moves the entities across different scopes of serializability
    will the latent bug emerge".
  - IDDD, a cost of the persistence form: "When modifying the Root becomes very
    difficult and costly, it could be a strong indication that we need to break
    down our Aggregates to just a Root Entity, containing only simple
    attributes and Value-typed properties."
- **Alternatives: the reasons to break the rules.** VER gives four, each with
  its condition. *Inference:* each is a contraindication for the
  one-unit-per-transaction rule, with its alternative, that neither entry
  records.
  - User-interface batches: "if creating a batch of aggregate instances all at
    once is semantically no different than creating one at a time repeatedly,
    it represents one reason to break the rule of thumb with impunity."
  - No out-of-band mechanism: "Eventual consistency requires the use of some
    kind of out-of-band processing capability, such as messaging, timers, or
    background threads. What if the project you are working on has no
    provision for any such mechanism?" The stated mitigation is user-aggregate
    affinity: "Ensuring user-aggregate affinity makes the decision to alter
    multiple aggregate instances in a single transaction more sound since it
    tends to prevent the violation of invariants and transactional
    collisions."
  - An imposed global transaction (IDDD's wording): "the need to strictly
    adhere to the use of global, two-phase commit transactions." This is
    `keep-the-coordination` imposed from outside (CC-18).
  - Query performance, which breaks the identity rule instead (CC-02).
- **Contributes to.** *Inference.*
  - `one-consistency-unit-per-invariant`: the one-unit-per-transaction rule as
    an Application step; HEL07's latent co-location bug as a failure mode in
    Check and recovery; DDDR's rule that the same boundaries govern
    transactions and distribution as a force.
  - `shrink-a-unit-to-its-true-invariants`: VER's failure in both directions as
    a force; the four reasons to break as contraindications of the split.
  - Both: VER's diagnostic as a signal: "If you are modifying multiple
    instances in a single transaction, it may be a strong indication that your
    consistency boundaries are wrong."
- **Empty.** No source measures the effect of resizing a unit. No source gives
  a test for a true invariant beyond "must always be consistent" and the
  whose-job question (CC-03).
- **Evidence.** A for VER, IDDD and DDDR: the author's consulting experience,
  a fictional worked example and reviewers' readings; VER reports one
  practitioner's figure second-hand: "Niclas [Hedhman] reported that his team
  was able to design approximately 70% of all aggregates with just a root
  entity containing some value-typed properties." A for HEL07, which says of
  its premises: "We simply assume these are true based on experience."

#### CC-02 Reference other units by identity, and resolve them before the operation

**Duplicates `hold-an-identity-and-resolve-it-explicitly`**, whose predicate
("no invariant needs both units' state in one operation; a coordinator outside
the invariant owner can resolve the identity") is VER's rule and its model
navigation section. The mining adds the stated exception, a disagreement
between Vernon and Evans's reference, and HEL07's reason for the rule at
scale.

- **Sources.**
  - VER: "Rule: Reference Other Aggregates By Identity" and "Model Navigation"
    (Part II; full).
  - IDDD: "Avoid Dependency Injection" and the double-dispatch addition to
    model navigation (chapter 10; full).
  - DDDR: Aggregates, the root-reference rule (p. 16; full).
  - HEL07: uniquely keyed entities and messages addressed to keys (§1 to §3;
    full).
- **Kinds.** `split-invariant`; `dependency-tangle` where the reference is how
  a unit reaches another's state.
- **Before.** VER: "If you don't hold any reference, you can't modify another
  aggregate." and "Prefer references to external aggregates only by their
  globally unique identity, not by holding a direct object reference".
- **Mechanics.** Hold the identity value; an application service looks the
  other unit up and passes it in. VER: "Use a repository or domain service to
  look up dependent objects ahead of invoking the aggregate behavior." IDDD
  adds a variant for complex resolution: "passing a Domain Service into an
  Aggregate command method can be the best way to go. The Aggregate can then
  double-dispatch to the Domain Service to resolve references."
- **After.** VER: "Aggregates with inferred object references are thus
  automatically smaller because references are never eagerly loaded." and
  "their persistent state can be moved around to reach large scale."
- **Obligations.**
  - *Removed:* modification of another unit through a reference.
  - *Moved* to the application service: lookup and wiring. IDDD: "Dependency
    injection of a Repository or Domain Service into an Aggregate should
    generally be viewed as harmful."
  - *Moved* to the scale-aware layer: placement. HEL07: "It falls on the
    scale-aware part of the application to correlate the entity-key to the
    location of the entity."
  - *Kept* by discipline: one unit per transaction. VER: "referencing multiple
    aggregates in one request does not give license to cause modification on
    two or more of them."
- **Costs and limits.** VER: "Limiting a model to using reference only by
  identity could make it more difficult to serve clients that assemble and
  render user interface views."
- **Alternatives.** VER's fourth reason to break the rules: "There may be times
  when it's best to hold direct object references to other aggregates. This
  could be used to ease repository query performance issues." For view
  assembly: "it may be worth considering the use of CQRS" (VER); IDDD adds
  theta joins.
- **Contributes to.** *Inference.* `hold-an-identity-and-resolve-it-explicitly`:
  the query-performance exception as a contraindication with its alternatives
  (CQRS, a lazily loaded reference kept to reads); HEL07 as the source of the
  rule at scale; IDDD's double dispatch as an Application variant.
- **Conflicts.** DDDR allows "external objects to hold references to the root"
  without saying object or identity; VER narrows this to identity. The
  admission step can record both as one rule at two strengths.
- **Empty.** No measured cost of the added lookups.
- **Evidence.** A for VER, IDDD, DDDR and HEL07.

#### CC-03 Hand a cross-unit rule to a follow-up owner, decided by whose job it is

**New, or a branch of `shrink-a-unit-to-its-true-invariants`.** That entry
requires that "every demoted rule receives a stated cross-owner policy" and
says no more about which policy or who runs it. VER states both: the
mechanism (an event, a subscriber in its own transaction, retries, then
compensation or a person) and a test for whether a rule should be demoted at
all. A search of every entry for the test's wording found nothing ("whose
job", no hit). *Inference:* the move is the assignment of a cross-unit rule
to the party whose job keeping it is, with a stated delay and a stated end
state on failure.

- **Sources.**
  - VER: "Rule: Use Eventual Consistency Outside the Boundary" and "Ask Whose
    Job It Is" (Part II; Part III "Is It the Team Member's Job?"; full).
  - IDDD: the capped exponential back-off footnote (chapter 10; full).
  - DDDR: Aggregates and Domain Events (pp. 13, 16; full).
  - HEL07: transactional enqueue (§3; full).
- **Kinds.** `split-invariant`; `step-coordination`, because the follow-up
  imposes an order between the two units' changes.
- **Before.** VER: "if executing a command on one aggregate instance requires
  that additional business rules execute on one or more other aggregates, use
  eventual consistency." The precondition is the domain's tolerance: "Ask the
  domain experts if they could tolerate some time delay between the
  modification of one instance and the others involved."
- **Mechanics.**
  - VER, the test: "When examining the use case (or story), ask whether it's
    the job of the user executing the use case to make the data consistent. If
    it is, try to make it transactionally consistent, but only by adhering to
    the other rules of aggregate. If it is another user's job, or the job of
    the system, allow it to be eventually consistent."
  - VER, the mechanism: "An aggregate command method publishes a domain event
    that is in time delivered to one or more asynchronous subscribers" and
    "Each of the subscribers executes in a separate transaction, obeying the
    rule of aggregate to modify just one instance per transaction."
  - HEL07, the publish step: "transactional enqueuing of messages is de
    rigueur." VER does not state it (pass reading; IDDD chapter 8, unread, may).
  - IDDD, retry pacing: "Rather than defaulting to a retry every N fixed number
    of seconds, exponentially back off on retries while capping waits with an
    upper limit."
- **After.** The other units become consistent within a delay the domain
  accepts; the rule can be retried "until consistency is achieved, or until a
  retry limit is reached" (IDDD's sentence; the same in VER).
- **Obligations.**
  - *Moved* from the transaction to four parties (VER): the publishing unit,
    the messaging mechanism, the subscriber that runs the follow-up, and on
    final failure a person or a compensation: "If complete failure occurs it
    may be necessary to compensate, or at a minimum to report the failure for
    pending intervention."
  - *Dropped:* immediacy of the cross-unit rule.
  - *Removed* entirely in one of VER's cases: if a person closes the item by
    hand, "this certainly changes the game, indicating that neither
    transactional nor eventual consistency is necessary."
- **Costs and limits.**
  - VER, infrastructure: "Eventual consistency requires the use of some kind of
    out-of-band processing capability, such as messaging, timers, or background
    threads."
  - VER, the user interface: "Eventual consistency complicates the user
    interface a bit." and the risk: "the risk of leaving the true invariant
    unprotected, or allowing users to experience a possible stale status in the
    view."
  - VER, on the test itself: "Since there are other forces to consider, it may
    not always lead to the final answer between transactional and eventual
    consistency, but will usually provide deeper insight into the model."
- **Alternatives.** Keep the rule in one unit (`one-consistency-unit-per-invariant`).
  VER: "Those who use DDD in a classic/traditional way may lean toward
  transactional consistency. Those who use CQRS may tend to lean toward
  eventual consistency." and "neither of those leanings provide a
  domain-specific answer, only a technical preference."
- **Contributes to.** *Inference.*
  - `shrink-a-unit-to-its-true-invariants`: the whose-job test as the way to
    tell a true invariant from a demotable rule, and the four-party obligation
    row as the content of the "stated cross-owner policy".
  - `transactional-outbox`: HEL07 as the publish step's primary.
  - `orchestrate-the-flow`: VER's Part III "specialized subscriber" that
    delegates "to a domain service to coordinate the consistency processing"
    is a one-step orchestrator.
- **Empty.** No bound on the delay beyond the domain's tolerance. No evidence
  that the test sorts rules reliably; VER's own Part III case ends: "there is no
  clear answer here either, which probably indicates that it should be an
  optional application preference."
- **Evidence.** A for VER, IDDD, DDDR and HEL07. VER credits the test to Evans
  in conversation: "Discussing this with Eric Evans revealed a very simple and
  sound guideline."

#### CC-04 Give jointly written stored data one owner, choosing among split, new owner, delegate and merge

**Duplicates `single-writer` and `one-consistency-unit-per-invariant`, and
`catalogue-smells` CS-20**, whose disposition already put Neri et al.'s three
remedies into those entries. The data banker is already recorded in
`insert-an-intermediary` and `single-writer` (from `catalogue-forces` CF-21).
The mining adds four more sources that state the same three-way choice with
their own conditions, the enforcement barriers, and a disagreement over
whether the shared store is a pattern at all.

- **Sources.**
  - NERI: split database, add data manager, merge services, with literature
    weights (§4.4; full, the preprint).
  - SBA: Shared Persistency, alias Data Ownership (entry file; full; restates
    Taibi & Lenarduzzi, so secondary for them).
  - MIO: Database per Service and Shared Database (pattern pages; full).
  - SAHP: single, common and joint ownership; table split, data domain,
    delegate and service consolidation (chapter 9; names from the table of
    contents, slides; glosses **secondary**).
  - WB: "Keep information about one thing in one place" (tutorial notes p. 24;
    full).
  - PCW: "Each data structure is used in only one module" and the Function
    Driver as "sole controller" (pp. 409, 412; full).
- **Kinds.** `split-invariant`; `over-split` for the merge branch;
  `shared-decision` where the sharers encode one representation.
- **Before.** NERI: "The Shared Persistence smell occurs whenever two
  microservices access and manage the same database, possibly violating the
  decentralisation design principle". WB: "If more than one object must know
  the same information to perform an action, three possible solutions exist".
- **Mechanics: the choice, as the sources condition it.**
  - Split, where the portions are disjoint. NERI: "the split of database is
    recommended when the microservices accessing the same database implement
    separate business logics working on disjoint portions of such database".
    SAHP's table split carries a cost (**secondary**, Lebrero): "May required
    data replication/synchronization between services on delete/create of
    primary entity."
  - A new sole owner. NERI's data manager "becomes the only microservice
    interacting with and managing the database"; WB: "A new object could be
    created with the responsibility for being the sole repository of this
    information."; SAHP's common ownership (**secondary**): "Solution: create a
    new service that owns the data."
  - An existing owner, the others delegating. WB: "it could assume the added
    responsibility of maintaining the information."; SAHP's delegate
    (**secondary**): "One service owns the data, the other makes service
    calls."
  - Merge. NERI: "this may be a signal of the fact that the application has
    been split too much"; WB: "collapse various objects that require the same
    information into a single object."; SAHP's service consolidation
    (**secondary**): "Combine possible owners in a bigger service."
  - Keep it shared. SAHP's data domain, conditioned on the workbook's slide as
    "multiple owners (write)" and "high responsiveness"; MIO's shared database,
    whose benefit is that "A developer uses familiar and straightforward ACID
    transactions to enforce data consistency".
- **After.** MIO: "Keep each microservice’s persistent data private to that
  service and accessible only via its API. A service’s transactions only
  involve its database."
- **Obligations.**
  - *Removed* by every branch but the last: write access by more than one
    party.
  - *Moved* on the split branch: consistency of anything replicated across the
    split. NERI: "if some data is to be replicated among the databases obtained
    from the split, then mechanisms for (eventual) data consistency should be
    introduced after the refactoring".
  - *Moved* on the owner branches: every other party's writes become requests.
    NERI's cost: "this solution introduces some additional communication
    overhead".
  - *Moved* by database per service: cross-service invariants to sagas and
    joins to composition. MIO: "Implementing transactions that span services -
    use the Saga pattern."
  - *Kept* in the shared store on the last branch, and moved to the teams as
    change coordination. MIO: "a developer working on, for example, the
    OrderService will need to coordinate schema changes with the developers of
    other services that access the same tables."
  - *Moved* to an access barrier, for enforcement. MIO: "Without some kind of
    barrier to enforce encapsulation, developers will always be tempted to
    bypass a service’s API and access it’s data directly."
- **Costs and limits.** NERI: "splitting a database into a set of independent
  databases is not always possible or easy to achieve." PCW, on the rule
  itself: "We realized that the use of information hiding could backfire."
  WB, on the merge branch: "Sometimes we go overboard, factoring out
  responsibilities into roles that are too small."
- **Contributes to.** *Inference.*
  - `single-writer`: the access barrier as a precondition of enforcement (MIO's
    per-service credentials); SAHP's delegate branch, with its condition
    "Consider owner by primary domain or by operational characteristic."
    (**secondary**), as an Application variant.
  - `merge-units-that-change-together`: NERI's merge branch and SAHP's
    consolidation as evidence for its regroup side.
  - All three: the conditions above as the chooser the entries' contraindications
    point between. CS-20 recorded NERI's three; MIO, SAHP and WB state the same
    split with a fourth branch, keeping the store shared, which no entry carries as an
    alternative with its condition.
- **Conflicts.** MIO's own two pages disagree: the shared database is a page
  titled "Pattern: Shared database", and the database-per-service page calls it
  "The Shared Database anti-pattern". SAHP keeps it as a chosen option. NERI's
  data manager "is considered as always applicable", against the data banker's
  exclusion that `insert-an-intermediary` already records.
- **Empty.** No source measures any branch. NERI's weights are mention counts:
  "We measure the weight of a refactoring as the percentage of its occurrences
  among all occurrences of all refactorings for the same smell."
- **Evidence.** A for every source: NERI a review of 41 studies, none observed
  in a system; SBA a literature review; MIO the author's example application;
  SAHP a fictional case; WB and PCW argument and one redesign, PCW's
  conclusions "must be considered tentative as they have not been confirmed by
  the production of a running program."

#### CC-05 Strengthen a cross-owner invariant into local invariants that imply it

**New, and generalises `split-a-numeric-bound-into-shares`.** That entry's
predicate requires "a numeric bound" and that "the quantity is fungible". Four sources
state the same move for invariants that are not numeric bounds: a graph's
acyclicity, uniqueness of generated identifiers and any segment of a state
space. *Inference:* the move replaces one invariant that only a coordinator can
check with a stronger rule each owner can check alone, accepting that the
stronger rule refuses some operations the original would allow.

- **Sources.**
  - CRDT: the non-negative counter, the graph-shape limit, the add-only
    monotonic DAG (RR-7506 §3.1.4, §3.4.1, Spec 17; full).
  - CRDTO: the Bounded Counter (the 2018 overview, "Guaranties and
    limitations"; summary, the primary not read).
  - IC: uniqueness when the system chooses the value, by namespace partition
    (Table 2 row 4, Claim 4; full); Escrow (§8; full).
  - WH19: segmented invariant confluence (§2 and later; full for the sections
    read).
- **Kinds.** `split-invariant`; `step-coordination`, since the effect is to
  remove agreement from operations that stay inside the local rule.
- **Before.** CRDT: "this is a global invariant, which cannot be evaluated
  based on local information only". For shape: "In general, maintaining a
  particular shape, such as a tree or a DAG, cannot be done by a CRDT." and
  "Such a global invariant cannot be determined locally; maintaining it
  requires synchronisation."
- **Mechanics.**
  - CRDT, the rule as stated: "A correct approach is to enforce a local
    invariant that implies the global invariant: e.g., rule that a client may
    not originate more decrements than it originated increments".
  - CRDT, for acyclicity: "an edge may be added only if it oriented in the
    same direction as an existing path", so "the new edge can only strengthen
    the partial order defined by the DAG; it follows that the graph remains
    acyclic."
  - IC, for identifiers: "If replicas assign unique IDs within their respective
    portion of the ID namespace, then merging locally valid states will also be
    globally valid".
  - WH19, the general form: "divide the set of invariant-satisfying states into
    segments, with a restricted set of transactions allowed in each segment.
    Within a segment servers act without any coordination; they synchronize
    only to transition across segment boundaries."
- **After.** Operations inside each owner's local rule complete without
  coordination, and the global invariant holds by implication.
- **Obligations.**
  - *Removed:* coordination for every operation the local rule admits.
  - *Moved:* the rest to occasional coordination. CRDT: "the remaining
    alternative is to synchronise. This might be only occasionally, e.g., by
    reserving in advance the right to originate a given number of decrements,
    as in escrow transactions"; CRDTO: on exhaustion "a new decrement will
    either fail or require synchronizing with some replica that still can
    decrement."
  - *Moved* to the designer: choosing the local rule. WH19: "It is the
    responsibility of the programmer to think of a segmentation that is
    amenable to segmented invariant confluence. This can be an onerous
    process."
  - *Moved* to set-up: IC's namespace partition rests on "a notion of replica
    membership".
  - *Dropped:* the operations the stronger rule refuses. CRDT, on its own
    counter rule: "However, this may be too strong."
- **Costs and limits.**
  - CRDT, removal in the monotonic DAG: "Generalising monotonic DAG to removals
    proves problematic." and its downstream preconditions are "not live".
  - IC's identifiers are unique but not sequential; sequential identifiers stay
    non-confluent (CC-13).
  - WH19 measures the cost when the local rule is often exceeded: "Increasing
    the fraction of decrements from 0% to 1% decreases throughput by a factor of
    2."
- **Alternatives.** Coordinate the global invariant
  (`coordinate-only-the-non-confluent-pairs` keeps it on the non-confluent
  pairs); a weaker promise (`weaken-an-over-specified-promise`); a numeric
  share (`split-a-numeric-bound-into-shares`, the case this generalises).
- **Contributes to.** *Inference.* A new entry, or the generalisation of
  `split-a-numeric-bound-into-shares` with the numeric case as one variant;
  `coordinate-only-the-non-confluent-pairs`: an `enables` row to it, since its
  table names the pairs this move would localise.
- **Empty.** No source gives a method for finding a local rule that implies a
  given global one; WH19 leaves it to the programmer and CRDT to the type
  designer.
- **Evidence.** T for CRDT's and IC's arguments and claims; X for WH19's
  throughput measurements on its prototype; A for CRDTO's summary of the
  Bounded Counter (the primary, Balegas et al. 2015, not read).

#### CC-06 Keep a visibility invariant by publishing related writes atomically, not by agreement

**New.** IC finds that foreign keys under insertion, secondary indexes and
materialised views need no coordination between concurrent transactions, only
that a transaction's related writes become visible together. Ten of TPC-C's
twelve invariants are of this kind. No admitted entry holds the move:
`transactional-outbox` makes a message and a state change atomic, and
`derive-redundant-state` recomputes a stored answer; neither states that an
invariant over several records is kept by atomic visibility alone, with
concurrent writers left uncoordinated. *Inference:* the move is to classify an
invariant as a visibility invariant and discharge it with an atomic-visibility
mechanism instead of a coordination protocol.

- **Sources.** IC: Table 2 rows 6, 9 and 10 (Claims 6, 9, 10), §5.1 and §6.1
  with Table 3 (full).
- **Kinds.** `split-invariant`; `step-coordination`, where the current design
  orders the writers to keep the invariant.
- **Before.** An invariant relates several records, and writers on different
  units are coordinated to keep it. IC: "Are foreign key constraints
  maintainable without coordination?"
- **Mechanics.** IC: "if individual database states maintain referential
  integrity, a non-destructive merge function such as set union cannot cause
  tuples to "disappear"". For views: "This requires installing updates at the
  same time as the changes to the primary data are installed (a problem related
  to maintaining foreign key constraints). However, given that a view only
  reflects primary data, there are no "conflicts."" The mechanism in the case
  study: "A standard RAMP transaction over data items suffices to enforce
  foreign key constraints, while a RAMP transaction over commutative counters as
  described in [11] is sufficient to enforce the TPC-C materialized view
  constraints."
- **After.** IC: the MV and FK invariants "are I-confluent (and therefore
  maintainable without coordination) because they only regulate the visibility
  of updates to multiple records."
- **Obligations.**
  - *Removed:* coordination between concurrent writers for these invariants.
  - *Moved* to the visibility mechanism: atomic publication of a transaction's
    related writes, which "does not require coordination between concurrent
    operations".
  - *Kept*, outside this move: deletion under a foreign key (row 7) needs
    coordination unless the operation is restated (CC-12).
- **Costs and limits.** The merge must not remove records ("Merge (in the
  current model) does not remove versions, so this is impossible."); the
  result needs a correct and complete invariant list (CC-11).
- **Alternatives.** Coordinate the writers; restate the delete as a cascade
  (CC-12).
- **Contributes to.** *Inference.* A new entry under `split-invariant`;
  `coordinate-only-the-non-confluent-pairs`: an `enables` row, since its table
  labels these pairs confluent but says nothing of the mechanism that makes the
  confluent residue safe.
- **Empty.** No cost of the visibility mechanism is stated beyond the case
  study's measurement.
- **Evidence.** T for the claims; X for the case study's prototype: "the
  prototype spends less than 0.2% of time coordinating". Only the prototype
  measures the move, on one benchmark the authors chose.

#### CC-07 Keep a read-only replica of another owner's data where it is needed

**New, and the inverse of `link-to-related-data-instead-of-embedding-it`.**
That entry removes an embedded copy of another party's data; this one adds a
read-only copy so that a command or query runs without calling the owner. It
is not `separate-reads-from-mutation-ownership`, whose predicate requires that
an invariant's owners be "redrawn around the invariant"; here ownership stays
where it is and only a stale copy moves. *Inference:* the move trades freshness
and design-time coupling for runtime independence, and the sources state the
conditions that choose it over calling the owner.

- **Sources.**
  - MIO: Command-side Replica and CQRS (pattern pages; full).
  - SAHP: Column Schema Replication and Replicated Caching, against
    Interservice Communication and Data Domain (chapter 10; the authors'
    workbook slides; summary).
  - HEL07: alternate indices (§2; full).
- **Kinds.** `split-invariant`; `caller-obligation` where callers today
  assemble the data by calls.
- **Before.** MIO: "How can a service that implements a command retrieve data
  from another service?" Querying the owner each time has "several drawbacks,
  which can be partially mitigated by caching, including more network traffic
  and a runtime dependency on the Restaurant Service."
- **Mechanics.** MIO: "Replica database - a read-only replica of the data from
  the provider service. The command service keeps the replica up to data by
  subscribing to Domain events published by the provider service".
- **After.** MIO: "runtime coupling is reduced since the the command no longer
  needs to interact with the provider service".
- **Obligations.**
  - *Removed:* the runtime dependency on the owner for this read.
  - *Moved* to the owner: publishing its changes. MIO: "It also complicates the
    provider service since it must publish the events."
  - *Moved* to the holder: knowledge of the owner's data. MIO: "the command
    service needs to know about the structure of the data that is replicated
    and potentially its lifecycle events."
  - *Dropped:* freshness. MIO lists, under its Benefits heading: "Prefer ACID
    over BASE - the replica is potentially stale". HEL07, for indexes:
    "alternate indices may be out of sync with the entity accessed with its
    primary index".
- **Costs and limits.** MIO: "Minimize design-time coupling - risk of tight
  design-time coupling between services" and "Team autonomy - the provider
  service’s team might need to coordinate more frequently with command service
  team". SAHP's slides list for schema replication "— data consistency issues"
  and "— data ownership issues", and for the replicated cache "— data volume
  issues" and "— update rate issues".
- **Alternatives.** SAHP's slide pairs each access option with its condition:
  calling the owner for "large data volume" and "low responsiveness"; schema
  replication for "reporting" and "data aggregation"; the replicated cache for
  "low data volume" and "high responsiveness"; a shared data domain for
  "multiple owners (write)" and "high responsiveness". MIO: "The Saga is an
  alternative solution".
- **Contributes to.** *Inference.* A new entry; an `inverse-of` relation to
  `link-to-related-data-instead-of-embedding-it`; an `alternative-to` row in
  `separate-reads-from-mutation-ownership` for the case where ownership need not
  be redrawn.
- **Conflicts.** MIO prints staleness under "Benefits". The register records it
  as printed.
- **Empty.** No source measures staleness or its effect.
- **Evidence.** A for MIO (the author's example application) and SAHP (a
  fictional case and slides); A for HEL07.

#### CC-08 Classify each shared datum by its access discipline, and handle it by class

**New, as a process entry, or a chooser across four admitted entries.** PPP
classifies every datum that tasks share and gives each class its handling. The
classes map onto admitted moves: read-only data needs nothing; effectively
local data is `make-ownership-exclusive`; accumulated data is
`make-updates-commute`'s associative combiner; multiple-read/single-write is a
copy with one writer; read/write data needs a protocol, which PPP's Shared Data
grades. No entry holds the classification as the step that chooses among
them. *Inference:* it plays for shared mutable data the part the
operation–invariant table plays for replicated data in
`coordinate-only-the-non-confluent-pairs`.

- **Sources.**
  - PPP: Data Sharing (the PLoP 2000 version; full; the book's §3.6 not read);
    Shared Data (its predecessor, InseparableDependencies, PLoP 2003; full);
    Task Parallelism's three dependency regimes (PLoP 1999, 2002; full).
  - OPL: Shared Data and Shared Queue (pages and appendix; full for the queue).
- **Kinds.** `split-invariant`; `joint-verification` where a property must be
  checked over the shared data.
- **Before.** PPP: "Given a way of decomposing a problem into tasks, how is
  data shared among the tasks?"
- **Mechanics.** PPP's classes, each with its handling:
  - "Read-only. The data is read but not written. Since it is not modified,
    access to these values does not need to be protected."
  - "Effectively-local. The data is partitioned into subsets, each of which is
    accessed (for read or write) by only one of the tasks."
  - "Read/write ... It is the most difficult to deal with, since any access to
    the data (read or write) must be protected with some type of
    exclusive-access mechanism (locks, semaphores, etc.), which can be very
    expensive."
  - "Accumulate", combined by "any associative pairwise operation", and
    "Multiple-read/single-write", where "at least two copies are needed, one to
    preserve the initial value and one to be used by the modifying task".
  - For read/write data, Shared Data's first step is "Be sure you want this
    pattern", then "Define an abstract data type", then "Implement an
    appropriate concurrency-control protocol", escalating from one operation at
    a time.
- **After.** PPP: "The goal, therefore, is to manage shared data enough to
  ensure correctness but not so much as to interfere with efficiency."
- **Obligations.** By class: *removed* for read-only and effectively-local data;
  *removed* from the concurrent phase and *moved* to a final combine for
  accumulated data; *removed* by copying for multiple-read/single-write; *moved*
  to an abstract data type's protocol for read/write data. The ordering already
  chosen can change a class: position data is unprotected because "the position
  update group executes alone after the other three groups are done". Replicas
  carry an obligation of their own: "this requires some care to be sure that
  the copies are kept consistent in value".
- **Costs and limits.** Shared Data: "Simple ways to manage the 'inseparable
  dependencies' of this pattern are easier to implement and more likely to be
  correct, but they may reduce concurrency." Narrowing critical sections "is
  very easy to get wrong, so it should be attempted only if it will give
  significant performance improvements".
- **Alternatives.** PPP prefers restructuring to protection: "A much better
  strategy is to use a combination of copying into local data or restructuring
  tasks to minimize the number of times shared data must be read." OPL prefers
  an API: "Programmers should always try to represent data shared between
  threads or processes as shared data types with a well defined API to hide the
  complexity of safe concurrent access to the data."
- **Contributes to.** *Inference.* A new process entry, or a `process` relation
  from `make-ownership-exclusive`, `make-updates-commute`, `single-writer` and
  `stop-exposing-a-mutable-representation`, each class pointing to its entry.
- **Empty.** No source states how to find every shared datum; PPP's examples
  find them by inspection.
- **Evidence.** A for PPP (worked examples) and OPL. The driver of these
  catalogues is speed; the classification is about correctness once
  concurrency is chosen (§3.13, CC-U3).

#### CC-09 Fence a role's holder by epoch, and hold the role by lease

**New.** Joshi's catalogue gives two mechanisms for a role that one party at a
time must hold, when parties fail, pause or lose contact: a generation number
that every receiver checks, and a time-limited lease kept in a consistent
store. No admitted entry holds either: a search of every entry found no
"epoch", "fencing" or lease of ownership. `single-writer` assumes the writer is
known; these say what makes the claim to be the writer safe when it may be
stale. *Inference:* the move changes the safety question from whether there
is exactly one holder to whether a message comes from the current epoch,
which each receiver checks.

- **Sources.** POSD: Generation Clock (chapter 9) and Lease (chapter 26), with
  the open part of chapter 2 (web summaries and the publisher's sample; summary
  only).
- **Kinds.** `split-invariant`; `missing-decision` where no rule says what a
  stale holder may do.
- **Before.** POSD: "In Leader and Followers setup, there is a possibility of
  the leader being temporarily disconnected from the followers." and, for
  leases, "Cluster nodes need exclusive access to certain resources. But nodes
  can crash, be temporarily disconnected, or experience a process pause. Under
  these error scenarios, they should not keep the access to a resource
  indefinitely."
- **Mechanics.**
  - POSD, epoch: "Maintain a monotonically increasing number indicating the
    generation of the server. Every time a new leader election happens, it
    should be marked by incrementing the generation. The generation needs to be
    available beyond a server reboot, so it is stored with every entry in the
    Write-Ahead Log."
  - POSD, lease: "A cluster node can ask for a lease for a limited period of
    time, after which it expires. The node can renew the lease before it
    expires if it wants to extend the access."
- **After.** POSD: "If a follower gets a message from a deposed leader, the
  follower can tell because its generation is too low. The follower then
  replies with a failure response."
- **Obligations.**
  - *Removed:* the need to guarantee a single holder at every instant.
  - *Moved* to every receiver: comparing and rejecting lower generations.
  - *Moved* to the old holder: "The old leader itself should also be able to
    detect that it was temporarily disconnected from the cluster and take
    necessary corrective action to step down from leadership."
  - *Moved* to the lease holder: "It's the responsibility of the node that owns
    the lease to periodically refresh it."
  - *Moved* to a stated assumption: the lease's safety rests on time
    measurement (pass reading of the index entries on monotonic clocks).
- **Costs and limits.** Open text gives none beyond the scenarios. The author,
  in a transcript, on how common the mechanism is: "It's everywhere. It's even
  in Cassandra's gossip protocol."
- **Alternatives.** Emergent Leader, which has no election and no core, at the
  price of split brain (index entries "split brain problem in, 386–390").
- **Contributes to.** *Inference.* A new entry; `single-writer`: a
  contraindication where the writer can be partitioned away, pointing here.
- **Empty.** Costs, failure modes and examples are in the unread chapters.
- **Evidence.** A, with known uses from the book's index only (Kafka,
  ZooKeeper, Cassandra and Raft under Generation Clock; ZooKeeper, etcd and
  Chubby under Lease). The index shows that a system is discussed in a
  chapter, not what the chapter says.

#### CC-10 One decision point for replicated or concurrently written state

**Duplicates `single-writer`** at two more scales: a replica group, where one
leader orders all updates, and a process, where one thread applies queued
changes. The book's index cross-refers the second to the "Single Writer
Principle". The mining adds the new obligations a leader creates and its
alternatives.

- **Sources.**
  - POSD: Leader and Followers (chapter 6), Singular Update Queue (chapter 13)
    (summaries and chapter 2).
  - OPL: Actors (page; summary); MVC (page; full).
- **Kinds.** `split-invariant`; `step-coordination`.
- **Before.** POSD: "When data is updated on multiple servers, you need to
  decide when to make it visible to clients." and "When the state needs to be
  updated by multiple concurrent clients, we need it to be safely updated with
  one-at-a-time changes."
- **Mechanics.** POSD: "Select one server in the cluster as a leader. The
  leader is responsible for taking decisions on behalf of the entire cluster
  and propagating the decisions to all the other servers." and "Implement a work
  queue and a single thread working off the queue." OPL's MVC: "The controller
  is the only piece that writes directly to the model and preserves
  correctness."
- **Obligations.** *Removed* from every other node: conflict resolution among
  writers. *Created*, and not discharged by the leader: failure detection
  (HeartBeat), succession, fencing (CC-09) and the commit point (High-Water
  Mark). POSD: "But the point of getting a distributed system to work is what
  happens when things don’t go well."
- **Costs and limits.** POSD: "it's possible that the leader may get overloaded
  if too many requests are sent to it". Not sufficient by quorum alone: "Write
  and read Majority Quorum is not sufficient, as some failure scenarios can
  cause clients to see data inconsistently."
- **Contributes to.** *Inference.* `single-writer`: the replica-group form as a
  scale variant, with the created obligations as an obligation row, and CC-09
  as the move that discharges one of them.
- **Empty.** Measured costs.
- **Evidence.** A, known uses from the index (Kafka, ZooKeeper, etcd, Raft).

#### CC-66 Pass data across a task boundary by value or by locked reference, not through an unguarded shared store

**Field contributions to `stop-exposing-a-mutable-representation` and CC-08.**
The workflow data catalogue classifies how data crosses a task's boundary and
where it is visible, and records that the products which share a case-level
store rarely guard it.

- **Sources.** WFDP: the visibility patterns WDP-1 to WDP-8, the transfer
  patterns WDP-27 to WDP-31, and the technical report's findings (full).
- **Kinds.** `split-invariant`.
- **Before.** WFDP's transfer question depends on "whether the two components
  share a common address space for data elements, whether it is intended that a
  distinct copy of an element is passed as against a reference to it and
  whether the component receiving the data element can expect to have exclusive
  access to it".
- **Mechanics.** By value in and out, copy-in/copy-out, by reference without a
  lock, by reference with a lock; data scoped to a task, a block, a scope, a
  case, a folder, the workflow or the environment.
- **Costs and limits.** WFDP: "A number of the offerings examined implement a
  shared repository for data elements (at block, scope or case level) where
  tasks access a common set of data elements rather than passing them between
  tasks. Whilst this approach has advantages from a performance standpoint and
  improves the overall tractability of process models, it is surprising how few
  of them offer an effective means of concurrency control for shared data."
- **Obligations.** Task-scoped data *removes* cross-task coordination; a shared
  case store *keeps* it, and the surveyed products mostly do not discharge it.
- **Contributes to.** *Inference.* `stop-exposing-a-mutable-representation`:
  pass-by-value at task boundaries as an Application variant; CC-08: the
  shared case store as the read/write class, with the survey finding as
  evidence that its protocol is often missing.
- **Evidence.** A (the authors' product survey).

### 3.2 `step-coordination`

#### CC-11 Coordinate only the non-confluent pairs: the primary read

**Evidence upgrade and field contributions for
`coordinate-only-the-non-confluent-pairs`**, whose evidence rows read Bailis
et al. through DM-A, DM-B, CR-A and CR-B. The register read the paper, its
appendix of seventeen claims, the CALM paper and three supplements. The
primary agrees with the entry's claims; it adds the full table, the
preconditions the entry does not state, measured evidence from a second paper
by the same group, and four limits.

- **Sources.**
  - IC: §3 (system model), §4 (Theorem 1), §5 (Table 2, Claims 1 to 17), §5.3
    (requirements, analysis, recency), §6 (TPC-C, Table 3; OLTP-Bench) (full,
    the arXiv extended version).
  - FERAL: §3 to §7 (full for those sections; the authors' copy).
  - WH19: §2 to §7 (full for the sections read).
  - CALM: §1.4, §5, §6 (full).
- **Kinds.** `step-coordination` and `split-invariant`, as the entry.
- **Before (preconditions the entry does not state).**
  - IC, the merge: "we assume this merge operator is commutative, associative,
    and idempotent".
  - IC, transactions known in advance: "For now, we assume transactions are
    known in advance".
  - IC, the guarantee is existence, not a mechanism: "I-confluence ensures that
    a coordination-free implementation exists." and "simply because these
    invariants are I-confluent does not mean that all execution strategies will
    scale well: for example, using locking would not be coordination-free."
  - IC, recency is out of scope: "it is well known that recency guarantees are
    unachievable with transactional availability [9, 22, 29]. Thus, if
    application reads face these requirements, coordination is required."
- **Mechanics (additions).**
  - The full table: sixteen rows, each with its claim. Confluent: equality and
    inequality on a record; uniqueness when the system chooses the value;
    foreign keys under insertion and under cascading delete; secondary indexes;
    materialised views; a lower bound under increment; an upper bound under
    decrement; containment in a set, list or map. Not confluent: uniqueness of a
    chosen value; auto-increment; foreign keys under plain delete; a lower bound
    under decrement; an upper bound under increment; an exact size under
    mutation.
  - IC's sound but incomplete labelling: "Any pairs labeled as I-confluent can
    be marked as safe, while, for soundness (but not completeness), any
    unrecognized operations or invariants can be flagged as potentially
    non-I-confluent."
  - IC, sessions: "they must maintain affinity or "stickiness" [9] with a given
    (set of) replicas. These guarantees are also expressible in the I-confluence
    model and do not require coordination between different users' or sessions'
    transactions."
- **Obligations (additions).**
  - *Moved* to the application programmer: the invariant list and the
    transaction set. IC: "Our techniques are predicated on the ability to
    correctly and completely specify invariants and inspect user transactions".
  - *Moved* to session routing: per-session guarantees, by stickiness.
  - *Kept* by coordination: recency.
  - *Moved* to a checker or to a person: classifying unknown pairs. WH19: "to
    date, the task of identifying whether or not an object actually is
    invariant confluent has remained an exercise in human proof generation." Its
    tool moves part of it back to the user: "verifying that a state is
    unreachable requires a programmer to reason about a large number of system
    executions".
- **Costs and limits.**
  - IC: "If invariants are incorrectly or incompletely specified, an
    I-confluent database system may violate application-level correctness."
  - IC, the fallback: "If users cannot guarantee the correctness and
    completeness of their invariants and operations, they should opt for a more
    conservative analysis or mechanism such as employing serializable
    transactions."
  - WH19, the granularity: invariant confluence "is a very coarse-grained
    property ... There's no in-between."
  - IC, a survey of the benchmarks' own specifications: "It is possible (even
    likely) that these benchmarks are underspecified".
- **Evidence the entry lacks.**
  - FERAL measures where invariants live and what breaks: in 67 Rails
    applications, "Under insertions, 86.9% of built-in validation occurrences as
    I-confluent. Under deletions, only 36.6% of occurrences are I-confluent." In
    a stress test, an application-level uniqueness check let duplicates through
    and a database index did not: "the microbenchmark duplicate count remains
    below 700" against "we observed no duplicates". The entry cites this paper
    (via DM-A) for its signal only.
  - IC's case study: "ten of twelve of TPC-C's invariants are I-confluent under
    the workload transactions and, more importantly, compliant TPC-C can be
    implemented without any synchronous coordination across servers." The entry
    cites the ten-of-twelve figure; the primary adds that the remaining two
    needed coordination only on one server (CC-13).
  - WH19's throughput, on its own prototype: "10x to 100x more throughput than
    linearizable replication for low-coordination workloads".
- **Contributes to.** *Inference.* `coordinate-only-the-non-confluent-pairs`:
  the merge, known-transactions and existence-not-mechanism conditions as
  preconditions; recency as a contraindication whose alternative is
  `keep-the-coordination`; session stickiness as an Application step for reads
  that need read-your-writes; the full table as Evidence, replacing the survey
  rows; FERAL's insertion and deletion figures as evidence that deletes are
  where confluence is lost; WH19 as an instrument for unclassified pairs
  (§5.1); `enables` rows to CC-05, CC-06 and CC-12.
- **Conflicts.** None with the entry. Two typographical slips in the claims are
  recorded in §4.12, so that admission does not quote them.
- **Empty.** No study of how often invariant lists are complete in practice;
  IC: "we view the further study of real-world invariants to be a necessary
  area for future investigation."
- **Evidence.** T for IC's theorem and claims (proofs not mechanised); X for
  IC's prototype and WH19's measurements; M for FERAL (67 applications, measured
  anomalies); A for CALM's positioning.

#### CC-12 Restate an operation so that its pair becomes confluent

**Specialises `weaken-an-over-specified-promise` and
`decompose-a-compound-operation`**, and fills the contraindication of
`coordinate-only-the-non-confluent-pairs` that sends a non-confluent pair to
"change the operation so that it is". The sources state four concrete
restatements, each with what it gives up.

- **Sources.**
  - IC: uniqueness, choose some value versus a specific one (rows 3, 4); foreign
    keys, plain versus cascading delete (rows 7, 8) (full).
  - CALM: immutable variables and tombstones (§3.2; full).
  - CRDT: unique tags for every insertion (U-Set, OR-Set; RR-7506 §3.3; full).
- **Kinds.** `step-coordination`; `requirement-coupling` where the restatement
  changes a published promise.
- **Before.** IC: "The difference is subtle ("grant this record this specific,
  unique ID" versus "grant this record some unique ID")".
- **Mechanics.**
  - Let the system choose the value (IC, row 4), by a partitioned namespace
    (CC-05).
  - Cascade the delete (IC, row 8): "performing cascading deletions ..., where
    the deletion of a record also deletes all matching records on the opposite
    end of the association, is I-confluent".
  - Replace assignment by a value that is set once (CALM): "an immutable
    variable is a simple monotonic pattern: it transitions from being undefined
    to its final value, and never goes back."
  - Tag every insertion uniquely (CRDT): "tag each added element uniquely,
    without exposing the unique tags in the interface. When removing an element,
    all associated unique tags observed at the source replica are removed, and
    only those."
- **Obligations.** *Removed:* coordination for the restated pair. *Dropped*, by
  restatement: the caller's choice of a specific value (row 4); the survival of
  a record inserted concurrently with the delete of its referent (row 8, pass
  reading of the claim's restated invariant); a removal's effect on additions
  it did not observe (the tagged set).
- **Costs and limits.** CALM, on assignment: "This makes it extremely hard to
  take advantage of the CALM theorem to analyze systems written in traditional
  imperative languages!"
- **Contributes to.** *Inference.* `weaken-an-over-specified-promise`: rows 3
  and 4 as its worked case at record scale; `coordinate-only-the-non-confluent-pairs`:
  the four restatements as the content of its "change the operation"
  contraindication.
- **Empty.** No source states the requirement record for a restatement that
  changes a published promise; the catalogue's requirement field supplies it.
- **Evidence.** T for IC's claims and CRDT's commutation arguments; A for CALM.

#### CC-13 Confine the one non-confluent step of a transaction to its owner at commit

**Specialises `accumulate-then-coordinate-once`.** That entry restates steps
as growing sets and agrees once at a late point; here one operation of an
otherwise confluent transaction needs agreement, and the rest of the
transaction runs against a temporary identity until that one step runs, on
its owner, at commit. *Inference:* the move narrows coordination to one
owner's atomic step, with an indirection that maps the temporary identity to
the coordinated one.

- **Sources.** IC: "Avoiding New-Order Coordination" (§6.1; full).
- **Kinds.** `step-coordination`; `split-invariant`.
- **Before.** IC: "only the ID assignment operation is non-I-confluent; the
  remainder of the operations in the transaction can execute coordination-free."
- **Mechanics.** IC: "New-Order transactions can generate a temporary, unique,
  but non-sequential ID (tmpID) and perform updates using this ID using a RAMP
  transaction ... Immediately prior to transaction commit, the New-Order
  transaction can assign a "real" ID by atomically incrementing the current
  district's"next ID" record (yielding realID) and recording the [tmpID,
  realID] mapping in a special ID lookup table."
- **After.** IC: "all coordination between any two transactions is confined to
  a single server."
- **Obligations.** *Removed* from the rest of the transaction: coordination.
  *Kept*, on one owner: the sequential identifier. *Moved* to readers: the join
  through the lookup table, which the paper says is "transparently to the end
  user".
- **Costs and limits.** An extra table and a join on every read; the owner of
  the counter is a point of contention when the alternative is used: the
  serialisable baseline makes the counter record "a point of contention".
- **Alternatives.** IC names the naive form: "grab a lock on the appropriate
  district's "next ID" record, perform (possibly remote) remaining reads and
  writes, then release the lock at commit time". And the rejected one: unique
  but non-sequential identifiers, which "violates the benchmark compliance
  criteria".
- **Contributes to.** *Inference.* `accumulate-then-coordinate-once`: a variant
  in which the late point is one operation on one owner; or a new entry if
  admission finds the temporary-identity indirection a distinct move.
- **Empty.** No second case.
- **Evidence.** X: the prototype "spends less than 0.2% of time coordinating,
  in the form of waiting for locks in the New-Order ID assignment". One
  benchmark, chosen by the authors.

#### CC-14 Accumulate, then coordinate at points of order pushed late or localised; mark, then reclaim

**Evidence upgrade and field contributions for
`accumulate-then-coordinate-once`**, which cites CALM through DM-A and names
tombstones only as a cost. The primaries add a placement rule for the
coordination that remains, a client-supplied manifest as the way to know that
all contributions have arrived, and two ways to reclaim marked state.

- **Sources.**
  - CALM: the theorem, the shopping cart and manifest, coordination in its
    place, compensation (§1.4, §2.1.1, §3.4; full).
  - BLOOM: points of order and their placement (§2, §4.5, §5.4; full).
  - ANV: the formal CALM property, oblivious transducers (arXiv version; full).
  - CRDT: stability and commitment problems (RR-7506 §4; full).
- **Kinds.** `step-coordination`.
- **Mechanics (additions).**
  - BLOOM, placement: refine the program "either to "push back" the points to as
    late as possible in the dataflow, as we did in this example, or to
    "localize" points of order by moving them to locations in the program's
    dataflow where the coordination can be implemented on individual nodes
    without communication."
  - CALM, the manifest: "the checkout operation is enhanced with a manifest from
    the client of all its update message IDs that preceded the checkout message:
    replicas can delay processing of the checkout message until they have
    processed all updates in the manifest."
  - CALM, reclaim in the background: "memory for tombstoned items must be
    reclaimed, so eventually all machines need to agree to delete some items.
    Like GC, this distributed deletion can be coordinated lazily in the
    background on a rolling basis."
  - CRDT, two ways to reclaim: by stability, without consensus ("Once f is
    stable, i.e., all operations concurrent with f have been delivered, r(f )
    serves no useful purpose."), or by commitment, which "requires an atomic,
    unanimous agreement between all replicas", confined if need be to "a small,
    stable subset of replicas, called the core" (CC-19).
- **Obligations (additions).**
  - *Moved* to the client: knowing which contributions precede the decision
    (the manifest).
  - *Moved* off the critical path: CALM: "monotonic design does not stamp out
    coordination entirely, it moves it off the critical path."
  - *Moved* to the coordination module's author: BLOOM: "the coordination module
    itself must be verified for order independence, either manually or via a
    refined monotonicity test during analysis."
  - *Removed*, formally: ANV identifies what coordination is for: a component
    that never consults "the relations Id and All", that is, never asks who else
    is in the system, needs none.
- **Costs and limits.** CALM: "It can take creativity to move coordination off
  of the critical path and into a background task." BLOOM: "Strictly monotonic
  programs are rare in practice, so adding some amount of coordination is often
  required". CRDT, on stability-based reclaim: "Liveness of Φ requires that the
  set of replicas be known and that they not crash permanently (undetectably)."
  CALM, the theorem's limit: "CALM falls short of being a constructive
  result—it does not actually tell us how to write consistent, coordination-free
  distributed systems."
- **Contributes to.** *Inference.* `accumulate-then-coordinate-once`: BLOOM's
  push-late-or-localise rule and the manifest as Application steps (its
  predicate already requires that "the late point can be identified, including
  which units must have contributed by then"); the two reclaim routes as the
  rule its tombstone precondition asks for ("with a rule for collecting them
  after the late point").
- **Evidence.** T for ANV; A for CALM and BLOOM (two case studies in BLOOM's
  prototype language); T for CRDT's reclaim conditions.

#### CC-15 Use a convergent replicated data type: the primary read

**Evidence upgrade and field contributions for
`use-a-convergent-replicated-data-type`**, which cites Shapiro et al. 2011,
Gomes et al. 2017 and Kleppmann et al. 2019 through DM and CR. The register
read the report, the conference paper, the 2018 overview, both supplements and
the authors' optimised set. The primaries add the choice of concurrent
semantics by type family, two limits the entry does not state, and measured
proof sizes.

- **Sources.**
  - CRDT: RR-7506 §2 to §5 and the SSS paper (as RR-7687; full).
  - CRDTO: the 2018 overview (full).
  - GOMES17: §4 to §9 (full, the arXiv version).
  - KLEP19: §1 to §4 (full).
  - LOCAL19: the findings (full).
  - ORSET12: §2, §4 (full).
- **Kinds.** `step-coordination` and `joint-verification`, as the entry.
- **Mechanics (additions).**
  - The choice of concurrent semantics is the designer's. CRDT, for sets: "a
    CRDT can only approximate the sequential set. Hereafter, we will examine a
    few different approximations that differ mainly by the result of concurrent
    add(e) kd remove(e)." The families: grow-only, two-phase (remove wins, no
    re-add), last-writer-wins, add-wins (observed-remove), remove-wins; registers
    that keep the last write or all concurrent writes.
  - A test for a type's concurrent semantics. ORSET12: "If all sequential
    permutations of updates lead to equivalent states, then it should also hold
    that concurrent executions of the updates lead to equivalent states." CRDTO:
    "When modeling an abstract data type that has an established semantics under
    sequential execution, CRDTs should preserve that semantics."
- **Obligations (additions).**
  - *Moved* to three parties. CRDTO: "An application developer uses the CRDT
    interface and concurrency semantics to reason about the behavior of her
    applications in the presence of concurrent updates. A system developer that
    needs to create a system that provides CRDTs needs to focus on another
    aspect of CRDTs: the synchronization model." The type's designer proves the
    merge or the commutation.
  - *Moved* to the network model, once. GOMES17: "the first three assumptions
    are satisfied by our network model, and do not require any
    algorithm-specific proofs. For individual algorithms we only need to prove
    the commutativity and no-failure properties".
  - *Moved* to the client, for the multi-value register: "Clients can later
    reduce multiple values to a single one, by a new assignment."
  - *Dropped* by last-writer-wins: "LWW ensures a total order of operations
    (without consensus) but this order is arbitrary and some updates are
    inherently lost."
  - *Moved* to coordination, for global invariants and rare operations (CC-05;
    CRDTO's auction: "closing the auction and selecting a single winning bid
    will require global agreement.").
- **Costs and limits the entry does not state.**
  - Convergence is not intention. KLEP19: "strong eventual consistency is
    necessary but it is not sufficient, as it does not capture all of the
    consistency properties that we require." Sequence types with dense
    identifiers interleave concurrent insertions character by character; the
    authors tested two open-source implementations and "observed this
    interleaving anomaly occurring in practice". The entry has the survey's
    phrase ("interleave badly") without the condition or the test.
  - History cannot always be reclaimed. LOCAL19: CRDT history "can’t easily be
    truncated because it’s impossible to know when someone might reconnect to
    your shared document after six months away and need to merge changes from
    that point forward."
  - Scale. CRDTO: "the metadata cost from causality tracking can limit the
    scalability of CRDTs when aiming for more than a few hundred replicas."
  - Trust. CRDTO: "any accessing replica has the potential to issue operations
    that can interfere with the other replicas."; RR-7506 assumes "non-byzantine
    behaviour."
- **Evidence the entry lacks.**
  - GOMES17's proof sizes: "around 620 lines for our network model, around 380
    lines for the abstract convergence proof, 775 lines for the RGA proof,
    around 270 lines for the ORSet proof, and around 55 lines for the Counter
    proof"; and its caution: "these anecdotes do not constitute a formal
    evaluation of ease of use".
  - LOCAL19, first-hand use: "in all the prototypes we developed, we found that
    the default merge semantics to be sufficient, and we have so far not
    identified any case requiring customised semantics." By its own account,
    "We did not follow a formal evaluation methodology".
- **Contributes to.** *Inference.* `use-a-convergent-replicated-data-type`: the
  family choice and the permutation-equivalence test as Application steps; the
  three-party obligation row; the interleaving condition, the reclaim limit, the
  replica-count limit and the non-byzantine assumption as preconditions or
  contraindications; GOMES17's sizes and LOCAL19's finding as Evidence.
- **Empty.** No study of how often application invariants span what a type's
  merge can produce: CRDT lists "the classes of invariants that can be
  supported by a CRDT" as future work.
- **Evidence.** T for CRDT's sufficient conditions and GOMES17's mechanised
  proofs; M for KLEP19's tests of two implementations; R for LOCAL19's
  prototypes; A for CRDTO.

#### CC-19 Confine agreement to a small consistent core that owns the cluster-wide decisions

**New.** Joshi's catalogue gives a small cluster, three to five nodes, that
runs consensus and owns membership, leadership and partition placement, so
that the large data cluster runs no quorum protocol at all. The CRDT report
uses the same structure for its one consensus problem. No admitted entry
holds it: `keep-the-coordination` coordinates the operations themselves, and
`confine-crash-safety-and-concurrency-to-one-layer` confines a verification
obligation, not a run-time agreement. *Inference:* the move separates the few
decisions that need agreement into their own component and makes every other
component its client.

- **Sources.**
  - POSD: Consistent Core (chapter 25), with Lease and State Watch as its
    primitives (summaries and chapter 2).
  - CRDT: commitment problems confined to a core (RR-7506 §4.2; full).
- **Kinds.** `step-coordination`; `joint-verification` where the agreement
  protocol must be checked.
- **Before.** POSD: "For a cluster of servers, there are some common
  requirements, such as selecting a server to be the master for a particular
  task, managing group membership information, mapping data partitions to
  servers etc. This functionality requires a strong consistency guarantee of
  linearizability." and "However, in quorum-based systems, throughput degrades
  with the size of the cluster."
- **Mechanics.** POSD: "Implement a smaller cluster of 3 to 5 nodes which
  provides linearizability guarantee as well as fault tolerance. A separate data
  cluster can use the small consistent cluster to manage metadata and for taking
  cluster-wide decisions with primitives like Lease." CRDT: "Leţia et al. [25]
  perform commitment only by a small, stable subset of replicas, called the
  core. The other replicas asynchronously reconcile their state with core
  replicas."
- **After.** POSD: "the data cluster can grow to a large number of servers but
  still be able to do certain actions that need strong consistency guarantees
  using the smaller metadata cluster."
- **Obligations.** *Removed* from the data cluster: quorum protocols. POSD:
  "Maintain a smaller cluster providing stronger consistency to allow the large
  data cluster to coordinate server activities without implementing
  quorum-based algorithms." *Moved* to the core: membership, leadership,
  placement and leases. *Moved* to the data nodes: being clients of the core,
  refreshing leases (CC-09).
- **Costs and limits.** The core is a bottleneck and a dependency (index
  entries "bottlenecks ... on leaders, 341"; chapter text not read).
- **Alternatives.** Gossip Dissemination and Emergent Leader, which have no
  core; Emergent Leader's motive: "Sometimes the cluster also doesn't want to
  depend on a separate Consistent Core to improve availability."
- **Contributes to.** *Inference.* A new entry; `keep-the-coordination`: an
  `alternative-to` row where only a few decisions, not every operation, need
  agreement.
- **Empty.** Costs and failure handling are in the unread chapter.
- **Evidence.** A, with known uses from the index (ZooKeeper, etcd, Chubby,
  Kafka's controller quorum); CRDT cites Leţia et al. (not read).

#### CC-20 Accept the request now and complete the operation asynchronously

**New, on a requirement branch.** Richardson's self-contained service answers
a synchronous request without waiting for any other service, either by merging
the services it would call or by accepting the request in a pending state and
finishing the work afterwards. The first route is `merge-units-that-change-together`.
The second changes the interface: the response no longer carries the outcome.
No admitted entry holds it. `put-distribution-in-the-interface` makes unknown
outcomes part of the interface but keeps the call synchronous; the saga entry
completes asynchronously but says nothing of the response.

- **Sources.** MIO: Self-contained Service (pattern page; full); the semantic
  lock and the saga pages (CC-17).
- **Kinds.** `step-coordination`; `requirement-coupling` where the response
  was promised to carry the outcome.
- **Before.** MIO: "How should a service collaborate with other services when
  handling a synchronous request?" with the force "The availability of an
  operation is the product of the availabilities of the services that are
  invoked while handling a request".
- **Mechanics.** MIO: "Design a service so that it can respond to a synchronous
  request without waiting for the response from any other service."
- **After.** MIO: "The Order Service always respond to a POST /orders request
  even when one of the other services is unavailable."
- **Obligations.** *Removed:* the response's dependency on the other services'
  availability. *Moved* to the client: finding the outcome. MIO: "the response
  to the POST doesn’t tell the client whether the order was approved. The client
  must find out by periodically invoking GET /orders/{orderId}." *Dropped:* the
  outcome in the response, which is a published element where the API is
  published.
- **Costs and limits.** MIO: "Less straightforward API when using sagas" and
  "Increased complexity of using sagas".
- **Alternatives.** Merge the services (MIO's first route), with the cost
  "Larger service due to functionality being implemented in the service instead
  of as a separate service".
- **Contributes to.** *Inference.* A new entry with a requirement field for the
  dropped outcome; `put-distribution-in-the-interface` and
  `run-local-transactions-with-compensations`: `composes-with` rows.
- **Empty.** No measurement.
- **Evidence.** A (the author's example application).

#### CC-21 Make shared updates visible only at phase boundaries

**New, or unmapped.** The parallel-programming catalogues structure a
computation into steps whose tasks share nothing inside a step and exchange
results only at the step's close. The driver is speed, which has no key; but
the move also removes the ordering obligation between tasks inside a step,
which is a `step-coordination` matter. *Inference:* admission chooses between
a new entry and an unmapped record, as the smells register left CS-81's two
readings to its admission step.

- **Sources.**
  - OPL: BSP, Iterative Refinement (pages; summary and full).
  - PPP: Geometric Decomposition's exchange phase (PLoP 1999; full).
- **Kinds.** `step-coordination`; `joint-verification`.
- **Before.** OPL: "Within each step, a number of mostly independent
  computations occur."
- **Mechanics.** OPL, BSP: "Communication events are posted within a
  super-step but the results are not available until the subsequent super-step.
  Communication events from a super-step are guaranteed to complete before the
  subsequent super-step starts." PPP: correctness is "easily guaranteed by
  structuring the program as a sequential composition of two phases".
- **After.** OPL: "The result of the computation does not depend on the order
  of the execution of the tasks inside a step."
- **Obligations.** *Removed:* ordering between tasks inside a step. *Moved* to
  the step boundary: every interaction. *Moved* to the runtime: overlap of
  communication with computation ("This structure lets the supporting runtime
  system overlap communication and computation"). PPP warns that undoing the
  phase structure for speed reintroduces the obligation: overlapping "can
  improve efficiency but make it more difficult to be confident that indeed the
  correct values for non-local data are being used."
- **Costs and limits.** OPL: finer steps "may carry a higher synchronization
  cost at the iteration barrier". SPP's Reinders disagrees with the style
  (§4.11).
- **Contributes to.** *Inference.* A new `step-coordination` entry, or an
  unmapped record under CC-U3, with the phase rule recorded as a force of
  `accumulate-then-coordinate-once`.
- **Evidence.** A for OPL and PPP.

### 3.3 `requirement-coupling`

#### CC-16 Agree across owners by tentative operations that are later confirmed or cancelled

**New.** Helland describes agreement between entities that cannot share a
transaction: one asks the other to accept an operation tentatively, holding
the uncertainty as domain state, and every tentative operation is later
confirmed or cancelled. A search of every entry for the word tentative and
the phrase confirm or cancel found nothing on point. The saga entry is the nearest: it
commits each step and compensates afterwards, and its own signal names the
case this move answers: "a transaction spans several owners and holds locks or
reservations while waiting for a slow or remote step". *Inference:* the
distinguishing fact is that a tentative operation is held, not committed, until
the confirmation or cancellation.

- **Sources.** HEL07: activities and tentative operations (§5, §6; full).
- **Kinds.** `requirement-coupling`, because the move restates an atomic
  outcome as a held reservation the domain understands; `step-coordination`.
- **Before.** HEL07: "The absence of distributed transactions means we must
  accept uncertainty as we attempt to come to decisions across different
  entities."
- **Mechanics.** HEL07: "To reach an agreement across entities, one entity has
  to ask another to accept some uncertainty. This is done by sending a message
  which requests a commitment but leaves open the possibility of cancellation."
  and "Every tentative operation eventually confirms or cancels." Each entity
  keeps per-partner state: "An entity will have an activity for each partner
  entity from which it receives messages."
- **After.** HEL07: "these are knit together as a web of fine-grained two-party
  agreements using entity-keys as the links and activities to track the known
  state of a distant partner."
- **Obligations.** *Moved* from a transaction manager to the domain: "In a
  system which cannot count on distributed transactions, the management of
  uncertainty must be implemented in the business logic. The uncertainty of the
  outcome is held in the business semantics rather than in the record lock."
  *Moved* to each participant: the per-partner activity state.
- **Costs and limits.** HEL07: "While more complicated to implement than simply
  using distributed transactions, it is how the real world works…" and, on
  time-outs, "In other cases, time-outs and/or reneging can cause even more
  problems."
- **Alternatives.** `keep-the-coordination`; `run-local-transactions-with-compensations`.
  *Inference:* the choice turns on whether the step can be held without
  committing, and whether the promise accepts a visible hold.
- **Contributes to.** *Inference.* A new entry; an `alternative-to` row in the
  saga entry.
- **Empty.** No condition chooses between holding and compensating in the
  source; no measurement.
- **Evidence.** A ("asserted and not justified").

#### CC-17 Run local transactions with compensations: the primary reads

**Field contributions to `run-local-transactions-with-compensations` and
`orchestrate-the-flow`.** The saga entry says that anomalies from the missing
isolation "need countermeasures" and names none, and that the step order
places irreversible steps last. The sources add one countermeasure, the rule
that decides which steps need compensations, the choice between the two
coordination styles, and a classification of eight transactional workflows
that includes two named anti-patterns.

- **Sources.**
  - MIO: Saga, the choreography-based and orchestration-based variants, the
    semantic lock, the rejection of two-phase commit (pattern page, the
    author's articles and his QCon SF 2022 talk transcript; full).
  - SAHP: the eight transactional sagas (chapter 12; table of contents and the
    authors' talks; glosses **secondary**).
  - SBA: Transactional Integration (entry file; full).
  - WFEX: Rollback and Compensate (BPM-06-04 §3.4; full).
- **Kinds.** `step-coordination` and `requirement-coupling`, as the entry.
- **Mechanics (additions).**
  - The semantic lock. MIO: "The use of a PENDING state is an example of what is
    known as a semantic lock counter-measure. It prevents another
    transaction/saga from updating the Order while it is in the process of being
    created." and "If the state is PENDING, cancelOrder() returns an error to the
    client indicating that it should try again later."
  - Which steps need compensation. MIO: "Each step of a saga that is followed by
    a step that can fail (for business reasons) must have a corresponding
    compensating transaction."
  - The design decisions. MIO: "You need to define the steps, their order, and
    compensating transactions. You need to choose a coordination mechanism:
    choreography or orchestration. You must also select countermeasures".
  - Who names the compensation. WFEX: "with compensation actions, the
    corresponding compensation task(s) must also be identified."
- **Obligations (additions).** *Moved* by the semantic lock: isolation into the
  entity's lifecycle states and into every command that must check them, and
  the retry to the client. *Moved* by choreography: coordination into every
  participant, with event cycles between them; MIO: "There's cycles in the design
  in terms of the dependency graph."
- **Costs and limits.**
  - MIO, choreography: "the implementation of the saga is scattered around the
    participating services, which can make more complex sagas difficult to
    understand."
  - SAHP, two named anti-patterns. Horror Story, an atomic outcome demanded of an
    asynchronous, choreographed workflow: "the combination of asynchronous
    communication choreography, but atomic transactionality" (Ford, a talk).
    Fantasy Fiction, an atomic orchestrated workflow made asynchronous for speed:
    "it was the best intention of making something async but it doesn't change
    the responsiveness" (Richards, a talk).
- **Alternatives.** Collocation, which removes the saga. MIO: "A simpler
  solution would be to eliminate the need for compensating transactions by
  collocating the Order Management, Customer Management, and Inventory
  Management subdomains in a single Order Service." SBA names three remedies with
  no condition: "Resolve the transactional integration by using one of the
  patterns Orchestration, Saga or Inversion of Communications."
- **Contributes to.** *Inference.*
  - `run-local-transactions-with-compensations`: the semantic lock as the first
    named countermeasure, with its obligation row (or as an entry of its own if
    admission finds that it carries a pattern no admitted entry carries); the
    compensation rule as an Application step; Horror Story as a near miss (an
    atomic promise with no coordinating party) and Fantasy Fiction as a
    contraindication.
  - `orchestrate-the-flow`: choreography's dependency cycles as a force.
- **Conflicts.** MIO defines a saga as eventual by nature: "it’s a way to make
  sagas, which are inherently ACD, ACID again." SAHP uses the word for any
  distributed transactional workflow, atomic ones included (§4.8).
- **Empty.** No study of saga defects or of countermeasure correctness; the
  entry already records the survey's silence.
- **Evidence.** A for MIO, SAHP (the ratings table is **secondary**,
  transcribed by a reader), SBA and WFEX.

#### CC-18 Keep the coordination: what the sources add

**Field contributions to `keep-the-coordination`.** Four sources describe the
coordinated alternative and its price; two add obligations the entry's table
does not name.

- **Sources.** POSD: Two-Phase Commit (chapter 21; summary). MIO: the
  rejection of two-phase commit (articles and the QCon SF 2022 talk
  transcript; full). VER: Reason Three (Part II;
  full). SAHP: the atomic sagas (secondary).
- **Kinds.** `step-coordination`; `requirement-coupling`.
- **Obligations (additions).** *Moved* to every participant, across crashes.
  POSD: "It is crucial for each participant to ensure the durability of their
  decisions using pattern like Write-Ahead Log. This means that even if a node
  crashes and subsequently restarts, it should be capable of completing the
  protocol without any issues." *Moved* to the technology choice. MIO: "It also
  requires all of the participants to use a technology that supports two-phase
  commit."
- **Costs and limits.** MIO: "A transaction cannot commit unless all of the
  participants are available." VER, when it is imposed: "your system will
  probably never scale as it could if you were able to avoid two-phase commits
  and the immediate consistency that goes along with them." SAHP's Richards:
  "If I need really strong control over my workflows and can't afford eventual
  consistency, but rather have to have atomic transactions within my
  distributed architecture, that necessarily has to be tightly coupled."
- **Alternatives.** VER's Reason Three as a case where the coordination is
  imposed, not chosen: keep each local transaction to one unit even inside the
  global one: "Even if you must use a global transaction, you don't necessarily
  have to modify multiple aggregate instances at once in your local bounded
  context."
- **Contributes to.** *Inference.* `keep-the-coordination`: the participant
  durability and technology rows; VER's imposed case as a transition note.
- **Evidence.** A for all four.

### 3.4 `implicit-composition`

#### CC-25 Decide who coordinates a flow: a central controller, delegated coordinators or the participants

**Field contributions to `orchestrate-the-flow` and `insert-an-intermediary`.**
The orchestration entry's predicate requires that the flow's progress be
"shared mutable state that no participant owns" and that "one coordinator can
hold each flow instance's state". Five sources weigh the same choice, and two
state a condition for it the entry lacks: workflow complexity, and the
coordinator's tendency to absorb the participants' decisions.

- **Sources.**
  - WB: centralized, delegated and dispersed control, with the 1994 styles
    (author's articles and tutorial notes; full; the book not read).
  - SAHP: orchestration and choreography, workflow state ownership (chapter 11;
    the authors' slides and talks; summary; some glosses **secondary**).
  - MIO: choreography- and orchestration-based sagas (articles; full).
  - GRASP: facade versus use-case controller (Larman, sample chapter; full).
  - OPL: Puppeteer and Agent and Repository (appendix and page; summary and
    full).
  - AP: The Blob (the authors' briefing slides; summary).
  - WFCP: the state-based patterns' need for a process state (BPM-06-22 §5;
    full).
- **Kinds.** `implicit-composition`; `shared-decision` where the decisions, not
  only the sequencing, move into the coordinator.
- **Before.** WB, the decision itself: "Involves decisions about how to control
  and coordinate tasks, where to place responsibilities for making
  domain-specific decisions (rules), and how to manage unusual conditions".
- **Mechanics: the options, as the sources describe them.**
  - Centralized. WB: "you place major decision-making responsibilities in only a
    few objects—those stereotyped as controllers."
  - Delegated. WB: "Decisions made by controllers will be limited to deciding
    what should be done and handling exceptions. Following this style, objects
    with control responsibilities tend to be coordinators rather than
    controllers controlling every action."
  - Dispersed. WB: "A dispersed control style spreads decision making and action
    among objects that individually do little, but collectively, their work adds
    up."
  - SAHP's glossary definitions (the publisher's preview): "A workflow is
    orchestrated if it includes a service whose primary responsibility is to
    coordinate the workflow." and "A workflow is choreographed when it lacks an
    orchestrator; rather, the services in the workflow share the coordination
    responsibilities of the workflow."
- **Conditions the sources state.**
  - SAHP (Ford, a talk): "if you have a really complicated workflow with a lot
    of possible error conditions, that complexity has to go somewhere." and
    "there's a pretty strong correlation to complexity of workflow and need for
    orchestration."
  - WB: "Adopt a centralized style when you want to localize decisions in one
    place" and "Develop a delegated style when work can be assigned to
    specialized objects".
  - GRASP: a facade controller "is satisfactory if there are only a few system
    operations and the facade controller is not taking on too many
    responsibilities"; a use-case controller "is suitable when there are many
    system operations".
  - WFCP, the evidence that a flow's state needs an owner: "it seems that an
    integrated notion of state is required to effectively implement this
    pattern" (of Interleaved Parallel Routing; "Similar comments apply to the
    Milestone pattern").
- **Obligations.** *Moved* to the controller, in the centralized style: every
  sequencing decision; the others are "devoid of any significant decision-making
  responsibilities" (WB). *Kept* by the coordinator, in the delegated style: what
  is done and the exceptions; the details move to the parties that hold the
  information. *Moved* into every participant, in choreography: state and error
  handling; SAHP's slide lists "- distributed workflow", "- state management",
  "- error handling" and "- recoverability" as its costs.
- **Costs and limits.**
  - WB, centralized: "Controllers becoming dependent on information holders’
    contents" and "Objects becoming indirectly coupled as a result of the
    controller getting information out of one object and stuffing it into
    another".
  - WB, delegated: delegated designs "make it harder to find the details. This
    is particularly true when chains of delegation are long and unobvious."
  - AP: a single controller with simple data classes is The Blob's symptom: "A
    Single controller class with associated simple, data-object classes."
  - SAHP (Ford): "what you can't do is make the semantic coupling less by
    implementing it. You can only make it worse."
- **Contributes to.** *Inference.*
  - `orchestrate-the-flow`: the complexity condition as a force; WB's
    centralized-control costs and AP's Blob as a contraindication (a
    coordinator that also takes the participants' decisions), with the
    delegated style as its alternative; WFCP's state-based patterns as evidence
    for the predicate's state-owner clause.
  - `insert-an-intermediary`: WB's coordinator stereotype, which "proved their
    worth simply by eliminating the need to hard-wire direct references between
    objects", as a source row.
- **Conflicts.** AP calls the centralized form an anti-pattern; WB and GRASP
  accept it under stated conditions (§4.9).
- **Empty.** No measurement of either style's defect rate; WB's one comparison
  is a metric count on two designs of one problem.
- **Evidence.** A for every source; WB's brewery comparison is the authors' own
  metrics on two designs: "the data-driven design was more complex, and had more
  dependencies between objects."

#### CC-26 Put a medium between parties that should not know each other: what the sources add

**Duplicates `insert-an-intermediary`.** Six sources describe event media,
brokers, routers, shared queues and change notification. The mining adds the
costs the entry does not state and the conditions that choose a broker over a
direct call guarded by a failure rule.

- **Sources.** OPL: Event-based, implicit invocation (page; full); RI:
  Decoupling Middleware (the author's slides; summary); NERI: add message
  broker, add message router (§4.2, §4.3; full); MIO: Messaging (page; full);
  POSD: State Watch (chapter 27; summary); PPP: Event-Based Coordination (PLoP
  2003; full).
- **Kinds.** `implicit-composition`.
- **Obligations.** *Moved* to the medium: who is told, and delivery. OPL: "The
  Medium that performs listener registration and event dispatch essentially
  determines the performance and the effectiveness of the implementation of
  this pattern." *Dropped* by the medium: ordering across posters, since
  announcers do not know "in what order the events from different posters will
  be received". *Moved* to the business: RI: "Changing from synchronous to
  asynchronous semantics implies business rule discussions."
- **Costs and limits.**
  - RI's trade, two lines of one slide: "Request-reply: logical simplicity,
    operational complexity" and "Message passing: logical complexity,
    operational simplicity"; and "Changing middleware usually implies a
    rewrite."
  - NERI: "the usage of message brokers is more costly compared to circuit
    breakers. The reason is that message brokers require to intervene on the
    interaction protocol between two microservices".
  - OPL, a distributed medium: "A distributed approach, however, makes it more
    difficult to guarantee fairness and livelock freedom".
  - MIO: "Additional complexity of message broker, which must be highly
    available".
- **Contributes to.** *Inference.* `insert-an-intermediary`: RI's trade and
  NERI's protocol cost as forces; the distributed-medium cost as a
  contraindication; State Watch's push in place of polling as an Application
  variant.
- **Evidence.** A for all six.

#### CC-60 Let a join decide from local information: pair it with its split, or have the branches report

**New.** The workflow catalogue's revision split the original synchronizing
merge into three patterns by what the join must know to decide when to fire:
whether a structure guarantees one report per branch, whether the split or
the branches send the count, or whether the engine analyses every reachable
state. The authors give the reason for preferring the first two: the third
can be self-referential. No admitted entry holds the choice. The nearest is
`state-feature-precedence`, which resolves overlap within one event.
*Inference:* the move puts the knowledge a synchronisation needs with a party
that has it locally, instead of asking the joining party to infer it from the
whole composition.

- **Sources.** WFCP: WCP-7 Structured Synchronizing Merge, WCP-37 Acyclic
  Synchronizing Merge, WCP-38 General Synchronizing Merge, and §3.1 on the split
  (BPM-06-22; full; the site's pages).
- **Kinds.** `implicit-composition`; `step-coordination`.
- **Before.** WFCP: "Critical to this decision is knowledge of how many
  branches emanating from the Multi-Choice are active and require
  synchronization."
- **Mechanics.** WFCP names three ways to supply the knowledge: "(1)
  structuring of the process model following a Multi-Choice such that the
  subsequent Synchronizing Merge will always receive precisely one trigger on
  each of its incoming branches ... (2) by providing the merge construct with
  knowledge of how many incoming branches require synchronization and (3) by
  undertaking a thorough analysis of possible future execution states". The
  second, in its common form: "the token passed to the branch contains both the
  case id as well as a boolean variable which is “true” if the activities in
  the branch are to be executed, “false” otherwise".
- **After.** For the second form: "a deterministic semantics for the
  Synchronizing Merge pattern which does not rely on the process model being
  structured ... but also does not require the use of non-local semantics".
- **Obligations.** *Removed* from the join, by structure or by signals: the
  inference of which branches will come. *Moved* to the split or the branches:
  an explicit report from every branch, including the ones not taken. *Moved*
  to the engine, on the third route: a global state analysis, which the
  authors call "(computationally expensive)".
- **Costs and limits.** The third route: "it is easy to see that this construct
  can lead to the “vicious circle paradox” [Kin06] where two OR-joins depend on
  one another." The first two cannot be used in every model: the second "is not
  possible ... to be used in loops (other than by including the entire
  subprocess ... which is repeated)".
- **Alternatives.** WFCP: "The Acyclic Synchronizing Merge tends to be more
  attractive from an implementation perspective as it is less computationally
  expensive".
- **Contributes to.** *Inference.* A new `implicit-composition` entry, with the
  structured form as its preferred route and the global analysis as a
  contraindicated last resort; `state-feature-precedence`: a near miss (overlap
  resolved within one event, against a composition whose firing depends on
  later events).
- **Empty.** No measurement of the analysis's cost; the report cites an
  algorithm ("based on Reset-Nets") without timings.
- **Evidence.** T for the coloured Petri net models of each pattern (validated
  in the authors' tool); A for the product support ratings, which are the
  authors' evaluation.

#### CC-61 State what a partial join does with the branches that arrive after it fires

**New, thin, or a field of CC-60.** The revision split the original
discriminator by what happens to the remaining branches once the join has
fired: in a structured context they are ignored, in a blocking form the join
waits for them before it can reset, in a cancelling form they are withdrawn.
*Inference:* the unstated part of an n-out-of-m composition is the late
arrivals, and the choice is a decision that someone must own.

- **Sources.** WFCP: WCP-9, WCP-28, WCP-29 (discriminators) and WCP-30 to
  WCP-32 (partial joins), and the original 2002 definition (full).
- **Kinds.** `implicit-composition`; `missing-decision`.
- **Before.** WFCP, on the original: "the original Discriminator pattern did
  not differentiate between distinct implementation approaches and the degree
  to which they were able to deal with concurrency within a process instance."
- **Mechanics.** Choose ignore, block or cancel for late branches. The
  cancelling forms compose a blocking join with a cancellation region (the
  report's Table 4 gives WCP-29 as WCP-25 with WCP-28, and WCP-32 as WCP-25
  with WCP-31).
- **Obligations.** Moved to the designer: the rule for late arrivals; the
  engine enforces it.
- **Contributes to.** *Inference.* A note in CC-60's entry, or its own entry if
  admission finds the late-arrival rule independent of the knowledge question.
- **Evidence.** T (the authors' models); A (their product ratings).

#### CC-64 Resolve a choice by a race the environment decides, and say who buffers signals

**Field contributions to `turn-a-race-into-a-domain-process` and
`insert-an-intermediary`.** The workflow catalogue's deferred choice makes a
race the decision; its triggers say whether a signal waits for its receiver.

- **Sources.** WFCP: WCP-16 Deferred Choice, WCP-23 Transient Trigger, WCP-24
  Persistent Trigger (full).
- **Kinds.** `implicit-composition`; `step-coordination`.
- **Mechanics.** WFCP: "The decision is made by initiating the first activity
  in one of the branches i.e. there is no explicit choice but rather a race
  between different branches." and the context condition "once one of the
  possible alternative courses of action is chosen, any possible actions
  associated with other branches are immediately withdrawn."
- **Obligations.** *Moved* to the environment: the choice. *Moved* to the
  engine: withdrawing the losers at once. For signals: a transient trigger
  *drops* delivery ("If they are not acted on immediately, they are irrevocably
  lost."), and the receiver must already be waiting; a persistent trigger
  *moves* buffering to the engine, so "the signalling activity can be certain
  that the trigger will result in the activity to which they are directed being
  initiated either immediately ... or at some future time."
- **Contributes to.** *Inference.* `insert-an-intermediary`: the
  transient/persistent distinction as the question of whether the intermediary
  buffers; `turn-a-race-into-a-domain-process`: the deferred choice as a race
  the domain accepts as the decision, a near miss where the promise needs one
  winner chosen by a rule.
- **Evidence.** T and A, as CC-60.

### 3.5 `missing-decision`

#### CC-35 Bound the wait on a remote call: what the stability patterns add

**Evidence and field contributions for `state-a-failure-rule-for-a-remote-call`.**
That entry already records the circuit breaker and the handshake as "not
deliveries of this decision" and keeps a bulkhead row in its Relations. The
mining read Nygard's own material and Neri et al.'s ranking, and adds Fail
Fast, which the entry does not hold, and the pairings of each pattern with the
failure it answers.

- **Sources.** RI: Timeouts, Circuit Breaker, Bulkheads, Fail Fast (first-edition
  extracts and the author's slides; summary and full). NERI: use timeouts, add
  circuit breaker, add bulkhead (§4.3; full). POSD: HeartBeat (chapter 7;
  summary).
- **Kinds.** `missing-decision`; `implicit-composition` for failure propagation.
- **Mechanics (additions).**
  - Fail Fast. RI: "If the system can determine in advance that it will fail at
    an operation, it’s always better to fail fast." and its placement rule: "If
    you are checking for more than null/not-null or number formatting, you
    should move those validity checks into the domain objects or an application
    facade."
  - Timeouts on the whole exchange. RI: "Time out on the whole communication,
    not just the connection."
- **Obligations.** *Moved* to the caller, with timeouts: RI: "Calling code must
  be prepared for timeouts." With the breaker: "Calling code must be prepared to
  degrade gracefully." and "Critical work must be queued for later
  processing". With Fail Fast, the caller's wait is *removed*: "the caller
  doesn’t have to tie up any of its capacity waiting; it can get on with other
  work."
- **Conflicts.** NERI on applicability: timeouts "might not likely to be
  applicable nowadays, as some of the APIs used to remotely invoke microservices
  have few or no explicit timeout settings"; RI treats the same gap as a hazard
  to work around: "Beware third-party libraries and vendor APIs." (§4.9).
- **Contributes to.** *Inference.* `state-a-failure-rule-for-a-remote-call`:
  Fail Fast as an Application step before the call; RI's pairings (Integration
  Points to Timeouts, Circuit Breaker, Decoupling Middleware and Handshaking)
  as Evidence for the rows the entry already holds; HeartBeat as the detection
  mechanism the bound presumes (§5.1).
- **Evidence.** R for RI (the author's production experience); A for NERI
  (mention counts) and POSD.

#### CC-36 Let the provider refuse work it cannot take on, and the caller honour the refusal

**New, composing with `state-a-failure-rule-for-a-remote-call`.** That entry
excludes the handshake from what it delivers, since a refusal can deny work the
supplier would have answered within the bound. A refusal is therefore a
decision of its own: the provider states when it will not take work, and the
caller is bound to treat the refusal as an outcome. *Inference:* the move puts
admission control with the provider, which alone knows its load, and makes the
refusal part of the interface.

- **Sources.** RI: Handshaking (first-edition extract; full); the
  second-edition names Create Back Pressure and Shed Load (contents only). PPP:
  Shared Queue's blocking contract (PLoP 2002; full).
- **Kinds.** `missing-decision`; `caller-obligation`.
- **Before.** RI: "Handshaking can be most valuable when unbalanced capacities
  are leading to slow responses."
- **Mechanics.** RI: "Handshaking is all about letting the server protect
  itself by throttling its own workload. Instead of being victim to whatever
  demands are made upon it, the server should have a way to reject incoming
  work." PPP's queue states the same decision as a contract question: "should
  the request generate an error condition, or should the requesting UE wait".
- **After.** RI: "Handshaking between client and server permits demand
  throttling to serviceable levels."
- **Obligations.** *Moved* to the provider: deciding when to refuse. *Moved*
  to the caller: honouring the refusal. RI: "Both client and server must be
  built to perform Handshaking."
- **Costs and limits.** RI: "The sad truth is that HTTP doesn’t handshake
  well." and, of health checks as a substitute, they double the connection
  overhead; the condition: "Consider using them when the cost of the added call
  is much less than the cost of calling and failing."
- **Alternatives.** RI: "Circuit breakers are a stopgap you can use when
  calling services that cannot handshake."
- **Contributes to.** *Inference.* A new entry; a `composes-with` row in
  `state-a-failure-rule-for-a-remote-call`, whose Application step already
  says why the two are distinct.
- **Empty.** The second edition's back-pressure and load-shedding text was not
  read (§7).
- **Evidence.** R for RI.

#### CC-37 Give each consumer its own share of a shared resource (bulkheads)

**Specialises `partition-components-under-one-separation-mechanism`, or
unmapped.** RI and NERI partition threads, servers or services so that one
consumer's surge or failure cannot exhaust what another needs. The separation
entry does the same for memory, time and devices under one assured mechanism;
here the partitions are deployment resources and no assurance level is
claimed. The driver is resilience, which has no key, as the smells register
found for CS-U2. *Inference:* admission chooses, as for CS-81.

- **Sources.** RI: Bulkheads (the author's slides; summary). NERI: add bulkhead
  (§4.3; full).
- **Kinds.** `implicit-composition` (failure composition); unmapped
  (resilience).
- **Mechanics.** RI: "Thread pools within a process", "CPUs in a server (CPU
  binding)", "Server pools for priority clients". NERI: "the microservices
  forming an application should be logically and/or physically partitioned so as
  to ensure that the failure of a microservice can be propagated at most to the
  other microservices in the same partition".
- **Obligations.** *Removed:* shared-capacity coupling across partitions.
  *Dropped:* pooled efficiency: "Capacity tradeoff: less resource sharing
  across pools." *Moved* to governance: "Governance needed to define priorities
  across organizational boundaries."
- **Costs and limits.** RI: "Partitioning is both an engineering and an
  economic decision. It depends on SLAs the service requires and the value of
  individual consumers."
- **Contributes to.** *Inference.* `partition-components-under-one-separation-mechanism`:
  a deployment-scale variant with no assurance claim; or CC-U2.
- **Evidence.** R for RI; A for NERI.

#### CC-62 Declare a cancellation region and whether its cancellation is guaranteed

**New.** The workflow catalogue generalised cancellation from one activity and
one case to an arbitrary declared set, and found that plain cancellation is a
race: an activity can finish before the cancellation reaches it. It gives the
form that guarantees cancellation and the rule for the activity that cancels.
No admitted entry holds a declared cancellation scope; the failure-rule entry
covers one call. *Inference:* how a composition is torn down is a decision the
composition owns, and an undeclared one is a missing decision.

- **Sources.** WFCP: WCP-19 Cancel Activity, WCP-20 Cancel Case, WCP-25 Cancel
  Region, WCP-26 and WCP-27 for multiple instances, WCP-43 Explicit Termination
  (full).
- **Kinds.** `missing-decision`; `implicit-composition`.
- **Before.** WFCP: "The ability to disable a set of activities in a process
  instance. If any of the activities are already executing, then they are
  withdrawn. The activities need not be a connected subset of the overall
  process model."
- **Mechanics.** Declare the region; decide between withdrawing before start
  and halting a running activity; make cancellation guaranteed where it must
  be. WFCP, the race: "cancellation is not guaranteed and it is possible that
  the activity will continue executing to completion. In effect, the
  cancellation vs continuation decision operates as a deferred choice with a
  race condition". The canceller: "ensure that the cancelling activity is the
  last of those to be processed (i.e. the last to be terminated)". The outcome:
  "cancellation of a executing case must be viewed as unsuccessful completion of
  the case."
- **Obligations.** *Moved* to the designer: declaring the region and the
  guarantee. *Moved* to the engine: reaching every current and future instance
  in the region, which needs an integrated state; where engines restrict it, the
  region must be a connected sub-process or a single scope.
- **Costs and limits.** WFCP, on building it from bypass activities: "the
  overall process model is likely to become intractable for cancellation regions
  of any reasonable scale".
- **Contributes to.** *Inference.* A new `missing-decision` entry, with
  `state-a-failure-rule-for-a-remote-call` as its call-scale neighbour.
- **Evidence.** T and A, as CC-60. WFCP finds one notation with complete
  support: "UML 2.0 Activity Diagrams are the only offering examined which
  provides complete support".

#### CC-63 Bind exception handling to nested scopes, outside the normal flow, with the most specific scope winning

**New.** The workflow exception catalogue separates exceptional handling from
the process model and binds each handler to a task, a scope, a block, a process
or the whole environment, for one type of exception; the most specific binding
wins. Each handler states three things: what happens to the failed item, to the
rest of the case and by way of recovery. *Inference:* the move gives every
failure an owner by scope, which the catalogue's failure-rule entry does for
one remote call only.

- **Sources.** WFEX: BPM-06-04 §3 to §5 and the site's pages (full).
- **Kinds.** `missing-decision`.
- **Before.** WFEX: "the process model should depict the normal sequence of
  activities associated with a business process and should aim to present these
  activities precisely without becoming overburdened by excessive consideration
  of unexpected events".
- **Mechanics.** WFEX: "Exception handling strategies are able to be bound to
  one of five distinct workflow constructs: individual tasks, a scope (i.e. a
  group of tasks), a block, a process (i.e. all of the tasks in a process
  model) and a workflow (i.e. all of the process models in a given workflow
  environment). The binding is specific to one particular type of exception".
  Each strategy is a triple: "How the work item will be handled; How the other
  work items in the case will be handled; and What recovery action will be
  taken".
- **After.** WFEX: "Exception handling strategies defined for more specific
  constructs take precedence to those defined at a higher level".
- **Obligations.** *Moved* to the scope's handler: the exception. *Moved* to
  the designer: naming compensation tasks. *Kept* outside the scheme: types not
  anticipated, since "It is only possible to specify handlers for expected
  types of exception".
- **Costs and limits.** Rollback of data may be impossible: the resource
  catalogue's Redo says "it is generally not possible to wind back the state of
  data elements" (§4.10). The scheme is proposed, not evaluated.
- **Contributes to.** *Inference.* A new entry; or a generalisation of
  `state-a-failure-rule-for-a-remote-call` from one call to a scope hierarchy.
- **Empty.** No measurement.
- **Evidence.** A: a literature review and a survey of eight offerings, which
  found that "Only deadline expiry enjoys widespread support".

### 3.6 `caller-obligation`

#### CC-30 Deduplicate at the receiver: what the sources add

**Duplicates `put-distribution-in-the-interface`**, whose predicate requires
that "the service can recognise a repeated request by a caller-supplied key",
and the consumer clause of `transactional-outbox`. The mining adds the state
the receiver must keep, one alternative and one limit.

- **Sources.** HEL07 (§5; full); MIO: Idempotent Consumer and the author's post
  (full); POSD: Idempotent Receiver (chapter 15; summary); DDDR: Domain Events
  (p. 13; full).
- **Kinds.** `caller-obligation`.
- **Obligations.** *Moved* to the receiver's business logic, as state. HEL07:
  "To ensure the idempotent processing of messages that are not naturally
  idempotent, the entity must remember they have been processed. This knowledge
  is state." and "Duplicate elimination could certainly be built into the
  scale-aware parts of the application. So far, this is not yet available."
- **Alternatives.** A naturally idempotent message. MIO's post: "Whether or not
  a message handler is naturally idempotent depends on the details of the
  business logic." An event carrying the current balance is idempotent, one
  carrying only the debit is not.
- **Costs and limits.** Broker guarantees do not discharge it. MIO: "the
  guarantee only applies to Apache Kafka messaging." and "The message handler
  will still execute the database transaction repeatedly." POSD adds the
  receiver's obligations to expire saved responses and remove clients
  (sub-section titles; text not read).
- **Contributes to.** *Inference.* `put-distribution-in-the-interface`: the
  naturally idempotent message as an alternative; the expiry obligations as a
  row. **Conflicts with `make-updates-commute`** in part: absolute values make a
  handler idempotent but do not commute, deltas commute but are not idempotent
  (§4.12).
- **Evidence.** A for all four.

#### CC-31 Check requests at the edge of a trust region, and let the interior trust them

**Specialises `carry-the-guarantee-in-the-value` and
`assign-obligation-to-its-authority`.** Wirfs-Brock partitions a design into
regions within which objects trust each other and puts the checks at the
region's edge. The first entry carries a checked fact in the value; the second
gives each condition to the party with authority. The trust region adds the
placement rule for a boundary and the outbound side.

- **Sources.** WB: trust regions (tutorial notes pp. 31 to 32; full). RI: Fail
  Fast's placement rule (CC-35). NERI: the API gateway's edge checks (§4.2;
  full).
- **Kinds.** `caller-obligation`.
- **Mechanics.** WB: "Carve your software into regions where “trusted”
  communications occur. Objects in the same trust region communicate
  collegially" and "an object that receives a message from an “outsider” may
  make initial checks, then only pass along known good requests to others."
- **Obligations.** *Moved* to the edge: validation. *Removed* from the interior
  ("Objects deep inside a trust region can be designed to not check for
  well-formed or timely requests", the slide's line joined). Outbound, to an
  untrusted collaborator, an object "may need to: • Pass along a copy instead of
  sharing data • Check on conditions after the request completes • Employ
  alternate strategies when a request fails". NERI moves edge obligations to the
  gateway: "rather than implementing end-user authentication or throttling in
  each microservice, these can be implemented once for the whole application in
  the API gateway".
- **Contributes to.** *Inference.* `carry-the-guarantee-in-the-value`: the
  region's edge as where construction is restricted; `assign-obligation-to-its-authority`:
  the outbound copies and post-checks as the case where the authority is
  outside the region.
- **Evidence.** A.

### 3.7 `joint-verification`

#### CC-40 Keep state and iteration in a verified library: the primary read

**Evidence upgrade and field contributions for
`keep-state-and-iteration-in-a-verified-library`**, which reads Vigor through
CR D5 and CR-A. The register read both papers. They add the measured costs,
the developer roles, the trusted base, one stated precondition the entry lacks,
and the change between the two papers that removed the NF-specific validator.

- **Sources.** VIGOR: VigNAT (SIGCOMM 2017) §1 to §8 and Vigor (SOSP 2019) §1
  to §7 (full, the authors' copies).
- **Kinds.** `joint-verification`.
- **Before (additions).** VIGOR states three conditions: systems that "(a)
  consists of an event handling" loop computing a new state from an input and
  an old state (the formula is broken in the extraction), "(b) can be cleanly
  separated into stateful code and stateless code", and "(c) whose functional
  specification can be written naturally in terms of these commonly used data
  structures". The entry has the first two in its own words; the third is
  absent.
- **Mechanics (additions).**
  - The specification uses the library's vocabulary. VIGOR: "the primitives used
    by NF specs ought to be at the same level of abstraction as those provided by
    libVig." and the result: "instead of automating the human task of proving
    refinement from high-level abstract state to low-level implementation state,
    in Vigor we remove the need for doing it in the first place."
  - Ownership at the interface. VIGOR: "Stateless code can copy pointers, assign
    them, compare them for equality, but not dereference them. Vigor
    automatically checks that stateless code obeys this discipline".
- **Obligations (additions).**
  - *Moved* to three roles: "libVig developers, standards developers who write
    contracts in formal logic to specify public standards, and NF developers".
  - *Moved* to the developer: linking implementation state to the
    specification's state ("Vigor requires NF developers to explicitly link the
    persistent state in the NF implementation ... with the corresponding
    abstract state in the NF specification.").
  - *Kept* in the trusted base: "the Vigor toolchain (the Clang LLVM compiler,
    VeriFast, KLEE, and our own Validator) and the environment in which the NF
    runs (DPDK, device drivers, OS kernel, BIOS, and hardware)".
  - *Dropped*: concurrency. "Vigor 1.0 can only verify single-threaded NFs".
- **Costs and limits (additions).**
  - Measured: the library is "2.2 KLOC of C, 4K lines of pre- and
    post-conditions and accompanying definitions, and 21.8K lines of proof code
    (inlined annotations). The human effort of writing the proof is about 2
    person-months."; performance "similar latency and less than 10% throughput
    penalty".
  - Existing code: "We do not have yet experience with applying Vigor to mature,
    legacy code. Such software often has state handling code sprinkled
    throughout, so refactoring it to put all state in libVig data structures
    could be challenging."
  - A cost of the shared vocabulary: "An NF developer implementing this spec
    must also use the map abstraction in their implementation."
- **Counter-case.** The first paper's validator was specific to one function:
  "it assumes that the NF’s state is keyed on a 5-tuple network-flow
  structure. This makes the Validator in the VigNAT approach NF-specific". The
  second paper replaced it by the shared-vocabulary rule.
- **Contributes to.** *Inference.* `keep-state-and-iteration-in-a-verified-library`:
  condition (c) as a precondition; the shared vocabulary as an Application step
  and a force (it removes a refinement proof and constrains the
  implementation); the roles and trusted base as obligation rows; the
  legacy-code limit as a transition contraindication; the measured costs as
  Evidence; the counter-case under Check and recovery.
- **Evidence.** T (mechanised proofs, VeriFast and exhaustive symbolic
  execution) and R (five network functions, measured effort and performance),
  all by the authors.

#### CC-41 Separate fault tolerance from application behaviour: the primary read

**Evidence upgrade for `separate-fault-tolerance-from-application-behaviour`**,
which already cites Fonseca et al. through CR-A and names the shim. The
register read Verdi, its Raft follow-up and Fonseca et al. The primaries
correct one impression the survey reading can leave, and add the dropped
guarantee.

- **Sources.** VERDI: PLDI 2015 §2 to §9 and CPP 2016 §1 to §7 (full).
  FONSECA17: findings (full). POSD: Replicated Log's known uses (index).
- **Kinds.** `joint-verification`.
- **After.** VERDI: "Verdi eases the verification burden by enabling the
  developer to first verify their system under an idealized fault model, then
  transfer the resulting correctness guarantees to a more realistic fault model
  without any additional proof burden."
- **Obligations (additions).**
  - *Dropped:* liveness and byzantine faults. "Verdi currently supports
    verifying safety properties, but not liveness properties, and none of Verdi’s
    network semantics currently capture Byzantine fault models."
  - *Moved*, at first, to assumptions: in the first paper the Raft transformer's
    proof "consisted of about 5000 lines and assumed several nontrivial
    invariants of the Raft protocol"; the follow-up discharged them: "530 lines
    of code and 50,000 lines of proof, excluding code from the core Verdi
    framework" and "90 system invariants".
  - *Dropped*, for primary-backup: automatic fail-over; "the developer assumes
    that machine crashes require manual intervention."
- **Costs and limits.** The follow-up's lesson on proof upkeep: "while
  developing our first proof of a Raft invariant, changing the plan ... meant
  updating nearly every line of the proof constructed so far." Its five
  recommendations are instruments (§5.1).
- **Evidence on where the moved obligations failed.** FONSECA17: "these
  assumptions referred to a small fraction of the trusted computing base,
  mostly at the interface of verified and unverified components." and "No
  protocol bugs were found in the verified systems." The entry has this; the
  primary adds the case: Verdi's server "wrongly assumed that the recv system
  call would return the entire request in a single invocation."
- **Contributes to.** *Inference.* The entry: the dropped liveness and byzantine
  guarantees as an obligation row; the assumed-then-discharged invariants as a
  cost (the transformer's proof is not paid in the first application); the
  `recv` case as Evidence for the shim row.
- **Evidence.** T (Coq proofs) and R (the authors' systems); M for FONSECA17,
  three verified systems studied by a group that includes a Verdi co-author.

#### CC-42 Verify in thin layers: the primary read, and one layer rule

**Evidence upgrade and field contributions for
`verify-in-thin-layers-one-state-view-each`**, which reads CertiKOS through
CR-A and already records the duplicated invariant proofs. The register read
both papers. They add the rule that makes a layer a layer, two layer kinds
that divide the proof, the counter-case that the code did not follow the
calculus, and a deadlock rule that falls out of the layering.

- **Sources.** CERTIKOS: POPL 2015 §1 to §8 and OSDI 2016 §1 to §5 (full).
- **Kinds.** `joint-verification`; `dependency-tangle` (strict layering).
- **Before (addition).** CERTIKOS, the rule: "Each interface should come with a
  single abstract state (abs) used by its primitives; and its client can only
  access the same abs throughout its execution." and "Layers are introduced to
  limit interaction among different modules: only modules with identical state
  views ... can be composed horizontally."
- **Mechanics (additions).**
  - Two layer kinds. "The getter-setter pattern establishes memory abstraction
    by introducing new abstract states and erasing the corresponding memory
    permissions for the overlay." and "The abs-fun pattern implements key
    functionalities, but does not introduce new abstract state." For the
    second, "the proof of refinement is trivial. The main task for the abs-fun
    pattern is to verify the code".
  - A rule of thumb: "Abstract in minimal steps, specify full behavior, and hide
    all underlying details."
  - Concurrency, layer by layer: "We can impose specific invariants over the
    environment contexts (i.e., the “rely” conditions) and use them to ensure
    that per-CPU or per-thread reasoning can be soundly composed".
- **Obligations (additions).** *Kept* in the trusted base: "943 lines of code
  used to specify the lowest layer axiomatizing the hardware machine model, and
  450 lines of code for the specification of the abstract system call
  interfaces. These are in our trusted computing base." *Moved* to an
  assumption, for progress: "we must assume that the multicore hardware (or the
  OS scheduler) always generates a fair interleaving".
- **Costs and limits (additions).**
  - The counter-case: "the current code base does not yet reflect the calculus
    presented in Sec. 3 in its entirety. Notably, vertical composition is done at
    the level of the whole-machine contextual refinements".
  - Effort: "The planning and development of mCertiKOS took 9.5 person months
    plus 2 person months on linking and code extraction. With the infrastructure
    in place, mCertiKOShyp only took 1.5 person months"; concurrency "took less
    than 2 person years".
  - The deadlock rule, a benefit: "in this layered approach, it is not possible
    that a thread holding a lock defined at a lower layer tries to acquire
    another lock introduced at a higher layer ... This implicit order of lock
    acquisitions prevents deadlocks in mC2."
- **Contributes to.** *Inference.* The entry: the single-state-view rule as a
  precondition; the two layer kinds and the rule of thumb as Application steps;
  the counter-case and effort figures as Evidence; the lock rule as a benefit
  in Forces, or as its own thin candidate (a lock hidden in the layer that
  introduces it, so acquisition order follows layer order), which would sit
  beside `slice-into-levels`.
- **Evidence.** T (Coq proofs) and R (the kernels and their measured effort),
  by the authors.

#### CC-44 Partition under one separation mechanism: the primary read

**Evidence upgrade for `partition-components-under-one-separation-mechanism`**,
which cites Rushby 1999 through CR-A. The register read the 1981 paper and the
1999 report. They add the principle's statement, a way to reduce a verification
problem, the minimal-kernel moves and a change of scope between the two.

- **Sources.** RUSHBY: SOSP 1981 §1 to §4 and the 1999 NASA/FAA report §2, §3
  (full; author's copies).
- **Kinds.** `joint-verification`.
- **Mechanics (additions).**
  - The principle. RUSHBY: "It is proposed that secure systems should be
    conceived as distributed systems in which security is achieved partly
    through the physical separation of their individual components and partly
    through the mediation of trusted functions performed within some of those
    components."
  - The kernel holds no policy: "The purpose of a security kernel is simply to
    allow such a 'distributed' system to actually run within a single
    processor; policy enforcement is not the concern of a security kernel."
  - The contract for tenants (1999): "The behavior and performance of software
    in one partition must be unaffected by the software in other partitions."
- **Obligations (additions).** *Moved* to each component: "The task of the
  system designer is then to identify and formulate the security properties
  that must be required of each component individually so that, in combination,
  they enforce the security policy required of the system overall." *Removed*
  from the kernel, by restricting the design: devices are owned by partitions
  and DMA is excluded, so "almost all responsibility for I/O can be removed from
  the SUE".
- **Costs and limits.** RUSHBY 1999 restricts freedom on purpose: "design
  freedom in these dimensions is curtailed when partitioning is a primary system
  goal. This is not necessarily a bad thing, however, because the restrictions
  imposed by partitioning are exactly those that prevent unexpected interactions
  among system components thereby promoting compositionality".
- **Conflicts.** The 1981 kernel treats denial of service as out of scope;
  the 1999 report makes temporal partitioning a requirement (§4.11).
- **Contributes to.** *Inference.* The entry: the 1981 principle and the
  policy-free kernel as its origin; the per-component property task as an
  Application step; the minimal-kernel moves as an example; the change of scope
  as Evidence that the timing obligation is domain-dependent.
- **Evidence.** A (argument and one kernel of "about 5K words") for 1981; A
  (review) for 1999.

#### CC-45 Keep protocol message forms disjoint: the primary read

**Evidence upgrade for `keep-protocol-message-forms-disjoint`**, which reads
Guttman and Thayer through CR D18. The register read the paper; it adds the
two realisations and a worked failure.

- **Sources.** GT00 (full; the author's copy; the MITRE copy blocked).
- **Kinds.** `implicit-composition`; `joint-verification`.
- **Mechanics.** GT00: "One way to arrange for this is to give each protocol
  some distinguishing value, such as a number; that number may then be included
  as part of each plaintext before encipherment." and "Another way to achieve
  disjoint encryption is to ensure that different protocols never use the same
  key, although this may be expensive or difficult to arrange."
- **Evidence the entry lacks.** A worked failure: in the original
  Neuman–Stubblebine pair "the corresponding multiprotocol strand space does not
  have disjoint inbound encryption. Indeed, the penetrator can use a session of
  the re-authentication protocol to complete a responder strand in a bundle with
  no initiator"; the corrected version satisfies the condition.
- **Contributes to.** *Inference.* The entry: the key-separation realisation as
  an alternative with its cost; the Neuman–Stubblebine case as a counterexample
  for its Examples (the entry's own examples are invented).
- **Evidence.** T (proof in strand spaces), with one published case.

#### CC-46 Put algorithmic complexity in leaf functions with contracts, and keep upper levels as call sequences

**New, thin.** An industrial report on formal contracts for avionics C code
found that callers' specifications repeated their callees', and proposed
placing all algorithmic complexity at the leaves of the call hierarchy, with
formal contracts only there and upper levels reviewed. CR records this as D28.
No admitted entry holds it. `state-pre-and-postconditions` gives every
operation a contract; this restricts where contracts are needed by
restructuring the code. *Inference:* the move trades proof at upper levels for
review, by making upper levels simple enough to review.

- **Sources.** DOR15: §5, §6.4, §9 (full; arXiv).
- **Kinds.** `joint-verification`; `shared-decision`, since the caller's
  specification restating its callee's is a decision held twice.
- **Before.** DOR15: "It is an example of specification proliferation where
  higher level functions partially repeat and aggregate those of lower level
  functions. It leads to redundancy in the specifications which in turn leads to
  a higher maintenance effort, and it counteracts to a certain extent the well
  established information hiding heuristic."
- **Mechanics.** DOR15: "move all algorithmic complexity to the lowest levels of
  the call hierarchy and use formal specifications only at these levels. The
  higher level functions should have simple logic (at best, only call
  sequences) that can be easily verified by code review."
- **Obligations.** *Moved* to the leaves: formal proof. *Moved* to review: the
  upper levels' conformance. *Removed:* repeated specification at upper levels.
- **Costs and limits.** The upper levels are reviewed, not proved. A related
  finding pulls against hiding: a module's internal state had to be exposed as
  a ghost variable, "turning parts of the module inside out".
- **Alternatives.** DOR15: "keeping the call hierarchy as flat as possible (e.g.
  by avoiding input values from subroutine calls). However, this might not be
  possible for large and complex programs." and shared predicates.
- **Contributes to.** *Inference.* A thin new entry, or a contraindication of
  `state-pre-and-postconditions` (specification proliferation) with this move as
  the alternative.
- **Empty.** No evaluation: the study could not prove all obligations ("We were
  not able to prove all generated proof obligations").
- **Evidence.** R, one small case, proposed and not evaluated.

#### CC-47 Decompose a system contract into compatible sub-contracts, and check the decomposition once

**New.** The contract meta-theory proves that if the composition of
sub-contracts refines the system contract, and the sub-contracts are
compatible, then parts built independently to their own sub-contracts compose
into a correct system, with no check of the composed implementations. Each
part's team may refine further without re-checking the others. No admitted
entry holds the move: `split-a-joint-check-along-small-tight-interfaces`
checks implementations against assumptions, and
`converge-an-interface-from-both-sides` revises one interface against both
sides. *Inference:* the decomposition step carries the integration proof, once,
at the level of contracts.

- **Sources.** CSD: the 2018 monograph §2.1, §4.3 to §4.6, §8.6, §9.4, §12 and
  RR-8147 §IV, §V, §XI (full for those sections).
- **Kinds.** `joint-verification`; `implicit-composition`, since compatibility
  is the composition's own obligation.
- **Before.** CSD: "a recurrent reason for failures causing deep iterations
  across supply chain boundaries rests in incomplete characterizations of the
  conditions for use and environment of the system to be developed by the
  supplier".
- **Mechanics.** The decomposer writes the system contract, chooses
  sub-contracts and checks the refinement and compatibility; each sub-contract
  goes to a team. CSD: "To ensure that independent development will" ... "not
  lead to integration problems, it is enough to verify that" the composition of
  sub-contracts refines the system contract (RR-8147 §V-D).
- **After.** CSD: "Compatible contracts can be independently implemented" and
  "Thus, compatible contracts can be independently refined". A supplier "has all
  the needed information to develop its sub-system in a way that subsequent
  system integration will be correct".
- **Obligations.** *Removed:* integration-time verification of composed
  implementations. *Moved* to the decomposer: the choice of sub-contracts and
  the one contract-level check. *Kept* with each team: its part against its own
  sub-contract. *Kept* global, not decomposable: shared resources. CSD: "That G
  is met will remain valid for any legal environment of C and any implementation
  of C0 . Schedulability, however, is only ensured by the most permissive
  environment of C and implementation of C0" (as extracted).
- **Costs and limits.** The split is the designer's: "Obtaining the three
  subcontracts C1 , C2 , and C3 , is the art of the designer"; for the automated
  variant, "We offer no formal guideline". Keep each step small: "the
  decomposition of a given contract into a parallel composition of subcontracts
  should not involve a large number of them. This will mitigate the risk of
  state explosion". Regrouping is safe only one way: "contract composition is
  not associative in general, but only sub-associative".
- **Alternatives.** Compositional verification of the implementations, which
  "typically gives raise to state explosion"; circular assume–guarantee
  reasoning, which avoids composing contracts but does not address
  compatibility.
- **Contributes to.** *Inference.* A new `joint-verification` entry;
  `split-a-joint-check-along-small-tight-interfaces`: an `alternative-to` row
  where the parts are not yet built; `partition-components-under-one-separation-mechanism`:
  the schedulability limit as a shared force.
- **Empty.** No measurement of integration effort saved: "no data points on
  reduction of design time and/or integration time are publicly available".
- **Evidence.** T (the meta-theory's properties, proved); R for the industrial
  claims, which the authors report second-hand: "These tools are currently
  deployed in actual development processes in some 20 companies world wide".

#### CC-48 Derive the contract of the missing part from the system contract and the parts that exist

**New, thin.** The same meta-theory defines the quotient: given the system
contract and the contract of parts that already exist, the greatest contract
the missing part may meet such that the whole still refines the system
contract. *Inference:* the move fits a new part around existing ones by
derivation rather than by negotiation; it bears on existing systems, where most
parts exist.

- **Sources.** CSD: §1.4, §4.5 (2018); §IV-B1, §V-E, §VIII-B/C (RR-8147) (full).
- **Kinds.** `joint-verification`; `transition-obstacle` where the existing
  parts constrain the new one.
- **Mechanics.** CSD: "Given a system-wide contract C and a contract C1 that
  specifies pre-existing components and their interactions, the quotient
  operation C/C1 defines the part of the system-wide contract that still needs
  to be implemented".
- **Obligations.** *Moved* to the missing part: what the system needs and the
  existing parts do not give. "It formalizes the practice of “patching” a
  component to make it behave according to another specification".
- **Costs and limits.** The quotient does not exist in every theory: "No Least
  Upper Bound and no quotient are known for A/G contracts". The authors rank it
  "an additional, less essential but still useful concept".
- **Contributes to.** *Inference.* A thin new entry, or a variant of CC-47.
- **Evidence.** T.

#### CC-49 State environment assumptions: what the contract theory adds

**Field contributions to `state-environment-assumptions` and
`restate-a-requirement-in-observable-terms`.** The meta-theory and its
industrial case add four rules to the assume–guarantee interface.

- **Sources.** CSD (as CC-47); PSP: the three Filter records in the survey data
  (full).
- **Kinds.** `caller-obligation`; `requirement-coupling`.
- **Mechanics (additions).**
  - Requirements are split by owner. CSD: "Some requirements are under the
    responsibility of the system under development ... Other requirements are
    not under the responsibility of the system", and assumptions are kept, not
    deleted.
  - Viewpoints conjoin guarantees and keep assumptions separate: "assumptions
    must not be conjuncted".
  - Platform assumptions are made explicit as vertical contracts: "When design is
    being performed at a considered layer, implicit assumptions regarding other
    layers (e.g., computing resources) are typically invoked by the designer
    without having these explicated".
  - Strong and weak assumptions: "legal environments are constrained by strong
    assumptions only, whereas the conjunction of strong and weak assumptions is
    required to guarantee G".
- **Evidence.** CSD's practitioners' figure: "70-80% of the requirements can be
  expressed using the style we have developed here" (second-hand). PSP's survey
  holds three assume–guarantee specifications of a framework and its
  call-backs, the one place the property-pattern material places an obligation
  on a party: "Acquired locks are released assuming that callbacks return".
- **Contributes to.** *Inference.* `state-environment-assumptions`: the
  requirement split and the strong/weak distinction as Application steps;
  vertical contracts as a precondition (a platform assumption is an environment
  assumption); `restate-a-requirement-in-observable-terms`: the
  responsibility split as evidence.
- **Evidence.** T (CSD's theory); A for the methodological claims.

#### CC-50 Keep each parallel composition equivalent to one serial order

**New.** The structured parallel-programming catalogue builds every parallel
pattern so that its result equals that of a specific serial execution, which
lets a program be reasoned about, tested and debugged serially and lets the
implementation choose its grain. The older catalogue reaches the same rule for
divide-and-conquer and for incremental loop parallelisation. No admitted entry
holds it: `take-concurrency-out-of-the-verified-scope` removes concurrency from
the checked part; this keeps concurrency in the implementation and removes it
from the semantics. *Inference:* the move restricts composition to patterns
whose meaning is serial, so a property is checked once, on the serial reading.

- **Sources.** SPP: McCool 2010 §I to §VII and Pro TBB chapters 8 and 16 (full;
  the book not read). PPP: Divide and Conquer (PLoP 2002; full). OPL: Loop
  Parallelism (page; full; **secondary** for PPP's book).
- **Kinds.** `joint-verification`; `step-coordination`.
- **Before.** SPP: "threads share a strong resemblance to goto in their
  flexibility but also their lack of structure ... it becomes impossible to
  isolate the effect of one part of a program's code from another."
- **Mechanics.** SPP: "one desirable property that structured parallel patterns
  should possess is deterministic semantics that are consistent with a specific
  serial ordering of the program". Map requires purity: "a map function (the
  independent work parts) must be 'pure' in the sense that it must not modify
  shared state." Scatter states its write rule by variant (priority, merge,
  permutation, atomic). PPP, for divide and conquer: "program correctness is
  independent of whether the subproblems are solved sequentially or
  concurrently". OPL: "Incrementally apply transformations, ensuring serial
  equivalence at each step."
- **After.** SPP: "Serial consistency allows this to happen automatically
  without changing the result of the program."
- **Obligations.** *Removed:* reasoning about interleavings, for every
  deterministic pattern. *Moved* to each pattern's precondition: purity for map,
  associativity for reduce. *Moved* to the implementation: grain and schedule.
  *Dropped*, deliberately, in the nondeterministic patterns: atomic scatter,
  which "only guarantees that one result will survive", and branch-and-bound.
- **Costs and limits.** Floating point breaks the associativity reduce relies
  on: "a global addition using floating-point numbers will be nondeterministic
  due to rounding variations." A deterministic reduce restores it per machine
  only and "sacrifices some flexibility to do so". Hidden sharing breaks purity
  invisibly: "Hidden shared data can be present when using complex data
  structures".
- **Alternatives.** Explicit threads with synchronisation (OPL's mutual
  exclusion and point-to-point synchronisation, §5.1).
- **Contributes to.** *Inference.* A new `joint-verification` entry;
  `take-concurrency-out-of-the-verified-scope` and `make-updates-commute`:
  `alternative-to` and `composes-with` rows.
- **Empty.** No measurement of defect reduction.
- **Evidence.** A for all three; X only for Pro TBB's speedup comparison of the
  two reduce forms.

### 3.8 `shared-decision`

#### CC-55 Give a rule or a value that several modules share a module of its own

**Duplicates `hide-a-changeable-decision`**, which already cites Parnas,
Clements and Weiss (through `catalogue-forces` CF-01) and the A-7E design. The
mining adds the module guide's rules for shared behaviour, shared values and
global modes, and its documented exception for a secret that must leak.

- **Sources.** PCW: Shared Services, System Value, Mode Determination,
  Extended Computer, Restricted and Hidden Modules (ICSE 1984 edition, pp. 410
  to 415; full).
- **Kinds.** `shared-decision`.
- **Mechanics.** PCW: "we have identified a set of modules, each of which hides
  an aspect of the behavior that applies to two or more of the outputs." and
  "The secrets of a System Value submodule are the rules in the requirements
  that define the values that it computes."; a value's owner also signals its
  changes: "Each System Value submodule is also responsible for signaling events
  that are defined in terms of the values it computes."; shared information goes
  to the enclosing module: "Information that applies to more than one device is
  considered a secret of the Extended Computer".
- **Alternatives: when a secret cannot be confined.** PCW: "We found that it was
  not always possible to confine information to a single module in a real
  system." The module that reveals it is marked restricted: "To reduce the cost
  of software changes, the use of modules that provide such information is
  restricted. Restricted interfaces are indicated by "(R)" in the Guide." The
  cost is stated: "programs that use it may have to be revised if the avionics
  computer is replaced by another computer."
- **Obligations.** *Moved* to the owning module: the shared rule and its change
  events. On the restricted branch, *moved* to the few users: accepting
  revision when the secret changes.
- **Contributes to.** *Inference.* `hide-a-changeable-decision`: the restricted
  interface as a contraindication with its alternative (a declared, restricted
  leak in place of full hiding); the change-signalling duty as an Application
  step.
- **Evidence.** A; the authors call their conclusions "tentative as they have
  not been confirmed by the production of a running program."

### 3.9 `logic-effects`

#### CC-58 Restrict the paths between a controller and what it controls: read-only sensing, write-only acting

**Field contribution to `separate-calculation-from-effects` and
`purposeful-ports`.** OPL's Process Control isolates sensor interfaces,
actuator interfaces and the control policy, and fixes the direction of every
path between them.

- **Sources.** OPL: Process Control (page; full).
- **Kinds.** `logic-effects`.
- **Mechanics.** OPL: "The only paths of information between the process and
  the controller are the sensors and the actuators. Information travels from
  the sensors to the controller (read only), and from the controller to the
  actuators (write only)."
- **Obligations.** *Removed:* any other coupling between controller and
  process. *Dropped:* failure handling. OPL: "the Process Control pattern itself
  makes no provision for hardware failures."
- **Contributes to.** *Inference.* `purposeful-ports`: the direction rule as a
  port contract (an observation port, a command port); the dropped failure
  provision as a reason to compose with a failure rule.
- **Evidence.** A.

### 3.10 Unmapped: structures whose driver has no vocabulary key

The rows below are driven by scale, performance, resilience or organisation.
The vocabulary has no key for these, as the three earlier registers found
(`catalogue-moves` CM-U rows, `catalogue-forces` CF-U rows, `catalogue-smells`
CS-U1 to CS-U4). Each is recorded with the obligation it places, because the
placements recur in the candidates above.

#### CC-U1 Partitioning, placement and scaling

- **Sources.** POSD: Fixed Partitions, Key-Range Partitions, Follower Reads,
  Request Batch, Request Pipeline (summaries). NERI: add service discovery, add
  message router, package each service in its own container (§4.1, §4.2; full).
  CRDTO: non-uniform replication (full). OPL: Graph Partitioning (page; full).
- **What they place.** POSD's partition table has one owner: the mapping of
  data to partitions is fixed, and "Logical partitions are mapped to the
  cluster nodes. Even if cluster nodes are added or removed, the mapping of data
  to partitions doesn't change."; follower reads drop freshness for read
  throughput; discovery moves instance locations from callers to a registry.
- **Bears on.** CC-07 (follower reads are a replica read), CC-19 (the core owns
  the partition table).
- **Evidence.** A.

#### CC-U2 Resilience and runtime protection

- **Sources.** RI: Steady State, Let It Crash, Shed Load, Governor, Use Caching
  Carefully (extracts, slides, blog, interview; Steady State full, the rest
  names or secondary). POSD: Clock-Bound Wait (summary). The bulkhead reading
  of CC-37.
- **What they place.** Steady State moves purging to the data's owner:
  "Maintaining logical integrity, especially if you use an ORM tool, requires
  the application to purge its own data." Let It Crash moves recovery to a
  supervisor (the author's blog, without the name: "A system built from these
  fault-intolerant modules will include supervisor capabilities to restart
  exited modules."). Clock-Bound Wait moves ordering onto an assumed bound on
  clock skew.
- **Bears on.** Steady State's owner rule is `one-owner-for-cleanup` at the
  scale of stored data (*inference*; a field contribution if admission maps
  it).
- **Evidence.** R for RI; A for POSD.

#### CC-U3 Parallel speed-up strategies

- **Sources.** OPL's algorithm and implementation strategies (Task and Data
  Parallelism, Pipeline, Speculation, Master-Worker, Task queue, SPMD, Fork-Join,
  Loop Parallelism); PPP's Algorithm Structure and Supporting Structures
  patterns not carried above; SPP's Map, Stencil, Gather, Pack, Workpile,
  Branch-and-Bound, Pipeline.
- **What they place.** Each chooses how work is divided for speed. The
  ownership and ordering disciplines they carry are recorded as CC-08 (sharing
  classes), CC-21 (phase boundaries), CC-50 (serial equivalence) and CC-10
  (actors, single writers). Pipe-and-Filter's stateless stages duplicate
  `split-into-phases` (*inference*).
- **Evidence.** A.

#### CC-U4 Organisation and resources

- **Sources.** WFRP: the resource patterns, among them Separation of Duties,
  Case Handling and Retain Familiar (full for 16). NERI: split teams by service
  (§4.4; full).
- **What they place.** Case Handling gives one resource a whole case, which
  the resource report says "potentially removes the opportunities ... for
  executing work items in parallel"; NERI: "The solution is to split teams by
  microservice, rather than by technology layer".
- **Evidence.** A.

## 4. Where the obligations go, and where the sources disagree

§4.1 to §4.6 collect the Obligations fields of §3 by destination, because the
admission step writes each entry's obligation table and the same destinations
recur. Every grouping is this register's inference. §4.7 to §4.12 record the
disagreements and the sources' own inconsistencies.

### 4.1 The destinations

| Destination | What arrives there | Candidates |
|---|---|---|
| Nowhere: removed by restricting the design | Cross-unit atomicity (one unit per transaction); coordination on confluent pairs; races on read-only, local or accumulated data; ordering inside a phase; interleavings in a serial-equivalent pattern; I/O mediation in a kernel with owned devices | CC-01, CC-05, CC-06, CC-08, CC-11, CC-12, CC-21, CC-44, CC-50 |
| A single owner of the state | Every true invariant of a unit; every write to a store; every decision for a replica group | CC-01, CC-04, CC-10 |
| A part built and proved once | Data-structure contracts (a library); fault tolerance (a transformer); a layer's simulation proof; convergence (a type and a network model); separation (a kernel) | CC-15, CC-40, CC-41, CC-42, CC-44 |
| A coordinator or a core | A flow's state and errors; cluster-wide decisions; the late point of an accumulation; a synchronising join's knowledge, on the global route | CC-14, CC-19, CC-25, CC-60 |
| A medium | Who is told and delivery; buffering of signals | CC-26, CC-64 |
| The caller or client | Outcome discovery; retries after a refusal or a lock; read-your-writes context; idempotency keys; degraded modes | CC-20, CC-30, CC-35, CC-36, CC-17 |
| The receiver | Deduplication state; per-partner activity state | CC-16, CC-30 |
| The designer, with no guideline | The local rule that implies a global invariant; the segmentation; the split into sub-contracts; the follow-up's owner; the cancellation region | CC-03, CC-05, CC-47, CC-62 |
| A stated assumption or a trusted base | The invariant list's completeness; the network model; clock bounds; fair interleaving; the shim, the toolchain and the hardware model | CC-11, CC-15, CC-40, CC-41, CC-42, CC-U2 |
| Dropped | Freshness; immediacy of a cross-unit rule; a specific chosen value; concurrent writes under last-writer-wins; liveness; byzantine faults; automatic fail-over; the outcome in a response; failure handling in process control | §4.6 |

### 4.2 Removal by restriction, and what each restriction refuses

Each removal is bought by refusing something, and the sources name it:

- One unit per transaction refuses atomic use cases across units; VER moves
  the matching obligation onto the user interface.
- The local rule that implies a global invariant refuses operations the
  invariant would allow: CRDT, on its counter rule, "However, this may be too
  strong."
- Confluent restatements refuse a caller's chosen value or a concurrent
  insertion under a delete (CC-12).
- Serial-equivalent patterns refuse hidden sharing and non-associative
  combines (CC-50).
- The separation kernel refuses DMA and dynamic device ownership (CC-44).

*Inference:* the catalogue's requirement field should be read on every one of
these, because the refused behaviour can be a published one.

### 4.3 Obligations moved to a part proved once: what the move cost where it was measured

| Part | Measured cost | Source |
|---|---|---|
| A verified data-structure library | 2.2 KLOC of C, 21.8K lines of proof, about 2 person-months | VIGOR (CC-40) |
| A verified consensus transformer | 530 lines of code, 50,000 lines of proof, 90 invariants, after a first paper that assumed them | VERDI (CC-41) |
| A certified layered kernel | 9.5 person-months, then 1.5 for a variant; concurrency under 2 person-years | CERTIKOS (CC-42) |
| Convergence, network model and types | 620 lines (network), 380 (abstract proof), 55 to 775 per type | GOMES17 (CC-15) |

FONSECA17 is the one independent study of where such moved obligations failed:
"these assumptions referred to a small fraction of the trusted computing base,
mostly at the interface of verified and unverified components". *Inference:*
the obligation rows of the four admitted entries should name the interface to
the unverified remainder as the place to check, which
`separate-fault-tolerance-from-application-behaviour` already does for its
shim.

### 4.4 Obligations moved to a coordinator or a core

The sources place cluster-wide decisions, flow state and late decisions with
one coordinating party, and each states a price: a bottleneck (POSD's consistent
core, MIO's broker "which must be highly available"), a party that absorbs the
others' decisions (WB, AP), or an analysis that can be self-referential
(WFCP's general synchronising merge). The alternatives the sources give are
gossip and emergent leaders (no core), delegated coordinators (WB), and local
knowledge at the join (CC-60).

### 4.5 Obligations moved to the caller or client

Five candidates move work to callers: outcome discovery (CC-20), retries after a
semantic lock (CC-17) or a refusal (CC-36), causal context for reads (POSD's
Lamport clock: "The requesting client then uses this timestamp to issue any
further writes to other set of servers."), idempotency keys (CC-30), and a
degraded mode after a timeout or a tripped breaker (CC-35). *Inference:* each
is a `caller-obligation` the move creates, and the catalogue's rule that a move
records the obligations it creates applies to each.

### 4.6 Guarantees dropped, for the requirement records

| Guarantee dropped | Candidate and source |
|---|---|
| Freshness of a read or a replica | CC-07 (MIO, HEL07); POSD's follower reads |
| Immediacy of a cross-unit rule | CC-03 (VER) |
| The caller's choice of a specific value | CC-12 (IC) |
| Survival of a concurrent insertion under a delete | CC-12 (IC, pass reading) |
| Concurrent writes, under last-writer-wins | CC-15 (CRDT) |
| Liveness and byzantine tolerance | CC-41 (VERDI) |
| Automatic fail-over, for primary-backup | CC-41 (VERDI) |
| The outcome in a synchronous response | CC-20 (MIO) |
| Pooled capacity | CC-37 (RI) |
| Determinism, in the deliberately nondeterministic patterns | CC-50 (SPP) |
| Failure handling, in process control | CC-58 (OPL) |

### 4.7 A shared store: pattern, anti-pattern, or a chosen option

- MIO's own pages disagree. The shared-database page is titled "Pattern: Shared
  database" and lists a benefit; the database-per-service page calls it "The
  Shared Database anti-pattern".
- SAHP keeps it as the Data Domain option for "multiple owners (write)".
- NERI and SBA treat it as a smell only.
- NERI's data manager "is considered as always applicable"; PCW's data banker
  carries an exclusion, already recorded in `insert-an-intermediary`.

*Inference:* the disagreement is about the branch of CC-04 that keeps the store shared,
and the admission step can record it as an alternative with SAHP's condition
rather than settle it.

### 4.8 What a saga is, and whether atomic distributed workflows are an option

- MIO: a saga is eventual by definition ("it’s a way to make sagas, which are
  inherently ACD, ACID again") and two-phase commit "is not an option".
- SAHP names eight transactional sagas, four of them atomic, and Ford places
  Richardson's two among them: "Chris Richardson names two sagas, which are
  transactional workflows. We ended up naming eight different ones".
- HEL07 rejects distributed transactions on experience; VER concedes them when
  imposed and states their price (CC-18).

*Inference:* Richardson's two sagas are both asynchronous and eventual, so they
correspond to SAHP's Parallel and Anthology sagas (the pass's reading of the
codes). The catalogue's saga entry follows Richardson's definition; SAHP's
atomic forms belong to `keep-the-coordination`.

### 4.9 Who coordinates, and where checks go

- Centralised control is tolerated with conditions by WB and GRASP, and is The
  Blob's symptom for AP (CC-25).
- Ford rejects a blanket rule: "This is another terrible piece of advice I
  heard from somebody recently is you should always use choreography."
- NERI ranks a broker as costlier than a circuit breaker because the protocol
  changes; RI ranks the breaker below handshaking, as "a stopgap" (CC-26,
  CC-36).
- NERI doubts that timeouts are always applicable because some client
  libraries lack them; RI treats the same gap as a hazard to work around (CC-35).
- RI's Fail Fast puts deeper checks in the domain objects or a facade; WB's
  trust regions put them at the region's edge. *Inference:* they agree where the
  facade is the edge (CC-31).

### 4.10 Who owns compensation, and whether state can be rolled back

- IC captures compensation inside the merge: "Compensatory actions could be
  captured under I-confluence as a specialized merge procedure."
- CALM leaves it to domain code that "often goes beyond typical type system
  logic", and BLOOM proposes tool-supported guesses and apologies.
- WFEX offers rollback as a recovery action; WFRP's Redo says "it is generally
  not possible to wind back the state of data elements". The tension is the
  pass's reading; neither source states it.

### 4.11 Barriers, scaling and scope

- OPL's BSP and Iterative Refinement make barriers the correctness device;
  SPP's Reinders warns that barrier-phased designs are "subject to Amdahl's Law
  penalties" (CC-21).
- PPP says divide and conquer "does not scale well"; Reinders says it "lends
  itself to parallel implementation".
- PPP treats floating-point variation in reductions as tolerable for a
  well-behaved algorithm; Pro TBB offers a deterministic reduce as a routine
  option; McCool aims at deterministic patterns by default.
- RUSHBY 1981 puts denial of service out of the kernel's scope; RUSHBY 1999
  makes temporal partitioning a requirement (CC-44).
- CRDT judges CALM's monotone logic "more restrictive than our monotonic
  semilattice"; IC holds that CRDTs and CALM give convergence but not invariant
  safety: "the CRDT OR-Set does not—by itself— enforce invariants". The two
  answer different questions (CC-11, CC-15).

### 4.12 Corrections and inconsistencies in the sources

- **IC's appendix.** Claim 11 is titled as a greater-than threshold but states
  a less-than invariant, and Claim 5's sequentiality formula reads "|D| + 1"
  where |D| − 1 appears meant (pass readings). Admission should cite the table,
  not those lines.
- **FERAL's two figures.** The paper gives "approximately 75%" and 86.9% for the
  share of invariants safe without coordination, with denominators it does not
  explain.
- **MIO's command-side replica** lists staleness under its Benefits heading.
- **Absolute values against deltas.** A message carrying an absolute value makes
  a handler idempotent and does not commute; a delta commutes and is not
  idempotent (MIO's post against `make-updates-commute`; CC-30). *Inference.*
- **CSD revised its own claim.** The 2012 report states contract composition
  associative as an equality; the 2018 monograph weakens it to
  sub-associativity in general, associativity under an extra axiom, and reports
  earlier errors in the literature.
- **WFCP naming.** WCP-37 is "Acyclic" in the report and "Local" on the site;
  WCP-19 is "Cancel Activity" in the report and "Cancel Task" on the site;
  WCP-42's figure caption repeats WCP-41's.
- **The source survey's rows.** §8.1 lists the rows of
  `strategy-catalogues-a.md` §11.3 and §11.8 that the passes found to need
  correction.

## 5. Source rows not carried as candidates

### 5.1 Instruments and mechanisms: dispositions with owners

These rows prove, check, specify, model or implement a design that is already
chosen. Each is proposed as an instrument disposition with its owner named,
following the inherited test ("Design move, instrument or loop step, decided
first", catalogue-breadth brief). None is proposed for the catalogue.

| Row | Source | What it does | Proposed owner | Stated limits |
|---|---|---|---|---|
| Confluence analysis by static labelling of pairs | IC | Labels each invariant–operation pair from a table and flags unknown pairs as needing coordination | The check of `coordinate-only-the-non-confluent-pairs` | "for soundness (but not completeness), any unrecognized operations or invariants can be flagged as potentially non-I-confluent" |
| Interactive confluence checking | WH19 | Decides invariant closure by solver, with the user labelling unreachable states | The check of `coordinate-only-the-non-confluent-pairs`; `model-led-development` | SMT solvers "are mostly unable to analyze more complex constructs" |
| Monotonicity as a syntactic test | CALM; ANV | Classifies a program as coordination-free by its operators | The check of `accumulate-then-coordinate-once` | "These informal descriptions elide a number of clever exceptions to these rules" |
| Points-of-order analysis | BLOOM | Finds where a dataflow program needs coordination | The check of `accumulate-then-coordinate-once` | A prototype language; "a sketch here of ideas" for its guess-and-apology extension |
| Sufficient conditions and propagation forms of replicated types | CRDT; CRDTO; ORSET12 | State-based and operation-based conditions, their emulation, delta-state and pure operation-based propagation, the permutation-equivalence test | The Application of `use-a-convergent-replicated-data-type` | Sufficient, not necessary; the state-based OR-Set left "as an exercise for the reader" in the report |
| Network model with per-type commutation proofs | GOMES17 | Splits a convergence proof into network axioms and per-type obligations | The evidence of `use-a-convergent-replicated-data-type`; `model-led-development` | Operation-based types only |
| Lazy proofs | VIGOR | Proves the stateless code against library models first, then validates the models only for the uses made | The evidence of `keep-state-and-iteration-in-a-verified-library` | Incomplete, not unsound: "it may fail to prove a property that actually holds" |
| Network semantics and proof-maintenance rules | VERDI | Five fault models, and five recommendations for proofs that survive change | `model-led-development` | The recommendations are the authors' experience on one proof |
| Layer calculus and the local-copy machine model | CERTIKOS | Composition rules for certified layers; logical pull and push of shared memory | The evidence of `verify-in-thin-layers-one-state-view-each` | The code base "does not yet reflect the calculus" |
| Proof of separability and channel cutting | RUSHBY | A six-condition kernel verification method; turning allowed channels into isolation | The evidence of `partition-components-under-one-separation-mechanism` | "This is an indirect argument and may appear specious to some" |
| Contract checks and representations | CSD | Consistency and compatibility checks, saturation, observers, abstractions, interface automata, modal interfaces, virtual integration testing | `model-led-development`; the checks of CC-47 | Saturation "seems to require being able to compute with unions and complements of assertions" |
| Property specification patterns and their scopes | PSP; PSPU | Templates for temporal properties with scopes and logic mappings | `model-led-development` | No pattern says who owns a proposition or discharges an assumption |
| Optimistic concurrency and where its version sits | VER; IDDD | Detects concurrent change of a unit at commit | The Application of `one-consistency-unit-per-invariant` | "Versioning all Entity parts doesn't work in every case." |
| Storage and replication protocol mechanisms | POSD | Write-ahead log, segmented log, low-water mark, majority quorum, high-water mark, Paxos, the replicated log's mechanics, request waiting list, single-socket channel, request batch and pipeline | `separate-fault-tolerance-from-application-behaviour` (as the mechanisms a transformer packages); otherwise out of scope | Chapters not read |
| Failure detection, clocks and versions | POSD | HeartBeat, Lamport and hybrid clocks, versioned values, version vectors | The detection step of `state-a-failure-rule-for-a-remote-call`; otherwise out of scope | Chapters not read |
| Message relay mechanisms | MIO | Transaction log tailing and polling publisher, the two relays for an outbox | The Application of `transactional-outbox` | Log tailing "Requires database specific solutions"; polling is "Tricky to publish events in order" |
| Test harness | RI | Stands in for a remote end to produce out-of-specification failures | The check of `state-a-failure-rule-for-a-remote-call` | "Supplement, don’t replace, other testing methods" |
| Synchronisation and runtime mechanisms | OPL; PPP | Mutual exclusion, point-to-point and collective synchronisation, transactional memory, thread pools, speculative execution, message passing, collective communication | Out of scope: mechanisms applied to a chosen design | Transactional memory is "only effective when data access conflicts are rare" |
| Design review exercises | IDDD; PPP | Vernon's whiteboard exercises; PPP's Design Evaluation | The redesign process's review step | None stated |
| Product support matrices | WFCP; WFDP; WFRP; WFEX | The authors' ratings of each product against each pattern | Evaluation design, as evidence of support, not of benefit | "modelling languages tend to fare better in patterns evaluations than actual operational products" |

### 5.2 Screened rows, by reason

**Classes of computation.** OPL: the fourteen computational patterns. SPP: the
serial patterns (sequence, selection, iteration, recursion, random read and
write, stack and heap allocation, collections), search, expand, segmentation
and tiling. Proposed reason: they name kinds of computation or of data access,
not a division of state or of coordination between parties.

**Control-flow constructs of a process language.** WFCP: Sequence, Parallel
Split, Exclusive Choice, Multi-Choice, Simple Merge, Multi-Merge,
Synchronization, Arbitrary Cycles, Structured Loop, Recursion, Implicit and
Explicit Termination, the multiple-instance patterns, Thread Split and Thread
Merge, the Generalised AND-Join, Interleaved Parallel Routing, Interleaved
Routing, Critical Section and Milestone. Proposed reason: constructs a process
language offers; their coordination content is carried by CC-25 (the need for
a process state), CC-60, CC-61, CC-62 and CC-64.

**Data visibility, interaction and routing details.** WFDP: the external
interaction patterns, the transformation patterns, the pre- and
postconditions, the triggers, data-based routing and the internal interaction
patterns. Proposed reason: language features; the transfer and visibility
discipline is carried by CC-66.

**Resource allocation and work distribution.** WFRP: the resource patterns.
Proposed reason: organisational; recorded as CC-U4.

**Exception-handling strategy tuples.** WFEX: the fifteen work-item strategies
and the 107 type-to-strategy applications. Proposed reason: a taxonomy, which
the source itself says "should be viewed as a taxonomy of exception handling
strategies"; the binding rule is carried by CC-63.

**Implementation mechanisms and structures outside the pattern language.**
PPP: the implementation-mechanism items, the five other supporting structures,
the pre-book names folded into book patterns. Proposed reason: mechanisms in a
programming environment, or names superseded by the book's patterns.

**Library contents and system instances.** VIGOR: the six library structures.
VERDI: the transformer instances and the network semantics. CERTIKOS: the
kernel variants. CRDT: the individual type specifications. Proposed reason:
the contents of a part the admitted entries already describe; each is evidence
or Application detail for CC-15, CC-40, CC-41 and CC-42.

**Tactical guidance inside one unit.** VER and IDDD: value-typed parts, the
root entity with its identity, the Law of Demeter and Tell, Don't Ask, the
worked example. DDDR: Repositories and Factories. Proposed reason: inside one
unit; value objects are already an alias of
`stop-exposing-a-mutable-representation`, the root and the access path are
carried by CC-01 and CC-02, and the worked example is already the near miss of
two admitted entries.

**Disposed of by an earlier register.** NERI: the refactorings for wobbly
interactions, endpoint-based interactions, the missing gateway, the single
container and single-layer teams. SBA: the twelve compact coordination and
data entries. TARPIT: avoiding and separating accidental state. AP: The Blob's
refactoring. GRASP: Information Expert and the user-interface rule. Proposed
reason: `catalogue-smells` (CS-20, CS-30, CS-45, CS-81, CS-U rows) and
`catalogue-forces` disposed of them, and `derive-redundant-state` already
carries "separate essential from accidental state" as an alias; this register
cites them where they add to a candidate.

**Evidence only.** FERAL, LOCAL19, FONSECA17 and WFCTX. Proposed reason:
studies, not catalogues; each is cited as evidence in the candidates it bears
on.

**Supplementary pattern lists named only.** PSPU: the timed and probabilistic
variants. CRDTO: undo, security and verification as future directions.
Proposed reason: specification variants or open problems, with no structure
to admit.

### 5.3 Accounting by catalogue

The row counts are each pass's own count of what its register holds; the
destinations are this register's. A destination in brackets is a group, not a
candidate.

| Catalogue | Rows the pass recorded | Candidates | Instruments (§5.1) | Screened (§5.2) or unmapped |
|---|---|---|---|---|
| VER | 4 rules, 4 reasons, 6 guidelines, worked example | rules → CC-01, CC-02, CC-03; reasons → CC-01, CC-02, CC-18 | optimistic concurrency | value-typed parts; worked example |
| IDDD | 8 additions | double dispatch, injection → CC-02; back-off → CC-03; version placement → CC-01 | version placement; whiteboard | root entity; Demeter and Tell, Don't Ask |
| DDDR | 3 and 1 compact | Aggregates → CC-01, CC-02; Domain Events → CC-03, CC-30 | none | Repositories, Factories |
| HEL07 | 7 and 1 compact | entity → CC-01; keys → CC-02; alternate indices → CC-07; transactional enqueue → CC-03; idempotence → CC-30; activities and tentative operations → CC-16 | none | layering → [CC-U1] |
| IC | 31 | theorem, table, limits → CC-11; rows 3, 4, 7, 8 → CC-12; rows 4, Escrow → CC-05; rows 6, 9, 10, TPC-C → CC-06; New-Order → CC-13 | static labelling | none |
| CALM | 18 | theorem, cart, manifest, coordination in its place, tombstones → CC-14; immutable variables → CC-12; compensation → CC-17 (§4.10) | monotonicity test | open questions → §6 |
| ANV | 1 | → CC-14 | transducer model | none |
| BLOOM | 1 | → CC-14 | points of order | none |
| WH19 | 5 rules | segmentation → CC-05; limits → CC-11 | the checker | none |
| FERAL | evidence | → CC-11 | none | evidence only |
| CRDT | 21 type designs, 6 foundations, GC classes | families → CC-15; non-negative counter, DAG, shape limit → CC-05; unique tags → CC-12; GC classes → CC-14, CC-19 | sufficient conditions, emulation | type specifications |
| CRDTO | 15 | → CC-15; Bounded Counter → CC-05; consensus still needed → CC-15 | delta-state, pure op-based | future directions; non-uniform replication → [CC-U1] |
| GOMES17 | 3 | → CC-15 | network model | none |
| KLEP19 | 2 | → CC-15 | none | none |
| LOCAL19 | 3 findings | → CC-15 | none | evidence only |
| ORSET12 | 2 | → CC-15 | permutation equivalence | none |
| POSD | 30 | Generation Clock, Lease → CC-09; Leader and Followers, Singular Update Queue → CC-10; Consistent Core → CC-19; Idempotent Receiver → CC-30; Two-Phase Commit → CC-18; State Watch → CC-26 | the storage, replication, detection and clock rows | Fixed and Key-Range Partitions, Follower Reads → [CC-U1]; Clock-Bound Wait → [CC-U2]; Gossip, Emergent Leader → alternatives in CC-09, CC-19 |
| WFCP | 43 | WCP-7, 37, 38 → CC-60; WCP-9, 28 to 32 → CC-61; WCP-19, 20, 25 to 27, 43 → CC-62; WCP-16, 23, 24 → CC-64; state-based patterns → CC-25 | product matrix | the other constructs |
| WFDP | 40 | WDP-1 to 8, 27 to 31 → CC-66 | product matrix | the remaining data patterns |
| WFRP | 43 | none | product matrix | all → [CC-U4] |
| WFEX | 135 conceivable, 107 listed, 12 components | binding rule, case options, recovery actions → CC-63; compensation → CC-17 | product matrix | the strategy tuples |
| WFCTX | evidence | → CC-25 | none | evidence only |
| OPL | 59 names | Event-based implicit invocation → CC-26; Agent and Repository, Puppeteer → CC-25; MVC, Actors → CC-10; BSP, Iterative Refinement → CC-21; Shared Data, Shared Queue → CC-08; Loop Parallelism → CC-50; Process Control → CC-58 | synchronisation and runtime rows | computational patterns; strategies → [CC-U3] |
| PPP | 19 patterns and 15 other items | Data Sharing, Shared Data → CC-08; Geometric Decomposition → CC-21; Divide and Conquer → CC-50; Event-Based Coordination → CC-26; Shared Queue → CC-36 | Design Evaluation | mechanisms; strategies → [CC-U3] |
| SPP | 33 names | deterministic patterns, scatter variants, nesting → CC-50; Reduce → CC-50 | none | serial and data-access rows; strategies → [CC-U3] |
| VIGOR | 12 | → CC-40 | lazy proofs | library structures |
| VERDI | 17 | → CC-41 | network semantics, recommendations | transformer instances |
| CERTIKOS | 15 | → CC-42 | layer calculus, local copies | kernel variants |
| RUSHBY | 9 | → CC-44 | proof of separability, channel cutting | none |
| GT00 | 2 | → CC-45 | none | none |
| DOR15 | 3 | → CC-46 | none | none |
| FONSECA17 | evidence | → CC-41 | none | evidence only |
| CSD | 30 | decomposition, independent implementability and refinement, restriction-based synthesis, OEM method → CC-47; quotient → CC-48; requirements, viewpoints, vertical contracts, strong and weak assumptions → CC-49 | checks and representations | stochastic budgets and the rely–guarantee mapping, as evidence of CC-49 |
| PSP | 13 | Filter records → CC-49 | patterns and scopes | none |
| PSPU | 17 | none | patterns | timed and probabilistic variants |
| MIO | 21 | database per service, shared database → CC-04; command-side replica, CQRS → CC-07; saga, variants, semantic lock, 2PC → CC-17, CC-18; self-contained service → CC-20; outbox → CC-03; idempotent consumer → CC-30; messaging → CC-26 | relays | RPI, domain-specific protocol, aggregate page |
| SAHP | 26 | ownership scenarios and techniques → CC-04; access patterns → CC-07; orchestration, choreography, state ownership → CC-25; sagas → CC-17, CC-18; eventual-consistency patterns → CC-03 | none | chapter 13 → §8.2 |
| PCW | 10 | one structure per module, Function Driver → CC-04; Shared Services, System Value, Mode Determination, Extended Computer, restricted modules → CC-55 | none | data banker, already disposed (CF-21) |
| WB | 15 | control styles, stereotypes → CC-25; keep information in one place → CC-04; trust regions → CC-31 | none | control-centre technique |
| RI | 13 | Timeouts, Circuit Breaker, Fail Fast → CC-35; Handshaking → CC-36; Bulkheads → CC-37; Decoupling Middleware → CC-26 | test harness | Steady State, Let It Crash, Shed Load, Governor, caching → [CC-U2] |
| NERI | 13 | shared persistence remedies → CC-04; broker, router → CC-26; breaker, timeouts → CC-35; bulkhead → CC-37 | none | the rest disposed by `catalogue-smells` |
| SBA | 15 of 36 | Transactional Integration → CC-17; Shared Persistency → CC-04 | none | Service Chain and the twelve compact entries disposed by `catalogue-smells` |
| GRASP | 3 | controller → CC-25 | none | Information Expert, the interface rule |
| TARPIT | 1 | none | none | already an alias of `derive-redundant-state` |
| AP | 1 | The Blob → CC-25 | none | the refactoring |

## 6. Silences: searched, nothing found

- **No catalogue measures the effect of applying its structure to a design.**
  The measured evidence is of three kinds only: the builders' own costs (VIGOR,
  VERDI, CERTIKOS, GOMES17), a prototype's throughput (IC, WH19), and where
  defects or anomalies sat afterwards (FERAL, FONSECA17, KLEP19). None compares
  a design with and without the structure.
- **No method for finding a local rule that implies a global invariant.** WH19
  leaves the segmentation to the programmer, CRDT to the type designer (CC-05).
- **No formal guideline for splitting a system contract.** CSD: "We offer no
  formal guideline" (CC-47). Vernon's whose-job test is the only stated test for
  demoting a rule, and its author's own case ends without an answer (CC-03).
- **No condition chooses among the remedies for a transaction across
  services.** SBA names three with none (CC-17); SAHP's ratings are seen only
  in a reader's transcription.
- **No primary kind for three vocabulary keys.** No candidate's primary kind is
  `dependency-tangle`, `over-split` or `transition-obstacle`. The coordination
  and verification catalogues do not address cycles, over-division or the move
  from an existing system, apart from VIGOR's untried legacy case and CSD's
  quotient.
- **No property pattern places an obligation.** PSP's pattern pages say
  nothing of which party owns a proposition; the three assume–guarantee records
  are in its survey data, not its patterns.
- **No "clustered" control style.** The held Wirfs-Brock texts name none; the
  nearest phrase is in the definition of delegated control.
- **No open text** of *Patterns of Distributed Systems* chapters 3 to 32, of
  *The Hard Parts* chapters 9 to 13, of PPP's or SPP's pattern chapters, or of
  the second edition of *Release It!* chapter 5.
- **Searches that returned nothing usable**, by pass: Dordowsky on NH90 or
  SPARK (the 2015 primary is on ACSL and Frama-C); an open copy of Ameloot et
  al.'s journal version; the authors' slides for *The Hard Parts* chapters 9 to
  13; SPP's chapter 3 pattern list; open copies of Konrad & Cheng 2005, Grunske
  2008 and Autili et al. 2015; an InfoQ transcript of Joshi.
- **No study of agents** applying any of these structures was found by any
  pass (§8.3).

## 7. Access gaps: known, not read

| Source | Why not read | Consequence |
|---|---|---|
| Helland, ACM Queue 2016 | BLOCKED (403); not re-requested | The 2007 paper used |
| *Implementing Domain-Driven Design*, chapters other than 10 | book | Chapter 8 may state the transactional publish VER omits |
| Ameloot et al., JACM 2013 | not fetched (ACM) | The 2010 preprint used |
| CACM version of CALM | not fetched | The arXiv version used |
| *Patterns of Distributed Systems*, chapters 2 (from p. 34) to 32 | book; O'Reilly login | All 30 records summary only |
| Internet Archive copies of Joshi's pre-book pages | timed out; WebFetch refuses the host | Full pre-book drafts unread |
| *Workflow Patterns: The Definitive Guide* (2016) | book | Changes since 2006 unknown |
| Börger 2012; Kindler 2006 | not fetched | Cited only through the initiative's reply and report |
| PPP and SPP pattern chapters | books; O'Reilly and ScienceDirect samples BLOCKED (403) | Pre-book papers and author texts used |
| SC13 tutorial page; plopcon directory | BLOCKED (403); the PLoP 2003 paper read from another host | none |
| MITRE copy of Guttman & Thayer | BLOCKED (403) | The author's copy used |
| verdi.uwplse.org | DNS failure | Papers from the university's pages |
| Dwyer et al. ICSE 1999 and FMSP 1998; the original KSU pattern page | BLOCKED (403) | The paper's coverage figures (reported as 555 specifications, 511 matching) unverified; the 1998 survey data tallied instead |
| Semantic Scholar | BLOCKED (429, rate limit); not retried | none |
| Konrad & Cheng 2005; Grunske 2008; Autili et al. 2015 | no open copy found | Known through the unified wiki |
| *The Hard Parts* chapters 9 to 13 | book | Glosses secondary |
| *Release It!* second edition chapter 5 | book | Four patterns names only |
| Wirfs-Brock & McKean, *Object Design* | book (an e-mail form gates the free copy) | Articles used |
| Neri et al., version of record | subscription | Preprint used |
| Richardson's collaboration-pattern slides and videos | embedded media | The per-pattern force evaluation unread |
| Vigor's and CertiKOS's follow-up papers on parallelisation and the new layer calculus | leads not followed | §8.1 |

## 8. Handed forward

### 8.1 For the admission step (`catalogue-coordination-k38`)

- **What the cluster offers.** Twenty new-entry candidates and twenty-six
  field contributions and evidence upgrades, with four unmapped groups. The new candidates with a
  theorem or a mechanised proof behind them are CC-05, CC-06, CC-47, CC-48 and
  CC-60; those resting on one source's assertion are CC-03, CC-09, CC-16,
  CC-19, CC-20, CC-36, CC-46, CC-62 and CC-63. Several are thin (CC-13, CC-21,
  CC-46, CC-48, CC-61) and may become variants of other entries.
- **Proportion.** The inherited test says a mining admission cuts a
  `review-impl` step only for a pattern no admitted entry carries. On that test
  most new candidates here would each need one. *Inference:* the admission
  node's planning should group them, for example the replica and visibility
  pair (CC-06, CC-07), the failure-scope trio (CC-36, CC-62, CC-63), and the
  verification pair (CC-47, CC-48).
- **Evidence upgrades replace "via" rows.** Ten admitted entries rest on
  survey readings of primaries this register read: `one-consistency-unit-per-invariant`,
  `shrink-a-unit-to-its-true-invariants`, `coordinate-only-the-non-confluent-pairs`,
  `accumulate-then-coordinate-once`, `use-a-convergent-replicated-data-type`,
  `keep-state-and-iteration-in-a-verified-library`,
  `separate-fault-tolerance-from-application-behaviour`,
  `verify-in-thin-layers-one-state-view-each`,
  `partition-components-under-one-separation-mechanism` and
  `keep-protocol-message-forms-disjoint`. In none did the primary contradict
  the entry; each record says what it adds.
- **Rows of `strategy-catalogues-a.md` §11.3 and §11.8 that need correcting.**
  No earlier register is edited here.
  - Vernon's access is "sample chapter"; the essays are open in full under a
    Creative Commons licence.
  - The CRDT report is "blocked"; it is open on HAL.
  - OPL's count is "about 57"; the site lists 57 and its appendix two more, 59.
  - Vigor's "5 verified functions"; Vigor 1.0's library has 6 structures and 2
    primitives, VigNAT's about 9 and 2.
  - Contracts for system design is "abstract only"; the authors' copy of the
    monograph and the report on HAL are open.
  - Dwyer et al. are "open"; the site is, the papers were blocked.
  - Guttman & Thayer are "secondary"; the author's copy is open.
  - Dordowsky 2015 is an F-IDE paper on ACSL and Frama-C for a C program, not a
    SPARK study.
- **Quotations and counts.** Quote only this register's checked quotations, map
  each to the record behind it with `task catalogue:quotes`, and show a
  one-word-off control failing. The counts in §5.3 are the passes' own; measure
  before recording any.
- **Gaps for the maintainer**, none a mining leaf's to fill: the three keys
  with no primary candidate (§6); no vocabulary key for scale, resilience or
  performance, now across four registers (CC-U1 to CC-U3); and no entry for an
  invariant kept at read time, which CRDT's graph masks dangling edges to
  achieve (the 2P2P graph and the directed graph records), recorded here and not
  proposed, because one source states it.

### 8.2 For the sibling mining leaves

- **`catalogue-evolution`.**
  - SAHP chapter 13: strict against loose contracts, stamp coupling, and
    contract fitness functions with consumer-driven contracts (the authors'
    workbook slides).
  - CSD's refinement and independent refinement, as the formal side of
    compatible change (CC-47).
  - VIGOR's statement that it has no experience with legacy code, and Loop
    Parallelism's incremental transformation under serial equivalence, as
    transition material (CC-40, CC-50).
  - IDDD's version placement as an evolution hazard for stored units.
- **`catalogue-solutions`.**
  - OPL's structural patterns: Pipe-and-Filter, Agent and Repository, Process
    Control, Event-based Implicit Invocation, Model-View-Controller, Layered
    Systems, Puppeteer, with their invariants and pre- and postconditions.
  - MIO's API Composition and Remote Procedure Invocation against Messaging.
  - WB's role stereotypes and GRASP's controllers.
  - POSD's Gossip Dissemination and Emergent Leader as alternatives to a
    consistent core.

### 8.3 Agent lens

The root brief's standing lens asks, for each recommendation, which premises
depend on human developers and how an agent's different properties could change
the argument.

- **Coordination costs are not about who writes the code.** The theorems behind
  CC-05, CC-06, CC-11 and CC-14 concern what operations and invariants admit,
  not who implements them. *Evidence* (T): unchanged by agents.
- **Invariant lists.** The load-bearing step of CC-11 is a complete invariant
  list, which IC and its survey both call hard to obtain. *Hypothesis:* an agent
  can propose candidate invariants from code, schema and tests more exhaustively
  than a person, and can equally miss the implicit ones; FERAL's finding that
  most validations live in application code, not the schema, says where it
  would have to look. Trials.
- **Proof effort.** The moved obligations of CC-40 to CC-42 were paid by experts
  in person-months and person-years. *Hypothesis:* if agents lower that price,
  structures that move obligations to a part proved once weaken relative to
  removals, as CR D5's agent premise says; the counter-hypothesis is that the
  parts are reused and the price is paid once anyway. Trials.
- **Choices with no guideline.** CC-03, CC-05, CC-47 and CC-62 leave a choice to
  the designer with no stated method. *Hypothesis:* an agent can enumerate
  candidate splits, segmentations or regions and check each against a model,
  which changes the economics of a choice that a person makes once by
  judgement. Trials.
- **Sagas and choreography.** Ford's point that workflow complexity "has to go
  somewhere" is about where a reader finds it. *Hypothesis:* an agent reading a
  choreographed flow across many services pays the same cost a person does,
  scattered context, so the orchestration condition (CC-25) holds for agents.
  Trials.
- **Serial equivalence.** CC-50's case is that serial semantics let a person
  reason, test and debug serially. *Hypothesis:* the same holds for an agent's
  checks, and more strongly, because a serial reading gives one trace to check.
  Trials.

## 9. References

Access marks: **open** (read in full), **summary** (open summaries, samples or
slides only), **held** (read from an earlier leaf's saved text), **blocked**
(stopped by a wall; see §7).

- **AP** Brown, W. H., Malveau, R. C., McCormick, H. W. & Mowbray, T. J. (1998).
  *AntiPatterns*. Wiley. The authors' briefing slides, via the earlier
  register `catalogue-smells-a.md`. held, summary.
- **ANV** Ameloot, T. J., Neven, F. & Van den Bussche, J. (2010). Relational
  transducers for declarative networking. arXiv:1012.2858 (journal version
  J. ACM 60(2), 2013, not read). open.
- **BLOOM** Alvaro, P., Conway, N., Hellerstein, J. M. & Marczak, W. R. (2011).
  Consistency analysis in Bloom: a CALM and collected approach. CIDR 2011.
  https://www.cidrdb.org/cidr2011/Papers/CIDR11_Paper35.pdf. open.
- **CALM** Hellerstein, J. M. & Alvaro, P. (2020). Keeping CALM: when
  distributed consistency is easy. CACM 63(9). arXiv:1901.01930. open.
- **CERTIKOS** Gu, R., Koenig, J., Ramananandro, T., Shao, Z., Wu, X., Weng,
  S.-C., Zhang, H. & Guo, Y. (2015). Deep specifications and certified
  abstraction layers. POPL 2015, http://flint.cs.yale.edu/flint/publications/dscal.pdf;
  and Gu, R., Shao, Z., Chen, H., Wu, X., Kim, J., Sjöberg, V. & Costanzo, D.
  (2016). CertiKOS: an extensible architecture for building certified
  concurrent OS kernels. OSDI 2016,
  https://www.usenix.org/system/files/conference/osdi16/osdi16-gu.pdf. open.
- **CRDT** Shapiro, M., Preguiça, N., Baquero, C. & Zawirski, M. (2011). A
  comprehensive study of convergent and commutative replicated data types.
  INRIA RR-7506, https://inria.hal.science/inria-00555588; and Conflict-free
  replicated data types, SSS 2011, read as INRIA RR-7687 v2,
  https://inria.hal.science/inria-00609399. open.
- **CRDTO** Preguiça, N., Baquero, C. & Shapiro, M. (2018). Conflict-free
  replicated data types (CRDTs). *Encyclopedia of Big Data Technologies*,
  Springer. arXiv:1805.06358. open.
- **CSD** Benveniste, A., Caillaud, B., Nickovic, D., Passerone, R., Raclet,
  J.-B., Reinkemeier, P., Sangiovanni-Vincentelli, A., Damm, W., Henzinger, T.
  & Larsen, K. G. (2018). Contracts for system design. *Foundations and Trends
  in Electronic Design Automation* 12(2–3), the authors' copy at
  https://people.rennes.inria.fr/Albert.Benveniste/pub/ContractsMonograph2018.pdf;
  and INRIA RR-8147 (2012), https://inria.hal.science/hal-00757488. open.
- **DDDR** Evans, E. (2015). *Domain-Driven Design Reference: Definitions and
  Pattern Summaries*. Domain Language,
  https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf.
  open.
- **DOR15** Dordowsky, F. (2015). An experimental study using ACSL and Frama-C
  to formulate and verify low-level requirements from a DO-178C compliant
  avionics project. F-IDE 2015, EPTCS 187. arXiv:1508.03894. open.
- **FERAL** Bailis, P., Fekete, A., Franklin, M. J., Ghodsi, A., Hellerstein,
  J. M. & Stoica, I. (2015). Feral concurrency control: an empirical
  investigation of modern application integrity. SIGMOD 2015,
  http://www.bailis.org/papers/feral-sigmod2015.pdf. open.
- **FONSECA17** Fonseca, P., Zhang, K., Wang, X. & Krishnamurthy, A. (2017). An
  empirical study on the correctness of formally verified distributed systems.
  EuroSys 2017,
  https://www.cs.purdue.edu/homes/pfonseca/papers/eurosys2017-dsbugs.pdf. open.
- **GOMES17** Gomes, V. B. F., Kleppmann, M., Mulligan, D. P. & Beresford, A. R.
  (2017). Verifying strong eventual consistency in distributed systems.
  OOPSLA 2017. arXiv:1707.01747. open.
- **GRASP** Larman, C. *Applying UML and Patterns*, 2nd edition, the
  publisher's sample chapter, via `catalogue-forces-a.md`. held.
- **GT00** Guttman, J. D. & Thayer, F. J. (2000). Protocol independence through
  disjoint encryption. CSFW 2000. http://web.cs.wpi.edu/~guttman/pubs/disjoint.pdf.
  open (the MITRE copy blocked).
- **HEL07** Helland, P. (2007). Life beyond distributed transactions: an
  apostate's opinion. CIDR 2007,
  https://www.cidrdb.org/cidr2007/papers/cidr07p15.pdf. open (the 2016 Queue
  version blocked).
- **IC** Bailis, P., Fekete, A., Franklin, M. J., Ghodsi, A., Hellerstein, J. M.
  & Stoica, I. (2014). Coordination avoidance in database systems. PVLDB 8(3).
  arXiv:1402.2237; https://www.vldb.org/pvldb/vol8/p185-bailis.pdf. open.
- **IDDD** Vernon, V. (2013). *Implementing Domain-Driven Design*,
  chapter 10. Addison-Wesley. The publisher's sample pages,
  https://ptgmedia.pearsoncmg.com/images/9780321834577/samplepages/0321834577.pdf.
  summary.
- **KLEP19** Kleppmann, M., Gomes, V. B. F., Mulligan, D. P. & Beresford, A. R.
  (2019). Interleaving anomalies in collaborative text editors. PaPoC 2019,
  https://martin.kleppmann.com/papers/interleaving-papoc19.pdf. open.
- **LOCAL19** Kleppmann, M., Wiggins, A., van Hardenberg, P. & McGranaghan, M.
  (2019). Local-first software: you own your data, in spite of the cloud.
  Onward! 2019, https://martin.kleppmann.com/papers/local-first.pdf. open.
- **MIO** Richardson, C. *A pattern language for microservices*,
  https://microservices.io/patterns/index.html, the data-management and
  communication pages, and the author's posts on sagas (2019) and the
  idempotent consumer (2020). open.
- **NERI** Neri, D., Soldani, J., Zimmermann, O. & Brogi, A. (2020). Design
  principles, architectural smells and refactorings for microservices: a
  multivocal review. *SICS Software-Intensive Cyber-Physical Systems* 35.
  arXiv:1906.01553. held.
- **OPL** Keutzer, K., Mattson, T. et al. *Our Pattern Language*,
  https://patterns.eecs.berkeley.edu/. open.
- **ORSET12** Bieniusa, A., Zawirski, M., Preguiça, N., Shapiro, M., Baquero,
  C., Balegas, V. & Duarte, S. (2012). An optimized conflict-free replicated
  set. INRIA RR-8083. arXiv:1210.3368. open.
- **PCW** Parnas, D. L., Clements, P. C. & Weiss, D. M. (1984). The modular
  structure of complex systems. ICSE 1984 (TSE 1985 edition not read), via
  `catalogue-forces-a.md`. held.
- **POSD** Joshi, U. (2023). *Patterns of Distributed Systems*. Addison-Wesley.
  https://martinfowler.com/articles/patterns-of-distributed-systems/; the
  publisher's sample hosted by Thoughtworks. summary.
- **PPP** Mattson, T. G., Sanders, B. A. & Massingill, B. L. (2004). *Patterns
  for Parallel Programming*. Addison-Wesley. The authors' site
  https://www.cise.ufl.edu/research/ParallelPatterns/ and their PLoP papers of
  1999, 2000, 2002 and 2003. summary.
- **PSP** Dwyer, M. B., Avrunin, G. S. & Corbett, J. C. (1999). Patterns in
  property specifications for finite-state verification. ICSE 1999; and the
  patterns site, https://matthewbdwyer.github.io/psp/. summary (the papers
  blocked).
- **PSPU** Autili, M., Grunske, L., Lumpe, M., Pelliccione, P. & Tang, A.
  (2015). Aligning qualitative, real-time, and probabilistic property
  specification patterns using a structured English grammar. IEEE TSE 41(7);
  the wiki http://ps-patterns.wikidot.com/. summary.
- **RI** Nygard, M. T. (2007, 2018). *Release It!* Pragmatic Bookshelf. The
  publisher's extracts and the author's slides, blog and interview, via
  `catalogue-smells-a.md`. held, summary.
- **RUSHBY** Rushby, J. (1981). Design and verification of secure systems. SOSP
  1981, http://www.csl.sri.com/papers/sosp81/sosp81.pdf; and (1999)
  Partitioning in avionics architectures, NASA/CR-1999-209347,
  http://www.csl.sri.com/~rushby/papers/faaversion.pdf. open.
- **SAHP** Ford, N., Richards, M., Sadalage, P. & Dehghani, Z. (2021).
  *Software Architecture: The Hard Parts*. O'Reilly. The publisher's preview,
  the authors' workbook in https://github.com/nealford/architecturethehardparts.github.com,
  talks, podcasts and lesson abstracts. summary.
- **SBA** Bogner, J. et al. (2019). Service-based antipatterns repository,
  https://github.com/xJREB/service-based-antipatterns, via
  `catalogue-smells-a.md`. held.
- **SPP** McCool, M., Robison, A. D. & Reinders, J. (2012). *Structured
  Parallel Programming*. Morgan Kaufmann. Read through McCool, M. (2010),
  Structured parallel programming with deterministic patterns, HotPar 2010,
  and Voss, M., Asenjo, R. & Reinders, J. (2019), *Pro TBB*, chapters 8 and 16
  (open access). summary.
- **TARPIT** Moseley, B. & Marks, P. (2006). *Out of the Tar Pit*, via
  `catalogue-forces-a.md`. held.
- **VER** Vernon, V. (2011). Effective aggregate design, Parts I to III.
  https://www.dddcommunity.org/wp-content/uploads/files/pdf_articles/Vernon_2011_1.pdf
  (and _2, _3). open.
- **VERDI** Wilcox, J. R., Woos, D., Panchekha, P., Tatlock, Z., Wang, X.,
  Ernst, M. D. & Anderson, T. (2015). Verdi: a framework for implementing and
  formally verifying distributed systems. PLDI 2015,
  https://homes.cs.washington.edu/~ztatlock/pubs/verdi-wilcox-pldi15.pdf; and
  Woos, D. et al. (2016). Planning for change in a formal verification of the
  Raft consensus protocol. CPP 2016. open.
- **VIGOR** Zaostrovnykh, A., Pirelli, S., Pedrosa, L., Argyraki, K. & Candea,
  G. (2017). A formally verified NAT. SIGCOMM 2017,
  https://vignat.github.io/vignat-paper.pdf; and Zaostrovnykh, A. et al.
  (2019). Verifying software network functions with no verification
  expertise. SOSP 2019, https://dslab.epfl.ch/pubs/vigor.pdf. open.
- **WB** Wirfs-Brock, R. (1992 to 2006). Characterizing your objects;
  Characterizing your application's control style; How designs differ; A brief
  tour of responsibility-driven design. The author's site, via
  `catalogue-forces-a.md`. held.
- **WFCP** Russell, N., ter Hofstede, A. H. M., van der Aalst, W. M. P. &
  Mulyar, N. (2006). Workflow control-flow patterns: a revised view. BPM Center
  Report BPM-06-22,
  http://www.workflowpatterns.com/documentation/documents/BPM-06-22.pdf. open.
- **WFCTX** van der Aalst, W. M. P. & ter Hofstede, A. H. M. Workflow patterns
  put into context. *Software and Systems Modeling*, the authors' manuscript,
  https://www.vdaalst.com/publications/p671.pdf. open.
- **WFDP** Russell, N., ter Hofstede, A. H. M., Edmond, D. & van der Aalst,
  W. M. P. (2004, 2005). Workflow data patterns. QUT FIT-TR-2004-01 and ER
  2005, with the pages at http://www.workflowpatterns.com/patterns/data/. open.
- **WFEX** Russell, N., van der Aalst, W. M. P. & ter Hofstede, A. H. M.
  (2006). Exception handling patterns in process-aware information systems.
  BPM Center Report BPM-06-04, and Workflow exception patterns, CAiSE 2006.
  open.
- **WFRP** Russell, N., van der Aalst, W. M. P., ter Hofstede, A. H. M. &
  Edmond, D. (2004). Workflow resource patterns. With the pages at
  http://www.workflowpatterns.com/patterns/resource/. open.
- **WH19** Whittaker, M. & Hellerstein, J. M. (2018). Interactive checks for
  coordination avoidance. PVLDB 12(1),
  https://www.vldb.org/pvldb/vol12/p14-whittaker.pdf. open.

Studies and texts cited inside a candidate and not mined as catalogues: Brewer
2012 and Balegas et al. 2015 (through `coordinate-only-the-non-confluent-pairs`
and CRDTO); Kindler 2006 (through WFCP); Lebrero 2022 and Milanović (secondary
notes on SAHP); Leţia et al. 2009 (through CRDT); Rotem-Gal-Oz et al. 2012
(through SBA).
