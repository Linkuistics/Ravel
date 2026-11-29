//! Known-bad controls for the catalogue check (catalogue spec, Validation
//! seams). Each test builds a catalogue from the real guide and the real
//! specimen entry, breaks one thing, and requires the check to name that
//! defect. A clean copy must pass first, so a check that fails everywhere
//! cannot pass these tests either.

use std::fs;
use std::path::{Path, PathBuf};

use decomposition_catalogue::{check, write, Failure, DEFAULT_DIR};

const ENTRY: &str = "entry-separate-calculation-from-effects.md";

fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(DEFAULT_DIR)
}

/// The checked-in catalogue exactly as shipped, views included.
fn shipped() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().expect("tempdir");
    for item in fs::read_dir(source()).expect("catalogue directory") {
        let item = item.expect("entry");
        fs::copy(item.path(), tmp.path().join(item.file_name())).expect("copy");
    }
    let dir = tmp.path().to_owned();
    (tmp, dir)
}

/// The real guide and specimen entry alone, with freshly generated views. The
/// controls' expectations name the specimen's streams, so seeding further
/// entries into the shipped catalogue must not move them.
fn catalogue() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().expect("tempdir");
    for file in ["guide.md", ENTRY] {
        fs::copy(source().join(file), tmp.path().join(file)).expect("copy");
    }
    let dir = tmp.path().to_owned();
    write(&dir).expect("generate the fixture's views");
    (tmp, dir)
}

fn edit(dir: &Path, file: &str, from: &str, to: &str) {
    let p = dir.join(file);
    let text = fs::read_to_string(&p).expect("read");
    assert!(text.contains(from), "{file} does not contain {from:?}");
    fs::write(&p, text.replacen(from, to, 1)).expect("write");
}

fn read(dir: &Path, file: &str) -> String {
    fs::read_to_string(dir.join(file)).expect("read")
}

/// The specimen's text with its header's alias list replaced. Admission merges
/// add aliases to the specimen, so a copy matched on the literal list would
/// silently keep them and collide with the original on every alias key.
fn with_aliases(text: &str, aliases: &str) -> String {
    let line = text
        .lines()
        .find(|l| l.starts_with("aliases: ["))
        .expect("the specimen's header has an aliases line");
    text.replacen(line, &format!("aliases: [{aliases}]"), 1)
}

fn failure(result: Result<usize, Failure>) -> String {
    match result {
        Ok(n) => panic!("expected the check to fail, but it passed with {n} views"),
        Err(e) => e.to_string(),
    }
}

fn assert_fails(result: Result<usize, Failure>, needle: &str) {
    let message = failure(result);
    assert!(
        message.contains(needle),
        "expected {needle:?} in:\n{message}"
    );
}

/// The cards of one stream, followed from its start through each next cursor.
fn stream(dir: &Path, kind: &str, answer: &str) -> Vec<String> {
    let start = read(dir, &format!("kind-{kind}.md"));
    let line = start
        .lines()
        .find(|l| l.starts_with(&format!("- Answer {answer}:")))
        .expect("stream link");
    let mut next = Some(
        line.split('(')
            .nth(1)
            .and_then(|s| s.split(')').next())
            .expect("cursor")
            .to_owned(),
    );
    let mut results = Vec::new();
    while let Some(card) = next {
        let text = read(dir, &card);
        let result = text
            .lines()
            .find(|l| l.starts_with("result:"))
            .expect("result line");
        if !result.starts_with("result: none") {
            results.push(result.split('`').nth(1).expect("identity").to_owned());
        }
        next = text.lines().find(|l| l.starts_with("Next: ")).map(|l| {
            l.split('(')
                .nth(1)
                .and_then(|s| s.split(')').next())
                .expect("next")
                .to_owned()
        });
    }
    results
}

#[test]
fn the_checked_in_catalogue_is_clean_and_regenerates_to_itself() {
    let (_t, dir) = shipped();
    check(&dir).expect("checked-in views are current");
    let before: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    write(&dir).expect("generate");
    let after: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(before.len(), after.len());
    check(&dir).expect("still clean");
}

#[test]
fn a_header_tag_without_its_route_is_a_missing_secondary_predicate() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        ENTRY,
        "[logic-effects, caller-obligation]",
        "[logic-effects, caller-obligation, split-invariant]",
    );
    assert_fails(
        check(&dir),
        "header tags `split-invariant` but no `### Route: split-invariant`",
    );
}

#[test]
fn a_route_the_header_does_not_tag_is_a_disagreement() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        ENTRY,
        "[logic-effects, caller-obligation]",
        "[logic-effects]",
    );
    assert_fails(
        check(&dir),
        "`### Route: caller-obligation` is not among the header's entanglements",
    );
}

#[test]
fn a_missing_routing_answer_is_invalid_not_an_exclusion() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        ENTRY,
        "**Routing answer:** yes, to the guide's `caller-obligation`",
        "**Routing answer:** probably, to the guide's `caller-obligation`",
    );
    assert_fails(
        check(&dir),
        "route `caller-obligation` needs a routing answer",
    );
}

#[test]
fn a_revised_question_invalidates_routes_bound_to_the_old_revision() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        "guide.md",
        "| `logic-effects` | 1 |",
        "| `logic-effects` | 2 |",
    );
    assert_fails(
        check(&dir),
        "binds question revision 1 but the guide's question is at revision 2",
    );
}

#[test]
fn an_edited_entry_makes_its_projections_stale() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        ENTRY,
        "can be specified over explicit input",
        "can be stated over explicit input",
    );
    let message = failure(check(&dir));
    assert!(message.contains("stale view"), "{message}");
    write(&dir).expect("regenerate");
    check(&dir).expect("clean after regeneration");
}

#[test]
fn a_hand_edited_index_disagrees_with_the_guide() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        "index.md",
        "Several parties must know",
        "Many parties must know",
    );
    assert_fails(
        check(&dir),
        "index.md: view disagrees with its entries or guide",
    );
}

#[test]
fn dropping_an_entry_from_the_unknown_stream_is_a_false_exclusion() {
    let (_t, dir) = catalogue();
    let kind = read(&dir, "kind-logic-effects.md");
    let line = kind
        .lines()
        .find(|l| l.starts_with("- Answer unknown:"))
        .unwrap();
    let card = line
        .split('(')
        .nth(1)
        .and_then(|s| s.split(')').next())
        .unwrap()
        .to_owned();
    edit(
        &dir,
        &card,
        "result: `separate-calculation-from-effects`",
        "result: none — dropped `separate-calculation-from-effects`",
    );
    assert_fails(check(&dir), &format!("{card}: view disagrees"));
}

#[test]
fn a_second_result_in_one_card_is_refused() {
    let (_t, dir) = catalogue();
    let key = "key-separate-calculation-from-effects.md";
    edit(
        &dir,
        key,
        "The full entry is one full read (F).",
        "result: `another-entry`\n\nThe full entry is one full read (F).",
    );
    assert_fails(check(&dir), "a one-result resource exposes 2 results");
}

#[test]
fn an_entry_menu_on_a_navigation_page_is_refused() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        "index.md",
        "Kind-start cards:",
        "result: `separate-calculation-from-effects`\n\nKind-start cards:",
    );
    assert_fails(
        check(&dir),
        "index.md: a navigation page carries 1 entry results",
    );
}

#[test]
fn a_cursor_to_a_missing_card_is_stale() {
    let (_t, dir) = catalogue();
    let kind = read(&dir, "kind-logic-effects.md");
    let line = kind
        .lines()
        .find(|l| l.starts_with("- Answer yes:"))
        .unwrap();
    let card = line
        .split('(')
        .nth(1)
        .and_then(|s| s.split(')').next())
        .unwrap()
        .to_owned();
    fs::remove_file(dir.join(&card)).unwrap();
    let message = failure(check(&dir));
    assert!(
        message.contains(&format!(
            "stale cursor or broken link: `{card}` does not exist"
        )),
        "{message}"
    );
    assert!(
        message.contains(&format!("{card}: missing view")),
        "{message}"
    );
}

#[test]
fn a_view_from_older_inputs_is_stale() {
    let (_t, dir) = catalogue();
    fs::write(
        dir.join("card-0000000000000000.md"),
        "<!-- schema-revision: 1 · input-digest: 0000 -->\nresult: none\n",
    )
    .unwrap();
    let message = failure(check(&dir));
    assert!(
        message.contains("card-0000000000000000.md: stale view: its input digest"),
        "{message}"
    );
    assert!(
        message.contains("card-0000000000000000.md: stale view: the current inputs do not produce"),
        "{message}"
    );
}

#[test]
fn a_broken_relation_target_is_refused() {
    let (_t, dir) = catalogue();
    edit(&dir, ENTRY, "| `alternative-to` | Baseline: leave as is |", "| `alternative-to` | [Purposeful ports](entry-purposeful-ports.md) | Stated |\n| `alternative-to` | Baseline: leave as is |");
    assert_fails(
        check(&dir),
        "link target `entry-purposeful-ports.md` does not exist",
    );
}

#[test]
fn a_broken_anchor_is_refused() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        ENTRY,
        "[Evidence](#evidence), routing\nclaim; the adapted",
        "[Evidence](#evidense), routing\nclaim; the adapted",
    );
    assert_fails(check(&dir), "link anchor `#evidense` does not exist");
}

#[test]
fn an_alias_colliding_with_another_identity_is_refused() {
    let (_t, dir) = catalogue();
    let twin = with_aliases(
        &read(&dir, ENTRY).replacen("id: separate-calculation-from-effects", "id: twin-entry", 1),
        "separate calculation from effects",
    );
    fs::write(dir.join("entry-twin-entry.md"), twin).unwrap();
    assert_fails(
        check(&dir),
        "exact key `separate-calculation-from-effects` is claimed by both",
    );
}

#[test]
fn a_candidate_is_reachable_only_by_exact_key() {
    let (_t, dir) = catalogue();
    make_candidate(&dir, ENTRY);
    write(&dir).expect("generate");
    check(&dir).expect("clean");
    for answer in ["yes", "no", "unknown"] {
        assert!(stream(&dir, "logic-effects", answer).is_empty());
    }
    let notice = read(&dir, "key-separate-calculation-from-effects.md");
    assert!(notice.contains("candidate notice") && notice.contains("outside ordinary selection"));
}

#[test]
fn a_candidate_claiming_completed_admission_is_refused() {
    let (_t, dir) = catalogue();
    edit(&dir, ENTRY, "lifecycle: active", "lifecycle: candidate");
    assert_fails(check(&dir), "a candidate has not completed admission");
}

#[test]
fn known_answers_include_either_and_unknown_is_the_deduplicated_union() {
    let (_t, dir) = catalogue();
    let base = read(&dir, ENTRY);
    for (id, answer) in [("answers-no", "no"), ("answers-either", "either")] {
        let copy = with_aliases(&base, "")
            .replacen(
                "id: separate-calculation-from-effects",
                &format!("id: {id}"),
                1,
            )
            .replacen(
                "**Routing answer:** yes, to the guide's `logic-effects`",
                &format!("**Routing answer:** {answer}, to the guide's `logic-effects`"),
                1,
            );
        fs::write(dir.join(format!("entry-{id}.md")), copy).unwrap();
    }
    write(&dir).expect("generate");
    check(&dir).expect("clean");
    assert_eq!(
        stream(&dir, "logic-effects", "yes"),
        ["answers-either", "separate-calculation-from-effects"]
    );
    assert_eq!(
        stream(&dir, "logic-effects", "no"),
        ["answers-either", "answers-no"]
    );
    assert_eq!(
        stream(&dir, "logic-effects", "unknown"),
        [
            "answers-either",
            "answers-no",
            "separate-calculation-from-effects"
        ]
    );
    // All three answer `yes` on the other tag, so its no stream is empty but
    // still an explicit card.
    assert!(stream(&dir, "caller-obligation", "no").is_empty());
}

fn make_candidate(dir: &Path, file: &str) {
    edit(
        dir,
        file,
        "lifecycle: active\ntrial: untested\nadmission: self-admitted",
        "lifecycle: candidate\ntrial: untested\nadmission: pending",
    );
    edit(
        dir,
        file,
        "Independence: **self-admitted**",
        "Independence: **pending**",
    );
}

/// A second active entry, identical but for identity, for cross-entry controls.
fn twin(dir: &Path, id: &str) -> String {
    let text = with_aliases(&read(dir, ENTRY), "").replacen(
        "id: separate-calculation-from-effects",
        &format!("id: {id}"),
        1,
    );
    let file = format!("entry-{id}.md");
    fs::write(dir.join(&file), text).unwrap();
    file
}

const REGROUP_ROW: &str = "| `alternative-to` regroup | Regroup current orchestration and publication ownership (unlinked) |";

#[test]
fn a_linked_regroup_target_is_still_projected() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        ENTRY,
        REGROUP_ROW,
        "| `alternative-to` regroup | [Regroup current orchestration and publication ownership](guide.md#counter-moves) |",
    );
    write(&dir).expect("generate");
    check(&dir).expect("clean");
    let card = read(&dir, "key-separate-calculation-from-effects.md");
    assert!(
        card.contains(
            "[Regroup current orchestration and publication ownership](guide.md#counter-moves)"
        ),
        "the linked regroup relation is missing from the card:\n{card}"
    );
    assert!(!card.contains("None recorded in this entry."));
}

#[test]
fn an_untyped_regroup_alternative_is_refused() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        ENTRY,
        REGROUP_ROW,
        "| `alternative-to` | [Regroup current orchestration and publication ownership](guide.md#counter-moves) |",
    );
    assert_fails(check(&dir), "reads as a regroup but is not typed `regroup`");
}

#[test]
fn header_and_evidence_admission_must_agree() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        ENTRY,
        "admission: self-admitted",
        "admission: independent",
    );
    assert_fails(
        check(&dir),
        "header `admission: independent` disagrees with the Evidence record `Independence: **self-admitted**`",
    );
}

#[test]
fn a_process_entry_must_declare_its_process_contract() {
    let (_t, dir) = catalogue();
    edit(&dir, ENTRY, "kind: re-conception", "kind: process");
    assert_fails(
        check(&dir),
        "kind `process` makes the `process` conditional field mandatory",
    );
}

#[test]
fn a_declared_conditional_field_needs_its_paragraph() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        ENTRY,
        "conditional: [transition, checkability]",
        "conditional: [transition, checkability, replacement]",
    );
    assert_fails(
        check(&dir),
        "`conditional` declares `replacement` but no paragraph opens with",
    );
}

#[test]
fn a_conditional_paragraph_needs_its_declaration() {
    let (_t, dir) = catalogue();
    edit(
        &dir,
        ENTRY,
        "conditional: [transition, checkability]",
        "conditional: [checkability]",
    );
    assert_fails(
        check(&dir),
        "appears but `conditional` does not declare `transition`",
    );
}

#[test]
fn a_superseded_entry_must_name_its_replacement() {
    let (_t, dir) = catalogue();
    let other = twin(&dir, "retired-twin");
    edit(&dir, &other, "lifecycle: active", "lifecycle: superseded");
    edit(
        &dir,
        &other,
        "conditional: [transition, checkability]",
        "conditional: [transition, checkability, retirement]",
    );
    edit(
        &dir,
        &other,
        "## Result\n",
        "**Retirement (conditional field).** Superseded; see the replacement.\n\n## Result\n",
    );
    assert_fails(
        check(&dir),
        "a superseded entry's retirement field must link its replacement identity",
    );
    edit(
        &dir,
        &other,
        "Superseded; see the replacement.",
        "Superseded by [the original](key-separate-calculation-from-effects.md).",
    );
    write(&dir).expect("generate");
    check(&dir).expect("a named replacement satisfies the declaration");
}

#[test]
fn a_prerequisite_cycle_is_refused_but_mutual_alternatives_are_not() {
    let (_t, dir) = catalogue();
    let other = twin(&dir, "cycle-twin");
    let marker = "| `alternative-to` | Baseline: leave as is |";
    edit(
        &dir,
        ENTRY,
        marker,
        &format!("| `alternative-to` | [Twin](entry-cycle-twin.md) | Stated |\n{marker}"),
    );
    edit(
        &dir,
        &other,
        marker,
        &format!("| `alternative-to` | [Original](entry-separate-calculation-from-effects.md) | Stated |\n{marker}"),
    );
    write(&dir).expect("mutual alternatives are not prerequisites");
    check(&dir).expect("clean");
    edit(
        &dir,
        ENTRY,
        "| `alternative-to` | [Twin]",
        "| `requires` | [Twin]",
    );
    edit(
        &dir,
        &other,
        "| `alternative-to` | [Original]",
        "| `requires` | [Original]",
    );
    assert_fails(
        check(&dir),
        "`requires` relations form a prerequisite cycle",
    );
}

#[test]
fn a_labelled_candidate_relation_follows_its_exact_key_notice() {
    let (_t, dir) = catalogue();
    let other = twin(&dir, "candidate-twin");
    make_candidate(&dir, &other);
    let marker = "| `alternative-to` | Baseline: leave as is |";
    edit(
        &dir,
        ENTRY,
        marker,
        &format!("| `alternative-to` | [Candidate twin](key-candidate-twin.md) (candidate) | Stated |\n{marker}"),
    );
    write(&dir).expect("a labelled exact-key candidate relation is permitted");
    check(&dir).expect("clean");
    for answer in ["yes", "no", "unknown"] {
        assert!(!stream(&dir, "logic-effects", answer).contains(&"candidate-twin".to_owned()));
    }
}

#[test]
fn a_candidate_relation_must_be_labelled_and_use_its_notice() {
    let (_t, dir) = catalogue();
    let other = twin(&dir, "candidate-twin");
    make_candidate(&dir, &other);
    let marker = "| `alternative-to` | Baseline: leave as is |";
    edit(
        &dir,
        ENTRY,
        marker,
        &format!(
            "| `alternative-to` | [Candidate twin](key-candidate-twin.md) | Stated |\n{marker}"
        ),
    );
    assert_fails(check(&dir), "its cell does not label it `(candidate)`");
    edit(
        &dir,
        ENTRY,
        "[Candidate twin](key-candidate-twin.md)",
        "[Candidate twin](entry-candidate-twin.md) (candidate)",
    );
    assert_fails(
        check(&dir),
        "link its exact-key notice `key-candidate-twin.md` instead",
    );
}

#[test]
fn an_exact_key_card_carries_the_shared_fallback() {
    let (_t, dir) = catalogue();
    let card = read(&dir, "key-separate-calculation-from-effects.md");
    assert!(card.contains("### Fallback\n\n> Keep the unchanged baseline available."));
}
