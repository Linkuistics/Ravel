use assert_cmd::Command;

const GROVE_SKILL: &str =
    include_str!("../../../../skills/looper/plugins/looper/skills/grove/SKILL.md");
const CONTEXT: &str = include_str!("../../../CONTEXT.md");
const TASK_FORMAT: &str =
    include_str!("../../../../skills/looper/plugins/looper/skills/grove/TASK-FORMAT.md");
const PLANNING_REFERENCE: &str =
    include_str!("../../../../skills/looper/plugins/looper/skills/grove-planning/SKILL.md");
// The universal reference files the loop page's conditions defer to. A claim
// about a *procedure* is proved against the file that now states it — the same
// path reconciliation `per-kind-references-k12` made, and for the same reason:
// no claim below changes, only where it is kept.
const EXECUTE_REFERENCE: &str =
    include_str!("../../../../skills/looper/plugins/looper/skills/grove/references/execute.md");
const DECOMPOSE_REFERENCE: &str =
    include_str!("../../../../skills/looper/plugins/looper/skills/grove/references/decompose.md");
const RETIRE_REFERENCE: &str =
    include_str!("../../../../skills/looper/plugins/looper/skills/grove/references/retire.md");
const BRIEF_FORMAT: &str =
    include_str!("../../../../skills/looper/plugins/looper/skills/grove/BRIEF-FORMAT.md");
const ARCHITECTURE: &str = include_str!("../../../docs/ARCHITECTURE.md");
const USAGE: &str = include_str!("../../../docs/USAGE.md");
const SPEC: &str = include_str!("../../../docs/specs/doubt-grove-review-mechanics.md");
const CHANGELOG: &str = include_str!("../../../CHANGELOG.md");

fn assert_contains(surface: &str, text: &str, expected: &str) {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let expected = expected.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        text.contains(&expected),
        "{surface} must contain {expected:?}"
    );
}

fn assert_absent(surface: &str, text: &str, rejected: &str) {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let rejected = rejected.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        !text.contains(&rejected),
        "{surface} still contains obsolete guidance {rejected:?}"
    );
}

#[test]
fn grove_guidance_replaces_the_old_in_session_review_loop() {
    // One surface owns the routing policy:
    // `references/execute.md`'s alone, and the two files that used to restate it
    // — `driving.md` and `TASK-FORMAT.md`'s doubt-budget table — have shed it
    // (`skills/looper/plugins/looper/conformance/rules.tsv`, `review-budget`).
    const OWNER: &str = "content/references/execute.md";
    assert_contains(
        OWNER,
        EXECUTE_REFERENCE,
        "Routine checks have no per-leaf reviewer quota",
    );
    assert_contains(
        OWNER,
        EXECUTE_REFERENCE,
        "An adversarial review requires a separate `review-<producer>` leaf",
    );
    assert_absent(OWNER, EXECUTE_REFERENCE, "at most one in-session reviewer");
    assert_contains(OWNER, EXECUTE_REFERENCE, "Prefer bounded subagents");
    assert_contains(
        OWNER,
        EXECUTE_REFERENCE,
        "Work that requires a different model belongs in a separate Grove task",
    );
    // Escalation is one ordinary append now, so the owner must name the verb
    // *and* the kind to spell — a session that reads only "cut a review leaf" has
    // to guess `--kind`, which is the one wrong-but-well-formed mistake nothing
    // downstream catches.
    assert_contains(OWNER, EXECUTE_REFERENCE, "review-<producer>");
    assert_contains(
        OWNER,
        EXECUTE_REFERENCE,
        "substantial redesign needs a producer step",
    );
    // Standalone doubt is unchanged outside the picked-leaf predicate. The
    // skill's half of this composition, and of every doubt assertion that this
    // file used to hold, is the doubt check of the EngineeringSkills pack. That
    // check reads these phrases from Grove's commit.
    assert_contains(
        OWNER,
        EXECUTE_REFERENCE,
        "outside that predicate, doubt keeps its standalone bounded cycles unchanged",
    );

    assert_absent(
        "content/references/execute.md",
        EXECUTE_REFERENCE,
        "after three rounds",
    );
    assert_absent(
        "content/references/execute.md",
        EXECUTE_REFERENCE,
        "big enough that a subagent cannot hold it",
    );
    assert_absent(
        "content/TASK-FORMAT.md",
        TASK_FORMAT,
        "there is deliberately no retrofit verb",
    );
}

/// The two eager constructors are gone, so no shipped surface may still
/// instruct one. This is the meta-grove hazard stated as a test: whatever
/// `content/` says at this commit is what drives the *next* session, and a
/// surface naming a verb the binary refuses sends that session to a dead end it
/// cannot diagnose from prose.
///
/// The verb names are banned as **tokens**, because there is nothing left for
/// them to be reworded into — banning the token bans the concept. Each surface
/// also carries the positive rule that replaced them, so deleting a paragraph
/// wholesale fails rather than passing vacuously.
#[test]
fn no_provisioned_surface_instructs_a_deleted_composition_verb() {
    // Scoped to the surfaces that *drive a session* — the shipped
    // methodology and the human guide. The doubt skill's half is the doubt
    // check of the EngineeringSkills pack. `CONTEXT.md` and the
    // review-mechanics spec are deliberately out: a glossary `_Avoid_` line and
    // a spec's removed-surface test seam exist precisely to name a deleted verb
    // and say it is gone, and banning the token there would ban the record along
    // with the instruction.
    for (surface, text) in [
        ("content/SKILL.md", GROVE_SKILL),
        ("content/references/execute.md", EXECUTE_REFERENCE),
        ("content/references/decompose.md", DECOMPOSE_REFERENCE),
        ("content/references/retire.md", RETIRE_REFERENCE),
        ("content/TASK-FORMAT.md", TASK_FORMAT),
        ("content/BRIEF-FORMAT.md", BRIEF_FORMAT),
        ("docs/ARCHITECTURE.md", ARCHITECTURE),
        ("docs/USAGE.md", USAGE),
    ] {
        for rejected in ["leaf-add-chain", "leaf-promote-chain"] {
            assert_absent(surface, text, rejected);
        }
    }

    for (surface, text, replacement) in [
        (
            "content/references/decompose.md",
            DECOMPOSE_REFERENCE,
            "grove-llm leaf-add <parent> <stem> --kind review-<producer>",
        ),
        (
            "content/BRIEF-FORMAT.md",
            BRIEF_FORMAT,
            "There is one node species, and it always has one",
        ),
        (
            "CONTEXT.md",
            CONTEXT,
            "an eager chain constructor (`leaf-add-chain`) or a retrofit verb",
        ),
    ] {
        assert_contains(surface, text, replacement);
    }
}

// `CHANGELOG.md` is deliberately **not** among the surfaces the current-state
// assertions below sweep, and neither the whole file nor its live section is a
// workable scope for one.
//
// Scoping to the live `## Unreleased` section was tried and does not survive a
// release. The cut renames that heading to the version being shipped and
// re-seeds an empty one (`release.toml`'s `pre-release-replacements`), so every
// entry a workstream logged leaves the scope at the exact moment it ships. The
// positive assertions then fail — and the `assert_absent` bans are worse, since
// a ban over an empty slice passes vacuously and stays green while proving
// nothing. Cutting `v18.0.0` is what surfaced this; the assertions had been
// added mid-cycle and had never met a release.
//
// Widening to the whole file is not the repair either. A released
// `## v<N>.<m>.<p>` heading is a frozen record of what was true at that tag, so
// a current-state positive would pass on prose describing a superseded design,
// and a ban would forbid the history that legitimately records it.
//
// Both failures have one cause: the changelog is a record of what changed and
// when, not a description of the current design, so a current-state claim has no
// well-defined scope in it. The claims below are pinned to the surfaces that do
// describe the current design — the methodology, `CONTEXT.md`, the architecture,
// the usage guide and the spec — and that is sufficient. The one changelog
// assertion that remains, in
// `stranded_promotion_recovery_guidance_distinguishes_the_phases`, reads the
// whole file on purpose: it checks a *permanent* upgrade note, which is exactly
// what a frozen record is for.

/// Which hop *re-derives* and which one *consumes* is the whole basis of the
/// placement rule, so it is pinned as a **binding** rather than as two
/// independent words. A surface can carry `re-derive`, `consume`, `leaf-insert`
/// and the rule's every other token while stating them the wrong way round —
/// that document teaches a session to insert the review and append the
/// integration, which is the exact defect the rule exists to prevent, and the
/// old whole-document substring pair passed it happily.
///
/// So each half is one distinctive token sequence naming its own hop, and the
/// inverted pair is banned outright.
#[test]
fn guidance_binds_re_derivation_to_review_and_consumption_to_integration() {
    // `content/references/decompose.md` stands where `content/SKILL.md` used to.
    // The asymmetry is a *placement* rule — which hop needs protecting when a
    // step is cut — and the condition register keeps only the situation and this
    // path (`skills/looper/plugins/looper/conformance/rules.tsv`, `integration-placement`).
    for (surface, text) in [
        ("content/references/decompose.md", DECOMPOSE_REFERENCE),
        ("CONTEXT.md", CONTEXT),
        ("docs/USAGE.md", USAGE),
        ("review mechanics spec", SPEC),
        ("docs/ARCHITECTURE.md", ARCHITECTURE),
    ] {
        assert_contains(surface, text, "`review-*` step re-derives");
        assert_contains(surface, text, "`integrate-review-*` step consumes");
        assert_absent(surface, text, "`review-*` step consumes");
        assert_absent(surface, text, "`integrate-review-*` step re-derives");
    }

    // The review's handoff is the **stable handle**, and saying so is what makes
    // re-derivation a claim a session can act on rather than an assertion it has
    // to take on faith: the handle is in the review's own body, task commits name
    // their work item by it, so the producer's commit is findable. Without that
    // route the surface has only "the review reads the producer's commit" and no
    // account of how it finds one.
    for (surface, text) in [
        ("content/references/decompose.md", DECOMPOSE_REFERENCE),
        ("CONTEXT.md", CONTEXT),
        ("docs/USAGE.md", USAGE),
    ] {
        assert_contains(surface, text, "stable handle");
        assert_contains(surface, text, "producer's commit");
    }
    // The spec keeps the *binding* above — which hop re-derives and which
    // consumes is what its walk-level seams are stated against — but no longer
    // spells out how re-derivation works, because that is
    // `content/references/decompose.md`'s and a spec cites rather than restates.
    assert_contains("review mechanics spec", SPEC, "stable handle");
}

/// Where a chain's steps *land* is the one thing no verb can carry: `leaf-add`
/// appends at the end, `pick` is a walk, and grove reads no relationship between
/// leaves. So the placement rule lives only in prose — and both looser versions
/// of it failed. The blanket one ("use `leaf-insert` when the order genuinely
/// matters") supplied a judgement call with no test for making it. Its
/// replacement named *the first live leaf after the review*, which is wrong for a
/// later sibling **node**: `pick` descends a node in place, so a live descendant
/// of a later sibling node runs before anything appended after it, and the
/// insert target is that node rather than the leaf inside it.
///
/// The current condition is quantified over sibling **entries** and is
/// directory-local, so it is pinned as the whole noun phrase — a surface that
/// keeps the verb and loosens the condition fails on the phrase rather than
/// passing on the word `leaf-insert` alone. Two consequences are pinned beside
/// it, because each is separately load-bearing: terminal entries do not block
/// (a rule that made them block would force pointless inserts), and the target
/// is the node and never its descendant (targeting the descendant inserts at the
/// wrong level, silently).
#[test]
fn guidance_cuts_the_integrate_step_where_pick_reaches_it_next() {
    const CONDITION: &str =
        "the first sibling entry after the review whose subtree still holds live work";

    // The surfaces that instruct a session on the placement, in full. The review
    // mechanics spec left this list when it stopped restating the rule: it cites
    // `content/references/decompose.md` as canonical and keeps the *walk* the
    // condition is true of, which is what its own seams are pinned against.
    for (surface, text) in [
        ("content/references/decompose.md", DECOMPOSE_REFERENCE),
        ("docs/USAGE.md", USAGE),
    ] {
        assert_contains(surface, text, "leaf-insert");
        assert_contains(surface, text, CONDITION);
        assert_contains(surface, text, "never the live leaf inside it");
        assert_contains(surface, text, "a node whose subtree is wholly terminal");
        // A loud failure would be self-correcting and the rule would not be
        // needed; the silence is the reason it exists.
        assert_contains(surface, text, "the drift is **silent**");
    }

    // The spec is checked from the other direction, and explicitly. Dropping it
    // from the list above only says nothing *asserts* it restates the rule; it is
    // the absence below that says it does not. The spec cites the owner and keeps
    // the walk the condition is true of, so the condition's own noun phrase
    // reappearing there is a citation regrowing into a second procedure — the
    // failure that left two current-state statements standing while one test
    // certified one.
    // Three absences rather than one, widening from the exact condition to the
    // vocabulary any restatement of it would need: a paraphrase that dropped the
    // full noun phrase would still have to name the entry it targets and the
    // verb it targets it with.
    assert_absent("review mechanics spec", SPEC, CONDITION);
    assert_absent(
        "review mechanics spec",
        SPEC,
        "never the live leaf inside it",
    );
    assert_absent("review mechanics spec", SPEC, "sibling entry");
    assert_contains(
        "review mechanics spec",
        SPEC,
        "`skills/looper/plugins/looper/skills/grove/references/decompose.md`'s rule and is not restated here",
    );

    // …and the surfaces that only *record* it still carry the verb and the exact
    // condition, so a reader reconciling the glossary or the architecture against
    // the methodology finds one rule rather than two.
    for (surface, text) in [
        ("CONTEXT.md", CONTEXT),
        ("docs/ARCHITECTURE.md", ARCHITECTURE),
    ] {
        assert_contains(surface, text, "leaf-insert");
        assert_contains(surface, text, CONDITION);
    }

    // Both superseded formulations, banned as the sentences they were: each has a
    // current replacement on every surface that *instructs a session*, and the
    // return of either restores a rule that mis-selects. The changelog is out of
    // the loop entirely, for the reason recorded above the first test.
    for (surface, text) in [
        ("content/SKILL.md", GROVE_SKILL),
        ("content/TASK-FORMAT.md", TASK_FORMAT),
        ("CONTEXT.md", CONTEXT),
        ("docs/USAGE.md", USAGE),
        ("review mechanics spec", SPEC),
    ] {
        assert_absent(surface, text, "when the order genuinely matters");
        assert_absent(surface, text, "when the order matters");
        assert_absent(surface, text, "the review's first live sibling");
    }

    // The withdrawn exception, banned only where a surface *instructs*. It licensed
    // departing from adjacency when the intervening work "provably touches no file
    // the findings cite" — a check no session can run, since the intervening leaf
    // has not run and grove makes no leaf's file set part of its contract, so it
    // decayed into the judgement call it replaced. `CONTEXT.md` and the spec keep
    // the phrase deliberately: a glossary `_Avoid_` line and a spec's rejection
    // record exist precisely to name a withdrawn rule and say it is withdrawn.
    for (surface, text) in [
        ("content/SKILL.md", GROVE_SKILL),
        ("content/TASK-FORMAT.md", TASK_FORMAT),
        ("docs/USAGE.md", USAGE),
    ] {
        assert_absent(surface, text, "touches no file the findings cite");
    }

    // …and the narrowing keeps the framing it narrows: grove still validates
    // nothing between leaves, so a surface that turned adjacency into a claim
    // about the tree rather than about the session cutting the leaf is wrong.
    for (surface, text) in [
        ("content/references/decompose.md", DECOMPOSE_REFERENCE),
        ("review mechanics spec", SPEC),
        ("docs/ARCHITECTURE.md", ARCHITECTURE),
    ] {
        assert_contains(surface, text, "cross-leaf grammar");
    }
}

/// A review that finds nothing must create nothing — the empty session this
/// workstream exists to remove — and the surfaces have to say so, because the
/// rule lives nowhere else: no verb enforces it and no filename records it.
#[test]
fn guidance_states_that_each_step_is_created_only_when_required() {
    // `content/TASK-FORMAT.md` stated the chain's laziness too, until
    // `corpus-split-k6` shed the composition shapes to the file that owns them.
    const CHAIN_OWNER: &str = "content/references/decompose.md";
    assert_contains(
        CHAIN_OWNER,
        DECOMPOSE_REFERENCE,
        "only if it has findings worth acting on",
    );
    assert_contains(
        CHAIN_OWNER,
        DECOMPOSE_REFERENCE,
        "A review that finds nothing creates nothing and simply retires",
    );

    // …and the counterpart: the pair is eager, and the reason is stated rather
    // than left as an inconsistency for a later session to "fix".
    for (surface, text) in [
        ("content/references/decompose.md", DECOMPOSE_REFERENCE),
        ("docs/ARCHITECTURE.md", ARCHITECTURE),
    ] {
        assert_contains(surface, text, "inherit");
        assert_contains(surface, text, "independence the pair is run for");
    }
}

/// Dropping the step suffix left the bare stem ambiguous, and four surfaces state
/// what that costs. The cost is a **CLI contract**, so the surfaces are pinned to
/// it rather than to a phrasing — and the first version got it backwards on the one
/// detail a reader would rely on.
///
/// `cmd_resolve` is pick-style: it renders `Resolution::Ambiguous` to stderr and
/// returns `Ok(())` (`tests/resolve.rs` pins empty stdout, a stderr diagnostic and
/// **exit zero**). The prose claimed a non-zero exit, which is a safety signal the
/// verb deliberately does not give — so `path=$(grove-llm resolve <stem>)` on a
/// chained stem continues successfully with an empty value, and a reader who
/// believed the strong claim would not guard for it.
///
/// The second half is the one the same paragraph over-claimed as "no machine path
/// is affected". Every reference the guidance *recommends* is a handle, key or
/// path and is genuinely unaffected, but `resolve_ref_or_path_unlocked` also
/// accepts a bare slug for a mutation target — `leaf-add`'s `<parent>` and
/// `leaf-insert`'s `<target>` — and there ambiguity is a `bail!`. So the two verbs
/// disagree on exit status for the same word, which is exactly why each surface has
/// to name both directions: the read verb reports, the mutation verb refuses.
///
/// `CHANGELOG.md` is out of scope for the positive claims, for the reason recorded
/// above the first test in this file.
#[test]
fn every_ambiguity_cost_statement_matches_resolves_pick_style_contract() {
    for (surface, text) in [
        ("docs/ARCHITECTURE.md", ARCHITECTURE),
        ("review mechanics spec", SPEC),
    ] {
        // The contract by name, and the exit status spelled out — a surface that
        // keeps the word `ambiguous` and drops these has stopped saying what a
        // caller can rely on.
        assert_contains(surface, text, "pick-style");
        assert_contains(surface, text, "**exit zero**");
        // The superseded claim, banned as the sentence it was. Its return would
        // restore a promise the CLI does not keep.
        assert_absent(surface, text, "gets empty stdout and a non-zero exit");
        assert_absent(surface, text, "No machine path is affected");
        assert_absent(surface, text, "no machine path is affected");
    }

    // And the mutation half, worded per surface: the four say it four ways, so
    // pinning one sentence would forbid three legitimate rewordings. What each must
    // carry is that the bare slug/stem *also* reaches a grow verb, and that the
    // grow verb refuses rather than lists.
    for (surface, text, refusal) in [
        (
            "docs/ARCHITECTURE.md",
            ARCHITECTURE,
            "The bare slug the grow verbs *also* accept as a target convenience is the one reference \
             that loses its step, and there ambiguity is a refusal",
        ),
        (
            "review mechanics spec",
            SPEC,
            "the bare slug that `leaf-add` and `leaf-insert` also accept for a target is the \
             exception, and there the ambiguity is a refusal",
        ),
    ] {
        assert_contains(surface, text, refusal);
    }
}

/// One surface, and that is now the claim. `working-increments-before-slices`
/// binds `planning` alone, so rule 2 of the placement function sends it to that
/// kind's own reference file and `references/execute.md` — which a session of
/// every kind reads — states none of it
/// (`skills/looper/plugins/looper/conformance/rules.tsv`). The prose that used to sit in
/// `driving.md`, `TASK-FORMAT.md` and `execute.md` is gone from all three; no
/// claim moved with it.
#[test]
fn planning_guidance_prefers_dependency_ordered_working_increments() {
    const SURFACE: &str = "content/references/planning.md";
    for expected in [
        "smallest independently useful working increments",
        "order them by dependency",
        "separate grove",
        "cannot independently leave the product working",
    ] {
        assert_contains(SURFACE, PLANNING_REFERENCE, expected);
    }

    // …and nowhere else. The rule binds one kind, so a second statement in a file
    // every kind reads is a mirror the placement function forbids — which is what
    // `references/execute.md` carried until this leaf removed it.
    for (surface, text) in [
        ("content/references/execute.md", EXECUTE_REFERENCE),
        ("content/references/decompose.md", DECOMPOSE_REFERENCE),
        ("content/SKILL.md", GROVE_SKILL),
    ] {
        assert_absent(
            surface,
            text,
            "smallest independently useful working increments",
        );
    }
}

/// Normalized text between two anchors, so an ordering check sees only the
/// passage that makes the claim and not an unrelated earlier mention.
fn passage(surface: &str, text: &str, start: &str, end: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let from = text
        .find(start)
        .unwrap_or_else(|| panic!("{surface} no longer contains the passage opening {start:?}"));
    let len = text[from..]
        .find(end)
        .unwrap_or_else(|| panic!("{surface} no longer contains the passage close {end:?}"));
    text[from..from + len].to_string()
}

/// The handoff is a *sequence*, so it is pinned as one: **retirement precedes
/// the commit**, on every surface that states the handoff.
///
/// Order is what rots here, not phrasing — the four surfaces word it four ways
/// and three of them had it backwards — so this asserts positions rather than
/// quoting a sentence any of them could legitimately reword. The cost of the
/// inversion is asymmetric and silent: under jj, committing first seals the
/// artifact and pushes the producer's `DONE` rename into the *next* task's
/// working-copy commit, and unpicking that afterwards means an operation-log
/// rewind. Under Git it merely leaves the rename uncommitted or forces a second
/// commit.
#[test]
fn every_handoff_passage_retires_before_it_commits() {
    // `content/references/decompose.md` is deliberately not among them any more.
    // It used to close with a producer-handoff paragraph that walked the whole
    // finish-to-commit sequence, which restated `retire-before-commit` and
    // `one-focused-commit` in a file that owns neither
    // (`skills/looper/plugins/looper/conformance/rules.tsv`). The ordering is asserted where it
    // is owned — `tests/commit_guidance.rs` over the two trigger sentences and
    // `content/references/commit.md`, and `tests/retire_guidance.rs` over the
    // Retire step — so what this removal drops is a duplicate, not a check.
    for (surface, text, start, end) in [
        (
            "docs/USAGE.md",
            USAGE,
            "The producer finishes only to a coherent",
            "Grove then launches",
        ),
        (
            "review mechanics spec",
            SPEC,
            "## Producer handoff",
            "## Test seams",
        ),
    ] {
        let passage = passage(surface, text, start, end);
        let retire = passage
            .find("retir")
            .unwrap_or_else(|| panic!("{surface}: the handoff passage never retires"));
        let commit = passage
            .find("commit")
            .unwrap_or_else(|| panic!("{surface}: the handoff passage never commits"));
        assert!(
            retire < commit,
            "{surface}: the handoff must retire before it commits, so the `DONE` \
             rename lands inside the task's own commit — got {passage:?}"
        );
    }
}

/// A grow verb unwinds on a *reported error*; it does not survive process death,
/// and no current-state document may say otherwise.
///
/// The overreach is specific and was live: "Nothing survives an interruption"
/// claimed a guarantee `add_run` cannot make — its rollback runs only when
/// control returns through the `Err` branch — and contradicted the architecture's
/// own immediately preceding statement that finish teardown and the session-kind
/// migration are the only operations promising interruption recovery. A reader
/// who believes the strong claim stops looking for the partial shape a `SIGKILL`
/// really can leave.
#[test]
fn the_grow_verbs_promise_error_rollback_and_not_interruption_recovery() {
    for (surface, text) in [
        ("docs/ARCHITECTURE.md", ARCHITECTURE),
        ("review mechanics spec", SPEC),
    ] {
        assert_absent(surface, text, "Nothing survives an interruption");
        assert_absent(surface, text, "either wrote the leaf or did not");
        assert_contains(surface, text, "process-interruption recovery");
    }

    assert_contains(
        "docs/ARCHITECTURE.md",
        ARCHITECTURE,
        "all-or-nothing **on a reported error**",
    );
    assert_contains(
        "docs/ARCHITECTURE.md",
        ARCHITECTURE,
        "**Process death mid-run is not recovered**",
    );
    assert_contains(
        "review mechanics spec",
        SPEC,
        "Process death is a different question and is deliberately **not** covered",
    );
}

/// Upgrade guidance for a stranded `PROMOTING-*` must be **phase-correct**. The
/// old transaction wrote its witness and generated the chain's steps before
/// moving the producer, and could stage a Git index entry for a child that never
/// landed — so "move the producer copy back by hand" is simply false for the
/// first state and incomplete for the last. Both surfaces must name the three
/// shapes and prefer recovery under the old binary.
#[test]
fn stranded_promotion_recovery_guidance_distinguishes_the_phases() {
    for (surface, text) in [("CHANGELOG.md", CHANGELOG), ("review mechanics spec", SPEC)] {
        assert_contains(surface, text, "old binary");
        assert_contains(surface, text, "git rm --cached");
        assert_contains(surface, text, "generated steps");
    }
}

#[test]
fn project_guides_name_the_implemented_composition_seams() {
    for expected in [
        "Tree access lock",
        "FINISHING-",
        "**Reviews:**",
        "**Integrates:**",
    ] {
        assert_contains("docs/ARCHITECTURE.md", ARCHITECTURE, expected);
    }

    for expected in [
        "ordinary verification",
        "grove-llm leaf-add <parent> <stem> --kind review-<producer>",
        "reviewable boundary",
    ] {
        assert_contains("docs/USAGE.md", USAGE, expected);
    }
}

/// `--help` is the surface a session re-orients on after dropping context, so
/// the verb that now builds a review chain has to teach the lazy contract there
/// and not only in the methodology. A session that reaches `leaf-add --help`
/// holding "I should cut a review step" must find which kind to name.
#[test]
fn llm_help_teaches_the_lazy_review_chain_on_the_verb_that_builds_it() {
    let help = Command::cargo_bin("grove-llm")
        .unwrap()
        .args(["leaf-add", "--help"])
        .output()
        .unwrap();
    let help = String::from_utf8_lossy(&help.stdout);
    for expected in [
        "review chain",
        "--kind review-<producer>",
        "flat",
        "if it found something worth acting on",
        // This verb appends at the parent's end, which is the *wrong* placement
        // for the integrate step whenever some later sibling entry would run
        // first — so the help that teaches the chain has to hand the session off
        // to the other verb rather than leaving `leaf-add` looking universal, and
        // has to say when, in terms a session can evaluate against the tree in
        // front of it.
        "leaf-insert",
        "whose subtree still holds live work",
        "wholly terminal",
    ] {
        assert_contains("grove-llm leaf-add --help", &help, expected);
    }

    // And the receiving verb teaches why it is the default there, since a
    // session may well arrive at it first — with the same condition, including
    // the node case that decides *which entry* is the target.
    let insert = Command::cargo_bin("grove-llm")
        .unwrap()
        .args(["leaf-insert", "--help"])
        .output()
        .unwrap();
    let insert = String::from_utf8_lossy(&insert.stdout);
    for expected in [
        "integrate step",
        "anchored",
        "Plain `leaf-add` is correct there only",
        "the first sibling entry after the review whose subtree still holds live work",
        "never the live leaf inside it",
        "wholly terminal",
    ] {
        assert_contains("grove-llm leaf-insert --help", &insert, expected);
    }
}

/// Receipts and the diversity warning were a real contract once: retirement
/// rewrote its producer's linked review with a `**Producer launch:**` line, and
/// review launch compared that record against the scheduled target. Both are
/// gone from `src/`: the last thing that so much as named `**Producer launch:**`
/// was migration's body rewrite, which stripped it, and migration is gone too
/// (`delete-migration-k6`). Prose is therefore the only place the
/// contract can still exist, and prose that describes it sends a session looking
/// for a marker no verb emits and waiting on a warning no launch raises.
///
/// **The negatives are terms, not sentences.** A sentence-shaped `assert_absent`
/// passes the moment someone rewords it while keeping the idea, which is the
/// failure mode that matters here — the ideas are what rot, not the phrasing.
/// These five have no current referent left to be reworded into, so banning the
/// token bans the concept. The bare word `receipt` is deliberately *not* on the
/// list: the finish cycle uses it in an unrelated sense (a durable completion
/// marker) and `content/references/finish.md` says so legitimately.
///
/// Each surface also carries the positive rule that replaced its negative, so
/// deleting a paragraph wholesale fails rather than passing vacuously.
#[test]
fn canonical_guidance_drops_receipt_and_diversity_era_review_routing() {
    for (surface, text) in [
        ("content/SKILL.md", GROVE_SKILL),
        ("content/TASK-FORMAT.md", TASK_FORMAT),
    ] {
        for rejected in [
            "Producer launch",
            "producer generation",
            "handoff receipt",
            "diversity warning",
            "routing peek",
        ] {
            assert_absent(surface, text, rejected);
        }
    }

    for (surface, text, replacement) in [
        // `diversity-is-the-policys` is `references/decompose.md`'s — it is a
        // judgement made while *cutting* a review step, not while executing one —
        // and `retirement-is-filename-only` is `references/retire.md`'s. Both
        // anchors follow their rules; neither claim changed
        // (`skills/looper/plugins/looper/conformance/rules.tsv`).
        (
            "content/references/decompose.md",
            DECOMPOSE_REFERENCE,
            "task-tree driver records nothing about how the producer ran, compares nothing, and warns about \
             nothing",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "**Retirement touches one filename and nothing else**",
        ),
        // *Nothing in a body routes its own session* is body **grammar**, and the
        // condition register says nothing about a rule a format file owns — so
        // the task-file format document is where a session reads it, and where
        // it is proved. The claim used to be wider, *no record of how any past
        // session ran*; a review's `**Creator:**` line is now the one such
        // record, and `the_creator_reference_amendment_is_stated_where_each_rule_lives`
        // holds that half.
        (
            "content/TASK-FORMAT.md",
            TASK_FORMAT,
            "**The body carries nothing that routes its own session**",
        ),
    ] {
        assert_contains(surface, text, replacement);
    }
}

/// Done-when: Grove and doubt state the *same* ownership predicate. Both halves
/// matter and they fail differently — a surface that dropped `mandate` would
/// describe an allowance with no trigger, and one that dropped `Bootstrap` would
/// let a session claim ownership from checkout state, which is exactly what ADR
/// *grove-owns-escalated-review* rejects.
///
/// `Bootstrap-and-pick` is banned because it names the *superseded* predicate:
/// the session no longer picks, so a surface still spelling it that way tells a
/// session to prove ownership by re-walking the tree.
///
/// This test holds Grove's half. The assertion `mandate_ownership_predicate`
/// of the EngineeringSkills doubt check holds the doubt skill's half.
#[test]
fn grove_and_doubt_state_one_mandate_based_ownership_predicate() {
    const SURFACE: &str = "content/SKILL.md";
    assert_contains(SURFACE, GROVE_SKILL, "mandate");
    assert_contains(SURFACE, GROVE_SKILL, "Bootstrap");
    assert_absent(SURFACE, GROVE_SKILL, "Bootstrap-and-pick");
}

#[test]
fn canonical_guidance_preserves_composition_relationships_and_pruning_scope() {
    for (surface, text, expected) in [
        // The composition relationships used to be *preserved* by the one thing
        // that rewrote task bodies — migration's marker strip. That is gone
        // (`delete-migration-k6`), so the stronger claim is the one to hold: none
        // of Grove's binaries writes or reads them at all. The caller-owned
        // policy adapter reads them only when explicitly imported by the owner.
        (
            "CONTEXT.md",
            CONTEXT,
            "the session authoring the body, and **none of Grove's binaries reads them**",
        ),
        (
            "CONTEXT.md",
            CONTEXT,
            "Bootstraps the resolved leaf, and does not pick again",
        ),
        (
            "CONTEXT.md",
            CONTEXT,
            "Bootstraps the resolved leaf, and does not pick again",
        ),
        ("review mechanics spec", SPEC, "**Reviews:**"),
        ("review mechanics spec", SPEC, "**Integrates:**"),
        // The per-kind allowances moved out of the spec's table and into the file
        // that owns `review-budget-by-kind`. The spec cites rather than restates,
        // under the grain rule it is itself subject to
        // (`skills/looper/plugins/looper/conformance/rules.tsv`), so the research trio's row is
        // proved where a session now reads it.
        (
            "content/references/execute.md",
            EXECUTE_REFERENCE,
            "Research pairs retain their independent corpora and the combiner supplies the adversarial move",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "prune each of its live steps",
        ),
        ("docs/ARCHITECTURE.md", ARCHITECTURE, "no second tree read"),
        ("docs/USAGE.md", USAGE, "prune each of its live steps"),
    ] {
        assert_contains(surface, text, expected);
    }
}

/// The creator-reference amendment
/// (`docs/adr/a-review-carries-its-creator-reference.md`), proved in the file
/// that owns each amended rule (`skills/looper/plugins/looper/conformance/rules.tsv`) and
/// nowhere else: a session that finishes a producer names its run on that
/// producer's reviews, or removes the line when it has no run.
///
/// Each rule keeps the half it had and gains the half the amendment adds, so
/// each owner is pinned on both. Retirement still touches one filename, and the
/// finishing session's step sits beside it. Grove still records and compares
/// nothing, and the comparing is named as a dispatcher's. A surface holding
/// only the old half describes a review that can never learn its creator; one
/// holding only the new half has let Grove's verbs start writing task bodies.
///
/// The statements that nothing reads the relationship lines are scoped to
/// Grove's own code, because a dispatch policy's adapter reads them. **The
/// negatives are the unscoped wordings themselves**: each was true until a
/// reader outside Grove existed, so its return is the regression, and the
/// scoped positive beside it keeps the pair from passing on a deleted paragraph.
#[test]
fn the_creator_reference_amendment_is_stated_where_each_rule_lives() {
    let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    // Every miss is collected before anything fails, so one run against a
    // surface that lacks the amendment names each pin it lacks.
    let mut misses = Vec::new();

    for (surface, text, expected) in [
        (
            "content/TASK-FORMAT.md",
            TASK_FORMAT,
            "the only record of a past session any body carries",
        ),
        (
            "content/TASK-FORMAT.md",
            TASK_FORMAT,
            "**Creator:** run <run-id>",
        ),
        (
            "content/TASK-FORMAT.md",
            TASK_FORMAT,
            "**Creator:** recorded <canonical JSON receipt>",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "`GROVE_PROVIDER_EVIDENCE`",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "Invalid evidence stops for repair before committing retirement",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "Only an explicitly original installed-v22-driver launch",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "**Retirement touches one filename and nothing else**",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "The session that finishes a producer names its provider evidence on that producer's reviews",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "`HARNESS_DISPATCH_RUN_ID`",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "remove any `**Creator:**` line",
        ),
        // The step settles a line under `**Reviews:**`, and a leaf cut inside a
        // node keeps it open, so a review the session cuts comes before the
        // retirement. Without the order stated, a session that cuts its review
        // as its last act leaves it with no creator.
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "**If you cut a review this session, cut it before you retire.**",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "one placed inside a node you closed has reopened that node",
        ),
        // A handle's key is a numeric suffix, so one handle begins another.
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "Search `.grove/` for the whole handle",
        ),
        // The node-close steps carry the same step: a cascade finishes every
        // node it closes, under that node's own handle.
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "a node you close is a producer you finished",
        ),
        (
            "content/references/decompose.md",
            DECOMPOSE_REFERENCE,
            "task-tree driver records nothing about how the producer ran, compares nothing, and warns about \
             nothing",
        ),
        (
            "content/references/decompose.md",
            DECOMPOSE_REFERENCE,
            "compares providers from that line",
        ),
        (
            "content/TASK-FORMAT.md",
            TASK_FORMAT,
            "parsed by none of Grove's binaries",
        ),
        (
            "CONTEXT.md",
            CONTEXT,
            "**none of Grove's binaries reads them**",
        ),
        (
            "docs/ARCHITECTURE.md",
            ARCHITECTURE,
            "parsed by none of Grove's binaries",
        ),
        (
            "docs/USAGE.md",
            USAGE,
            "Grove's binaries neither write nor read those lines",
        ),
    ] {
        if !flat(text).contains(&flat(expected)) {
            misses.push(format!("{surface} must contain {expected:?}"));
        }
    }

    for (surface, text, rejected) in [
        ("content/TASK-FORMAT.md", TASK_FORMAT, "parsed by nothing"),
        (
            "content/TASK-FORMAT.md",
            TASK_FORMAT,
            "no record of how any past session ran",
        ),
        (
            "content/references/retire.md",
            RETIRE_REFERENCE,
            "needs no record of how the session that produced it ran",
        ),
        ("CONTEXT.md", CONTEXT, "**no code reads them**"),
        ("docs/ARCHITECTURE.md", ARCHITECTURE, "parsed by nothing"),
        (
            "docs/USAGE.md",
            USAGE,
            "Grove neither writes nor reads those lines",
        ),
    ] {
        if flat(text).contains(&flat(rejected)) {
            misses.push(format!("{surface} still contains {rejected:?}"));
        }
    }

    assert!(
        misses.is_empty(),
        "the creator-reference amendment is not where its rules live:\n  {}",
        misses.join("\n  ")
    );
}
