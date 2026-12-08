// The tool writes the decision in the word a line of a term's entry names:
// `adr plan` writes it and the reader reads it, and the approval of the entry
// waits for both.
mod common;

use common::term_word::*;
use common::*;
use std::path::Path;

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
// adr: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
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

// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
// A decision that is the last section of a file with no trailing newline: the
// section is written after exactly one blank line, and the file ends on its
// answer line.
#[test]
fn a_section_written_after_the_last_decision_of_a_file_has_one_blank_line_before_it() {
    let (dir, record, terms) = setup("The choice is final.");
    std::fs::write(&terms, terms_text("pick", "replaced: choice = pick\n", "")).unwrap();
    let bare = std::fs::read_to_string(&record).unwrap();
    std::fs::write(&record, bare.trim_end()).unwrap();
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    let after = std::fs::read_to_string(&record).unwrap();
    assert!(!after.contains("\n\n\n"), "{after}");
    let heading = after.find("### 1.1 What is the pick?").expect(&after);
    assert!(after[..heading].ends_with("**Answer:** A\n\n"), "{after}");
    assert!(after.trim_end().ends_with("**Answer:** A"), "{after}");
    let rf = adr::record::load(&record).unwrap();
    assert_eq!(rf.sections.len(), 2, "{after}");
}

// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
// A section the tool wrote that was edited by hand is no decision written by
// the tool: the entry waits, the move is to remove the section and run plan.
#[test]
fn a_hand_edited_written_section_keeps_the_entry_waiting_until_plan_writes_it_again() {
    let (dir, record, terms) = setup("The choice is final.");
    std::fs::write(&terms, terms_text("pick", "replaced: choice = pick\n", "")).unwrap();
    assert!(plan(&dir).status.success());
    let written_text = std::fs::read_to_string(&record).unwrap();
    let edited = written_text.replace("The pick is final.", "The pick is very final.");
    assert_ne!(edited, written_text);
    std::fs::write(&record, &edited).unwrap();

    let out = approve_entry(&dir, "decision");
    let err = stderr(&out);
    assert!(!out.status.success(), "{}", err);
    assert!(
        err.contains(&format!(
            "agent removes the section, then runs: adr plan {REL}"
        )),
        "{}",
        err
    );

    // Remove the section; plan writes it again and the entry passes.
    let at = edited.find("### 1.1 What is the pick?").unwrap();
    let rest = &edited[at..];
    let end = rest[4..].find("\n### ").map_or(rest.len(), |e| e + 5);
    let removed = format!("{}{}", &edited[..at], &rest[end..]);
    std::fs::write(&record, removed.trim_end().to_string() + "\n").unwrap();
    assert!(plan(&dir).status.success());
    let out = approve_entry(&dir, "decision");
    assert!(out.status.success(), "{}", stderr(&out));
}

// adr: b23d52fe-5300-4097-a043-c8837cb32a0a
// The section plan writes stands between one blank line and the next one, and
// the file ends with exactly one newline.
#[test]
fn a_written_section_has_exactly_one_blank_line_around_it() {
    let (dir, record, terms) = setup("The choice is final.");
    std::fs::write(&terms, terms_text("pick", "replaced: choice = pick\n", "")).unwrap();
    let base = std::fs::read_to_string(&record).unwrap();
    let base = base.trim_end().to_string();
    let next = question("1.3 What is next?", "Something else.");
    let next = next.trim_end();

    // Another section follows the decision.
    std::fs::write(&record, format!("{base}\n\n{next}\n")).unwrap();
    assert!(plan(&dir).status.success());
    let after = std::fs::read_to_string(&record).unwrap();
    assert!(!after.contains("\n\n\n"), "{after}");
    let s = after.find("### 1.1 What is the pick?").expect(&after);
    assert!(after[..s].ends_with("**Answer:** A\n\n"), "{after}");
    let n = after.find("### 1.3 What is next?").expect(&after);
    assert!(after[s..n].ends_with("**Answer:** A\n\n"), "{after}");
    assert!(
        after.ends_with(&format!("{}\n", next.lines().last().unwrap())),
        "{after}"
    );
    assert!(!after.ends_with("\n\n"), "{after}");

    // The decision is the last section, with a trailing newline.
    std::fs::write(&record, format!("{base}\n")).unwrap();
    // Restore the first state of the ledger-less file: plan wrote before.
    let out = plan(&dir);
    assert!(out.status.success(), "{}", said(&out));
    let after = std::fs::read_to_string(&record).unwrap();
    assert!(!after.contains("\n\n\n"), "{after}");
    let s = after.find("### 1.1 What is the pick?").expect(&after);
    assert!(after[..s].ends_with("**Answer:** A\n\n"), "{after}");
    assert!(after.ends_with("**Answer:** A\n"), "{after}");
    assert!(!after.ends_with("\n\n"), "{after}");
}
