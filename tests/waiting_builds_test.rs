// What waits for a builder: check counts each kind in one line and show lists
// each one, so the count on a line of check equals the entries of that kind
// in `adr show --all`, in every mode of check.
mod common;

use common::*;
use std::path::{Path, PathBuf};

const FIRST: &str = "1.1 What is the unit of authority called?";
const STRAY: &str = "99999999-9999-4999-8999-999999999999";

fn question(n: usize, heading: &str, supersedes: Option<&str>) -> String {
    let sup = supersedes
        .map(|id| format!("\nsupersedes: {}\n", id))
        .unwrap_or_default();
    format!(
        "\n### {heading}\ndepends: authority\n{sup}\nProblem: naming unit number {n}.\n\nStandard: plain words.\n\n- A) The unit {n} is a widget{n}.\n  Why: reason {n}.\n  Costs: cost {n}.\n- B) The unit {n} is a gadget{n}.\n  Why: other reason {n}.\n  Costs: other cost {n}.\n"
    )
}

/// Adds a question to the record, approves (which asks) and returns its id.
fn add(dir: &Path, record: &Path, n: usize, heading: &str, supersedes: Option<&str>) -> String {
    let mut content = std::fs::read_to_string(record).unwrap_or_else(|_| "# Example\n".to_string());
    let before = extract_ids(&content);
    content.push_str(&question(n, heading, supersedes));
    std::fs::write(record, &content).unwrap();
    approve_record(dir, "adrdom/decisions/example.md");
    extract_ids(&std::fs::read_to_string(record).unwrap())
        .into_iter()
        .find(|i| !before.contains(i))
        .expect("new id")
}

/// A repository with an untested decision, a decision that waits for the
/// question beside it, two ties to a decision that is not current and a
/// from-comment of the brief naming one.
fn repo_with_each_kind() -> common::TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "authority");
    let record = dir.join("adrdom/decisions/example.md");
    let old = add(&dir, &record, 1, FIRST, None);
    assert!(adr_answer(&dir, &old, "A").status.success());
    write_test_comment(&dir, &old);
    write_test_comment(&dir, STRAY);
    let new = add(
        &dir,
        &record,
        2,
        "2.1 What is the second unit of authority called?",
        Some(&old),
    );
    assert!(adr_answer(&dir, &new, "A").status.success());
    // A question of the tier left asked: the decision beside it waits.
    let _third = add(
        &dir,
        &record,
        3,
        "2.2 What is the third unit of authority called?",
        None,
    );
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    std::fs::write(
        dir.join("assets/brief.md"),
        format!("Old. <!-- from: {old} -->\n"),
    )
    .unwrap();
    assert!(run_git(&dir, &["add", "-A"]).status.success());
    dir
}

fn make_planner(dir: &Path, session: &str) {
    let path = dir.join("adrdom/state/roles.tsv");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, format!("{}\tplanner\n", session)).unwrap();
}

/// The three counts of check's lines: untested decisions, ties of tests,
/// from-comments of the brief.
fn counts(check: &str) -> [usize; 3] {
    let of = |what: &str| {
        check
            .lines()
            .find(|l| l.contains(what))
            .map(|l| l.split(' ').next().unwrap().parse().unwrap())
            .unwrap_or(0)
    };
    [
        of("no tracked file holds the tie of"),
        of("not current; adr show --all"),
        of("of the brief naming"),
    ]
}

/// The entries of each of those kinds in what `show --all` printed.
fn listed(show: &str) -> [usize; 3] {
    let n = |f: &dyn Fn(&str) -> bool| show.lines().filter(|l| f(l)).count();
    [
        n(&|l| {
            l.starts_with("agent builds ")
                || l.starts_with("builder builds ")
                || (l.starts_with("not yet: ") && l.contains(" is built once "))
        }),
        n(&|l| l.contains("tied to a test and not a current decision")),
        n(&|l| l.contains("in its from-comment, ")),
    ]
}

fn assert_counts_equal_the_list(
    dir: &Path,
    session: Option<&str>,
    check_args: &[&str],
) -> [usize; 3] {
    let check = adr_as(dir, check_args, &[], session, "");
    assert!(check.status.success(), "{}", stdout(&check));
    let show = adr_as(dir, &["show", "--all"], &[], session, "");
    let (c, s) = (counts(&stdout(&check)), listed(&stdout(&show)));
    assert_eq!(c, s, "check:\n{}\nshow:\n{}", stdout(&check), stdout(&show));
    c
}

// adr: 0ccc4bce-6254-46cf-9880-1a61973bccf0
// adr: 0b065754-5de8-45ee-8831-7e73629d830f
#[test]
fn the_count_on_each_line_of_check_equals_the_entries_show_lists() {
    let dir = repo_with_each_kind();
    // Plain: one waiting decision, two stale ties, one from-comment.
    let c = assert_counts_equal_the_list(&dir, None, &["check"]);
    assert_eq!(c, [1, 2, 1]);
    // At a commit, the index is read.
    assert_counts_equal_the_list(&dir, None, &["check", "--staged"]);
    // In a planner's session the moves read builder; the counts hold.
    make_planner(&dir, "s1");
    assert_counts_equal_the_list(&dir, Some("s1"), &["check"]);
    let show = adr_as(&dir, &["show", "--all"], &[], Some("s1"), "");
    assert!(
        stdout(&show).contains("builder rewrites"),
        "{}",
        stdout(&show)
    );
    assert!(
        !stdout(&show).contains("agent rewrites"),
        "{}",
        stdout(&show)
    );
}

// adr: 0ccc4bce-6254-46cf-9880-1a61973bccf0
// adr: 0b065754-5de8-45ee-8831-7e73629d830f
#[test]
fn show_bounds_what_waits_at_ten_and_names_the_rest_by_file() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    for n in 0..12 {
        write_test_comment(&dir, &format!("00000000-0000-4000-8000-{:012}", n));
    }
    let check = stdout(&adr(&dir, &["check"], &[], ""));
    assert_eq!(counts(&check), [0, 12, 0], "{}", check);
    let show = stdout(&adr(&dir, &["show"], &[], ""));
    assert_eq!(listed(&show), [0, 10, 0], "{}", show);
    assert!(show.contains("10 of 12; "), "{}", show);
    assert!(show.contains("adr show --all"), "{}", show);
    let all = stdout(&adr(&dir, &["show", "--all"], &[], ""));
    assert_eq!(listed(&all), [0, 12, 0], "{}", all);
}

// adr: 0ccc4bce-6254-46cf-9880-1a61973bccf0
#[test]
fn in_a_satellite_the_count_of_ties_equals_the_entries_show_lists() {
    let (_primary, sat, _id) = satellite_pair();
    let tied: PathBuf = sat.join("tied.txt");
    std::fs::write(
        &tied,
        format!(
            "adr: {}\nadr: {}\n",
            STRAY, "88888888-8888-4888-8888-888888888888"
        ),
    )
    .unwrap();
    assert!(run_git(&sat, &["add", "tied.txt"]).status.success());
    let c = assert_counts_equal_the_list(&sat, None, &["check"]);
    assert_eq!(c, [0, 2, 0]);
    assert_counts_equal_the_list(&sat, None, &["check", "--staged"]);
}
