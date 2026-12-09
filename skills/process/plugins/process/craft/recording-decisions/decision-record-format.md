<!-- recording-decisions reference file — the decision record format -->
<!-- Provenance: this file is Grove's ADR-FORMAT.md, moved here from Grove's
     common skill with its Grove words made general. -->

# The decision record format — when and where to record a decision

An ADR, an architecture decision record, is a short file that records one
decision of a project and the reason for it. This file holds the rules for
decision records. They say when a decision justifies a record, where the
records live, and what keeps the set current. The `decision-records` skill
goes deeper into the philosophy and the template. What binds without it is
stated here.

## When a decision justifies a record

Write one only when **all three** hold:

- It is **hard to reverse**.
- It is **surprising without context**.
- It is the result of a **real trade-off**: a rejected alternative exists.

All three, not any one. A decision that fails any one of them needs no ADR. It
is recorded where it lands: in the code, the spec or the commit. This is an AND
test. A looser paraphrase of it, such as "raise ADRs sparingly", is not the
test.

## The minimal record

A record holds four things:

- A slug title.
- The decision, in a sentence or two.
- The trade-off that it settles.
- The rejected alternative, and the reason for its rejection.

A record has no status line, no date, no number and no template sections that
carry nothing.

## Where ADRs live

ADRs live in `docs/adr/`, one file for each record, and each file is
**slug-named**: `docs/adr/<slug>.md`. The slug *is* the ADR's identity. Cite an
ADR by its slug or its title, never by a number. Create the `docs/adr/`
directory only when the first ADR is needed.

A multi-context repo is a repo with a root `CONTEXT-MAP.md`, a list of its
glossaries. The `keeping-the-glossary` skill states that file. In such a repo,
a split of the set is **conditional on the repo's shape**, not automatic:

- **Split** the set when the contexts are *peers*, each with its own subtree as
  its root. System-wide decisions go under the root `docs/adr/`. The decisions
  of one context go under that context's own `docs/adr/`. The map points to
  where each context lives.
- **Stay flat**, with one root `docs/adr/` for the whole repo, when a split
  cannot produce that partition. The usual case is a context that occupies the
  **repo root**. Its ADRs have no place but `docs/adr/`. So a split moves the
  nested context's records out, and the root set stays just as mixed. The
  other case is a set so small that one directory is the cheaper index. In a
  flat set, `CONTEXT-MAP.md` records which context **owns** each record. The
  slug is then unique **repo-wide**, not unique in each directory.

Choose on the evidence, not on the letter of the rule. A split exists to give a
partition that a reader can trust. A split that leaves the root directory still
mixed adds a second search path and gives nothing for it.

## The set is a minimum coherent set

A session reads only the ADRs that its task cites: three ADRs, not fifty. That
curation works only when `docs/adr/` is a **minimum coherent set describing
the current design**, not a chronology that only grows.

So a session that *changes* a decision that an ADR already records **reworks
the set in place**. It **never appends a superseding record**:

- **Edit in place.** Rewrite the affected record to state what *now* binds and
  why. Merge two records whose decisions converged. Split a record that turned
  out to cover two independent decisions. Delete a record whose decision no
  longer holds. Write no `superseded by` and no status line. The records hold
  the present, and the version control system holds the past.
- **Keep the set minimal.** After the edit, the set should be the fewest
  records that coherently explain the current design. A rework that leaves both
  the old record *and* a new one live fails the test.
- **Reconcile every citation.** A merged or deleted record leaves dangling
  references. Search for its slug in the notes that plan the work, in the
  other records and in `docs/`. Fix or delete each pointer. A dangling
  citation is a defect, not an acceptable side effect.

## Bringing a research finding into the set

An adopted research finding gets a **bridge pointing both ways**. The survey
under `docs/research/` gains a section that names the ADRs where its findings
landed. Each of those ADRs cites the survey by primary source in its rationale.
A finding left only in `docs/research/` binds nothing. With the bridge, a reader
of either artifact can trace the chain without doing the research again.

A finding that overturns a recorded decision rewrites that record under the
rule above. It does not create a superseding record.
