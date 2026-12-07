// The depends line of an answered or refused question: the one part of its
// text an answer leaves free to change, changed only by an approval of its
// topic file, and held in the ledger as a `depends` row at the answer and at
// each approval that changes it. End to end through the binary; the answers
// are committed before each edit, since HEAD holds the answered text an
// edit is compared with.
mod common;

use common::*;
use std::path::Path;

const REL: &str = "adrdom/decisions/topic-a.md";
const T: &str = "Is T a thing?";
const M: &str = "Is M a thing?";
const D: &str = "Is D on T?";
const TERM_DECISION: &str = "99999990-9999-9999-9999-999999999999";
const TERM_OTHER: &str = "99999991-9999-9999-9999-999999999999";

fn body(n: &str) -> String {
    format!(
        "Problem: p{n}.\n\nStandard: s{n}.\n\n- A) x, a decision.\n  Why: w.\n  Costs: c.\n- B) y, a decision.\n  Why: w.\n  Costs: c.\n",
        n = n
    )
}

fn section(heading: &str, depends: &str, n: &str) -> String {
    format!("\n### {}\ndepends: {}\n\n{}", heading, depends, body(n))
}

/// An installed repository with the terms `decision` and `other` approved.
fn setup() -> common::TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["decision", "other"]);
    dir
}

/// `REL` holding T and M on terms and D on T under the set A, approved: the
/// three questions asked, none answered. Returns their ids, T, M, D.
fn approved_tmd(dir: &Path) -> (String, String, String) {
    let content = format!(
        "# Topic A\n{}{}{}",
        section(T, "decision", "1"),
        section(M, "other", "2"),
        section(D, &format!("{}=A", T), "3"),
    );
    write_record(dir, REL, &content);
    approve_record(dir, REL);
    let ids = extract_ids(&read(dir));
    assert_eq!(ids.len(), 3, "{}", read(dir));
    (ids[0].clone(), ids[1].clone(), ids[2].clone())
}

/// `approved_tmd` with every question answered A, each decision named by a
/// test comment, and the whole committed.
fn answered_tmd(dir: &Path) -> (String, String, String) {
    let (t, m, d) = approved_tmd(dir);
    for id in [&t, &m, &d] {
        answer(dir, id, "A");
        write_test_comment(dir, id);
    }
    commit(dir, "answer");
    (t, m, d)
}

fn answer(dir: &Path, id: &str, letter: &str) -> std::process::Output {
    let o = adr_answer(dir, id, letter);
    assert!(
        o.status.success(),
        "answer {} failed: {}",
        letter,
        stderr(&o)
    );
    o
}

fn read(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(REL)).unwrap()
}

fn ledger_text(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap()
}

/// Every ledger row, each split into its six fields: time, event, id, hash,
/// detail, version.
fn all_rows(dir: &Path) -> Vec<Vec<String>> {
    ledger_text(dir)
        .lines()
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

/// The `depends` rows of `id`, in ledger order.
fn depends_rows(dir: &Path, id: &str) -> Vec<Vec<String>> {
    all_rows(dir)
        .into_iter()
        .filter(|r| r[1] == "depends" && r[2] == id)
        .collect()
}

fn count_event(dir: &Path, event: &str) -> usize {
    all_rows(dir).iter().filter(|r| r[1] == event).count()
}

fn commit(dir: &Path, message: &str) {
    run_git(dir, &["add", "-A"]);
    let out = run_git(dir, &["commit", "-q", "-m", message]);
    assert!(
        out.status.success(),
        "commit failed: {}{}",
        stdout(&out),
        stderr(&out)
    );
}

fn both(out: &std::process::Output) -> String {
    format!("{}{}", stdout(out), stderr(out))
}

fn approve(dir: &Path) -> std::process::Output {
    let path = dir.join(REL);
    adr_owner(dir, &["approve", path.to_str().unwrap()], "")
}

fn check(dir: &Path) -> std::process::Output {
    adr(dir, &["check"], &[], "")
}

fn assert_check_passes(dir: &Path) {
    let out = check(dir);
    assert!(out.status.success(), "check should pass: {}", both(&out));
    let said = both(&out);
    assert!(!said.contains("depends line changed"), "{}", said);
    assert!(!said.contains("text changed since"), "{}", said);
}

/// The entries of the depends line of `heading` in `content`, as written
/// after `depends: `.
fn depends_of(content: &str, heading: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == format!("### {}", heading))
        .unwrap_or_else(|| panic!("no heading {:?} in:\n{}", heading, content));
    lines[at + 1..]
        .iter()
        .take_while(|l| !l.starts_with("### "))
        .find_map(|l| l.strip_prefix("depends: "))
        .unwrap_or_else(|| panic!("no depends line under {:?}", heading))
        .trim_end()
        .to_string()
}

/// `content` with the depends line of `heading` set to `depends: <entries>`.
fn with_depends(content: &str, heading: &str, entries: &str) -> String {
    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
    let at = lines
        .iter()
        .position(|l| *l == format!("### {}", heading))
        .unwrap();
    let dep = (at + 1..lines.len())
        .find(|&j| lines[j].starts_with("depends: "))
        .unwrap();
    lines[dep] = format!("depends: {}", entries);
    lines.join("\n") + "\n"
}

/// Writes the depends line of `heading` in `REL` as `entries`.
fn move_line(dir: &Path, heading: &str, entries: &str) {
    let edited = with_depends(&read(dir), heading, entries);
    std::fs::write(dir.join(REL), edited).unwrap();
}

/// The `depends` row that follows the `closing` row (`answered` or
/// `refused`) of `id`: same time, id and hash, its detail the line as the
/// file holds it.
fn assert_row_beside(dir: &Path, id: &str, closing: &str, heading: &str) {
    let rows = all_rows(dir);
    let at = rows
        .iter()
        .rposition(|r| r[1] == closing && r[2] == id)
        .unwrap_or_else(|| panic!("no {} row for {}", closing, id));
    let next = rows
        .get(at + 1)
        .unwrap_or_else(|| panic!("no row after the {} row", closing));
    assert_eq!(next[1], "depends", "the row after {}: {:?}", closing, next);
    assert_eq!(next[0], rows[at][0], "same time");
    assert_eq!(next[2], id, "same id");
    assert_eq!(next[3], rows[at][3], "same hash");
    assert_eq!(
        next[4],
        depends_of(&read(dir), heading),
        "the line as written"
    );
    assert_eq!(
        depends_rows(dir, id).len(),
        1,
        "one depends row at the answer"
    );
}

// adr: 68982893-6a13-42f7-aac2-c038a1caec30
//
// An answer writes a `depends` row beside its `answered` row: same time, id
// and hash, the line as written with its ids and answer sets, and prints a
// `depends:` line. The approval that asked it wrote none.
#[test]
fn answer_writes_a_depends_row_beside_its_answered_row() {
    let dir = setup();
    let (t, m, d) = approved_tmd(&dir);
    assert_eq!(
        count_event(&dir, "depends"),
        0,
        "an approval of asked questions writes none"
    );

    let out = answer(&dir, &t, "A");
    assert!(
        stdout(&out).contains(&format!("depends: \"{}\" on decision", T)),
        "{}",
        stdout(&out)
    );
    assert_row_beside(&dir, &t, "answered", T);
    assert_eq!(depends_rows(&dir, &t)[0][4], TERM_DECISION);

    answer(&dir, &m, "A");
    let out = answer(&dir, &d, "A");
    assert!(
        stdout(&out).contains(&format!("depends: \"{}\" on {}=A\n", D, T)),
        "{}",
        stdout(&out)
    );
    assert_row_beside(&dir, &d, "answered", D);
    assert_eq!(
        depends_rows(&dir, &d)[0][4],
        format!("{}=A", t),
        "id with its set"
    );
}

// adr: 68982893-6a13-42f7-aac2-c038a1caec30
//
// A refusal writes a `depends` row beside its `refused` row, as an answer
// does beside its `answered` row.
#[test]
fn refusal_writes_a_depends_row_beside_its_refused_row() {
    let dir = setup();
    let (t, m, d) = approved_tmd(&dir);
    answer(&dir, &t, "A");
    answer(&dir, &m, "A");
    let out = answer(&dir, &d, "refuse");
    assert!(
        stdout(&out).contains(&format!("refused: \"{}\"", D)),
        "{}",
        stdout(&out)
    );
    assert!(
        stdout(&out).contains(&format!("depends: \"{}\" on {}=A\n", D, T)),
        "{}",
        stdout(&out)
    );
    assert_row_beside(&dir, &d, "refused", D);
    assert_eq!(depends_rows(&dir, &d)[0][4], format!("{}=A", t));
}

// adr: 68982893-6a13-42f7-aac2-c038a1caec30
// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
//
// Two approved moves of an answered question's line leave three `depends`
// rows for it, in time order: the line at the answer, then each line an
// approval took. A heading written on the line is held as its id.
#[test]
fn two_moves_leave_three_depends_rows_in_time_order() {
    let dir = setup();
    let (t, m, d) = answered_tmd(&dir);

    move_line(&dir, D, M);
    let out = approve(&dir);
    assert!(
        out.status.success(),
        "approve should take it: {}",
        stderr(&out)
    );
    assert!(
        stdout(&out).contains(&format!("depends: \"{}\" on {}\n", D, M)),
        "{}",
        stdout(&out)
    );
    assert_eq!(
        depends_of(&read(&dir), D),
        m,
        "approve writes the heading as its id"
    );
    commit(&dir, "move D onto M");

    move_line(&dir, D, "other");
    let out = approve(&dir);
    assert!(
        out.status.success(),
        "approve should take it: {}",
        stderr(&out)
    );
    commit(&dir, "move D onto other");

    let rows = depends_rows(&dir, &d);
    let details: Vec<&str> = rows.iter().map(|r| r[4].as_str()).collect();
    assert_eq!(
        details,
        vec![format!("{}=A", t).as_str(), m.as_str(), TERM_OTHER],
        "the three lines, oldest first"
    );
    let times: Vec<&str> = rows.iter().map(|r| r[0].as_str()).collect();
    let mut sorted = times.clone();
    sorted.sort();
    assert_eq!(times, sorted, "the rows are in time order");
    // Every row but the first holds a hash no `answered` row holds: the
    // text as the approval took it.
    let answered_hash = all_rows(&dir)
        .into_iter()
        .find(|r| r[1] == "answered" && r[2] == d)
        .unwrap()[3]
        .clone();
    assert_eq!(rows[0][3], answered_hash);
    assert_ne!(rows[1][3], answered_hash);
    assert_ne!(rows[2][3], rows[1][3]);
    // The answer stands: one `answered` row, the letter in the file.
    assert_eq!(
        all_rows(&dir)
            .iter()
            .filter(|r| r[1] == "answered" && r[2] == d)
            .count(),
        1
    );
    assert!(read(&dir).contains("**Answer:** A"));
    assert_check_passes(&dir);
}

// adr: 68982893-6a13-42f7-aac2-c038a1caec30
// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
//
// An answer written before the ledger held depends lines (its `depends` row
// absent) passes check as it stands, and its line still moves through
// approve: HEAD's copy hashes to its `answered` row. Nothing is backfilled.
#[test]
fn an_answer_with_no_depends_row_passes_check_and_its_line_still_moves() {
    let dir = setup();
    let (t, m, d) = approved_tmd(&dir);
    for id in [&t, &m, &d] {
        answer(&dir, id, "A");
        write_test_comment(&dir, id);
    }
    // The answer as written before this build: no `depends` row of D.
    let kept: String = ledger_text(&dir)
        .lines()
        .filter(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            !(f[1] == "depends" && f[2] == d)
        })
        .map(|l| format!("{}\n", l))
        .collect();
    std::fs::write(dir.join("adrdom/state/ledger.tsv"), kept).unwrap();
    assert!(depends_rows(&dir, &d).is_empty());
    commit(&dir, "answer, old form");
    assert_check_passes(&dir);
    assert!(
        depends_rows(&dir, &d).is_empty(),
        "check writes no depends row"
    );

    move_line(&dir, D, &m);
    let chk = check(&dir);
    assert!(!chk.status.success(), "check fails the moved line");
    assert!(
        both(&chk).contains("depends line changed since its approval"),
        "{}",
        both(&chk)
    );
    assert!(!both(&chk).contains("text changed since"), "{}", both(&chk));
    let out = approve(&dir);
    assert!(
        out.status.success(),
        "approve should take it: {}",
        stderr(&out)
    );
    let rows = depends_rows(&dir, &d);
    assert_eq!(rows.len(), 1, "one depends row, nothing backfilled");
    assert_eq!(rows[0][4], m);
    assert_check_passes(&dir);
}

const GATE_REL: &str = "adrdom/decisions/gate.md";
const GATE_HEADING: &str = "Does the widget gate open?";
const ID_LINE_REFUSAL: &str =
    "(answered A) is missing from every topic file; agent restores the section";

/// An installed repository with the terms `widget` and `other` and the
/// approved blame file `x`, and `GATE_REL` holding one question on `widget`
/// with a blame line, answered A, its decision named by a test comment, all
/// committed. Returns the repository and the question's id.
fn answered_gate() -> (common::TestRepo, String) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["widget", "other"]);
    approved_blame_file(
        &dir,
        "x",
        "docs/x.md",
        "one\ntwo\nthree\n",
        "1-2\tdecision\n3-3\tdetail\n",
    );
    let path = write_record(&dir, GATE_REL, &gate_topic(GATE_HEADING, "blame: x 1-2\n"));
    approve_record(&dir, GATE_REL);
    let ids = extract_ids(&std::fs::read_to_string(&path).unwrap());
    assert_eq!(ids.len(), 1);
    let id = ids[0].clone();
    let o = adr_answer(&dir, &id, "A");
    assert!(o.status.success(), "answer failed: {}", stderr(&o));
    write_test_comment(&dir, &id);
    commit(&dir, "answer");
    (dir, id)
}

// adr: 9d443eeb-dcb9-4f67-b975-ebc70a48d187
//
// An answer leaves the depends line alone free: an edit of the heading, a
// body line, an option, the supersedes line, the blame line or the id line
// of an answered question fails check as a changed text, never as a changed
// depends line, and approve refuses it, writing nothing; so does a change of
// the depends line made together with a change of the body.
#[test]
fn an_answered_question_edited_past_its_depends_line_is_refused() {
    let (dir, id) = answered_gate();
    let path = dir.join(GATE_REL);
    let answered = std::fs::read_to_string(&path).unwrap();
    assert!(answered.contains("blame: "), "{}", answered);
    let blame_line = answered
        .lines()
        .find(|l| l.starts_with("blame: "))
        .unwrap()
        .to_string();
    let depends_line = format!("depends: {}", TERM_DECISION);
    assert!(answered.contains(&depends_line), "{}", answered);

    // Each edit, with what check and approve say of it: a changed text,
    // but for the id line, whose answered id the file no longer holds.
    const CHANGED: &str = "text changed since being answered";
    const MISSING: &str =
        "(answered A) is missing from every topic file; agent restores the section";
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "heading",
            answered.replacen("gate open?", "gate shut?", 1),
            CHANGED,
            CHANGED,
        ),
        (
            "body line",
            answered.replacen(
                "Problem: the widget breaks.",
                "Problem: the widget bends.",
                1,
            ),
            CHANGED,
            CHANGED,
        ),
        (
            "option",
            answered.replacen("- B) No.", "- B) Never.", 1),
            CHANGED,
            CHANGED,
        ),
        (
            "supersedes line",
            answered.replacen(
                &format!("{}\n", depends_line),
                &format!(
                    "{}\nsupersedes: 12345678-1234-1234-1234-123456789abc\n",
                    depends_line
                ),
                1,
            ),
            CHANGED,
            CHANGED,
        ),
        (
            "blame line",
            answered.replacen(&blame_line, &blame_line.replace(" 1-2", " 1-1"), 1),
            CHANGED,
            CHANGED,
        ),
        (
            "id line",
            answered.replacen(
                &format!("id: {}", id),
                "id: 12345678-1234-1234-1234-123456789abc",
                1,
            ),
            MISSING,
            ID_LINE_REFUSAL,
        ),
        (
            "depends line and body",
            answered
                .replacen(&depends_line, &format!("depends: {}", TERM_OTHER), 1)
                .replacen(
                    "Problem: the widget breaks.",
                    "Problem: the widget bends.",
                    1,
                ),
            CHANGED,
            CHANGED,
        ),
    ];
    for (what, edited, check_says, approve_says) in cases {
        assert_ne!(
            edited, answered,
            "fixture: the {} edit changes nothing",
            what
        );
        std::fs::write(&path, &edited).unwrap();
        let ledger_before = ledger_text(&dir);

        let chk = check(&dir);
        let said = both(&chk);
        assert!(
            !chk.status.success(),
            "{}: check should fail: {}",
            what,
            said
        );
        assert!(said.contains(check_says), "{}: check: {}", what, said);
        assert!(
            !said.contains("depends line changed since its approval"),
            "{}: not a changed depends line: {}",
            what,
            said
        );

        let out = approve_unplanned(&dir, &path);
        assert!(
            !out.status.success(),
            "{}: approve should refuse: {}",
            what,
            stdout(&out)
        );
        assert!(
            stderr(&out).contains(approve_says),
            "{}: approve: {}",
            what,
            stderr(&out)
        );
        assert_eq!(
            ledger_text(&dir),
            ledger_before,
            "{}: no row on refusal",
            what
        );
        assert_eq!(depends_rows(&dir, &id).len(), 1, "{}: no depends row", what);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            edited,
            "{}: nothing written on refusal",
            what
        );
        std::fs::write(&path, &answered).unwrap();
    }
    assert_check_passes(&dir);
}

// adr: 9d443eeb-dcb9-4f67-b975-ebc70a48d187
// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
// adr: 68982893-6a13-42f7-aac2-c038a1caec30
//
// A refused question's depends line moves through approve as an answered
// one's does: check fails it as a changed line, approve takes it and writes
// its `depends` row, and the refusal stands.
#[test]
fn a_refused_questions_line_moves_through_approve() {
    let dir = setup();
    let (t, m, d) = approved_tmd(&dir);
    for id in [&t, &m] {
        answer(&dir, id, "A");
        write_test_comment(&dir, id);
    }
    answer(&dir, &d, "refuse");
    commit(&dir, "answer and refuse");
    assert_check_passes(&dir);

    move_line(&dir, D, &m);
    let chk = check(&dir);
    assert!(!chk.status.success(), "check fails the moved line");
    let said = both(&chk);
    assert!(
        said.contains("depends line changed since its approval"),
        "{}",
        said
    );
    assert!(
        !said.contains("text changed since being refused"),
        "{}",
        said
    );

    let out = approve(&dir);
    assert!(
        out.status.success(),
        "approve should take it: {}",
        stderr(&out)
    );
    let rows = depends_rows(&dir, &d);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][4], format!("{}=A", t));
    assert_eq!(rows[1][4], m);
    assert!(read(&dir).contains("**Answer:** refused"));
    assert_eq!(
        all_rows(&dir)
            .iter()
            .filter(|r| r[2] == d && r[1] == "refused")
            .count(),
        1,
        "the refusal stands"
    );
    assert_check_passes(&dir);
    commit(&dir, "move the refused line");
}

// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
//
// A changed line with no approval fails check with exit 1 and the owner's
// approve of its file as the move; show and plan name the same move; once
// approved, check passes.
#[test]
fn a_changed_line_waits_for_the_approval_every_command_names() {
    let dir = setup();
    let (_t, m, d) = answered_tmd(&dir);
    move_line(&dir, D, &m);
    let move_text = format!("owner runs: adr approve {}", REL);

    let chk = check(&dir);
    assert_eq!(chk.status.code(), Some(1), "check exits 1: {}", both(&chk));
    let said = both(&chk);
    assert!(
        said.contains("depends line changed since its approval"),
        "{}",
        said
    );
    assert!(
        said.contains(&move_text),
        "check names the approve: {}",
        said
    );

    let show = adr(&dir, &["show", REL], &[], "");
    assert!(both(&show).contains(&move_text), "show: {}", both(&show));
    let before_plan = read(&dir);
    let plan = adr(&dir, &["plan", dir.join(REL).to_str().unwrap()], &[], "");
    assert!(both(&plan).contains(&move_text), "plan: {}", both(&plan));
    assert_eq!(read(&dir), before_plan, "plan writes nothing in the file");
    assert_eq!(
        depends_rows(&dir, &d).len(),
        1,
        "no row before the approval"
    );

    let out = approve(&dir);
    assert!(
        out.status.success(),
        "approve should take it: {}",
        stderr(&out)
    );
    assert_check_passes(&dir);
}

// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
//
// A changed line that puts an answered question on a question with no
// decision, one asked and unanswered or one refused, is refused by approve,
// which writes nothing.
#[test]
fn approve_refuses_a_line_moved_onto_a_question_with_no_decision() {
    let dir = setup();
    const O: &str = "Is O a thing?";
    const R: &str = "Is R a thing?";
    let content = format!(
        "# Topic A\n{}{}{}{}{}",
        section(T, "decision", "1"),
        section(M, "other", "2"),
        section(O, "decision", "4"),
        section(R, "other", "5"),
        section(D, &format!("{}=A", T), "3"),
    );
    write_record(&dir, REL, &content);
    approve_record(&dir, REL);
    let ids = extract_ids(&read(&dir));
    let (t, m, o, r, d) = (&ids[0], &ids[1], &ids[2], &ids[3], &ids[4]);
    for id in [t, m, d] {
        answer(&dir, id, "A");
        write_test_comment(&dir, id);
    }
    answer(&dir, r, "refuse");
    commit(&dir, "answer");
    assert_check_passes(&dir);
    let answered = read(&dir);

    for target in [O, R] {
        move_line(&dir, D, target);
        let edited = read(&dir);
        let ledger_before = ledger_text(&dir);
        let out = approve(&dir);
        assert!(!out.status.success(), "approve should refuse {}", target);
        let err = stderr(&out);
        let on = if target == O { o } else { r };
        let head = format!(
            "{} \"{}\" {} (x, a decision.) is closed and depends on {} \"{}\" {} (",
            d, D, REL, on, target, REL
        );
        let tail = format!(
            "), which has no decision; agent removes the entry, owner runs: adr approve {}",
            REL
        );
        assert!(
            err.lines().any(|l| l.contains(&head) && l.ends_with(&tail)),
            "{}: {}",
            target,
            err
        );
        assert_eq!(ledger_text(&dir), ledger_before, "{}: no row", target);
        assert_eq!(read(&dir), edited, "{}: nothing written", target);
        let chk = check(&dir);
        assert!(!chk.status.success(), "{}: check fails it too", target);
        std::fs::write(dir.join(REL), &answered).unwrap();
    }
    assert_eq!(depends_rows(&dir, d).len(), 1);
    assert_check_passes(&dir);
}

// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
// adr: 68982893-6a13-42f7-aac2-c038a1caec30
//
// Two approvals of moved lines with no commit between them both take their
// line, and check is clean after the second.
#[test]
fn two_approvals_with_no_commit_between_both_take_their_line() {
    let dir = setup();
    let (_t, m, d) = answered_tmd(&dir);

    move_line(&dir, D, &m);
    let out = approve(&dir);
    assert!(out.status.success(), "first approve: {}", stderr(&out));
    move_line(&dir, D, "other");
    let out = approve(&dir);
    assert!(out.status.success(), "second approve: {}", stderr(&out));

    let rows = depends_rows(&dir, &d);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[1][4], m);
    assert_eq!(rows[2][4], TERM_OTHER);
    assert_check_passes(&dir);
    commit(&dir, "two moves");
}

// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
//
// A decision whose line an approval moved off T no longer stands on T: a
// question that supersedes T need not name it, and answering that question
// leaves it current. Before the move, the same question is refused for
// leaving it out.
#[test]
fn a_supersede_leaves_out_a_decision_whose_line_moved_off_its_target() {
    let dir = setup();
    let (t, m, d) = answered_tmd(&dir);
    const S: &str = "Is S a new T?";
    let answered = read(&dir);
    let with_s = |text: &str| {
        format!(
            "{}\n### {}\ndepends: decision\nsupersedes: {}\n\n{}",
            text,
            S,
            t,
            body("9")
        )
    };

    // Control: D stands on T, so a plan that supersedes T and leaves D out
    // is refused.
    std::fs::write(dir.join(REL), with_s(&answered)).unwrap();
    let out = approve(&dir);
    assert!(
        !out.status.success(),
        "approve should refuse: {}",
        stdout(&out)
    );
    assert!(
        stderr(&out).contains(&format!(
            "supersedes a decision that current decisions stand on, and the line leaves out {} \"{}\" {} (x, a decision.);",
            d, D, REL
        )),
        "the refusal names D as left out: {}",
        stderr(&out)
    );
    std::fs::write(dir.join(REL), &answered).unwrap();

    move_line(&dir, D, &m);
    let out = approve(&dir);
    assert!(out.status.success(), "approve the move: {}", stderr(&out));
    commit(&dir, "move D off T");

    std::fs::write(dir.join(REL), with_s(&read(&dir))).unwrap();
    let out = approve(&dir);
    assert!(
        out.status.success(),
        "approve should take S without D: {}",
        stderr(&out)
    );
    let s = extract_ids(&read(&dir))
        .into_iter()
        .find(|id| ![&t, &m, &d].contains(&id))
        .unwrap();
    answer(&dir, &s, "A");

    let rows = all_rows(&dir);
    assert!(
        rows.iter().any(|r| r[1] == "superseded" && r[2] == t),
        "T is superseded"
    );
    assert!(
        !rows.iter().any(|r| r[1] == "superseded" && r[2] == d),
        "D is not superseded"
    );
    let latest_d = rows
        .iter()
        .rfind(|r| {
            r[2] == d && ["answered", "superseded", "refused", "withdrawn"].contains(&r[1].as_str())
        })
        .unwrap();
    assert_eq!(latest_d[1], "answered", "D stays current");
    assert!(
        read(&dir).contains(&format!("### {}", D)),
        "D's section stays"
    );
}

// --- a depends line holds terms alone, or questions alone -------------------

const MIXED_FOUND: &str = "the depends line names terms beside questions";

/// `REL` holding T on a term and D on `d_line`, not approved.
fn draft_t_and_d(dir: &Path, d_line: &str) {
    let content = format!(
        "# Topic A\n{}{}",
        section(T, "decision", "1"),
        section(D, d_line, "3"),
    );
    write_record(dir, REL, &content);
}

fn mixed_line() -> String {
    format!("decision, {}=A", T)
}

fn assert_found_by_check(dir: &Path, heading: &str) {
    let out = check(dir);
    let line = format!("\"{}\" {} (", heading, REL);
    assert!(
        stdout(&out)
            .lines()
            .any(|l| l.contains(&line) && l.contains(&format!("): {}", MIXED_FOUND))),
        "check lacks the finding for {:?}:\n{}",
        heading,
        both(&out)
    );
}

// adr: b5be5e03-1a5b-4147-9909-b9296f7d3a05
//
// "Terms alone, or questions alone.": a line naming a term beside a question
// on an open question is found by check and refused by approve, which writes
// nothing.
#[test]
fn a_mixed_depends_line_on_an_open_question_is_found_and_refused() {
    let dir = setup();
    draft_t_and_d(&dir, &mixed_line());
    assert_found_by_check(&dir, D);

    let out = approve(&dir);
    assert!(
        !out.status.success(),
        "approve should refuse: {}",
        both(&out)
    );
    assert!(
        stderr(&out).contains(MIXED_FOUND),
        "approve lacks the finding: {}",
        stderr(&out)
    );
    assert_eq!(count_event(&dir, "asked"), 0, "nothing asked");
}

// adr: b5be5e03-1a5b-4147-9909-b9296f7d3a05
//
// A line of terms alone and a line of questions alone are each one kind.
#[test]
fn a_depends_line_of_one_kind_passes() {
    let dir = setup();
    draft_t_and_d(&dir, &format!("{}=A", T));
    let out = check(&dir);
    assert!(!both(&out).contains(MIXED_FOUND), "{}", both(&out));
    draft_t_and_d(&dir, "decision, other");
    let out = check(&dir);
    assert!(!both(&out).contains(MIXED_FOUND), "{}", both(&out));
    approve_record(&dir, REL);
    assert_eq!(extract_ids(&read(&dir)).len(), 2);
}

// adr: b5be5e03-1a5b-4147-9909-b9296f7d3a05
//
// A section that is only a heading and a depends line is judged too.
#[test]
fn a_mixed_depends_line_on_a_section_with_no_body_is_found() {
    let dir = setup();
    let content = format!(
        "# Topic A\n{}\n### {}\ndepends: {}\n",
        section(T, "decision", "1"),
        D,
        mixed_line()
    );
    write_record(&dir, REL, &content);
    assert_found_by_check(&dir, D);
}

// adr: b5be5e03-1a5b-4147-9909-b9296f7d3a05
//
// An answered question whose depends line is unchanged is not judged again,
// whatever the line holds.
#[test]
fn an_unchanged_mixed_line_of_an_answered_question_is_not_found() {
    let dir = setup();
    let (t, _m, d) = answered_tmd(&dir);
    // The ledger takes the mixed line as approved, the row approve wrote for
    // a line it took before the rule: the text in force, not changed since.
    let line = format!("{}=A, decision", t);
    move_line(&dir, D, &line);
    let rf = adr::record::load(&dir.join(REL)).unwrap();
    let sec = rf
        .sections
        .iter()
        .find(|s| s.id.as_deref() == Some(d.as_str()))
        .unwrap();
    let hash = adr::record::section_hash(&rf.lines, sec);
    // Timed after every row of the run, so it is the latest of `d`.
    append_ledger_row_at(
        &dir,
        "depends",
        &d,
        &hash,
        &format!("depends: {}", line),
        "2099-01-01T00:00:00Z",
    );
    // The state that approval and its commit left; the hook of this build
    // would stop the commit, so it goes in past the hook.
    run_git(&dir, &["add", "-A"]);
    let out = run_git(
        &dir,
        &["commit", "-q", "--no-verify", "-m", "before the rule"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let out = check(&dir);
    assert!(out.status.success(), "{}", both(&out));
    assert!(!both(&out).contains(MIXED_FOUND), "{}", both(&out));
}

// adr: b5be5e03-1a5b-4147-9909-b9296f7d3a05
//
// An answered question whose depends line is changed to one of both kinds is
// judged as an open question's line is: found, and refused by approve.
#[test]
fn a_depends_line_changed_to_mixed_on_an_answered_question_is_found() {
    let dir = setup();
    let (t, _m, _d) = answered_tmd(&dir);
    move_line(&dir, D, &format!("{}=A, decision", t));
    assert_found_by_check(&dir, D);
    let out = approve(&dir);
    assert!(!out.status.success(), "{}", both(&out));
    assert!(stderr(&out).contains(MIXED_FOUND), "{}", stderr(&out));
}
