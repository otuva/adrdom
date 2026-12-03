mod common;

use common::*;
use std::path::{Path, PathBuf};

fn body(n: &str) -> String {
    format!(
        "Problem: p{n}.\n\nStandard: s{n}.\n\n- A) x, a decision.\n  Why: w.\n  Costs: c.\n- B) y, a decision.\n  Why: w.\n  Costs: c.\n",
        n = n
    )
}

fn setup() -> PathBuf {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["decision", "other"]);
    dir
}

fn approved_rows(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv"))
        .unwrap()
        .lines()
        .filter(|l| l.contains("\tapproved\t"))
        .count()
}

/// Answers A on every question; the approval asked them all.
fn answer_all(dir: &Path, ids: &[String]) {
    for id in ids {
        let o = adr_answer(dir, id, "A");
        assert!(o.status.success(), "answer failed: {}", stderr(&o));
    }
}

fn ledger_rows(dir: &Path, event: &str) -> Vec<Vec<String>> {
    std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv"))
        .unwrap()
        .lines()
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .filter(|f| f[1] == event)
        .collect()
}

fn commit(dir: &Path, message: &str) {
    run_git(dir, &["add", "-A"]);
    let out = run_git(dir, &["commit", "-q", "-m", message]);
    assert!(
        out.status.success(),
        "commit failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The file's depends line changed since its answer: check fails it once,
/// as a changed line and never as a changed text; approve takes it and
/// writes one `depends` row of the line; check then finds neither.
fn assert_line_approved(dir: &Path, rel: &str, heading: &str) {
    let chk = adr(dir, &["check"], &[], "");
    assert!(!chk.status.success(), "check fails the changed line");
    let both = format!("{}{}", stdout(&chk), stderr(&chk));
    assert_eq!(
        both.matches("depends line changed since its approval")
            .count(),
        1,
        "check prints the line once: {}",
        both
    );
    assert!(
        !both.contains("text changed since being answered"),
        "{}",
        both
    );
    let show = adr(dir, &["show", rel], &[], "");
    let shown = format!("{}{}", stdout(&show), stderr(&show));
    assert!(
        shown.contains(&format!("owner runs: adr approve {}", rel)),
        "show names the approve: {}",
        shown
    );
    // The hook refuses a commit of the line before its approval.
    run_git(dir, &["add", "-A"]);
    let refused = run_git(dir, &["commit", "-q", "-m", "change the line"]);
    let said = format!("{}{}", stdout(&refused), stderr(&refused));
    assert!(!refused.status.success(), "the commit must fail: {}", said);
    assert!(
        said.contains("depends line changed since its approval"),
        "{}",
        said
    );
    let before = ledger_rows(dir, "depends").len();
    let path = dir.join(rel);
    let out = adr_owner(dir, &["approve", path.to_str().unwrap()], "");
    assert!(
        out.status.success(),
        "approve should accept: {}",
        stderr(&out)
    );
    assert!(
        stdout(&out).contains(&format!("depends: \"{}\" on ", heading)),
        "approve prints the line: {}",
        stdout(&out)
    );
    assert_eq!(ledger_rows(dir, "depends").len(), before + 1);
    let chk = adr(dir, &["check"], &[], "");
    let both = format!("{}{}", stdout(&chk), stderr(&chk));
    assert!(!both.contains("depends line changed"), "{}", both);
    assert!(!both.contains("text changed since"), "{}", both);
    commit(dir, "approve the line");
}

fn assert_refused(dir: &Path, rel: &str, before: usize, heading: &str) {
    let path = dir.join(rel);
    let out = adr_owner(dir, &["approve", path.to_str().unwrap()], "");
    assert!(
        !out.status.success(),
        "approve should refuse: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains(heading),
        "stderr should name the section: {}",
        err
    );
    assert!(err.contains("text changed since being answered"), "{}", err);
    assert_eq!(approved_rows(dir), before, "no approved row on refusal");
}

// adr: 9d443eeb-dcb9-4f67-b975-ebc70a48d187
// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
//
// An answered section whose depends entry is swapped for another term: the
// line alone changed, and the approval of its file takes it.
#[test]
fn approve_takes_a_swapped_uuid_entry_in_an_answered_section() {
    let dir = setup();
    let rel = "adrdom/decisions/topic-a.md";
    let content = format!(
        "# Topic A\n\n### Is A do a thing?\ndepends: decision\n\n{}",
        body("1")
    );
    let path = write_record(&dir, rel, &content);
    approve_record(&dir, rel);
    let ids = extract_ids(&std::fs::read_to_string(&path).unwrap());
    answer_all(&dir, &ids);
    commit(&dir, "answer");

    let cur = std::fs::read_to_string(&path).unwrap();
    let swapped = cur.replacen(
        "depends: 99999990-9999-9999-9999-999999999999",
        "depends: 99999991-9999-9999-9999-999999999999",
        1,
    );
    assert_ne!(
        cur, swapped,
        "fixture: the term id should be in the file: {}",
        cur
    );
    std::fs::write(&path, swapped).unwrap();
    assert_line_approved(&dir, rel, "Is A do a thing?");
    let rows = ledger_rows(&dir, "depends");
    assert_eq!(
        rows.last().unwrap()[4],
        "99999991-9999-9999-9999-999999999999"
    );
}

// adr: 9d443eeb-dcb9-4f67-b975-ebc70a48d187
// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
//
// An answered section that loses one of its entries: the approval of its
// file takes it.
#[test]
fn approve_takes_a_deleted_entry_in_an_answered_section() {
    let dir = setup();
    let rel = "adrdom/decisions/topic-a.md";
    let content = format!(
        "# Topic A\n\n### Is A do a thing?\ndepends: decision, other\n\n{}",
        body("1")
    );
    let path = write_record(&dir, rel, &content);
    approve_record(&dir, rel);
    let ids = extract_ids(&std::fs::read_to_string(&path).unwrap());
    answer_all(&dir, &ids);
    commit(&dir, "answer");

    let cur = std::fs::read_to_string(&path).unwrap();
    let cut = cur
        .lines()
        .map(|l| {
            if l.starts_with("depends: ") {
                "depends: 99999990-9999-9999-9999-999999999999".to_string()
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert_ne!(cur, cut);
    std::fs::write(&path, cut).unwrap();
    assert_line_approved(&dir, rel, "Is A do a thing?");
}

// An answered section whose depends line changed past the line, its body
// too, stays a changed text: approve refuses it.
#[test]
fn approve_refuses_an_answered_section_whose_line_and_body_changed() {
    let dir = setup();
    let rel = "adrdom/decisions/topic-a.md";
    let content = format!(
        "# Topic A\n\n### Is A do a thing?\ndepends: decision, other\n\n{}",
        body("1")
    );
    let path = write_record(&dir, rel, &content);
    approve_record(&dir, rel);
    let ids = extract_ids(&std::fs::read_to_string(&path).unwrap());
    answer_all(&dir, &ids);
    commit(&dir, "answer");

    let cur = std::fs::read_to_string(&path).unwrap();
    let edited = cur
        .replacen(", 99999991-9999-9999-9999-999999999999", "", 1)
        .replacen("Problem: p1.", "Problem: p1 changed.", 1);
    assert_ne!(cur, edited);
    std::fs::write(&path, edited).unwrap();
    let before = approved_rows(&dir);
    assert_refused(&dir, rel, before, "Is A do a thing?");
}

// An untouched frozen section beside a new heading is no false positive.
#[test]
fn approve_accepts_an_untouched_answered_section_with_a_new_heading() {
    let dir = setup();
    let rel = "adrdom/decisions/topic-a.md";
    let content = format!(
        "# Topic A\n\n### Is A do a thing?\ndepends: decision, other\n\n{}",
        body("1")
    );
    let path = write_record(&dir, rel, &content);
    approve_record(&dir, rel);
    let ids = extract_ids(&std::fs::read_to_string(&path).unwrap());
    answer_all(&dir, &ids);

    let mut cur = std::fs::read_to_string(&path).unwrap();
    cur.push_str(&format!(
        "\n### Is B do a thing?\ndepends: decision\n\n{}",
        body("2")
    ));
    std::fs::write(&path, cur).unwrap();
    let out = adr_owner(&dir, &["approve", path.to_str().unwrap()], "");
    assert!(
        out.status.success(),
        "approve should accept: {}",
        stderr(&out)
    );
}

// Only the answer set on an answered section changes, to a set on an
// answered question approve never froze: approve refuses it by the set
// rule, never as a changed text, and check fails it.
#[test]
fn approve_refuses_a_changed_answer_set_on_an_answered_section() {
    let dir = setup();
    let rel = "adrdom/decisions/topic-a.md";
    let content = format!(
        "# Topic A\n\n### Is A do a thing?\ndepends: decision\n\n{}\n### Is B stand on A?\ndepends: Is A do a thing?=A\n\n{}",
        body("1"),
        body("2")
    );
    let path = write_record(&dir, rel, &content);
    approve_record(&dir, rel);
    let ids = extract_ids(&std::fs::read_to_string(&path).unwrap());
    answer_all(&dir, &ids);
    commit(&dir, "answer");

    let cur = std::fs::read_to_string(&path).unwrap();
    assert!(cur.contains("=A\n"), "fixture: {}", cur);
    std::fs::write(&path, cur.replacen("=A\n", "=*\n", 1)).unwrap();
    let before = approved_rows(&dir);
    let out = adr_owner(&dir, &["approve", path.to_str().unwrap()], "");
    assert!(!out.status.success(), "approve should refuse");
    let err = stderr(&out);
    assert!(
        err.contains("which is answered, under an answer set"),
        "{}",
        err
    );
    assert!(
        !err.contains("text changed since being answered"),
        "{}",
        err
    );
    assert_eq!(approved_rows(&dir), before, "no approved row on refusal");
    let chk = adr(&dir, &["check"], &[], "");
    assert!(!chk.status.success(), "check also fails it");
}

/// The section of `heading` in `content`, its `depends:` line set to `line`.
fn with_depends_line(content: &str, heading: &str, line: &str) -> String {
    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
    let at = lines
        .iter()
        .position(|l| *l == format!("### {}", heading))
        .unwrap();
    let dep = (at + 1..lines.len())
        .find(|&j| lines[j].starts_with("depends: "))
        .unwrap();
    lines[dep] = line.to_string();
    lines.join("\n") + "\n"
}

// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
//
// An answered question whose changed depends line names a question of
// another topic file, by heading or by identifier: the line is judged as an
// open question's line is, and approve refuses it as naming a decision of
// another topic file.
#[test]
fn approve_refuses_a_changed_answered_line_naming_another_files_question() {
    let dir = setup();
    let rel_b = "adrdom/decisions/topic-b.md";
    let path_b = write_record(
        &dir,
        rel_b,
        &format!(
            "# Topic B\n\n### Is B do a thing?\ndepends: decision\n\n{}",
            body("2")
        ),
    );
    approve_record(&dir, rel_b);
    let b_id = extract_ids(&std::fs::read_to_string(&path_b).unwrap())[0].clone();
    answer_all(&dir, std::slice::from_ref(&b_id));
    let rel = "adrdom/decisions/topic-a.md";
    let path = write_record(
        &dir,
        rel,
        &format!(
            "# Topic A\n\n### Is A do a thing?\ndepends: decision\n\n{}",
            body("1")
        ),
    );
    approve_record(&dir, rel);
    let ids = extract_ids(&std::fs::read_to_string(&path).unwrap());
    answer_all(&dir, &ids);
    commit(&dir, "answer");
    let answered = std::fs::read_to_string(&path).unwrap();

    for line in [
        "depends: Is B do a thing?".to_string(),
        format!("depends: {}", b_id),
    ] {
        std::fs::write(
            &path,
            with_depends_line(&answered, "Is A do a thing?", &line),
        )
        .unwrap();
        let before = ledger_rows(&dir, "depends").len();
        let out = adr_owner(&dir, &["approve", path.to_str().unwrap()], "");
        assert!(!out.status.success(), "approve should refuse {}", line);
        let err = stderr(&out);
        assert!(
            err.contains("\"Is A do a thing?\" depends on")
                && err.contains("a decision of another topic file"),
            "{}: {}",
            line,
            err
        );
        assert!(
            !err.contains("text changed since being answered"),
            "{}",
            err
        );
        assert_eq!(ledger_rows(&dir, "depends").len(), before);
    }
}

// adr: 1ae15839-2d24-49bd-9d32-ff7204b068f6
//
// An answered question whose changed depends line names three questions of
// its file: the cap on a depends line refuses it as it refuses an open
// question's line.
#[test]
fn approve_refuses_a_changed_answered_line_naming_three_questions() {
    let dir = setup();
    let rel = "adrdom/decisions/topic-a.md";
    let mut content = String::from("# Topic A\n");
    for (h, n) in [
        ("Is A do a thing?", "1"),
        ("Is B do a thing?", "2"),
        ("Is C do a thing?", "3"),
        ("Is D do a thing?", "4"),
    ] {
        content.push_str(&format!("\n### {}\ndepends: decision\n\n{}", h, body(n)));
    }
    let path = write_record(&dir, rel, &content);
    approve_record(&dir, rel);
    let ids = extract_ids(&std::fs::read_to_string(&path).unwrap());
    answer_all(&dir, &ids);
    commit(&dir, "answer");

    let answered = std::fs::read_to_string(&path).unwrap();
    let line = format!("depends: {}, {}, {}", ids[0], ids[1], ids[2]);
    std::fs::write(
        &path,
        with_depends_line(&answered, "Is D do a thing?", &line),
    )
    .unwrap();
    let before = ledger_rows(&dir, "depends").len();
    let out = adr_owner(&dir, &["approve", path.to_str().unwrap()], "");
    assert!(!out.status.success(), "approve should refuse");
    let err = stderr(&out);
    assert!(
        err.contains("\"Is D do a thing?\" depends on 3 questions, the most is 2"),
        "{}",
        err
    );
    assert!(
        !err.contains("text changed since being answered"),
        "{}",
        err
    );
    assert_eq!(ledger_rows(&dir, "depends").len(), before);
}
