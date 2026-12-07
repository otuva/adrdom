// The length rules of a question's options: what `approve` refuses on a
// question not yet answered. Each fixture goes through a real approve, then
// the long text is put back and approve runs again.
mod common;

use adr::terms;
use common::*;
use std::path::PathBuf;

fn words(n: usize) -> String {
    format!("{}.", vec!["word"; n].join(" "))
}

fn question(heading: &str, a: &str, a_why: &str, a_costs: &str) -> String {
    format!(
        "# Example\n\n### {}\ndepends: decision\n\nProblem: a decision is unclear.\n\nStandard: plain words.\n\n- A) {}\n  Why: {}\n  Costs: {}\n- B) No.\n  Why: w.\n  Costs: c.\n",
        heading, a, a_why, a_costs
    )
}

fn is_body_line(l: &str) -> bool {
    let t = l.trim_start();
    t.starts_with("- A) ")
        || t.starts_with("- B) ")
        || t.starts_with("Why:")
        || t.starts_with("Costs:")
}

fn shortened(content: &str) -> String {
    content
        .lines()
        .map(|l| {
            let t = l.trim_start();
            let ind = &l[..l.len() - t.len()];
            if t.starts_with("- A) ") || t.starts_with("- B) ") {
                format!("{}{}Yes.", ind, &t[..5])
            } else if t.starts_with("Why:") {
                format!("{}Why: w.", ind)
            } else if t.starts_with("Costs:") {
                format!("{}Costs: c.", ind)
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// Approve takes the short version (approve refuses the long one), then the
/// body lines are put back, so the second approve meets them.
fn setup(content: &str) -> (common::TestRepo, PathBuf) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["decision"]);
    let rec = write_record(&dir, "adrdom/decisions/example.md", &shortened(content));
    approve_record(&dir, "adrdom/decisions/example.md");
    let mut orig = content.lines().filter(|l| is_body_line(l));
    let text = std::fs::read_to_string(&rec).unwrap();
    let back: Vec<String> = text
        .lines()
        .map(|l| {
            if is_body_line(l) {
                orig.next().unwrap().to_string()
            } else {
                l.to_string()
            }
        })
        .collect();
    // Approve cannot take these lines, so the approval rows are written by
    // hand: approve is the second stop for text that reaches it.
    std::fs::write(&rec, back.join("\n") + "\n").unwrap();
    let rf = adr::record::load(&rec).unwrap();
    let rel = "adrdom/decisions/example.md";
    let later = "2099-01-01T00:00:00Z";
    append_ledger_row_at(
        &dir,
        "approved",
        "-",
        &adr::record::plan_hash(&rf),
        rel,
        later,
    );
    append_ledger_row_at(
        &dir,
        "context",
        "-",
        &adr::record::context_hash(&rf),
        rel,
        later,
    );
    (dir, rec)
}

fn unapproved(content: &str) -> (common::TestRepo, PathBuf) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["decision"]);
    let rec = write_record(&dir, "adrdom/decisions/example.md", content);
    (dir, rec)
}

fn both(o: &std::process::Output) -> String {
    format!("{}{}", stdout(o), stderr(o))
}

fn approve(dir: &std::path::Path, rec: &std::path::Path) -> std::process::Output {
    adr_owner(dir, &["approve", rec.to_str().unwrap()], "")
}

fn refused_for(content: &str, kind: &str) -> bool {
    let (dir, rec) = setup(content);
    let asked = asked_row_count(&dir);
    let out = approve(&dir, &rec);
    let err = stderr(&out);
    let refused = !out.status.success() && err.contains(&format!("the {} has", kind));
    if refused {
        assert!(err.contains("agent rewrites the "), "{}", err);
        assert_eq!(
            asked_row_count(&dir),
            asked,
            "a refusal writes no asked row"
        );
    }
    refused
}

// adr: b3cb190d-d6f1-4930-bdcd-7827e31ac62a
#[test]
fn an_option_under_a_does_heading_holds_one_word() {
    let (dir, rec) = setup(&question(
        "Does the decision hold?",
        "Yes: because.",
        "w.",
        "c.",
    ));
    let out = approve(&dir, &rec);
    assert!(!out.status.success());
    assert!(
        stderr(&out).contains("the option has 2 words, the most is 1; agent rewrites the option"),
        "{}",
        stderr(&out)
    );

    let (dir, rec) = setup(&question("Does the decision hold?", "Yes.", "w.", "c."));
    let asked = asked_row_count(&dir);
    let out = approve(&dir, &rec);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(asked_row_count(&dir), asked + 1, "asked again as edited");

    // A heading that does not open with Does takes a sentence.
    let (dir, rec) = setup(&question(
        "What does the decision hold?",
        "It holds the rule.",
        "w.",
        "c.",
    ));
    assert!(approve(&dir, &rec).status.success());
    let _ = dir;
}

// adr: d808917b-0717-45ad-ab83-9fa274b9a9d4
#[test]
fn approve_refuses_an_option_over_the_word_limit() {
    assert!(refused_for(
        &question("What does the decision hold?", &words(25), "w.", "c."),
        "option"
    ));
}

// adr: 8f324216-80a3-4012-b689-e27b6eea7714
#[test]
fn the_word_limit_of_an_option_is_twenty() {
    assert_eq!(adr::tells::WORD_LIMIT, 20);
    assert!(!refused_for(
        &question("What does the decision hold?", &words(20), "w.", "c."),
        "option"
    ));
    assert!(refused_for(
        &question("What does the decision hold?", &words(21), "w.", "c."),
        "option"
    ));
}

// adr: 8f324216-80a3-4012-b689-e27b6eea7714
#[test]
fn an_apostrophe_inside_a_word_joins_it_for_the_limit() {
    // Nineteen words and "widget's": twenty words, as an agent counts them.
    let twenty = format!("{} widget's.", vec!["word"; 19].join(" "));
    assert!(!refused_for(
        &question("What does the decision hold?", &twenty, "w.", "c."),
        "option"
    ));
    let twenty_one = format!("{} widget's.", vec!["word"; 20].join(" "));
    assert!(refused_for(
        &question("What does the decision hold?", &twenty_one, "w.", "c."),
        "option"
    ));
}

#[test]
fn the_word_limit_holds_for_the_why_line() {
    // adr: 0487a1cf-eb61-4bf8-bd16-eed899d22d2c
    assert!(!refused_for(
        &question("What does the decision hold?", "Short.", &words(20), "c."),
        "Why line"
    ));
    assert!(refused_for(
        &question("What does the decision hold?", "Short.", &words(21), "c."),
        "Why line"
    ));
}

#[test]
fn the_word_limit_holds_for_the_costs_line() {
    // adr: c96518bf-470d-45c0-8b86-eaf8f54cb490
    assert!(!refused_for(
        &question("What does the decision hold?", "Short.", "w.", &words(20)),
        "Costs line"
    ));
    assert!(refused_for(
        &question("What does the decision hold?", "Short.", "w.", &words(21)),
        "Costs line"
    ));
}

#[test]
fn the_word_limit_does_not_read_an_answered_question() {
    // adr: 55a8abb2-0f6d-430b-99f9-a378f3f154e5
    // The first question was answered with an option over the limit (hand-
    // written ledger rows: approve would have refused it). Approving again
    // still passes and never names the first.
    let first = question("What does the decision hold?", &words(30), "w.", "c.");
    let second = "\n### What else does the decision hold?\ndepends: What does the decision hold?=A\n\nProblem: a decision is unclear.\n\nStandard: plain words.\n\n- A) Short.\n  Why: w.\n  Costs: c.\n- B) No.\n  Why: w.\n  Costs: c.\n";
    let (dir, rec) = setup(&format!("{}{}", first, second));
    let text = std::fs::read_to_string(&rec).unwrap();
    let start = text.find("### What does the decision hold?").unwrap();
    let end = text.find("\n### What else").unwrap();
    let section = text[start..end].trim_end().to_string();
    let id = extract_ids(&section)[0].clone();
    let hash = mirror_section_hash(&section);
    // The answer comes after the ask, as answer writes it, and both after
    // the rows the first approve wrote.
    append_ledger_row_at(&dir, "asked", &id, &hash, "-", "2099-01-02T00:00:00Z");
    append_ledger_row_at(&dir, "answered", &id, &hash, "A", "2099-01-02T00:00:01Z");
    let with_answer = format!(
        "{}\n\n**Answer:** A\n{}",
        text[..end].trim_end(),
        &text[end..]
    );
    std::fs::write(&rec, with_answer).unwrap();

    let out = approve(&dir, &rec);
    assert!(!stderr(&out).contains("the option has"), "{}", stderr(&out));
    assert!(out.status.success(), "{}", stderr(&out));
    // check never reads the answered question either.
    let chk = both(&adr(&dir, &["check"], &[], ""));
    assert!(!chk.contains("the option has 30"), "{}", chk);
}

// adr: d808917b-0717-45ad-ab83-9fa274b9a9d4
#[test]
fn check_approve_and_plan_find_a_too_long_option_before_approval() {
    let long = question("What does the decision hold?", &words(25), "w.", "c.");
    let (dir, rec) = unapproved(&long);
    let out = both(&adr(&dir, &["check"], &[], ""));
    assert!(out.contains("the option has 25 words"), "{}", out);
    let out = adr_owner(&dir, &["approve", rec.to_str().unwrap()], "");
    assert!(!out.status.success());
    assert!(
        stderr(&out).contains("the option has 25 words"),
        "{}",
        stderr(&out)
    );
    assert!(
        stderr(&out).contains("agent rewrites the "),
        "{}",
        stderr(&out)
    );
    let out = adr(&dir, &["plan", rec.to_str().unwrap()], &[], "");
    let all = format!("{}{}", stdout(&out), stderr(&out));
    assert!(all.contains("the option has 25 words"), "{}", all);
    assert!(!all.contains("owner runs: adr approve"), "{}", all);
}

// adr: b3cb190d-d6f1-4930-bdcd-7827e31ac62a
#[test]
fn check_and_approve_find_a_many_word_option_under_a_does_heading() {
    let (dir, rec) = unapproved(&question(
        "Does the decision hold?",
        "Yes: because.",
        "w.",
        "c.",
    ));
    let out = both(&adr(&dir, &["check"], &[], ""));
    assert!(
        out.contains("the option has 2 words, the most is 1; agent rewrites the option"),
        "{}",
        out
    );
    let out = adr_owner(&dir, &["approve", rec.to_str().unwrap()], "");
    assert!(!out.status.success());
    assert!(
        stderr(&out).contains("agent rewrites the option"),
        "{}",
        stderr(&out)
    );
}

// adr: d808917b-0717-45ad-ab83-9fa274b9a9d4
#[test]
fn plan_reports_a_too_long_option_while_another_heading_waits_for_its_body() {
    let long = question("What does the decision hold?", &words(25), "w.", "c.");
    let content = format!(
        "{}\n### What does the decision name?\ndepends: decision\n",
        long
    );
    let (dir, rec) = unapproved(&content);
    let out = adr(&dir, &["plan", rec.to_str().unwrap()], &[], "");
    let all = both(&out);
    // Lines first: the neighbours of each heading come with no line yet.
    assert!(all.contains("the option has 25 words"), "{}", all);
}

// --- The word limit of a definition ----------------------------------------

const TERM_ID: &str = "11111111-1111-1111-1111-111111111111";

fn terms_text(definition: &str, aliases: &str) -> String {
    format!("# Terms\n\n## widget\nid: {TERM_ID}\ndefinition: {definition}\naliases: {aliases}\n")
}

/// A repository whose terms file holds `definition` as approved and committed:
/// the rows approve writes, written by hand since approve would refuse it.
fn approved_definition(definition: &str) -> TestRepo {
    let dir = init_repo();
    std::fs::create_dir_all(dir.join("adrdom/state")).unwrap();
    let content = terms_text(definition, "");
    approve_terms_via_ledger(&dir, &content);
    let tf = terms::load(&dir.join("adrdom/terms.md")).unwrap();
    append_ledger_row(
        &dir,
        "term",
        TERM_ID,
        &terms::term_hash(&tf.terms[0]),
        "widget",
    );
    commit(&dir, "approve the terms");
    dir
}

fn approve_terms(dir: &std::path::Path) -> std::process::Output {
    adr_owner(
        dir,
        &["approve", dir.join("adrdom/terms.md").to_str().unwrap()],
        "",
    )
}

// adr: da2947b8-7bd9-401f-94dc-81ebeff9e7f7
#[test]
fn approve_refuses_a_new_definition_over_the_word_limit() {
    let dir = init_repo();
    std::fs::create_dir_all(dir.join("adrdom")).unwrap();
    std::fs::write(
        dir.join("adrdom/terms.md"),
        "# Terms\n\n## widget\ndefinition: ".to_string() + &words(21) + "\naliases: \n",
    )
    .unwrap();
    let out = approve_terms(&dir);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(
        stderr(&out).contains("definition has 21 words, the most is 20"),
        "{}",
        stderr(&out)
    );
}

// adr: da2947b8-7bd9-401f-94dc-81ebeff9e7f7, 45dde93e-9b20-4c87-a111-f41ece03a44a
#[test]
fn an_approved_definition_over_the_word_limit_passes_check_and_an_alias_change() {
    let dir = approved_definition(&words(21));
    let chk = adr(&dir, &["check"], &[], "");
    assert!(
        !both(&chk).contains("definition has"),
        "check judged an approved definition: {}",
        both(&chk)
    );
    std::fs::write(
        dir.join("adrdom/terms.md"),
        terms_text(&words(21), "gadget"),
    )
    .unwrap();
    let out = approve_terms(&dir);
    assert!(out.status.success(), "{}", stderr(&out));
}

// adr: da2947b8-7bd9-401f-94dc-81ebeff9e7f7
#[test]
fn editing_an_approved_definition_over_the_word_limit_is_judged() {
    let dir = approved_definition(&words(21));
    std::fs::write(dir.join("adrdom/terms.md"), terms_text(&words(22), "")).unwrap();
    let out = approve_terms(&dir);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(
        stderr(&out).contains("definition has 22 words, the most is 20"),
        "{}",
        stderr(&out)
    );
}

// adr: 45dde93e-9b20-4c87-a111-f41ece03a44a
#[test]
fn an_approved_three_sentence_definition_passes_an_alias_change_and_an_edit_is_judged() {
    let three = "One. Two. Three.";
    let dir = approved_definition(three);
    std::fs::write(dir.join("adrdom/terms.md"), terms_text(three, "gadget")).unwrap();
    let out = approve_terms(&dir);
    assert!(out.status.success(), "{}", stderr(&out));
    commit(&dir, "approve the alias");
    std::fs::write(
        dir.join("adrdom/terms.md"),
        terms_text("One. Two. Three. Four.", "gadget"),
    )
    .unwrap();
    let out = approve_terms(&dir);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(
        stderr(&out).contains("sentences, the most is 2"),
        "{}",
        stderr(&out)
    );
}
