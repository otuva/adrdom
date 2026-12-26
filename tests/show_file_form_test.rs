// What `adr show` prints of a topic file: each question as its entry, what
// the move on it reads, what the file holds beyond its latest approval
// marked, the reader's word under a question not yet answered, and the
// computed views under their flags. The embedding model and the reader are
// the fakes; the reader's rows are then set to the words the test wants.

mod common;

use adr::reader;
use adr::record;
use common::*;
use std::path::Path;

const REL: &str = "adrdom/decisions/topic.md";
const BASE: &str = "adrdom/decisions/base.md";
const BASE_Q: &str = "Does the base hold?";
const H1: &str = "Does the first widget glow?";
const H2: &str = "Does the second widget glow?";
const NO_TOOLS: [(&str, &str); 2] = [("ADR_NO_MODEL", "1"), ("ADR_NO_READER", "1")];

fn body(n: &str) -> String {
    format!(
        "\nProblem: problem {n}.\n\nStandard: standard {n}.\n\n- A) Yes.\n  Why: w.\n  Costs: c.\n- B) No.\n  Why: w.\n  Costs: c.\n",
        n = n
    )
}

fn section(heading: &str, body: &str) -> String {
    format!("\n### {}\ndepends: widget\n{}", heading, body)
}

/// A repository with two terms, one current decision, and the topic file
/// planned, its reader rows set: the base decision `closes B`, the other
/// question `same`, one term `inconsistent`, the other term `consistent`.
fn repo() -> common::TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["widget", "paint"]);
    let base = write_record(
        &dir,
        BASE,
        &format!("# Base\n{}", section(BASE_Q, &body("base widget"))),
    );
    approve_record(&dir, BASE);
    let id = extract_ids(&std::fs::read_to_string(&base).unwrap())[0].clone();
    assert!(adr_answer(&dir, &id, "A").status.success());
    let text = format!(
        "# Topic\n{}{}",
        section(H1, &body("one")),
        section(H2, &body("two"))
    );
    std::fs::write(dir.join(REL), text).unwrap();
    assert!(
        adr(&dir, &["plan", dir.join(REL).to_str().unwrap()], &[], "")
            .status
            .success()
    );
    plan_record(&dir, REL);
    reader_says(&dir, &id);
    approve_record(&dir, REL);
    dir
}

/// Newer rows at the body of H1 than the fake reader's, with the words the
/// tests read.
fn reader_says(dir: &Path, base_id: &str) {
    let rf = record::load(&dir.join(REL)).unwrap();
    let sec = rf.sections.iter().find(|s| s.heading_text == H1).unwrap();
    let hash = record::body_hash(&rf, sec);
    let mut new = Vec::new();
    let mut terms: Vec<String> = Vec::new();
    let mut rows: Vec<reader::Row> = reader::read_file(dir)
        .rows
        .into_iter()
        .filter(|r| r.text_hash == hash)
        .collect();
    rows.sort_by(|a, b| a.neighbour.cmp(&b.neighbour));
    for mut row in rows {
        let other = row.neighbour != base_id && !row.neighbour.starts_with("text:");
        if other {
            terms.push(row.neighbour.clone());
        }
        row.word = if row.neighbour == base_id {
            "closes B"
        } else if row.neighbour.starts_with("text:") {
            "same"
        } else if terms.len() == 1 {
            "inconsistent"
        } else {
            "consistent"
        }
        .to_string();
        row.reason = format!("Reason for {}.", row.word);
        new.push(row);
    }
    assert!(new.len() >= 3, "the fake reader's rows: {:?}", new);
    reader::append(dir, &new).unwrap();
}

fn plain(dir: &Path, args: &[&str]) -> String {
    let mut all = vec!["show"];
    all.extend_from_slice(args);
    let out = adr(dir, &all, &NO_TOOLS, "");
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

fn lines(shown: &str) -> Vec<&str> {
    shown.lines().collect()
}

// adr: 91c63162-ddba-43de-a5fd-f595b0170209
// adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
//
// A topic file prints each question as its entry; what the move on it reads
// stands under it: the body of an asked question, the lines approve reads.
#[test]
fn a_file_prints_each_question_as_an_entry_with_what_its_move_reads() {
    let dir = repo();
    let shown = plain(&dir, &[REL]);
    let ls = lines(&shown);
    assert_eq!(
        ls[0], "[approved] Topic (adrdom/decisions/topic.md)",
        "{}",
        shown
    );
    let first = ls
        .iter()
        .position(|l| l.contains(&format!(" \"{}\" {} (asked @", H1, REL)))
        .expect(&shown);
    assert!(
        ls[first].split(' ').next().unwrap().len() == 36,
        "{}",
        shown
    );
    assert_eq!(ls[first + 1], "  depends: widget", "{}", shown);
    assert_eq!(ls[first + 2], "  Problem: problem one.", "{}", shown);
    assert!(
        ls.iter().any(|l| l.starts_with("owner runs: adr answer")),
        "{}",
        shown
    );
}

// adr: 852f2fcc-e9d5-422c-aa2c-b962f926281d
// adr: 8de020ad-a554-4b3a-82f5-9b0ddd254c39
//
// An answered question prints as its entry alone in the listing of its file;
// its reference lines print when it is asked for whole.
#[test]
fn an_answered_questions_reference_lines_print_only_when_it_is_asked_for_whole() {
    let dir = repo();
    let listed = plain(&dir, &[BASE]);
    let ls = lines(&listed);
    assert_eq!(
        ls.len(),
        5,
        "the status line, the topic summary, what binds, the entry, the move: {}",
        listed
    );
    assert!(ls[3].ends_with(" (Yes.)"), "{}", listed);
    assert!(!listed.contains("depends:"), "{}", listed);
    let whole = plain(&dir, &[BASE_Q]);
    assert!(whole.contains("\nstands on:\n"), "{}", whole);
    assert!(whole.contains("\"widget\" adrdom/terms.md"), "{}", whole);
}

// adr: a99d89df-824d-46aa-8966-63301dfc429f
//
// What a file holds beyond its latest approval is marked: a question new
// since it, the lines of a question changed, and the approval that signs
// them is the move, with the entries it reads printed in a bare run.
#[test]
fn a_file_prints_what_it_holds_beyond_its_latest_approval_marked() {
    let dir = repo();
    let path = dir.join(REL);
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(&section("Does the third widget glow?", &body("three")));
    std::fs::write(&path, text).unwrap();
    let shown = plain(&dir, &[REL]);
    let ls = lines(&shown);
    assert!(ls[0].starts_with("[changed] Topic"), "{}", shown);
    let new = ls
        .iter()
        .position(|l| {
            *l == "+ \"Does the third widget glow?\" adrdom/decisions/topic.md (not asked)"
        })
        .unwrap_or_else(|| panic!("{}", shown));
    assert_eq!(ls[new + 1], "  + depends: widget", "{}", shown);
    assert!(
        ls[new + 2].starts_with("  + Problem: problem three."),
        "{}",
        shown
    );
    // Planned, the move is the owner's approval and the bare run prints
    // what it reads: the file's status and the entries beyond the latest
    // approval, the answered ones left out.
    plan_record(&dir, REL);
    let bare = plain(&dir, &[]);
    let bl = lines(&bare);
    assert_eq!(
        bl[0], "[changed] Topic (adrdom/decisions/topic.md)",
        "{}",
        bare
    );
    assert!(
        bl.iter()
            .any(|l| l.starts_with("+ \"Does the third widget glow?\"")),
        "{}",
        bare
    );
    assert!(
        bl.contains(&"owner runs: adr approve adrdom/decisions/topic.md"),
        "{}",
        bare
    );
}

// adr: 4e2c1edd-abb0-48a2-a396-6facfcaf2de5
//
// The reader's word `inconsistent`, `same` or `closes` with its letter
// stands under a question not yet answered; every word with its reason
// stands under `--reader`.
#[test]
fn the_readers_marked_words_stand_under_a_question_and_all_of_them_under_the_flag() {
    let dir = repo();
    let shown = plain(&dir, &[REL]);
    let ls = lines(&shown);
    let first = ls.iter().position(|l| l.contains(H1)).unwrap();
    let under: Vec<&str> = ls[first + 1..]
        .iter()
        .take_while(|l| l.starts_with("  "))
        .cloned()
        .filter(|l| l.starts_with("  ["))
        .collect();
    // Each neighbour by its entry: its identifier, name and file, then its
    // option or status.
    let words: Vec<(&str, &str)> = [
        ("  [inconsistent] ", "\"widget\" adrdom/terms.md ("),
        (
            "  [closes B] ",
            "\"Does the base hold?\" adrdom/decisions/base.md (",
        ),
        (
            "  [same] ",
            "\"Does the second widget glow?\" adrdom/decisions/topic.md (",
        ),
    ]
    .to_vec();
    assert_eq!(under.len(), words.len(), "{}", shown);
    for (line, (word, entry)) in under.iter().zip(&words) {
        assert!(
            line.starts_with(word) && line.contains(entry),
            "{}: {}",
            line,
            shown
        );
    }
    assert!(!shown.contains("[consistent]"), "{}", shown);
    let all = plain(&dir, &[REL, "--reader"]);
    let all_lines = lines(&all);
    let reason_after = |word: &str, entry: &str, reason: &str| {
        let at = all_lines
            .iter()
            .position(|l| l.starts_with(word) && l.contains(entry))
            .unwrap_or_else(|| panic!("{}{}: {}", word, entry, all));
        assert_eq!(all_lines[at + 1], reason, "{}", all);
    };
    reason_after(
        "  [consistent] ",
        "\"paint\" adrdom/terms.md (",
        "    Reason for consistent.",
    );
    reason_after(
        "  [same] ",
        "\"Does the second widget glow?\" adrdom/decisions/topic.md (",
        "    Reason for same.",
    );
    let whole = plain(&dir, &[H1]);
    assert!(
        whole.lines().any(|l| l.starts_with("  [closes B] ")
            && l.contains("\"Does the base hold?\" adrdom/decisions/base.md (")),
        "{}",
        whole
    );
}

// adr: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
//
// The neighbours of a question are a computed view: they print under
// `--neighbours` and not otherwise.
#[test]
fn the_neighbours_of_a_question_print_under_their_flag_alone() {
    let dir = repo();
    let plain_run = plain(&dir, &[REL]);
    assert!(!plain_run.contains("; no line"), "{}", plain_run);
    let base = extract_ids(&std::fs::read_to_string(dir.join(BASE)).unwrap())[0].clone();
    let line = format!(
        "  decision {} \"{}\" {} (Yes.): heading; no line",
        base, BASE_Q, BASE
    );
    let flagged = plain(&dir, &[REL, "--neighbours"]);
    assert!(flagged.contains(&line), "{}", flagged);
    let whole = plain(&dir, &[H1, "--neighbours"]);
    assert!(whole.contains(&line), "{}", whole);
}
