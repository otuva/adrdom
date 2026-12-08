// What a command prints of a thing in the records it names: its identifier,
// its heading, its file, then the option picked or the status ("What does the
// tool print of a thing in the records it names?"). The embedding model and
// the reader are the fakes.

mod common;

use common::*;
use std::path::Path;

const REL: &str = "adrdom/decisions/topic.md";
const BASE: &str = "adrdom/decisions/base.md";
const BASE_HEADING: &str = "Does the base hold?";
const HEADING: &str = "Does the first thing glow?";

fn body(n: &str) -> String {
    format!(
        "\nProblem: problem {n} of the widget.\n\nStandard: standard {n}.\n\n- A) Yes.\n  Why: w.\n  Costs: c.\n- B) No.\n  Why: w.\n  Costs: c.\n",
        n = n
    )
}

/// An installed repository with two terms and one current decision, the
/// base, answered A; tied to a test when `tied`.
fn repo(tied: bool) -> (common::TestRepo, String) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["widget", "paint"]);
    let base = write_record(
        &dir,
        BASE,
        &format!(
            "# Base\n\n### {}\ndepends: widget\n{}",
            BASE_HEADING,
            body("base widget")
        ),
    );
    approve_record(&dir, BASE);
    let id = extract_ids(&std::fs::read_to_string(&base).unwrap())[0].clone();
    assert!(adr_answer(&dir, &id, "A").status.success());
    if tied {
        write_test_comment(&dir, &id);
    }
    (dir, id)
}

fn write(dir: &Path, text: &str) {
    std::fs::write(dir.join(REL), text).unwrap();
}

fn ok(dir: &Path, args: &[&str]) -> String {
    let out = adr(dir, args, &[], "");
    assert!(
        out.status.success(),
        "{:?}: stdout={} stderr={}",
        args,
        stdout(&out),
        stderr(&out)
    );
    stdout(&out)
}

/// The one line of `out` holding `needle`.
fn line_with_text<'a>(out: &'a str, needle: &str) -> &'a str {
    let lines: Vec<&str> = out.lines().filter(|l| l.contains(needle)).collect();
    assert_eq!(lines.len(), 1, "{:?} in:\n{}", needle, out);
    lines[0]
}

/// What `adr show --all` printed: check counts what waits for a builder and
/// show lists each (0ccc4bce).
fn check_output(dir: &Path) -> String {
    let out = adr(dir, &["show", "--all"], &[], "");
    format!("{}{}", stdout(&out), stderr(&out))
}

// adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
// adr: 91c63162-ddba-43de-a5fd-f595b0170209
// adr: 0ccc4bce-6254-46cf-9880-1a61973bccf0
// adr: 0b065754-5de8-45ee-8831-7e73629d830f
#[test]
fn the_build_move_of_an_untested_decision_names_it_by_identifier_heading_file_and_option() {
    let (dir, id) = repo(false);
    let out = check_output(&dir);
    let line = line_with_text(&out, "agent builds");
    assert!(
        line.contains(&format!(
            "agent builds {} \"{}\" {} (Yes.)",
            id, BASE_HEADING, BASE
        )),
        "{}",
        line
    );
}

// adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
#[test]
fn a_stale_tie_names_the_question_by_identifier_heading_file_and_status() {
    let (dir, _) = repo(true);
    write(
        &dir,
        &format!(
            "# Topic\n\n### {}\ndepends: widget\n{}",
            HEADING,
            body("one")
        ),
    );
    approve_record(&dir, REL);
    let id = extract_ids(&std::fs::read_to_string(dir.join(REL)).unwrap())[0].clone();
    write_test_comment(&dir, &id);
    let out = check_output(&dir);
    let line = line_with_text(&out, "tied to a test and not a current decision");
    assert!(
        line.contains(&format!("{} \"{}\" {} (asked @", id, HEADING, REL)),
        "{}",
        line
    );
}

// adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
#[test]
fn a_plan_neighbour_line_names_the_decision_by_identifier_heading_file_and_option() {
    let (dir, base_id) = repo(true);
    write(
        &dir,
        &format!("# Topic\n\n### {}\ndepends: widget\n", HEADING),
    );
    let out = ok(&dir, &["plan", dir.join(REL).to_str().unwrap()]);
    let line = line_with_text(&out, &base_id);
    assert!(
        line.trim_start().starts_with(&format!(
            "decision {} \"{}\" {} (Yes.): heading",
            base_id, BASE_HEADING, BASE
        )),
        "{}",
        line
    );
}

// adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
#[test]
fn an_answer_move_comment_names_the_question_by_heading_and_file() {
    let (dir, _) = repo(true);
    write(
        &dir,
        &format!(
            "# Topic\n\n### {}\ndepends: widget\n{}",
            HEADING,
            body("one")
        ),
    );
    approve_record(&dir, REL);
    let id = extract_ids(&std::fs::read_to_string(dir.join(REL)).unwrap())[0].clone();
    let out = ok(&dir, &["show"]);
    let line = line_with_text(&out, &format!("owner runs: adr answer {}@", id));
    assert!(
        line.ends_with(&format!("<letter>  # \"{}\" {}", HEADING, REL)),
        "{}",
        line
    );
}

// adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
//
// A ledger row names an identifier no topic file holds and no `asked` row
// names: check names it by the bare identifier, with its finding and its
// move, and does not stop on it.
#[test]
fn check_names_an_answered_id_nothing_holds_by_the_bare_identifier() {
    let (dir, _) = repo(true);
    let ghost = "0badc0de-0bad-4c0d-8bad-0badc0de0bad";
    let path = dir.join("adrdom/state/ledger.tsv");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(&format!("2030-01-01T00:00:00Z\tanswered\t{ghost}\th\tA\n"));
    std::fs::write(&path, text).unwrap();
    let out = adr(&dir, &["check"], &[], "");
    let shown = format!("{}{}", stdout(&out), stderr(&out));
    assert_eq!(out.status.code(), Some(1), "{}", shown);
    assert!(!shown.contains("panicked"), "{}", shown);
    for needle in [
        format!("answered row for {ghost} matches no asked row"),
        format!("{ghost} is missing from every topic file"),
    ] {
        assert!(shown.contains(&needle), "{:?} not in {}", needle, shown);
    }
    assert!(!shown.contains(&format!("{ghost} \"")), "{}", shown);
}
