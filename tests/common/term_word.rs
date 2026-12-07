// The repository the tests of the decisions the tool writes in another word
// start from: a terms file whose entry `decision` the tests give a
// `replaced:` line, and two answered decisions.
use super::*;
use std::path::{Path, PathBuf};

pub const REL: &str = "adrdom/decisions/example.md";
pub const READER: &str = "adrdom/state/reader.tsv";

pub fn terms_text(decision_aliases: &str, extra_lines: &str, others: &str) -> String {
    format!(
        "# Terms\n\n\
## decision\n\
id: 11111111-1111-1111-1111-111111111111\n\
definition: A resolution reached by the owner.\n\
aliases: {decision_aliases}\n\
{extra_lines}\
\n\
## verdict\n\
id: 22222222-2222-2222-2222-222222222222\n\
definition: A ruling reached after deliberation.\n\
aliases: \n\
{others}"
    )
}

pub fn question(heading: &str, claim: &str) -> String {
    format!(
        "### {heading}\ndepends: decision\n\nProblem: the claim is unclear.\n\nStandard: plain words.\n\n- A) {claim}\n  Why: reasons.\n  Costs: costs.\n- B) Not so.\n  Why: other reasons.\n  Costs: other costs.\n\n"
    )
}

pub const FIRST: &str = "1.1 What is the choice?";
pub const SECOND: &str = "1.2 What is settled?";

/// A repository whose terms file (the terms `decision`, with the aliases
/// `choice` and `pick`, and `verdict`) is approved, and whose two decisions
/// are answered A: the first, in `example.md`, pairs `choice` and carries
/// `claim`; the second, in `other.md`, pairs no word of a replaced line, so
/// the first has a neighbour.
pub fn setup(claim: &str) -> (super::TestRepo, PathBuf, PathBuf) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let terms = write_record(&dir, "adrdom/terms.md", &terms_text("choice, pick", "", ""));
    let out = adr_owner(&dir, &["approve", terms.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    // The neighbour sits in a file of its own, answered first: the marker
    // of the reader's fake word then reaches the body step only against a
    // decision, where every word is allowed.
    let other = write_record(
        &dir,
        "adrdom/decisions/other.md",
        &format!(
            "# Other\n\nContext prose.\n\n{}",
            question(SECOND, "The verdict is settled.")
        ),
    );
    let out = adr_owner(&dir, &["approve", other.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    for id in extract_ids(&std::fs::read_to_string(&other).unwrap()) {
        assert!(adr_answer(&dir, &id, "A").status.success());
    }
    let text = format!("# Example\n\nContext prose.\n\n{}", question(FIRST, claim));
    let record = write_record(&dir, REL, &text);
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
    for id in extract_ids(&std::fs::read_to_string(&record).unwrap()) {
        assert!(adr_answer(&dir, &id, "A").status.success());
    }
    (dir, record, terms)
}

/// The owner's approve of one entry of the terms file.
pub fn approve_entry(dir: &Path, name: &str) -> std::process::Output {
    adr_owner(dir, &["approve", "adrdom/terms.md", name], "")
}

pub fn plan(dir: &Path) -> std::process::Output {
    adr(dir, &["plan", REL], &[], "")
}

pub fn said(out: &std::process::Output) -> String {
    format!("{}{}", stdout(out), stderr(out))
}

pub fn reader_rows(dir: &Path) -> Vec<adr::reader::Row> {
    adr::reader::read_file(dir).rows
}

/// The sections of the topic file the tool wrote beside a decision.
pub fn written(dir: &Path) -> Vec<(adr::record::Section, adr::record::Section)> {
    let led = adr::ledger::read(&dir.join("adrdom/state/ledger.tsv"));
    let rf = adr::record::load(&dir.join(REL)).unwrap();
    rf.sections
        .iter()
        .filter_map(|s| {
            let old = adr::status::written_by_tool(&led, &rf, s)?;
            Some((rf.sections[old].clone(), s.clone()))
        })
        .collect()
}
