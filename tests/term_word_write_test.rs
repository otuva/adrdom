// The section the tool writes for a decision in another word: what it is, how
// the tool knows it, and the one rule that judges it.
mod common;

use common::*;
use std::path::{Path, PathBuf};

const FIRST: &str = "1.1 What is the choice?";
const SECOND: &str = "1.2 What is the other choice?";

fn terms_text(decision_aliases: &str, extra_lines: &str) -> String {
    format!(
        "# Terms\n\n\
## decision\n\
id: 11111111-1111-1111-1111-111111111111\n\
definition: A resolution reached by the owner.\n\
aliases: {decision_aliases}\n\
{extra_lines}"
    )
}

fn question(heading: &str, claim: &str) -> String {
    question_on(heading, claim, "decision")
}

fn question_on(heading: &str, claim: &str, depends: &str) -> String {
    format!(
        "### {heading}\ndepends: {depends}\n\nProblem: the claim is unclear.\n\nStandard: plain words.\n\n- A) {claim}\n  Why: reasons.\n  Costs: costs.\n- B) Not so.\n  Why: other reasons.\n  Costs: other costs.\n\n"
    )
}

/// A repository whose terms file (the term `decision` with the aliases
/// `choice` and `pick`) is approved and holds a line putting `pick` in
/// place of `choice`, and whose questions `texts` are answered A, in
/// order. Returns the repository, the topic file and the terms file.
fn setup_with(texts: &[String]) -> (TestRepo, PathBuf, PathBuf) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", &terms_text("choice, pick", ""));
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    let text = format!("# Example\n\nContext prose.\n\n{}", texts.concat());
    let record = write_record(&dir, "adrdom/decisions/example.md", &text);
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    for id in extract_ids(&std::fs::read_to_string(&record).unwrap()) {
        assert!(adr_answer(&dir, &id, "A").status.success());
    }
    std::fs::write(&terms, terms_text("pick", "replaced: choice = pick\n")).unwrap();
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    // The entry waited for `adr plan`, which wrote the section of each
    // decision it reaches (b23d52fe A); the tests below write the sections
    // by hand, to hold them to what the tool writes, so the tool's go.
    let led = adr::ledger::read(&dir.join("adrdom/state/ledger.tsv"));
    let rf = adr::record::load(&record).unwrap();
    let mut lines = rf.lines.clone();
    for sec in rf.sections.iter().rev() {
        if adr::status::written_by_tool(&led, &rf, sec).is_some() {
            lines.drain(sec.start..sec.end);
        }
    }
    std::fs::write(&record, lines.join("\n")).unwrap();
    (dir, record, terms)
}

/// `setup_with` four questions, each pairing `choice` and standing on the
/// one term (the most one question holds).
fn setup() -> (TestRepo, PathBuf, PathBuf) {
    setup_with(&[
        question(FIRST, "The choice is final."),
        question(SECOND, "The other choice is final."),
        question(
            "1.3 What is the third choice?",
            "The third choice is final.",
        ),
        question(
            "1.4 What is the fourth choice?",
            "The fourth choice is final.",
        ),
    ])
}

const NEW_ID: &str = "99999999-9999-4999-8999-999999999999";

/// The topic file with, right after each decision whose heading is in
/// `of`, the section the tool writes for it (as the lines `rewrite` gives),
/// under the identifier given with the heading.
fn with_written_sections(record: &Path, terms: &Path, of: &[(&str, &str)]) -> String {
    let rf = adr::record::load(record).unwrap();
    let tf = adr::terms::load(terms).unwrap();
    let line = &tf.terms[0].replaced[0];
    let mut lines = rf.lines.clone();
    let mut found: Vec<(usize, Vec<String>)> = of
        .iter()
        .map(|(heading, id)| {
            let sec = rf
                .sections
                .iter()
                .find(|s| s.heading_text == *heading)
                .unwrap();
            let mut written = adr::terms::rewrite(
                &rf.lines,
                sec,
                &[(&tf.terms[0], line)],
                &adr::terms::phrases_of(&tf.terms),
                id,
            );
            written.push(String::new());
            (sec.end, written)
        })
        .collect();
    found.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    for (at, written) in found {
        lines.splice(at..at, written);
    }
    lines.join("\n")
}

fn with_written_section(record: &Path, terms: &Path, heading: &str) -> String {
    with_written_sections(record, terms, &[(heading, NEW_ID)])
}

fn ledger_has_id(dir: &Path, id: &str) -> bool {
    std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv"))
        .unwrap()
        .lines()
        .any(|l| l.split('\t').nth(2) == Some(id))
}

// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
// adr: 45dde93e-9b20-4c87-a111-f41ece03a44a
#[test]
fn a_section_the_tool_wrote_passes_check_and_is_never_asked() {
    let (dir, record, terms) = setup();
    let text = with_written_section(&record, &terms, FIRST);
    assert!(text.contains("### 1.1 What is the pick?"), "{}", text);
    std::fs::write(&record, &text).unwrap();

    let out = adr(&dir, &["check"], &[], "");
    assert!(out.status.success(), "{}{}", stdout(&out), stderr(&out));

    // Approve takes the file and asks nothing of the section.
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(!ledger_has_id(&dir, NEW_ID) || !ledger_asked(&dir, NEW_ID));
    let out = adr(&dir, &["check"], &[], "");
    assert!(out.status.success(), "{}{}", stdout(&out), stderr(&out));
}

fn ledger_asked(dir: &Path, id: &str) -> bool {
    std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv"))
        .unwrap()
        .lines()
        .any(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            f.get(2) == Some(&id) && f.get(1) == Some(&"asked")
        })
}

// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
#[test]
fn a_hand_edit_of_the_section_fails_check_and_approve_with_the_move_that_clears_it() {
    let (dir, record, terms) = setup();
    let text = with_written_section(&record, &terms, FIRST);
    // One word of the option changed by hand.
    let edited = text.replacen("- A) The pick is final.", "- A) The pick is not final.", 1);
    assert_ne!(edited, text);
    std::fs::write(&record, &edited).unwrap();

    let out = adr(&dir, &["check"], &[], "");
    let said = format!("{}{}", stdout(&out), stderr(&out));
    assert!(!out.status.success(), "{}", said);
    let rel = "adrdom/decisions/example.md";
    let move_line = format!("agent removes the section, then runs: adr plan {}", rel);
    assert!(said.contains(&move_line), "{}", said);

    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    let said = stderr(&out);
    assert!(!out.status.success(), "{}", said);
    assert!(said.contains(&move_line), "{}", said);
    assert!(!ledger_has_id(&dir, NEW_ID));
}

// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
#[test]
fn a_section_no_line_reaches_any_more_fails_check() {
    let (dir, record, terms) = setup();
    std::fs::write(&record, with_written_section(&record, &terms, FIRST)).unwrap();
    // The word is back in the entry and the line is gone from it: no line
    // reaches the decision, so nothing the tool writes matches.
    std::fs::write(&terms, terms_text("choice, pick", "")).unwrap();
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    let out = adr(&dir, &["check"], &[], "");
    let said = format!("{}{}", stdout(&out), stderr(&out));
    assert!(!out.status.success(), "{}", said);
    assert!(said.contains("not what the tool writes"), "{}", said);
}

// adr: e4a046f8-7dbd-4595-8dea-0b69706c0e91
#[test]
fn the_decision_stays_current_and_in_force_beside_its_section() {
    let (dir, record, terms) = setup();
    let rf = adr::record::load(&record).unwrap();
    let old_id = rf
        .sections
        .iter()
        .find(|s| s.heading_text == FIRST)
        .and_then(|s| s.id.clone())
        .unwrap();
    std::fs::write(&record, with_written_section(&record, &terms, FIRST)).unwrap();

    let shown = stdout(&adr(&dir, &["show", &old_id], &[], ""));
    assert!(shown.contains("agent builds"), "{}", shown);
    assert!(!shown.contains("superseded"), "{}", shown);
    let led = adr::ledger::read(&dir.join("adrdom/state/ledger.tsv"));
    assert!(adr::state::is_current(&led, &old_id));
    assert!(!ledger_has_id(&dir, NEW_ID));

    // The section reads as not asked wherever a status is printed.
    let shown = stdout(&adr(
        &dir,
        &["show", "adrdom/decisions/example.md"],
        &[],
        "",
    ));
    assert!(shown.contains("1.1 What is the pick?"), "{}", shown);
    assert!(shown.contains("not asked"), "{}", shown);
    assert!(!shown.contains("asked @"), "{}", shown);
}

// adr: 45dde93e-9b20-4c87-a111-f41ece03a44a
#[test]
fn the_section_changes_no_count_a_bound_reads() {
    // Four answered questions stand on the term, and a fifth, new one is
    // over the bound with or without the section beside the first.
    let texts = [
        question(FIRST, "The choice is final."),
        question(SECOND, "The other choice is final."),
        question(
            "1.3 What is the third choice?",
            "The third choice is final.",
        ),
        question(
            "1.4 What is the fourth choice?",
            "The fourth choice is final.",
        ),
    ];
    let (dir, record, terms) = setup_with(&texts);
    let said_of = |dir: &Path| {
        let out = adr(dir, &["check"], &[], "");
        format!("{}{}", stdout(&out), stderr(&out))
    };
    let mut fifth = std::fs::read_to_string(&record).unwrap();
    fifth.push_str(&question(
        "1.5 What is the fifth choice?",
        "The fifth choice is final.",
    ));
    std::fs::write(&record, &fifth).unwrap();
    let without = said_of(&dir);
    assert!(
        without.contains("5 questions stand on terms alone"),
        "{}",
        without
    );

    std::fs::write(&record, with_written_section(&record, &terms, FIRST)).unwrap();
    let with = said_of(&dir);
    assert!(
        with.contains("5 questions stand on terms alone"),
        "{}",
        with
    );
    assert!(!with.contains("6 questions"), "{}", with);
}

// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
// adr: e4a046f8-7dbd-4595-8dea-0b69706c0e91
#[test]
fn a_section_whose_decision_has_decisions_standing_on_it_and_whose_heading_is_the_same_passes() {
    // The heading holds no word that is replaced, so the section holds the
    // heading of its decision; a decision stands on that one, which the
    // supersedes line of the section does not name.
    let first = "1.1 What is the first?";
    let (dir, record, terms) = setup_with(&[
        question(first, "The choice is final."),
        question_on(
            "1.2 What is on the first?",
            "The other choice is final.",
            &format!("{first}=A"),
        ),
    ]);
    let on_first = "1.2 What is on the first?";
    let other_id = "88888888-8888-4888-8888-888888888888";
    std::fs::write(
        &record,
        with_written_sections(&record, &terms, &[(first, NEW_ID), (on_first, other_id)]),
    )
    .unwrap();
    let text = std::fs::read_to_string(&record).unwrap();
    assert_eq!(
        text.matches(&format!("### {first}\n")).count(),
        2,
        "{}",
        text
    );
    let out = adr(&dir, &["check"], &[], "");
    assert!(out.status.success(), "{}{}", stdout(&out), stderr(&out));
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
}

// adr: 45dde93e-9b20-4c87-a111-f41ece03a44a
#[test]
fn plan_reads_no_neighbour_of_the_section() {
    let (dir, record, terms) = setup();
    std::fs::write(&record, with_written_section(&record, &terms, FIRST)).unwrap();
    let out = adr(&dir, &["plan", record.to_str().unwrap()], &[], "");
    let said = format!("{}{}", stdout(&out), stderr(&out));
    assert!(out.status.success(), "{}", said);
    assert!(!said.contains("What is the pick?"), "{}", said);
}
