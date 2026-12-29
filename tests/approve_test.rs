mod common;

use common::*;

/// A record with the full shape: `# topic` and a `### q?` body with
/// Problem/Standard/options.
const TWO_GROUP_RECORD: &str = r#"# Example

### 1.1 First question?
depends: decision

Problem: the decision is unclear.

Standard: s1.

- A) Answer one.
  Why: reasons.
  Costs: costs.
- B) Answer two.
  Why: other reasons.
  Costs: other costs.
"#;

const GROUP_TWO_ADDITION: &str = r#"
### 2.1 Second question?
depends: 1.1 First question?=A

Problem: p2, another decision.

Standard: s2.

- A) Second answer one.
  Why: reasons.
  Costs: costs.
- B) Second answer two.
  Why: other reasons.
  Costs: other costs.
"#;

const ONE_QUESTION_RECORD: &str = r#"# Example

### 1.1 Only question?
depends: decision

Problem: the decision at hand.

Standard: s.

- A) Answer A.
  Why: reasons.
  Costs: costs.
- B) Answer B.
  Why: other reasons.
  Costs: other costs.
"#;

const HEADING_REMOVED: &str = "# Example\n";

// --- an unapproved file names `adr approve` ---------------------------

#[test]
fn show_names_adr_approve_for_an_unapproved_file_and_writes_nothing() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["question", "decision"]);
    let record = write_record(&dir, "adrdom/decisions/example.md", TWO_GROUP_RECORD);
    plan_record(&dir, "adrdom/decisions/example.md");
    let planned = std::fs::read_to_string(&record).unwrap();

    // A plan approve would take: the owner's approve is the file's move.
    let moves = file_moves(&dir, "adrdom/decisions/example.md");
    assert!(
        moves
            .iter()
            .any(|m| m.contains("owner runs: adr approve adrdom/decisions/example.md")),
        "{:?}",
        moves
    );
    assert_eq!(asked_row_count(&dir), 0);

    // Nothing written.
    let content = std::fs::read_to_string(&record).unwrap();
    assert_eq!(content, planned);
}

// --- approve writes one event for the headings, one for the summary ---

/// How many ledger rows of `dir` hold `needle`.
fn rows_with(dir: &std::path::Path, needle: &str) -> usize {
    std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv"))
        .unwrap()
        .lines()
        .filter(|l| l.contains(needle))
        .count()
}

// adr: c882254e-3213-4e51-bbdd-dda88ff7f82c
// (What does approve write for a topic summary? One event of its own, over
// its own hash, apart from the event for the headings.)
//
// A file with no topic summary gets the event for its headings alone. The
// approval that takes the summary writes its event and none for the
// headings, which did not change, and prints that one line. Rerunning either
// writes nothing.
#[test]
fn approve_writes_one_event_for_the_headings_and_one_for_the_topic_summary() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let record = write_record(&dir, "adrdom/decisions/example.md", TWO_GROUP_RECORD);
    let approve = || {
        let before = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
        let out = approve_unplanned(&dir, &record);
        assert!(out.status.success(), "approve failed: {}", stderr(&out));
        let again = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
        (stdout(&out), before == again)
    };
    plan_record(&dir, "adrdom/decisions/example.md");

    approve();
    // One file row (id `-`) and one row for the single question.
    assert_eq!(rows_with(&dir, "\tapproved\t-\t"), 1);
    assert_eq!(rows_with(&dir, "\tapproved\t"), 2);
    assert_eq!(rows_with(&dir, "\tcontext\t"), 0);
    // No row written, so nothing printed (per "What does a command that
    // writes print?", 069a6b4a A).
    assert_eq!(approve(), (String::new(), true));

    let content = std::fs::read_to_string(&record).unwrap();
    let id = extract_ids(&content)[0].clone();
    let bypass = [("ADR_OWNER_BYPASS", "1")];
    let out = adr(
        &dir,
        &["answer", &id_at_version(&dir, &id), "A"],
        &bypass,
        "",
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let content = std::fs::read_to_string(&record).unwrap();
    std::fs::write(
        &record,
        content.replacen(
            "# Example\n",
            "# Example\n\nThe first question holds.\ndecisions: 1.1 First question?\n",
            1,
        ),
    )
    .unwrap();
    let asked_before = asked_row_count(&dir);
    assert_eq!(
        approve().0,
        "approved: topic summary of adrdom/decisions/example.md\n"
    );
    assert_eq!(rows_with(&dir, "\tcontext\t"), 1);
    assert_eq!(rows_with(&dir, "\tapproved\t-\t"), 1);
    assert_eq!(asked_row_count(&dir), asked_before, "nothing is asked anew");
    assert_eq!(approve(), (String::new(), true));
}

// --- approve refuses on an option-count shape error --------------------

#[test]
fn approve_refuses_a_question_with_one_option() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_empty_terms(&dir);
    let content = "# Example\n\n### 1.1 One option?\n\nProblem: p.\n\nStandard: s.\n\n- A) Only choice.\n  Why: w.\n  Costs: c.\n";
    let record = write_record(&dir, "adrdom/decisions/example.md", content);

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.lines().any(|l| l
            == "\"1.1 One option?\" adrdom/decisions/example.md (not asked): 1 options, at least two; agent rewrites the question"),
        "{}",
        err
    );

    let after = std::fs::read_to_string(&record).unwrap();
    assert_eq!(
        after, content,
        "approve must not modify the file when it refuses"
    );
    assert!(
        extract_ids(&after).is_empty(),
        "no id should have been assigned: {}",
        after
    );

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(
        !ledger
            .lines()
            .any(|l| l.contains("\tapproved\t") || l.contains("\tcontext\t")),
        "no approved/context row should have been written: {}",
        ledger
    );
}

#[test]
fn approve_refuses_a_question_with_four_options() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_empty_terms(&dir);
    let content = "# Example\n\n### 1.1 Four options?\n\nProblem: p.\n\nStandard: s.\n\n- A) One.\n  Why: w.\n  Costs: c.\n- B) Two.\n  Why: w.\n  Costs: c.\n- C) Three.\n  Why: w.\n  Costs: c.\n- D) Four.\n  Why: w.\n  Costs: c.\n";
    let record = write_record(&dir, "adrdom/decisions/example.md", content);

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.lines().any(|l| l
            == "\"1.1 Four options?\" adrdom/decisions/example.md (not asked): 4 options, at most three; agent rewrites the question"),
        "{}",
        err
    );

    let after = std::fs::read_to_string(&record).unwrap();
    assert_eq!(
        after, content,
        "approve must not modify the file when it refuses"
    );
    assert!(
        extract_ids(&after).is_empty(),
        "no id should have been assigned: {}",
        after
    );

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(
        !ledger
            .lines()
            .any(|l| l.contains("\tapproved\t") || l.contains("\tcontext\t")),
        "no approved/context row should have been written: {}",
        ledger
    );
}

// --- editing a heading requires re-approval ---------------------------

//
// The other direction from
// `approve_writes_one_event_for_the_headings_and_one_for_the_topic_summary`
// above: a heading's own text is edited after approval, which moves only the
// plan hash. The renamed question stands as changed since asked, and
// re-approving writes exactly one new `approved` row for the file and no
// `context` row, and asks the question again.
#[test]
fn editing_a_heading_requires_reapproval_with_one_new_approved_row() {
    // adr: c882254e-3213-4e51-bbdd-dda88ff7f82c
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let record = write_record(&dir, "adrdom/decisions/example.md", TWO_GROUP_RECORD);
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());

    // Edited on the file as `approve` actually left it (with the heading's
    // id already minted), renaming the heading text only.
    let approved_content = std::fs::read_to_string(&record).unwrap();
    let edited = approved_content.replace(
        "### 1.1 First question?",
        "### 1.1 First question, renamed?",
    );
    assert_ne!(
        edited, approved_content,
        "the heading text must exist to rename"
    );
    std::fs::write(&record, &edited).unwrap();

    let shown = stdout(&adr(&dir, &["show", "--all"], &[], ""));
    assert!(
        shown.contains(&format!(
            "{} \"1.1 First question, renamed?\" (changed since asked)\n",
            &extract_ids(&approved_content)[0][..8]
        )),
        "{}",
        shown
    );

    let ledger_before = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    let approved_before = ledger_before
        .lines()
        .filter(|l| l.contains("\tapproved\t-\t"))
        .count();
    let context_before = ledger_before
        .lines()
        .filter(|l| l.contains("\tcontext\t"))
        .count();

    let out2 = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out2.status.success(), "approve failed: {}", stderr(&out2));
    // The renamed question's row and the file row, then the question asked
    // again; no row of the topic summary.
    assert_eq!(
        stdout(&out2),
        "approved: \"1.1 First question, renamed?\"\napproved: plan of adrdom/decisions/example.md\nasked: \"1.1 First question, renamed?\"\n",
        "{}",
        stdout(&out2)
    );

    let ledger_after = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    let approved_after = ledger_after
        .lines()
        .filter(|l| l.contains("\tapproved\t-\t"))
        .count();
    // The renamed question also gets its own new row.
    assert_eq!(
        ledger_after
            .lines()
            .filter(|l| l.contains("\tapproved\t"))
            .count(),
        ledger_before
            .lines()
            .filter(|l| l.contains("\tapproved\t"))
            .count()
            + 2
    );
    let context_after = ledger_after
        .lines()
        .filter(|l| l.contains("\tcontext\t"))
        .count();

    assert_eq!(
        approved_after,
        approved_before + 1,
        "exactly one new file approved row expected"
    );
    assert_eq!(
        context_after, context_before,
        "context hash did not change; no new context row expected"
    );
}

// --- tier rule: a later group waits on an earlier one ------------------

#[test]
fn approve_asks_group_two_beside_group_one_and_answer_waits_for_group_one() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let record = write_record(&dir, "adrdom/decisions/example.md", TWO_GROUP_RECORD);
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());

    let content = std::fs::read_to_string(&record).unwrap();
    let first_id = extract_ids(&content)[0].clone();

    // Add group two; group one's question is still unanswered.
    let mut content2 = std::fs::read_to_string(&record).unwrap();
    content2.push_str(GROUP_TWO_ADDITION);
    std::fs::write(&record, &content2).unwrap();
    // Group two is asked by this approve, beside the open group one.
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "approve failed: {}", stderr(&out));
    assert_eq!(stderr(&out), "");
    let shown: Vec<String> = stdout(&out)
        .lines()
        .filter(|l| l.starts_with("asked: "))
        .map(|l| l.to_string())
        .collect();
    assert_eq!(
        shown,
        vec!["asked: \"2.1 Second question?\""],
        "{:?}",
        shown
    );
    assert_eq!(asked_row_count(&dir), 2);

    // `answer` takes group two only after group one has its decision.
    let second_id = extract_ids(&std::fs::read_to_string(&record).unwrap())[1].clone();
    let early = adr_answer(&dir, &second_id, "A");
    assert!(!early.status.success());
    assert_eq!(
        stderr(&early).trim_end(),
        format!(
            "{} \"2.1 Second question?\" adrdom/decisions/example.md (asked @{}) waits: {} \"1.1 First question?\" adrdom/decisions/example.md (asked @{}) has no decision yet; owner runs: adr answer {}@{} <letter>",
            second_id,
            current_version(&dir, &second_id),
            first_id,
            current_version(&dir, &first_id),
            first_id,
            current_version(&dir, &first_id)
        )
    );
    let answer_out = adr_answer(&dir, &first_id, "A");
    assert!(
        answer_out.status.success(),
        "answer failed: {}",
        stderr(&answer_out)
    );
    let answer_out = adr_answer(&dir, &second_id, "A");
    assert!(
        answer_out.status.success(),
        "answer failed: {}",
        stderr(&answer_out)
    );
}

// --- a struck asked heading is withdrawn on approve ---------------------

// adr: 21ae8ae0-6884-4d3c-8464-024a8a5aae2d
//
// "when the owner approves a plan that no longer holds an asked question,
// approve writes a withdrawn event for it": the heading naming `id` is
// struck from the file (never answered, never superseded), and the very
// `approve` that accepts the edit writes the `withdrawn` row for it.
#[test]
fn approve_withdraws_a_struck_asked_heading() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let record = write_record(&dir, "adrdom/decisions/example.md", ONE_QUESTION_RECORD);
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let id = extract_ids(&content)[0].clone();

    std::fs::write(&record, HEADING_REMOVED).unwrap();

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "approve failed: {}", stderr(&out));

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(
        ledger
            .lines()
            .any(|l| l.contains("\twithdrawn\t") && l.contains(id.as_str())),
        "ledger missing withdrawn row: {}",
        ledger
    );
}

// --- approve withdraws a struck refused heading --------------------------

// adr: 6b3d8e59-e145-49e1-860d-a79d753d745c
// adr: 6a85588b-7fb4-4a28-a94f-4498a8690966
// (What does leave a topic file by a plan change? The section of a
// superseded or refused question, and a file with no current or open
// question left.)
// "when the owner approves a plan that drops it the section is gone
// (approve accepts the drop and writes a withdrawn event for it)": `id` is
// refused (never answered, never superseded) and its section stays in the
// file, marked refused, until its heading is struck; the very `approve`
// that accepts that edit writes the `withdrawn` row for it, exactly the
// way `approve_withdraws_a_struck_asked_heading` shows for a merely-asked
// heading above.
#[test]
fn approve_withdraws_a_struck_refused_heading() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let record = write_record(&dir, "adrdom/decisions/example.md", ONE_QUESTION_RECORD);
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &id, "refuse").status.success());

    // While the refused section still sits in the file, marked refused,
    // check is clean over it -- no decision, no test, nothing owed.
    let check_before = adr(&dir, &["check"], &[], "");
    assert!(
        check_before.status.success(),
        "check should be clean with the refused section still in the file: {}",
        stdout(&check_before)
    );

    std::fs::write(&record, HEADING_REMOVED).unwrap();

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "approve failed: {}", stderr(&out));

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(
        ledger
            .lines()
            .any(|l| l.contains("\twithdrawn\t") && l.contains(id.as_str())),
        "ledger missing withdrawn row for the dropped refused id: {}",
        ledger
    );

    // check stays clean once the drop is approved.
    let check_after = adr(&dir, &["check"], &[], "");
    assert!(
        check_after.status.success(),
        "check should stay clean once the refused heading's drop is approved: {}",
        stdout(&check_after)
    );
}

// --- approve refuses when a current heading vanishes without a supersede --

// adr: 21ae8ae0-6884-4d3c-8464-024a8a5aae2d
// adr: 6a85588b-7fb4-4a28-a94f-4498a8690966
// (a current question's section may not leave a topic file by a plan change)
//
// "approve stops when an answered question is missing from every topic
// file": `id` is answered and current, never superseded, yet its heading
// is struck; `approve` refuses (naming `id`) instead of withdrawing it,
// and writes no `withdrawn` row.
#[test]
fn approve_refuses_when_answered_heading_gone_and_not_superseded() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let record = write_record(&dir, "adrdom/decisions/example.md", ONE_QUESTION_RECORD);
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &id, "A").status.success());

    std::fs::write(&record, HEADING_REMOVED).unwrap();

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(err.contains(id.as_str()), "{}", err);

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(!ledger.lines().any(|l| l.contains("\twithdrawn\t")));
}

// Regression: the missing-answered-id check used to run after `record::save`
// and the `approved`/`context` ledger rows had already been written, so a
// refusal here left a rewritten topic file and a moved ledger behind --
// contradicting `do_approve_record`'s own doc comment that nothing is
// written when a check refuses. The plan hash of the headless file differs
// from what's on the ledger, so a pre-fix `approve` would have appended a
// fresh `approved` row before ever reaching this refusal.
#[test]
fn approve_leaves_file_and_ledger_unchanged_when_missing_answered_id_refuses() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let record = write_record(&dir, "adrdom/decisions/example.md", ONE_QUESTION_RECORD);
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &id, "A").status.success());

    std::fs::write(&record, HEADING_REMOVED).unwrap();
    let ledger_path = dir.join("adrdom/state/ledger.tsv");
    let record_before = std::fs::read(&record).unwrap();
    let ledger_before = std::fs::read(&ledger_path).unwrap();

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    assert!(stderr(&out).contains(id.as_str()), "{}", stderr(&out));

    let record_after = std::fs::read(&record).unwrap();
    let ledger_after = std::fs::read(&ledger_path).unwrap();
    assert_eq!(
        record_before, record_after,
        "topic file must be untouched when approve refuses"
    );
    assert_eq!(
        ledger_before, ledger_after,
        "ledger must be untouched when approve refuses"
    );
}

// --- approve allows a vanished heading once it is superseded ------------

// adr: 6a85588b-7fb4-4a28-a94f-4498a8690966
// (What does leave a topic file by a plan change? The section of a
// superseded or refused question, and a file with no current or open
// question left.)
//
// old_id's section is dropped from the file entirely once it
// is superseded, and `approve` accepts the edit (contrast
// `approve_refuses_when_answered_heading_gone_and_not_superseded`, where
// the same removal on a current, non-superseded id refuses). "the old
// text stays in git history and its hash in the ledger": old_id's
// `answered` row, carrying the section's hash, is still in the ledger
// after its text has left the file.
#[test]
fn approve_allows_a_vanished_heading_once_superseded() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let record = write_record(&dir, "adrdom/decisions/example.md", ONE_QUESTION_RECORD);
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let old_id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &old_id, "A").status.success());
    let old_answered_row = {
        let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
        ledger
            .lines()
            .find(|l| l.contains("\tanswered\t") && l.contains(old_id.as_str()))
            .expect("answered row for old_id")
            .to_string()
    };

    let superseding = format!(
        "\n### 1.2 Replacement question?\ndepends: decision\n\nsupersedes: {}\n\nProblem: the decision needs revisiting.\n\nStandard: s2.\n\n- A) New answer.\n  Why: reasons.\n  Costs: costs.\n- B) Other new answer.\n  Why: other reasons.\n  Costs: other costs.\n",
        old_id
    );
    let mut content2 = std::fs::read_to_string(&record).unwrap();
    content2.push_str(&superseding);
    std::fs::write(&record, &content2).unwrap();
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content3 = std::fs::read_to_string(&record).unwrap();
    let new_id = extract_ids(&content3)
        .into_iter()
        .find(|i| i != &old_id)
        .expect("new id assigned");
    assert!(adr_answer(&dir, &new_id, "A").status.success());

    // Now drop the (superseded) 1.1 heading entirely, keeping only 1.2.
    let content4 = std::fs::read_to_string(&record).unwrap();
    let idx = content4.find("### 1.2").expect("1.2 present");
    let rebuilt = format!("# Example\n\n{}", &content4[idx..]);
    std::fs::write(&record, &rebuilt).unwrap();

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(
        out.status.success(),
        "approve should have allowed it: {}",
        stderr(&out)
    );
    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(!ledger
        .lines()
        .any(|l| l.contains("\twithdrawn\t") && l.contains(old_id.as_str())));
    // The old text is gone from the file, but its ledger row -- hash and
    // all -- is untouched: nothing rewrites or drops a ledger row when the
    // section it describes leaves the file.
    assert!(
        ledger.lines().any(|l| l == old_answered_row),
        "old_id's answered row must still be in the ledger unchanged: {}",
        ledger
    );
}

// --- a topic file with nothing current or open left may be deleted -------

// adr: 6a85588b-7fb4-4a28-a94f-4498a8690966
// (What does leave a topic file by a plan change? The section of a
// superseded or refused question, and a file with no current or open
// question left.)
//
// A topic file with no current or open question left may be deleted: once `example.md`'s only question is superseded and its section
// removed by an approved edit, the file holds no current or open question
// at all; deleting it outright leaves `check` clean, exactly as removing
// just the section did above -- no special act beyond the plan change
// already approved.
#[test]
fn check_stays_clean_once_an_emptied_topic_file_is_deleted() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");

    let record_a = write_record(&dir, "adrdom/decisions/example.md", ONE_QUESTION_RECORD);
    assert!(
        adr_owner(&dir, &["approve", record_a.to_str().unwrap()], "")
            .status
            .success()
    );
    let content_a = std::fs::read_to_string(&record_a).unwrap();
    let old_id = extract_ids(&content_a)[0].clone();
    assert!(adr_answer(&dir, &old_id, "A").status.success());
    let old_answered_row = {
        let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
        ledger
            .lines()
            .find(|l| l.contains("\tanswered\t") && l.contains(old_id.as_str()))
            .expect("answered row for old_id")
            .to_string()
    };

    // A second, unrelated topic file supersedes old_id: example.md's only
    // question is now superseded, not answered by anything example.md still
    // holds.
    let superseding = format!(
        "# B\n\n### 2.1 Replacement in another file?\ndepends: decision\n\nsupersedes: {}\n\nProblem: the decision needs revisiting from elsewhere.\n\nStandard: s2.\n\n- A) New answer.\n  Why: reasons.\n  Costs: costs.\n- B) Other new answer.\n  Why: other reasons.\n  Costs: other costs.\n",
        old_id
    );
    let record_b = write_record(&dir, "adrdom/decisions/b.md", &superseding);
    assert!(
        adr_owner(&dir, &["approve", record_b.to_str().unwrap()], "")
            .status
            .success()
    );
    let content_b = std::fs::read_to_string(&record_b).unwrap();
    let new_id = extract_ids(&content_b)[0].clone();
    assert!(adr_answer(&dir, &new_id, "A").status.success());

    // example.md's only heading is superseded now: an approved edit may drop it,
    // leaving example.md with no current or open question left at all.
    std::fs::write(&record_a, HEADING_REMOVED).unwrap();
    assert!(
        adr_owner(&dir, &["approve", record_a.to_str().unwrap()], "")
            .status
            .success()
    );

    // Delete the emptied file outright.
    std::fs::remove_file(&record_a).unwrap();

    // Tie new_id so the only thing left for `check` to possibly complain
    // about is old_id and the deleted file, not an unrelated "untested"
    // note on b.md's own, still-current decision.
    write_test_comment(&dir, &new_id);

    let out = adr(&dir, &["check"], &[], "");
    assert!(
        out.status.success(),
        "check should stay clean: {}",
        stdout(&out)
    );
    let text = stdout(&out);
    assert!(
        !text.contains(old_id.as_str()),
        "a deleted, fully-superseded file's id must earn no failure: {}",
        text
    );

    // The old text is gone from disk entirely, but its hash lives on in
    // the ledger, unaffected by the file's deletion.
    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(
        ledger.lines().any(|l| l == old_answered_row),
        "old_id's answered row must survive the file's deletion: {}",
        ledger
    );
}

// --- a superseded section's depends line is held by its text ------------
//
// A superseded decision has left force: no approval takes a change of its
// depends line, so a section put back with its line edited is a changed
// text, as any other edit of it is.

// adr: cd83e277-ebf0-4458-a77a-c526ab4cfeca
#[test]
fn approve_refuses_a_text_depends_edit_in_a_superseded_section() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let record = write_record(&dir, "adrdom/decisions/example.md", ONE_QUESTION_RECORD);
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let old_id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &old_id, "A").status.success());

    let superseding = format!(
        "\n### 1.2 Replacement question?\ndepends: decision\n\nsupersedes: {}\n\nProblem: the decision needs revisiting.\n\nStandard: s2.\n\n- A) New answer.\n  Why: reasons.\n  Costs: costs.\n- B) Other new answer.\n  Why: other reasons.\n  Costs: other costs.\n",
        old_id
    );
    let mut content2 = std::fs::read_to_string(&record).unwrap();
    content2.push_str(&superseding);
    std::fs::write(&record, &content2).unwrap();
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content3 = std::fs::read_to_string(&record).unwrap();
    let new_id = extract_ids(&content3)
        .into_iter()
        .find(|i| i != &old_id)
        .expect("new id assigned");
    // Answering 1.2 (which carries `supersedes: <old_id>`) is what writes
    // the `superseded` ledger row for 1.1's id.
    assert!(adr_answer(&dir, &new_id, "A").status.success());

    // Answering 1.2 struck 1.1's section from the file (per "What does strike a superseded question's section from its topic file?"), so it is
    // put back by hand: its text from before the answer, its already-
    // resolved `depends: <term id>` line hand-edited back to plain text,
    // exactly as an agent might carry an unrelated edit forward. 1.1's id
    // is `superseded`, not `answered`/`refused`.
    let struck = std::fs::read_to_string(&record).unwrap();
    assert!(
        !struck.contains("1.1 Only question?"),
        "1.1 should be struck: {}",
        struck
    );
    let from = content3.find("### 1.1").unwrap();
    let to = content3.find("### 1.2").unwrap();
    let at = struck.find("### 1.2").unwrap();
    let content4 = format!(
        "{}{}\n{}",
        &struck[..at],
        &content3[from..to],
        &struck[at..]
    );
    let rewritten = content4.replacen(
        "depends: 99999999-9999-9999-9999-999999999999\n",
        "depends: decision\n",
        1,
    );
    assert_ne!(
        content4, rewritten,
        "expected 1.1's depends line to already be rewritten to the term id"
    );
    std::fs::write(&record, &rewritten).unwrap();

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.lines().any(|l| l.ends_with(
            " \"1.1 Only question?\" adrdom/decisions/example.md (superseded): text changed since being answered; agent restores adrdom/decisions/example.md"
        )),
        "{}",
        err
    );
}

// --- terms: approve waits on terms approval ---------------------------------

const TERMS_BASIC: &str = "# Terms\n\n\
## decision\n\
id: 11111111-1111-1111-1111-111111111111\n\
definition: A choice answered by the owner.\n\
aliases: \n";

#[test]
fn approve_refuses_while_terms_unapproved() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let record = write_record(&dir, "adrdom/decisions/example.md", ONE_QUESTION_RECORD);
    write_record(&dir, "adrdom/terms.md", TERMS_BASIC);
    // A real `adr approve` on the record now refuses up front while
    // `adrdom/terms.md` itself is unapproved: it used to succeed here since
    // the hand-written id in `TERMS_BASIC` let depends resolution go
    // through despite there being no `terms` ledger row at all.
    // `approve_via_ledger` gets the record to look approved without
    // depending on the now-refusing terms gate; the second approve meets the
    // terms gate before it needs the section's id.
    approve_via_ledger(&dir, "adrdom/decisions/example.md", ONE_QUESTION_RECORD);

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(!out.status.success());
    let err = stderr(&out);
    assert!(
        err.contains("adrdom/terms.md: \"decision\" is new"),
        "{}",
        err
    );
    assert!(
        err.contains("owner runs: adr approve adrdom/terms.md decision"),
        "{}",
        err
    );
}

// --- approve fills missing term ids -------------------------------------

const TERMS_NO_IDS: &str = "# Terms\n\n\
## decision\n\
definition: A choice answered by the owner.\n\
aliases: \n";

#[test]
fn approve_fills_missing_term_ids() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    write_record(&dir, "adrdom/decisions/example.md", "# Example\n");
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_NO_IDS);

    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(out.status.success(), "approve failed: {}", stderr(&out));

    let content = std::fs::read_to_string(&terms).unwrap();
    assert!(
        content.lines().any(|l| l.starts_with("id: ")),
        "{}",
        content
    );

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(ledger.lines().any(|l| l.contains("\tterms\t")));
}

// --- approve writes a terms: line binding a word to the term id ------------

const DECISION_QUESTION_RECORD: &str = r#"# Example

### 1.1 What is the decision?
depends: decision

Problem: whether a decision is well defined.

Standard: plain words.

- A) A decision is one commitment.
  Why: reasons.
  Costs: costs.
- B) A decision is a block.
  Why: other reasons.
  Costs: other costs.
"#;

#[test]
fn approve_writes_terms_line_binding_word_to_term_id() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let record = write_record(
        &dir,
        "adrdom/decisions/example.md",
        DECISION_QUESTION_RECORD,
    );
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_BASIC);

    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());

    let content = std::fs::read_to_string(&record).unwrap();
    assert!(
        content.lines().any(|l| l.starts_with("terms: ")
            && l.contains("decision=11111111-1111-1111-1111-111111111111")),
        "{}",
        content
    );
}

// --- approve refuses a terms edit that moves a bound word off a term --

// `decision`'s definition deliberately avoids the word "choice" itself
// (its own alias): using it there would make the term's definition pair
// with itself, a self-cycle refused by step 3, unrelated to what these
// fixtures are testing.
const TERMS_WITH_ALIAS: &str = "# Terms\n\n\
## decision\n\
id: 11111111-1111-1111-1111-111111111111\n\
definition: A pick answered by the owner.\n\
aliases: choice\n\
\n\
## verdict\n\
id: 22222222-2222-2222-2222-222222222222\n\
definition: A ruling reached after deliberation.\n\
aliases: \n";

const TERMS_ALIAS_MOVED: &str = "# Terms\n\n\
## decision\n\
id: 11111111-1111-1111-1111-111111111111\n\
definition: A pick answered by the owner.\n\
aliases: \n\
\n\
## verdict\n\
id: 22222222-2222-2222-2222-222222222222\n\
definition: A ruling reached after deliberation.\n\
aliases: choice\n";

const CHOICE_QUESTION_RECORD: &str = r#"# Example

### 1.1 What is the choice?
depends: decision

Problem: the choice is unclear.

Standard: plain words.

- A) The choice is final.
  Why: reasons.
  Costs: costs.
- B) The choice is provisional.
  Why: other reasons.
  Costs: other costs.
"#;

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
// adr: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
//
// `approve stops a terms edit that takes a word off an entry while a
// current decision pairs the word to it, and names those decisions`:
// CHOICE_QUESTION_RECORD's 1.1 is answered A (current) with a terms line
// pairing the word "choice" to term "decision"; moving the "choice" alias
// off "decision" onto "verdict" is refused, naming exactly that current
// decision by heading text, and the terms.md ledger row count below shows
// nothing was written on the refusal. The decision behind it is answered
// (current), so it can never be re-asked -- the next move named is
// writing a `replaced:` line in the entry naming another word for the
// decision (a45bcd34 A), never "re-asks" (per "Does a refusal name the
// command that clears it?": a refusal about an answered question never
// tells the agent to re-ask it, since that can't clear it).
#[test]
fn approve_refuses_a_terms_edit_that_moves_a_word_off_a_term_carried_by_a_current_decision() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let record = write_record(&dir, "adrdom/decisions/example.md", CHOICE_QUESTION_RECORD);
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_WITH_ALIAS);

    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());

    let content = std::fs::read_to_string(&record).unwrap();
    let id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &id, "A").status.success());

    // Move the "choice" alias from `decision` to `verdict`.
    std::fs::write(&terms, TERMS_ALIAS_MOVED).unwrap();
    let terms_rows_before = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv"))
        .unwrap()
        .lines()
        .filter(|l| l.contains("\tterms\t"))
        .count();

    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains(&format!(
            "word \"choice\" no longer names term 11111111-1111-1111-1111-111111111111 \"decision\" adrdom/terms.md (A pick answered by the owner.), used by {} \"1.1 What is the choice?\" adrdom/decisions/example.md (The choice is final.); agent writes the replaced line of the entry of \"decision\"",
            id
        )),
        "{}",
        err
    );
    assert!(
        !err.contains(" or writes a question") && !err.contains("re-ask"),
        "an answered decision's next move puts the wording back, never re-asks: {}",
        err
    );
    assert!(
        !err.contains("re-asks"),
        "an answered decision can never be re-asked: {}",
        err
    );

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    // The refused approve wrote no terms row beyond the one per setup
    // approve (the setup approves its entries one at a time).
    assert_eq!(
        ledger.lines().filter(|l| l.contains("\tterms\t")).count(),
        terms_rows_before
    );
}

#[test]
fn approve_allows_moving_a_word_that_nothing_carries() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_WITH_ALIAS);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());

    std::fs::write(&terms, TERMS_ALIAS_MOVED).unwrap();
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        out.status.success(),
        "approve should have allowed it: {}",
        stderr(&out)
    );
}

// --- approve writes a terms row on a clean edit -------------------------

const TERMS_V2: &str = "# Terms\n\n\
## decision\n\
id: 11111111-1111-1111-1111-111111111111\n\
definition: A choice answered by the owner, in writing.\n\
aliases: \n";

// `approve writes one event over its hash`: each distinct content of
// adrdom/terms.md that `approve` accepts gets exactly one `terms` ledger
// row, keyed to that content's hash -- the first approve writes row 1
// (asserted just above via
// `approve_terms_reruns_as_already_approved_with_no_new_row`'s sibling
// check), and approving the edited `TERMS_V2` content writes exactly one
// more row (2 total), not one per file or per term inside it.
#[test]
fn approve_writes_a_terms_row_on_a_clean_edit() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    write_record(&dir, "adrdom/decisions/example.md", "# Example\n");
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_BASIC);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());

    std::fs::write(&terms, TERMS_V2).unwrap();
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(out.status.success(), "approve failed: {}", stderr(&out));
    assert!(stdout(&out).contains("approved"), "{}", stdout(&out));

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert_eq!(
        ledger.lines().filter(|l| l.contains("\tterms\t")).count(),
        2
    );
}

// --- approve refuses what check refuses for the same file -------------

const WIDGET_Q: &str = "Problem: p of the widget.\n\nStandard: s.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n";

fn widget_repo() -> common::TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    dir
}

#[test]
fn approve_refuses_a_heading_used_twice_in_one_file_with_the_check_line() {
    let dir = widget_repo();
    let twice = format!(
        "# Topic\n\n### Is it repeat?\ndepends: widget\n\n{q}\n### Is it repeat?\ndepends: widget\n\n{q}",
        q = WIDGET_Q
    );
    let record = write_record(&dir, "adrdom/decisions/topic.md", &twice);
    let line = "\"Is it repeat?\" adrdom/decisions/topic.md (not asked) appears twice, also as \"Is it repeat?\" adrdom/decisions/topic.md (not asked); agent rewrites one of the headings";

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(stderr(&out).contains(line), "{}", stderr(&out));
    let check = adr(&dir, &["check"], &[], "");
    assert!(stdout(&check).contains(line), "{}", stdout(&check));

    let renamed = twice.replacen("### Is it repeat?", "### Is it repeat again?", 1);
    std::fs::write(&record, &renamed).unwrap();
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
}

#[test]
fn approve_refuses_a_file_name_that_is_not_its_topic_with_the_check_line() {
    // adr: 625dea67-13a7-4e8e-913f-e997081a120c
    let dir = widget_repo();
    let content = format!(
        "# Other\n\n### Is it match?\ndepends: widget\n\n{}",
        WIDGET_Q
    );
    let record = write_record(&dir, "adrdom/decisions/topic.md", &content);
    let line = "adrdom/decisions/topic.md: file name does not match its topic \"Other\" in lowercase words joined by hyphens; agent rewrites the topic line, owner runs: adr approve adrdom/decisions/topic.md";

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(stderr(&out).contains(line), "{}", stderr(&out));
    let check = adr(&dir, &["check"], &[], "");
    assert!(stdout(&check).contains(line), "{}", stdout(&check));

    let moved = dir.join("adrdom/decisions/other.md");
    std::fs::rename(&record, &moved).unwrap();
    let out = adr_owner(&dir, &["approve", moved.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
}

#[test]
fn a_heading_line_without_a_question_mark_is_refused_by_check_and_approve() {
    let dir = widget_repo();
    let bad = "# Topic\n\n### Not a question\n";
    let record = write_record(&dir, "adrdom/decisions/topic.md", bad);
    let line = "adrdom/decisions/topic.md: line 3: a heading is not a question ending in ?; agent rewrites the line";

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(stderr(&out).contains(line), "{}", stderr(&out));
    // The file awaits approval: check prints the finding as a note.
    let check = adr(&dir, &["check"], &[], "");
    assert!(check.status.success(), "{}", stdout(&check));
    assert!(stdout(&check).contains(line), "{}", stdout(&check));

    let fixed = format!(
        "# Topic\n\n### Is it a question?\ndepends: widget\n\n{}",
        WIDGET_Q
    );
    std::fs::write(&record, &fixed).unwrap();
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(!stdout(&adr(&dir, &["check"], &[], "")).contains("a heading is a question"));
}

// adr: 9bf76db8-4821-4257-ac49-4c22c2a0e538
#[test]
fn an_empty_depends_line_is_refused_as_a_missing_depends_line_and_nothing_else() {
    let dir = widget_repo();
    for empty in ["depends:", "depends: "] {
        let content = format!(
            "# Topic\n\n### Is it stand on nothing?\n{}\n\n{}",
            empty, WIDGET_Q
        );
        let record = write_record(&dir, "adrdom/decisions/topic.md", &content);
        let line = "\"Is it stand on nothing?\" adrdom/decisions/topic.md (not asked) has no depends line; agent writes the depends line of \"Is it stand on nothing?\" adrdom/decisions/topic.md (not asked)";

        let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
        assert!(!out.status.success(), "{}", stdout(&out));
        let err = stderr(&out);
        assert!(err.contains(line), "{}", err);
        assert_eq!(err.trim().lines().count(), 1, "{}", err);
        let check = stdout(&adr(&dir, &["check"], &[], ""));
        assert!(check.contains(line), "{}", check);
        for word in [
            "stray line",
            "missing Problem",
            "missing Standard",
            "options",
        ] {
            assert!(!check.contains(word), "{}: {}", word, check);
        }

        let fixed = format!(
            "# Topic\n\n### Is it stand on nothing?\ndepends: widget\n\n{}",
            WIDGET_Q
        );
        std::fs::write(&record, fixed).unwrap();
        let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
        assert!(out.status.success(), "{}", stderr(&out));
        std::fs::remove_file(&record).unwrap();
    }
}

// --- approve terms (4): refuses before writing, circular, already approved

const TERMS_MISSING_DEFINITION: &str = "# Terms\n\n## decision\naliases: \n";

#[test]
fn approve_terms_refuses_before_writing_leaving_the_file_unchanged() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_MISSING_DEFINITION);
    let before = std::fs::read_to_string(&terms).unwrap();

    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    assert!(
        stderr(&out).contains("missing field \"definition\""),
        "{}",
        stderr(&out)
    );

    let after = std::fs::read_to_string(&terms).unwrap();
    assert_eq!(
        before, after,
        "approve must not write anything to adrdom/terms.md on refusal, even though minting an id for the id-less term above happens in memory"
    );
}

const TERMS_CIRCULAR: &str = "# Terms\n\n\
## alpha\n\
id: 11111111-1111-1111-1111-111111111111\n\
definition: See beta.\n\
aliases: \n\
\n\
## beta\n\
id: 22222222-2222-2222-2222-222222222222\n\
definition: See alpha.\n\
aliases: \n";

// adr: fcc1c1ec-d8e8-428e-9731-9817cdeb8e76
#[test]
fn approve_refuses_a_circular_definition() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_CIRCULAR);
    let before = std::fs::read_to_string(&terms).unwrap();

    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains("circular definition: a cycle runs through alpha, beta and alpha; agent rewrites one of the definitions"),
        "{}",
        err
    );

    let after = std::fs::read_to_string(&terms).unwrap();
    assert_eq!(before, after, "approve must not write anything on refusal");
}

// E1.1: two independent problems (a self-cycle on `alpha`, a missing
// `aliases` field on `beta`) must both come back from one `approve` call,
// not just the first found.
const TERMS_CYCLE_AND_SHAPE_ERROR: &str = "# Terms\n\n\
## alpha\n\
id: 11111111-1111-1111-1111-111111111111\n\
definition: A loop that refers to alpha.\n\
aliases: \n\
\n\
## beta\n\
id: 22222222-2222-2222-2222-222222222222\n\
definition: Something else.\n";

// adr: aa475aa3-05b2-429a-b33a-46b1dcb52049
//
// `approve` (which reads the file directly) reports both problems; `check`
// (per "Does the tool stop while the terms file waits for approval?", A)
// fails on the same terms.md and reports the same two problems, so the
// agent reads them before the owner runs `approve`. It does not name the
// owner's move while `approve` would refuse the file.
#[test]
fn approve_and_check_report_a_cycle_and_a_shape_error() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_CYCLE_AND_SHAPE_ERROR);

    // The whole file as written, not one entry at a time.
    let out = adr(
        &dir,
        &["approve", terms.to_str().unwrap()],
        &[("ADR_OWNER_BYPASS", "1")],
        "",
    );
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(err.contains("circular definition: a cycle runs through alpha and alpha; agent rewrites one of the definitions"), "{}", err);
    assert!(err.contains("missing field \"aliases\""), "{}", err);

    let check_out = adr(&dir, &["check"], &[], "");
    assert!(!check_out.status.success());
    let text = stdout(&check_out);
    assert!(
        text.contains("adrdom/terms.md: circular definition: a cycle runs through alpha and alpha; agent rewrites one of the definitions"),
        "{}",
        text
    );
    assert!(text.contains("missing field \"aliases\""), "{}", text);
    assert!(
        !text.contains("owner runs: adr approve adrdom/terms.md"),
        "{}",
        text
    );
}

#[test]
fn approve_terms_reruns_as_already_approved_with_no_new_row() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_BASIC);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    let ledger_before = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();

    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(out.status.success(), "approve failed: {}", stderr(&out));
    assert_eq!(stdout(&out), "", "{}", stdout(&out));

    let ledger_after = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert_eq!(
        ledger_before, ledger_after,
        "an already-approved rerun must not append a ledger row"
    );
}

// --- approve terms (4): dependents ---------------------------------------

const TERMS_TWO_ENTRIES: &str = "# Terms\n\n\
## decision\n\
id: 33333333-3333-3333-3333-333333333333\n\
definition: A choice answered by the owner.\n\
aliases: \n\
\n\
## verdict\n\
id: 44444444-4444-4444-4444-444444444444\n\
definition: A ruling reached after deliberation.\n\
aliases: \n";

const TERMS_DECISION_REMOVED: &str = "# Terms\n\n\
## verdict\n\
id: 44444444-4444-4444-4444-444444444444\n\
definition: A ruling reached after deliberation.\n\
aliases: \n";

const TERMS_DECISION_RETIRED: &str = "# Terms\n\n\
## decision\n\
id: 33333333-3333-3333-3333-333333333333\n\
definition: A choice answered by the owner.\n\
aliases: \n\
retired: yes\n\
\n\
## verdict\n\
id: 44444444-4444-4444-4444-444444444444\n\
definition: A ruling reached after deliberation.\n\
aliases: \n";

const DECISION_RECORD_FOR_DEPENDENTS: &str = r#"# Example

### 1.1 What is the decision?
depends: decision

Problem: the decision is unclear.

Standard: plain words.

- A) The decision is final.
  Why: reasons.
  Costs: costs.
- B) The decision is provisional.
  Why: other reasons.
  Costs: other costs.
"#;

#[test]
fn approve_refuses_removing_a_term_carried_by_a_current_decision() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let record = write_record(
        &dir,
        "adrdom/decisions/example.md",
        DECISION_RECORD_FOR_DEPENDENTS,
    );
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_TWO_ENTRIES);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &id, "A").status.success());

    std::fs::write(&terms, TERMS_DECISION_REMOVED).unwrap();
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains("term 33333333-3333-3333-3333-333333333333 \"decision\" removed but used by"),
        "{}",
        err
    );
    assert!(err.contains("What is the decision?"), "{}", err);
    assert!(
        err.contains("agent restores the term, then writes the question"),
        "{}",
        err
    );
}

#[test]
fn approve_refuses_retiring_a_term_carried_by_a_current_decision() {
    // adr: 0bf93fd0-f147-4fc8-a55f-18cf92e36aa3
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let record = write_record(
        &dir,
        "adrdom/decisions/example.md",
        DECISION_RECORD_FOR_DEPENDENTS,
    );
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_TWO_ENTRIES);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &id, "A").status.success());

    std::fs::write(&terms, TERMS_DECISION_RETIRED).unwrap();
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains(
            "\"decision\" adrdom/terms.md (A choice answered by the owner.) retired but used by"
        ),
        "{}",
        err
    );
    assert!(err.contains("What is the decision?"), "{}", err);
    assert!(
        err.contains(&"agent rewrites the entry of".to_string())
            && err.contains("then writes the question"),
        "{}",
        err
    );
}

// Two terms: "flag" (this test retires it) and "step" (stays current, and
// is the only one the heading's prose actually mentions -- `approve` refuses a
// heading whose terms line pairs no term at all, so the prose needs *some*
// term, just never "flag").
const TERMS_FLAG_AND_STEP: &str = "# Terms\n\n\
## flag\n\
id: 66666666-6666-6666-6666-666666666666\n\
definition: A marker set on something.\n\
aliases: \n\
\n\
## step\n\
id: 77777777-7777-7777-7777-777777777777\n\
definition: One move in a sequence.\n\
aliases: \n";

const TERMS_FLAG_RETIRED_STEP_CURRENT: &str = "# Terms\n\n\
## flag\n\
id: 66666666-6666-6666-6666-666666666666\n\
definition: A marker set on something.\n\
aliases: \n\
retired: yes\n\
\n\
## step\n\
id: 77777777-7777-7777-7777-777777777777\n\
definition: One move in a sequence.\n\
aliases: \n";

// This heading's prose never mentions "flag" at all -- only its `depends:`
// line stands on the term -- so its `terms:` line carries no pairing for
// it (only for "step", which the prose does mention). Before this
// decision, `terms_refusals`' dependents came from a `terms:`/definition
// line only, so retiring a term named solely by a current decision's
// `depends:` line went unrefused.
const DECISION_RECORD_DEPENDS_ONLY: &str = r#"# Example

### 1.1 What comes next?
depends: flag

Problem: the next step is unclear.

Standard: plain words.

- A) Take the step now.
  Why: reasons.
  Costs: costs.
- B) Hold the step.
  Why: other reasons.
  Costs: other costs.
"#;

#[test]
fn approve_refuses_retiring_a_term_named_only_by_a_current_decisions_depends_line() {
    // adr: 0bf93fd0-f147-4fc8-a55f-18cf92e36aa3
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let record = write_record(
        &dir,
        "adrdom/decisions/example.md",
        DECISION_RECORD_DEPENDS_ONLY,
    );
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_FLAG_AND_STEP);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &id, "A").status.success());
    // Its `terms:` line, once written, pairs "step" but has no pairing for
    // "flag" at all: the only thing standing on "flag" is the `depends:`
    // line.
    let terms_line = std::fs::read_to_string(&record)
        .unwrap()
        .lines()
        .find(|l| l.starts_with("terms: "))
        .map(|l| l.to_string())
        .expect("1.1 has a terms line");
    assert!(
        terms_line.contains("step=77777777-7777-7777-7777-777777777777"),
        "{}",
        terms_line
    );
    assert!(
        !terms_line.contains("66666666-6666-6666-6666-666666666666"),
        "{}",
        terms_line
    );

    std::fs::write(&terms, TERMS_FLAG_RETIRED_STEP_CURRENT).unwrap();
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains("\"flag\" adrdom/terms.md (A marker set on something.) retired but used by"),
        "{}",
        err
    );
    assert!(err.contains("What comes next?"), "{}", err);
    // The depends line alone names the term: the move is on that line, and
    // no question is written.
    assert!(
        err.contains("; agent rewrites the depends line")
            && !err.contains("then writes the question"),
        "{}",
        err
    );
}

const TERMS_DECISION_RETIRED_WORD_TAKEN: &str = "# Terms\n\n\
## decision\n\
id: 33333333-3333-3333-3333-333333333333\n\
definition: A choice answered by the owner.\n\
aliases: \n\
retired: yes\n\
\n\
## verdict\n\
id: 44444444-4444-4444-4444-444444444444\n\
definition: A ruling reached after deliberation.\n\
aliases: \n\
\n\
## commitment\n\
id: 55555555-5555-5555-5555-555555555555\n\
definition: A pledge that stands until met.\n\
aliases: decision\n";

// `depends: decision` (the term this test goes on to retire), on purpose:
// once 1.1 is superseded it is no longer open, so `check`'s `plan` category
// resolving this depends entry to the now-retired term is exactly the case
// that used to fail forever (unconditionally, with no exception for a
// superseded heading, unlike the `terms:` line, which this decision
// covers) and must now pass.
const DECISION_RECORD_DEPENDS_ELSEWHERE: &str = r#"# Example

### 1.1 What is the decision?
depends: decision

Problem: the decision is unclear.

Standard: plain words.

- A) The decision is final.
  Why: reasons.
  Costs: costs.
- B) The decision is provisional.
  Why: other reasons.
  Costs: other costs.
"#;

//
// "Does a retired term keep its words?" -- no: the right word passes to the
// new term, and a superseded question keeps its retired id on its terms line.
// 1.1's answered terms line pairs "decision"=33333333-..., and its
// `depends:` line resolves to that same id; once 1.2 supersedes 1.1 (so
// 1.1 is no longer a *current* decision), retiring "decision" -- and
// handing its freed word to the new term "commitment" -- is accepted, and
// `adr check` stays entirely clean even though 1.1's terms line and
// depends line both still name the now-retired id.
#[test]
fn approve_allows_retiring_a_term_once_its_only_current_decision_is_superseded_and_check_stays_clean(
) {
    // adr: 80275cd3-13f2-4d22-a130-212525ec3608
    // adr: 0bf93fd0-f147-4fc8-a55f-18cf92e36aa3
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let record = write_record(
        &dir,
        "adrdom/decisions/example.md",
        DECISION_RECORD_DEPENDS_ELSEWHERE,
    );
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_TWO_ENTRIES);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let old_id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &old_id, "A").status.success());
    // No test tie for `old_id`: once it is superseded below it is no
    // longer a *current* decision, and the `tested` check only requires
    // (and only tolerates) a tie for a current one.
    let old_terms_line = std::fs::read_to_string(&record)
        .unwrap()
        .lines()
        .find(|l| l.starts_with("terms: "))
        .expect("1.1 has a terms line")
        .to_string();
    assert!(
        old_terms_line.contains("decision=33333333-3333-3333-3333-333333333333"),
        "{}",
        old_terms_line
    );

    // Supersede 1.1 with a new question that also stands on "verdict", so
    // retiring "decision" afterwards has no current dependent left to
    // refuse it.
    let superseding = format!(
        "\n### 1.2 What is the verdict now?\ndepends: verdict\n\nsupersedes: {}\n\nProblem: whether the verdict still holds.\n\nStandard: plain words.\n\n- A) The verdict stands.\n  Why: reasons.\n  Costs: costs.\n- B) The verdict is reversed.\n  Why: other reasons.\n  Costs: other costs.\n",
        old_id
    );
    let mut content2 = std::fs::read_to_string(&record).unwrap();
    content2.push_str(&superseding);
    std::fs::write(&record, &content2).unwrap();
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content3 = std::fs::read_to_string(&record).unwrap();
    let new_id = extract_ids(&content3)
        .into_iter()
        .find(|i| i != &old_id)
        .expect("new id assigned");
    assert!(adr_answer(&dir, &new_id, "A").status.success());
    write_test_comment(&dir, &new_id);

    // 1.1 is now superseded, not current: retiring "decision" (and giving
    // its freed word to the brand new "commitment" term) is accepted.
    std::fs::write(&terms, TERMS_DECISION_RETIRED_WORD_TAKEN).unwrap();
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        out.status.success(),
        "approve should have allowed retiring a term no longer carried by a current decision: {}",
        stderr(&out)
    );

    // The old (superseded) 1.1 section was struck from the file by the
    // answer (per "What does strike a superseded question's section from its topic file?"), so no line of the file carries "decision"'s retired
    // id on a terms line any more, and `check` reports nothing about it.
    let final_content = std::fs::read_to_string(&record).unwrap();
    assert!(
        !final_content.lines().any(|l| l == old_terms_line),
        "1.1's section must be struck: {}",
        final_content
    );
    let check_out = adr(&dir, &["check"], &[], "");
    assert!(
        check_out.status.success(),
        "check should stay clean: {}",
        stdout(&check_out)
    );
    assert!(
        !stdout(&check_out).contains("retired"),
        "{}",
        stdout(&check_out)
    );
}

const TERMS_BEFORE_RENAME: &str = "# Terms\n\n\
## decision\n\
id: 55555555-5555-5555-5555-555555555555\n\
definition: A choice answered by the owner.\n\
aliases: \n";

const TERMS_AFTER_RENAME_ALIAS_KEPT: &str = "# Terms\n\n\
## ruling\n\
id: 55555555-5555-5555-5555-555555555555\n\
definition: A choice answered by the owner.\n\
aliases: decision\n";

// adr: c0677721-1d13-4b83-bdce-7e9c64b65e8c
#[test]
fn approve_allows_a_rename_that_keeps_the_old_name_as_an_alias() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let record = write_record(
        &dir,
        "adrdom/decisions/example.md",
        DECISION_RECORD_FOR_DEPENDENTS,
    );
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_BEFORE_RENAME);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    let content = std::fs::read_to_string(&record).unwrap();
    let id = extract_ids(&content)[0].clone();
    assert!(adr_answer(&dir, &id, "A").status.success());

    // The question's own terms line, written by `approve` before the rename,
    // pairs the word "decision" to the term's identifier -- not its name.
    let term_uuid = "55555555-5555-5555-5555-555555555555";
    let before_rename = std::fs::read_to_string(&record).unwrap();
    assert!(
        before_rename.contains(&format!("decision={}", term_uuid)),
        "expected the question's terms line to pair by identifier: {}",
        before_rename
    );

    std::fs::write(&terms, TERMS_AFTER_RENAME_ALIAS_KEPT).unwrap();
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        out.status.success(),
        "approve should have allowed the rename: {}",
        stderr(&out)
    );

    // The identifier carries the meaning: the answered question's stored
    // terms line is untouched by the rename (still `decision=<uuid>`, the
    // old name, now an alias rather than the term's `## ` heading), and
    // `check` reads that identifier, not the name, so the pairing still
    // holds.
    let after_rename = std::fs::read_to_string(&record).unwrap();
    assert_eq!(
        before_rename, after_rename,
        "a terms.md rename must not touch the answered question's own file"
    );

    let check_out = adr(&dir, &["check"], &[], "");
    let text = stdout(&check_out);
    assert!(
        !text
            .lines()
            .any(|l| l.starts_with("terms:") && l.contains("What is the decision?")),
        "a rename that keeps the old name as an alias must not break the answered question's pairing: {}",
        text
    );
}

const TERMS_ONE_RETIRED_ONE_CURRENT_SAME_WORD: &str = "# Terms\n\n\
## decision\n\
id: 66666666-6666-6666-6666-666666666666\n\
definition: An old fixture term.\n\
aliases: \n\
retired: yes\n\
\n\
## verdict\n\
id: 77777777-7777-7777-7777-777777777777\n\
definition: A ruling reached after deliberation.\n\
aliases: decision\n";

/// "Does a retired term keep its words?" -- no: a retired entry's
/// name/alias no longer belongs to it; a current entry may take it, and
/// `approve` (which parses and shape-checks the file) does not refuse over
/// the shared word.
#[test]
fn approve_allows_a_current_term_to_take_a_retired_terms_name_or_alias() {
    // adr: 80275cd3-13f2-4d22-a130-212525ec3608
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(
        &dir,
        "adrdom/terms.md",
        TERMS_ONE_RETIRED_ONE_CURRENT_SAME_WORD,
    );

    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        out.status.success(),
        "approve should have allowed the retired term's word to be reused: {}",
        stderr(&out)
    );
}

const TERMS_TWO_CURRENT_SAME_WORD: &str = "# Terms\n\n\
## decision\n\
id: 88888888-8888-8888-8888-888888888888\n\
definition: A choice answered by the owner.\n\
aliases: verdict\n\
\n\
## verdict\n\
id: 99999999-9999-9999-9999-999999999999\n\
definition: A ruling reached after deliberation.\n\
aliases: \n";

/// Unlike a retired entry, two current entries sharing a word still
/// refuse (9.3 B only excuses a retired entry).
#[test]
fn approve_refuses_two_current_entries_sharing_a_word() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_TWO_CURRENT_SAME_WORD);

    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(err.contains("word \"verdict\""), "{}", err);
}

const TERMS_CROSS_REF: &str = "# Terms\n\n\
## decision\n\
id: 66666666-6666-6666-6666-666666666666\n\
definition: A choice bound by a question.\n\
aliases: \n\
\n\
## question\n\
id: 77777777-7777-7777-7777-777777777777\n\
definition: A thing the owner is asked to decide.\n\
aliases: \n";

#[test]
fn approve_writes_a_terms_line_per_term_from_its_definition() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_CROSS_REF);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());

    let content = std::fs::read_to_string(&terms).unwrap();
    assert!(
        content.contains("terms: question=77777777-7777-7777-7777-777777777777"),
        "{}",
        content
    );
    // The term whose definition pairs nothing gets no terms: line.
    let question_block = &content[content.find("## question").unwrap()..];
    assert!(!question_block.contains("terms: "), "{}", question_block);
}

// --- approve terms (4): a term's own terms: line is the recorded pairing,
// read as a dependent exactly like a decision's frozen line -- as it stood
// in the file before this approve, never re-resolved from today's
// definition text.

const TERMS_ENTRY_WITH_BOGUS_LINE: &str = "# Terms\n\n\
## decision\n\
id: 11111111-1111-1111-1111-111111111111\n\
definition: A choice answered by the owner.\n\
aliases: \n\
\n\
## question\n\
id: 22222222-2222-2222-2222-222222222222\n\
definition: A thing bound to a decision.\n\
aliases: \n\
terms: bogus=99999999-9999-9999-9999-999999999999\n";

#[test]
fn approve_refuses_an_agent_written_bogus_terms_line_in_a_term() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_ENTRY_WITH_BOGUS_LINE);

    // "question"'s terms: line is read as its recorded pairing (9.3 B):
    // term 99999999-... doesn't exist, so approve refuses "removed but
    // carried by term \"question\"", the same as a decision naming a
    // removed term would. Nothing is written.
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains(
            "term 99999999-9999-9999-9999-999999999999 \"bogus\" removed but used by 22222222-2222-2222-2222-222222222222 \"question\" adrdom/terms.md (A thing bound to a decision.)"
        ),
        "{}",
        err
    );

    let content = std::fs::read_to_string(&terms).unwrap();
    assert_eq!(content, TERMS_ENTRY_WITH_BOGUS_LINE);
}

const TERMS_ENTRY_PAIRS_ANOTHER_V1: &str = "# Terms\n\n\
## decision\n\
id: 33333333-3333-3333-3333-333333333333\n\
definition: A choice answered by the owner.\n\
aliases: \n\
\n\
## question\n\
id: 44444444-4444-4444-4444-444444444444\n\
definition: A thing bound to a decision.\n\
aliases: \n";

// "question" keeps the machine-written `terms:` line the first approve
// gave it (pairing "decision" to its id): that recorded line, not a fresh
// re-resolve, is what the second approve's dependents check reads.
const TERMS_ENTRY_PAIRS_ANOTHER_RETIRED: &str = "# Terms\n\n\
## decision\n\
id: 33333333-3333-3333-3333-333333333333\n\
definition: A choice answered by the owner.\n\
aliases: \n\
retired: yes\n\
\n\
## question\n\
id: 44444444-4444-4444-4444-444444444444\n\
definition: A thing bound to a decision.\n\
aliases: \n\
terms: decision=33333333-3333-3333-3333-333333333333\n";

#[test]
fn approve_refuses_retiring_a_term_carried_by_another_terms_definition() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_ENTRY_PAIRS_ANOTHER_V1);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());

    // "question"'s definition is untouched and still says "a decision";
    // only "decision" is retired. (The recorded terms: line below is
    // exactly what that first approve wrote for "question".)
    std::fs::write(&terms, TERMS_ENTRY_PAIRS_ANOTHER_RETIRED).unwrap();
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains(
            "term 33333333-3333-3333-3333-333333333333 \"decision\" adrdom/terms.md (A choice answered by the owner.) retired but used by 44444444-4444-4444-4444-444444444444 \"question\" adrdom/terms.md (A thing bound to a decision.); agent rewrites the definition, owner runs: adr approve adrdom/terms.md question"
        ),
        "{}",
        err
    );
}

// Retiring "decision" and, in the same approve, adding a new current term
// that takes its freed word: "question" still carries the retired id via
// its own recorded terms: line, so this refuses exactly as it does without
// the new term -- taking the word does not make the retirement any safer,
// since it is "question"'s *old* pairing, not today's word lookup, that is
// being protected.
const TERMS_ENTRY_PAIRS_ANOTHER_RETIRED_WORD_TAKEN: &str = "# Terms\n\n\
## decision\n\
id: 33333333-3333-3333-3333-333333333333\n\
definition: A choice answered by the owner.\n\
aliases: \n\
retired: yes\n\
\n\
## verdict\n\
id: 55555555-5555-5555-5555-555555555555\n\
definition: A ruling reached after deliberation.\n\
aliases: decision\n\
\n\
## question\n\
id: 44444444-4444-4444-4444-444444444444\n\
definition: A thing bound to a decision.\n\
aliases: \n\
terms: decision=33333333-3333-3333-3333-333333333333\n";

#[test]
fn approve_refuses_retiring_a_term_while_a_new_term_takes_its_word_and_another_still_carries_it() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", TERMS_ENTRY_PAIRS_ANOTHER_V1);
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());

    // "decision" retires, "verdict" is a brand new current term taking the
    // freed word "decision" as an alias, and "question" keeps the recorded
    // terms: line the first approve wrote for it, still naming "decision"'s
    // id.
    // Both edits in one approve, sent raw, so the tool sees the whole file.
    std::fs::write(&terms, TERMS_ENTRY_PAIRS_ANOTHER_RETIRED_WORD_TAKEN).unwrap();
    let out = adr(
        &dir,
        &["approve", terms.to_str().unwrap()],
        &[("ADR_OWNER_BYPASS", "1")],
        "",
    );
    assert!(
        !out.status.success(),
        "approve should have refused: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains(
            "term 33333333-3333-3333-3333-333333333333 \"decision\" adrdom/terms.md (A choice answered by the owner.) retired but used by 44444444-4444-4444-4444-444444444444 \"question\" adrdom/terms.md (A thing bound to a decision.); agent rewrites the definition, owner runs: adr approve adrdom/terms.md question"
        ),
        "{}",
        err
    );
}

/// Approves two terms, "decision" and a "question" whose definition holds it,
/// then edits the first: `from` becomes `to`, and `other` is its name after.
/// Approve refuses with `finding`, whose move is to rewrite the definition of
/// "question" and approve that entry. Once it is rewritten both entries pass,
/// whichever of the two the owner names first.
fn a_rewritten_definition_clears(from: &str, to: &str, other: &str, finding: &str) {
    for order in [["question", other], [other, "question"]] {
        let dir = init_repo();
        assert!(adr(&dir, &["install"], &[], "").status.success());
        let terms = write_record(&dir, "adrdom/terms.md", TERMS_ENTRY_PAIRS_ANOTHER_V1);
        assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
            .status
            .success());
        let approved = std::fs::read_to_string(&terms).unwrap();
        assert!(approved.contains("\nterms: decision="), "{}", approved);

        let edited = approved.replacen(from, to, 1);
        assert_ne!(edited, approved);
        std::fs::write(&terms, &edited).unwrap();
        let out = adr(
            &dir,
            &["approve", "adrdom/terms.md", order[0]],
            &[("ADR_OWNER_BYPASS", "1")],
            "",
        );
        assert!(!out.status.success(), "{}", stdout(&out));
        let err = stderr(&out);
        assert!(err.contains(finding), "{}", err);
        assert!(
            err.contains(
                "; agent rewrites the definition, owner runs: adr approve adrdom/terms.md question"
            ),
            "{}",
            err
        );

        std::fs::write(
            &terms,
            edited.replace("A thing bound to a decision.", "A thing bound to nothing."),
        )
        .unwrap();
        for name in order {
            let out = adr(
                &dir,
                &["approve", "adrdom/terms.md", name],
                &[("ADR_OWNER_BYPASS", "1")],
                "",
            );
            assert!(out.status.success(), "{}: {}", name, stderr(&out));
        }
        let out = adr(&dir, &["check"], &[], "");
        let said = format!("{}{}", stdout(&out), stderr(&out));
        assert!(!said.contains("adrdom/terms.md"), "{}", said);
    }
}

// adr: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
// adr: da0dc8b1-58cd-4a16-8e64-234e4bfd5320
//
// A word leaves a term while a definition holds it, and the definition is
// rewritten without the word.
#[test]
fn a_definition_rewritten_clears_the_refusal_on_a_word_that_left_its_term() {
    a_rewritten_definition_clears(
        "## decision\n",
        "## ruling\n",
        "ruling",
        "word \"decision\" no longer names term",
    );
}

// adr: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
// adr: da0dc8b1-58cd-4a16-8e64-234e4bfd5320
//
// The same for a term that is retired.
#[test]
fn a_definition_rewritten_clears_the_refusal_on_a_retired_term() {
    a_rewritten_definition_clears(
        "by the owner.\naliases: \n",
        "by the owner.\naliases: \nretired: yes\n",
        "decision",
        "retired but used by",
    );
}

// adr: f19e7914-ad97-4f6b-87dd-9301e53cd068
//
// The supersedes line belongs to the plan: a heading with a depends line,
// a supersedes line and a body is a question that approve accepts, and the
// line reads identifiers afterwards, directly under the depends line and
// above the id line.
#[test]
fn approve_turns_a_supersedes_heading_on_a_skeleton_into_an_identifier() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let rel = "adrdom/decisions/example.md";
    let record = write_record(&dir, rel, ONE_QUESTION_RECORD);
    approve_record(&dir, rel);
    let old_id = extract_ids(&std::fs::read_to_string(&record).unwrap())[0].clone();
    assert!(adr_answer(&dir, &old_id, "A").status.success());

    let mut content = std::fs::read_to_string(&record).unwrap();
    content.push_str("\n### 1.2 Replacement?\ndepends: decision\nsupersedes: 1.1 Only question?\n\nProblem: the decision at hand.\n\nStandard: s.\n\n- A) Answer A.\n  Why: reasons.\n  Costs: costs.\n- B) Answer B.\n  Why: other reasons.\n  Costs: other costs.\n");
    std::fs::write(&record, &content).unwrap();
    approve_record(&dir, rel);
    let approved = std::fs::read_to_string(&record).unwrap();
    let new_id = extract_ids(&approved)[1].clone();
    assert!(
        approved.contains(&format!("\nsupersedes: {}\nid: {}\n", old_id, new_id)),
        "{}",
        approved
    );
}

// adr: f19e7914-ad97-4f6b-87dd-9301e53cd068
//
// A supersedes line written after approval moves the plan hash: check says
// the plan is not approved and nothing is asked anew until approve runs again.
#[test]
fn a_supersedes_line_added_after_approval_waits_for_approval() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let rel = "adrdom/decisions/example.md";
    let record = write_record(&dir, rel, ONE_QUESTION_RECORD);
    approve_record(&dir, rel);
    let old_id = extract_ids(&std::fs::read_to_string(&record).unwrap())[0].clone();
    assert!(adr_answer(&dir, &old_id, "A").status.success());

    let mut content = std::fs::read_to_string(&record).unwrap();
    content.push_str("\n### 1.2 Replacement?\ndepends: decision\n\nProblem: the decision at hand.\n\nStandard: s.\n\n- A) Answer A.\n  Why: reasons.\n  Costs: costs.\n- B) Answer B.\n  Why: other reasons.\n  Costs: other costs.\n");
    std::fs::write(&record, &content).unwrap();
    approve_record(&dir, rel);
    let approved = std::fs::read_to_string(&record).unwrap();
    let new_id = extract_ids(&approved)[1].clone();
    let edited = approved.replace(
        &format!("\nid: {}\n", new_id),
        &format!("\nsupersedes: {}\nid: {}\n", old_id, new_id),
    );
    assert_ne!(edited, approved);
    std::fs::write(&record, &edited).unwrap();

    // A plan awaiting approval is a status, not a finding (f699dd2d-cb01-4d32-85de-7fd3ddec7165): check
    // prints no line for it, only for the question approve asked and the
    // edit then changed; nothing is asked until approve runs.
    let rows = asked_row_count(&dir);
    let checked = adr(&dir, &["check"], &[], "");
    assert!(
        stdout(&checked).contains("changed since asked); owner runs: adr approve"),
        "{}",
        stdout(&checked)
    );
    assert!(
        !stdout(&checked).contains("plan is changed"),
        "{}",
        stdout(&checked)
    );
    assert_eq!(asked_row_count(&dir), rows);

    approve_record(&dir, rel);
    let checked = adr(&dir, &["check"], &[], "");
    let text = format!("{}{}", stdout(&checked), stderr(&checked));
    assert!(
        !text.contains("plan is changed") && !text.contains("plan is new"),
        "{}",
        text
    );
}

// --- approve leaves the supersedes line of an asked section ---------------

fn split_question(heading: &str, supersedes: Option<&str>) -> String {
    let sup = supersedes
        .map(|s| format!("\nsupersedes: {}\n", s))
        .unwrap_or_default();
    format!(
        "\n### {}\ndepends: decision\n{}\nProblem: the decision at hand.\n\nStandard: s.\n\n- A) Answer A.\n  Why: reasons.\n  Costs: costs.\n- B) Answer B.\n  Why: other reasons.\n  Costs: other costs.\n",
        heading, sup
    )
}

// adr: f19e7914-ad97-4f6b-87dd-9301e53cd068
// adr: f4f667ad-8714-4e65-897b-c7002e423c28
//
// "Does one decision supersede several?": two questions asked together both
// supersede decision O; answering one supersedes O. A later approve of the
// file (here to add a heading) leaves the asked sibling's supersedes line
// alone instead of refusing that O is no longer current.
#[test]
fn approve_leaves_the_supersedes_line_of_an_asked_split_sibling() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");
    let rel = "adrdom/decisions/example.md";
    let record = write_record(
        &dir,
        rel,
        &format!("# Example\n\n{}", split_question("Old one?", None)),
    );
    approve_record(&dir, rel);
    let old_id = extract_ids(&std::fs::read_to_string(&record).unwrap())[0].clone();
    assert!(adr_answer(&dir, &old_id, "A").status.success());

    let mut content = std::fs::read_to_string(&record).unwrap();
    content.push_str(&split_question("New one?", Some(&old_id)));
    content.push_str(&split_question("New two?", Some(&old_id)));
    std::fs::write(&record, &content).unwrap();
    approve_record(&dir, rel);
    let ids: Vec<String> = extract_ids(&std::fs::read_to_string(&record).unwrap())
        .into_iter()
        .filter(|i| i != &old_id)
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(adr_answer(&dir, &ids[0], "A").status.success());

    let mut content = std::fs::read_to_string(&record).unwrap();
    content.push_str(&split_question("Added later?", None));
    std::fs::write(&record, &content).unwrap();
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(
        out.status.success(),
        "approve refused the asked sibling: {}",
        stderr(&out)
    );
}
