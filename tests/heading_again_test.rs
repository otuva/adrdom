// A question may bear the heading of the decision of its file that it
// supersedes: a heading means the question on a depends line and the decision
// on a supersedes line. And a question standing on a decision the plan
// supersedes is stopped only where no answer keeps that decision current.
#![allow(dead_code)]
mod common;

use common::*;
use std::path::{Path, PathBuf};

const BODY: &str = "\nProblem: p.\n\nStandard: s.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n";

const H: &str = "Is the widget red?";
const P: &str = "Is the widget heavy?";

fn sec(heading: &str, deps: &str, sup: Option<&str>) -> String {
    let mut s = format!("\n### {}\ndepends: {}\n", heading, deps);
    if let Some(x) = sup {
        s.push_str(&format!("supersedes: {}\n", x));
    }
    s.push_str(BODY);
    s
}

fn rel(name: &str) -> String {
    format!("adrdom/decisions/{}.md", name)
}

fn append(path: &Path, text: &str) {
    let mut c = std::fs::read_to_string(path).unwrap();
    c.push_str(text);
    std::fs::write(path, c).unwrap();
}

/// The identifiers under each section bearing `heading`, in file order.
fn ids_under(path: &Path, heading: &str) -> Vec<String> {
    let c = std::fs::read_to_string(path).unwrap();
    let mut out = Vec::new();
    let mut inside = false;
    for l in c.lines() {
        if l.starts_with("### ") {
            inside = l == format!("### {}", heading);
        } else if inside {
            if let Some(id) = l.strip_prefix("id: ") {
                out.push(id.trim().to_string());
            }
        }
    }
    out
}

fn approve(dir: &Path, name: &str) -> std::process::Output {
    plan_record(dir, &rel(name));
    adr_owner(dir, &["approve", dir.join(rel(name)).to_str().unwrap()], "")
}

fn approve_ok(dir: &Path, name: &str) {
    let out = approve(dir, name);
    assert!(out.status.success(), "approve {}: {}", name, stderr(&out));
}

fn setup() -> TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    dir
}

/// a.md holding the decision `H` (answered A), committed.
fn with_decision(dir: &Path) -> PathBuf {
    let p = write_record(dir, &rel("a"), &format!("# A\n{}", sec(H, "widget", None)));
    approve_ok(dir, "a");
    let id = ids_under(&p, H).remove(0);
    let out = adr_answer(dir, &id, "A");
    assert!(out.status.success(), "answer: {}", stderr(&out));
    commit(dir, "answer");
    p
}

// adr: 98eb92d7-09c9-4f79-bb73-18f554488845
// adr: eb8546f6-0653-4c69-a6b0-65cb7dd6b4e0
#[test]
fn a_question_bears_the_heading_of_the_decision_it_supersedes_and_the_answer_strikes_it() {
    let dir = setup();
    let a = with_decision(&dir);
    let decision = ids_under(&a, H).remove(0);
    append(&a, &sec(H, "widget", Some(H)));
    approve_ok(&dir, "a");
    assert!(check_failures(&dir).is_empty(), "{}", check_failures(&dir));
    let ids = ids_under(&a, H);
    assert_eq!(
        ids.len(),
        2,
        "two sections of one heading stand until the answer"
    );
    assert_eq!(ids[0], decision);
    let out = adr_answer(&dir, &ids[1], "A");
    assert!(out.status.success(), "answer: {}", stderr(&out));
    assert_eq!(
        ids_under(&a, H),
        vec![ids[1].clone()],
        "one section remains"
    );
}

// adr: 98eb92d7-09c9-4f79-bb73-18f554488845
#[test]
fn a_depends_entry_written_as_the_heading_names_the_question_not_the_decision() {
    let dir = setup();
    let a = with_decision(&dir);
    let decision = ids_under(&a, H).remove(0);
    append(&a, &sec(H, "widget", Some(H)));
    append(&a, &sec(P, &format!("{H}=A"), None));
    let rf = adr::record::load(&a).unwrap();
    assert!(rf.derive_error.is_none(), "{:?}", rf.derive_error);
    let at = |i: usize| rf.tier_of(i).unwrap();
    assert_eq!(
        (
            rf.sections[1].heading_text.as_str(),
            rf.sections[2].heading_text.as_str()
        ),
        (H, P)
    );
    assert_eq!(rf.dep_target(&rf.sections[2].depends[0]), Some(1));
    assert!(at(2) > at(1), "the entry puts {} above the question", P);
    approve_ok(&dir, "a");
    let after = std::fs::read_to_string(&a).unwrap();
    let ids = ids_under(&a, H);
    let p_id = ids_under(&a, P).remove(0);
    assert!(
        after.contains(&format!("depends: {}=A", ids[1])),
        "{}",
        after
    );
    assert!(
        !after.contains(&format!("depends: {}=A", decision)),
        "{}",
        after
    );
    assert!(!p_id.is_empty());
}

// adr: 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40
#[test]
fn two_questions_under_one_heading_are_refused() {
    let dir = setup();
    let a = write_record(
        &dir,
        &rel("a"),
        &format!("# A\n{}{}", sec(H, "widget", None), sec(H, "widget", None)),
    );
    let out = approve(&dir, "a");
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(stderr(&out).contains("appears twice"), "{}", stderr(&out));
    assert!(ids_under(&a, H).is_empty());
}

// adr: 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40
#[test]
fn two_questions_asking_a_decision_again_are_refused() {
    let dir = setup();
    let a = with_decision(&dir);
    append(&a, &sec(H, "widget", Some(H)));
    append(&a, &sec(H, "widget", Some(H)));
    let out = approve(&dir, "a");
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(stderr(&out).contains("appears twice"), "{}", stderr(&out));
}

// adr: 23f21671-e34c-44aa-8804-6163d975807f
#[test]
fn one_heading_in_two_files_is_refused() {
    let dir = setup();
    with_decision(&dir);
    write_record(&dir, &rel("b"), &format!("# B\n{}", sec(H, "widget", None)));
    let out = approve(&dir, "b");
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(
        stderr(&out).contains("duplicate heading"),
        "{}",
        stderr(&out)
    );
}

// --- a question standing on what the plan supersedes ---------------------

const O: &str = "Is A do a thing?";
const C: &str = "Is B do a thing?";
const Q: &str = "Is A do another thing?";
const X: &str = "Is C do a thing?";

/// `two_answered_decisions` (O, and C standing on O) with the question Q
/// superseding by `supersedes`, and the open question X standing on `x_on`
/// (a heading of the file); planned, not approved.
fn plan_repo(supersedes: &str, x_on: &str) -> (TestRepo, PathBuf, Vec<String>) {
    let (dir, text, ids) = two_answered_decisions();
    let path = dir.join(STAYS_REL);
    let mut changed = text;
    changed.push_str(&format!(
        "\n### {Q}\ndepends: decision\nsupersedes: {supersedes}\n\n{}",
        numbered_body("3")
    ));
    changed.push_str(&format!(
        "\n### {X}\ndepends: {x_on}\n\n{}",
        numbered_body("4")
    ));
    std::fs::write(&path, changed).unwrap();
    plan_record(&dir, STAYS_REL);
    (dir, path, ids)
}

fn approve_topic(dir: &Path) -> std::process::Output {
    adr_owner(dir, &["approve", dir.join(STAYS_REL).to_str().unwrap()], "")
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: 9afe335c-2a7a-4625-b115-f74d3f091cac
#[test]
fn a_question_standing_on_a_decision_carried_under_every_letter_is_not_stopped() {
    let (dir, path, ids) = plan_repo(&format!("{O}, {C}=A|B"), C);
    let out = approve_topic(&dir);
    assert!(out.status.success(), "approve: {}", stderr(&out));
    let q = ids_under(&path, Q).remove(0);
    let out = adr_answer(&dir, &q, "A");
    assert!(out.status.success(), "answer: {}", stderr(&out));
    let led = adr::ledger::read(&dir.join(adr::repo::LEDGER_PATH));
    assert!(adr::state::is_current(&led, &ids[1]), "C stays current");
    assert!(!adr::state::is_current(&led, &ids[0]), "O leaves force");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(&format!("depends: {}", q)), "{}", text);
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: 91c63162-ddba-43de-a5fd-f595b0170209
#[test]
fn a_question_standing_on_a_decision_carried_under_some_letters_is_stopped_with_the_letters() {
    let (dir, _, _) = plan_repo(&format!("{O}, {C}=A"), C);
    let out = approve_topic(&dir);
    assert!(!out.status.success(), "{}", stdout(&out));
    let err = stderr(&out);
    assert!(
        err.contains("which") && err.contains("supersedes"),
        "{}",
        err
    );
    assert!(
        err.contains("agent rewrites the entry to stand on") && err.contains(&format!("\"{Q}\"")),
        "{}",
        err
    );
    let move_line = err
        .lines()
        .find(|l| l.contains("agent rewrites the entry to stand on"))
        .unwrap();
    assert!(move_line.ends_with(" =A"), "{}", move_line);
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: 91c63162-ddba-43de-a5fd-f595b0170209
#[test]
fn a_question_standing_on_the_target_is_stopped_with_the_question_and_no_letters() {
    let (dir, _, _) = plan_repo(&format!("{O}, {C}=A|B"), O);
    let out = approve_topic(&dir);
    assert!(!out.status.success(), "{}", stdout(&out));
    let err = stderr(&out);
    let move_line = err
        .lines()
        .find(|l| l.contains("agent rewrites the entry to stand on"))
        .unwrap_or_else(|| panic!("{}", err));
    assert!(move_line.contains(&format!("\"{Q}\"")), "{}", move_line);
    assert!(!move_line.contains('='), "{}", move_line);
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: 91c63162-ddba-43de-a5fd-f595b0170209
#[test]
fn answer_stops_while_a_question_stands_on_what_it_supersedes() {
    let (dir, path, _) = plan_repo(&format!("{O}, {C}=A"), "decision");
    let out = approve_topic(&dir);
    assert!(out.status.success(), "approve: {}", stderr(&out));
    // X is rewritten, after the approval, to stand on C.
    let text = std::fs::read_to_string(&path).unwrap();
    let x_id = ids_under(&path, X).remove(0);
    let changed = with_depends_line(&text, X, &format!("depends: {C}"));
    std::fs::write(&path, changed).unwrap();
    let q = ids_under(&path, Q).remove(0);
    let out = adr_answer(&dir, &q, "A");
    assert!(!out.status.success(), "{}", stdout(&out));
    let err = stderr(&out);
    assert!(
        err.contains("agent rewrites the entry to stand on"),
        "{}",
        err
    );
    assert!(err.contains(&x_id) || err.contains(X), "{}", err);
}

// adr: 98eb92d7-09c9-4f79-bb73-18f554488845
#[test]
fn a_dangling_entry_on_a_question_bearing_a_decisions_heading_marks_that_question_only() {
    let dir = setup();
    let a = with_decision(&dir);
    append(&a, &sec(H, "Does nothing exist?=A", Some(H)));
    let rf = adr::record::load(&a).unwrap();
    assert_eq!(
        (
            rf.sections[0].heading_text.as_str(),
            rf.sections[1].heading_text.as_str()
        ),
        (H, H)
    );
    let led = adr::ledger::read(&dir.join(adr::repo::LEDGER_PATH));
    let f = adr::rules::derive_finding(&dir, &rel("a"), &rf, &Default::default(), &led)
        .expect("a dangling entry earns a finding");
    assert!(f.text().contains("Does nothing exist?"), "{}", f.text());
    assert_eq!(f.sections, vec![1], "only the question holds the entry");
}
