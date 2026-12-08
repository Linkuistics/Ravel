# spine-documents-conversion-k115

## Goal

Convert the document part of `grove` by the writing rules, before any cleanup edit
of the skill. Make no other edit.

## Context

- The files that this leaf covers:
  - `DOCUMENT-CONTRACT-FORMAT.md` and `FIGURE-FORMAT.md`
  - `references/house-style.md`, `references/documentation-toolchain.md` and
    `references/grove.md`
  - `references/review.md` and `references/integrate-review.md`
- The original text is at the snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/grove/`.
- Question 13 of `review-method-k29`: the conversion of a skill is its own
  change, before any other edit of that skill.
- The cleanup protocol in the corpus-review brief, steps 1 to 4.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Done when

- Each file that this leaf covers is converted whole, as its own change. The
  checker passes, or a marked departure accepts each finding.
- Quotations of a person and licence texts keep their words. Upstream prose
  converts, and its provenance comment says "adapted".
- Each reworded pinned statement has its new row in the folder's conformance
  manifest, in the same change. Its retired wording is in the folder's list
  of removed paraphrases.
- The leaf made no other edit. It removed no repetition, moved no text and
  changed no meaning.
- The folder's checks and the root `check` pass.

## Notes

- This leaf ends the conversion of `grove`. No cleanup edit of the
  skill comes before it.
- `spine-documents-k98` cleans up these files after the conversion. Its review
  compares the snapshot text with the cleaned-up text, so it covers this
  conversion. This leaf cuts no review.
- Meaning wins over a rule. Where a rule would weaken the behaviour of the
  skill, keep the wording and mark a departure.
- The skill is too large for one session, so several leaves convert it. The
  integration `review-plan-k109` gives the reason.

## Decisions (running log)

**The seven files matched the snapshot.** On 2026-12-09 each file matched its
text at `d6f362ff`, under `looper/plugins/grove/skills/grove/`. Grove had
converted four of them before the snapshot. `DOCUMENT-CONTRACT-FORMAT.md`,
`FIGURE-FORMAT.md`, `references/house-style.md` and
`references/documentation-toolchain.md` passed both copies of the checker,
with marked departures for their pinned statements.

By step 1 of the writing
skill's procedure, a clean document needs no conversion, so these four files
did not change. The loop leaf treated `driver.md` the same way. A scan of the
four files for contractions, Latin abbreviations and "iff" found none.

**Three files converted, each as its own change**, with `jj commit` and the
file as its fileset. The order was `references/grove.md`,
`references/review.md` and `references/integrate-review.md`.

- `references/grove.md` held a region marked `pending`, from its start to its
  third heading. The conversion removed the `pending` and `on` markers and
  converted that region. The rest of the file was already converted.
- `references/review.md` had 5 hard findings, and
  `references/integrate-review.md` had 16.

Both copies of the checker passed after each change: the repository's copy and
the copy that this session's gate runs.

**No pinned statement changed.** Each pinned phrase of the three files keeps
its words, so no row of the manifest changed. The list of removed paraphrases
needs no new row. The looper folder's conformance check reports 143
single-source rows and 562 loaded-path checks, and every assertion holds after
each change.

**Pins outside the manifest.** A scan took every quoted literal from the code,
script and data files of the repository, `.grove/` excepted. It listed the
literals that each file held before its conversion, and then each one that the
converted file lost. The pins that bind these files are in
`looper/crates/grove/tests/plugin_fallback.rs`. Each stays word for word:

- In `references/grove.md`, the six binding sentences of the citations, the
  heading "What the cited craft skills carry", and "Grove does not ship these
  skills, and an installation can omit any of them".
- In `references/review.md`, "Grove's procedure and artifact requirements bind
  when the skill is absent", after the code span "the `codebase-design` skill".

The scan reported only common words that no test reads from these files, such
as "pending" from the removed marker. Its control was seen to fail: against a
scratch copy of `references/integrate-review.md` with "the review's commit"
changed to "the commit of the review", it reported that pin.

**The class names of the triage keep their words.** "A contract stated
unclearly" and "noise raised for want of context" name the classes of a
finding. Records in other folders use both names, such as the evidence of the
design folder. So the conversion kept them, and it changed no other file.

**Word changes, by rule.**

- `synonym-rotation`: in `references/integrate-review.md`, "fix" became
  "repair", because the pinned threshold sentence says "repair". In
  `references/grove.md`, "Verify" became "Check", because the file says
  "Nothing checks".
- `literal-sense` and `no-slang`: in `references/grove.md`, "lands in", "die
  with the process", "keep the set honest" and "skew" became literal words. The
  family files lost "smuggled in", "land green", "performatively agreeing",
  "the agreed bar" and "keeping them there is what makes".
- `semicolon` and `long-sentence`: the long sentences of the two family files
  became short sentences.
- `vertical-list`: four runs are now lists. They are the three format files in
  `references/grove.md`, the five reads in `references/review.md`, and the four
  classes and the five integration kinds in `references/integrate-review.md`.
- `long-paragraph`: the first paragraphs of `references/grove.md` and
  `references/review.md` split in two, and so did two paragraphs of
  `references/integrate-review.md`.

**Readings that the conversion settled.** The cleanup review should check each
one against the snapshot.

- `references/grove.md` called the task tree the "only ephemeral" artifact. It
  now says "only short-lived".
- `references/grove.md` said "Briefs and the glossary partition on orthogonal
  axes". It now says that they "divide the work along independent axes".
- `references/grove.md` said "never by expecting the next session in the same
  loop to behave differently". That prohibition is now a sentence of its own,
  and it starts "Do not check it by expecting".
- `references/review.md` said "is a solution smuggled in as a requirement?".
  It now asks "Does a requirement hide a solution inside it?"
- `references/review.md` said "does each land green without waiting on a
  sibling?". It now asks whether each slice lands "with its checks passing".
<!-- tc: depart synonym-rotation because this item quotes the snapshot text -->
- `references/integrate-review.md` said "verify each finding rather than
  performatively agreeing". It now says "do not agree with it only for show".
- `references/integrate-review.md` said "Accept genuine trade-offs visibly
  against the agreed bar". It now says "judged against the agreed acceptance".
- `references/integrate-review.md` said "classifying it that way is the triage
  working". It now says "To classify it so is the triage working as intended".

**Defects that the cleanup owns.** The conversion left these, because each
change adds teaching or changes a fact. `spine-documents-k98` decides them.

- `references/grove.md` describes design history that no agent acts on:
  "Grove once carried the methodology inside the binary".
- Several terms have no local explanation: "Ubiquitous Language", "bounded
  context" and "grain test" in `references/grove.md`, and "AFK", "slices
  vertical" and "seams at the right height" in `references/review.md`.
- "For want of context" is an old phrase, and other records use it as a class
  name. A rename would reach those records.
- `references/integrate-review.md` says "edits what was asked for" and names no
  actor.

**The owner reported a change to a supported harness.** During this session,
on 2026-12-09, the owner wrote: "Gemini CLI has been deprecated in favour of
AntiGravity CLI". The root brief still names Gemini CLI as a supported harness,
and the leaf `gemini-cli-trial` plans a real trial on it.

The owner then
wrote: "This affects both what we have done in this grove, and some of the
future tasks." Then: "We need to switch to AntiGravity CLI. You will need to
install it." Then: "Remember we use mise bootstrap for our installations."

**The switch became a leaf, and `agy` is installed.** The owner's words change
the scope of the grove, and a session of this kind changes no delivered work
for it. So this session cut `antigravity-switch-k165`, a `requirements` leaf,
at the grove root before `pack-shipping-k12`. That leaf settles the open
questions with the owner and cuts the leaves of the switch. The root brief
waits for it.

The session installed Antigravity CLI 1.5.25 with
`mise bootstrap packages use -g brew-cask:antigravity-cli`. A first run without
`-g` wrote the entry into the repository's root `mise.toml`. The session
restored that file from its parent change before any commit.

The Obsidian note
"AI Dev Tooling" now has a section for Antigravity CLI. `mac-check` exited 10,
for manual review. Its one row that needs attention is the owner skill switch,
because `.claude/settings.json` differs from its receipt. That row does not
concern this installation.

**The checks pass.** After each conversion, the checker, the looper folder's
conformance check and `plugin_fallback.rs` passed. The first run of the root
`check` exited 0, but the root `mise.toml` changed during that run, so it is no
measurement.

The second run began after the last edit outside `.grove/`, and it
exited 0. A digest of the root `mise.toml` and the three converted files was the
same before and after it. The launcher ran 518 tests and the looper ran 922,
and all passed. Every conformance assertion held.

**This leaf cuts no review, and it names no provider evidence.** No live
review names this leaf, and this session carries no provider evidence. The
node `looper-review-k71` still holds live leaves, so no node closes.
