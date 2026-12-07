// A decision a supersedes line names for standing on its target stays current
// under an answer set on its entry.
//
// adr: 76d61368-2837-486a-9e62-5448b5a32b11 "What does keep current a decision a supersedes line names for standing on its target?"
#![allow(dead_code)]
mod common;

use common::*;
use std::path::PathBuf;

const O: &str = "Is A do a thing?";
const C: &str = "Is B do a thing?";
const Q: &str = "Is A do another thing?";

/// A repository whose topic file `STAYS_REL` holds O and C (C standing on O
/// under `=A`), both answered A and committed, then `extra` (questions written
/// under them) and the question Q with the supersedes line `supersedes`,
/// planned. Returns the identifiers of O and C.
fn carry_repo_with(supersedes: &str, extra: &str, q_depends: &str) -> (PathBuf, Vec<String>) {
    let (dir, text, ids) = two_answered_decisions();
    let mut changed = text;
    changed.push_str(extra);
    changed.push_str(&format!(
        "\n### {Q}\ndepends: {q_depends}\nsupersedes: {supersedes}\n\n{}",
        numbered_body("3")
    ));
    std::fs::write(dir.join(STAYS_REL), changed).unwrap();
    plan_record(&dir, STAYS_REL);
    (dir, ids)
}

fn carry_repo(supersedes: &str) -> (PathBuf, Vec<String>) {
    carry_repo_with(supersedes, "", "decision")
}

fn approve(dir: &std::path::Path) -> std::process::Output {
    adr_owner(dir, &["approve", dir.join(STAYS_REL).to_str().unwrap()], "")
}

fn text(dir: &std::path::Path) -> String {
    std::fs::read_to_string(dir.join(STAYS_REL)).unwrap()
}

fn id_under(content: &str, heading: &str) -> String {
    let mut lines = content
        .lines()
        .skip_while(|l| *l != format!("### {}", heading));
    lines.next();
    lines
        .find_map(|l| l.strip_prefix("id: "))
        .unwrap()
        .to_string()
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: 796a2544-43e5-43db-b5d3-8a4e737ec9c6
//
// At an answer in the set, the carried decision stays current standing on the
// answered question under the set, its depends line is written to the ledger,
// the decision it stood on is superseded and struck, and the file reads as
// approved.
#[test]
fn an_answer_in_the_set_keeps_the_carried_decision_current() {
    let (dir, ids) = carry_repo(&format!("{O}, {C}=A"));
    let out = adr_owner(
        &dir,
        &["approve", dir.join(STAYS_REL).to_str().unwrap()],
        "",
    );
    assert!(out.status.success(), "approve: {}", stderr(&out));
    let asked = text(&dir);
    assert!(
        asked.contains(&format!("supersedes: {}, {}=A", ids[0], ids[1])),
        "{}",
        asked
    );
    let q = id_under(&asked, Q);
    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap_or_default();
    assert!(
        ledger.contains(&format!("assumes\t{}\t", q)) && ledger.contains(&ids[1]),
        "{}",
        ledger
    );
    let out = adr_answer(&dir, &q, "A");
    assert!(out.status.success(), "answer: {}", stderr(&out));
    let after = text(&dir);
    assert!(after.contains(&format!("depends: {}=A", q)), "{}", after);
    assert!(
        after.contains(C) && !after.contains(&format!("### {O}")),
        "{}",
        after
    );
    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap_or_default();
    assert!(
        ledger.lines().any(|l| l.contains("\tdepends\t")
            && l.contains(&ids[1])
            && l.contains(&format!("\t{}=A\t", q))),
        "{}",
        ledger
    );
    assert!(
        ledger
            .lines()
            .any(|l| l.contains("\tsuperseded\t") && l.contains(&ids[0])),
        "{}",
        ledger
    );
    assert!(
        !ledger
            .lines()
            .any(|l| l.contains("\tsuperseded\t") && l.contains(&ids[1])),
        "{}",
        ledger
    );
    let shown = stdout(&adr(&dir, &["show", STAYS_REL], &[], ""));
    assert!(shown.starts_with("[approved]"), "{}", shown);
    let check = adr(&dir, &["check"], &[], "");
    assert!(
        check.status.success(),
        "check: {}{}",
        stdout(&check),
        stderr(&check)
    );
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: da80931c-68cf-4c51-acce-060307bbd973
//
// At an answer outside the set the carried decision leaves force as any
// decision the line names does; before the answer it stands where it stood.
#[test]
fn an_answer_outside_the_set_supersedes_the_carried_decision() {
    let (dir, ids) = carry_repo(&format!("{O}, {C}=A"));
    assert!(approve(&dir).status.success());
    let q = id_under(&text(&dir), Q);
    assert!(text(&dir).contains(&format!("### {C}")));
    let out = adr_answer(&dir, &q, "B");
    assert!(out.status.success(), "answer: {}", stderr(&out));
    let after = text(&dir);
    assert!(!after.contains(&format!("### {C}")), "{}", after);
    assert!(!after.contains(&format!("### {O}")), "{}", after);
    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    for id in &ids {
        assert!(
            ledger
                .lines()
                .any(|l| l.contains("\tsuperseded\t") && l.contains(id.as_str())),
            "{}",
            ledger
        );
    }
    let check = adr(&dir, &["check"], &[], "");
    assert!(
        check.status.success(),
        "check: {}{}",
        stdout(&check),
        stderr(&check)
    );
}

fn refused_with(out: &std::process::Output, words: &str) {
    assert!(
        !out.status.success(),
        "approve took the plan: {}",
        stdout(out)
    );
    let said = format!("{}{}", stdout(out), stderr(out));
    assert!(said.contains(words), "no \"{}\" in: {}", words, said);
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: 9afe335c-2a7a-4625-b115-f74d3f091cac
//
// A set is allowed on a decision standing on another entry of the line.
#[test]
fn a_set_on_an_entry_standing_on_nothing_of_the_line_is_refused() {
    let (dir, _) = carry_repo(&format!("{O}=A, {C}"));
    refused_with(
        &approve(&dir),
        "which stands on nothing its supersedes line names",
    );
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: 9afe335c-2a7a-4625-b115-f74d3f091cac
//
// A set is allowed on a question of the superseding question's topic file.
#[test]
fn a_set_on_a_decision_of_another_topic_file_is_refused() {
    let (dir, _) = carry_repo(&format!("{O}, {C}"));
    // The pair moves to its own file: the decisions are those of topic-b.
    let b = "adrdom/decisions/topic-b.md";
    write_record(
        &dir,
        b,
        &format!(
            "# Topic B\n\n### Is W do a thing?\ndepends: decision\n\n{}\n### Is V do a thing?\ndepends: Is W do a thing?=A\n\n{}",
            numbered_body("4"),
            numbered_body("5")
        ),
    );
    approve_record(&dir, b);
    let ids = extract_ids(&std::fs::read_to_string(dir.join(b)).unwrap());
    for id in &ids {
        assert!(adr_answer(&dir, id, "A").status.success());
    }
    commit(&dir, "topic b");
    let mut a = text(&dir);
    a = a.replace(
        &format!("supersedes: {O}, {C}\n"),
        "supersedes: Is W do a thing?, Is V do a thing?=A\n",
    );
    std::fs::write(dir.join(STAYS_REL), a).unwrap();
    plan_record(&dir, STAYS_REL);
    refused_with(&approve(&dir), "which is in adrdom/decisions/topic-b.md");
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
//
// A set holds letters of the superseding question's options.
#[test]
fn a_set_naming_a_letter_the_question_lacks_is_refused() {
    let (dir, _) = carry_repo(&format!("{O}, {C}=A|C"));
    refused_with(&approve(&dir), "naming option C, which it does not have");
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: 010901e0-c02d-49eb-98bc-d584756d7f51
//
// The depends line of the carried decision, once turned, names two questions
// at most.
#[test]
fn a_carried_line_over_two_questions_is_refused() {
    let (dir, text0, ids) = two_answered_decisions();
    let mut t = text0;
    t.push_str(&format!(
        "\n### Is X do a thing?\ndepends: decision\n\n{}\n### Is Y do a thing?\ndepends: decision\n\n{}",
        numbered_body("6"),
        numbered_body("7")
    ));
    std::fs::write(dir.join(STAYS_REL), &t).unwrap();
    approve_record(&dir, STAYS_REL);
    let all = extract_ids(&std::fs::read_to_string(dir.join(STAYS_REL)).unwrap());
    for id in &all[2..] {
        assert!(adr_answer(&dir, id, "A").status.success());
    }
    commit(&dir, "x and y");
    let mut t = text(&dir);
    t = with_depends_line(
        &t,
        C,
        &format!("depends: {}, {}, {}", ids[0], all[2], all[3]),
    );
    t.push_str(&format!(
        "\n### {Q}\ndepends: decision\nsupersedes: {O}, {C}=A\n\n{}",
        numbered_body("3")
    ));
    std::fs::write(dir.join(STAYS_REL), t).unwrap();
    plan_record(&dir, STAYS_REL);
    refused_with(
        &approve(&dir),
        "whose depends line would name 3 questions, the most is 2",
    );
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: b30c29aa-f2b4-4792-9c9f-acc645a29d4e
//
// The questions standing on the superseding question, the carried decision
// counted among them, are four at most.
#[test]
fn a_fifth_question_on_the_superseding_question_is_refused() {
    let mut extra = String::new();
    for n in 0..4 {
        extra.push_str(&format!(
            "\n### Is {n} on another thing?\ndepends: {Q}=A\n\n{}",
            numbered_body("8")
        ));
    }
    let (dir, _) = carry_repo_with(&format!("{O}, {C}=A"), &extra, "decision");
    refused_with(&approve(&dir), "5 questions stand on");
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: 5a9d5075-6e44-48ac-8c86-f5e4d7280f74
//
// The approval view of the file shows the carried decision apart from every
// other change of the plan.
#[test]
fn the_approval_view_lists_the_carried_decision_apart() {
    let (dir, ids) = carry_repo(&format!("{O}, {C}=A"));
    let lines: Vec<String> = stdout(&adr(&dir, &["show", STAYS_REL], &[], ""))
        .lines()
        .map(str::to_string)
        .collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("stays current, carried at an answer in A of"))
        .unwrap_or_else(|| panic!("no carried line: {:#?}", lines));
    assert!(
        lines[at].contains(&ids[0]) && lines[at].contains(&ids[1]),
        "{}",
        lines[at]
    );
    let last_question = lines
        .iter()
        .rposition(|l| l.starts_with(&format!("+ \"{Q}\"")) || l.starts_with("  + "))
        .unwrap();
    assert!(
        at > last_question,
        "apart, after the questions: {:#?}",
        lines
    );
}

const E: &str = "Is E do a thing?";

/// `two_answered_decisions` with a third decision E standing on C (`=A`),
/// answered and committed, then Q planned with `supersedes: O, C=A, E=A` and
/// `extra` written under it.
fn chain_repo(extra: &str) -> (PathBuf, Vec<String>) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["decision", "other"]);
    write_record(
        &dir,
        STAYS_REL,
        &format!(
            "# Topic A\n\n### {O}\ndepends: decision\n\n{}\n### {C}\ndepends: {O}=A\n\n{}\n### {E}\ndepends: {C}=A\n\n{}",
            numbered_body("1"),
            numbered_body("2"),
            numbered_body("5")
        ),
    );
    approve_record(&dir, STAYS_REL);
    let ids = extract_ids(&text(&dir));
    for id in &ids {
        assert!(adr_answer(&dir, id, "A").status.success());
    }
    commit(&dir, "chain");
    let mut t = text(&dir);
    t.push_str(extra);
    t.push_str(&format!(
        "\n### {Q}\ndepends: decision\nsupersedes: {O}, {C}=A, {E}=A\n\n{}",
        numbered_body("3")
    ));
    std::fs::write(dir.join(STAYS_REL), t).unwrap();
    plan_record(&dir, STAYS_REL);
    (dir, ids)
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
//
// With C standing on O and E standing on C, both carried, an answer in the
// set turns C onto the answered question and leaves E standing on C.
#[test]
fn a_chain_of_carried_decisions_turns_only_the_one_standing_on_the_superseded() {
    let (dir, ids) = chain_repo("");
    let out = approve(&dir);
    assert!(out.status.success(), "approve: {}", stderr(&out));
    let q = id_under(&text(&dir), Q);
    let a = adr_answer(&dir, &q, "A");
    assert!(a.status.success(), "answer: {}", stderr(&a));
    let after = text(&dir);
    let line_of = |heading: &str| {
        let mut lines = after.lines().skip_while(|l| *l != format!("### {heading}"));
        lines
            .find(|l| l.starts_with("depends: "))
            .unwrap()
            .to_string()
    };
    assert_eq!(line_of(C), format!("depends: {q}=A"), "{after}");
    assert_eq!(line_of(E), format!("depends: {}=A", ids[1]), "{after}");
    let c = adr(&dir, &["check"], &[], "");
    assert!(c.status.success(), "check: {}{}", stdout(&c), stderr(&c));
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: b30c29aa-f2b4-4792-9c9f-acc645a29d4e
//
// A carried decision counts among the questions standing on the answered
// question only where it comes to stand on it: three questions, C turned
// onto it and E, which stays on C, are four, not five.
#[test]
fn the_cap_counts_a_carried_decision_only_where_it_comes_to_stand_on_the_question() {
    let mut extra = String::new();
    for n in 0..3 {
        extra.push_str(&format!(
            "\n### Is {n} on another thing?\ndepends: {Q}=A\n\n{}",
            numbered_body("8")
        ));
    }
    let (dir, _) = chain_repo(&extra);
    let out = approve(&dir);
    assert!(out.status.success(), "approve: {}", stderr(&out));
}

/// The carry repository approved, the identifier of Q, and the file text
/// changed by `edit` before the owner answers Q.
fn carry_then_edit(edit: impl Fn(&str, &[String]) -> String) -> (PathBuf, String) {
    let (dir, ids) = carry_repo(&format!("{O}, {C}=A"));
    assert!(approve(&dir).status.success());
    let q = id_under(&text(&dir), Q);
    let edited = edit(&text(&dir), &ids);
    std::fs::write(dir.join(STAYS_REL), edited).unwrap();
    (dir, q)
}

fn refused_untouched(dir: &std::path::Path, q: &str, words: &str) {
    let files = text(dir);
    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap_or_default();
    let out = adr_answer(dir, q, "A");
    refused_with(&out, words);
    assert_eq!(text(dir), files);
    assert_eq!(
        std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap_or_default(),
        ledger
    );
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: dad5273c-afe2-4ab1-a451-e2a5d4d9a26d
//
// The carry turns the depends line of a carried decision and writes its row
// from the text as it stands: a carried decision whose text was edited is not
// taken in; the answer is refused with the finding check prints.
#[test]
fn an_answer_is_refused_while_a_carried_decision_has_an_edited_text() {
    let (dir, q) = carry_then_edit(|t, _| t.replace("Problem: p2.", "Problem: p2 edited."));
    refused_untouched(&dir, &q, "text changed since being answered");
}

// adr: 76d61368-2837-486a-9e62-5448b5a32b11
// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
//
// A carried decision whose depends line changed since its approval waits for
// the approval of its topic file: the carry does not take that line in.
#[test]
fn an_answer_is_refused_while_a_carried_decision_has_an_unapproved_depends_line() {
    let (dir, q) = carry_then_edit(|t, ids| {
        t.replace(
            &format!("depends: {}=A", ids[0]),
            &format!("depends: {}=B", ids[0]),
        )
    });
    let check = adr(&dir, &["check"], &[], "");
    assert!(
        said_of(&check).contains("depends line changed since its approval"),
        "{}",
        said_of(&check)
    );
    refused_untouched(&dir, &q, "depends line changed since its approval");
}

fn said_of(out: &std::process::Output) -> String {
    format!("{}{}", stdout(out), stderr(out))
}
