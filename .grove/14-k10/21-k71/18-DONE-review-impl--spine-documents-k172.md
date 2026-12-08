# spine-documents-k172

**Reviews:** spine-documents-k98

## Goal

Challenge the cleanup of the document part of `grove`, Grove's common skill.
These files state what a document contract and a figure promise their reader.
They hold the default rules for the words of a document set, and dated facts
about formats and renderers. They also say where a durable result goes, and they
hold the procedures of the five review kinds and the five integration kinds.
The editorial stages, the authoring sessions and every review and integration
session act on them. A lost or changed rule here changes what those sessions
write.

## Context

- **The original text.** The snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/grove/`. Compare these files:
  - `DOCUMENT-CONTRACT-FORMAT.md` and `FIGURE-FORMAT.md`
  - `references/house-style.md`, `references/documentation-toolchain.md` and
    `references/grove.md`
  - `references/review.md` and `references/integrate-review.md`
- **The cleaned-up text.** The same files under
  `skills/looper/plugins/looper/skills/grove/`, in the commit of
  `spine-documents-k98`. Commit `f8ca3a1d` moved the files without a change.
  Then `spine-documents-conversion-k115` converted three of them by the
  writing rules, before the cleanup. The other four matched the snapshot.
- **The contract.** The record of intended semantics,
  `skills/looper/docs/semantics/grove.md`, its part "The documents". The
  cleanup also changed the record's opening table and its paragraph on pinned
  wording under "Sources".
- **The proposals.** `skills/looper/docs/semantics/proposals.md`, its section
  "The document part of `grove`".
- **The design of the rule move.** `docs/adr/skills-are-layered-by-subject.md`
  and the section "The rule move, row by row" of the node brief,
  `_looper-review.md`.
- **The design that these rules came from.**
  `looper/docs/specs/documentation-guidance.md`, with the decision records
  `looper/docs/adr/a-rendered-figure-ships-with-its-source.md` and
  `looper/docs/adr/a-reader-checkpoint-is-a-requirements-leaf.md`.
- **The pins.** The folder's manifest
  `skills/looper/plugins/looper/conformance/rules.tsv`, the fragments in
  `skills/scripts/conformance.test.sh`, and
  `looper/crates/grove/tests/plugin_fallback.rs`.
- **Files that the settled readings cite.** `references/decompose.md` and
  `references/execute.md` of the same skill, `SPEC-FORMAT.md`, and the skills
  `grove-draft`, `grove-art` and the reader checkpoint procedure
  `grove-requirements/reader-test.md`.
- **The observations of the earlier reviews.** Commits `7b93c0ff`, `0d3d4e39`
  and `76cd55e1`, each under "spine-documents-k98".
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of the skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **Did a rule, an exception or a threshold change?** Compare each file of
   the original with its cleaned-up form, sentence by sentence. Look for a
   rule that is weaker, stronger or gone. Look also for a changed example,
   condition or scope, and for a new instruction that the agent would act on.
2. **Do the settled readings hold?** The record names nine, in "Readings that
   the cleanup settled". Each changed the text of a file. Judge whether the
   cited sources support each reading. Otherwise the owner must decide it.
   Weigh four with care, because each changes the scope of a rule's words.
   They are the promise of a default for an absent part, and the three
   textual forms of a figure. They are also the inline diagram, and the
   request for a local read in VS Code.
3. **Do the new explanations state their subjects correctly?** The cleanup
   added explanations of the C4 levels, the reflexive list of three and a
   pass series. It explained a vertical slice and the height and count of
   test seams. It also explained AFK, the producer and the noise class of a
   finding. It also added a labelled example
   of the walk of prose contracts. Check each against the rest of the skill,
   the design and the house style's section "Beneath Google's guide". Look for
   an explanation that adds a fact, narrows a name or contradicts another
   file.
4. **Do the renamed concepts keep their meaning?** The record's table "Names
   that changed" lists each pair. Judge whether each new name says the same
   thing, and whether another file still uses the old name.
5. **Was the removal safe?** The cleanup removed one passage of design history
   from `references/grove.md`. Judge whether it carried a rule or a reason
   that the agent acts on.
6. **Does the record state the original?** Look for a rule of these files
   that the record leaves out or misstates. Check the boundary of the rule
   move against the node brief's map and the decision record.
7. **Is a change unflagged?** The cleanup adds one proposal. A substantive
   change that it made without a proposal joins the proposals, for the owner.
8. **Did a pin break?** Check each phrase that `rules.tsv` pins in these seven
   files. Check each fragment that `conformance.test.sh` drops by line, which
   must stay on one line. Check the citations that `plugin_fallback.rs` pins,
   with their case and their markup. Check that each file still names, in
   code font, every file that it named before. Those names build the loaded
   path of each kind.
9. **Do the provenance comments and licences hold?** `FIGURE-FORMAT.md` adapts
   the C4 model and `references/house-style.md` adapts Google's guide, both
   under CC BY 4.0. Check each comment and each notice in `LICENSES/`.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are the cleaned-up skill directory and the
shared instructions of the clarity reviewer. Compare the explanation of the
subagent with the record.

The subagent reads the whole skill directory. The later cleanup
`looper-kinds-k99` covers `configure-grove`, `grove-finish` and the three
planning kinds, not this skill. Report each finding about another part
of `grove` under its own heading. The chains of those parts are done, so the
sitting can decide it.

The sitting `looper-decisions-k100` decides the proposals after every review
of this folder.
