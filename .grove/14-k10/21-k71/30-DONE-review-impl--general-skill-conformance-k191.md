# general-skill-conformance-k191

**Reviews:** general-skill-conformance-k184

## Goal

Try to break the conformance runner's extension to the general skills, and
the text repairs that its first reading caused. Report findings, and change
no file.

## Context

- The producer's commit, found by its handle
  `general-skill-conformance-k184`. Read its diff against the current source.
- The contract: `docs/adr/skills-are-layered-by-subject.md`, sections "How a
  session reaches a general skill" and "Checks". Also
  `looper/docs/specs/external-pack-contract.md`, sections "References between
  skills" and "Conformance".
- The producer's completion conditions, in its leaf body.
- `skills/scripts/conformance.sh`, `conformance.awk`, `conformance.test.sh`
  and `looper/scripts/check-packs.sh`.
- The changed text of `technical-communication`, `doubt-driven-development`
  and `writing-code-walkthroughs`, against their text at the producer's
  parent commit. Question 9 of `review-method-k29` defines a substantive
  change.

## Done when

- Each doubt below has a finding or a stated reason that it holds, with the
  command or the passage that shows it.
- Each finding names the file and line, the failure and the input that
  produces it.

## Notes

The specific doubts:

- The alone run of a general folder must check the Grove half only for the
  kinds that the folder ships. It must report each other Grove half as not
  checked, and it must count no such row as delivered. Find a predicate or an
  owner list for which the run checks too much or too little. Find one for
  which it counts a row twice.
- The run of core must fail a general row whose predicate binds no kind.
  Find a row of a general skill that escapes that rule. One candidate has
  several owners in different skills or different folders.
- The runner supplies the shipped general folders when core is the shipped
  core, and none for a core that `--skills` names. Find a run that reads the
  shipped core without all three folders. Find one that reads a folder
  twice, such as through a path with a symbolic link.
- The sibling path now resolves only in the referring skill's own root. Find
  a delivery route on which `skills/` and `craft/` share one directory. On
  such a route, the rule rejects a path that a session can read.
- The class `repo` now takes `AGENTS.md` and `CLAUDE.md`. Judge whether that
  extends the runner for a real kind of token, or hides a defect by a change
  of rule.
- Each of the four required controls must fail on a broken runner. Find a
  broken runner that passes a control, or a control whose clean reading
  passes for the wrong reason.
- The text repairs must keep each skill's behaviour. Judge whether the
  rewording in `doubt-driven-development` changes what an agent must do.
  Judge whether the prefix `references/` changes how a session finds a
  reference file of `technical-communication`.
- The contract, the READMEs and the records must state what the runner now
  does. Find a statement that the extension made false.

## Decisions (running log)

**The review uses source evidence only.** The producer is commit
`056d44094577`, immediately before this session's empty change. The graph CLI
refused `list_projects` because an unverified CBM generation was active. No
graph result or coverage claim is used. No test, build, lint or format command
runs in this inspection-only session. The producer's recorded passing checks
are evidence of its run, not a new verification by this review.

**Three source-derived runner defects meet the repair bar.** An alone run can
count the same general row as both not checked and delivered. Supplying only
`--rules` suppresses all default general folders while retaining the shipped
core. Source identity uses logical path strings, so a symbolic-link alias can
make one general folder enter the inventory twice. Each contradicts an
explicit producer completion condition. The findings below give the inputs
and source paths; they are derivations, not executed reproductions.

## Findings

### F1 — P2: exclude an unchecked Grove half from the delivered total

**Location:** `skills/scripts/conformance.awk:683-684`, after the unchecked
classification at lines 666-670.

**Input:** the existing `new_general_fixture` asking folder, run alone as
`--general <fixture>/asking --alone`. Its second behavioural row has predicate
`static({planning,ask})`. The folder ships `ask`, which reaches the owner,
but does not ship `planning`.

**Failure derived from the source:** `every_kind_shipped` returns false, so
the row increments `grove_unchecked` and prints "not checked". The function
continues into the bound-kind loop. The shipped `ask` succeeds and increments
`path_checks` for that same row. This contradicts the requirement to count no
such row as delivered. `static(all)`, the family predicates and `on(t) @ F`
have the same problem whenever a local kind reaches the owner.

The existing clean control at `skills/scripts/conformance.test.sh:1043`
asserts the entry count and the unchecked count, but never asserts the
loaded-path total. It therefore accepts this incorrect double accounting.
The local kinds still need their path assertions; the finding concerns what
the reported delivered total proves.

### F2 — P2: a manifest override must not remove shipped-core dependencies

**Location:** `skills/scripts/conformance.sh:135`, used by lines 163-168.

**Input:** from the repository root,
`bash skills/scripts/conformance.sh --rules skills/looper/plugins/looper/conformance/rules.tsv`.
This names the very same manifest as the default invocation and supplies no
`--skills` override.

**Failure derived from the source:** `--rules` sets `core_overridden=1`, so
the default general set is empty. `skills_dir` still names shipped core.
The run consequently omits all three general folders even though it reads
shipped core. Today this drops their file and entry checks; once a core load
depends on a moved rule, it also produces unanswered loads on a valid tree.
The contract makes the fixture exception for a core named by `--skills`, not
for a manifest-only override. The identical manifest must not change which
skill sources are read.

### F3 — P2: deduplicate source aliases by their physical directory

**Location:** `skills/scripts/conformance.sh:117` and `:174`, consumed by the
inventory loops at lines 243-251.

**Input:** let `/tmp/communication-alias` be a directory symlink to this
checkout's `skills/communication/plugins/communication`, then invoke
`bash skills/scripts/conformance.sh --pack /tmp/communication-alias`.
The equivalent fixture case supplies a general folder by its real path and
supplies that same folder by an alias with `--pack`.

**Failure derived from the source:** `source_dir` uses logical `pwd`, so the
alias remains a different string from the default general path.
`is_general` compares only those strings. The default loop reads the general
folder, and the pack loop reads its alias again. The engine reports its kind
skills as duplicates even though this is one source directory. Alone, the
alias also loses the default folder's general classification and omits its
craft directory. This violates the promise that a general folder named as a
pack is read once as a general folder. The same-path control at
`skills/scripts/conformance.test.sh:1093-1099` covers neither alias case.
A physically separate copy should still be diagnosed as a duplicate source
of skill names, as that control already requires.

## Results for each doubt

1. **Alone-run scope and counting:** F1. `bound_kinds` at
   `conformance.awk:533-570` selects only the inventory's kinds, so the path
   assertions themselves do not check an absent kind. The static set test
   at lines 578-587 correctly distinguishes a fully local explicit set from
   one with an absent member. The defect is the meaning of the success count
   after that distinction, not a reason to stop checking local kinds.
2. **Unbound general rows, including several owners:** no escape found in
   this bounded read. Owner validation at `conformance.awk:609-620` rejects
   an owner in another folder. For valid owners in several skills of one
   folder, lines 643-653 preserve `general=1` if any owner is general, and
   lines 671-674 fail when no kind binds. Owner ordering does not reset that
   flag. This holds for both a static predicate with no shipped matches and
   an `on` predicate whose file reaches no kind. Invalid predicates fail
   separately at lines 657-659. No runtime experiment is claimed.
3. **Default folders and duplicate sources:** F2 and F3. With no overrides,
   the default list at `conformance.sh:102-105` supplies all three folders.
   `--skills` suppresses those defaults as intended for a fixture. Explicit
   `--general` replaces the set as documented. The identical literal
   `--pack` path is skipped by lines 248-249; aliases are not.
4. **Sibling roots on delivery routes:** no counterexample found among the
   documented current routes. The source snapshots preserve `skills/` and
   `craft/` as separate directories. Native Claude Code session plugins do
   put wrappers together under `skills/`, but those wrappers tell the agent
   to read the real skill in its snapshot, rather than relocate its body or
   supporting files (`launcher/docs/specs/skill-discovery.md:924-932`).
   `resolve_sibling` at `conformance.awk:374-380` therefore matches the
   resource location on those routes. The removed manual installer is not
   evidence of a current shared-root delivery route.
5. **The instruction-file class:** the change is justified.
   `technical-communication/SKILL.md:62-63` gives `AGENTS.md` as an example
   of a project's instruction files, not as a resource that the skill ships.
   `CLAUDE.md` is the same class of token. Exact-name classification at
   `conformance.awk:308` does not excuse an arbitrary absent skill resource.
   The control at `conformance.test.sh:220-228` changes the name to
   `AGENT.md` and expects the missing-file failure.
6. **The four required controls:** by inspection each has a relevant clean
   case and a failing case, and each dirty assertion requires status 1 plus
   the specific diagnostic (`conformance.test.sh:75-82`). The missing-kind
   load case at lines 1052-1058 targets the Grove path check; the missing
   owner edge at 1060-1066 targets the entry check; omitted practice at
   1068-1073 targets an unanswered load; the absent trigger at 1075-1081
   targets the no-bound-kind check. Removing each corresponding failure
   removes the diagnostic that its assertion requires. This is a source
   assessment of those four mutations, not a fresh execution or a claim that
   they cover every broken runner. F1 and F3 give gaps in the additional
   clean-count and source-identity controls.
7. **Text behaviour:** the producer-parent diff changes no instruction of
   doubt-driven-development's review route. The selected-leaf predicate,
   separate review leaf, routine checks and canonical reconciliation rule
   remain. The new words still direct the agent to the common skill's
   procedures, whose register supplies their paths. The change of names is
   covered by question 9's wrong-path/rewording exception, rather than an
   unapproved policy change. The `references/` prefix of the writing rules
   names the same intended files explicitly at the skill root. Rule 3 of
   the pack contract resolves supporting-file references from that root,
   so the prefix also works inside a supporting file. Both provenance URLs
   keep their original targets and attribution; removing code font changes
   no normative dependency. The screen remains pending in its own leaf.
8. **Records and documentation:** the README and Taskfile changes describe
   the default runs correctly, but the `--rules` and alias cases contradict
   the pack contract's input and single-read promises (F2 and F3). One
   additional stale statement is `docs/adr/skills-are-layered-by-subject.md:192-193`:
   "The text of the writing rules does not change, so their part does not
   run." The producer did change that text and cut `screen-rerun-k190`,
   whose completion conditions explicitly run both affected skills. This
   sentence should be reconciled alongside the runner repairs. It does not
   cancel or block the already scheduled screen. No separate leaf is needed
   for this documentation correction.

## Fresh-reader comparison

Clarity for a person, the first axis of this review, was judged by a model
that reads for a person. It is a stand-in's verdict, not a person's.

Three isolated readers received the current skill directory and the unchanged
instructions in `skills/communication/docs/clarity-reviewer.md`, without the
producer's conclusion, original text, semantic record or proposals. Required
Ravel guidance was supplied separately. None edited files or ran checks.

- **Doubt-driven development:** the reader described an early challenge of a
  consequential decision, extraction of artifact and contract without the
  author's verdict, independent review, ordered triage and a bounded loop.
  It distinguished Grove's separate-review route from the local process and
  understood that the common skill supplies the external procedures. It
  could not fully recover those procedures from this directory alone. Its
  marked passages included the third permitted decline, the cycle bound,
  task roles and several Grove operations. Those instructions were already
  present at the producer's parent; the diff substitutes the canonical
  procedure names for their paths and keeps the delegation to Grove. The
  reader's explanation agrees with the intended-semantics record's sections
  on purpose, the five steps and work inside a Grove leaf. Its questions do
  not demonstrate a new policy change from this repair. It read all four
  files of the skill, including both references and the licence.
- **Technical communication:** the reader described the precedence of the
  human's request, meaning, the reader, sentence rules and house style. It
  recovered the reference reads, hooks, checker limits, exception comments
  and separate document-conversion change. Its marked passages concern the
  existing conversion branch, checker invocation, headings and hook terms.
  These passages are unchanged by the prefix repair. The explicit reference
  names did not cause it to find different reference files or infer a new
  writing obligation. This agrees with the semantic record's core and
  reference-file sections. It read the main file, always-on files, ten
  references, licence and human-facing script text. It did not interpret
  executable behaviour or read the two compiled Python cache files.
- **Writing code walkthroughs:** the reader described an agreed authoring
  contract, source inventory, reader-led concept order, exact source
  fragments when required, incremental checks and separate technical and
  editorial review. Its questions concern existing intake wording, source
  comparison and private names. The producer changed only the provenance
  link's presentation; those instructions are unchanged. The explanation
  agrees with the semantic record's purpose and authoring, source-fragment
  and review requirements. The directory holds only `SKILL.md`, which it
  read completely.

These are model-reader observations, not trials of skill execution. They do
not replace the pending screen or establish human understanding. Existing
clarity questions do not widen this runner review into a second cleanup of
the three skills.

**The next step is one integration sibling.** It triages this review's
findings against the existing acceptance conditions and performs the needed
repairs and verification. It runs before the rule-moving leaves that consume
this runner. That finite handoff directly serves the root's corpus-review
and documentation conditions; it introduces no new subgoal or review round.
