// What `adr show --neighbours` and the page print under each open question:
// one line for each neighbour brought at the heading step (no word) and at the
// body step (the reader's word), with the agent's line, a view computed from the records and so printed under
// its flag (per "Does a command print under a flag what it computes from the
// records?"). The embedding model and the reader are the fakes; show and the
// page read the records only.

mod common;

use adr::reader;
use adr::record;
use common::*;
use std::path::{Path, PathBuf};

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

/// An installed repository with two terms and one current decision.
fn repo() -> PathBuf {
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
    dir
}

fn write_topic(dir: &Path) {
    let text = format!(
        "# Topic\n{}{}",
        section(H1, &body("one")),
        section(H2, &body("two"))
    );
    std::fs::write(dir.join(REL), text).unwrap();
}

fn show(dir: &Path, envs: &[(&str, &str)]) -> String {
    let out = adr(
        dir,
        &["show", dir.join(REL).to_str().unwrap(), "--neighbours"],
        envs,
        "",
    );
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

/// The lines of `shown` under the question `heading`, up to the next
/// status line or move.
fn under(shown: &str, heading: &str) -> Vec<String> {
    shown
        .lines()
        .skip_while(|l| l.starts_with(' ') || !l.contains(&format!("\"{}\" ", heading)))
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .map(|l| l.trim().to_string())
        .collect()
}

/// The neighbour line's entry of the base decision, a widget term, a paint
/// term and a question of the topic file not yet asked.
fn dec(dir: &Path) -> String {
    format!("decision {} \"{}\" {} (Yes.)", base_id(dir), BASE_Q, BASE)
}
const WIDGET: &str = "term 99999990-9999-9999-9999-999999999999 \"widget\" adrdom/terms.md (A fixture term for tests.)";
const PAINT: &str = "term 99999991-9999-9999-9999-999999999999 \"paint\" adrdom/terms.md (A fixture term for tests.)";
fn unasked(heading: &str) -> String {
    format!("question \"{}\" {} (not asked)", heading, REL)
}

fn base_id(dir: &Path) -> String {
    extract_ids(&std::fs::read_to_string(dir.join(BASE)).unwrap())[0].clone()
}

/// The reader's word for the base decision at the body step of `heading`,
/// written as a newer row than the one the fake reader made.
fn reader_says(dir: &Path, heading: &str, body_word: &str) {
    let rf = record::load(&dir.join(REL)).unwrap();
    let sec = rf
        .sections
        .iter()
        .find(|s| s.heading_text == heading)
        .unwrap();
    let id = base_id(dir);
    let mut new = Vec::new();
    {
        let (hash, word) = (record::body_hash(&rf, sec), body_word);
        let mut row = reader::read_file(dir)
            .rows
            .into_iter()
            .find(|r| r.text_hash == hash && r.neighbour == id)
            .expect("the fake reader's row");
        row.word = word.to_string();
        row.reason = "The reader's reason.".to_string();
        new.push(row);
    }
    reader::append(dir, &new).unwrap();
}

#[test]
fn show_prints_a_line_for_each_neighbour_with_both_words_and_the_agents_line() {
    let dir = repo();
    write_topic(&dir);
    // Nothing is recorded for a question not yet planned: one line; the move
    // that reads them is the file's own, printed once below.
    let shown = show(&dir, &NO_TOOLS);
    for h in [H1, H2] {
        assert_eq!(
            under(&shown, h).last().unwrap(),
            "neighbours: none on record yet",
            "{}",
            shown
        );
    }

    // The heading step is on record, with no word: no neighbour is on a line
    // but the term the depends line names.
    assert!(
        adr(&dir, &["plan", dir.join(REL).to_str().unwrap()], &[], "")
            .status
            .success()
    );
    let shown = show(&dir, &NO_TOOLS);
    let lines = under(&shown, H1);
    assert!(
        lines
            .iter()
            .any(|l| l == &format!("{}: heading; no line", dec(&dir))),
        "{}",
        shown
    );
    assert!(
        lines
            .iter()
            .any(|l| l == &format!("{}: heading; on the depends line", WIDGET)),
        "{}",
        shown
    );
    assert!(
        lines
            .iter()
            .any(|l| l == &format!("{}: heading; no line", PAINT)),
        "{}",
        shown
    );

    // Both steps on record: one line for a neighbour at each step, each with
    // the reader's word and reason and the agent's line.
    plan_record(&dir, REL);
    let shown = show(&dir, &NO_TOOLS);
    let lines = under(&shown, H1);
    assert!(
        lines.iter().any(|l| l
            == &format!(
                "{}: body unrelated; no line; The fake reader's reason.",
                dec(&dir)
            )),
        "{}",
        shown
    );
    assert!(
        lines.iter().any(|l| l
            == &format!(
                "{}: body unrelated; no line; The fake reader's reason.",
                unasked(H2)
            )),
        "{}",
        shown
    );
    assert!(
        !lines.iter().any(|l| l.contains("none on record")),
        "{}",
        shown
    );
    assert_eq!(
        lines.iter().filter(|l| l.starts_with(&dec(&dir))).count(),
        2,
        "{}",
        shown
    );
    assert!(
        lines
            .iter()
            .filter(|l| l.starts_with("decision ") && l.contains(": body "))
            .all(|l| l.ends_with("The fake reader's reason.")),
        "{}",
        shown
    );
    assert!(
        lines
            .iter()
            .filter(|l| l.contains(": heading;"))
            .all(|l| !l.contains("reason")),
        "a heading neighbour has no word and no reason: {}",
        shown
    );

    // The reader's own word at the body step, and a supersedes line.
    reader_says(&dir, H1, "consistent");
    let text = std::fs::read_to_string(dir.join(REL)).unwrap();
    std::fs::write(
        dir.join(REL),
        text.replacen(
            &format!("### {}\ndepends: widget\n", H1),
            &format!("### {}\ndepends: widget\nsupersedes: {}\n", H1, BASE_Q),
            1,
        ),
    )
    .unwrap();
    let shown = show(&dir, &NO_TOOLS);
    let lines = under(&shown, H1);
    assert!(
        lines
            .iter()
            .any(|l| l == &format!("{}: heading; on the supersedes line", dec(&dir))),
        "{}",
        shown
    );
    assert!(
        lines.iter().any(|l| l
            == &format!(
                "{}: body consistent; on the supersedes line; The reader's reason.",
                dec(&dir)
            )),
        "{}",
        shown
    );
    // `--all` prints the same lines under the same flag.
    let all = stdout(&adr(
        &dir,
        &["show", "--all", "--neighbours"],
        &NO_TOOLS,
        "",
    ));
    assert_eq!(under(&all, H1), under(&shown, H1));
}

#[test]
fn an_asked_question_with_no_records_prints_no_neighbour_line() {
    let dir = repo();
    write_topic(&dir);
    approve_record(&dir, REL);
    let shown = show(&dir, &NO_TOOLS);
    assert!(
        under(&shown, H1)
            .iter()
            .any(|l| l.starts_with("decision ") || l.starts_with("term ")),
        "an asked question prints its records: {}",
        shown
    );
    // Planned before the records existed: no rows, and no invented line.
    std::fs::write(dir.join("adrdom/state/reader.tsv"), "").unwrap();
    let shown = show(&dir, &NO_TOOLS);
    assert!(shown.contains(&format!("\"{}\" ", H1)), "{}", shown);
    assert!(!shown.contains("neighbour"), "{}", shown);
}

#[test]
fn the_next_lines_follow_the_planning_steps() {
    let dir = repo();
    let p = dir.join(REL);
    // The moves: every line that is neither a status line nor under one.
    let next = |dir: &Path| -> Vec<String> {
        show(dir, &NO_TOOLS)
            .lines()
            .filter(|l| !l.starts_with([' ', '[', '+', '-']))
            .map(str::to_string)
            .collect()
    };
    std::fs::write(
        &p,
        format!("# Topic\n{}{}", section(H1, ""), section(H2, "")),
    )
    .unwrap();
    // Each step's findings carry the step's move, one per question (per
    // "Does a command compute a move of its own?", aac5c313 A).
    let ends = |lines: &[String], mv: &dyn Fn(&str) -> String| {
        assert!(!lines.is_empty());
        for h in [H1, H2] {
            assert!(
                lines.iter().any(|l| l.ends_with(&format!("; {}", mv(h)))),
                "{} in {:?}",
                h,
                lines
            );
        }
        assert!(
            lines.iter().all(|l| [H1, H2]
                .iter()
                .any(|h| l.ends_with(&format!("; {}", mv(h))))),
            "{:?}",
            lines
        );
    };
    ends(&next(&dir), &|_| format!("agent runs: adr plan {}", REL));
    assert!(adr(&dir, &["plan", p.to_str().unwrap()], &[], "")
        .status
        .success());
    ends(&next(&dir), &|h| {
        format!("agent writes the body of \"{}\" {} (no body)", h, REL)
    });
    // The bodies written over a file with its heading neighbours on record:
    // the bodies are read next.
    write_topic(&dir);
    ends(&next(&dir), &|_| format!("agent runs: adr plan {}", REL));
    plan_record(&dir, REL);
    assert_eq!(next(&dir), vec![format!("owner runs: adr approve {}", REL)]);
}
