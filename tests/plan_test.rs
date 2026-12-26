// `adr plan <file>` and the lines: the planning steps, the records they
// leave (the neighbours of a heading in adrdom/state/neighbours.tsv, the
// reader's rows of a body in adrdom/state/reader.tsv), and what approve
// refuses without them.
// The embedding model and the reader are the fakes; nothing here goes
// through `adr_owner`, whose approve would plan first, so every refusal is
// the tool's own.

mod common;

use adr::reader::{self, Kind};
use adr::record;
use adr::repo;
use common::*;
use std::path::Path;
use std::process::Output;

const REL: &str = "adrdom/decisions/topic.md";
const BASE: &str = "adrdom/decisions/base.md";
const BASE_Q: &str = "Does the base hold?";
const H1: &str = "Does the first thing glow?";
const H2: &str = "Does the second thing glow?";
const PAINT_ID: &str = "99999991-9999-9999-9999-999999999999";
const WIDGET_ID: &str = "99999990-9999-9999-9999-999999999999";
const WIDGET_E: &str =
    "99999990-9999-9999-9999-999999999999 \"widget\" adrdom/terms.md (A fixture term for tests.)";
const PAINT_E: &str =
    "99999991-9999-9999-9999-999999999999 \"paint\" adrdom/terms.md (A fixture term for tests.)";

/// A question of the plan as a line names it: its entry, a question with no
/// identifier yet.
fn ent(heading: &str, status: &str) -> String {
    format!("\"{}\" {} ({})", heading, REL, status)
}

/// The base decision as a line names it: its entry.
fn base_e(dir: &Path) -> String {
    let id = extract_ids(&std::fs::read_to_string(dir.join(BASE)).unwrap())[0].clone();
    format!("{} \"{}\" {} (Yes.)", id, BASE_Q, BASE)
}

/// `base_e` as a reader's word line names it: the opening of its identifier.
fn base_w(dir: &Path) -> String {
    let e = base_e(dir);
    format!("{}{}", &e[..8], &e[36..])
}

fn body(n: &str) -> String {
    format!(
        "\nProblem: problem {n} of the widget.\n\nStandard: standard {n}.\n\n- A) Yes.\n  Why: w.\n  Costs: c.\n- B) No.\n  Why: w.\n  Costs: c.\n",
        n = n
    )
}

fn section(heading: &str, body: &str) -> String {
    format!("\n### {}\ndepends: widget\n{}", heading, body)
}

/// An installed repository with two terms and one current decision.
fn repo() -> common::TestRepo {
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

/// What `adr show --reader` prints of the file: every row of every word.
fn show_reader(dir: &Path) -> String {
    let out = adr(
        dir,
        &["show", REL, "--reader"],
        &[("ADR_NO_MODEL", "1"), ("ADR_NO_READER", "1")],
        "",
    );
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

/// The rows `adr show` prints of the reader's words under the question
/// `heading`, in their one form.
fn show_rows(dir: &Path, heading: &str) -> Vec<String> {
    let out = adr(
        dir,
        &["show", REL],
        &[("ADR_NO_MODEL", "1"), ("ADR_NO_READER", "1")],
        "",
    );
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
        .lines()
        .skip_while(|l| l.starts_with(' ') || !l.contains(&format!("\"{}\" ", heading)))
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .filter(|l| l.starts_with("  ["))
        .map(str::to_string)
        .collect()
}

/// The rows of a reader's word `plan` printed.
fn plan_rows(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| l.starts_with("  ["))
        .map(str::to_string)
        .collect()
}

fn plan_with(dir: &Path, envs: &[(&str, &str)]) -> Output {
    adr(dir, &["plan", dir.join(REL).to_str().unwrap()], envs, "")
}

fn plan(dir: &Path) -> Output {
    plan_with(dir, &[])
}

fn approve_with(dir: &Path, envs: &[(&str, &str)]) -> Output {
    let mut all = vec![("ADR_OWNER_BYPASS", "1")];
    all.extend_from_slice(envs);
    adr(dir, &["approve", dir.join(REL).to_str().unwrap()], &all, "")
}

fn approve(dir: &Path) -> Output {
    approve_with(dir, &[])
}

fn write(dir: &Path, text: &str) {
    std::fs::write(dir.join(REL), text).unwrap();
}

fn read(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(REL)).unwrap()
}

fn rows(dir: &Path) -> Vec<reader::Row> {
    reader::read_file(dir).rows
}

/// The rows of the neighbours file: the heading hash and the neighbour's id.
fn neighbour_rows(dir: &Path) -> Vec<(String, String)> {
    std::fs::read_to_string(dir.join(repo::NEIGHBOURS_PATH))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(h, id)| (h.to_string(), id.to_string()))
        .collect()
}

fn neighbours_text(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(repo::NEIGHBOURS_PATH)).unwrap_or_default()
}

fn reader_text(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("adrdom/state/reader.tsv")).unwrap_or_default()
}

fn ok(out: &Output) -> String {
    assert!(
        out.status.success(),
        "stdout={} stderr={}",
        stdout(out),
        stderr(out)
    );
    stdout(out)
}

fn refused(out: &Output) -> String {
    assert!(
        !out.status.success(),
        "should have refused: {}",
        stdout(out)
    );
    stderr(out)
}

/// True when `out` holds `line` as one whole line.
fn has_line(out: &str, line: &str) -> bool {
    out.lines().any(|l| l == line)
}

/// Whether `out` names the move `mv`: as a move line, or as the move a
/// finding line ends with.
fn names_move(out: &str, mv: &str) -> bool {
    out.lines()
        .any(|l| l == mv || l.ends_with(&format!("; {}", mv)))
}

/// True when `out` holds a line that starts with `prefix`.
fn has_line_starting(out: &str, prefix: &str) -> bool {
    out.lines().any(|l| l.starts_with(prefix))
}

fn sha(text: &str) -> String {
    record::sha256_hex(text)
}

/// The file written again with these sections, each `(heading, body)`, in
/// order.
fn rewrite(dir: &Path, sections: &[(&str, String)]) {
    let mut out = String::from("# Topic\n");
    for (heading, body) in sections {
        out.push_str(&format!("\n### {}\ndepends: widget\n{}", heading, body));
    }
    write(dir, &out);
}

/// A fresh topic file with two headings and no body.
fn two_headings(dir: &Path) {
    write(
        dir,
        &format!("# Topic\n{}{}", section(H1, ""), section(H2, "")),
    );
}

// adr: 46fc51ff-66b9-4841-a953-ae0d4c2fc424
#[test]
fn the_steps_in_order_from_headings_to_approval() {
    let dir = repo();
    let before = rows(&dir).len();
    let held_n = neighbour_rows(&dir).len();
    two_headings(&dir);

    // Step 2: the neighbours of each heading, ten at most, the current
    // decision and both terms; the heading's own depends line holds one term.
    // They go to the neighbours file; the reader reads none of them.
    let out = ok(&plan(&dir));
    assert_eq!(neighbour_rows(&dir).len() - held_n, 6, "{}", out);
    assert_eq!(rows(&dir).len(), before, "{}", out);
    assert!(has_line(&out, &format!("[new] Topic ({})", REL)), "{}", out);
    assert!(
        has_line(&out, &format!("{}: heading", ent(H1, "no body"))),
        "{}",
        out
    );
    assert!(
        out.contains(&format!("  decision {}: heading; no line", base_e(&dir))),
        "{}",
        out
    );
    assert!(
        out.contains(&format!(
            "  term {}: heading; on the depends line",
            WIDGET_E
        )),
        "{}",
        out
    );
    assert!(
        out.contains(&format!("  term {}: heading; no line", PAINT_E)),
        "{}",
        out
    );
    // A neighbour on no line is no finding and no move.
    assert!(!out.contains("is on no line"), "{}", out);
    assert!(!out.contains("writes the lines"), "{}", out);
    assert!(
        !out.contains("heading with its body"),
        "step 5 waits for the bodies: {}",
        out
    );
    assert!(
        !out.contains("neighbours,") && !out.contains(" read, "),
        "no counts: {}",
        out
    );

    // Approve refuses what is still missing, and names the move.
    let err = refused(&approve(&dir));
    assert!(
        err.contains(&format!("agent writes the body of {}", ent(H1, "no body"))),
        "{}",
        err
    );

    // Step 3: the bodies. No heading has a body.
    let out = ok(&plan(&dir));
    for h in [H1, H2] {
        assert!(
            names_move(
                &out,
                &format!("agent writes the body of {}", ent(h, "no body"))
            ),
            "{}",
            out
        );
    }

    // A body under one heading only: the other is named, and no body is read
    // until it has its body.
    rewrite(&dir, &[(H1, body("one")), (H2, String::new())]);
    let out = ok(&plan(&dir));
    assert!(
        names_move(
            &out,
            &format!("agent writes the body of {}", ent(H2, "no body"))
        ),
        "{}",
        out
    );
    assert!(
        has_line_starting(&out, &format!("{}; ", ent(H2, "no body"))),
        "{}",
        out
    );
    assert!(!out.contains("heading with its body"), "{}", out);

    // Step 4: the other body. Step 5: heading and body against the pool and
    // against the other question.
    rewrite(&dir, &[(H1, body("one")), (H2, body("two"))]);
    let before = rows(&dir).len();
    let out = ok(&plan(&dir));
    assert_eq!(rows(&dir).len() - before, 8, "{}", out);
    assert!(
        has_line(
            &out,
            &format!("{}: heading with its body", ent(H1, "not asked"))
        ),
        "{}",
        out
    );
    // `unrelated` is no word `show` prints: plan prints no row for it, says
    // it cut, and every row stays under `show --reader`.
    assert!(!out.contains("body unrelated"), "{}", out);
    assert!(plan_rows(&out).is_empty(), "{}", out);
    assert!(
        has_line(&out, &format!("0 of 8; adr show --reader {}", REL)),
        "{}",
        out
    );
    let all = show_reader(&dir);
    assert!(
        all.contains(&format!("  [unrelated] {}", ent(H2, "not asked"))),
        "{}",
        all
    );

    // Step 6: nothing is missing, and the owner approves. Approve needs
    // neither the model nor the reader.
    let out = ok(&plan(&dir));
    assert_eq!(
        out,
        format!("[new] Topic ({})\nowner runs: adr approve {}\n", REL, REL),
        "the status and the move, nothing else"
    );
    let again = rows(&dir).len();
    ok(&plan(&dir));
    assert_eq!(rows(&dir).len(), again, "a second run reads nothing");
    let out = approve_with(&dir, &[("ADR_NO_MODEL", "1"), ("ADR_NO_READER", "1")]);
    ok(&out);
}

// adr: e1cbe055-5638-41ea-853e-13991b945ae1
#[test]
fn the_heading_step_reads_no_neighbour_and_the_body_step_reads_those_of_the_heading() {
    let dir = repo();
    let before = reader_text(&dir);
    let held_n = neighbour_rows(&dir).len();
    two_headings(&dir);
    // The heading step runs on a machine with no reader: it asks none.
    let out = ok(&plan_with(&dir, &[("ADR_NO_READER", "1")]));
    assert_eq!(
        reader_text(&dir),
        before,
        "no row was added to the reader file: {}",
        out
    );
    // The neighbours are on record and printed with no word.
    assert_eq!(neighbour_rows(&dir).len() - held_n, 6, "{}", out);
    for h in [H1, H2] {
        assert!(
            has_line(&out, &format!("{}: heading", ent(h, "no body"))),
            "{}",
            out
        );
    }
    assert!(
        out.contains(&format!("  decision {}: heading; no line", base_e(&dir))),
        "{}",
        out
    );
    assert!(
        out.contains(&format!(
            "  term {}: heading; on the depends line",
            WIDGET_E
        )),
        "{}",
        out
    );
    assert!(
        !out.contains("heading unrelated") && !out.contains("heading same"),
        "no word at the heading step: {}",
        out
    );
    // The body step reads the neighbours recorded for each heading.
    let recorded = neighbour_rows(&dir);
    write(
        &dir,
        &format!(
            "# Topic\n{}{}",
            section(H1, &body("one")),
            section(H2, &body("two"))
        ),
    );
    let out = ok(&plan(&dir));
    let rf = record::load(&dir.join(REL)).unwrap();
    for (i, h) in [H1, H2].iter().enumerate() {
        let hash = sha(&record::body_text(&rf, &rf.sections[i]));
        for (_, id) in recorded
            .iter()
            .filter(|(hh, _)| *hh == record::heading_hash(&rf.sections[i]))
        {
            assert!(
                rows(&dir)
                    .iter()
                    .any(|r| r.text_hash == hash && r.neighbour == *id),
                "{} has a row for {}: {}",
                h,
                id,
                out
            );
        }
    }
    // The model is still needed for it.
    let dir = repo();
    two_headings(&dir);
    let (want, next) = if cfg!(feature = "model") {
        (
            "the embedding model is not installed",
            "agent runs: adr install --planning",
        )
    } else {
        (
            "the embedding model is missing",
            "agent builds adr with the model feature",
        )
    };
    let err = refused(&plan_with(&dir, &[("ADR_NO_MODEL", "1")]));
    assert!(err.contains(want), "{}", err);
    assert!(err.contains(next), "{}", err);
    assert_eq!(neighbour_rows(&dir).len(), held_n, "nothing was written");
}

// adr: 0d977e39-a657-4596-8eca-8ceb335f3081
#[test]
fn the_neighbours_file_is_not_tracked_and_a_second_run_writes_neither_file() {
    let dir = repo();
    two_headings(&dir);
    ok(&plan(&dir));
    assert!(dir.join(repo::NEIGHBOURS_PATH).is_file());
    let status = std::process::Command::new("git")
        .args(["status", "--porcelain", "--untracked-files=all"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let status = String::from_utf8_lossy(&status.stdout).to_string();
    assert!(!status.contains("neighbours.tsv"), "{}", status);
    // Nothing changed: a second run writes to neither file.
    ok(&plan(&dir));
    let (n, r) = (neighbours_text(&dir), reader_text(&dir));
    ok(&plan(&dir));
    ok(&plan(&dir));
    assert_eq!(neighbours_text(&dir), n);
    assert_eq!(reader_text(&dir), r);
}

/// The reader file written again with `edit` applied to the rows it picks.
fn edit_rows(dir: &Path, pick: impl Fn(&reader::Row) -> bool, edit: impl Fn(&mut reader::Row)) {
    let mut text = String::new();
    for mut r in rows(dir) {
        if pick(&r) {
            edit(&mut r);
        }
        text.push_str(&reader::row_line(&r));
        text.push('\n');
    }
    std::fs::write(dir.join("adrdom/state/reader.tsv"), text).unwrap();
}

/// Two questions with bodies, planned at both steps, every neighbour on a line.
fn planned(dir: &Path) {
    write(
        dir,
        &format!(
            "# Topic\n{}{}",
            section(H1, &body("one")),
            section(H2, &body("two"))
        ),
    );
    for _ in 0..3 {
        ok(&plan(dir));
    }
    assert!(has_line(
        &ok(&plan(dir)),
        &format!("owner runs: adr approve {}", REL)
    ));
}

// adr: 55a6a2d8-03af-4db9-a4c7-e2790e38357e
#[test]
fn rows_from_another_prompt_or_model_are_read_again() {
    let dir = repo();
    planned(&dir);
    let old = sha("the prompt before");

    // The neighbours of the headings are no reader rows: they stay as they are.
    let held = neighbours_text(&dir);

    // Every prompt changed: the body step of both questions is read again,
    // 4 body pairs each; the heading neighbours are not read.
    edit_rows(&dir, |_| true, |r| r.prompt_hash = old.clone());
    let before = rows(&dir).len();
    let out = ok(&plan(&dir));
    assert_eq!(rows(&dir).len() - before, 8, "{}", out);
    assert!(
        !has_line(&out, &format!("{}: heading", ent(H1, "not asked"))),
        "{}",
        out
    );
    assert!(
        has_line(
            &out,
            &format!("{}: heading with its body", ent(H2, "not asked"))
        ),
        "{}",
        out
    );
    assert!(
        has_line(&out, &format!("owner runs: adr approve {}", REL)),
        "{}",
        out
    );

    // Only the plan prompt changed: only the rows of the other question are
    // read again; the rows at the current body prompt stay.
    let plan_hash = Kind::Plan.prompt_hash();
    edit_rows(
        &dir,
        |r| r.prompt_hash == plan_hash,
        |r| r.prompt_hash = old.clone(),
    );
    let before = rows(&dir).len();
    let out = ok(&plan(&dir));
    let made = &rows(&dir)[before..];
    assert_eq!(made.len(), 2, "{}", out);
    assert!(made
        .iter()
        .all(|r| r.prompt_hash == plan_hash && r.neighbour.starts_with("text:")));
    assert!(
        !has_line(&out, &format!("{}: heading", ent(H1, "not asked")))
            && !has_line(&out, &format!("{}: heading", ent(H2, "not asked"))),
        "{}",
        out
    );

    // Another model: every body and plan pair is read again.
    edit_rows(&dir, |_| true, |r| r.model = "an-older-model".to_string());
    let before = rows(&dir).len();
    let out = ok(&plan(&dir));
    let made = &rows(&dir)[before..];
    assert_eq!(made.len(), 8, "{}", out);
    assert!(made.iter().all(|r| r.model == reader::MODEL));
    // And nothing more on the next run.
    let again = rows(&dir).len();
    ok(&plan(&dir));
    assert_eq!(rows(&dir).len(), again);
    assert_eq!(
        neighbours_text(&dir),
        held,
        "the heading neighbours were never read again"
    );
}

// adr: d3be71e4-ce7b-43b0-86a8-e86868521f99
#[test]
fn a_step_needs_the_record_of_the_step_before() {
    let dir = repo();
    // Bodies everywhere and no plan run: approve refuses the missing rows.
    write(
        &dir,
        &format!(
            "# Topic\n{}{}",
            section(H1, &body("one")),
            section(H2, &body("two"))
        ),
    );
    let err = refused(&approve(&dir));
    assert!(
        err.contains(&format!(
            "{} has no neighbours on record for its heading; agent runs: adr plan",
            ent(H1, "not asked")
        )),
        "{}",
        err
    );
    // The steps run in order: the body rows wait on the heading's neighbours.
    assert!(
        err.contains(&format!(
            "{} has no neighbours on record for its heading; agent runs: adr plan",
            ent(H2, "not asked")
        )),
        "{}",
        err
    );
    assert!(
        !err.contains("has no reader rows for its heading with its body"),
        "{}",
        err
    );
    assert!(
        err.contains(&format!("agent runs: adr plan {}", REL)),
        "{}",
        err
    );

    // The heading neighbours are recorded, and the body rows are read in the
    // same run: a neighbour on no line stops nothing.
    let before = rows(&dir).len();
    let held_n = neighbour_rows(&dir).len();
    let out = ok(&plan(&dir));
    assert_eq!(neighbour_rows(&dir).len() - held_n, 6, "{}", out);
    assert!(
        has_line_starting(
            &out,
            &format!("{}: heading with its body", ent(H1, "not asked"))
        ),
        "{}",
        out
    );
    assert_eq!(rows(&dir).len() - before, 8, "{}", out);
}

// adr: d3be71e4-ce7b-43b0-86a8-e86868521f99
#[test]
fn a_heading_added_after_the_bodies_gets_its_neighbours_first() {
    let dir = repo();
    write(
        &dir,
        &format!(
            "# Topic\n{}{}",
            section(H1, &body("one")),
            section(H2, &body("two"))
        ),
    );
    // Plan to the end.
    ok(&plan(&dir));
    let out = ok(&plan(&dir));
    assert!(
        has_line(&out, &format!("owner runs: adr approve {}", REL)),
        "{}",
        out
    );
    let settled = rows(&dir).len();
    let settled_neighbours = neighbour_rows(&dir).len();

    // A third heading, no body yet.
    let h3 = "Does the third thing glow?";
    write(&dir, &format!("{}{}", read(&dir), section(h3, "")));
    // Step 2 comes first, for that heading alone, with the bodies there: its
    // neighbours are recorded before any body is read.
    let out = ok(&plan(&dir));
    assert_eq!(
        neighbour_rows(&dir).len() - settled_neighbours,
        3,
        "{}",
        out
    );
    assert_eq!(rows(&dir).len(), settled, "no body was read: {}", out);
    assert!(
        has_line(&out, &format!("{}: heading", ent(h3, "no body"))),
        "{}",
        out
    );
    assert!(
        !has_line(&out, &format!("{}: heading", ent(H1, "not asked"))),
        "{}",
        out
    );
    // Approve refuses it too.
    assert!(refused(&approve(&dir)).contains(h3));

    // Then the move for the missing body.
    let out = ok(&plan(&dir));
    assert!(
        names_move(
            &out,
            &format!("agent writes the body of {}", ent(h3, "no body"))
        ),
        "{}",
        out
    );

    // Then the body, and step 5 for that question alone; the two others are
    // not read again from their side.
    rewrite(
        &dir,
        &[(H1, body("one")), (H2, body("two")), (h3, body("three"))],
    );
    let settled = rows(&dir).len();
    let out = ok(&plan(&dir));
    assert!(
        has_line(
            &out,
            &format!("{}: heading with its body", ent(h3, "not asked"))
        ),
        "{}",
        out
    );
    assert!(
        !has_line(
            &out,
            &format!("{}: heading with its body", ent(H1, "not asked"))
        ),
        "{}",
        out
    );
    assert_eq!(rows(&dir).len() - settled, 3 + 2, "{}", out);
    assert_eq!(
        neighbour_rows(&dir).len() - settled_neighbours,
        3,
        "{}",
        out
    );
    for _ in 0..3 {
        ok(&plan(&dir));
    }
    let out = ok(&plan(&dir));
    assert!(
        has_line(&out, &format!("owner runs: adr approve {}", REL)),
        "{}",
        out
    );
}

// adr: aae3f502-1395-4812-96ef-71510a1df4db
#[test]
fn the_plans_own_questions_are_neighbours_of_each_other_at_the_body_step() {
    let dir = repo();
    let h1 = "Does the first [word:same@text:] thing glow?".to_string();
    // The marker sits in the first question's text: the plan prompt's word
    // for the other question is `same`.
    write(
        &dir,
        &format!(
            "# Topic\n{}{}",
            section(&h1, &body("one")),
            section(H2, &body("two"))
        ),
    );
    let out = ok(&plan(&dir));
    assert!(!out.contains("body same"), "{}", out);
    assert_eq!(
        plan_rows(&out),
        vec![format!("  [same] {}", ent(H2, "not asked"))],
        "{}",
        out
    );
    assert!(
        out.lines()
            .any(|l| l.ends_with(&format!("; adr show --reader {}", REL))),
        "{}",
        out
    );

    let rf = record::load(&dir.join(REL)).unwrap();
    let text1 = record::body_text(&rf, &rf.sections[0]);
    let text2 = record::body_text(&rf, &rf.sections[1]);
    let key2 = format!("text:{}", sha(&text2));
    let key1 = format!("text:{}", sha(&text1));
    assert_eq!(record::body_hash(&rf, &rf.sections[1]), sha(&text2));
    let all = rows(&dir);
    let of_one: Vec<&reader::Row> = all.iter().filter(|r| r.text_hash == sha(&text1)).collect();
    // Four neighbours: the decision, two terms, and the other question.
    assert_eq!(of_one.len(), 4, "{:?}", of_one);
    let plan_row = of_one
        .iter()
        .find(|r| r.neighbour == key2)
        .expect("a row for the other question");
    assert_eq!(plan_row.word, "same");
    assert_eq!(plan_row.prompt_hash, Kind::Plan.prompt_hash());
    // The other question reads the first one from its side.
    assert!(all.iter().any(|r| r.text_hash == sha(&text2)
        && r.neighbour == key1
        && r.prompt_hash == Kind::Plan.prompt_hash()));
    // The pool neighbours of the body use the body prompt.
    assert!(of_one
        .iter()
        .filter(|r| !r.neighbour.starts_with("text:"))
        .all(|r| r.prompt_hash == Kind::Body.prompt_hash()));
    // A line for the other question settles it; its body changing leaves the
    // old key naming no question, and no line is wanted for it.
    assert!(has_line(
        &ok(&plan(&dir)),
        &format!("owner runs: adr approve {}", REL)
    ));
    write(
        &dir,
        &read(&dir).replace("problem two", "problem two changed"),
    );
    let out = ok(&plan(&dir));
    assert!(
        has_line(
            &out,
            &format!("{}: heading with its body", ent(H2, "not asked"))
        ),
        "{}",
        out
    );
    assert!(
        !has_line(
            &out,
            &format!("{}: heading with its body", ent(&h1, "not asked"))
        ),
        "{}",
        out
    );
}

// adr: a065dced-a3b3-467c-b299-17bb70742046
#[test]
fn a_neighbour_on_no_line_is_no_finding_and_no_move_and_approve_passes() {
    let dir = repo();
    write(
        &dir,
        &format!(
            "# Topic\n{}{}",
            section(H1, &body("one")),
            section(H2, &body("two"))
        ),
    );
    // Plan reads the bodies with its neighbours on no line, and says no
    // line was missing.
    let out = ok(&plan(&dir));
    let out2 = ok(&plan(&dir));
    for o in [&out, &out2] {
        assert!(!o.contains("is on no line"), "{}", o);
        assert!(!o.contains("writes the lines"), "{}", o);
    }
    assert!(
        has_line(&out2, &format!("owner runs: adr approve {}", REL)),
        "{}",
        out2
    );
    assert!(!read(&dir).contains("unrelated:"));
    let shown = adr(&dir, &["show", dir.join(REL).to_str().unwrap()], &[], "");
    let shown = stdout(&shown);
    assert!(!shown.contains("writes the lines"), "{}", shown);
    let checked = adr(&dir, &["check"], &[], "");
    let checked = format!("{}{}", stdout(&checked), stderr(&checked));
    assert!(!checked.contains("is on no line"), "{}", checked);
    ok(&approve(&dir));
}

// adr: 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40
#[test]
fn a_supersedes_entry_naming_a_dropped_id_is_refused() {
    let dropped = "aaaaaaaa-1111-2222-3333-444444444444";
    // A supersedes line names current decisions only: a dropped id is none.
    let dir = repo();
    write(
        &dir,
        &format!(
            "# Topic\n{}",
            section(H1, &body("one")).replacen(
                "depends: widget\n",
                &format!("depends: widget\nsupersedes: {}\n", dropped),
                1
            )
        ),
    );
    append_ledger_row(&dir, "dropped", dropped, &sha("gone"), "x y");
    ok(&plan(&dir));
    let err = refused(&approve(&dir));
    assert!(err.contains("which is not a current decision"), "{}", err);
}

// adr: e78b8297-fd89-4e09-9c3e-9eeb0fd0f654
#[test]
fn the_readers_word_never_stops_a_command() {
    let dir = repo();
    // `inconsistent` for the decision, `same` for the term paint and
    // `closes B` for the term widget at the body step (a letter the question
    // has): the agent's lines are the ruling.
    let id = extract_ids(&std::fs::read_to_string(dir.join(BASE)).unwrap())[0].clone();
    let b1 = body("one").replace(
        "problem one",
        &format!(
            "problem one [word:inconsistent@{}] [word:same@{}] [word:closes B@{}]",
            id, PAINT_ID, WIDGET_ID
        ),
    );
    write(&dir, &format!("# Topic\n{}", section(H1, &b1)));
    let out = ok(&plan(&dir));
    assert!(
        out.contains(&format!("decision {}: heading; no line", base_e(&dir))),
        "{}",
        out
    );
    // The marked words are printed in show's row form; the rest of the row
    // (kind, step, line, reason) is not.
    let rows = plan_rows(&out);
    assert_eq!(rows.len(), 3, "{}", out);
    assert!(
        rows.contains(&format!("  [inconsistent] {}", base_w(&dir))),
        "{}",
        out
    );
    assert!(rows.iter().any(|r| r.starts_with("  [same] ")), "{}", out);
    assert!(
        rows.iter().any(|r| r.starts_with("  [closes B] ")),
        "{}",
        out
    );
    assert!(!out.contains(": body "), "{}", out);
    let out = ok(&plan(&dir));
    assert!(
        has_line(&out, &format!("owner runs: adr approve {}", REL)),
        "{}",
        out
    );
    // The words never stop approve: the agent's lines are the ruling.
    ok(&approve(&dir));
}

// adr: d10dab89-1d42-4764-9d72-22d6fd6a9260
#[test]
fn a_pair_the_reader_gives_no_word_for_is_a_finding_and_the_other_questions_are_read() {
    let dir = repo();
    // The fake reader answers "maybe" for the term paint under the first
    // question: no word of the set, twice.
    let b1 = body("one").replace(
        "problem one",
        &format!("problem one [word:maybe@{}]", PAINT_ID),
    );
    write(
        &dir,
        &format!("# Topic\n{}{}", section(H1, &b1), section(H2, &body("two"))),
    );
    let before = rows(&dir).len();
    // The run ends well: the pair is a finding whose move is plan again,
    // the first question keeps no row, the second is read.
    let out = ok(&plan(&dir));
    assert!(
        out.contains(&format!(
            "{}: the reader gave no word for the neighbour {}: ",
            ent(H1, "not asked"),
            PAINT_E
        )),
        "{}",
        out
    );
    assert!(
        names_move(&out, &format!("agent runs: adr plan {}", REL)),
        "{}",
        out
    );
    assert!(
        has_line_starting(
            &out,
            &format!("{}: heading with its body", ent(H2, "not asked"))
        ),
        "{}",
        out
    );
    assert!(
        !has_line_starting(
            &out,
            &format!("{}: heading with its body", ent(H1, "not asked"))
        ),
        "{}",
        out
    );
    assert_eq!(rows(&dir).len() - before, 4, "{}", out);
    // The one cause is one finding: the rows missing for that question are
    // not a second one.
    assert!(!out.contains("has no reader rows"), "{}", out);
    // With the marker gone the first question is read, and nothing is
    // read twice.
    write(
        &dir,
        &read(&dir).replace(&format!(" [word:maybe@{}]", PAINT_ID), ""),
    );
    let out = ok(&plan(&dir));
    assert!(!out.contains("gave no word"), "{}", out);
    assert!(
        has_line_starting(
            &out,
            &format!("{}: heading with its body", ent(H1, "not asked"))
        ),
        "{}",
        out
    );
    // Four rows for the first question; the second's row on the first's
    // old text left with that text.
    assert_eq!(rows(&dir).len() - before, 7, "{}", out);
}

#[test]
fn a_finding_the_agent_clears_is_printed_before_the_reader_reads() {
    let dir = repo();
    // A Why line over the word limit under the first question.
    let long = body("one").replacen(
        "Why: w.",
        &format!("Why: {}.", vec!["word"; 21].join(" ")),
        1,
    );
    write(
        &dir,
        &format!(
            "# Topic\n{}{}",
            section(H1, &long),
            section(H2, &body("two"))
        ),
    );
    ok(&plan(&dir));
    let before = rows(&dir).len();
    // The run prints the finding and reads no body: the rows wait on it.
    let out = ok(&plan(&dir));
    assert!(
        out.contains("the Why line has 21 words, the most is 20"),
        "{}",
        out
    );
    assert!(
        !out.lines().any(|l| l.ends_with(": heading with its body")),
        "{}",
        out
    );
    assert_eq!(rows(&dir).len(), before, "{}", out);
    // The rows wait on the finding, so their absence is no finding of its
    // own: the one line printed is the one to clear.
    assert!(!out.contains("has no reader rows"), "{}", out);
    assert_eq!(out.lines().count(), 2, "{}", out);
    // Once the line is short, the bodies are read.
    write(
        &dir,
        &read(&dir).replacen(&vec!["word"; 21].join(" "), "w", 1),
    );
    let out = ok(&plan(&dir));
    assert!(!out.contains("the most is 20"), "{}", out);
    assert_eq!(rows(&dir).len() - before, 8, "{}", out);
}

// adr: 21cdad59-4f0c-42a5-b4f3-6af946637df3
#[test]
fn planning_stops_without_the_model() {
    let dir = repo();
    two_headings(&dir);
    let before = rows(&dir).len();
    let (want, next) = if cfg!(feature = "model") {
        (
            "the embedding model is not installed",
            "agent runs: adr install --planning",
        )
    } else {
        (
            "the embedding model is missing",
            "agent builds adr with the model feature",
        )
    };
    let err = refused(&plan_with(&dir, &[("ADR_NO_MODEL", "1")]));
    assert!(err.contains(want), "{}", err);
    assert!(err.contains(next), "{}", err);
    assert_eq!(rows(&dir).len(), before, "nothing was read");
}

// adr: 623bb06f-1762-4a25-9f1b-90cb0923dbc8
#[test]
fn planning_stops_without_the_reader() {
    let dir = repo();
    two_headings(&dir);
    // The heading step needs no reader; the body step is the first that does.
    ok(&plan_with(&dir, &[("ADR_NO_READER", "1")]));
    rewrite(&dir, &[(H1, body("one")), (H2, body("two"))]);
    let (before, held) = (rows(&dir).len(), reader_text(&dir));
    let err = refused(&plan_with(&dir, &[("ADR_NO_READER", "1")]));
    // The repository is installed for no agent: there is no program to name.
    assert!(
        err.contains("no agent is installed for this repository"),
        "{}",
        err
    );
    assert!(err.contains("agent runs: adr install --claude"), "{}", err);
    assert_eq!(rows(&dir).len(), before, "nothing was read");
    assert_eq!(reader_text(&dir), held, "nothing was written");
    // The other commands run without it.
    let shown = adr(&dir, &["show"], &[("ADR_NO_READER", "1")], "");
    assert!(shown.status.success(), "{}", stderr(&shown));
}

// adr: 946263aa-519a-47aa-b743-5cdcf52f5d35
#[test]
fn plan_shows_a_set_letter_the_target_lacks_and_does_not_say_ready() {
    let dir = repo();
    let second = format!("\n### {}\ndepends: {}=D\n{}", H2, H1, body("two"));
    write(
        &dir,
        &format!("# Topic\n{}{}", section(H1, &body("one")), second),
    );
    let mut last = String::new();
    for _ in 0..2 {
        last = ok(&plan(&dir));
        assert!(
            last.contains("under an answer set naming option D, which it does not have"),
            "{}",
            last
        );
        assert!(!last.contains("owner runs: adr approve"), "{}", last);
    }
    assert!(!last.contains("owner runs: adr approve"), "{}", last);
}

// adr: d10dab89-1d42-4764-9d72-22d6fd6a9260
#[test]
fn the_body_step_records_closes_and_a_letter_and_finds_no_word_outside_the_set() {
    let dir = repo();
    let id = extract_ids(&std::fs::read_to_string(dir.join(BASE)).unwrap())[0].clone();
    let b = body("one").replace(
        "problem one",
        &format!("problem one [word:closes B@{}]", id),
    );
    write(&dir, &format!("# Topic\n{}", section(H1, &b)));
    let out = ok(&plan(&dir));
    assert!(
        plan_rows(&out).contains(&format!("  [closes B] {}", base_w(&dir))),
        "{}",
        out
    );
    let row = rows(&dir)
        .into_iter()
        .find(|r| r.neighbour == id && r.prompt_hash == Kind::Body.prompt_hash())
        .expect("the body row");
    assert_eq!(row.word, "closes B");

    // A letter the question does not have, and `depends`: no word on the
    // pair, a finding whose move is plan again, and no row is made.
    for (marker, word) in [
        ("[word:closes C]", "closes C"),
        ("[word:depends]", "depends"),
    ] {
        let dir = repo();
        let b = body("one").replace("problem one", &format!("problem one {}", marker));
        write(&dir, &format!("# Topic\n{}", section(H1, &b)));
        ok(&plan(&dir));
        let before = reader_text(&dir);
        let out = ok(&plan(&dir));
        assert!(
            out.contains("the reader gave no word for the neighbour") && out.contains(word),
            "{}",
            out
        );
        assert!(
            names_move(&out, &format!("agent runs: adr plan {}", REL)),
            "{}",
            out
        );
        assert_eq!(reader_text(&dir), before, "{} left no row", word);
    }
}

// adr: d3be71e4-ce7b-43b0-86a8-e86868521f99
#[test]
fn the_neighbours_file_deleted_brings_back_the_heading_step_only_where_a_body_is_missing() {
    let dir = repo();
    write(
        &dir,
        &format!(
            "# Topic\n{}{}",
            section(H1, &body("one")),
            section(H2, &body("two"))
        ),
    );
    for _ in 0..4 {
        ok(&plan(&dir));
    }
    let out = ok(&plan(&dir));
    assert!(
        has_line(&out, &format!("owner runs: adr approve {}", REL)),
        "{}",
        out
    );
    let held = reader_text(&dir);

    // Every body step is done: the heading step does not come back.
    std::fs::remove_file(dir.join(repo::NEIGHBOURS_PATH)).unwrap();
    let out = ok(&plan_with(&dir, &[("ADR_NO_MODEL", "1")]));
    assert!(
        has_line(&out, &format!("owner runs: adr approve {}", REL)),
        "{}",
        out
    );
    assert!(!out.contains("has no neighbours on record"), "{}", out);
    assert!(
        !dir.join(repo::NEIGHBOURS_PATH).exists(),
        "nothing was written"
    );
    assert_eq!(reader_text(&dir), held);

    // A heading with no body: its heading step comes back.
    let h3 = "Does the third thing glow?";
    write(&dir, &format!("{}{}", read(&dir), section(h3, "")));
    let out = ok(&plan(&dir));
    assert!(neighbour_rows(&dir).len() >= 3, "{}", out);
    std::fs::remove_file(dir.join(repo::NEIGHBOURS_PATH)).unwrap();
    let shown = adr(&dir, &["show", dir.join(REL).to_str().unwrap()], &[], "");
    let shown = stdout(&shown);
    assert!(
        shown.lines().any(|l| l.contains(&format!(
            "{} has no neighbours on record for its heading",
            ent(h3, "no body")
        )) && l.ends_with(&format!("agent runs: adr plan {}", REL))),
        "{}",
        shown
    );
}

/// A repository whose pool holds more than ten records: the term `zebra`,
/// which only a heading with that word is near, and eleven terms that the
/// words of any body are near.
fn wide_repo() -> common::TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let mut content = String::from(
        "# Terms\n\n## widget\nid: aaaaaaa0-9999-9999-9999-999999999999\ndefinition: widget\naliases: \n\n## zebra\nid: aaaaaaaf-9999-9999-9999-999999999999\ndefinition: zebra\naliases: \n",
    );
    for i in 1..=11 {
        content.push_str(&format!(
            "\n## t{i}\nid: aaaaaaa{i:x}-9999-9999-9999-999999999999\ndefinition: problem standard widget glow does the yes no\naliases: \n"
        ));
    }
    approve_terms_via_ledger(&dir, &content);
    dir
}

const ZEBRA_ID: &str = "aaaaaaaf-9999-9999-9999-999999999999";
const HZ: &str = "Does the zebra glow?";

/// The wide repository with one planned question about the zebra, and the
/// hash of its body.
fn zebra_planned() -> (common::TestRepo, String) {
    let dir = wide_repo();
    write(&dir, &format!("# Topic\n{}", section(HZ, &body("one"))));
    for _ in 0..3 {
        ok(&plan(&dir));
    }
    let rf = record::load(&dir.join(REL)).unwrap();
    let hash = sha(&record::body_text(&rf, &rf.sections[0]));
    (dir, hash)
}

// adr: e1cbe055-5638-41ea-853e-13991b945ae1
#[test]
fn a_neighbour_of_the_heading_outside_the_bodys_ten_is_read_once_at_the_body_step() {
    let dir = wide_repo();
    write(&dir, &format!("# Topic\n{}", section(HZ, "")));
    let out = ok(&plan(&dir));
    let recorded = neighbour_rows(&dir);
    assert!(recorded.iter().any(|(_, id)| id == ZEBRA_ID), "{}", out);
    assert!(rows(&dir).is_empty(), "the heading step read nothing");
    write(&dir, &format!("# Topic\n{}", section(HZ, &body("one"))));
    let out = ok(&plan(&dir));
    let rf = record::load(&dir.join(REL)).unwrap();
    let hash = sha(&record::body_text(&rf, &rf.sections[0]));
    let at_body: Vec<reader::Row> = rows(&dir)
        .into_iter()
        .filter(|r| r.text_hash == hash)
        .collect();
    let zebra: Vec<&reader::Row> = at_body.iter().filter(|r| r.neighbour == ZEBRA_ID).collect();
    assert_eq!(zebra.len(), 1, "{:?}", at_body);
    assert!(!zebra[0].word.is_empty());
    assert_eq!(zebra[0].prompt_hash, Kind::Body.prompt_hash());
    // The body's ten are the other terms: the zebra is read in addition.
    assert_eq!(at_body.len(), 10 + 1, "{:?}", at_body);
    // Read once, and printed only if show prints its word.
    assert_eq!(
        show_reader(&dir)
            .lines()
            .filter(|l| l.contains(&format!("{} \"zebra\" ", &ZEBRA_ID[..8])))
            .count(),
        1,
        "{}",
        out
    );
    assert!(!out.contains(": body "), "{}", out);
}

// adr: e1cbe055-5638-41ea-853e-13991b945ae1
#[test]
fn a_neighbour_in_the_headings_ten_and_the_bodys_ten_gets_one_row() {
    let (dir, hash) = zebra_planned();
    let recorded: Vec<String> = neighbour_rows(&dir).into_iter().map(|(_, id)| id).collect();
    let at_body: Vec<String> = rows(&dir)
        .into_iter()
        .filter(|r| r.text_hash == hash)
        .map(|r| r.neighbour)
        .collect();
    let mut once = at_body.clone();
    once.sort();
    once.dedup();
    assert_eq!(
        once.len(),
        at_body.len(),
        "no neighbour twice: {:?}",
        at_body
    );
    let both = recorded
        .iter()
        .filter(|id| at_body.iter().any(|n| n == *id));
    assert!(both.count() > 1, "{:?} {:?}", recorded, at_body);
    for id in &recorded {
        assert_eq!(at_body.iter().filter(|n| *n == id).count(), 1, "{}", id);
    }
}

// adr: e1cbe055-5638-41ea-853e-13991b945ae1
#[test]
fn a_question_lacking_the_row_of_a_heading_neighbour_has_rows_missing_and_plan_reads_only_that_pair(
) {
    let (dir, hash) = zebra_planned();
    let full = rows(&dir).len();
    let rel = dir.join(REL);
    let shown = |dir: &Path| stdout(&adr(dir, &["show", rel.to_str().unwrap()], &[], ""));
    assert!(
        !shown(&dir).contains("has no reader rows for its heading with its body"),
        "{}",
        shown(&dir)
    );
    // The rows as an earlier build wrote them: no row for the zebra.
    let mut text = String::new();
    for r in rows(&dir) {
        if !(r.text_hash == hash && r.neighbour == ZEBRA_ID) {
            text.push_str(&reader::row_line(&r));
            text.push('\n');
        }
    }
    std::fs::write(dir.join("adrdom/state/reader.tsv"), text).unwrap();
    assert_eq!(rows(&dir).len(), full - 1);
    let out = shown(&dir);
    assert!(
        out.contains(&format!(
            "{} has no reader rows for its heading with its body",
            ent(HZ, "not asked")
        )),
        "{}",
        out
    );
    let out = ok(&plan(&dir));
    let now = rows(&dir);
    assert_eq!(now.len(), full, "{}", out);
    assert_eq!(now.last().unwrap().neighbour, ZEBRA_ID);
    assert!(
        !shown(&dir).contains("has no reader rows"),
        "{}",
        shown(&dir)
    );
}

// adr: 9984884d-4708-4754-80ad-44347af284ea
#[test]
fn plan_prints_at_the_body_step_the_rows_show_prints_under_the_question() {
    let dir = repo();
    let id = extract_ids(&std::fs::read_to_string(dir.join(BASE)).unwrap())[0].clone();
    let b1 = body("one").replace(
        "problem one",
        &format!(
            "problem one [word:inconsistent@{}] [word:same@{}]",
            id, PAINT_ID
        ),
    );
    write(
        &dir,
        &format!("# Topic\n{}{}", section(H1, &b1), section(H2, &body("two"))),
    );
    let out = ok(&plan(&dir));
    let rows = plan_rows(&out);
    assert_eq!(rows.len(), 2, "{}", out);
    assert_eq!(rows, show_rows(&dir, H1), "{}", out);
    let (printed, total): (usize, usize) = {
        let cut = out
            .lines()
            .find(|l| l.ends_with(&format!("; adr show --reader {}", REL)))
            .unwrap_or_else(|| panic!("{}", out));
        let (a, rest) = cut.split_once(" of ").unwrap();
        (
            a.parse().unwrap(),
            rest.split(';').next().unwrap().parse().unwrap(),
        )
    };
    assert_eq!(printed, 2, "{}", out);
    assert_eq!(
        total,
        show_reader(&dir)
            .lines()
            .filter(|l| l.starts_with("  ["))
            .count()
    );
}
