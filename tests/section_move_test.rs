// A section moves from one topic file to another by a plan change: it keeps
// its identifier, its answer and its tests; the depends line it has in its
// new file is judged there; both files wait for their approvals.
//
// adr: 6a85588b-7fb4-4a28-a94f-4498a8690966 "What does leave a topic file by a plan change?"
#![allow(dead_code)]
mod common;

use common::*;
use std::path::{Path, PathBuf};

const A: &str = "adrdom/decisions/a.md";
const B: &str = "adrdom/decisions/b.md";
const P: &str = "Is the widget red?";
const D: &str = "Is the widget glossy?";
const E: &str = "Is the widget polished?";
const F: &str = "Is the widget blue?";

fn body() -> &'static str {
    "\nProblem: p.\n\nStandard: s.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n"
}

fn sec(heading: &str, depends: &str) -> String {
    format!("\n### {}\ndepends: {}\n{}", heading, depends, body())
}

/// The section of `heading` in `text`: its heading line up to the next one.
fn section_of(text: &str, heading: &str) -> String {
    let at = text.find(&format!("### {}\n", heading)).unwrap();
    let rest = &text[at..];
    let end = rest[4..].find("\n### ").map_or(rest.len(), |e| e + 5);
    rest[..end].to_string()
}

fn without(text: &str, heading: &str) -> String {
    text.replacen(&section_of(text, heading), "", 1)
}

/// A repository whose file `a.md` holds P (on the term), D (on P), E (on D)
/// and F (on the term), all answered A and committed. Returns the repository
/// and the identifier of each in that order.
fn setup() -> (PathBuf, Vec<String>) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let text = format!(
        "# A\n{}{}{}{}",
        sec(P, "widget"),
        sec(D, &format!("{}=A", P)),
        sec(E, &format!("{}=A", D)),
        sec(F, "widget")
    );
    write_record(&dir, A, &text);
    approve_record(&dir, A);
    let ids: Vec<String> = [P, D, E, F]
        .iter()
        .map(|h| {
            let id = id_of(&dir, A, h);
            assert!(adr_answer(&dir, &id, "A").status.success());
            write_test_comment(&dir, &id);
            id
        })
        .collect();
    commit(&dir, "answer");
    (dir, ids)
}

fn id_of(dir: &Path, rel: &str, heading: &str) -> String {
    let text = std::fs::read_to_string(dir.join(rel)).unwrap();
    extract_ids(&section_of(&text, heading)).remove(0)
}

fn read(dir: &Path, rel: &str) -> String {
    std::fs::read_to_string(dir.join(rel)).unwrap()
}

/// Moves each of `headings` out of `a.md` into a new `b.md`, in the order
/// given, `b_depends` setting the depends line of the first of them.
fn move_to_b(dir: &Path, headings: &[&str], first_line: Option<&str>) {
    let a = read(dir, A);
    let mut b = "# B\n\n".to_string();
    let mut rest = a.clone();
    for h in headings {
        b.push_str(&section_of(&a, h));
        b.push('\n');
        rest = without(&rest, h);
    }
    if let Some(line) = first_line {
        b = with_depends_line(&b, headings[0], line);
    }
    std::fs::write(dir.join(A), rest).unwrap();
    std::fs::write(dir.join(B), b).unwrap();
    plan_record(dir, A);
    plan_record(dir, B);
}

fn approve(dir: &Path, rel: &str) -> std::process::Output {
    adr_owner(dir, &["approve", dir.join(rel).to_str().unwrap()], "")
}

fn check(dir: &Path) -> std::process::Output {
    adr(dir, &["check"], &[], "")
}

// adr: 6a85588b-7fb4-4a28-a94f-4498a8690966
// adr: 9afe335c-2a7a-4625-b115-f74d3f091cac
// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
#[test]
fn a_moved_section_with_its_line_on_a_term_waits_in_both_files_and_stays_current_in_either_order() {
    for order in [[A, B], [B, A]] {
        let (dir, ids) = setup();
        // E stands on D, so it moves with it; D leaves the question P it
        // stood on for the term of its new file.
        move_to_b(&dir, &[D, E], Some("depends: widget"));
        assert!(!check(&dir).status.success(), "both files wait");
        for rel in order {
            let out = approve(&dir, rel);
            assert!(out.status.success(), "{} {}", rel, stderr(&out));
        }
        let out = check(&dir);
        assert!(out.status.success(), "{}{}", stdout(&out), stderr(&out));
        // D keeps its identifier, its letter and its test.
        assert_eq!(id_of(&dir, B, D), ids[1]);
        assert!(section_of(&read(&dir, B), D).contains("**Answer:** A"));
        assert!(!read(&dir, A).contains(D));
        let shown = stdout(&adr(&dir, &["show", &ids[1]], &[], ""));
        assert!(shown.contains("adrdom/decisions/b.md (x.)"), "{}", shown);
    }
}

// adr: 6a85588b-7fb4-4a28-a94f-4498a8690966
// adr: 9afe335c-2a7a-4625-b115-f74d3f091cac
#[test]
fn a_moved_section_keeping_the_ids_of_its_old_file_is_refused_in_its_new_file() {
    let (dir, ids) = setup();
    move_to_b(&dir, &[D, E], None);
    let out = approve(&dir, B);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(
        stderr(&out).contains("a decision of another topic file"),
        "{}",
        stderr(&out)
    );
    assert!(
        stderr(&out).contains(&ids[1]) || stderr(&out).contains(D),
        "{}",
        stderr(&out)
    );
}

// adr: 6a85588b-7fb4-4a28-a94f-4498a8690966
// adr: 9afe335c-2a7a-4625-b115-f74d3f091cac
#[test]
fn a_section_standing_on_a_moved_one_in_the_old_file_is_refused_until_it_moves_too() {
    let (dir, _) = setup();
    move_to_b(&dir, &[D], Some("depends: widget"));
    let out = approve(&dir, A);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(
        stderr(&out).contains(&format!("\"{}\"", E))
            && stderr(&out).contains("a decision that moved to another topic file"),
        "{}",
        stderr(&out)
    );
    // E moves too: both files approve.
    let (dir, _) = setup();
    move_to_b(&dir, &[D, E], Some("depends: widget"));
    for rel in [A, B] {
        let out = approve(&dir, rel);
        assert!(out.status.success(), "{} {}", rel, stderr(&out));
    }
}

// adr: 6a85588b-7fb4-4a28-a94f-4498a8690966
#[test]
fn show_lists_a_section_moved_to_another_file_as_moved_not_struck() {
    let (dir, _) = setup();
    move_to_b(&dir, &[D, E], Some("depends: widget"));
    let out = adr(&dir, &["show", dir.join(A).to_str().unwrap()], &[], "");
    let shown = stdout(&out);
    assert!(shown.contains(&format!("moved to {}", B)), "{}", shown);
}
