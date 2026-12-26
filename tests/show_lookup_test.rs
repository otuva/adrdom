// What `adr show` prints of what it is asked for: with no argument what has a
// move, with arguments the things they name, each whole, or with words the
// questions that hold them. Every run is the real binary on a repository
// built with `approve` and `answer`; the embedding model is the fake one.

mod common;

use common::*;
use std::path::{Path, PathBuf};

const BODY: &str = "\nProblem: the widget breaks.\n\nStandard: plain words.\n\n\
- A) Yes the widget holds.\n  Why: reasons.\n  Costs: costs.\n\
- B) No the widget does not hold.\n  Why: other reasons.\n  Costs: other costs.\n";

fn q(heading: &str) -> String {
    format!("### {}\ndepends: widget\n{}\n", heading, BODY)
}

/// A question whose problem line holds `word` and nothing else of the
/// fixture does.
fn q_with(heading: &str, word: &str) -> String {
    format!(
        "### {}\ndepends: widget\n{}\n",
        heading,
        BODY.replace("the widget breaks", &format!("the widget {} breaks", word))
    )
}

fn commit_all(dir: &Path, message: &str) {
    run_git(dir, &["add", "-A"]);
    let out = run_git(dir, &["commit", "-q", "-m", message]);
    assert!(out.status.success(), "{}", stderr(&out));
}

fn show(dir: &Path, args: &[&str]) -> String {
    let mut all = vec!["show"];
    all.extend_from_slice(args);
    let out = adr(dir, &all, &[], "");
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

fn id_of(path: &Path, heading: &str) -> String {
    let text = std::fs::read_to_string(path).unwrap();
    let at = text.find(&format!("### {}\n", heading)).unwrap();
    extract_ids(&text[at..])[0].clone()
}

fn lines(shown: &str) -> Vec<&str> {
    shown.lines().collect()
}

/// A repository with the widget term approved and the files in `files`, each
/// with its headings approved and asked, committed.
fn repo(files: &[(&str, Vec<String>)]) -> common::TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    for (rel, headings) in files {
        let text: String = headings.iter().map(|h| q(h)).collect();
        let topic = Path::new(rel)
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .to_string();
        write_record(&dir, rel, &format!("# {}\n\n{}", topic, text));
        approve_record(&dir, rel);
    }
    commit_all(&dir, "records");
    dir
}

const GATE: &str = "adrdom/decisions/gate.md";
const ONE: &str = "Is the widget gate open?";
const TWO: &str = "Is the widget gate close?";
const THREE: &str = "Is the widget gate wide?";

/// The gate file with `ONE` answered `A`, `TWO` asked, and `THREE` asked
/// standing on `ONE`; committed. Returns the repository, the file and the
/// identifier of `ONE`.
fn gate() -> (common::TestRepo, PathBuf, String) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let three = format!("### {}\ndepends: {}=A\n{}\n", THREE, ONE, BODY);
    let text = format!("# Gate\n\n{}{}{}", q(ONE), q(TWO), three);
    let path = write_record(&dir, GATE, &text);
    approve_record(&dir, GATE);
    let one = id_of(&path, ONE);
    assert!(adr_answer(&dir, &one, "A").status.success());
    commit_all(&dir, "the gate");
    (dir, path, one)
}

/// Three files of four questions each, all asked.
fn twelve() -> common::TestRepo {
    let files: Vec<(String, Vec<String>)> = ["a", "b", "c"]
        .iter()
        .map(|f| {
            (
                format!("adrdom/decisions/{}.md", f),
                (1..=4)
                    .map(|n| format!("Is the {} widget number {} fine?", f, n))
                    .collect(),
            )
        })
        .collect();
    let refs: Vec<(&str, Vec<String>)> = files
        .iter()
        .map(|(f, hs)| (f.as_str(), hs.clone()))
        .collect();
    repo(&refs)
}

// adr: 0b065754-5de8-45ee-8831-7e73629d830f
// adr: 91c63162-ddba-43de-a5fd-f595b0170209
//
// With no argument show prints what has a move: the question an answer is
// for, with the body the owner answers, then the move; no current decision
// is listed.
#[test]
fn show_with_no_argument_prints_what_has_a_move() {
    let (dir, path, one) = gate();
    let two = id_of(&path, TWO);
    let shown = show(&dir, &[]);
    let ls = lines(&shown);
    let entry = ls
        .iter()
        .position(|l| l.starts_with(&format!("{} \"{}\" {} (asked @", &two[..8], TWO, GATE)))
        .unwrap_or_else(|| panic!("{}", shown));
    assert!(
        ls[entry + 1].contains("Problem: the widget breaks."),
        "{}",
        shown
    );
    let answer = ls
        .iter()
        .position(|l| l.starts_with(&format!("owner runs: adr answer {}@", two)))
        .unwrap_or_else(|| panic!("{}", shown));
    assert!(
        entry < answer,
        "the question stands before its move: {}",
        shown
    );
    assert!(
        !ls.iter().any(|l| l.starts_with(&one[..8])),
        "no current decision is listed: {}",
        shown
    );
}

// adr: f699dd2d-cb01-4d32-85de-7fd3ddec7165
//
// A run that finds nothing says so in one line.
#[test]
fn show_with_nothing_to_move_prints_one_line_saying_so() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    commit_all(&dir, "terms");
    assert_eq!(show(&dir, &[]), "nothing has a move\n");
}

// adr: 7ed5147d-a851-4353-a3d4-f5eea88f1d6d
// adr: f699dd2d-cb01-4d32-85de-7fd3ddec7165
//
// Ten moves, then one line with the count per file and the command for the
// rest; `--all` prints every move and no such line.
#[test]
fn show_prints_ten_moves_then_the_count_per_file_and_the_command_for_the_rest() {
    let dir = twelve();
    let shown = show(&dir, &[]);
    let answers = shown
        .lines()
        .filter(|l| l.starts_with("owner runs: adr answer"))
        .count();
    assert_eq!(answers, 10, "{}", shown);
    assert_eq!(
        shown.lines().last().unwrap(),
        "10 of 12; adrdom/decisions/a.md 4, adrdom/decisions/b.md 4, adrdom/decisions/c.md 4; adr show --all",
        "{}",
        shown
    );
    let all = show(&dir, &["--all"]);
    let answers = all
        .lines()
        .filter(|l| l.starts_with("owner runs: adr answer"))
        .count();
    assert_eq!(answers, 12, "{}", all);
    assert!(!all.contains(" of 12;"), "{}", all);
}

// adr: 8de020ad-a554-4b3a-82f5-9b0ddd254c39
// adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
// adr: a5503032-f7f1-45a2-874a-5580d1211d37
//
// A question named by its identifier prints whole: its entry on one line
// when piped, its text as the file holds it with the option picked marked,
// what it stands on and what stands on it.
#[test]
fn a_question_named_by_its_identifier_prints_whole() {
    let (dir, path, one) = gate();
    let three = id_of(&path, THREE);
    let shown = show(&dir, &[&one]);
    let ls = lines(&shown);
    assert_eq!(
        ls[0],
        format!("{} \"{}\" {} (Yes the widget holds.)", one, ONE, GATE),
        "{}",
        shown
    );
    assert!(ls.contains(&"  * - A) Yes the widget holds."), "{}", shown);
    // The option binds; its Why and Costs explain it and carry no mark.
    assert!(ls.contains(&"      Why: reasons."), "{}", shown);
    assert!(ls.contains(&"      Costs: costs."), "{}", shown);
    assert_eq!(
        ls[1], "the decision is the option the owner picked; the rest explains it",
        "{}",
        shown
    );
    assert!(
        ls.contains(&"    - B) No the widget does not hold."),
        "{}",
        shown
    );
    assert!(ls.contains(&"    Problem: the widget breaks."), "{}", shown);
    let on = ls.iter().position(|l| *l == "stands on:").expect(&shown);
    assert!(
        ls[on + 1].starts_with("  ") && ls[on + 1].contains("\"widget\" adrdom/terms.md"),
        "{}",
        shown
    );
    let on_it = ls.iter().position(|l| *l == "stands on it:").expect(&shown);
    assert!(
        ls[on_it + 1].starts_with(&format!("  {} \"{}\" {}", &three[..8], THREE, GATE)),
        "{}",
        shown
    );
    assert!(
        !ls.iter()
            .any(|l| l.starts_with("**Answer:**") || l.starts_with("depends:")),
        "{}",
        shown
    );
    let whole_three = show(&dir, &[&three]);
    let ls = lines(&whole_three);
    let on = ls
        .iter()
        .position(|l| *l == "stands on:")
        .expect(&whole_three);
    assert!(
        ls[on + 1].starts_with(&format!("  {} \"{}\"", &one[..8], ONE)),
        "a question stands on a question: {}",
        whole_three
    );
    assert!(
        ls[on + 1].ends_with(" =A"),
        "the answer set of the depends entry stays: {}",
        whole_three
    );
    // An entry written without a set prints none.
    assert!(!shown.contains(" =A"), "{}", shown);
}

// adr: 8de020ad-a554-4b3a-82f5-9b0ddd254c39
//
// The whole form names the blame file on a `blame:` line as the file form
// does, never by its identifier.
#[test]
fn the_whole_form_names_the_blame_file_on_its_blame_line() {
    let dir = widget_repo();
    let rows = "1-1\tdecision\n2-2\tdetail\n";
    let blame = approved_blame_file(&dir, "x", "docs/x.md", "one\ntwo\n", rows);
    let blame_id = id_line_of(&blame);
    let topic = "adrdom/decisions/gate.md";
    let path = write_record(
        &dir,
        topic,
        &gate_topic("Does the widget gate open?", "blame: x 1-1\n"),
    );
    approve_record(&dir, topic);
    let id = id_of(&path, "Does the widget gate open?");
    assert!(std::fs::read_to_string(&path).unwrap().contains(&blame_id));
    let shown = show(&dir, &[&id]);
    assert!(shown.contains("  blame: x 1-1"), "{}", shown);
    assert!(!shown.contains(&blame_id), "{}", shown);
}

// adr: d6281523-7525-41ec-8cb5-ab10eb345d44
//
// The opening of an identifier, a heading in any case, a term, a topic and a
// file each name a thing; several arguments print each in order.
#[test]
fn every_name_a_thing_has_finds_it_and_several_print_each() {
    let (dir, path, one) = gate();
    let two = id_of(&path, TWO);
    let by_id = show(&dir, &[&one]);
    assert_eq!(
        show(&dir, &[&one[..8]]),
        by_id,
        "the opening of an identifier"
    );
    assert_eq!(
        show(&dir, &[&ONE.to_lowercase()]),
        by_id,
        "the heading, any case"
    );
    let term = show(&dir, &["widget"]);
    assert!(
        term.starts_with("99999999-9999-9999-9999-999999999999 \"widget\" adrdom/terms.md ("),
        "{}",
        term
    );
    assert_eq!(show(&dir, &["Widget"]), term, "a term in any case");
    let topic = show(&dir, &["gate"]);
    assert!(
        topic.starts_with("[approved] Gate (adrdom/decisions/gate.md)\n"),
        "{}",
        topic
    );
    assert!(
        topic.contains(&format!("\n{} \"{}\" (asked @", &two[..8], TWO)),
        "{}",
        topic
    );
    assert_eq!(show(&dir, &[GATE]), topic, "the file");
    let both = show(&dir, &[&two[..8], &one]);
    let at_two = both.find(&format!("{} \"{}\"", two, TWO)).expect(&both);
    let at_one = both.find(&format!("{} \"{}\"", one, ONE)).expect(&both);
    assert!(at_two < at_one, "each whole, in the order given: {}", both);
    assert!(both.contains("  * - A) Yes the widget holds."), "{}", both);
}

// adr: d6281523-7525-41ec-8cb5-ab10eb345d44
//
// An identifier given with its own opening prints the thing once.
#[test]
fn a_thing_named_twice_prints_once() {
    let (dir, _, one) = gate();
    let once = show(&dir, &[&one]);
    assert_eq!(show(&dir, &[&one, &one[..8]]), once);
}

// adr: d6281523-7525-41ec-8cb5-ab10eb345d44
//
// An argument that names a term and a topic file prints both, the term whole
// first and the file form after, so neither hides the other.
#[test]
fn an_argument_naming_a_term_and_a_topic_prints_both() {
    let dir = repo(&[("adrdom/decisions/widget.md", vec![ONE.to_string()])]);
    let shown = show(&dir, &["widget"]);
    let term = shown
        .find("99999999-9999-9999-9999-999999999999 \"widget\" adrdom/terms.md (")
        .expect(&shown);
    let file = shown
        .find("[approved] widget (adrdom/decisions/widget.md)")
        .expect(&shown);
    assert!(term < file, "{}", shown);
}

// adr: ca2ec4d5-78d5-4013-93b4-1b7d19b0d521
//
// Words with no alphanumeric token match nothing and have nothing to be near:
// the one line alone.
#[test]
fn words_with_no_token_print_the_one_line_and_no_near_decisions() {
    let (dir, _, _) = gate();
    assert_eq!(show(&dir, &["???"]), "no question holds ???\n");
}

// adr: 414b7128-b4ca-4875-89ee-876ccc5753bb
//
// A superseded question is named by its identifier alone: no opening of it,
// no heading and no word finds it, and its identifier prints it with what
// replaced it.
#[test]
fn a_superseded_question_is_named_by_its_identifier_alone() {
    let (dir, path, one) = gate();
    let two = id_of(&path, TWO);
    append_ledger_row_at(&dir, "superseded", &one, "-", &two, "2099-01-01T00:00:00Z");
    let shown = show(&dir, &[&one]);
    let ls = lines(&shown);
    assert_eq!(
        ls[0],
        format!("{} \"{}\" {} (superseded)", one, ONE, GATE),
        "{}",
        shown
    );
    let by = ls.iter().position(|l| *l == "replaced by:").expect(&shown);
    assert!(
        ls[by + 1].starts_with(&format!("  {} \"{}\"", &two[..8], TWO)),
        "{}",
        shown
    );
    for arg in [&one[..8], ONE] {
        let shown = show(&dir, &[arg]);
        assert!(
            !shown.contains(&format!("{} \"{}\"", &one[..8], ONE)),
            "{}: {}",
            arg,
            shown
        );
    }
    let words = show(&dir, &["open"]);
    assert!(!words.contains(&one[..8]), "no word finds it: {}", words);
}

// adr: 87e93b8e-885a-4ab0-ad9d-62aa658fdbc6
// adr: 91c4dfbb-618e-42ef-a901-617c7ef21f0d
//
// Words match whole words of the heading, the option and the body, more words
// and the heading first; an answered question found by its body alone prints
// the line that holds the word.
#[test]
fn words_find_a_question_by_heading_option_or_body_and_print_the_line_of_a_body_match() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let text = format!(
        "# Gate\n\n{}{}{}",
        q_with("Is the gate open?", "zebra"),
        q("Is the zebra gate close?"),
        q("Is the gate wide?"),
    );
    let path = write_record(&dir, GATE, &text);
    approve_record(&dir, GATE);
    let by_body = id_of(&path, "Is the gate open?");
    let by_heading = id_of(&path, "Is the zebra gate close?");
    assert!(adr_answer(&dir, &by_body, "A").status.success());
    assert!(adr_answer(&dir, &by_heading, "A").status.success());
    commit_all(&dir, "the gate");
    let shown = show(&dir, &["zebra"]);
    let ls = lines(&shown);
    // A line of a body is printed, so what binds is said above the matches.
    assert_eq!(
        ls[0], "the decision is the option the owner picked; the rest explains it",
        "{}",
        shown
    );
    assert!(
        ls[1].starts_with(&format!(
            "{} \"Is the zebra gate close?\"",
            &by_heading[..8]
        )),
        "the heading first: {}",
        shown
    );
    let body_at = ls
        .iter()
        .position(|l| l.starts_with(&format!("{} \"Is the gate open?\"", &by_body[..8])))
        .expect(&shown);
    assert_eq!(
        ls[body_at + 1],
        "  Problem: the widget zebra breaks.",
        "{}",
        shown
    );
    let wide = id_of(&path, "Is the gate wide?");
    assert!(
        !ls.iter().any(|l| l.starts_with(&wide[..8])),
        "a question with none of the words is no match: {}",
        shown
    );
    assert!(
        !ls[2].starts_with("  Problem"),
        "a match in the heading prints no line: {}",
        shown
    );
    // Whole words only, any case, any of the words.
    assert!(show(&dir, &["zebras"]).starts_with("no question holds zebras"));
    let both = show(&dir, &["WIDE", "zebra"]);
    assert!(both.contains("\"Is the gate wide?\""), "{}", both);
    assert!(both.contains("\"Is the zebra gate close?\""), "{}", both);
}

// adr: ca2ec4d5-78d5-4013-93b4-1b7d19b0d521
//
// Words that match nothing print one line saying so, then the three
// decisions nearest by embedding under a line that marks them near.
#[test]
fn words_that_match_nothing_print_one_line_then_the_three_nearest_decisions() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let headings = [
        "Is the gate a?",
        "Is the gate b?",
        "Is the gate c?",
        "Is the gate d?",
    ];
    let text: String = headings.iter().map(|h| q(h)).collect();
    let path = write_record(&dir, GATE, &format!("# Gate\n\n{}", text));
    approve_record(&dir, GATE);
    for h in headings {
        assert!(adr_answer(&dir, &id_of(&path, h), "A").status.success());
    }
    commit_all(&dir, "the gate");
    let shown = show(&dir, &["quokka", "wombat"]);
    let ls = lines(&shown);
    assert_eq!(ls[0], "no question holds quokka or wombat", "{}", shown);
    assert!(ls[1].starts_with("near"), "{}", shown);
    assert_eq!(ls.len(), 5, "three entries under the line: {}", shown);
    for l in &ls[2..] {
        assert!(
            l.starts_with("  ") && l.contains(&format!(" {} (Yes the widget holds.)", GATE)),
            "{}",
            shown
        );
    }
}

// adr: 7ed5147d-a851-4353-a3d4-f5eea88f1d6d
//
// Words that match more than ten questions print ten and the count per file
// with the command for the rest, the words in it; `--all` prints every
// match.
#[test]
fn words_print_ten_matches_then_the_count_and_the_command_for_the_rest() {
    let dir = twelve();
    let shown = show(&dir, &["breaks"]);
    assert_eq!(
        shown.lines().filter(|l| l.contains("(asked @")).count(),
        10,
        "{}",
        shown
    );
    assert_eq!(
        shown.lines().last().unwrap(),
        "10 of 12; adrdom/decisions/a.md 4, adrdom/decisions/b.md 4, adrdom/decisions/c.md 4; adr show --all breaks",
        "{}",
        shown
    );
    let all = show(&dir, &["--all", "breaks"]);
    assert_eq!(
        all.lines().filter(|l| l.contains("(asked @")).count(),
        12,
        "{}",
        all
    );
    assert!(!all.contains(" of 12;"), "{}", all);
}

// adr: 0b065754-5de8-45ee-8831-7e73629d830f
// adr: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
//
// The flags that listed decisions, dependents and superseded questions are
// gone: a question asked for whole or a decision found by a word prints
// what they printed.
#[test]
fn the_flags_of_the_old_listing_are_refused() {
    let (dir, _, _) = gate();
    for flag in ["--ids", "--dependents", "--superseded"] {
        let out = adr(&dir, &["show", flag], &[], "");
        assert_eq!(out.status.code(), Some(2), "{}: {}", flag, stderr(&out));
    }
}

// adr: 39745cad-29da-4e1a-8d45-88d41511f2e0
// adr: 91c63162-ddba-43de-a5fd-f595b0170209
// adr: 123402f4-314a-4b16-9cb9-47444db8f4b2
//
// A decision asked for whole prints its own build move, with the path of the
// planner note for it, and reads the ties of what it prints alone: a decision
// beside it that no test names has no move there.
#[test]
fn a_decision_asked_for_whole_prints_its_own_build_move_and_no_other() {
    let (dir, path, one) = gate();
    let two = id_of(&path, TWO);
    assert!(adr_answer(&dir, &two, "A").status.success());
    commit_all(&dir, "both answered");
    let note = dir.join("adrdom/notes/handoff/build.md");
    std::fs::create_dir_all(note.parent().unwrap()).unwrap();
    std::fs::write(&note, format!("decisions: {}\n", one)).unwrap();
    let shown = show(&dir, &[&one]);
    let builds: Vec<&str> = shown.lines().filter(|l| l.contains(" builds ")).collect();
    assert_eq!(builds.len(), 1, "{}", shown);
    assert!(builds[0].contains(ONE), "{}", shown);
    assert!(
        builds[0].ends_with(", with adrdom/notes/handoff/build.md"),
        "{}",
        shown
    );
    write_test_comment(&dir, &one);
    let tested = show(&dir, &[&one]);
    assert!(
        !tested.contains(" builds "),
        "a tie of its own clears the move: {}",
        tested
    );
}

// adr: 7e248514-25f8-46ed-936e-2849cd27cf86
//
// In a satellite the first line names the directory the record was read
// from, and a decision of the primary is printed whole.
#[test]
fn show_in_a_satellite_prints_the_record_line_first() {
    let (primary, satellite, id) = satellite_pair();
    let shown = show(&satellite, &[&id]);
    let ls = lines(&shown);
    assert!(ls[0].starts_with("record: "), "{}", shown);
    assert!(
        ls[0].contains(primary.file_name().unwrap().to_str().unwrap()),
        "{}",
        shown
    );
    assert!(ls[1].starts_with(&format!("{} \"", id)), "{}", shown);
}
