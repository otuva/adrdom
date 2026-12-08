// A term's entry holds `replaced:` lines: a word leaves its term only by a
// line naming another word for the decisions that pair it.
mod common;

use common::*;
use std::path::{Path, PathBuf};

const DECISION: &str = "11111111-1111-1111-1111-111111111111";

fn terms_text(decision_aliases: &str, extra_lines: &str, verdict_aliases: &str) -> String {
    format!(
        "# Terms\n\n\
## decision\n\
id: {DECISION}\n\
definition: A resolution reached by the owner.\n\
aliases: {decision_aliases}\n\
{extra_lines}\
\n\
## verdict\n\
id: 22222222-2222-2222-2222-222222222222\n\
definition: A ruling reached after deliberation.\n\
aliases: {verdict_aliases}\n"
    )
}

fn question(heading: &str, claim: &str) -> String {
    format!(
        "### {heading}\ndepends: decision\n\nProblem: the claim is unclear.\n\nStandard: plain words.\n\n- A) {claim}\n  Why: reasons.\n  Costs: costs.\n- B) Not so.\n  Why: other reasons.\n  Costs: other costs.\n\n"
    )
}

const FIRST: &str = "1.1 What is the choice?";
const SECOND: &str = "1.2 What is the other choice?";
const THIRD: &str = "1.3 What is the pick?";

/// A repository whose terms file (the term `decision` with the aliases
/// `choice` and `pick`) is approved, and whose three questions are
/// answered: the first two pair `choice`, the third `pick`. The decisions'
/// identifiers, in the order above.
fn setup() -> (TestRepo, PathBuf, Vec<String>) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", &terms_text("choice, pick", "", ""));
    assert!(adr_owner(&dir, &["approve", terms.to_str().unwrap()], "")
        .status
        .success());
    let text = format!(
        "# Example\n\nContext prose.\n\n{}{}{}",
        question(FIRST, "The choice is final."),
        question(SECOND, "The other choice is final."),
        question(THIRD, "The pick is final.")
    );
    let record = write_record(&dir, "adrdom/decisions/example.md", &text);
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    let ids = extract_ids(&std::fs::read_to_string(&record).unwrap());
    assert_eq!(ids.len(), 3);
    for id in &ids {
        assert!(adr_answer(&dir, id, "A").status.success());
    }
    (dir, terms, ids)
}

fn approve_terms(dir: &Path, terms: &Path, text: &str) -> std::process::Output {
    std::fs::write(terms, text).unwrap();
    adr_owner(dir, &["approve", terms.to_str().unwrap()], "")
}

fn ledger_rows(dir: &Path, event: &str) -> usize {
    std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv"))
        .unwrap()
        .lines()
        .filter(|l| l.contains(&format!("\t{}\t", event)))
        .count()
}

// adr: c0677721-1d13-4b83-bdce-7e9c64b65e8c
#[test]
fn a_replaced_line_parses_and_a_malformed_one_is_a_shape_error() {
    let text = terms_text(
        "",
        "replaced: choice = verdict; What is the choice?, 1.3 What is the pick?\nreplaced: pick = verdict\n",
        "",
    );
    let tf = adr::terms::parse(&adr::record::split_lines(&text));
    assert!(tf.errors.is_empty(), "{:?}", tf.errors);
    let lines = &tf.terms[0].replaced;
    assert_eq!(lines.len(), 2);
    assert_eq!(
        (lines[0].word.as_str(), lines[0].put.as_str()),
        ("choice", "verdict")
    );
    assert_eq!(
        lines[0].named,
        vec!["What is the choice?", "1.3 What is the pick?"]
    );
    assert!(lines[1].named.is_empty());
    assert_eq!(lines[1].line, 8);

    for bad in [
        "replaced: choice verdict\n",
        "replaced: = verdict\n",
        "replaced: choice = \n",
        "replaced: choice = verdict;\n",
    ] {
        let tf = adr::terms::parse(&adr::record::split_lines(&terms_text("", bad, "")));
        assert_eq!(tf.errors.len(), 1, "{}: {:?}", bad, tf.errors);
        assert!(
            tf.errors[0].starts_with("line 7: malformed \"replaced\" line"),
            "{:?}",
            tf.errors
        );
    }
}

// adr: c0677721-1d13-4b83-bdce-7e9c64b65e8c
#[test]
fn an_entry_without_a_replaced_line_keeps_the_hash_it_was_approved_under() {
    let tf = adr::terms::parse(&adr::record::split_lines(&terms_text("choice", "", "")));
    let old = adr::record::sha256_hex(&adr::record::normalize(
        "## decision\ndefinition: A resolution reached by the owner.\naliases: choice\nretired: no",
    ));
    assert_eq!(adr::terms::term_hash(&tf.terms[0]), old);

    let with = adr::terms::parse(&adr::record::split_lines(&terms_text(
        "choice",
        "replaced: pick = verdict\n",
        "",
    )));
    assert_ne!(adr::terms::term_hash(&with.terms[0]), old);
}

// adr: c0677721-1d13-4b83-bdce-7e9c64b65e8c
#[test]
fn show_prints_the_replaced_line_in_the_changed_entry() {
    let (dir, terms, _) = setup();
    std::fs::write(
        &terms,
        terms_text("pick", "replaced: choice = verdict\n", ""),
    )
    .unwrap();
    let shown = stdout(&adr(&dir, &["show", "adrdom/terms.md"], &[], ""));
    assert!(shown.contains("replaced: choice = verdict"), "{}", shown);
}

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
// adr: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
#[test]
fn a_word_that_leaves_its_term_needs_a_line_for_every_decision_pairing_it() {
    let (dir, terms, ids) = setup();
    let rows = ledger_rows(&dir, "terms");
    let record = dir.join("adrdom/decisions/example.md");
    let before = std::fs::read_to_string(&record).unwrap();

    // No line: refused, naming the decisions that pair the word.
    let out = approve_terms(&dir, &terms, &terms_text("pick", "", ""));
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(err.contains(FIRST) && err.contains(SECOND), "{}", err);
    assert!(!err.contains(THIRD), "{}", err);
    assert!(
        err.contains("agent writes the replaced line of the entry of \"decision\""),
        "{}",
        err
    );
    assert_eq!(ledger_rows(&dir, "terms"), rows);

    // A line putting in a word of the same term: passes for `choice`.
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text("pick", "replaced: choice = pick\n", ""),
    );
    assert!(out.status.success(), "{}", stderr(&out));

    // A line putting in a word of another term: passes, once the sections
    // written for the line before are removed (the move the entry's gate
    // prints) and the tool writes them for the new lines.
    std::fs::write(&record, &before).unwrap();
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "",
            "replaced: choice = verdict\nreplaced: pick = verdict\n",
            "",
        ),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let _ = ids;
}

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
#[test]
fn a_second_word_still_uncovered_is_refused() {
    let (dir, terms, _) = setup();
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text("", "replaced: choice = verdict\n", ""),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(err.contains(THIRD), "{}", err);
    assert!(!err.contains(FIRST) && !err.contains(SECOND), "{}", err);
}

// adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
#[test]
fn a_line_putting_in_the_word_it_replaces_is_refused() {
    let (dir, terms, _) = setup();
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "pick",
            "replaced: choice = Choice\nreplaced: pick = verdict\n",
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(err.contains("puts in the text it replaces"), "{}", err);
}

// adr: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
#[test]
fn a_put_in_text_holding_no_word_of_a_term_is_refused() {
    let (dir, terms, _) = setup();
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text("pick", "replaced: choice = nothing\n", ""),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(
        err.contains("\"nothing\" holds no word of a term"),
        "{}",
        err
    );

    // A text of several words holding a word of a term passes.
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "",
            "replaced: choice = a verdict\nreplaced: pick = verdict\n",
            "",
        ),
    );
    assert!(out.status.success(), "{}", stderr(&out));
}

// adr: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
#[test]
fn a_text_on_the_left_holding_no_word_of_the_term_is_refused() {
    let (dir, terms, _) = setup();
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "",
            "replaced: choice = verdict\nreplaced: pick = verdict\nreplaced: a verdict = verdict\n",
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(
        err.contains("\"a verdict\" holds no word of the term"),
        "{}",
        err
    );
}

// adr: 5742d0d1-8c34-4787-b334-5c0c4ba9f83d
#[test]
fn named_decisions_bound_the_reach_of_a_line() {
    let (dir, terms, _) = setup();
    // The line names the first decision only: the second, pairing the same
    // word, stays refused.
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "pick",
            &format!("replaced: choice = verdict; {}\n", FIRST),
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(err.contains(SECOND), "{}", err);
    assert!(
        !err.contains(&format!("used by {}", FIRST)) && !err.contains(FIRST),
        "{}",
        err
    );
}

// adr: 8fe9ed40-551a-4ccb-b0d9-3f9e7b7b9a0f
#[test]
fn a_named_decision_whose_text_does_not_hold_the_text_of_the_line_is_refused() {
    let (dir, terms, _) = setup();
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "",
            &format!(
                "replaced: choice = verdict\nreplaced: pick = verdict; {}\n",
                FIRST
            ),
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(
        err.contains(&format!("\"{}\" does not hold \"pick\"", FIRST)),
        "{}",
        err
    );
}

// adr: 5742d0d1-8c34-4787-b334-5c0c4ba9f83d
#[test]
fn two_lines_of_one_word_reaching_one_decision_are_refused() {
    let (dir, terms, _) = setup();
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "pick",
            &format!(
                "replaced: choice = verdict\nreplaced: choice = verdict; {}\n",
                FIRST
            ),
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(err.contains("which line 7 reaches too"), "{}", err);
}

// adr: 5742d0d1-8c34-4787-b334-5c0c4ba9f83d
#[test]
fn a_line_reaching_no_decision_and_a_name_that_is_none_are_refused() {
    let (dir, terms, _) = setup();
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "choice",
            "replaced: nothing = verdict\nreplaced: pick = verdict; What is nothing?\n",
            "",
        ),
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(err.contains("reaches no decision"), "{}", err);
    assert!(
        err.contains("\"What is nothing?\" names no decision"),
        "{}",
        err
    );
}

// adr: 5742d0d1-8c34-4787-b334-5c0c4ba9f83d
#[test]
fn approve_turns_the_named_headings_into_identifiers() {
    let (dir, terms, ids) = setup();
    let out = approve_terms(
        &dir,
        &terms,
        &terms_text(
            "",
            &format!(
                "replaced: choice = verdict; {}, {}\nreplaced: pick = verdict\n",
                FIRST, SECOND
            ),
            "",
        ),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let saved = std::fs::read_to_string(&terms).unwrap();
    assert!(
        saved.contains(&format!(
            "replaced: choice = verdict; {}, {}\n",
            ids[0], ids[1]
        )),
        "{}",
        saved
    );
    assert!(!saved.contains(FIRST), "{}", saved);

    // The entry's row holds the hash of the saved text: nothing waits.
    let led = adr::ledger::read(&dir.join("adrdom/state/ledger.tsv"));
    let tf = adr::terms::load(&terms).unwrap();
    assert!(adr::state::waiting_terms(&led, &tf).is_empty());
}
