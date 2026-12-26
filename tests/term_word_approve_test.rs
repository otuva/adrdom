// The approval of a topic file takes the decision the tool wrote in another
// word: its section, its letter and its place, each decision standing on the
// old one standing on it, and the `replaced:` line that did its work leaves
// the terms file.
mod common;

use common::term_word::*;
use common::*;
use std::path::{Path, PathBuf};

const HELD: &str = "1.4 What is held?";
const THIRD: &str = "1.3 What follows from the choice?";

fn ledger_rows(dir: &Path) -> Vec<Vec<String>> {
    std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv"))
        .unwrap()
        .lines()
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn id_of(path: &Path, heading: &str) -> String {
    let rf = adr::record::load(path).unwrap();
    rf.sections
        .iter()
        .find(|s| s.heading_text == heading)
        .and_then(|s| s.id.clone())
        .unwrap_or_else(|| panic!("no {heading} in {}", path.display()))
}

fn check(dir: &Path) -> std::process::Output {
    adr(dir, &["check"], &[], "")
}

fn said(out: &std::process::Output) -> String {
    format!("{}{}", stdout(out), stderr(out))
}

/// The repository of `setup`, plus a decision of the same file standing on
/// the first under the answer set `=A` (written while the first was asked),
/// and a legacy entry of the other file naming the first by its identifier.
/// The other says "The choice has a consequence." (a decision of the same
/// file standing on the first). With `held_claim`, a file of its own holds a
/// decision of that claim, approved last. All are answered A; everything is committed. Returns the directory, the
/// topic file, the other topic file and the terms file.
fn setup_with_dependants(held_claim: Option<&str>) -> (TestRepo, PathBuf, PathBuf, PathBuf) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", &terms_text("choice, pick", "", ""));
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    let other = write_record(
        &dir,
        "adrdom/decisions/other.md",
        &format!("# Other\n\n{}", question(SECOND, "The verdict is settled.")),
    );
    let out = adr_owner(&dir, &["approve", other.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    for id in extract_ids(&std::fs::read_to_string(&other).unwrap()) {
        assert!(adr_answer(&dir, &id, "A").status.success());
    }
    let third = format!(
        "### {THIRD}\ndepends: {FIRST}=A\n\nProblem: what follows is unclear.\n\nStandard: plain words.\n\n- A) {CONSEQUENCE}\n  Why: reasons.\n  Costs: costs.\n- B) Not so.\n  Why: other reasons.\n  Costs: other costs.\n\n"
    );
    let record = write_record(
        &dir,
        REL,
        &format!(
            "# Example\n\n{}{}",
            question(FIRST, "The choice is final."),
            third
        ),
    );
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    for heading in [FIRST, THIRD] {
        assert!(adr_answer(&dir, &id_of(&record, heading), "A")
            .status
            .success());
    }
    if let Some(claim) = held_claim {
        let held = write_record(
            &dir,
            "adrdom/decisions/held.md",
            &format!("# Held\n\n{}", question(HELD, claim)),
        );
        let out = adr_owner(&dir, &["approve", held.to_str().unwrap()], "");
        assert!(out.status.success(), "{}", stderr(&out));
        assert!(adr_answer(&dir, &id_of(&held, HELD), "A").status.success());
    }
    commit(&dir, "the first and the third");

    // The legacy entry: the answered decision of the other file stands on
    // the first by its identifier. No approval takes such a line any more, so
    // the ledger is given the rows an approval of that day wrote.
    let text = std::fs::read_to_string(&other).unwrap();
    let text = with_depends_line(
        &text,
        SECOND,
        &format!("depends: {}", id_of(&record, FIRST)),
    );
    std::fs::write(&other, text).unwrap();
    let rf = adr::record::load(&other).unwrap();
    let sec = rf
        .sections
        .iter()
        .find(|s| s.heading_text == SECOND)
        .unwrap();
    let id = sec.id.clone().unwrap();
    let at = |n: u32| format!("2099-01-01T00:00:0{n}Z");
    append_ledger_row_at(
        &dir,
        "depends",
        &id,
        &adr::record::section_hash(&rf.lines, sec),
        &adr::record::depends_entries_text(&rf.lines, sec),
        &at(1),
    );
    append_ledger_row_at(
        &dir,
        "approved",
        &id,
        &adr::record::question_hash(&rf, sec),
        "adrdom/decisions/other.md",
        &at(2),
    );
    append_ledger_row_at(
        &dir,
        "approved",
        "-",
        &adr::record::plan_hash(&rf),
        "adrdom/decisions/other.md",
        &at(3),
    );
    commit(&dir, "the legacy entry");
    (dir, record, other, terms)
}

/// The terms file with the line, the plan that writes the decisions and the
/// approval of the entry: what the owner's approval of the topic file comes
/// after.
fn ready(dir: &Path, terms: &Path, line: &str) {
    std::fs::write(terms, terms_text("pick", line, "")).unwrap();
    for rel in [REL, "adrdom/decisions/held.md"] {
        if dir.join(rel).exists() {
            let out = adr(dir, &["plan", rel], &[], "");
            assert!(out.status.success(), "{}", said(&out));
        }
    }
    let out = approve_entry(dir, "decision");
    assert!(out.status.success(), "{}", stderr(&out));
}

fn approve_topic(dir: &Path, path: &Path) -> std::process::Output {
    adr_owner(dir, &["approve", path.to_str().unwrap()], "")
}

const CONSEQUENCE: &str = "The choice has a consequence.";

/// The ledger rows of `event`, each as its columns.
fn rows_of(dir: &Path, event: &str) -> Vec<Vec<String>> {
    ledger_rows(dir)
        .into_iter()
        .filter(|r| r[1] == event)
        .collect()
}

// adr: e109f056-2d70-4922-a848-9109221c8a11
#[test]
fn the_topic_approval_comes_after_the_approval_of_the_entry() {
    let (dir, record, _, terms) = setup_with_dependants(None);
    std::fs::write(&terms, terms_text("pick", "replaced: choice = pick\n", "")).unwrap();
    assert!(adr(&dir, &["plan", REL], &[], "").status.success());
    let before = std::fs::read_to_string(&record).unwrap();
    let out = approve_topic(&dir, &record);
    assert!(!out.status.success(), "{}", said(&out));
    assert!(
        said(&out).contains("owner runs: adr approve adrdom/terms.md decision"),
        "{}",
        said(&out)
    );
    assert_eq!(std::fs::read_to_string(&record).unwrap(), before);
    assert!(rows_of(&dir, "answered").len() == 3);
    assert!(approve_entry(&dir, "decision").status.success());
    let out = approve_topic(&dir, &record);
    assert!(out.status.success(), "{}", said(&out));
}

// adr: e4a046f8-7dbd-4595-8dea-0b69706c0e91
// adr: 11e89c94-826e-4820-883b-b49f1d0bccc2
//
// The topic summary tells the written decision after the same approval: no
// sentence is left naming the old one, and nothing asks for another approval.
#[test]
fn the_approval_turns_the_topic_summary_to_the_written_decision() {
    let (dir, record, _, terms) = setup_with_dependants(None);
    let old = id_of(&record, FIRST);
    let summary = |id: &str| format!("# Example\n\n{FIXTURE_SENTENCE}\ndecisions: {id}\n");
    let text = std::fs::read_to_string(&record).unwrap();
    assert!(text.starts_with(&summary(&old)), "{}", text);
    ready(&dir, &terms, "replaced: choice = pick\n");
    let out = approve_topic(&dir, &record);
    assert!(out.status.success(), "{}", said(&out));
    let new = id_of(&record, "1.1 What is the pick?");
    assert_ne!(new, old);
    let text = std::fs::read_to_string(&record).unwrap();
    assert!(text.starts_with(&summary(&new)), "{}", text);
    let shown = stdout(&adr(&dir, &["show", REL], &[], ""));
    assert!(shown.starts_with("[approved] "), "{}", shown);
    let out = check(&dir);
    assert!(out.status.success(), "{}", said(&out));
    assert!(!said(&out).contains("topic summary"), "{}", said(&out));
}

// adr: e4a046f8-7dbd-4595-8dea-0b69706c0e91
// adr: 2381d759-f85f-484e-9031-fadbe6ea045a
// adr: 0ccc4bce-6254-46cf-9880-1a61973bccf0
#[test]
fn the_approval_takes_the_written_decision_in_the_place_of_the_old_one() {
    let (dir, record, other, terms) = setup_with_dependants(None);
    let first = id_of(&record, FIRST);
    let third = id_of(&record, THIRD);
    let settled = id_of(&other, SECOND);
    write_test_comment(&dir, &first);
    ready(&dir, &terms, "replaced: choice = pick\n");
    let other_before = std::fs::read_to_string(&other).unwrap();
    let out = approve_topic(&dir, &record);
    assert!(out.status.success(), "{}", said(&out));

    // S is current with the letter of O, O is superseded and its section is
    // gone, and S stands where O stood.
    let rf = adr::record::load(&record).unwrap();
    let headings: Vec<&str> = rf
        .sections
        .iter()
        .map(|s| s.heading_text.as_str())
        .collect();
    assert_eq!(
        headings,
        ["1.1 What is the pick?", "1.3 What follows from the pick?"]
    );
    let new_first = rf.sections[0].id.clone().unwrap();
    let new_third = rf.sections[1].id.clone().unwrap();
    assert_eq!(rf.sections[0].supersedes, vec![first.clone()]);
    assert!(!std::fs::read_to_string(&record)
        .unwrap()
        .contains(&format!("id: {first}")));
    let answered = rows_of(&dir, "answered");
    let row = |id: &str| answered.iter().rfind(|r| r[2] == id).unwrap().clone();
    assert_eq!(row(&new_first)[4], "A");
    assert_eq!(row(&new_third)[4], "A");
    let superseded = rows_of(&dir, "superseded");
    assert!(superseded
        .iter()
        .any(|r| r[2] == first && r[4] == new_first));
    assert!(superseded
        .iter()
        .any(|r| r[2] == third && r[4] == new_third));
    // No asked row for either: the owner read and answered the old ones.
    let asked = rows_of(&dir, "asked");
    assert!(!asked.iter().any(|r| r[2] == new_first || r[2] == new_third));
    // The rows of the take share one time with the approval's.
    let time = &row(&new_first)[0];
    assert!(superseded.iter().any(|r| r[2] == first && &r[0] == time));
    assert!(rows_of(&dir, "approved")
        .iter()
        .any(|r| r[2] == "-" && r[4] == REL && &r[0] == time));

    // The decision of the file that stood on O stands on S, its answer set
    // kept, and the ledger holds the line.
    assert_eq!(rf.sections[1].depends.len(), 1);
    let line = adr::record::depends_entries_text(&rf.lines, &rf.sections[1]);
    assert_eq!(line, format!("{new_first}=A"));
    assert!(rows_of(&dir, "depends")
        .iter()
        .any(|r| r[2] == new_third && r[4] == line));

    // The legacy entry of the other file is turned too, has its depends row
    // and still reads approved, with nothing for the owner to approve.
    let turned = std::fs::read_to_string(&other).unwrap();
    assert_eq!(turned, other_before.replace(&first, &new_first));
    assert!(rows_of(&dir, "depends")
        .iter()
        .any(|r| r[2] == settled && r[4] == new_first));
    let shown = said(&adr(&dir, &["show", "adrdom/decisions/other.md"], &[], ""));
    assert!(shown.contains("[approved] Other"), "{}", shown);
    let shown = said(&adr(&dir, &["show", REL], &[], ""));
    assert!(shown.contains("[approved] Example"), "{}", shown);
    // An edit of the turned line beyond the tool's reads as a change again.
    std::fs::write(&other, turned.replace(&new_first, &third)).unwrap();
    let shown = said(&adr(&dir, &["show", "adrdom/decisions/other.md"], &[], ""));
    assert!(shown.contains("[changed] Other"), "{}", shown);
    std::fs::write(&other, &turned).unwrap();
    assert!(out.status.success());
    assert!(
        stdout(&out).contains("written: adrdom/decisions/other.md"),
        "{}",
        said(&out)
    );

    // check passes; the test tied to O is reported for a new tie, and S is
    // reported untested (2381d759 A: a finding, no failure).
    let out = check(&dir);
    let text = said(&out);
    assert!(out.status.success(), "{}", text);
    assert!(
        text.contains("1 test tied to a decision that is not current; adr show --all"),
        "{}",
        text
    );
    assert!(
        text.contains("answered decisions no tracked file holds the tie of; adr show --all"),
        "{}",
        text
    );
    let listed = said(&adr(&dir, &["show", "--all"], &[], ""));
    assert!(
        listed.contains(&format!("{first} \"1.1 What is the choice?\""))
            && listed.contains("tied to a test and not a current decision"),
        "{}",
        listed
    );
    assert!(
        listed.contains(&format!("agent builds {new_first}")),
        "{}",
        listed
    );
}

// adr: 11be073c-ce91-44d8-833a-ef0b5e0b1672
#[test]
fn an_answer_row_with_no_asked_row_passes_only_beside_the_row_that_supersedes() {
    let (dir, record, _, terms) = setup_with_dependants(None);
    ready(&dir, &terms, "replaced: choice = pick\n");
    assert!(approve_topic(&dir, &record).status.success());
    // The approval's own answered rows have no asked row, and check passes.
    let out = check(&dir);
    assert!(out.status.success(), "{}", said(&out));
    // An answered row with no asked row and no superseded row of its time
    // fails; so does one beside a superseded row whose decision was
    // answered with another letter; one beside a superseded row of a
    // decision answered with its letter passes.
    let ghost = "99999999-9999-4999-8999-999999999999";
    let unmatched = format!("answered row for {ghost} matches no asked row");
    let old = id_of(&dir.join("adrdom/decisions/other.md"), SECOND);
    let time = "2099-02-01T00:00:00Z";
    append_ledger_row_at(&dir, "answered", ghost, "0123", "B", time);
    let text = said(&check(&dir));
    assert!(text.contains(&unmatched), "{}", text);
    append_ledger_row_at(&dir, "superseded", &old, "-", ghost, time);
    let text = said(&check(&dir));
    assert!(text.contains(&unmatched), "{}", text);
    let path = dir.join("adrdom/state/ledger.tsv");
    let rows = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, rows.replace("\t0123\tB\t", "\t0123\tA\t")).unwrap();
    let text = said(&check(&dir));
    assert!(!text.contains(&unmatched), "{}", text);
}

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
#[test]
fn the_approval_takes_out_the_line_that_reaches_nothing_any_more() {
    let (dir, record, _, terms) = setup_with_dependants(None);
    ready(&dir, &terms, "replaced: choice = pick\n");
    let terms_rows = rows_of(&dir, "terms").len();
    let out = approve_topic(&dir, &record);
    assert!(out.status.success(), "{}", said(&out));
    assert_eq!(
        std::fs::read_to_string(&terms).unwrap(),
        terms_text("pick", "", "")
    );
    // The entry and the file hold new rows, at the time of the approval.
    let latest = |event: &str| rows_of(&dir, event).pop().unwrap();
    let time = latest("answered")[0].clone();
    assert_eq!(rows_of(&dir, "terms").len(), terms_rows + 1);
    assert_eq!(latest("terms")[0], time);
    assert_eq!(latest("term")[0], time);
    assert_eq!(latest("term")[4], "decision");
    let out = check(&dir);
    assert!(out.status.success(), "{}", said(&out));
}

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
#[test]
fn a_line_that_still_reaches_a_decision_stays() {
    let (dir, record, _, terms) =
        setup_with_dependants(Some("The choice is held [word:inconsistent]."));
    // The line puts in a word of another term: the decisions of the first
    // file pass, the one of `held.md` is read and not passed, and stays.
    ready(&dir, &terms, "replaced: choice = verdict\n");
    let out = approve_topic(&dir, &record);
    assert!(out.status.success(), "{}", said(&out));
    let rf = adr::record::load(&record).unwrap();
    let headings: Vec<&str> = rf
        .sections
        .iter()
        .map(|s| s.heading_text.as_str())
        .collect();
    assert_eq!(
        headings,
        [
            "1.1 What is the verdict?",
            "1.3 What follows from the verdict?"
        ]
    );
    let held = adr::record::load(&dir.join("adrdom/decisions/held.md")).unwrap();
    assert_eq!(held.sections[0].heading_text, HELD);
    assert!(std::fs::read_to_string(&terms)
        .unwrap()
        .contains("replaced: choice = verdict"));
    let out = check(&dir);
    assert!(out.status.success(), "{}", said(&out));
}

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
#[test]
fn an_answer_that_supersedes_the_last_decision_a_line_reaches_takes_the_line_out() {
    let (dir, record, _, terms) = setup_with_dependants(None);
    // One question replaces the decisions the line reaches and the
    // decisions standing on them; the entry does not wait for decisions a
    // question not yet answered supersedes.
    let mut text = std::fs::read_to_string(&record).unwrap();
    text.push_str(&format!(
        "### 1.4 What is the pick?\ndepends: decision\nsupersedes: {FIRST}, {THIRD}, {SECOND}\n\nProblem: the claim is unclear.\n\nStandard: plain words.\n\n- A) The pick is final.\n  Why: reasons.\n  Costs: costs.\n- B) Not so.\n  Why: other reasons.\n  Costs: other costs.\n\n"
    ));
    std::fs::write(&record, text).unwrap();
    std::fs::write(&terms, terms_text("pick", "replaced: choice = pick\n", "")).unwrap();
    assert!(adr(&dir, &["plan", REL], &[], "").status.success());
    assert!(approve_entry(&dir, "decision").status.success());
    let out = approve_topic(&dir, &record);
    assert!(out.status.success(), "{}", said(&out));
    let line = "replaced: choice = pick";
    // Asked and not answered: the decisions still stand, the line stays.
    assert!(std::fs::read_to_string(&terms).unwrap().contains(line));
    let terms_rows = rows_of(&dir, "terms").len();
    let out = adr_answer(&dir, &id_of(&record, "1.4 What is the pick?"), "A");
    assert!(out.status.success(), "{}", said(&out));
    assert!(!std::fs::read_to_string(&terms).unwrap().contains(line));
    assert_eq!(rows_of(&dir, "terms").len(), terms_rows + 1);
    let time = rows_of(&dir, "answered").pop().unwrap()[0].clone();
    assert_eq!(rows_of(&dir, "terms").pop().unwrap()[0], time);
    assert_eq!(rows_of(&dir, "term").pop().unwrap()[0], time);
    let out = check(&dir);
    assert!(out.status.success(), "{}", said(&out));
}

// adr: 323021f1-3545-48a0-b20d-0bdf90048cb6
//
// A decision the tool wrote in another word prints with its Why and Costs
// where `adr show` prints what the owner approves: what binds is said there,
// once, though the topic summary did not change.
#[test]
fn a_bare_show_says_what_binds_in_a_written_decision() {
    let (dir, _, terms) = setup("The choice is final.");
    ready(&dir, &terms, "replaced: choice = pick\n");
    let binds = "the decision is the option the owner picked; the rest explains it";
    for args in [vec!["show", "--all"], vec!["show", REL]] {
        let shown = stdout(&adr(&dir, &args, &[], ""));
        assert!(shown.contains("Why: reasons."), "{:?}: {}", args, shown);
        assert_eq!(shown.matches(binds).count(), 1, "{:?}: {}", args, shown);
    }
}

// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
#[test]
fn show_prints_the_written_decision_against_the_old_one_with_the_readers_word() {
    let (dir, _, terms) = setup("The choice is final [word:inconsistent].");
    ready(&dir, &terms, "replaced: choice = pick\n");
    let shown = stdout(&adr(&dir, &["show", REL], &[], ""));
    // One group for the written decision: the lines of the old one against
    // its own, the old heading and sentence out and the new in, and the
    // word the reader gave it on a neighbour.
    assert!(shown.contains("\"1.1 What is the pick?\""), "{}", shown);
    assert!(
        shown.contains("  - ### 1.1 What is the choice?"),
        "{}",
        shown
    );
    assert!(shown.contains("  + ### 1.1 What is the pick?"), "{}", shown);
    assert!(
        shown.contains("  - - A) The choice is final [word:inconsistent]."),
        "{}",
        shown
    );
    assert!(
        shown.contains("  + - A) The pick is final [word:inconsistent]."),
        "{}",
        shown
    );
    assert!(shown.contains("[inconsistent]"), "{}", shown);
    // Not shown as a question new to the file.
    assert!(
        !shown.contains("+ 1.1") && !shown.lines().any(|l| l.starts_with("+ ")),
        "{}",
        shown
    );
}

// adr: e4a046f8-7dbd-4595-8dea-0b69706c0e91
#[test]
fn an_open_section_of_another_file_naming_the_old_decision_is_left_as_written() {
    let (dir, record, other, terms) = setup_with_dependants(None);
    let first = id_of(&record, FIRST);
    let settled = id_of(&other, SECOND);
    // A section of the other file no approval has asked, standing on the
    // first by its identifier.
    let mut text = std::fs::read_to_string(&other).unwrap();
    text.push_str(&format!(
        "\n### Does the draft follow?\ndepends: {first}\n\nProblem: p.\n\nStandard: s.\n\n- A) Yes.\n  Why: w.\n  Costs: c.\n- B) No.\n  Why: w.\n  Costs: c.\n"
    ));
    std::fs::write(&other, &text).unwrap();
    write_test_comment(&dir, &first);
    ready(&dir, &terms, "replaced: choice = pick\n");
    let out = approve_topic(&dir, &record);
    assert!(out.status.success(), "{}", said(&out));
    let new_first = adr::record::load(&record).unwrap().sections[0]
        .id
        .clone()
        .unwrap();
    let after = std::fs::read_to_string(&other).unwrap();
    let rf = adr::record::load(&other).unwrap();
    let line_of = |heading: &str| {
        let sec = rf
            .sections
            .iter()
            .find(|s| s.heading_text == heading)
            .unwrap();
        adr::record::depends_entries_text(&rf.lines, sec)
    };
    assert_eq!(line_of(SECOND), new_first, "{after}");
    assert_eq!(line_of("Does the draft follow?"), first, "{after}");
    assert!(!rows_of(&dir, "depends")
        .iter()
        .any(|r| r[2] != settled && r[4] == new_first && r[2] != id_of(&record, THIRD)));
}

// adr: e4a046f8-7dbd-4595-8dea-0b69706c0e91
// adr: dad5273c-afe2-4ab1-a451-e2a5d4d9a26d
//
// The approval turns the depends line of a closed section of another file
// and writes its `depends` row from the text as it stands: a section whose
// text was edited is not taken in; the approval is refused with the finding
// check prints, and nothing is written.
#[test]
fn the_approval_is_refused_while_a_closed_section_it_turns_has_an_edited_text() {
    let (dir, record, other, terms) = setup_with_dependants(None);
    write_test_comment(&dir, &id_of(&record, FIRST));
    ready(&dir, &terms, "replaced: choice = pick\n");
    let text = std::fs::read_to_string(&other).unwrap();
    let edited = text.replace(
        "Problem: the claim is unclear.",
        "Problem: the claim is edited.",
    );
    assert_ne!(edited, text);
    std::fs::write(&other, &edited).unwrap();
    let files_before = std::fs::read_to_string(&record).unwrap();
    let ledger_before = ledger_rows(&dir);

    let out = approve_topic(&dir, &record);
    assert!(!out.status.success(), "{}", said(&out));
    assert!(
        said(&out).contains("text changed since being answered"),
        "{}",
        said(&out)
    );
    assert_eq!(std::fs::read_to_string(&other).unwrap(), edited);
    assert_eq!(std::fs::read_to_string(&record).unwrap(), files_before);
    assert_eq!(ledger_rows(&dir), ledger_before);
}

/// A section the tool wrote beside a decision that a question not yet
/// answered supersedes is not what the tool writes (the rule of the tool
/// that writes nothing of a decision a question supersedes): the topic
/// approval refuses on it, the agent removes it, and the answer of the
/// question then supersedes the decision once and takes out the spent line.
// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
// adr: e4a046f8-7dbd-4595-8dea-0b69706c0e91
#[test]
fn a_written_section_beside_a_decision_an_open_question_supersedes_is_refused() {
    let (dir, record, terms) = setup("The choice is final.");
    let first = id_of(&record, FIRST);
    std::fs::write(&terms, terms_text("pick", "replaced: choice = pick\n", "")).unwrap();
    assert!(adr(&dir, &["plan", REL], &[], "").status.success());
    assert_eq!(written(&dir).len(), 1);
    let qh = "1.9 What is an unrelated decision?";
    let mut t = std::fs::read_to_string(&record).unwrap();
    t.push_str(&format!(
        "\n### {qh}\ndepends: decision\nsupersedes: {first}\n\nProblem: p.\n\nStandard: s.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n"
    ));
    std::fs::write(&record, &t).unwrap();
    assert!(adr(&dir, &["plan", REL], &[], "").status.success());
    // The approval of the entry and of the topic file both refuse, the
    // move being the agent's: remove the section, then run plan.
    for out in [
        approve_entry(&dir, "decision"),
        approve_topic(&dir, &record),
    ] {
        assert!(!out.status.success(), "{}", said(&out));
        assert!(
            said(&out).contains(
                "agent removes the section, then runs: adr plan adrdom/decisions/example.md"
            ),
            "{}",
            said(&out)
        );
    }

    // The agent removes the section the tool wrote; plan writes nothing.
    let rf = adr::record::load(&record).unwrap();
    let (_, s) = written(&dir).remove(0);
    let text = rf.lines[..s.start]
        .iter()
        .chain(&rf.lines[s.end..])
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&record, text + "\n").unwrap();
    assert!(adr(&dir, &["plan", REL], &[], "").status.success());
    assert!(written(&dir).is_empty());
    let out = approve_entry(&dir, "decision");
    assert!(out.status.success(), "{}", said(&out));
    let out = approve_topic(&dir, &record);
    assert!(out.status.success(), "{}", said(&out));
    let q = id_of(&record, qh);
    assert!(rows_of(&dir, "superseded").is_empty());

    // The answer supersedes the old decision once; the line is spent.
    assert!(adr_answer(&dir, &q, "A").status.success());
    let superseded = rows_of(&dir, "superseded");
    assert_eq!(superseded.iter().filter(|r| r[2] == first).count(), 1);
    assert!(superseded.iter().any(|r| r[2] == first && r[4] == q));
    assert!(written(&dir).is_empty());
    assert!(!std::fs::read_to_string(&terms)
        .unwrap()
        .contains("replaced:"));
    let out = check(&dir);
    assert!(out.status.success(), "{}", said(&out));
}
