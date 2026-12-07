// The tool writes the decision in the word a line of a term's entry names:
// `adr plan` writes it and the reader reads it, and the approval of the entry
// waits for both.
mod common;

use common::*;
use std::path::{Path, PathBuf};

const REL: &str = "adrdom/decisions/example.md";
const READER: &str = "adrdom/state/reader.tsv";

fn terms_text(decision_aliases: &str, extra_lines: &str, others: &str) -> String {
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

fn question(heading: &str, claim: &str) -> String {
    format!(
        "### {heading}\ndepends: decision\n\nProblem: the claim is unclear.\n\nStandard: plain words.\n\n- A) {claim}\n  Why: reasons.\n  Costs: costs.\n- B) Not so.\n  Why: other reasons.\n  Costs: other costs.\n\n"
    )
}

const FIRST: &str = "1.1 What is the choice?";
const SECOND: &str = "1.2 What is settled?";

/// A repository whose terms file (the terms `decision`, with the aliases
/// `choice` and `pick`, and `verdict`) is approved, and whose two decisions
/// are answered A: the first, in `example.md`, pairs `choice` and carries
/// `claim`; the second, in `other.md`, pairs no word of a replaced line, so
/// the first has a neighbour.
fn setup(claim: &str) -> (PathBuf, PathBuf, PathBuf) {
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
fn approve_entry(dir: &Path, name: &str) -> std::process::Output {
    adr_owner(dir, &["approve", "adrdom/terms.md", name], "")
}

fn plan(dir: &Path) -> std::process::Output {
    adr(dir, &["plan", REL], &[], "")
}

fn said(out: &std::process::Output) -> String {
    format!("{}{}", stdout(out), stderr(out))
}

fn reader_rows(dir: &Path) -> Vec<adr::reader::Row> {
    adr::reader::read_file(dir).rows
}

/// The sections of the topic file the tool wrote beside a decision.
fn written(dir: &Path) -> Vec<(adr::record::Section, adr::record::Section)> {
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

// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
// adr: e109f056-2d70-4922-a848-9109221c8a11
// adr: aa475aa3-05b2-429a-b33a-46b1dcb52049
#[test]
fn a_renamed_term_waits_for_plan_which_writes_the_section_the_reader_reads() {
    let (dir, record, terms) = setup("The choice is final.");
    std::fs::write(&terms, terms_text("pick", "replaced: choice = pick\n", "")).unwrap();

    // The approval of the entry waits for the tool to write the decision:
    // the agent's move, then the approvals.
    let out = approve_entry(&dir, "decision");
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(
        err.contains(&format!(
            "agent runs: adr plan {REL}, not yet: the approval of \"decision\", not yet: the approval of {REL}"
        )),
        "{}",
        err
    );
    // `check` and `show` print the same finding, and no approve of the entry.
    for args in [["check"].as_slice(), ["show", "adrdom/terms.md"].as_slice()] {
        let out = adr(&dir, args, &[], "");
        let text = said(&out);
        assert!(
            text.contains(&format!("agent runs: adr plan {REL}")),
            "{}",
            text
        );
        assert!(
            !text.contains("owner runs: adr approve adrdom/terms.md decision"),
            "{}",
            text
        );
        // The terms file waits (aa475aa3 A): check fails until it is approved.
        if args[0] == "check" {
            assert!(!out.status.success(), "{}", text);
        }
    }
    // A topic file waits on the same finding.
    let out = adr(
        &dir,
        &["approve", record.to_str().unwrap()],
        &[("ADR_OWNER_BYPASS", "1")],
        "",
    );
    assert!(!out.status.success());
    assert!(
        stderr(&out).contains(&format!("agent runs: adr plan {REL}")),
        "{}",
        stderr(&out)
    );

    // Plan writes the section right after its decision, prints the write,
    // and the reader has read it.
    let before = std::fs::read_to_string(&record).unwrap();
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    assert!(
        stdout(&out).contains(&format!("written: {REL}")),
        "{}",
        said(&out)
    );
    let pairs = written(&dir);
    assert_eq!(pairs.len(), 1);
    let (old, new) = &pairs[0];
    assert_eq!(old.heading_text, FIRST);
    assert_eq!(new.heading_text, "1.1 What is the pick?");
    assert_eq!(new.supersedes, vec![old.id.clone().unwrap()]);
    assert_ne!(new.id, old.id);
    assert_eq!(new.answer_letter(), old.answer_letter());
    assert_eq!(new.chosen_sentence(), Some("The pick is final."));
    let after = std::fs::read_to_string(&record).unwrap();
    assert!(after.starts_with(before.trim_end()), "{}", after);
    let rf = adr::record::load(&record).unwrap();
    let at = rf.sections.iter().position(|s| s.id == new.id).unwrap();
    assert_eq!(
        rf.sections[at - 1].id,
        old.id,
        "the section follows its decision"
    );
    let hash = adr::record::sha256_hex(&new.set_text());
    assert!(
        reader_rows(&dir).iter().any(|r| r.text_hash == hash),
        "the reader's rows hold the section's text"
    );

    // A second run writes nothing more.
    let again = std::fs::read_to_string(&record).unwrap();
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    assert!(!stdout(&out).contains("written:"), "{}", said(&out));
    assert_eq!(std::fs::read_to_string(&record).unwrap(), again);

    // The entry's approval passes now, and the file's approval waits for it
    // no longer.
    let out = approve_entry(&dir, "decision");
    assert!(out.status.success(), "{}", stderr(&out));
}

// adr: e109f056-2d70-4922-a848-9109221c8a11
#[test]
fn a_topic_file_is_refused_its_approval_while_the_entry_waits() {
    let (dir, record, terms) = setup("The choice is final.");
    std::fs::write(&terms, terms_text("pick", "replaced: choice = pick\n", "")).unwrap();
    assert!(plan(&dir).status.success());
    assert_eq!(written(&dir).len(), 1);
    let out = adr(
        &dir,
        &["approve", record.to_str().unwrap()],
        &[("ADR_OWNER_BYPASS", "1")],
        "",
    );
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(
        err.contains("owner runs: adr approve adrdom/terms.md decision"),
        "{}",
        err
    );
    // After the entry's approval the file's own approval takes the section.
    assert!(approve_entry(&dir, "decision").status.success());
    let out = adr_owner(&dir, &["approve", record.to_str().unwrap()], "");
    assert!(out.status.success(), "{}", stderr(&out));
}

// adr: 8f2855b6-a6f7-418c-9b7a-e6d7f2d299a3
// adr: c0ad4052-99c4-49cf-8545-5c27a6963592
#[test]
fn a_word_of_another_term_the_reader_does_not_pass_is_not_written_and_check_notes_it() {
    let (dir, record, terms) = setup("The choice is final [word:inconsistent].");
    std::fs::write(
        &terms,
        terms_text("pick", "replaced: choice = verdict\n", ""),
    )
    .unwrap();
    let file = std::fs::read_to_string(&record).unwrap();

    // Read, not written: the decision keeps its word and identifier.
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    assert!(!stdout(&out).contains("written:"), "{}", said(&out));
    assert_eq!(std::fs::read_to_string(&record).unwrap(), file);
    assert!(written(&dir).is_empty());
    let rows = std::fs::read_to_string(dir.join(READER)).unwrap();
    assert!(rows.contains("inconsistent"), "{}", rows);

    // No wait for the tool: the entry's approval is the owner's.
    let said_before = said(&adr(&dir, &["check"], &[], ""));
    assert!(
        !said_before.contains("the tool has not written"),
        "{}",
        said_before
    );
    let out = approve_entry(&dir, "decision");
    assert!(out.status.success(), "{}", stderr(&out));

    // check passes, and notes the decision with the neighbour and its word.
    let out = adr(&dir, &["check"], &[], "");
    let text = said(&out);
    assert!(out.status.success(), "{}", text);
    assert!(
        text.contains("the reader did not pass it to \"verdict\""),
        "{}",
        text
    );
    assert!(text.contains(" is inconsistent"), "{}", text);
    assert!(text.contains("agent writes the question"), "{}", text);

    // The rows of the reading stay when a later run appends rows: the text
    // of the rewrite is a text of the records (b23d52fe A).
    let set_rows = |dir: &Path| {
        let prompt = adr::reader::Kind::Set.prompt_hash();
        reader_rows(dir)
            .into_iter()
            .filter(|r| r.prompt_hash == prompt && r.word == "inconsistent")
            .count()
    };
    assert_eq!(set_rows(&dir), 1);
    let mut grown = std::fs::read_to_string(&record).unwrap();
    grown.push_str(&question(
        "1.3 What is the third verdict?",
        "The verdict is third.",
    ));
    std::fs::write(&record, &grown).unwrap();
    assert!(plan(&dir).status.success());
    assert!(reader_rows(&dir).len() > 1);
    assert_eq!(
        set_rows(&dir),
        1,
        "the rows of the held decision were pruned"
    );
    std::fs::write(&record, &file).unwrap();

    // A second run reads nothing and writes nothing.
    let rows_before = std::fs::read(dir.join(READER)).unwrap();
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    assert_eq!(std::fs::read(dir.join(READER)).unwrap(), rows_before);
    assert_eq!(std::fs::read_to_string(&record).unwrap(), file);
}

// adr: 8f2855b6-a6f7-418c-9b7a-e6d7f2d299a3
#[test]
fn a_word_of_another_term_every_neighbour_passes_is_written() {
    let (dir, _, terms) = setup("The choice is final.");
    std::fs::write(
        &terms,
        terms_text("pick", "replaced: choice = verdict\n", ""),
    )
    .unwrap();
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    assert!(stdout(&out).contains("written:"), "{}", said(&out));
    let pairs = written(&dir);
    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0].1.heading_text, "1.1 What is the verdict?");
    // Read against its neighbour, the section's rows are there.
    let hash = adr::record::sha256_hex(&pairs[0].1.set_text());
    assert!(reader_rows(&dir).iter().any(|r| r.text_hash == hash));
}

// adr: 8f2855b6-a6f7-418c-9b7a-e6d7f2d299a3
#[test]
fn a_word_of_the_same_term_is_written_whatever_the_reader_says() {
    let (dir, _, terms) = setup("The choice is final [word:inconsistent].");
    std::fs::write(&terms, terms_text("pick", "replaced: choice = pick\n", "")).unwrap();
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    assert!(stdout(&out).contains("written:"), "{}", said(&out));
    assert_eq!(written(&dir).len(), 1);
    // The reader's word stands in its rows, and no note says it was held.
    assert!(reader_rows(&dir).iter().any(|r| r.word == "inconsistent"));
    assert!(approve_entry(&dir, "decision").status.success());
    let out = adr(&dir, &["check"], &[], "");
    let text = said(&out);
    assert!(out.status.success(), "{}", text);
    assert!(!text.contains("the reader did not pass"), "{}", text);
}

// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
#[test]
fn a_word_of_a_term_not_approved_is_written_after_that_entry_is_approved() {
    let (dir, record, terms) = setup("The choice is final.");
    // `ruling` is a new entry, with no identifier yet; the line of
    // `decision` puts its word in the place of `choice`.
    std::fs::write(
        &terms,
        terms_text(
            "pick",
            "replaced: choice = ruling\n",
            "\n## ruling\ndefinition: A decision of a court.\naliases: \n",
        ),
    )
    .unwrap();
    let file = std::fs::read_to_string(&record).unwrap();

    // The plan names the owner's approve of the new entry first, and writes
    // nothing.
    let out = plan(&dir);
    let said_plan = said(&out);
    assert!(out.status.success(), "{}", said_plan);
    assert!(
        said_plan.contains("owner runs: adr approve adrdom/terms.md ruling"),
        "{}",
        said_plan
    );
    assert!(!said_plan.contains("written:"), "{}", said_plan);
    assert_eq!(std::fs::read_to_string(&record).unwrap(), file);

    // The entry of `decision` waits for the approval of the new entry, which
    // plan cannot clear: no plan move; the new entry does not wait, and its
    // approval is not stopped by the other's wait.
    let gate = format!(
        "not yet: the approval of \"ruling\", not yet: the approval of \"decision\", not yet: the approval of {REL}"
    );
    assert!(!said_plan.contains("agent runs: adr plan"), "{}", said_plan);
    assert!(said_plan.contains(&gate), "{}", said_plan);
    let out = approve_entry(&dir, "decision");
    assert!(!out.status.success());
    assert!(stderr(&out).contains(&gate), "{}", stderr(&out));
    assert!(!stderr(&out).contains("agent runs"), "{}", stderr(&out));
    let listed = said(&adr(&dir, &["check"], &[], ""));
    assert!(
        listed.contains("owner runs: adr approve adrdom/terms.md ruling"),
        "{}",
        listed
    );
    assert!(!listed.contains("agent runs: adr plan"), "{}", listed);
    assert!(
        !listed.contains("owner runs: adr approve adrdom/terms.md decision"),
        "{}",
        listed
    );
    let out = approve_entry(&dir, "ruling");
    assert!(out.status.success(), "{}", stderr(&out));
    // Once it is approved the gate names the plan.
    let listed = said(&adr(&dir, &["check"], &[], ""));
    assert!(
        listed.contains(&format!(
            "agent runs: adr plan {REL}, not yet: the approval of \"decision\""
        )),
        "{}",
        listed
    );

    // Now the plan writes, and the entry of `decision` is the owner's.
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    assert!(
        stdout(&out).contains(&format!("written: {REL}")),
        "{}",
        said(&out)
    );
    assert_eq!(written(&dir)[0].1.heading_text, "1.1 What is the ruling?");
    let out = approve_entry(&dir, "decision");
    assert!(out.status.success(), "{}", stderr(&out));
}
