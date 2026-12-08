// A line of a term's entry holds a text on each side: the tool writes each
// place where the text stands, where two texts meet the longer is written,
// and a decision a line names is written whether it pairs the word or not.
mod common;

use common::*;
use std::path::{Path, PathBuf};

const REL: &str = "adrdom/decisions/example.md";
const MODE: &str = "11111111-1111-4111-8111-111111111111";
const ACTION: &str = "22222222-2222-4222-8222-222222222222";
const RUN: &str = "33333333-3333-4333-8333-333333333333";

const H_MODE: &str = "1.1 What is a scanner mode?";
const H_UNPAIRED: &str = "1.2 What is a mode?";
const H_RUN: &str = "1.3 What is a run?";

/// The terms file: `scanner mode` with the aliases `mode_aliases` and the
/// lines `mode_lines`, `integration action`, and `scanner run` with the
/// aliases `run_aliases` and the lines `run_lines`.
fn terms_text(mode_aliases: &str, mode_lines: &str, run_aliases: &str, run_lines: &str) -> String {
    format!(
        "# Terms\n\n\
## scanner mode\nid: {MODE}\ndefinition: A way a scanner works.\naliases: {mode_aliases}\n{mode_lines}\n\
## integration action\nid: {ACTION}\ndefinition: A step of an integration.\naliases: integration actions\n\n\
## scanner run\nid: {RUN}\ndefinition: One execution of a scanner.\naliases: {run_aliases}\n{run_lines}"
    )
}

/// A question with its prose lines; the picked option is the first.
fn question(heading: &str, problem: &str, claim: &str, why: &str, costs: &str) -> String {
    format!(
        "### {heading}\ndepends: scanner mode\n\nProblem: {problem}\n\nStandard: plain words.\n\n- A) {claim}\n  Why: {why}\n  Costs: {costs}\n- B) Not so.\n  Why: other reasons.\n  Costs: other costs.\n\n"
    )
}

fn mode_question() -> String {
    question(
        H_MODE,
        "the scanner mode is unclear.",
        "A scanner mode is picked.",
        "The scanner mode is read.",
        "Scanner mode wins; scanner modes grow.",
    )
}

/// The decision that holds `a mode` and `the mode`, where `mode` was no word
/// of the term at its answer.
fn unpaired_question() -> String {
    question(
        H_UNPAIRED,
        "a mode is unclear.",
        "A mode is picked.",
        "The mode is read.",
        "Scanner runs cost.",
    )
}

/// The decision that holds the noun `a run` and the verb `to run`.
fn run_question() -> String {
    question(
        H_RUN,
        "a run is unclear.",
        "A run is chosen to run the scanner mode.",
        "To run is simple.",
        "Never run twice.",
    )
}

/// A repository whose terms file, with no line, is approved, and whose
/// questions `texts` are answered A.
fn setup(texts: &[String]) -> (TestRepo, PathBuf, PathBuf) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(
        &dir,
        "adrdom/terms.md",
        &terms_text("scanner modes", "", "scanner runs", ""),
    );
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    let text = format!("# Example\n\nContext prose.\n\n{}", texts.concat());
    let record = write_record(&dir, REL, &text);
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    for id in extract_ids(&std::fs::read_to_string(&record).unwrap()) {
        assert!(adr_answer(&dir, &id, "A").status.success());
    }
    (dir, record, terms)
}

fn plan(dir: &Path) -> std::process::Output {
    adr(dir, &["plan", REL], &[], "")
}

fn said(out: &std::process::Output) -> String {
    format!("{}{}", stdout(out), stderr(out))
}

/// The section the tool wrote beside the decision with `heading`, as lines.
fn written_for(dir: &Path, heading: &str) -> Vec<String> {
    let led = adr::ledger::read(&dir.join("adrdom/state/ledger.tsv"));
    let rf = adr::record::load(&dir.join(REL)).unwrap();
    let new = rf
        .sections
        .iter()
        .find_map(|s| {
            let old = adr::status::written_by_tool(&led, &rf, s)?;
            (rf.sections[old].heading_text == heading).then_some(s)
        })
        .unwrap_or_else(|| panic!("no section written for {heading}"));
    rf.lines[new.start..new.end].to_vec()
}

fn count_written(dir: &Path) -> usize {
    let led = adr::ledger::read(&dir.join("adrdom/state/ledger.tsv"));
    let rf = adr::record::load(&dir.join(REL)).unwrap();
    rf.sections
        .iter()
        .filter(|s| adr::status::written_by_tool(&led, &rf, s).is_some())
        .count()
}

fn approve_terms(dir: &Path, terms: &Path, text: &str) -> std::process::Output {
    std::fs::write(terms, text).unwrap();
    adr_owner(dir, &["approve", terms.to_str().unwrap()], "")
}

fn has(lines: &[String], line: &str) -> bool {
    lines.iter().any(|l| l == line)
}

// adr: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
// adr: d6a58d0f-ed15-4faa-9300-038d149e9203
// adr: 8fe9ed40-551a-4ccb-b0d9-3f9e7b7b9a0f
// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
#[test]
fn texts_are_written_where_they_stand_paired_or_not_and_the_verb_stays() {
    let (dir, _, terms) = setup(&[mode_question(), unpaired_question(), run_question()]);
    std::fs::write(
        &terms,
        terms_text(
            "scanner modes, mode",
            &format!(
                "replaced: a scanner mode = an integration action\nreplaced: scanner mode = integration action\nreplaced: a mode = an integration action; {H_UNPAIRED}\nreplaced: mode = integration action; {H_UNPAIRED}\n"
            ),
            "scanner runs, run",
            &format!("replaced: a run = an integration action run; {H_RUN}\n"),
        ),
    )
    .unwrap();
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    assert_eq!(count_written(&dir), 3, "{}", said(&out));

    // The longer text takes its place: the article changes with the word,
    // the capital of a sentence stays, and a paired word no line holds stays.
    let s = written_for(&dir, H_MODE);
    assert_eq!(s[0], "### 1.1 What is an integration action?");
    assert!(
        has(&s, "Problem: the integration action is unclear."),
        "{s:?}"
    );
    assert!(has(&s, "- A) An integration action is picked."), "{s:?}");
    assert!(has(&s, "  Why: The integration action is read."), "{s:?}");
    assert!(
        has(&s, "  Costs: Integration action wins; scanner modes grow."),
        "{s:?}"
    );
    assert!(has(
        &s,
        &format!("terms: integration action={ACTION}, scanner modes={MODE}")
    ));

    // A decision that pairs no word of the term, named, is written.
    let s = written_for(&dir, H_UNPAIRED);
    assert_eq!(s[0], "### 1.2 What is an integration action?");
    assert!(
        has(&s, "Problem: an integration action is unclear."),
        "{s:?}"
    );
    assert!(has(&s, "- A) An integration action is picked."), "{s:?}");
    assert!(has(&s, "  Why: The integration action is read."), "{s:?}");
    assert!(
        has(
            &s,
            &format!("terms: integration action={ACTION}, scanner runs={RUN}")
        ),
        "{s:?}"
    );

    // The noun is written and the verb, no place of a line, is not.
    let s = written_for(&dir, H_RUN);
    assert_eq!(s[0], "### 1.3 What is an integration action run?");
    assert!(
        has(
            &s,
            "- A) An integration action run is chosen to run the integration action."
        ),
        "{s:?}"
    );
    assert!(has(&s, "  Why: To run is simple."), "{s:?}");
    assert!(has(&s, "  Costs: Never run twice."), "{s:?}");
    assert!(
        !s.iter()
            .any(|l| l.starts_with("terms:") && l.contains("scanner mode=")),
        "{s:?}"
    );

    // No word of the entry is left in a place a line wrote, and the entry
    // passes the gate once the tool has written.
    let out = adr_owner(&dir, &["approve", "adrdom/terms.md", "scanner mode"], "");
    assert!(out.status.success(), "{}", stderr(&out));
    let out = adr_owner(&dir, &["approve", "adrdom/terms.md", "scanner run"], "");
    assert!(out.status.success(), "{}", stderr(&out));

    // The approval of the topic file takes the written decisions in the
    // place of the old ones, the unpaired one among them, and every line
    // that reached no more decision is spent.
    let record = dir.join(REL);
    for id in extract_ids(&std::fs::read_to_string(&record).unwrap()) {
        write_test_comment(&dir, &id);
    }
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", said(&out));
    let saved = std::fs::read_to_string(&terms).unwrap();
    assert!(!saved.contains("replaced:"), "{saved}");
}

// adr: d6a58d0f-ed15-4faa-9300-038d149e9203
#[test]
fn two_texts_meeting_in_one_decision_write_the_longer_and_are_no_fault() {
    let (dir, _, terms) = setup(&[mode_question()]);
    // The shorter line is written before the longer one: the order of the
    // lines says nothing.
    std::fs::write(
        &terms,
        terms_text(
            "scanner modes",
            "replaced: scanner mode = integration action\nreplaced: a scanner mode = an integration action\n",
            "scanner runs",
            "",
        ),
    )
    .unwrap();
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    let s = written_for(&dir, H_MODE);
    assert!(has(&s, "- A) An integration action is picked."), "{s:?}");
    assert!(has(&s, "  Why: The integration action is read."), "{s:?}");
    assert!(!s.iter().any(|l| l.contains("a integration")), "{s:?}");
    assert!(
        !said(&adr_owner(
            &dir,
            &["approve", "adrdom/terms.md", "scanner mode"],
            ""
        ))
        .contains("reaches"),
        "no line is faulty"
    );
}

// adr: 8fe9ed40-551a-4ccb-b0d9-3f9e7b7b9a0f
#[test]
fn a_named_decision_that_does_not_hold_the_text_is_refused_and_not_written() {
    let (dir, record, terms) = setup(&[mode_question(), unpaired_question()]);
    let before = std::fs::read_to_string(&record).unwrap();
    std::fs::write(
        &terms,
        terms_text(
            "scanner modes, mode",
            &format!(
                "replaced: scanner mode = integration action\nreplaced: a mode = an integration action; {H_UNPAIRED}, {H_MODE}\n"
            ),
            "scanner runs",
            "",
        ),
    )
    .unwrap();
    let out = adr_owner(&dir, &["approve", "adrdom/terms.md", "scanner mode"], "");
    let err = stderr(&out);
    assert!(!out.status.success(), "{err}");
    assert!(
        err.contains(&format!("\"{H_MODE}\" does not hold \"a mode\"")),
        "{err}"
    );
    assert!(
        !err.contains(&format!("\"{H_UNPAIRED}\" does not hold")),
        "{err}"
    );
    // A line with a fault writes nothing.
    assert!(plan(&dir).status.success());
    assert_eq!(std::fs::read_to_string(&record).unwrap(), before);
}

// adr: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
#[test]
fn a_left_text_holding_no_word_of_the_term_and_a_right_text_holding_no_word_of_a_term_are_refused()
{
    let (dir, _, terms) = setup(&[mode_question()]);
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "scanner modes",
            "replaced: scanner mode = integration action\nreplaced: a thing = an integration action\nreplaced: a scanner mode = a gadget\n",
            "scanner runs",
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{err}");
    assert!(
        err.contains("\"a thing\" holds no word of the term"),
        "{err}"
    );
    assert!(
        err.contains("\"a gadget\" holds no word of a term"),
        "{err}"
    );
    assert!(
        !err.contains("\"scanner mode\" holds no word of the term"),
        "{err}"
    );
}

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
#[test]
fn a_decision_pairing_the_leaving_word_stays_held_until_a_line_writes_in_it() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(
        &dir,
        "adrdom/terms.md",
        &terms_text("scanner modes, scan mode", "", "scanner runs", ""),
    );
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    let leaving = question(
        "1.1 What is the scan mode?",
        "the scan mode is unclear.",
        "The scan mode is picked.",
        "Reasons.",
        "Costs.",
    );
    let record = write_record(
        &dir,
        REL,
        &format!("# Example\n\nContext prose.\n\n{leaving}"),
    );
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    for id in extract_ids(&std::fs::read_to_string(&record).unwrap()) {
        assert!(adr_answer(&dir, &id, "A").status.success());
    }

    // The word leaves the term. A line reaches the decision (it pairs the
    // word) and its text, "a scan mode", stands nowhere in it: the decision
    // is no more covered than with no line.
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "scanner modes",
            "replaced: a scan mode = an integration action\n",
            "scanner runs",
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{err}");
    assert!(
        err.contains("word \"scan mode\" no longer names term"),
        "{err}"
    );

    // A second line, whose text stands in it, covers it: the entry passes
    // and the tool writes the decision.
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "scanner modes",
            "replaced: a scan mode = an integration action\nreplaced: scan mode = integration action\n",
            "scanner runs",
            "",
        ),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(plan(&dir).status.success());
    assert_eq!(count_written(&dir), 1);
}

// adr: 5742d0d1-8c34-4787-b334-5c0c4ba9f83d
#[test]
fn two_lines_of_one_text_reaching_one_decision_are_refused() {
    let (dir, _, terms) = setup(&[mode_question()]);
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "scanner modes",
            "replaced: scanner mode = integration action\nreplaced: Scanner mode = integration actions\n",
            "scanner runs",
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{err}");
    assert!(err.contains("which line 7 reaches too"), "{err}");
}

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
#[test]
fn a_line_writing_a_different_text_does_not_cover_the_leaving_word() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(
        &dir,
        "adrdom/terms.md",
        &terms_text("scanner modes, scan mode", "", "scanner runs", ""),
    );
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    // The decision pairs `scan mode` and holds `a mode`, no word of the
    // term at its answer.
    let both = question(
        "1.1 What is the scan mode?",
        "the scan mode is unclear.",
        "A mode is picked.",
        "Reasons.",
        "Costs.",
    );
    let record = write_record(&dir, REL, &format!("# Example\n\nContext prose.\n\n{both}"));
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    for id in extract_ids(&std::fs::read_to_string(&record).unwrap()) {
        assert!(adr_answer(&dir, &id, "A").status.success());
    }

    // `scan mode` leaves; the only line writing in the decision holds
    // `a mode`, which is no other word for `scan mode`.
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "scanner modes, mode",
            "replaced: a mode = an integration action; 1.1 What is the scan mode?\n",
            "scanner runs",
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{err}");
    assert!(
        err.contains("word \"scan mode\" no longer names term"),
        "{err}"
    );
}

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
#[test]
fn a_line_writing_one_place_of_the_word_does_not_cover_a_place_it_leaves() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(
        &dir,
        "adrdom/terms.md",
        &terms_text("scanner modes, scan mode", "", "scanner runs", ""),
    );
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    // The decision pairs `scan mode` and holds `a scan mode` and the bare
    // `Scan mode wins`.
    let both = question(
        "1.1 What is the scan mode?",
        "the scan mode is unclear.",
        "A scan mode is picked.",
        "Reasons.",
        "Scan mode wins.",
    );
    let record = write_record(&dir, REL, &format!("# Example\n\nContext prose.\n\n{both}"));
    assert!(adr_owner(&dir, &["approve", record.to_str().unwrap()], "")
        .status
        .success());
    for id in extract_ids(&std::fs::read_to_string(&record).unwrap()) {
        assert!(adr_answer(&dir, &id, "A").status.success());
    }

    // `scan mode` leaves. The line writes `a scan mode` and leaves the bare
    // place: the written decision would still pair `scan mode` with the
    // term the word left, so the decision is not covered.
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "scanner modes",
            "replaced: a scan mode = an integration action\n",
            "scanner runs",
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{err}");
    assert!(
        err.contains("word \"scan mode\" no longer names term"),
        "{err}"
    );

    // A second line for the bare place covers it.
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "scanner modes",
            "replaced: a scan mode = an integration action\nreplaced: scan mode = integration action\n",
            "scanner runs",
            "",
        ),
    );
    assert!(out.status.success(), "{}", stderr(&out));
}

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
#[test]
fn a_line_that_reaches_a_decision_and_writes_nothing_in_it_is_spent_with_the_others() {
    let only_the = question(
        "1.1 What is the scanner mode?",
        "the scanner mode is unclear.",
        "The scanner mode is picked.",
        "The scanner mode is read.",
        "The scanner mode costs.",
    );
    let (dir, record, terms) = setup(&[only_the]);
    std::fs::write(
        &terms,
        terms_text(
            "scanner modes",
            "replaced: a scanner mode = an integration action\nreplaced: scanner mode = integration action\n",
            "scanner runs",
            "",
        ),
    )
    .unwrap();
    assert!(plan(&dir).status.success());
    assert_eq!(count_written(&dir), 1);
    let out = adr_owner(&dir, &["approve", "adrdom/terms.md", "scanner mode"], "");
    assert!(out.status.success(), "{}", stderr(&out));
    for id in extract_ids(&std::fs::read_to_string(&record).unwrap()) {
        write_test_comment(&dir, &id);
    }
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", said(&out));
    let saved = std::fs::read_to_string(&terms).unwrap();
    assert!(!saved.contains("replaced:"), "{saved}");
}

// adr: 5742d0d1-8c34-4787-b334-5c0c4ba9f83d
#[test]
fn two_lines_naming_a_decision_whose_topic_file_is_gone_print_it_bare_and_do_not_panic() {
    let (dir, record, terms) = setup(&[mode_question()]);
    let id = extract_ids(&std::fs::read_to_string(&record).unwrap())
        .into_iter()
        .next()
        .expect("an answered decision");
    // The ledger holds the decision as current; no topic file holds it.
    std::fs::remove_file(&record).unwrap();
    std::fs::write(
        &terms,
        terms_text(
            "scanner modes",
            &format!(
                "replaced: scanner mode = integration action; {id}\nreplaced: scanner mode = integration action; {id}\n"
            ),
            "scanner runs",
            "",
        ),
    )
    .unwrap();
    let out = adr(&dir, &["check"], &[], "");
    let all = said(&out);
    assert_ne!(out.status.code(), Some(101), "{all}");
    assert!(!all.contains("panicked"), "{all}");
    assert!(all.contains("reaches") && all.contains("too"), "{all}");
    assert!(all.contains(&id), "{all}");
}
