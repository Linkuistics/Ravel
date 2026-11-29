//! The shipped methodology's **session-kind** surface, asserted against the
//! two things that cannot drift from the shipped behaviour: the plugin's own
//! `grove-<kind>` skill set and the real `grove-llm` command model.
//!
//! The obvious way to write this file is a list of retired spellings —
//! `**Kind:**`, `**Harness:**`, `--harness-a`, `seventeen` — checked one by one.
//! That version answers only the question its author thought to ask. It passes
//! forever once those strings are gone, it passes unchanged the day a *twentieth*
//! kind ships undocumented, and it passes unchanged the day an example is written
//! with a filename shape the parser rejects. All three failure modes are silent.
//!
//! So each claim here is generated from a source that moves when the product
//! does:
//!
//! * The **set** comes from [`shipped_kinds`] — the `grove-<kind>` skills that
//!   core ships — so a kind added by authoring a core skill fails until
//!   `TASK-FORMAT.md` gives it a row whose pack is `grove`. The kinds of an
//!   external pack are outside this test, and the table states no count of the
//!   whole set. The set came from a compiled `Kind::ALL` until `open-kind-k20`
//!   deleted it; the plugin is now where the set exists, which is also the only
//!   place a *reader* can find it.
//! * The **filename grammar** is enumerated out of the guidance itself, and each
//!   concrete example is put through `TaskName::parse` — the same call `pick`,
//!   `resolve` and the grow verbs make — so an example the binary would refuse
//!   fails whether or not anyone thought to look for it. Only a grammar sketch
//!   (`NN-<session-kind>--<slug>-k<key>.md`), which no tree could hold, takes an
//!   explicit placeholder path — and that path is a *judgement*, not an
//!   exemption: it holds a sketch to the canonical `--` between kind and slug,
//!   because a sketch reaches no parser and nothing downstream would. It did
//!   not until `decompose-help-separator-k222`, and what it let through was
//!   `leaf-decompose --help`'s own first-child name.
//! * The **flags** come from `grove-llm`'s clap model **indexed by verb**, so a
//!   flag the docs invent — or one the CLI drops, or one documented on a verb
//!   that does not own it — fails from either side.
//!
//! Three limits, stated rather than papered over. A filename whose *slug* begins
//! with a kind word (`01-design--notes-k4.md`) is indistinguishable from a kinded
//! name by inspection; that ambiguity is in the grammar itself, and nothing
//! outside the filename resolves it — the format witness that used to went with
//! migration (`delete-migration-k6`). The
//! flag sweep only judges a line that names a hyphenated `grove-llm` verb, so a
//! flag discussed in bare prose is out of scope — the check under-covers rather
//! than lying about coverage. And **a sketch is judged by inspection on four
//! things and no more**: a position, a kind token, the `--` after it, and a
//! non-empty slug ending in a non-empty key. The production slug validator, the
//! key's digits and the canonical position width belong to `TaskName::parse`,
//! which no sketch reaches — so `NN-<session-kind>--<slug>-k<key>.md.md`,
//! `5-<session-kind>--<slug>-k<key>.md` and a placeholder slug that would be
//! refused concretely all read as well-formed here. Widening the sketch path to
//! cover them means re-implementing the production validators against
//! placeholders — growing back the hand-rolled oracle `sweep-k37` demoted to an
//! explainer, in the one place no parser can take over from it. The
//! separator is in the list because it is the one rule whose violation has no
//! reading at all (`docs/adr/task-names-are-canonical.md`), and because a sketch
//! is the only place a violation of it can survive.
//!
//! Every sweep carries both controls, because a sweep that cannot fail is worth
//! nothing: each classifier is shown rejecting the shape it exists to reject and
//! accepting the one it exists to allow.
//!
//! **One surface here, and two that left.** Every sweep above reads the shipped
//! skills as *documents*, and each is generated from [`shipped_kinds`] so that a
//! twentieth kind fails in it. That set is read off the plugin directory rather
//! than listed, without which every claim on this page is a claim about whatever
//! someone remembered to type.
//!
//! The **session-ending guard** read the corpus as composed mandates, and the
//! **family-scope guard** read the units' declared `kinds=` scopes as data.
//! Composed mandates and unit markers are both what this workstream deleted. The
//! ending guard's per-kind claims moved to `tests/prompt.rs`, the seam that still
//! makes a per-kind selection; the family-scope guard had no such seam to move
//! to and is simply gone, because a scope a human had to widen by hand is no
//! longer a thing `content/` contains. The finish ending's prose is covered by
//! the plugin's conformance inventory, and instructed verbs by its CLI sweep.

mod support;

use clap::CommandFactory;
use grove_loop::{Kind, Parts, TaskName};
use ordinal_fs_tree::{EntryName, Found, Verdict};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// The surfaces

const TASK_FORMAT: &str =
    include_str!("../../../../skills/looper/plugins/looper/skills/grove/TASK-FORMAT.md");
// The spine's `SKILL.md` is deliberately not a surface here. It carried the
// kind-routing table until `plugin-spine-k16`, which is why the taxonomy claims
// below used to be asserted over it as well; it now holds no list of kinds and
// no count of them, and `shipped_markdown()` reaches it for every claim that is
// about the corpus as a whole rather than about the taxonomy's home.
/// The Execute step's procedure. `SKILL.md` states the *condition* — the kind is
/// in the filename, from the set the plugin ships — and the enumeration of the
/// kinds a summarising surface must spell out rather than derive lives in the
/// file that condition routes to.
const EXECUTE_REFERENCE: &str =
    include_str!("../../../../skills/looper/plugins/looper/skills/grove/references/execute.md");

/// The repository root. It was `CARGO_MANIFEST_DIR` while every test lived in
/// one package; `loop-crate-verbs-k21` split them across two, so the marker is
/// the workspace manifest rather than whichever package compiled this file.
fn manifest_dir() -> PathBuf {
    support::repo_root()
}

/// The session kinds the shipped plugin declares — one `grove-<kind>` skill
/// each, read off the directory rather than listed.
///
/// **This is where the kind set lives now.** `open-kind-k20` deleted
/// `Kind::ALL`: the machinery holds no enumeration, so the only honest source
/// for a sweep is the methodology's own delivery. The bare `grove` directory is
/// the shared spine every kind reads, not a kind, and is excluded. A directory
/// whose token is not well-formed panics rather than being skipped — a silently
/// dropped kind is a sweep that shrinks without saying so.
fn shipped_kinds() -> Vec<String> {
    let mut kinds: Vec<String> = fs::read_dir(support::core_source_dir().join("skills"))
        .expect("the plugin must ship a skills directory")
        .map(|entry| entry.expect("readable directory entry"))
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .strip_prefix("grove-")
                .map(ToOwned::to_owned)
        })
        .inspect(|label| {
            Kind::new(label)
                .unwrap_or_else(|error| panic!("`skills/grove-{label}` is not a kind: {error}"));
        })
        .collect();
    kinds.sort();
    assert!(
        kinds.len() > 3,
        "the walk found {} `grove-<kind>` skills — a mis-scoped walk reports a clean \
         surface for the wrong reason",
        kinds.len()
    );
    kinds
}

/// Every `.md` file the shipped `grove` plugin carries, read from disk rather
/// than listed, so a file added to a skill joins the sweep by existing.
///
/// **The subject moved at `delete-provisioning-k19`, and the claims did not.**
/// This used to walk `content/`, the corpus the binary embedded and swept into
/// three personal skill directories. The binary writes no directory now; the
/// same corpus is the `skills/` of Grove's core skill source,
/// `skills/looper/plugins/looper` in the Ravel repository, installed the way
/// every other skill is. Every sweep below asks what the methodology a session reads
/// says, which is a question about these bytes wherever they are delivered from.
fn shipped_markdown() -> Vec<(PathBuf, String)> {
    fn walk(path: &Path, out: &mut Vec<(PathBuf, String)>) {
        if path.is_dir() {
            let mut entries: Vec<PathBuf> = fs::read_dir(path)
                .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()))
                .map(|entry| entry.unwrap().path())
                .collect();
            entries.sort();
            for entry in entries {
                walk(&entry, out);
            }
            return;
        }
        if path.extension().is_some_and(|extension| extension == "md") {
            let text = fs::read_to_string(path)
                .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()));
            let relative = path
                .strip_prefix(support::core_source_dir())
                .unwrap_or(path);
            out.push((relative.to_path_buf(), text));
        }
    }

    let mut out = Vec::new();
    walk(&support::core_source_dir().join("skills"), &mut out);
    assert!(
        out.len() > 3,
        "the walk found {} shipped methodology files — a mis-scoped walk reports \
         a clean surface for the wrong reason",
        out.len()
    );
    out
}

// ---------------------------------------------------------------------------
// The set, and the table that names it

/// English cardinals, as far as a plausible whole kind set reaches. The guidance
/// counts no whole set now, so no word in this list may count one.
const CARDINALS: [&str; 11] = [
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
    "twenty-one",
    "twenty-two",
    "twenty-three",
    "twenty-four",
    "twenty-five",
];

/// Each disagreement between the table's core rows and the core kinds: a core
/// kind without a core row, and a label of a core row without a core skill.
fn kind_table_problems(text: &str, core_kinds: &[String]) -> Vec<String> {
    use support::CORE_PACK;
    let rows = support::kind_table(text);
    let core_labels: BTreeSet<&str> = rows
        .iter()
        .filter(|row| row.pack == CORE_PACK)
        .flat_map(|row| row.labels.iter().map(String::as_str))
        .collect();
    let mut problems: Vec<String> = core_kinds
        .iter()
        .filter(|kind| !core_labels.contains(kind.as_str()))
        .map(|kind| format!("the core kind `{kind}` has no row whose pack is `{CORE_PACK}`"))
        .collect();
    problems.extend(
        core_labels
            .iter()
            .filter(|label| !core_kinds.iter().any(|kind| kind == *label))
            .map(|label| {
                format!("the core row label `{label}` has no `grove-{label}` skill in core")
            }),
    );
    problems
}

/// Each phrase that counts a whole kind set with a cardinal. The match folds
/// case and whitespace, so a heading such as "The twenty-three kinds" counts.
/// "the five producers" and "all five `review-*` kinds" count subsets with
/// words outside [`CARDINALS`], so they do not match.
fn whole_set_counts(text: &str) -> Vec<String> {
    let collapsed = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    CARDINALS
        .iter()
        .flat_map(|word| {
            [
                format!("the {word} kinds"),
                format!("one of the {word}"),
                format!("set of **{word}**"),
                format!("listing all {word}"),
                format!("**{word}**"),
            ]
        })
        .filter(|phrasing| collapsed.contains(phrasing.as_str()))
        .collect()
}

/// The taxonomy's home names every kind, and the guidance that summarises it
/// names the four whose spelling the design changed. A twentieth kind fails here
/// the moment it reaches the enum.
#[test]
fn every_session_kind_is_named_by_the_provisioned_taxonomy() {
    let kinds = shipped_kinds();
    let missing: Vec<&String> = kinds
        .iter()
        .filter(|label| !TASK_FORMAT.contains(label.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "the spine's TASK-FORMAT.md is the taxonomy's home and does not name {missing:?}"
    );

    // The kinds a summarising surface must spell out rather than derive: the
    // three that replaced one `research` kind plus one `**Harness:**` line, and
    // the driver-reserved one no session may create. The producers and their two
    // step families are stated generatively in prose ("each with its own
    // `review-` and `integrate-review-` step"), so requiring every kind of a
    // summary would demand a table it deliberately does not carry. The doubt
    // skill's half of this claim is the doubt check of the EngineeringSkills
    // pack.
    let missing: Vec<&str> = ["research-a", "research-b", "combine-research", "finish"]
        .into_iter()
        .filter(|label| !EXECUTE_REFERENCE.contains(label))
        .collect();
    assert!(
        missing.is_empty(),
        "grove/references/execute.md must name {missing:?} — the vendor pair's two \
         kinds are what replaced a per-leaf harness declaration"
    );
}

/// The kind table agrees with core, and no text counts the whole set.
///
/// Kinds ship in several packs, and a kind exists iff its skill is installed.
/// A count in core would state facts about other repositories that this test
/// cannot read, so `TASK-FORMAT.md` states no count.
/// `docs/specs/external-pack-contract.md`, "The kind table", states this check.
/// No check covers a row of an external pack. A pack that adds or removes a
/// kind changes core's table by hand.
///
/// **One surface, not two.** The spine's `SKILL.md` carries no list of kinds
/// since `plugin-spine-k16`, so the taxonomy's only home is `TASK-FORMAT.md`.
#[test]
fn the_kind_table_agrees_with_core_and_counts_no_set() {
    const SURFACE: &str = "grove/TASK-FORMAT.md";
    let problems = kind_table_problems(TASK_FORMAT, &shipped_kinds());
    assert!(problems.is_empty(), "{SURFACE}: {problems:#?}");
    let counts = whole_set_counts(TASK_FORMAT);
    assert!(
        counts.is_empty(),
        "{SURFACE} counts the whole kind set ({counts:?}); kinds ship in several packs"
    );
}

/// Each half of the table check fails against a table that is wrong in one
/// named way, and the count sweep finds a deliberate count of the whole set.
#[test]
fn the_kind_table_check_fails_on_a_wrong_table_and_a_count() {
    let core = vec![
        "impl".to_owned(),
        "review-impl".to_owned(),
        "finish".to_owned(),
    ];
    let table = |rows: &str| {
        format!(
            "## The kinds\n\nProse.\n\n| kind(s) | its review step | its integration step | pack |\n\
             |---|---|---|---|\n{rows}\nAfter.\n"
        )
    };
    let clean = table(
        "| `impl` | `review-impl` | — | `grove` |\n\
         | `finish` — driver-reserved | — | — | `grove` |\n\
         | `research-a` + `research-b` | — | `combine-research` | `ResearchSkills` |",
    );
    assert_eq!(kind_table_problems(&clean, &core), Vec::<String>::new());

    let missing = table("| `impl` | `review-impl` | — | `grove` |");
    assert_eq!(
        kind_table_problems(&missing, &core),
        ["the core kind `finish` has no row whose pack is `grove`"]
    );

    let misfiled = table(
        "| `impl` | `review-impl` | — | `grove` |\n\
         | `finish` | — | — | `grove` |\n\
         | `research-a` | — | — | `grove` |",
    );
    assert_eq!(
        kind_table_problems(&misfiled, &core),
        ["the core row label `research-a` has no `grove-research-a` skill in core"]
    );

    assert_eq!(whole_set_counts(&clean), Vec::<String>::new());
    assert_eq!(
        whole_set_counts("## The twenty-three kinds\n"),
        ["the twenty-three kinds"]
    );
    assert_eq!(
        whole_set_counts("and one driver-owned step:\n**Twenty**."),
        ["**twenty**"]
    );
    assert_eq!(
        whole_set_counts("the five producers and all five `review-*` kinds"),
        Vec::<String>::new()
    );
}

// ---------------------------------------------------------------------------
// The filename grammar, enumerated out of the guidance

/// What an example leaf filename in the guidance turned out to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Example {
    /// `NN-[DONE-]<kind>--<slug>-k<key>.md` — the current grammar. For a concrete
    /// name this is [`TaskName::parse`]'s own verdict; for a grammar sketch it is
    /// the placeholder shape.
    Kinded,
    /// No leading token is a kind: the pre-session-kind grammar, or a slug where
    /// a kind belongs.
    MissingKind,
    /// A kind is present but consumed the whole name, leaving no slug — which is
    /// exactly what a pre-session-kind example looks like when its slug happens
    /// to be a kind word (`02-impl-k3.md`).
    KindWithoutSlug,
    /// Kind and slug are both present by inspection, and the shipped parser
    /// still refuses the name — an invalid slug (`bad_slug`) or a key that is
    /// not `-k<digits>` (`extract-knope`). This is the verdict the old
    /// hand-rolled classifier could not reach, because it never applied the
    /// production slug validator and ignored the key entirely.
    Malformed,
    /// A kind and a slug are both present and the `--` between them is not.
    ///
    /// **A sketch's verdict, and only a sketch's.** A concrete name spelled this
    /// way is refused by `TaskName::parse` itself — as
    /// `TaskNameError::MissingSeparator` — and so reaches this file as
    /// [`Example::Malformed`] like every other parser rejection; nothing is lost,
    /// because the parser has already decided. A sketch has no such backstop, so
    /// this is the verdict that has to name the defect.
    MissingSeparator,
}

/// The kind labels plus the placeholders the guidance writes in a grammar
/// sketch, longest first so `review-design` cannot be shadowed by `design`.
///
/// The labels include the kinds of external packs, because the guidance can
/// write an example leaf of any kind in the table.
fn kind_tokens() -> Vec<String> {
    let mut tokens: Vec<String> = support::kind_labels()
        .into_iter()
        .chain(["<session-kind>".to_owned(), "<kind>".to_owned()])
        .collect();
    tokens.sort_by_key(|token| std::cmp::Reverse(token.len()));
    tokens
}

/// A candidate that carries a placeholder token, so it is a **grammar sketch**
/// (`NN-<session-kind>--<slug>-k<key>.md`) rather than a name any tree could
/// hold. The shipped parser cannot judge one, so it takes the explicit
/// placeholder path below and nothing else does.
fn is_sketch(name: &str) -> bool {
    name.contains('<') || name.contains('[')
}

/// Classify one candidate filename.
///
/// **The shipped parser decides.** A concrete name is accepted only if
/// [`TaskName::parse`] returns a leaf — the same call `pick`, `resolve` and every
/// grow verb make — so an example the binary would refuse cannot keep this guard
/// green. The hand-rolled shape check below survives only to *explain* a
/// rejection; it grants no admission of its own.
fn classify_example(name: &str) -> Example {
    if !is_sketch(name) {
        if parses_as_leaf(name) {
            return Example::Kinded;
        }
        // Not a leaf (or not parseable at all): fall through to the shape check
        // purely to name *why*, and report anything it thinks is fine as
        // malformed, since the parser has already refused it. The lenient
        // separator is deliberate here: this call must be able to read a name
        // the parser refused as well-formed, or it does not demonstrate that
        // the parser is what decided.
        return match classify_shape(name, LENIENT_SEPARATOR) {
            Example::Kinded => Example::Malformed,
            explained => explained,
        };
    }
    // A sketch reaches no parser, so this call is its **whole** verdict and is
    // held to the canonical separator rather than the lenient one. Sharing the
    // lenient spelling here is what let
    // `01-<session-kind>-<first-child-slug>-k<new>.md` — a name grove would
    // refuse — be asserted as a well-formed sketch (`decompose-help-separator-k222`).
    classify_shape(name, SEPARATOR)
}

/// Whether the shipped grammar reads this name as a task **leaf**.
///
/// A guidance example is a filename, so it is offered to the domain as
/// [`Found::File`] — the same thing the level reader does with a regular file it
/// meets on disk. Only [`Verdict::Entry`] carrying leaf parts counts: `Foreign`,
/// `Malformed` and `Reserved` are all *not a leaf*, and the caller's shape check
/// then says which.
fn parses_as_leaf(name: &str) -> bool {
    matches!(
        TaskName::parse(name, Found::File),
        Verdict::Entry(TaskName::Positioned {
            parts: Parts::Leaf { .. },
            ..
        })
    )
}

/// The kind/slug separator the canonical grammar requires
/// (`docs/adr/task-names-are-canonical.md`). Pinned to the shipped parser by
/// [`the_filename_classifier_separates_the_current_grammar_from_its_predecessor`],
/// which watches `TaskName::parse` refuse the lenient spelling of a name it
/// otherwise accepts.
const SEPARATOR: &str = "--";

/// The spelling a *rejected concrete name* is read with. Deliberately weaker
/// than [`SEPARATOR`]: the parser has already refused such a name, and this
/// check's only job is then to say what it looks like by inspection.
const LENIENT_SEPARATOR: &str = "-";

/// The by-inspection shape check: position, then an optional outcome infix, then
/// a kind, then `separator`, then a non-empty slug ending in a non-empty key.
/// This is the whole verdict for a grammar sketch — which is judged with
/// [`SEPARATOR`], because nothing downstream will — and a diagnostic aid for a
/// rejected concrete name, which is read with [`LENIENT_SEPARATOR`].
fn classify_shape(name: &str, separator: &str) -> Example {
    // A run of digits and then the `-`, matching what `candidates_in` collects.
    // By inspection a position is *some* number, and the canonical width is the
    // parser's business rather than this check's — which is what lets a lenient
    // spelling read `Kinded` here and `Malformed` from the parser, and so
    // demonstrate that the parser is what decides.
    let after_position = name
        .strip_prefix("NN-")
        .or_else(|| {
            let digits = name.bytes().take_while(u8::is_ascii_digit).count();
            (digits > 0)
                .then(|| name.get(digits + 1..))
                .flatten()
                .filter(|_| name.as_bytes().get(digits) == Some(&b'-'))
        })
        .expect("candidates are collected with a position prefix");

    let after_outcome = ["[DONE-|ABANDONED-]", "DONE-", "ABANDONED-"]
        .iter()
        .find_map(|infix| after_position.strip_prefix(infix))
        .unwrap_or(after_position);

    let Some(after_kind) = kind_tokens().iter().find_map(|token| {
        after_outcome
            .strip_prefix(token.as_str())
            .and_then(|rest| rest.strip_prefix(separator))
    }) else {
        // A kind *is* there and the separator is not. Say that, rather than
        // reporting the kind missing: the two are different defects and only
        // one of them is the pre-session-kind grammar. (Unreachable while
        // `separator` is the lenient one, which any kind-then-dash name has
        // already matched above.)
        if kind_tokens().iter().any(|token| {
            after_outcome
                .strip_prefix(token.as_str())
                .is_some_and(|rest| rest.starts_with('-'))
        }) {
            return Example::MissingSeparator;
        }
        return Example::MissingKind;
    };

    let body = after_kind.trim_end_matches(".md");
    let Some((slug, key)) = body.rsplit_once("-k") else {
        return Example::KindWithoutSlug;
    };
    if slug.is_empty() {
        return Example::KindWithoutSlug;
    }
    if key.is_empty() {
        return Example::Malformed;
    }
    Example::Kinded
}

/// Every candidate leaf filename on one line: a position prefix through a
/// terminating `.md`. Anything without `.md` is not a filename — that is what
/// keeps a node directory (`NN-k<key>/`) and a bare position reference
/// (`01-…`) out of the sweep instead of needing an exception each.
///
/// **A position prefix here is any run of digits before the `-`, and the width
/// is deliberately not two.** While the withdrawn grammar decided, a two-digit
/// rule cost nothing: that one accepted every width, so a name the scanner
/// skipped would have been accepted anyway. Under the canonical grammar
/// (`docs/adr/task-names-are-canonical.md`) the width is exactly what is being
/// judged — `5-…` and `005-…` are refused and `100-…` is not — so a scanner that
/// admits only `NN-` cannot show the tightening either failing *or* holding, and
/// the sweep would report a clean corpus it never looked at.
fn candidates_in(line: &str) -> Vec<String> {
    fn token_char(byte: u8) -> bool {
        byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'<' | b'>' | b'[' | b']' | b'|' | b'.')
    }

    let bytes = line.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let boundary = index == 0 || !bytes[index - 1].is_ascii_alphanumeric();
        let digits = bytes[index..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        let position = bytes[index..].starts_with(b"NN-")
            || (digits > 0 && bytes.get(index + digits) == Some(&b'-'));
        if !(boundary && position) {
            index += 1;
            continue;
        }
        let mut end = index;
        while end < bytes.len() && token_char(bytes[end]) {
            end += 1;
        }
        let token = &line[index..end];
        if let Some(cut) = token.find(".md") {
            found.push(token[..cut + 3].to_owned());
        }
        index = end.max(index + 1);
    }
    found
}

#[test]
fn every_leaf_filename_example_in_the_methodology_matches_the_shipped_grammar() {
    let mut examples = 0;
    let mut findings = Vec::new();
    for (path, text) in shipped_markdown() {
        for (offset, line) in text.lines().enumerate() {
            for candidate in candidates_in(line) {
                examples += 1;
                let role = classify_example(&candidate);
                if role != Example::Kinded {
                    findings.push(format!(
                        "{}:{}: {candidate} ({role:?})",
                        path.display(),
                        offset + 1
                    ));
                }
            }
        }
    }
    assert!(
        examples >= 8,
        "the sweep found only {examples} filename examples — the provisioned \
         guidance carries more than that, so the scan is mis-scoped"
    );
    assert!(
        findings.is_empty(),
        "these filename examples are not names the shipped grammar accepts \
         (MissingKind / KindWithoutSlug: written in the pre-session-kind shape; \
         MissingSeparator: a *sketch* whose kind and slug are separated by one \
         dash rather than `--`; Malformed: `TaskName::parse` refuses the name — \
         its separator, position, slug or key):\n  {}",
        findings.join("\n  ")
    );
}

#[test]
fn the_candidate_scan_offers_every_position_width_to_the_parser() {
    // The widening's own control. `sweep-k37` re-aimed the oracle at the
    // canonical grammar, whose whole difference from the withdrawn one is the
    // position's spelling — so a scanner that hands the parser only two-digit
    // positions reports a clean corpus without having looked at the class the
    // tightening is about. All four widths must reach the parser; which of them
    // it then refuses is the parser's business and is asserted above.
    for width in [
        "5-impl--extract-k7.md",
        "05-impl--extract-k7.md",
        "005-impl--extract-k7.md",
        "100-impl--extract-k7.md",
    ] {
        assert_eq!(
            candidates_in(&format!("see `{width}` for the shape")),
            vec![width.to_owned()],
            "{width} must reach the parser — a width this scan skips is a width              the sweep silently reports as clean"
        );
    }

    // And the widening did not cost the two exclusions the scan is built on: a
    // node directory and a bare position reference carry no `.md` and stay out.
    for excluded in ["`07-k28/`", "leaf `09-` in that node"] {
        assert!(
            candidates_in(excluded).is_empty(),
            "{excluded} is not a filename and must stay out of the sweep"
        );
    }
}

#[test]
fn the_filename_classifier_separates_the_current_grammar_from_its_predecessor() {
    // The shape the design replaced, in all three of the forms it took.
    assert_eq!(classify_example("01-plan-k1.md"), Example::MissingKind);
    assert_eq!(classify_example("01-DONE-spec-k2.md"), Example::MissingKind);
    assert_eq!(classify_example("02-impl-k3.md"), Example::KindWithoutSlug);

    // Names the shipped parser refuses for a reason the *shape* check cannot
    // see: a key that is not `-k<digits>`, a slug the production validator
    // rejects, and — since the oracle became `TaskName` — a position spelled
    // outside the canonical width. All read as well-formed by inspection, which
    // is exactly why the parser and not the inspection decides.
    //
    // **Every one is spelled with `--`, and that is load-bearing.** Three of
    // these carried a single dash until `decompose-help-separator-k222`, which
    // made them a blinded control: `TaskName::parse` refuses a name on its
    // separator *before* it reaches the slug or the position, so
    // `01-impl-bad_slug-k7.md` was `MissingSeparator` rather than `BadSlug` and
    // this array asserted nothing about the slug validator it names — deleting
    // that validator left the test green. Measured, not assumed: the five now
    // earn `Foreign`, `BadSlug`, `BadSlug`, `NotCanonical`, `NotCanonical`,
    // one per reason the comment above claims.
    for refused in [
        "01-impl--extract-knope.md",
        "01-impl--bad_slug-k7.md",
        "01-impl--Extract-k7.md",
        "5-impl--extract-k7.md",
        "005-impl--extract-k7.md",
    ] {
        assert_eq!(
            classify_example(refused),
            Example::Malformed,
            "{refused} is refused by TaskName::parse, so the guard must refuse it"
        );
        assert_eq!(
            classify_shape(refused, LENIENT_SEPARATOR),
            Example::Kinded,
            "{refused} must look well-formed to the shape check — otherwise it \
             does not demonstrate that the parser is what decides"
        );
    }

    // The current grammar, live and both terminal states — each accepted by the
    // shipped parser itself. `100-…` is here because the padding is a *minimum*
    // width, so the canonical rule admits it and the two refused spellings above
    // are not simply "not two digits".
    for current in [
        "100-impl--extract-k7.md",
        "01-requirements--plan-k1.md",
        "01-DONE-design--spec-k2.md",
        "03-ABANDONED-impl--extract-k7.md",
        "03-integrate-review-design--sync-design-k15.md",
        "01-research-a--sync-survey-k17.md",
    ] {
        assert!(
            !is_sketch(current),
            "{current} is concrete, so it must not take the sketch path"
        );
        assert!(
            parses_as_leaf(current),
            "{current} must be a leaf to the shipped parser"
        );
        assert_eq!(
            classify_example(current),
            Example::Kinded,
            "{current} is the current grammar"
        );
    }

    // The sketches, which carry placeholders no tree could hold and so take the
    // explicit placeholder path.
    for sketch in [
        "NN-<session-kind>--<slug>-k<key>.md",
        "NN-[DONE-|ABANDONED-]<session-kind>--<slug>-k<key>.md",
        "01-<session-kind>--<first-child-slug>-k<new>.md",
    ] {
        assert!(is_sketch(sketch), "{sketch} must take the sketch path");
        assert_eq!(
            classify_example(sketch),
            Example::Kinded,
            "{sketch} is a well-formed grammar sketch"
        );
    }
    // A sketch is judged, not waved through — and the separator is part of the
    // judgement. Each of these is the sketch above with its `--` collapsed to a
    // single `-`, which is the spelling `leaf-decompose --help` shipped until
    // `decompose-help-separator-k222`: a name grove would refuse, asserted for
    // as long as the sketch path shared the *lenient* separator with the
    // diagnostic path.
    for collapsed in [
        "NN-<session-kind>-<slug>-k<key>.md",
        "NN-[DONE-|ABANDONED-]<session-kind>-<slug>-k<key>.md",
        "01-<session-kind>-<first-child-slug>-k<new>.md",
    ] {
        assert_eq!(
            classify_example(collapsed),
            Example::MissingSeparator,
            "{collapsed} spells the kind/slug boundary with one dash, which has \
             no reading at all under the canonical grammar"
        );
    }
    assert_eq!(
        classify_example("NN-<slug>-k<key>.md"),
        Example::MissingKind
    );

    // And `SEPARATOR` is the *shipped* separator rather than the one this file
    // remembers: the parser accepts a name spelled with it and refuses the same
    // name spelled without.
    assert!(parses_as_leaf(&format!("01-impl{SEPARATOR}extract-k7.md")));
    assert!(!parses_as_leaf(&format!(
        "01-impl{LENIENT_SEPARATOR}extract-k7.md"
    )));

    // The collector's own boundaries: a node directory and a bare position
    // reference are not filenames and must not enter the sweep at all.
    assert!(candidates_in("a node `NN-k<key>/` holding `01-…`, `02-…`").is_empty());
    assert_eq!(
        candidates_in("l1[\"01-DONE-design--spec-k2.md — retired\"]"),
        ["01-DONE-design--spec-k2.md"]
    );
}

// ---------------------------------------------------------------------------
// Launch policy has one home, and the methodology may not name another

/// The launch directory is session authority, not a setting. Caller evidence
/// is selection data, not routing configuration or session authority.
/// Every removed routing variable is
/// classified by `tests/removed_surface.rs`, which deliberately leaves the
/// shipped methodology to this file.
const SESSION_AUTHORITY: &str = "GROVE_LAUNCH_DIR";
const CALLER_EVIDENCE: &str = "GROVE_PROVIDER_EVIDENCE";

fn grove_names_in(line: &str) -> Vec<String> {
    const PREFIX: &str = "GROVE_";
    let bytes = line.as_bytes();
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(offset) = line[from..].find(PREFIX) {
        let start = from + offset;
        let preceded_by_identifier =
            start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let mut end = start + PREFIX.len();
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end].is_ascii_digit()
                || bytes[end] == b'_')
        {
            end += 1;
        }
        if !preceded_by_identifier && end > start + PREFIX.len() {
            found.push(line[start..end].to_owned());
        }
        from = end.max(start + PREFIX.len());
    }
    found
}

#[test]
fn the_methodology_names_no_launch_policy_environment_variable() {
    let mut findings = Vec::new();
    for (path, text) in shipped_markdown() {
        for (offset, line) in text.lines().enumerate() {
            for name in grove_names_in(line) {
                if name == SESSION_AUTHORITY || name == CALLER_EVIDENCE {
                    continue;
                }
                findings.push(format!("{}:{}: {name}", path.display(), offset + 1));
            }
        }
    }
    assert!(
        findings.is_empty(),
        "configuration is the only launch policy; the shipped methodology \
         still names:\n  {}",
        findings.join("\n  ")
    );

    // Pin both a retired routing variable and the admitted session authority:
    // a classifier that misses either cannot justify the sweep's distinction.
    assert_eq!(
        grove_names_in(
            "set `GROVE_HARNESS`, read `GROVE_LAUNCH_DIR` and `GROVE_PROVIDER_EVIDENCE`"
        ),
        ["GROVE_HARNESS", SESSION_AUTHORITY, CALLER_EVIDENCE],
        "the scan must find a launch-policy variable when one is present"
    );
    assert!(
        grove_names_in("the GROVE_ prefix, and a MY_GROVE_THING identifier").is_empty(),
        "a bare prefix and an embedded one are not variable names"
    );
}

#[test]
fn the_environment_sweep_finds_a_reintroduced_routing_variable() {
    assert_eq!(
        grove_names_in("routed by one `GROVE_REVIEW_HARNESS` line, not a leaf"),
        ["GROVE_REVIEW_HARNESS"]
    );
    assert_ne!(grove_names_in("GROVE_REVIEW_HARNESS")[0], SESSION_AUTHORITY);
    assert_eq!(
        grove_names_in("admitted under `GROVE_LAUNCH_DIR`"),
        [SESSION_AUTHORITY]
    );
    assert_ne!(grove_names_in("GROVE_SIGNAL_FILE")[0], SESSION_AUTHORITY);
}

// ---------------------------------------------------------------------------
// No example task body carries a launch field

/// The whole declared body-marker set, every one written by hand: the two
/// composition relationships the creating session writes, and the
/// `**Creator:**` line the session that finishes a producer writes on that
/// producer's reviews (`docs/adr/a-review-carries-its-creator-reference.md`).
/// None of them routes the session whose body carries it, and Grove's verbs
/// write none of them — `tests/composition_verbs.rs` asserts a generated body
/// is the bare template. This file's claim is the documentation half: the
/// methodology may not show a body field outside this set.
const DECLARED_BODY_MARKERS: [&str; 3] = ["**Reviews:**", "**Integrates:**", "**Creator:**"];

/// Every `**…:**` marker inside a code block — fenced, or indented four spaces.
/// The block boundary is what separates an *example of file content* from a bold
/// label in prose, so the sweep needs no exception for `**Signs you want …:**`.
fn markers_in_code_blocks(text: &str) -> Vec<(usize, String)> {
    let mut fence: Option<(char, usize)> = None;
    let mut found = Vec::new();
    for (offset, line) in text.lines().enumerate() {
        let trimmed = line.trim_start_matches(' ');
        let indent = line.len() - trimmed.len();
        let run = |marker: char| trimmed.chars().take_while(|c| *c == marker).count();

        if let Some((marker, length)) = fence {
            if run(marker) >= length && trimmed.trim_end().chars().all(|c| c == marker) {
                fence = None;
                continue;
            }
        } else if indent <= 3 && matches!(trimmed.chars().next(), Some('`') | Some('~')) {
            let marker = trimmed.chars().next().unwrap();
            if run(marker) >= 3 {
                fence = Some((marker, run(marker)));
                continue;
            }
        }

        let in_block = fence.is_some() || (indent >= 4 && !trimmed.is_empty());
        if !in_block {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find("**") {
            let after = &rest[start + 2..];
            let Some(end) = after.find(":**") else { break };
            found.push((offset + 1, format!("**{}:**", &after[..end])));
            rest = &after[end + 3..];
        }
    }
    found
}

#[test]
fn no_example_task_body_carries_a_launch_field() {
    let findings: Vec<String> = shipped_markdown()
        .into_iter()
        .flat_map(|(path, text)| {
            markers_in_code_blocks(&text)
                .into_iter()
                .filter(|(_, marker)| !DECLARED_BODY_MARKERS.contains(&marker.as_str()))
                .map(move |(line, marker)| format!("{}:{line}: {marker}", path.display()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        findings.is_empty(),
        "a task body carries composition relationships and nothing about a \
         launch; the methodology still shows:\n  {}",
        findings.join("\n  ")
    );
}

#[test]
fn the_body_marker_sweep_reads_examples_and_not_prose() {
    let with_field = "text\n\n```markdown\n# slug-k1\n\n**Kind:** impl\n```\n";
    assert_eq!(
        markers_in_code_blocks(with_field),
        [(6, "**Kind:**".to_owned())]
    );

    let indented = "text\n\n    **Harness:** codex\n";
    assert_eq!(
        markers_in_code_blocks(indented),
        [(3, "**Harness:**".into())]
    );

    let declared = "```\n**Reviews:** slug-k1\n```\n";
    assert_eq!(
        markers_in_code_blocks(declared),
        [(2, "**Reviews:**".into())]
    );

    // A bold label in prose is not a body field and must not enter the sweep.
    assert!(markers_in_code_blocks("**Signs you want a research leaf:**\n").is_empty());
}

// ---------------------------------------------------------------------------
// Documented flags exist on the real verb

/// The long flags declared directly on one `clap` command — its own arguments
/// only, never a subcommand's.
fn own_long_flags(command: &clap::Command) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for argument in command.get_arguments() {
        if let Some(long) = argument.get_long() {
            out.insert(long.to_owned());
        }
        for alias in argument.get_all_aliases().unwrap_or_default() {
            out.insert(alias.to_owned());
        }
    }
    out
}

/// Every long flag the `grove-llm` command model exposes, **indexed by the verb
/// that owns it**. Flattening these into one set is what let a documented
/// `leaf-retire --kind` pass on the strength of some *other* verb's `--kind`,
/// so the index is the point: a flag is real only on the verb the line names.
/// Each verb's entry already includes the root command's own flags, which are
/// accepted everywhere.
fn real_long_flags_by_verb() -> BTreeMap<String, BTreeSet<String>> {
    let root = grove_llm::cli::Cli::command();
    let global = own_long_flags(&root);
    let mut out = BTreeMap::new();
    for sub in root.get_subcommands() {
        let mut flags = own_long_flags(sub);
        flags.extend(global.iter().cloned());
        out.insert(sub.get_name().to_owned(), flags);
    }
    assert!(
        out["leaf-add"].contains("kind"),
        "the flag walk found no `--kind` on `leaf-add` — a mis-scoped walk \
         accepts every invented flag"
    );
    assert!(
        !out["leaf-retire"].contains("kind"),
        "`leaf-retire` must not own `--kind`: it marks a leaf that already has \
         one, and this guard exists to catch guidance that says otherwise"
    );
    out
}

/// The verb names that mark a line as being *about* `grove-llm`: the hyphenated
/// ones. Derived from the command model, and hyphenated because the rest
/// (`kind`, `pick`, `resolve`) are ordinary English words that appear
/// throughout the prose.
fn hyphenated_verbs() -> Vec<String> {
    let verbs: Vec<String> = grove_llm::cli::Cli::command()
        .get_subcommands()
        .map(|sub| sub.get_name().to_owned())
        .filter(|name| name.contains('-'))
        .collect();
    assert!(
        verbs.iter().any(|verb| verb == "leaf-decompose"),
        "the verb walk missed `leaf-decompose`: {verbs:?}"
    );
    verbs
}

/// One byte that can continue a verb name. A match must be bounded by
/// non-continuing bytes on both sides, so a longer token containing a verb name
/// — `leaf-add-pair`, the composite verb `open-kind-k20` deleted, or any future
/// one — cannot borrow that verb's flags. No verb is a prefix of another today,
/// which is exactly why the boundary is asserted against a token rather than
/// against a real pair: the property must not depend on the set staying flat.
fn continues_verb(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-'
}

/// The hyphenated `grove-llm` verbs a line actually names.
fn verbs_named_in(line: &str, verbs: &[String]) -> Vec<String> {
    let bytes = line.as_bytes();
    let mut found: Vec<String> = Vec::new();
    for verb in verbs {
        let mut from = 0;
        while let Some(offset) = line[from..].find(verb.as_str()) {
            let start = from + offset;
            let end = start + verb.len();
            let bounded = (start == 0 || !continues_verb(bytes[start - 1]))
                && (end == bytes.len() || !continues_verb(bytes[end]));
            if bounded && !found.contains(verb) {
                found.push(verb.clone());
            }
            from = end.max(start + 1);
        }
    }
    found.sort();
    found
}

fn long_flags_in(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(offset) = line[from..].find("--") {
        let start = from + offset;
        // A flag starts at a word boundary. Without this, the `--` inside a
        // markdown anchor (`#the-review-chain--when-doubt…`) reads as a flag.
        let boundary = start == 0 || matches!(bytes[start - 1], b' ' | b'`' | b'(' | b'\t');
        let mut end = start + 2;
        while end < bytes.len() && (bytes[end].is_ascii_lowercase() || bytes[end] == b'-') {
            end += 1;
        }
        if boundary && end > start + 2 {
            found.push(line[start + 2..end].trim_end_matches('-').to_owned());
        }
        from = end.max(start + 2);
    }
    found
}

/// The flags one guidance line documents that the verbs it names do not have.
/// Empty for a line that names no hyphenated verb — the stated under-coverage.
fn unreal_flags_in(line: &str) -> Vec<String> {
    let real = real_long_flags_by_verb();
    let named = verbs_named_in(line, &hyphenated_verbs());
    if named.is_empty() {
        return Vec::new();
    }
    long_flags_in(line)
        .into_iter()
        .filter(|flag| !named.iter().any(|verb| real[verb].contains(flag)))
        .collect()
}

#[test]
fn every_documented_grove_llm_flag_exists_on_the_real_verb() {
    let real = real_long_flags_by_verb();
    let verbs = hyphenated_verbs();
    let mut checked = 0;
    let mut findings = Vec::new();
    for (path, text) in shipped_markdown() {
        for (offset, line) in text.lines().enumerate() {
            let named = verbs_named_in(line, &verbs);
            if named.is_empty() {
                continue;
            }
            for flag in long_flags_in(line) {
                checked += 1;
                if !named.iter().any(|verb| real[verb].contains(&flag)) {
                    findings.push(format!(
                        "{}:{}: --{flag} on `{}`",
                        path.display(),
                        offset + 1,
                        named.join("` / `")
                    ));
                }
            }
        }
    }
    assert!(
        checked > 0,
        "no documented flag was checked — the guidance shows `--kind` on a verb \
         line, so the scan is mis-scoped"
    );
    assert!(
        findings.is_empty(),
        "the methodology documents flags the named `grove-llm` verb does not \
         have:\n  {}",
        findings.join("\n  ")
    );
}

#[test]
fn the_flag_sweep_rejects_an_invented_selector_and_skips_an_anchor() {
    assert_eq!(
        long_flags_in("grove-llm leaf-add . stem --harness-a claude --harness-b codex"),
        ["harness-a", "harness-b"]
    );
    let real = real_long_flags_by_verb();
    assert!(!real["leaf-retire"].contains("harness-a") && !real["leaf-add"].contains("harness"));
    assert!(real["leaf-add"].contains("kind"));
    assert!(!real.contains_key("complete"));

    // A markdown anchor's double hyphen is not a flag.
    assert!(
        long_flags_in("[chain](#the-review-chain--when-doubt-earns-its-own-leaves)").is_empty()
    );
    assert_eq!(
        long_flags_in("`grove-llm leaf-insert [12] stem --kind design`"),
        ["kind"]
    );
}

#[test]
fn the_flag_sweep_indexes_by_the_verb_the_line_names() {
    // A verb name is matched at its boundaries, so the longer verb on a line
    // does not also register as its own prefix.
    let verbs = hyphenated_verbs();
    assert!(
        verbs_named_in("`grove-llm leaf-add-pair <parent> <stem>`", &verbs).is_empty(),
        "a longer token containing a verb name must not register as that verb"
    );
    assert_eq!(
        verbs_named_in("`grove-llm leaf-add <parent> <slug> --kind impl`", &verbs),
        ["leaf-add"]
    );

    // The class of mismatch the flattened set could not see: `--kind` is real on
    // `leaf-add`, and documenting it on `leaf-retire` must still fail.
    assert_eq!(
        unreal_flags_in("`grove-llm leaf-retire <leaf> --kind design`"),
        ["kind"]
    );
    assert!(unreal_flags_in("`grove-llm leaf-add <parent> <slug> --kind design`").is_empty());

    // A flag discussed with no verb on the line stays out of scope, as stated.
    assert!(unreal_flags_in("pass `--kind` when the leaf is not an impl").is_empty());
}
